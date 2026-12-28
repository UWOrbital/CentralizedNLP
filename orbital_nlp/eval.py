"""Held-out test set evaluation and CPU latency/footprint benchmark for UW Orbital NLP."""

from __future__ import annotations

import gc
import json
import math
import re
import statistics
import subprocess
import sys
import time
from dataclasses import asdict, dataclass
from pathlib import Path

import numpy as np

from orbital_nlp.config import (
    GGUF_FILENAME,
    PipelineConfig,
    ProjectPaths,
    configure_cache_env,
)
from orbital_nlp.corpus import Chunk
from orbital_nlp.dataset import SimpleBM25, read_jsonl
from orbital_nlp.engine import GroundedGenerator, HybridRetriever, SearchHit
from orbital_nlp.index import OnnxBiEncoder, OnnxCrossEncoder, index_stats

CITATION_RE = re.compile(r"\[[^\]]+\]\([^)]+\)")
REFUSAL_RE = re.compile(
    r"(?:not enough information|do not have enough information|don't have enough information|cannot answer|not mentioned|does not contain)",
    re.IGNORECASE,
)


@dataclass(frozen=True)
class RetrievalMetrics:
    queries: int
    corpus_chunks: int
    recall_at_1: float
    recall_at_5: float
    recall_at_10: float
    mrr_at_10: float
    ndcg_at_10: float


def compute_ranking_metrics(
    ranked_ids_per_query: list[list[str]],
    gold_ids: list[str],
) -> RetrievalMetrics:
    n = len(gold_ids)
    if n == 0:
        return RetrievalMetrics(0, 0, 0.0, 0.0, 0.0, 0.0, 0.0)

    r1 = r5 = r10 = 0
    mrr = ndcg = 0.0
    for ranked, gold in zip(ranked_ids_per_query, gold_ids, strict=True):
        top10 = ranked[:10]
        if gold in top10:
            rank = top10.index(gold) + 1
            if rank == 1:
                r1 += 1
            if rank <= 5:
                r5 += 1
            r10 += 1
            mrr += 1.0 / rank
            ndcg += 1.0 / math.log2(rank + 1)

    return RetrievalMetrics(
        queries=n,
        corpus_chunks=0,
        recall_at_1=round(r1 / n, 4),
        recall_at_5=round(r5 / n, 4),
        recall_at_10=round(r10 / n, 4),
        mrr_at_10=round(mrr / n, 4),
        ndcg_at_10=round(ndcg / n, 4),
    )


def _to_chunk_objs(rows: list[dict]) -> list[Chunk]:
    return [
        Chunk(
            chunk_id=r["chunk_id"],
            notion_id=r["notion_id"],
            chunk_idx=int(r["chunk_idx"]),
            section=r["section"],
            title=r["title"],
            path=r["path"],
            notion_url=r.get("notion_url", ""),
            kind=r.get("kind", "page"),
            heading=r.get("heading", r["title"]),
            text=r["text"],
            raw_body=r["text"],
        )
        for r in rows
    ]


def _eval_dense_matrix(
    q_vecs: np.ndarray,
    c_vecs: np.ndarray,
    chunk_ids: list[str],
    gold_ids: list[str],
) -> tuple[dict, list[list[int]]]:
    sims = q_vecs @ c_vecs.T
    k = min(20, len(chunk_ids))
    ranked_indices: list[list[int]] = []
    ranked_ids: list[list[str]] = []
    for row in sims:
        top_idx = np.argpartition(-row, k - 1)[:k]
        top_idx = top_idx[np.argsort(-row[top_idx])]
        idx_list = [int(i) for i in top_idx]
        ranked_indices.append(idx_list)
        ranked_ids.append([chunk_ids[i] for i in idx_list])
    m = compute_ranking_metrics(ranked_ids, gold_ids)
    out = asdict(m)
    out["corpus_chunks"] = len(chunk_ids)
    return out, ranked_indices


