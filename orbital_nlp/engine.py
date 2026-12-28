"""CPU-ready hybrid search (FTS5 BM25 + INT8 ONNX Bi-Encoder + Cross-Encoder) and GGUF grounded QA."""

from __future__ import annotations

import json
import os
import re
import sqlite3
import subprocess
import time
import urllib.error
import urllib.request
from dataclasses import dataclass
from pathlib import Path

import numpy as np

from orbital_nlp.config import GGUF_FILENAME, OLLAMA_MODEL_NAME, ProjectPaths, configure_cache_env
from orbital_nlp.dataset import QA_SYSTEM_PROMPT
from orbital_nlp.index import OnnxBiEncoder, OnnxCrossEncoder

FTS_TOKEN_RE = re.compile(r"[A-Za-z0-9_]+")


@dataclass(frozen=True)
class SearchHit:
    chunk_id: str
    notion_id: str
    section: str
    title: str
    path: str
    notion_url: str
    heading: str
    text: str
    score: float
    bm25_rank: int | None = None
    vec_rank: int | None = None


@dataclass(frozen=True)
class AnswerResult:
    question: str
    answer: str
    hits: tuple[SearchHit, ...]
    retrieval_ms: float
    generation_ms: float
    backend: str


def _fts_query(query: str) -> str:
    toks = [t for t in FTS_TOKEN_RE.findall(query) if len(t) >= 2]
    if not toks:
        return ""
    return " OR ".join(f'"{t}"' for t in toks[:16])


