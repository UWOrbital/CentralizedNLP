"""CPU-optimized ONNX encoders and incremental SQLite FTS5 + vector index."""

from __future__ import annotations

import json
import os
import sqlite3
import time
from dataclasses import dataclass
from pathlib import Path

import numpy as np
import onnxruntime as ort
from tokenizers import Tokenizer

from orbital_nlp.config import PipelineConfig
from orbital_nlp.corpus import Chunk, NotionDoc, chunk_document, load_notion_corpus

BGE_QUERY_PREFIX = "Represent this sentence for searching relevant passages: "


def _cpu_ort_options(num_threads: int | None = None) -> ort.SessionOptions:
    opts = ort.SessionOptions()
    cores = max(1, (os.cpu_count() or 4) // 2)
    opts.intra_op_num_threads = num_threads or min(cores, 6)
    opts.inter_op_num_threads = 1
    opts.graph_optimization_level = ort.GraphOptimizationLevel.ORT_ENABLE_ALL
    return opts


class OnnxBiEncoder:
    """Lightweight INT8/FP32 ONNX bi-encoder running with zero PyTorch dependency."""

    def __init__(self, model_dir: Path, *, max_length: int = 256, num_threads: int | None = None) -> None:
        onnx_path = model_dir / "model_int8.onnx"
        if not onnx_path.is_file():
            onnx_path = model_dir / "model.onnx"
        tok_path = model_dir / "tokenizer.json"
        if not onnx_path.is_file() or not tok_path.is_file():
            raise FileNotFoundError(f"ONNX retriever artifacts missing in {model_dir}")

        self.model_path = onnx_path
        self.max_length = max_length
        self.tokenizer = Tokenizer.from_file(str(tok_path))
        self.tokenizer.enable_truncation(max_length=max_length)
        self.tokenizer.enable_padding(pad_id=0, pad_token="[PAD]")
        self.session = ort.InferenceSession(
            str(onnx_path),
            sess_options=_cpu_ort_options(num_threads),
            providers=["CPUExecutionProvider"],
        )
        self.input_names = {inp.name for inp in self.session.get_inputs()}

    def encode(
        self,
        texts: list[str],
        *,
        is_query: bool = False,
        batch_size: int = 32,
    ) -> np.ndarray:
        if not texts:
            return np.zeros((0, 384), dtype=np.float32)

        prefixed = [f"{BGE_QUERY_PREFIX}{t}" for t in texts] if is_query else texts
        batches: list[np.ndarray] = []

        for start in range(0, len(prefixed), batch_size):
            batch = prefixed[start : start + batch_size]
            encs = self.tokenizer.encode_batch(batch)
            input_ids = np.array([e.ids for e in encs], dtype=np.int64)
            attn_mask = np.array([e.attention_mask for e in encs], dtype=np.int64)

            feeds: dict[str, np.ndarray] = {
                "input_ids": input_ids,
                "attention_mask": attn_mask,
            }
            if "token_type_ids" in self.input_names:
                feeds["token_type_ids"] = np.array([e.type_ids for e in encs], dtype=np.int64)

            outputs = self.session.run(None, feeds)
            hidden = outputs[0]
            if hidden.ndim == 3:
                # BGE uses CLS pooling (index 0) followed by L2 normalization.
                vec = hidden[:, 0, :].astype(np.float32)
            else:
                vec = hidden.astype(np.float32)

            norms = np.linalg.norm(vec, axis=1, keepdims=True)
            vec = vec / np.maximum(norms, 1e-12)
            batches.append(vec)

        return np.vstack(batches)


class OnnxCrossEncoder:
    """Lightweight INT8/FP32 ONNX cross-encoder reranker running on CPU."""

    def __init__(self, model_dir: Path, *, max_length: int = 256, num_threads: int | None = None) -> None:
        onnx_path = model_dir / "model_int8.onnx"
        if not onnx_path.is_file():
            onnx_path = model_dir / "model.onnx"
        tok_path = model_dir / "tokenizer.json"
        if not onnx_path.is_file() or not tok_path.is_file():
            raise FileNotFoundError(f"ONNX reranker artifacts missing in {model_dir}")

        self.model_path = onnx_path
        self.max_length = max_length
        self.tokenizer = Tokenizer.from_file(str(tok_path))
        self.tokenizer.enable_truncation(max_length=max_length)
        self.tokenizer.enable_padding(pad_id=0, pad_token="[PAD]")
        self.session = ort.InferenceSession(
            str(onnx_path),
            sess_options=_cpu_ort_options(num_threads),
            providers=["CPUExecutionProvider"],
        )
        self.input_names = {inp.name for inp in self.session.get_inputs()}

    def score(self, query: str, passages: list[str], *, batch_size: int = 16) -> np.ndarray:
        if not passages:
            return np.zeros((0,), dtype=np.float32)

        scores: list[np.ndarray] = []
        for start in range(0, len(passages), batch_size):
            batch = [(query, p) for p in passages[start : start + batch_size]]
            encs = self.tokenizer.encode_batch(batch)
            feeds: dict[str, np.ndarray] = {
                "input_ids": np.array([e.ids for e in encs], dtype=np.int64),
                "attention_mask": np.array([e.attention_mask for e in encs], dtype=np.int64),
            }
            if "token_type_ids" in self.input_names:
                feeds["token_type_ids"] = np.array([e.type_ids for e in encs], dtype=np.int64)

            logits = self.session.run(None, feeds)[0].astype(np.float32)
            if logits.ndim == 2:
                logits = logits[:, 0]
            scores.append(logits.reshape(-1))

        return np.concatenate(scores)


@dataclass(frozen=True)
class SyncDiff:
    added: int
    updated: int
    deleted: int
    unchanged: int
    total_chunks: int
    elapsed_sec: float
    changed_docs: tuple[NotionDoc, ...]
    deleted_ids: frozenset[str]


SCHEMA_SQL = """
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS documents (
    notion_id TEXT PRIMARY KEY,
    path TEXT NOT NULL,
    title TEXT NOT NULL,
    section TEXT NOT NULL,
    notion_url TEXT NOT NULL,
    kind TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    updated_at REAL NOT NULL
);

CREATE TABLE IF NOT EXISTS chunks (
    rowid INTEGER PRIMARY KEY AUTOINCREMENT,
    chunk_id TEXT UNIQUE NOT NULL,
    notion_id TEXT NOT NULL REFERENCES documents(notion_id) ON DELETE CASCADE,
    chunk_idx INTEGER NOT NULL,
    section TEXT NOT NULL,
    title TEXT NOT NULL,
    path TEXT NOT NULL,
    notion_url TEXT NOT NULL,
    kind TEXT NOT NULL,
    heading TEXT NOT NULL,
    text TEXT NOT NULL,
    out_links_json TEXT NOT NULL,
    dim INTEGER NOT NULL,
    embedding BLOB NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_chunks_notion ON chunks(notion_id);
CREATE INDEX IF NOT EXISTS idx_chunks_section ON chunks(section);

CREATE VIRTUAL TABLE IF NOT EXISTS chunks_fts USING fts5(
    title,
    section,
    heading,
    text,
    content='chunks',
    content_rowid='rowid',
    tokenize='porter unicode61'
);

CREATE TRIGGER IF NOT EXISTS chunks_ai AFTER INSERT ON chunks BEGIN
    INSERT INTO chunks_fts(rowid, title, section, heading, text)
    VALUES (new.rowid, new.title, new.section, new.heading, new.text);
END;

CREATE TRIGGER IF NOT EXISTS chunks_ad AFTER DELETE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, title, section, heading, text)
    VALUES ('delete', old.rowid, old.title, old.section, old.heading, old.text);
END;
"""


def open_index_db(db_path: Path) -> sqlite3.Connection:
    db_path.parent.mkdir(parents=True, exist_ok=True)
    conn = sqlite3.connect(str(db_path))
    conn.executescript(SCHEMA_SQL)
    return conn


def _delete_document(conn: sqlite3.Connection, notion_id: str) -> None:
    conn.execute("DELETE FROM chunks WHERE notion_id = ?", (notion_id,))
    conn.execute("DELETE FROM documents WHERE notion_id = ?", (notion_id,))


def _upsert_document_chunks(
    conn: sqlite3.Connection,
    doc: NotionDoc,
    chunks: list[Chunk],
    vecs: np.ndarray,
    now_ts: float,
) -> None:
    _delete_document(conn, doc.notion_id)
    conn.execute(
        """
        INSERT INTO documents(notion_id, path, title, section, notion_url, kind, content_hash, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        """,
        (
            doc.notion_id,
            doc.path,
            doc.title,
            doc.section,
            doc.notion_url,
            doc.kind,
            doc.content_hash,
            now_ts,
        ),
    )
    rows = []
    for ch, vec in zip(chunks, vecs, strict=True):
        f16 = np.asarray(vec, dtype=np.float16)
        rows.append(
            (
                ch.chunk_id,
                ch.notion_id,
                ch.chunk_idx,
                ch.section,
                ch.title,
                ch.path,
                ch.notion_url,
                ch.kind,
                ch.heading,
                ch.text,
                json.dumps(list(ch.out_links)),
                int(f16.shape[0]),
                f16.tobytes(),
            )
        )
    conn.executemany(
        """
        INSERT INTO chunks(
            chunk_id, notion_id, chunk_idx, section, title, path,
            notion_url, kind, heading, text, out_links_json, dim, embedding
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        """,
        rows,
    )


def sync_index(
    notion_dir: Path,
    db_path: Path,
    encoder: OnnxBiEncoder,
    cfg: PipelineConfig | None = None,
    *,
    force_rebuild: bool = False,
    batch_size: int = 32,
) -> SyncDiff:
    """Incrementally sync notiondata/ into SQLite FTS5 + float16 vector store using content hashes."""
    cfg = cfg or PipelineConfig()
    t0 = time.perf_counter()
    docs = load_notion_corpus(notion_dir, cfg)
    model_sig = f"{encoder.model_path.name}:{encoder.model_path.stat().st_mtime_ns}"

    conn = open_index_db(db_path)
    try:
        stored_sig_row = conn.execute(
            "SELECT value FROM meta WHERE key = 'encoder_sig'"
        ).fetchone()
        if force_rebuild or (stored_sig_row and stored_sig_row[0] != model_sig):
            conn.execute("DELETE FROM chunks")
            conn.execute("DELETE FROM documents")
            conn.commit()

        existing: dict[str, str] = dict(
            conn.execute("SELECT notion_id, content_hash FROM documents").fetchall()
        )
        current_ids = {d.notion_id for d in docs}
        deleted_ids = frozenset(existing.keys() - current_ids)

        added_docs: list[NotionDoc] = []
        updated_docs: list[NotionDoc] = []
        unchanged = 0
        for d in docs:
            prev_hash = existing.get(d.notion_id)
            if prev_hash is None:
                added_docs.append(d)
            elif prev_hash != d.content_hash:
                updated_docs.append(d)
            else:
                unchanged += 1

        for nid in deleted_ids:
            _delete_document(conn, nid)

        to_embed = added_docs + updated_docs
        now_ts = time.time()

        # Process in bounded doc batches to keep memory flat on low-RAM hardware.
        doc_batch_size = 64
        for start in range(0, len(to_embed), doc_batch_size):
            batch_docs = to_embed[start : start + doc_batch_size]
            doc_chunk_pairs: list[tuple[NotionDoc, list[Chunk]]] = []
            flat_texts: list[str] = []
            for d in batch_docs:
                dchunks = chunk_document(d, cfg)
                if dchunks:
                    doc_chunk_pairs.append((d, dchunks))
                    flat_texts.extend(c.text for c in dchunks)
                else:
                    # Record 0-chunk docs so unchanged stubs do not look newly added on every sync.
                    _upsert_document_chunks(conn, d, [], np.zeros((0, 0), dtype=np.float32), now_ts)

            if flat_texts:
                vecs = encoder.encode(flat_texts, is_query=False, batch_size=batch_size)
                offset = 0
                for d, dchunks in doc_chunk_pairs:
                    n = len(dchunks)
                    _upsert_document_chunks(conn, d, dchunks, vecs[offset : offset + n], now_ts)
                    offset += n
            conn.commit()

        conn.execute(
            "INSERT OR REPLACE INTO meta(key, value) VALUES ('encoder_sig', ?)",
            (model_sig,),
        )
        conn.execute(
            "INSERT OR REPLACE INTO meta(key, value) VALUES ('excluded_sections', ?)",
            (json.dumps(list(cfg.excluded_sections)),),
        )
        conn.execute(
            "INSERT OR REPLACE INTO meta(key, value) VALUES ('last_synced_at', ?)",
            (f"{now_ts:.0f}",),
        )
        conn.commit()

        total_chunks = int(conn.execute("SELECT COUNT(*) FROM chunks").fetchone()[0])
    finally:
        conn.close()

    return SyncDiff(
        added=len(added_docs),
        updated=len(updated_docs),
        deleted=len(deleted_ids),
        unchanged=unchanged,
        total_chunks=total_chunks,
        elapsed_sec=time.perf_counter() - t0,
        changed_docs=tuple(to_embed),
        deleted_ids=deleted_ids,
    )


def pending_retrain_ids(db_path: Path) -> set[str]:
    """Return notion_ids added or updated in the index since the last completed train/retrain."""
    if not db_path.is_file():
        return set()
    conn = sqlite3.connect(str(db_path))
    try:
        row = conn.execute("SELECT value FROM meta WHERE key = 'last_retrained_at'").fetchone()
        if not row:
            return set()
        cutoff = float(row[0])
        rows = conn.execute(
            "SELECT notion_id FROM documents WHERE updated_at > ?",
            (cutoff,),
        ).fetchall()
        return {str(r[0]) for r in rows}
    finally:
        conn.close()


def mark_retrained(db_path: Path, ts: float | None = None) -> None:
    """Record the latest completed train/retrain watermark in index metadata."""
    if not db_path.is_file():
        return
    stamp = f"{(time.time() if ts is None else ts):.6f}"
    conn = sqlite3.connect(str(db_path))
    try:
        conn.execute(
            "INSERT OR REPLACE INTO meta(key, value) VALUES ('last_retrained_at', ?)",
            (stamp,),
        )
        conn.commit()
    finally:
        conn.close()


def index_stats(db_path: Path) -> dict[str, object]:
    if not db_path.is_file():
        return {"exists": False}
    conn = sqlite3.connect(str(db_path))
    try:
        docs = int(conn.execute("SELECT COUNT(*) FROM documents").fetchone()[0])
        chunks = int(conn.execute("SELECT COUNT(*) FROM chunks").fetchone()[0])
        by_sec = dict(
            conn.execute(
                "SELECT section, COUNT(*) FROM documents GROUP BY section ORDER BY section"
            ).fetchall()
        )
        meta = dict(conn.execute("SELECT key, value FROM meta").fetchall())
    finally:
        conn.close()
    return {
        "exists": True,
        "db_mb": round(db_path.stat().st_size / (1024 * 1024), 2),
        "documents": docs,
        "chunks": chunks,
        "by_section": by_sec,
        "meta": meta,
    }
