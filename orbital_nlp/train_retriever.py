"""GPU contrastive training and INT8 ONNX export for the compact 33M domain retriever."""

from __future__ import annotations

import gc
import json
import math
import random
import shutil
import time
from dataclasses import asdict
from pathlib import Path

import numpy as np
import torch
import torch.nn.functional as F
from onnxruntime.quantization import QuantType, quantize_dynamic
from transformers import AutoModel, AutoTokenizer, get_cosine_schedule_with_warmup

from orbital_nlp.config import (
    PipelineConfig,
    ProjectPaths,
    assert_safe_resources,
    configure_cache_env,
    format_resources,
)
from orbital_nlp.dataset import read_jsonl
from orbital_nlp.eval import RetrievalMetrics, compute_ranking_metrics
from orbital_nlp.index import BGE_QUERY_PREFIX, OnnxBiEncoder


def _encode_torch(
    model: torch.nn.Module,
    tokenizer,
    texts: list[str],
    device: torch.device,
    *,
    is_query: bool,
    max_length: int = 256,
    batch_size: int = 64,
) -> np.ndarray:
    model.eval()
    prefixed = [f"{BGE_QUERY_PREFIX}{t}" for t in texts] if is_query else texts
    out: list[np.ndarray] = []
    with torch.no_grad():
        for start in range(0, len(prefixed), batch_size):
            batch = prefixed[start : start + batch_size]
            toks = tokenizer(
                batch,
                padding=True,
                truncation=True,
                max_length=max_length,
                return_tensors="pt",
            ).to(device)
            with torch.amp.autocast(device_type=device.type, enabled=device.type == "cuda"):
                hidden = model(**toks).last_hidden_state[:, 0, :]
            emb = F.normalize(hidden.float(), p=2, dim=-1).cpu().numpy()
            out.append(emb)
    return np.vstack(out) if out else np.zeros((0, 384), dtype=np.float32)


def evaluate_retriever_torch(
    model: torch.nn.Module,
    tokenizer,
    eval_pairs: list[dict],
    corpus_chunks: list[dict],
    device: torch.device,
    *,
    max_length: int = 256,
) -> RetrievalMetrics:
    if not eval_pairs or not corpus_chunks:
        return RetrievalMetrics(0, len(corpus_chunks), 0.0, 0.0, 0.0, 0.0, 0.0)

    chunk_ids = [c["chunk_id"] for c in corpus_chunks]
    chunk_texts = [c["text"] for c in corpus_chunks]
    queries = [r["query"] for r in eval_pairs]
    gold_ids = [r["chunk_id"] for r in eval_pairs]

    c_vecs = _encode_torch(model, tokenizer, chunk_texts, device, is_query=False, max_length=max_length)
    q_vecs = _encode_torch(model, tokenizer, queries, device, is_query=True, max_length=max_length)

    sims = q_vecs @ c_vecs.T
    k = min(10, len(chunk_ids))
    ranked_all: list[list[str]] = []
    for row in sims:
        top_idx = np.argpartition(-row, k - 1)[:k]
        top_idx = top_idx[np.argsort(-row[top_idx])]
        ranked_all.append([chunk_ids[i] for i in top_idx])

    m = compute_ranking_metrics(ranked_all, gold_ids)
    return RetrievalMetrics(
        queries=m.queries,
        corpus_chunks=len(corpus_chunks),
        recall_at_1=m.recall_at_1,
        recall_at_5=m.recall_at_5,
        recall_at_10=m.recall_at_10,
        mrr_at_10=m.mrr_at_10,
        ndcg_at_10=m.ndcg_at_10,
    )


class _ClsEncoderExportWrapper(torch.nn.Module):
    def __init__(self, base: torch.nn.Module) -> None:
        super().__init__()
        self.base = base

    def forward(
        self,
        input_ids: torch.Tensor,
        attention_mask: torch.Tensor,
        token_type_ids: torch.Tensor,
    ) -> torch.Tensor:
        hidden = self.base(
            input_ids=input_ids,
            attention_mask=attention_mask,
            token_type_ids=token_type_ids,
        ).last_hidden_state[:, 0, :]
        return F.normalize(hidden, p=2, dim=-1)