class HybridRetriever:
    """Pure CPU hybrid retriever: SQLite FTS5 BM25 + INT8 ONNX vector cosine + RRF + INT8 Cross-Encoder."""

    def __init__(
        self,
        db_path: Path,
        retriever_dir: Path,
        reranker_dir: Path | None = None,
        *,
        num_threads: int | None = None,
    ) -> None:
        if not db_path.is_file():
            raise FileNotFoundError(
                f"Index database not found at {db_path}. Run `orbital-nlp train` or `orbital-nlp sync-update` first."
            )
        self.db_path = db_path
        self.encoder = OnnxBiEncoder(retriever_dir, num_threads=num_threads)
        self.reranker = (
            OnnxCrossEncoder(reranker_dir, num_threads=num_threads)
            if reranker_dir and (reranker_dir / "model_int8.onnx").is_file()
            else None
        )
        self._load_vectors()

    def _load_vectors(self) -> None:
        conn = sqlite3.connect(str(self.db_path))
        try:
            rows = conn.execute(
                "SELECT rowid, section, dim, embedding FROM chunks ORDER BY rowid"
            ).fetchall()
        finally:
            conn.close()

        self.rowids = np.array([r[0] for r in rows], dtype=np.int64)
        self.sections = [str(r[1]) for r in rows]
        if not rows:
            self.matrix = np.zeros((0, 384), dtype=np.float32)
            return

        dim = int(rows[0][2])
        raw = b"".join(r[3] for r in rows)
        # Keep embeddings in float32 normalized matrix (~25 MB for 16k x 384) for fast BLAS dot products.
        self.matrix = np.frombuffer(raw, dtype=np.float16).reshape(len(rows), dim).astype(np.float32)

    def _fetch_rows(self, rowids: list[int]) -> dict[int, tuple]:
        if not rowids:
            return {}
        placeholders = ",".join("?" for _ in rowids)
        conn = sqlite3.connect(str(self.db_path))
        try:
            cur = conn.execute(
                f"""
                SELECT rowid, chunk_id, notion_id, section, title, path, notion_url, heading, text
                FROM chunks WHERE rowid IN ({placeholders})
                """,
                rowids,
            )
            return {int(r[0]): r for r in cur.fetchall()}
        finally:
            conn.close()

    def _bm25_candidates(self, query: str, section: str | None, limit: int) -> list[int]:
        fts_q = _fts_query(query)
        if not fts_q:
            return []
        conn = sqlite3.connect(str(self.db_path))
        try:
            if section:
                cur = conn.execute(
                    """
                    SELECT c.rowid
                    FROM chunks_fts f
                    JOIN chunks c ON c.rowid = f.rowid
                    WHERE chunks_fts MATCH ? AND lower(c.section) = lower(?)
                    ORDER BY bm25(chunks_fts, 4.0, 1.5, 2.5, 1.0)
                    LIMIT ?
                    """,
                    (fts_q, section, limit),
                )
            else:
                cur = conn.execute(
                    """
                    SELECT rowid
                    FROM chunks_fts
                    WHERE chunks_fts MATCH ?
                    ORDER BY bm25(chunks_fts, 4.0, 1.5, 2.5, 1.0)
                    LIMIT ?
                    """,
                    (fts_q, limit),
                )
            return [int(r[0]) for r in cur.fetchall()]
        except sqlite3.OperationalError:
            return []
        finally:
            conn.close()

    def _vector_candidates(self, query: str, section: str | None, limit: int) -> list[tuple[int, float]]:
        if self.matrix.shape[0] == 0:
            return []
        q_vec = self.encoder.encode([query], is_query=True)[0]
        sims = self.matrix @ q_vec
        if section:
            sec_low = section.lower()
            mask = np.array([s.lower() == sec_low for s in self.sections], dtype=bool)
            if not mask.any():
                return []
            sims = np.where(mask, sims, -1e9)

        k = min(limit, len(sims))
        if k <= 0:
            return []
        top_idx = np.argpartition(-sims, k - 1)[:k]
        top_idx = top_idx[np.argsort(-sims[top_idx])]
        return [(int(self.rowids[i]), float(sims[i])) for i in top_idx if sims[i] > -1e8]

    def search(
        self,
        query: str,
        *,
        top_k: int = 5,
        section: str | None = None,
        use_reranker: bool = True,
        rrf_k: int = 60,
    ) -> list[SearchHit]:
        if not query.strip():
            return []

        first_stage_k = max(30, top_k * 6)
        bm25_ids = self._bm25_candidates(query, section, first_stage_k)
        vec_pairs = self._vector_candidates(query, section, first_stage_k)
        vec_ids = [rid for rid, _ in vec_pairs]
        vec_sim_map = dict(vec_pairs)

        bm25_rank = {rid: r for r, rid in enumerate(bm25_ids, start=1)}
        vec_rank = {rid: r for r, rid in enumerate(vec_ids, start=1)}
        fused: dict[int, float] = {}
        # Weight trained dense vectors above BM25 while keeping BM25 for exact part numbers/acronyms.
        for rid in set(bm25_ids) | set(vec_ids):
            score = 0.0
            if rid in bm25_rank:
                score += 0.20 / (rrf_k + bm25_rank[rid])
            if rid in vec_rank:
                score += 1.00 / (rrf_k + vec_rank[rid])
            fused[rid] = score

        rerank_pool_size = max(12, top_k * 2)
        top_rowids = [
            rid for rid, _ in sorted(fused.items(), key=lambda x: x[1], reverse=True)[:rerank_pool_size]
        ]
        meta_rows = self._fetch_rows(top_rowids)
        ordered_rows = [meta_rows[rid] for rid in top_rowids if rid in meta_rows]
        if not ordered_rows:
            return []

        if use_reranker and self.reranker is not None:
            passages = [r[8] for r in ordered_rows]
            ce_logits = self.reranker.score(query, passages)
            ce_probs = 1.0 / (1.0 + np.exp(-np.clip(ce_logits, -20.0, 20.0)))
            combined: list[tuple[tuple, float]] = []
            for row, ce_p in zip(ordered_rows, ce_probs.tolist(), strict=True):
                rid = int(row[0])
                v_sim = vec_sim_map.get(rid, 0.0)
                lex_bonus = 0.05 / (1.0 + bm25_rank[rid] / 10.0) if rid in bm25_rank else 0.0
                combined.append((row, 0.25 * ce_p + 0.75 * v_sim + lex_bonus))
            scored = sorted(combined, key=lambda x: x[1], reverse=True)
        else:
            scored = [(r, fused[int(r[0])]) for r in ordered_rows]

        hits: list[SearchHit] = []
        for row, sc in scored[:top_k]:
            rid = int(row[0])
            hits.append(
                SearchHit(
                    chunk_id=row[1],
                    notion_id=row[2],
                    section=row[3],
                    title=row[4],
                    path=row[5],
                    notion_url=row[6],
                    heading=row[7],
                    text=row[8],
                    score=float(sc),
                    bm25_rank=bm25_rank.get(rid),
                    vec_rank=vec_rank.get(rid),
                )
            )
        return hits