def _eval_base_biencoder_cpu(
    base_model_id: str,
    queries: list[str],
    chunk_texts: list[str],
    chunk_ids: list[str],
    gold_ids: list[str],
) -> dict:
    import torch
    from transformers import AutoModel, AutoTokenizer

    from orbital_nlp.train_retriever import _encode_torch

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    tok = AutoTokenizer.from_pretrained(base_model_id)
    model = AutoModel.from_pretrained(base_model_id).to(device)
    c_vecs = _encode_torch(model, tok, chunk_texts, device, is_query=False)
    q_vecs = _encode_torch(model, tok, queries, device, is_query=True)
    metrics, _ = _eval_dense_matrix(q_vecs, c_vecs, chunk_ids, gold_ids)

    del model
    gc.collect()
    if device.type == "cuda":
        torch.cuda.empty_cache()
    return metrics


def _eval_base_reranker(
    base_reranker_id: str,
    queries: list[str],
    candidate_indices: list[list[int]],
    chunk_texts: list[str],
    chunk_ids: list[str],
    gold_ids: list[str],
) -> dict:
    import torch
    from transformers import AutoModelForSequenceClassification, AutoTokenizer

    from orbital_nlp.train_reranker import _score_pairs_torch

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    tok = AutoTokenizer.from_pretrained(base_reranker_id)
    model = AutoModelForSequenceClassification.from_pretrained(base_reranker_id, num_labels=1).to(device)

    ranked_ids: list[list[str]] = []
    for q, cand_idxs in zip(queries, candidate_indices, strict=True):
        pairs = [(q, chunk_texts[i]) for i in cand_idxs]
        scores = _score_pairs_torch(model, tok, pairs, device)
        order = sorted(zip(cand_idxs, scores.tolist(), strict=True), key=lambda x: x[1], reverse=True)
        ranked_ids.append([chunk_ids[i] for i, _ in order])

    del model
    gc.collect()
    if device.type == "cuda":
        torch.cuda.empty_cache()

    m = compute_ranking_metrics(ranked_ids, gold_ids)
    out = asdict(m)
    out["corpus_chunks"] = len(chunk_ids)
    return out


def _eval_grounded_qa_samples(
    paths: ProjectPaths,
    qa_test_rows: list[dict],
    *,
    n_answerable: int = 8,
    n_unanswerable: int = 4,
) -> dict:
    gen = GroundedGenerator(paths)
    ans_rows = [r for r in qa_test_rows if r.get("answerable")][:n_answerable]
    unans_rows = [r for r in qa_test_rows if not r.get("answerable")][:n_unanswerable]

    ans_cited = 0
    ans_gold_cited = 0
    unans_refused = 0
    latencies_ms: list[float] = []
    samples: list[dict] = []

    def _run_one(row: dict) -> tuple[str, float]:
        # Re-use the exact held-out context formatted in the test split.
        dummy_hit = SearchHit(
            chunk_id="eval",
            notion_id=row.get("notion_id", ""),
            section="Eval",
            title=row.get("gold_title", ""),
            path=row.get("gold_path", ""),
            notion_url="",
            heading="",
            text="",
            score=1.0,
        )
        t0 = time.perf_counter()
        if gen.backend == "llama-cpp":
            out = gen._generate_llama_cpp(row["user"], max_tokens=220)
        elif gen.backend == "ollama":
            out = gen._generate_ollama(row["user"], max_tokens=220)
        elif gen.backend == "transformers-cpu":
            out = gen._generate_transformers(row["user"], max_tokens=220)
        else:
            out = gen._generate_extractive_fallback([dummy_hit])
        return out, (time.perf_counter() - t0) * 1000.0

    for r in ans_rows:
        reply, ms = _run_one(r)
        latencies_ms.append(ms)
        has_cit = bool(CITATION_RE.search(reply))
        gold_title = r.get("gold_title", "")
        gold_path = r.get("gold_path", "")
        mentions_gold = bool(
            (gold_path and gold_path in reply)
            or (gold_title and gold_title.lower() in reply.lower())
        )
        if has_cit:
            ans_cited += 1
        if mentions_gold:
            ans_gold_cited += 1
        samples.append(
            {
                "question": r["question"],
                "answerable": True,
                "gold_path": gold_path,
                "has_citation": has_cit,
                "mentions_gold": mentions_gold,
                "latency_ms": round(ms, 1),
                "reply_preview": reply[:260],
            }
        )

    for r in unans_rows:
        reply, ms = _run_one(r)
        latencies_ms.append(ms)
        refused = bool(REFUSAL_RE.search(reply))
        if refused:
            unans_refused += 1
        samples.append(
            {
                "question": r["question"],
                "answerable": False,
                "refused_correctly": refused,
                "latency_ms": round(ms, 1),
                "reply_preview": reply[:260],
            }
        )

    return {
        "backend": gen.backend,
        "answerable_tested": len(ans_rows),
        "citation_rate": round(ans_cited / max(1, len(ans_rows)), 4),
        "gold_source_match_rate": round(ans_gold_cited / max(1, len(ans_rows)), 4),
        "unanswerable_tested": len(unans_rows),
        "refusal_accuracy": round(unans_refused / max(1, len(unans_rows)), 4),
        "median_gen_ms": round(statistics.median(latencies_ms), 1) if latencies_ms else 0.0,
        "samples": samples,
    }