def export_retriever_onnx_int8(
    pt_dir: Path,
    out_dir: Path,
    *,
    sample_texts: list[str] | None = None,
) -> dict[str, float]:
    """Export trained retriever checkpoint to FP32 ONNX, dynamically quantize to INT8, and verify cosine fidelity."""
    out_dir.mkdir(parents=True, exist_ok=True)
    tokenizer = AutoTokenizer.from_pretrained(str(pt_dir))
    base = AutoModel.from_pretrained(str(pt_dir)).to("cpu").eval()
    wrapper = _ClsEncoderExportWrapper(base).eval()

    dummy = tokenizer(
        ["UW Orbital satellite power budget and EPS design"],
        padding="max_length",
        truncation=True,
        max_length=32,
        return_tensors="pt",
    )
    fp32_path = out_dir / "model_fp32_tmp.onnx"
    int8_path = out_dir / "model_int8.onnx"

    with torch.no_grad():
        torch.onnx.export(
            wrapper,
            (dummy["input_ids"], dummy["attention_mask"], dummy["token_type_ids"]),
            str(fp32_path),
            input_names=["input_ids", "attention_mask", "token_type_ids"],
            output_names=["embedding"],
            dynamic_axes={
                "input_ids": {0: "batch", 1: "seq"},
                "attention_mask": {0: "batch", 1: "seq"},
                "token_type_ids": {0: "batch", 1: "seq"},
                "embedding": {0: "batch"},
            },
            opset_version=17,
            dynamo=False,
        )

    quantize_dynamic(
        model_input=str(fp32_path),
        model_output=str(int8_path),
        weight_type=QuantType.QUInt8,
    )
    tokenizer.save_pretrained(str(out_dir))

    # Verify numerical fidelity between PyTorch FP32 and exported INT8 ONNX before deleting FP32 temp.
    probes = sample_texts or [
        "UW Orbital CSDC-7 CubeSat power budget",
        "RM46L852 microcontroller firmware flashing guide",
        "Attitude determination MEKF magnetometer calibration",
        "Aluminum 6061-T6 chassis machining tolerances",
    ]
    pt_vecs = _encode_torch(base, tokenizer, probes, torch.device("cpu"), is_query=True)
    onnx_enc = OnnxBiEncoder(out_dir)
    onnx_vecs = onnx_enc.encode(probes, is_query=True)
    cos_sims = np.sum(pt_vecs * onnx_vecs, axis=1)
    min_cos = float(np.min(cos_sims))
    mean_cos = float(np.mean(cos_sims))

    if fp32_path.is_file():
        fp32_path.unlink()

    if mean_cos < 0.95:
        raise RuntimeError(
            f"INT8 ONNX retriever cosine fidelity too low ({mean_cos:.4f}); aborting export"
        )

    size_mb = int8_path.stat().st_size / (1024 * 1024)
    return {
        "int8_size_mb": round(size_mb, 2),
        "mean_cosine_vs_fp32": round(mean_cos, 5),
        "min_cosine_vs_fp32": round(min_cos, 5),
    }