def format_grounded_prompt(question: str, hits: list[SearchHit]) -> str:
    blocks = []
    for idx, h in enumerate(hits, start=1):
        blocks.append(
            f"[{idx}] Title: {h.title} | Section: {h.section} | Path: {h.path}\n{h.text}"
        )
    joined = "\n\n---\n\n".join(blocks)
    return f"Context excerpts from UW Orbital Notion:\n\n{joined}\n\nQuestion: {question}"


class GroundedGenerator:
    """Generates grounded answers from our Q4_K_M GGUF model via llama-cpp-python or Ollama (CPU-safe)."""

    def __init__(
        self,
        paths: ProjectPaths,
        *,
        ollama_model: str = OLLAMA_MODEL_NAME,
        num_threads: int | None = None,
        n_ctx: int = 3072,
    ) -> None:
        configure_cache_env(paths)
        self.paths = paths
        self.gguf_path = paths.generator_dir / GGUF_FILENAME
        self.ollama_model = ollama_model
        self.num_threads = num_threads or max(1, (os.cpu_count() or 4) // 2)
        self.n_ctx = n_ctx
        self._llama = None
        self.backend = self._detect_backend()

    def _detect_backend(self) -> str:
        if self.gguf_path.is_file():
            try:
                import llama_cpp  # noqa: F401

                return "llama-cpp"
            except ImportError:
                pass
        if self._ollama_has_model():
            return "ollama"
        if (self.paths.generator_dir / "adapter" / "adapter_config.json").is_file():
            return "transformers-cpu"
        return "extractive-fallback"

    def _ollama_has_model(self) -> bool:
        try:
            proc = subprocess.run(
                ["ollama", "list"],
                capture_output=True,
                text=True,
                timeout=5,
                check=False,
            )
            return proc.returncode == 0 and self.ollama_model in proc.stdout
        except (OSError, subprocess.SubprocessError):
            return False

    def generate(self, question: str, hits: list[SearchHit], *, max_tokens: int = 384) -> str:
        if not hits:
            return "No relevant UW Orbital Notion excerpts were found for this question."

        user_prompt = format_grounded_prompt(question, hits)
        if self.backend == "llama-cpp":
            return self._generate_llama_cpp(user_prompt, max_tokens)
        if self.backend == "ollama":
            return self._generate_ollama(user_prompt, max_tokens)
        if self.backend == "transformers-cpu":
            return self._generate_transformers(user_prompt, max_tokens)
        return self._generate_extractive_fallback(hits)

    def _generate_llama_cpp(self, user_prompt: str, max_tokens: int) -> str:
        if self._llama is None:
            from llama_cpp import Llama

            self._llama = Llama(
                model_path=str(self.gguf_path),
                n_ctx=self.n_ctx,
                n_threads=self.num_threads,
                n_gpu_layers=0,
                verbose=False,
            )
        resp = self._llama.create_chat_completion(
            messages=[
                {"role": "system", "content": QA_SYSTEM_PROMPT},
                {"role": "user", "content": user_prompt},
            ],
            temperature=0.15,
            top_p=0.9,
            max_tokens=max_tokens,
        )
        return str(resp["choices"][0]["message"]["content"]).strip()

    def _generate_ollama(self, user_prompt: str, max_tokens: int) -> str:
        host = os.environ.get("OLLAMA_HOST", "http://127.0.0.1:11434").rstrip("/")
        if not host.startswith(("http://", "https://")):
            host = f"http://{host}"
        payload = json.dumps(
            {
                "model": self.ollama_model,
                "messages": [
                    {"role": "system", "content": QA_SYSTEM_PROMPT},
                    {"role": "user", "content": user_prompt},
                ],
                "stream": False,
                "options": {
                    "temperature": 0.15,
                    "top_p": 0.9,
                    "num_predict": max_tokens,
                    "num_ctx": self.n_ctx,
                    "num_gpu": 0,
                    "num_thread": self.num_threads,
                },
            }
        ).encode("utf-8")
        req = urllib.request.Request(
            f"{host}/api/chat",
            data=payload,
            headers={"Content-Type": "application/json"},
        )
        try:
            with urllib.request.urlopen(req, timeout=180) as resp:
                data = json.loads(resp.read().decode("utf-8"))
                return str(data["message"]["content"]).strip()
        except (urllib.error.URLError, TimeoutError, KeyError):
            # Fallback to direct `ollama run` CLI if HTTP daemon isn't running yet.
            full_prompt = f"{QA_SYSTEM_PROMPT}\n\n{user_prompt}"
            proc = subprocess.run(
                ["ollama", "run", self.ollama_model],
                input=full_prompt,
                capture_output=True,
                text=True,
                timeout=180,
                check=True,
            )
            return proc.stdout.strip()

    def _generate_transformers(self, user_prompt: str, max_tokens: int) -> str:
        import torch
        from peft import PeftModel
        from transformers import AutoModelForCausalLM, AutoTokenizer

        adapter_dir = self.paths.generator_dir / "adapter"
        meta = json.loads((self.paths.generator_dir / "train_meta.json").read_text(encoding="utf-8"))
        base_id = meta["base_model"]
        tok = AutoTokenizer.from_pretrained(str(adapter_dir))
        base = AutoModelForCausalLM.from_pretrained(base_id, dtype=torch.float32, use_kernels=False)
        model = PeftModel.from_pretrained(base, str(adapter_dir))
        model.eval()

        text = tok.apply_chat_template(
            [
                {"role": "system", "content": QA_SYSTEM_PROMPT},
                {"role": "user", "content": user_prompt},
            ],
            tokenize=False,
            add_generation_prompt=True,
        )
        inputs = tok(text, return_tensors="pt", truncation=True, max_length=self.n_ctx)
        with torch.no_grad():
            out_ids = model.generate(
                **inputs,
                max_new_tokens=max_tokens,
                do_sample=False,
                pad_token_id=tok.eos_token_id,
            )
        gen = out_ids[0][inputs["input_ids"].shape[1] :]
        return tok.decode(gen, skip_special_tokens=True).strip()

    def _generate_extractive_fallback(self, hits: list[SearchHit]) -> str:
        top = hits[0]
        body_lines = top.text.splitlines()[1:7]
        snippet = "\n".join(body_lines).strip()
        return f"From [{top.title}]({top.path}) ({top.section}):\n\n{snippet}\n\nSources: [{top.title}]({top.path})"


class OrbitalQAEngine:
    """High-level CPU-ready search and grounded QA engine."""

    def __init__(self, paths: ProjectPaths, *, num_threads: int | None = None) -> None:
        self.paths = paths
        self.retriever = HybridRetriever(
            paths.index_db,
            paths.retriever_dir,
            paths.reranker_dir,
            num_threads=num_threads,
        )
        self.generator: GroundedGenerator | None = None
        self.num_threads = num_threads

    def search(
        self,
        query: str,
        *,
        top_k: int = 5,
        section: str | None = None,
        use_reranker: bool = True,
    ) -> list[SearchHit]:
        return self.retriever.search(query, top_k=top_k, section=section, use_reranker=use_reranker)

    def ask(
        self,
        question: str,
        *,
        top_k: int = 5,
        section: str | None = None,
        max_tokens: int = 384,
    ) -> AnswerResult:
        t0 = time.perf_counter()
        hits = self.retriever.search(question, top_k=top_k, section=section, use_reranker=True)
        retrieval_ms = (time.perf_counter() - t0) * 1000.0

        if self.generator is None:
            self.generator = GroundedGenerator(self.paths, num_threads=self.num_threads)

        t1 = time.perf_counter()
        answer = self.generator.generate(question, hits, max_tokens=max_tokens)
        generation_ms = (time.perf_counter() - t1) * 1000.0

        return AnswerResult(
            question=question,
            answer=answer,
            hits=tuple(hits),
            retrieval_ms=retrieval_ms,
            generation_ms=generation_ms,
            backend=self.generator.backend,
        )