def _benchmark_clean_cpu_rss_mb(paths: ProjectPaths, sample_query: str) -> dict[str, float]:
    """Measure clean CPU-only runtime RSS in a fresh subprocess without PyTorch loaded."""
    code = (
        "import json, psutil, os\n"
        "from pathlib import Path\n"
        "from orbital_nlp.config import ProjectPaths\n"
        "from orbital_nlp.engine import OrbitalQAEngine\n"
        f"paths = ProjectPaths.resolve(Path({str(paths.root)!r}))\n"
        "eng = OrbitalQAEngine(paths)\n"
        f"eng.search({sample_query!r}, top_k=5, use_reranker=True)\n"
        "search_rss = psutil.Process(os.getpid()).memory_info().rss / (1024 * 1024)\n"
        f"eng.ask({sample_query!r}, top_k=5, max_tokens=32)\n"
        "ask_rss = psutil.Process(os.getpid()).memory_info().rss / (1024 * 1024)\n"
        "print(json.dumps({'search_rss_mb': round(search_rss, 1), 'ask_rss_mb': round(ask_rss, 1)}))\n"
    )
    proc = subprocess.run(
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        timeout=180,
        check=False,
    )
    if proc.returncode == 0 and proc.stdout.strip():
        return json.loads(proc.stdout.strip().splitlines()[-1])
    return {}


def _file_mb(path: Path) -> float:
    return round(path.stat().st_size / (1024 * 1024), 2) if path.is_file() else 0.0


