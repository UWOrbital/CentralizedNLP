"""GPU training and INT8 ONNX export for the compact 22M Cross-Encoder reranker."""

from __future__ import annotations

import gc
import json
import math
import random
import shutil
import time
from collections import defaultdict
from dataclasses import asdict, dataclass
from pathlib import Path

import numpy as np
import torch
from onnxruntime.quantization import QuantType, quantize_dynamic
from transformers import (
    AutoModelForSequenceClassification,
    AutoTokenizer,
    get_cosine_schedule_with_warmup,
)

from orbital_nlp.config import (
    PipelineConfig,
    ProjectPaths,
    assert_safe_resources,
    configure_cache_env,
    format_resources,
)
from orbital_nlp.dataset import read_jsonl
from orbital_nlp.index import OnnxCrossEncoder


@dataclass(frozen=True)
class RerankMetrics:
    queries: int
    top1_acc: float
    mrr: float
    roc_auc_proxy: float


def _score_pairs_torch(
    model: torch.nn.Module,
    tokenizer,
    pairs: list[tuple[str, str]],
    device: torch.device,
    *,
    max_length: int = 384,
    batch_size: int = 48,
) -> np.ndarray:
    model.eval()
    scores: list[np.ndarray] = []
    with torch.no_grad():
        for start in range(0, len(pairs), batch_size):
            batch = pairs[start : start + batch_size]
            toks = tokenizer(
                [q for q, _ in batch],
                [p for _, p in batch],
                padding=True,
                truncation=True,
                max_length=max_length,
                return_tensors="pt",
            ).to(device)
            with torch.amp.autocast(device_type=device.type, enabled=device.type == "cuda"):
                logits = model(**toks).logits.squeeze(-1)
            scores.append(logits.float().cpu().numpy().reshape(-1))
    return np.concatenate(scores) if scores else np.zeros((0,), dtype=np.float32)


def evaluate_reranker_torch(
    model: torch.nn.Module,
    tokenizer,
    eval_rows: list[dict],
    device: torch.device,
    *,
    max_length: int = 384,
) -> RerankMetrics:
    if not eval_rows:
        return RerankMetrics(0, 0.0, 0.0, 0.0)

    pairs = [(r["query"], r["passage"]) for r in eval_rows]
    preds = _score_pairs_torch(model, tokenizer, pairs, device, max_length=max_length)

    by_query: dict[str, list[tuple[float, float]]] = defaultdict(list)
    for row, pred in zip(eval_rows, preds.tolist(), strict=True):
        by_query[row["query"]].append((pred, float(row["label"])))

    top1 = 0
    mrr = 0.0
    pair_wins = 0
    pair_total = 0
    valid_q = 0

    for items in by_query.values():
        pos_scores = [s for s, lbl in items if lbl >= 0.5]
        neg_scores = [s for s, lbl in items if lbl < 0.5]
        if not pos_scores or not neg_scores:
            continue
        valid_q += 1
        ranked = sorted(items, key=lambda x: x[0], reverse=True)
        if ranked[0][1] >= 0.5:
            top1 += 1
        for rank, (_, lbl) in enumerate(ranked, start=1):
            if lbl >= 0.5:
                mrr += 1.0 / rank
                break
        for ps in pos_scores:
            for ns in neg_scores:
                pair_total += 1
                if ps > ns:
                    pair_wins += 1

    if valid_q == 0:
        return RerankMetrics(0, 0.0, 0.0, 0.0)
    return RerankMetrics(
        queries=valid_q,
        top1_acc=round(top1 / valid_q, 4),
        mrr=round(mrr / valid_q, 4),
        roc_auc_proxy=round(pair_wins / max(1, pair_total), 4),
    )


class _CrossEncoderExportWrapper(torch.nn.Module):
    def __init__(self, base: torch.nn.Module) -> None:
        super().__init__()
        self.base = base

    def forward(
        self,
        input_ids: torch.Tensor,
        attention_mask: torch.Tensor,
        token_type_ids: torch.Tensor,
    ) -> torch.Tensor:
        return self.base(
            input_ids=input_ids,
            attention_mask=attention_mask,
            token_type_ids=token_type_ids,
        ).logits