def train_retriever(
    paths: ProjectPaths,
    cfg: PipelineConfig | None = None,
    *,
    train_rows: list[dict] | None = None,
    init_from: str | Path | None = None,
    epochs: int = 3,
    batch_size: int = 24,
    lr: float = 2e-5,
    max_length: int = 256,
    temperature: float = 0.05,
    promote_only_if_better: bool = False,
) -> dict:
    """Train compact 33M domain bi-encoder on GPU with in-batch + BM25 hard negatives and export INT8 ONNX."""
    cfg = cfg or PipelineConfig()
    configure_cache_env(paths)
    paths.ensure_dirs()

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    snap = assert_safe_resources(
        paths.artifacts_dir,
        min_vram_gb=2.0 if device.type == "cuda" else None,
        stage="train_retriever",
    )
    print(f"[retriever] Starting on {device} | {format_resources(snap)}", flush=True)

    rows = train_rows if train_rows is not None else read_jsonl(paths.splits_dir / "retriever_train.jsonl")
    val_rows = read_jsonl(paths.splits_dir / "retriever_val.jsonl")
    val_chunks = read_jsonl(paths.splits_dir / "chunks_val.jsonl")
    if not rows:
        raise ValueError("No retriever training rows available; run dataset build first.")

    source_model = str(init_from) if init_from else cfg.retriever_base
    tokenizer = AutoTokenizer.from_pretrained(source_model)
    model = AutoModel.from_pretrained(source_model).to(device)

    baseline_val = evaluate_retriever_torch(model, tokenizer, val_rows, val_chunks, device, max_length=max_length)
    print(
        f"[retriever] Baseline val ({source_model}): "
        f"R@1={baseline_val.recall_at_1:.4f} R@5={baseline_val.recall_at_5:.4f} "
        f"MRR@10={baseline_val.mrr_at_10:.4f} NDCG@10={baseline_val.ndcg_at_10:.4f}",
        flush=True,
    )

    torch.manual_seed(cfg.seed)
    rng = random.Random(cfg.seed)
    optimizer = torch.optim.AdamW(model.parameters(), lr=lr, weight_decay=0.01)
    steps_per_epoch = max(1, math.ceil(len(rows) / batch_size))
    total_steps = steps_per_epoch * epochs
    scheduler = get_cosine_schedule_with_warmup(
        optimizer,
        num_warmup_steps=max(1, int(total_steps * 0.1)),
        num_training_steps=total_steps,
    )
    scaler = torch.amp.GradScaler("cuda", enabled=device.type == "cuda")

    best_score = baseline_val.mrr_at_10
    best_pt_dir = paths.retriever_dir / "checkpoint_best"
    candidate_pt_dir = paths.retriever_dir / "checkpoint_candidate"
    if candidate_pt_dir.exists():
        shutil.rmtree(candidate_pt_dir)
    candidate_pt_dir.mkdir(parents=True, exist_ok=True)
    improved = False

    t_start = time.perf_counter()
    history: list[dict] = []

    for epoch in range(1, epochs + 1):
        model.train()
        shuffled = list(rows)
        rng.shuffle(shuffled)
        running_loss = 0.0

        for step_idx in range(0, len(shuffled), batch_size):
            batch = shuffled[step_idx : step_idx + batch_size]
            if len(batch) < 2:
                continue

            queries = [f"{BGE_QUERY_PREFIX}{r['query']}" for r in batch]
            positives = [r["positive"] for r in batch]
            hard_negs = [r["negative"] for r in batch if r.get("negative")]

            q_tok = tokenizer(
                queries, padding=True, truncation=True, max_length=128, return_tensors="pt"
            ).to(device)
            p_tok = tokenizer(
                positives + hard_negs,
                padding=True,
                truncation=True,
                max_length=max_length,
                return_tensors="pt",
            ).to(device)

            optimizer.zero_grad(set_to_none=True)
            with torch.amp.autocast(device_type=device.type, enabled=device.type == "cuda"):
                q_emb = F.normalize(model(**q_tok).last_hidden_state[:, 0, :], p=2, dim=-1)
                p_emb = F.normalize(model(**p_tok).last_hidden_state[:, 0, :], p=2, dim=-1)
                logits = (q_emb @ p_emb.T) / temperature
                labels = torch.arange(q_emb.size(0), device=device)
                loss = F.cross_entropy(logits, labels)

            scaler.scale(loss).backward()
            scaler.unscale_(optimizer)
            torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            scaler.step(optimizer)
            scaler.update()
            scheduler.step()
            running_loss += float(loss.item())

        avg_loss = running_loss / max(1, steps_per_epoch)
        val_m = evaluate_retriever_torch(model, tokenizer, val_rows, val_chunks, device, max_length=max_length)
        history.append({"epoch": epoch, "train_loss": round(avg_loss, 4), "val": asdict(val_m)})
        print(
            f"[retriever] Epoch {epoch}/{epochs} | loss={avg_loss:.4f} | "
            f"val R@1={val_m.recall_at_1:.4f} R@5={val_m.recall_at_5:.4f} MRR@10={val_m.mrr_at_10:.4f}",
            flush=True,
        )

        if val_m.mrr_at_10 >= best_score or (not promote_only_if_better and not improved):
            best_score = max(best_score, val_m.mrr_at_10)
            improved = True
            model.save_pretrained(str(candidate_pt_dir))
            tokenizer.save_pretrained(str(candidate_pt_dir))

    elapsed = time.perf_counter() - t_start
    del model, optimizer, scheduler
    gc.collect()
    if device.type == "cuda":
        torch.cuda.empty_cache()

    promoted = improved and (not promote_only_if_better or best_score >= baseline_val.mrr_at_10 - 0.002)
    export_stats: dict[str, float] = {}
    if promoted:
        if best_pt_dir.exists():
            shutil.rmtree(best_pt_dir)
        candidate_pt_dir.rename(best_pt_dir)
        sample_qs = [r["query"] for r in val_rows[:12]]
        export_stats = export_retriever_onnx_int8(best_pt_dir, paths.retriever_dir, sample_texts=sample_qs)
        print(
            f"[retriever] Exported INT8 ONNX ({export_stats['int8_size_mb']} MB, "
            f"mean cosine vs FP32 = {export_stats['mean_cosine_vs_fp32']:.5f})",
            flush=True,
        )
    else:
        shutil.rmtree(candidate_pt_dir, ignore_errors=True)
        print("[retriever] Validation did not improve; keeping previous promoted model.", flush=True)

    meta = {
        "base_model": cfg.retriever_base,
        "init_from": source_model,
        "device": str(device),
        "epochs": epochs,
        "train_pairs": len(rows),
        "elapsed_sec": round(elapsed, 2),
        "promoted": promoted,
        "baseline_val": asdict(baseline_val),
        "best_val_mrr10": round(best_score, 4),
        "history": history,
        "onnx_export": export_stats,
    }
    (paths.retriever_dir / "train_meta.json").write_text(json.dumps(meta, indent=2), encoding="utf-8")
    return meta