def run_evaluation(
    paths: ProjectPaths,
    cfg: PipelineConfig | None = None,
    *,
    include_base_comparison: bool = True,
    include_qa_eval: bool = True,
) -> dict:
    """Evaluate all trained components strictly on held-out test pages and measure CPU latency/footprint."""
    cfg = cfg or PipelineConfig()
    configure_cache_env(paths)

    test_chunks_raw = read_jsonl(paths.splits_dir / "chunks_test.jsonl")
    test_ret_rows = read_jsonl(paths.splits_dir / "retriever_test.jsonl")
    test_qa_rows = read_jsonl(paths.splits_dir / "qa_test.jsonl")
    if not test_chunks_raw or not test_ret_rows:
        raise FileNotFoundError(
            f"Held-out test split files not found in {paths.splits_dir}. Run `orbital-nlp train` first."
        )

    chunk_objs = _to_chunk_objs(test_chunks_raw)
    chunk_ids = [c.chunk_id for c in chunk_objs]
    chunk_texts = [c.text for c in chunk_objs]
    queries = [r["query"] for r in test_ret_rows]
    gold_ids = [r["chunk_id"] for r in test_ret_rows]

    print(
        f"[eval] Evaluating on {len(queries)} held-out test queries across {len(chunk_objs)} unseen chunks...",
        flush=True,
    )

    # 1. Pure BM25 baseline on held-out test corpus.
    bm25 = SimpleBM25(chunk_objs)
    bm25_ranked_idx: list[list[int]] = []
    bm25_ranked_ids: list[list[str]] = []
    for q in queries:
        res = bm25.search(q, top_k=20)
        bm25_ranked_idx.append([i for i, _ in res])
        bm25_ranked_ids.append([chunk_ids[i] for i, _ in res])
    bm25_metrics = asdict(compute_ranking_metrics(bm25_ranked_ids, gold_ids))
    bm25_metrics["corpus_chunks"] = len(chunk_ids)

    # 2. Untrained Base Bi-Encoder baseline (before domain training).
    base_bi_metrics = (
        _eval_base_biencoder_cpu(cfg.retriever_base, queries, chunk_texts, chunk_ids, gold_ids)
        if include_base_comparison
        else {}
    )

    # 3. Trained INT8 ONNX Bi-Encoder on CPU.
    trained_bi = OnnxBiEncoder(paths.retriever_dir)
    c_vecs = trained_bi.encode(chunk_texts, is_query=False)
    q_vecs = trained_bi.encode(queries, is_query=True)
    sim_matrix = q_vecs @ c_vecs.T
    trained_bi_metrics, vec_ranked_idx = _eval_dense_matrix(q_vecs, c_vecs, chunk_ids, gold_ids)

    # 4. Hybrid RRF (BM25 + Trained INT8 ONNX Bi-Encoder, matching HybridRetriever weights).
    hybrid_candidates: list[list[int]] = []
    hybrid_bm25_ranks: list[dict[int, int]] = []
    hybrid_ranked_ids: list[list[str]] = []
    for b_idx, v_idx in zip(bm25_ranked_idx, vec_ranked_idx, strict=True):
        b_rank = {ci: r for r, ci in enumerate(b_idx, start=1)}
        v_rank = {ci: r for r, ci in enumerate(v_idx, start=1)}
        fused: dict[int, float] = {}
        for ci in set(b_idx) | set(v_idx):
            sc = (0.20 / (60 + b_rank[ci]) if ci in b_rank else 0.0) + (
                1.00 / (60 + v_rank[ci]) if ci in v_rank else 0.0
            )
            fused[ci] = sc
        top12 = [ci for ci, _ in sorted(fused.items(), key=lambda x: x[1], reverse=True)[:12]]
        hybrid_candidates.append(top12)
        hybrid_bm25_ranks.append(b_rank)
        hybrid_ranked_ids.append([chunk_ids[i] for i in top12])
    hybrid_metrics = asdict(compute_ranking_metrics(hybrid_ranked_ids, gold_ids))
    hybrid_metrics["corpus_chunks"] = len(chunk_ids)

    # 5. Untrained Base Reranker vs Trained INT8 ONNX Reranker (fused with dense+lexical signals).
    base_rerank_metrics = (
        _eval_base_reranker(
            cfg.reranker_base, queries, hybrid_candidates, chunk_texts, chunk_ids, gold_ids
        )
        if include_base_comparison
        else {}
    )

    trained_ce = OnnxCrossEncoder(paths.reranker_dir)
    reranked_ids: list[list[str]] = []
    for qi, (q, cands, b_rank) in enumerate(
        zip(queries, hybrid_candidates, hybrid_bm25_ranks, strict=True)
    ):
        ce_logits = trained_ce.score(q, [chunk_texts[i] for i in cands])
        ce_probs = 1.0 / (1.0 + np.exp(-np.clip(ce_logits, -20.0, 20.0)))
        scored_cands = []
        for ci, ce_p in zip(cands, ce_probs.tolist(), strict=True):
            v_sim = float(sim_matrix[qi, ci])
            lex_bonus = 0.05 / (1.0 + b_rank[ci] / 10.0) if ci in b_rank else 0.0
            scored_cands.append((ci, 0.25 * ce_p + 0.75 * v_sim + lex_bonus))
        order = sorted(scored_cands, key=lambda x: x[1], reverse=True)
        reranked_ids.append([chunk_ids[i] for i, _ in order])
    trained_rerank_metrics = asdict(compute_ranking_metrics(reranked_ids, gold_ids))
    trained_rerank_metrics["corpus_chunks"] = len(chunk_ids)

    del trained_bi, trained_ce, c_vecs, q_vecs, sim_matrix
    gc.collect()

    # 6. Full-index CPU latency benchmark (strictly CPUExecutionProvider) + clean subprocess RSS.
    cpu_bench: dict[str, float | int] = {}
    if paths.index_db.is_file():
        full_retriever = HybridRetriever(paths.index_db, paths.retriever_dir, paths.reranker_dir)
        sample_qs = queries[:25]
        lat_no_rr: list[float] = []
        lat_with_rr: list[float] = []
        for q in sample_qs:
            t0 = time.perf_counter()
            full_retriever.search(q, top_k=5, use_reranker=False)
            lat_no_rr.append((time.perf_counter() - t0) * 1000.0)

            t1 = time.perf_counter()
            full_retriever.search(q, top_k=5, use_reranker=True)
            lat_with_rr.append((time.perf_counter() - t1) * 1000.0)

        del full_retriever
        gc.collect()

        clean_rss = _benchmark_clean_cpu_rss_mb(paths, sample_qs[0])
        cpu_bench = {
            "queries_benchmarked": len(sample_qs),
            "hybrid_only_median_ms": round(statistics.median(lat_no_rr), 1),
            "hybrid_plus_rerank_median_ms": round(statistics.median(lat_with_rr), 1),
            "hybrid_plus_rerank_p95_ms": round(sorted(lat_with_rr)[int(len(lat_with_rr) * 0.95) - 1], 1),
            "search_rss_mb": clean_rss.get("search_rss_mb", 0.0),
            "ask_rss_mb": clean_rss.get("ask_rss_mb", 0.0),
        }

    # 7. Grounded QA evaluation on held-out answerable + unanswerable test examples.
    qa_eval = (
        _eval_grounded_qa_samples(paths, test_qa_rows)
        if (include_qa_eval and test_qa_rows)
        else {}
    )

    footprint = {
        "retriever_int8_onnx_mb": _file_mb(paths.retriever_dir / "model_int8.onnx"),
        "reranker_int8_onnx_mb": _file_mb(paths.reranker_dir / "model_int8.onnx"),
        "generator_q4_gguf_mb": _file_mb(paths.generator_dir / GGUF_FILENAME),
        "index_db_mb": _file_mb(paths.index_db),
    }
    footprint["total_cpu_runtime_mb"] = round(sum(footprint.values()), 2)

    train_summaries = {}
    for name, d in (
        ("retriever", paths.retriever_dir),
        ("reranker", paths.reranker_dir),
        ("generator", paths.generator_dir),
    ):
        mp = d / "train_meta.json"
        if mp.is_file():
            train_summaries[name] = json.loads(mp.read_text(encoding="utf-8"))

    report = {
        "index": index_stats(paths.index_db),
        "retrieval_test": {
            "bm25": bm25_metrics,
            "base_biencoder": base_bi_metrics,
            "trained_biencoder_int8": trained_bi_metrics,
            "hybrid_rrf": hybrid_metrics,
            "hybrid_plus_base_reranker": base_rerank_metrics,
            "hybrid_plus_trained_reranker_int8": trained_rerank_metrics,
        },
        "qa_test": qa_eval,
        "cpu_benchmark": cpu_bench,
        "runtime_footprint_mb": footprint,
        "training_metadata": train_summaries,
    }

    paths.eval_report_json.write_text(json.dumps(report, indent=2), encoding="utf-8")
    paths.eval_report_md.write_text(_render_eval_markdown(report), encoding="utf-8")
    print(f"[eval] Wrote {paths.eval_report_json} and {paths.eval_report_md}", flush=True)
    return report