def export_reranker_onnx_int8(
    pt_dir: Path,
    out_dir: Path,
    *,
    sample_query: str = "UW Orbital CSDC-7 satellite power budget",
    sample_passages: list[str] | None = None,
) -> dict[str, float]:
    out_dir.mkdir(parents=True, exist_ok=True)
    tokenizer = AutoTokenizer.from_pretrained(str(pt_dir))
    base = AutoModelForSequenceClassification.from_pretrained(str(pt_dir)).to("cpu").eval()
    wrapper = _CrossEncoderExportWrapper(base).eval()

    dummy = tokenizer(
        ["power budget"],
        ["CSDC-7 satellite EPS power budget details"],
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
            output_names=["logits"],
            dynamic_axes={
                "input_ids": {0: "batch", 1: "seq"},
                "attention_mask": {0: "batch", 1: "seq"},
                "token_type_ids": {0: "batch", 1: "seq"},
                "logits": {0: "batch"},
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

    passages = sample_passages or [
        "Section: Electrical | Page: CSDC-7 Sat Power Budget\nSolar panels supply peak 12W to EPS.",
        "Section: Business | Page: Merch\nTeam hoodies and black t-shirts ordering timeline.",
        "Section: GNC | Page: Magnetorquer Design\nB-dot detumbling control law and coil dipole.",
        "Section: Mechanical | Page: Fasteners\nM2.5 stainless socket head cap screws torque table.",
    ]
    pt_scores = _score_pairs_torch(
        base, tokenizer, [(sample_query, p) for p in passages], torch.device("cpu")
    )
    onnx_ce = OnnxCrossEncoder(out_dir)
    onnx_scores = onnx_ce.score(sample_query, passages)

    corr = float(np.corrcoef(pt_scores, onnx_scores)[0, 1]) if np.std(pt_scores) > 1e-6 else 1.0
    if fp32_path.is_file():
        fp32_path.unlink()

    if corr < 0.90:
        raise RuntimeError(f"INT8 ONNX reranker score correlation too low ({corr:.4f})")

    return {
        "int8_size_mb": round(int8_path.stat().st_size / (1024 * 1024), 2),
        "pearson_vs_fp32": round(corr, 5),
    }


def train_reranker(
    paths: ProjectPaths,
    cfg: PipelineConfig | None = None,
    *,
    train_rows: list[dict] | None = None,
    init_from: str | Path | None = None,
    epochs: int = 3,
    batch_size: int = 24,
    lr: float = 2e-5,
    max_length: int = 384,
    promote_only_if_better: bool = False,
) -> dict:
    """Fine-tune compact 22M cross-encoder reranker on mined UW Orbital hard negatives and export INT8 ONNX."""
    cfg = cfg or PipelineConfig()
    configure_cache_env(paths)
    paths.ensure_dirs()

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    snap = assert_safe_resources(
        paths.artifacts_dir,
        min_vram_gb=2.0 if device.type == "cuda" else None,
        stage="train_reranker",
    )
    print(f"[reranker] Starting on {device} | {format_resources(snap)}", flush=True)

    rows = train_rows if train_rows is not None else read_jsonl(paths.splits_dir / "reranker_train.jsonl")
    val_rows = read_jsonl(paths.splits_dir / "reranker_val.jsonl")
    if not rows:
        raise ValueError("No reranker training rows available; run dataset build first.")

    # Cap per-epoch rows if corpus grows very large so overnight runtime stays crisp and predictable.
    rng = random.Random(cfg.seed)
    if len(rows) > 18_000:
        rows = rng.sample(rows, 18_000)

    source_model = str(init_from) if init_from else cfg.reranker_base
    tokenizer = AutoTokenizer.from_pretrained(source_model)
    model = AutoModelForSequenceClassification.from_pretrained(source_model, num_labels=1).to(device)

    baseline_val = evaluate_reranker_torch(model, tokenizer, val_rows, device, max_length=max_length)
    print(
        f"[reranker] Baseline val ({source_model}): "
        f"Top1={baseline_val.top1_acc:.4f} MRR={baseline_val.mrr:.4f} AUC={baseline_val.roc_auc_proxy:.4f}",
        flush=True,
    )

    torch.manual_seed(cfg.seed)
    pos_count = sum(1 for r in rows if float(r["label"]) >= 0.5)
    neg_count = max(1, len(rows) - pos_count)
    pos_weight = torch.tensor([min(4.0, neg_count / max(1, pos_count))], device=device)
    loss_fn = torch.nn.BCEWithLogitsLoss(pos_weight=pos_weight)

    optimizer = torch.optim.AdamW(model.parameters(), lr=lr, weight_decay=0.01)
    steps_per_epoch = max(1, math.ceil(len(rows) / batch_size))
    total_steps = steps_per_epoch * epochs
    scheduler = get_cosine_schedule_with_warmup(
        optimizer,
        num_warmup_steps=max(1, int(total_steps * 0.1)),
        num_training_steps=total_steps,
    )
    scaler = torch.amp.GradScaler("cuda", enabled=device.type == "cuda")

    best_score = baseline_val.mrr
    best_pt_dir = paths.reranker_dir / "checkpoint_best"
    candidate_pt_dir = paths.reranker_dir / "checkpoint_candidate"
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
            toks = tokenizer(
                [r["query"] for r in batch],
                [r["passage"] for r in batch],
                padding=True,
                truncation=True,
                max_length=max_length,
                return_tensors="pt",
            ).to(device)
            labels = torch.tensor([float(r["label"]) for r in batch], device=device)

            optimizer.zero_grad(set_to_none=True)
            with torch.amp.autocast(device_type=device.type, enabled=device.type == "cuda"):
                logits = model(**toks).logits.squeeze(-1)
                loss = loss_fn(logits, labels)

            scaler.scale(loss).backward()
            scaler.unscale_(optimizer)
            torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            scaler.step(optimizer)
            scaler.update()
            scheduler.step()
            running_loss += float(loss.item())

        avg_loss = running_loss / max(1, steps_per_epoch)
        val_m = evaluate_reranker_torch(model, tokenizer, val_rows, device, max_length=max_length)
        history.append({"epoch": epoch, "train_loss": round(avg_loss, 4), "val": asdict(val_m)})
        print(
            f"[reranker] Epoch {epoch}/{epochs} | loss={avg_loss:.4f} | "
            f"val Top1={val_m.top1_acc:.4f} MRR={val_m.mrr:.4f} AUC={val_m.roc_auc_proxy:.4f}",
            flush=True,
        )

        if val_m.mrr >= best_score or (not promote_only_if_better and not improved):
            best_score = max(best_score, val_m.mrr)
            improved = True
            model.save_pretrained(str(candidate_pt_dir))
            tokenizer.save_pretrained(str(candidate_pt_dir))

    elapsed = time.perf_counter() - t_start
    del model, optimizer, scheduler
    gc.collect()
    if device.type == "cuda":
        torch.cuda.empty_cache()

    promoted = improved and (not promote_only_if_better or best_score >= baseline_val.mrr - 0.002)
    export_stats: dict[str, float] = {}
    if promoted:
        if best_pt_dir.exists():
            shutil.rmtree(best_pt_dir)
        candidate_pt_dir.rename(best_pt_dir)
        export_stats = export_reranker_onnx_int8(best_pt_dir, paths.reranker_dir)
        print(
            f"[reranker] Exported INT8 ONNX ({export_stats['int8_size_mb']} MB, "
            f"pearson vs FP32 = {export_stats['pearson_vs_fp32']:.5f})",
            flush=True,
        )
    else:
        shutil.rmtree(candidate_pt_dir, ignore_errors=True)
        print("[reranker] Validation did not improve; keeping previous promoted model.", flush=True)

    meta = {
        "base_model": cfg.reranker_base,
        "init_from": source_model,
        "device": str(device),
        "epochs": epochs,
        "train_rows": len(rows),
        "elapsed_sec": round(elapsed, 2),
        "promoted": promoted,
        "baseline_val": asdict(baseline_val),
        "best_val_mrr": round(best_score, 4),
        "history": history,
        "onnx_export": export_stats,
    }
    (paths.reranker_dir / "train_meta.json").write_text(json.dumps(meta, indent=2), encoding="utf-8")
    return meta