def _render_eval_markdown(report: dict) -> str:
    ret = report["retrieval_test"]
    fp = report["runtime_footprint_mb"]
    cpu = report.get("cpu_benchmark", {})
    qa = report.get("qa_test", {})
    idx = report.get("index", {})

    excluded_str = idx.get("meta", {}).get("excluded_sections", '["Private"]')
    lines = [
        "# UW Orbital Notion NLP Evaluation Report",
        "",
        f"- **Indexed corpus:** {idx.get('documents', 0)} documents, {idx.get('chunks', 0)} chunks ({idx.get('db_mb', 0)} MB SQLite FTS5 + float16 vectors)",
        f"- **Excluded sections:** {excluded_str}",
        "",
        "## Held-Out Retrieval Quality (Unseen Pages)",
        "",
        "| Stage | R@1 | R@5 | R@10 | MRR@10 | NDCG@10 |",
        "| :--- | ---: | ---: | ---: | ---: | ---: |",
    ]
    for label, key in (
        ("BM25 only", "bm25"),
        ("Base Bi-Encoder (untrained)", "base_biencoder"),
        ("Trained Bi-Encoder (INT8 ONNX)", "trained_biencoder_int8"),
        ("Hybrid RRF (BM25 + Trained Bi-Encoder)", "hybrid_rrf"),
        ("Hybrid + Base Reranker (untrained)", "hybrid_plus_base_reranker"),
        ("Hybrid + Trained Reranker (INT8 ONNX)", "hybrid_plus_trained_reranker_int8"),
    ):
        m = ret.get(key) or {}
        if not m:
            continue
        lines.append(
            f"| {label} | {m['recall_at_1']:.4f} | {m['recall_at_5']:.4f} | "
            f"{m['recall_at_10']:.4f} | {m['mrr_at_10']:.4f} | {m['ndcg_at_10']:.4f} |"
        )

    lines.extend(
        [
            "",
            "## Ryzen CPU Runtime Footprint & Latency",
            "",
            f"- Retriever INT8 ONNX: **{fp['retriever_int8_onnx_mb']} MB**",
            f"- Reranker INT8 ONNX: **{fp['reranker_int8_onnx_mb']} MB**",
            f"- Generator Q4_K_M GGUF: **{fp['generator_q4_gguf_mb']} MB**",
            f"- Index DB (`index.db`): **{fp['index_db_mb']} MB**",
            f"- **Total runtime bundle:** **{fp['total_cpu_runtime_mb']} MB**",
        ]
    )
    if cpu:
        lines.extend(
            [
                f"- CPU Hybrid retrieval median: **{cpu['hybrid_only_median_ms']} ms**",
                f"- CPU Hybrid + INT8 Rerank median: **{cpu['hybrid_plus_rerank_median_ms']} ms** (p95: {cpu['hybrid_plus_rerank_p95_ms']} ms)",
                f"- Clean CPU Search process RSS (no PyTorch): **{cpu.get('search_rss_mb', 0.0)} MB**",
                f"- Clean CPU Grounded QA process RSS (incl. Q4 GGUF): **{cpu.get('ask_rss_mb', 0.0)} MB**",
            ]
        )

    gen_meta = report.get("training_metadata", {}).get("generator", {})
    if gen_meta or qa:
        lines.extend(["", "## Grounded Generator (LoRA Qwen2.5-1.5B -> Q4_K_M GGUF)", ""])
        if gen_meta:
            b = gen_meta.get("baseline_val", {})
            lines.append(
                f"- Validation loss: **{b.get('val_loss', 'n/a')} -> {gen_meta.get('best_val_loss', 'n/a')}** "
                f"(perplexity **{b.get('val_ppl', 'n/a')} -> {gen_meta.get('best_val_ppl', 'n/a')}**)"
            )
        if qa:
            lines.extend(
                [
                    f"- Active CPU backend: `{qa.get('backend', 'unknown')}`",
                    (
                        f"- Held-out citation rate: **{qa.get('citation_rate', 0.0):.1%}** "
                        f"(gold source match: **{qa.get('gold_source_match_rate', 0.0):.1%}**)"
                    ),
                    f"- Held-out unanswerable refusal accuracy: **{qa.get('refusal_accuracy', 0.0):.1%}**",
                    f"- Median CPU generation latency: **{qa.get('median_gen_ms', 0.0)} ms**",
                ]
            )
    lines.append("")
    return "\n".join(lines)
