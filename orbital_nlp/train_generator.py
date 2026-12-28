"""GPU BF16 LoRA fine-tuning of Qwen2.5-1.5B-Instruct and Q4_K_M GGUF export for Ryzen CPU inference."""

from __future__ import annotations

import ctypes
import gc
import importlib.metadata
import json
import math
import os
import random
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

import torch
from peft import LoraConfig, PeftModel, get_peft_model
from transformers import AutoModelForCausalLM, AutoTokenizer, get_cosine_schedule_with_warmup

from orbital_nlp.config import (
    GGUF_FILENAME,
    PipelineConfig,
    ProjectPaths,
    assert_safe_resources,
    configure_cache_env,
    format_resources,
)
from orbital_nlp.dataset import read_jsonl


def _encode_sft_example(
    tokenizer,
    row: dict,
    max_seq_len: int,
) -> tuple[list[int], list[int]] | None:
    """Tokenize chat example and mask prompt tokens (-100) so loss trains strictly on grounded answers."""
    prompt_msgs = [
        {"role": "system", "content": row["system"]},
        {"role": "user", "content": row["user"]},
    ]
    full_msgs = [
        *prompt_msgs,
        {"role": "assistant", "content": row["assistant"]},
    ]
    prompt_text = tokenizer.apply_chat_template(
        prompt_msgs, tokenize=False, add_generation_prompt=True
    )
    full_text = tokenizer.apply_chat_template(
        full_msgs, tokenize=False, add_generation_prompt=False
    )

    prompt_ids = tokenizer(prompt_text, add_special_tokens=False)["input_ids"]
    full_ids = tokenizer(full_text, add_special_tokens=False)["input_ids"]
    if len(full_ids) <= len(prompt_ids) + 4:
        return None

    # If the context exceeds max_seq_len, trim the middle of the prompt so the assistant answer stays intact.
    if len(full_ids) > max_seq_len:
        ans_ids = full_ids[len(prompt_ids) :]
        budget = max_seq_len - len(ans_ids)
        if budget < 96:
            return None
        trimmed_prompt = prompt_ids[:budget]
        full_ids = trimmed_prompt + ans_ids
        prompt_len = len(trimmed_prompt)
    else:
        prompt_len = len(prompt_ids)

    labels = [-100] * prompt_len + full_ids[prompt_len:]
    return full_ids, labels


def evaluate_generator_loss(
    model: torch.nn.Module,
    encoded_val: list[tuple[list[int], list[int]]],
    device: torch.device,
) -> dict[str, float]:
    if not encoded_val:
        return {"val_loss": 0.0, "val_ppl": 0.0}
    model.eval()
    total_loss = 0.0
    count = 0
    dtype = torch.bfloat16 if (device.type == "cuda" and torch.cuda.is_bf16_supported()) else torch.float16
    with torch.no_grad():
        for input_ids, labels in encoded_val:
            inp = torch.tensor([input_ids], dtype=torch.long, device=device)
            lbl = torch.tensor([labels], dtype=torch.long, device=device)
            with torch.amp.autocast(device_type=device.type, dtype=dtype, enabled=device.type == "cuda"):
                out = model(input_ids=inp, labels=lbl)
            val = float(out.loss.item())
            if math.isfinite(val):
                total_loss += val
                count += 1
    avg = total_loss / max(1, count)
    return {
        "val_loss": round(avg, 4),
        "val_ppl": round(math.exp(min(avg, 20.0)), 3),
    }


def _ensure_hf_to_gguf_converter(tools_dir: Path) -> Path:
    """Return cached official llama.cpp convert_hf_to_gguf.py matched to the installed gguf version."""
    tools_dir.mkdir(parents=True, exist_ok=True)
    dest = tools_dir / "convert_hf_to_gguf.py"
    if dest.is_file() and dest.stat().st_size > 10_000:
        return dest

    urls: list[str] = []
    try:
        ver = importlib.metadata.version("gguf")
        urls.append(f"https://raw.githubusercontent.com/ggml-org/llama.cpp/gguf-v{ver}/convert_hf_to_gguf.py")
    except importlib.metadata.PackageNotFoundError:
        pass
    urls.append("https://raw.githubusercontent.com/ggml-org/llama.cpp/master/convert_hf_to_gguf.py")

    last_err: Exception | None = None
    tmp = dest.with_suffix(".py.tmp")
    for url in urls:
        try:
            with urllib.request.urlopen(url, timeout=60) as resp:
                data = resp.read()
            if len(data) < 10_000:
                raise RuntimeError(f"Unexpectedly small download ({len(data)} bytes) from {url}")
            tmp.write_bytes(data)
            tmp.replace(dest)
            return dest
        except (urllib.error.URLError, TimeoutError, OSError, RuntimeError) as exc:
            last_err = exc
    raise RuntimeError(f"Could not fetch convert_hf_to_gguf.py: {last_err}")


def _quantize_fp16_gguf_to_q4_k_m(fp16_gguf: Path, dest_gguf: Path) -> None:
    """Quantize an FP16 GGUF to Q4_K_M using llama-cpp-python's built-in llama_model_quantize."""
    import llama_cpp

    params = llama_cpp.llama_model_quantize_default_params()
    params.ftype = llama_cpp.LLAMA_FTYPE_MOSTLY_Q4_K_M
    params.nthread = max(1, (os.cpu_count() or 4) // 2)

    tmp_gguf = dest_gguf.with_suffix(".gguf.tmp")
    if tmp_gguf.exists():
        tmp_gguf.unlink()

    rc = llama_cpp.llama_model_quantize(
        str(fp16_gguf).encode("utf-8"),
        str(tmp_gguf).encode("utf-8"),
        ctypes.byref(params),
    )
    if rc != 0 or not tmp_gguf.is_file():
        raise RuntimeError(f"llama_model_quantize failed with return code {rc}")
    with tmp_gguf.open("rb") as f:
        if f.read(4) != b"GGUF":
            tmp_gguf.unlink(missing_ok=True)
            raise RuntimeError("Quantized output does not start with a valid GGUF header")
    tmp_gguf.replace(dest_gguf)


def export_merged_to_q4_gguf(
    base_model_id: str,
    adapter_dir: Path,
    generator_dir: Path,
    cache_dir: Path,
    ollama_model_name: str,
) -> dict[str, object]:
    """Merge LoRA adapter into FP16 weights on CPU, convert to GGUF, and quantize to Q4_K_M."""
    merged_dir = generator_dir / "merged_fp16_tmp"
    fp16_gguf = generator_dir / "merged_fp16.gguf"
    gguf_dest = generator_dir / GGUF_FILENAME

    if merged_dir.exists():
        shutil.rmtree(merged_dir)
    merged_dir.mkdir(parents=True, exist_ok=True)
    fp16_gguf.unlink(missing_ok=True)

    print("[generator] Merging LoRA adapter into FP16 weights on CPU...", flush=True)
    tokenizer = AutoTokenizer.from_pretrained(str(adapter_dir))
    base = AutoModelForCausalLM.from_pretrained(
        base_model_id,
        dtype=torch.float16,
        low_cpu_mem_usage=True,
        use_kernels=False,
    )
    merged = PeftModel.from_pretrained(base, str(adapter_dir)).merge_and_unload()
    merged.save_pretrained(str(merged_dir), safe_serialization=True, max_shard_size="2GB")
    tokenizer.save_pretrained(str(merged_dir))

    del merged, base
    gc.collect()

    try:
        converter = _ensure_hf_to_gguf_converter(cache_dir / "tools")
        print("[generator] Converting merged FP16 safetensors to intermediate FP16 GGUF...", flush=True)
        env = dict(os.environ)
        env["PYTHONUTF8"] = "1"
        proc = subprocess.run(
            [
                sys.executable,
                str(converter),
                str(merged_dir),
                "--outfile",
                str(fp16_gguf),
                "--outtype",
                "f16",
            ],
            capture_output=True,
            text=True,
            env=env,
            timeout=900,
            check=False,
        )
        if proc.returncode != 0 or not fp16_gguf.is_file():
            tail = (proc.stderr or proc.stdout)[-1500:]
            raise RuntimeError(f"convert_hf_to_gguf.py failed (exit {proc.returncode}): {tail}")
    finally:
        shutil.rmtree(merged_dir, ignore_errors=True)

    try:
        print("[generator] Quantizing FP16 GGUF to Q4_K_M via llama-cpp-python...", flush=True)
        _quantize_fp16_gguf_to_q4_k_m(fp16_gguf, gguf_dest)
    finally:
        fp16_gguf.unlink(missing_ok=True)

    gguf_size_mb = round(gguf_dest.stat().st_size / (1024 * 1024), 2)
    print(f"[generator] Saved standalone Q4_K_M GGUF to {gguf_dest} ({gguf_size_mb} MB)", flush=True)

    modelfile_path = generator_dir / "Modelfile"
    modelfile_path.write_text(
        f"FROM ./{GGUF_FILENAME}\n"
        "PARAMETER temperature 0.15\n"
        "PARAMETER top_p 0.9\n"
        "PARAMETER num_ctx 3072\n",
        encoding="utf-8",
    )

    return {
        "quant": "Q4_K_M",
        "ollama_model": ollama_model_name,
        "gguf_path": str(gguf_dest),
        "gguf_size_mb": gguf_size_mb,
    }


def train_generator(
    paths: ProjectPaths,
    cfg: PipelineConfig | None = None,
    *,
    train_rows: list[dict] | None = None,
    resume_adapter: Path | None = None,
    epochs: int = 2,
    grad_accum: int = 8,
    lr: float = 1.5e-4,
    max_seq_len: int = 1024,
    max_train_examples: int = 1600,
    promote_only_if_better: bool = False,
) -> dict:
    """Fine-tune Qwen2.5-1.5B-Instruct with BF16 LoRA on RTX 3060 (<= 6.5 GB VRAM) and export Q4_K_M GGUF."""
    cfg = cfg or PipelineConfig()
    configure_cache_env(paths)
    paths.ensure_dirs()

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    snap = assert_safe_resources(
        paths.artifacts_dir,
        min_disk_gb=12.0,
        min_ram_gb=4.0,
        min_vram_gb=6.0 if device.type == "cuda" else None,
        stage="train_generator",
    )
    print(f"[generator] Starting on {device} | {format_resources(snap)}", flush=True)

    raw_train = train_rows if train_rows is not None else read_jsonl(paths.splits_dir / "qa_train.jsonl")
    raw_val = read_jsonl(paths.splits_dir / "qa_val.jsonl")
    if not raw_train:
        raise ValueError("No QA training rows available; run dataset build first.")

    rng = random.Random(cfg.seed)
    if len(raw_train) > max_train_examples:
        raw_train = rng.sample(raw_train, max_train_examples)

    tokenizer = AutoTokenizer.from_pretrained(cfg.generator_base)
    if tokenizer.pad_token is None:
        tokenizer.pad_token = tokenizer.eos_token

    encoded_train = [
        item for r in raw_train if (item := _encode_sft_example(tokenizer, r, max_seq_len)) is not None
    ]
    encoded_val = [
        item
        for r in raw_val[:120]
        if (item := _encode_sft_example(tokenizer, r, max_seq_len)) is not None
    ]
    if not encoded_train:
        raise ValueError("All QA training rows were filtered out during tokenization.")

    use_bf16 = device.type == "cuda" and torch.cuda.is_bf16_supported()
    load_dtype = torch.bfloat16 if use_bf16 else (torch.float16 if device.type == "cuda" else torch.float32)

    base = AutoModelForCausalLM.from_pretrained(
        cfg.generator_base,
        dtype=load_dtype,
        low_cpu_mem_usage=True,
        use_kernels=False,
    ).to(device)
    base.config.use_cache = False

    if resume_adapter and (resume_adapter / "adapter_config.json").is_file():
        model = PeftModel.from_pretrained(base, str(resume_adapter), is_trainable=True)
    else:
        lora_cfg = LoraConfig(
            r=16,
            lora_alpha=32,
            lora_dropout=0.05,
            bias="none",
            task_type="CAUSAL_LM",
            target_modules=["q_proj", "k_proj", "v_proj", "o_proj", "gate_proj", "up_proj", "down_proj"],
        )
        model = get_peft_model(base, lora_cfg)

    model.enable_input_require_grads()
    if hasattr(model, "activation_checkpointing_enable"):
        model.activation_checkpointing_enable()
    else:
        model.gradient_checkpointing_enable()

    trainable_params = sum(p.numel() for p in model.parameters() if p.requires_grad)
    total_params = sum(p.numel() for p in model.parameters())
    print(
        f"[generator] Trainable LoRA params: {trainable_params:,} / {total_params:,} "
        f"({100.0 * trainable_params / total_params:.2f}%) | examples={len(encoded_train)} val={len(encoded_val)}",
        flush=True,
    )

    baseline_val = evaluate_generator_loss(model, encoded_val, device)
    print(
        f"[generator] Baseline val loss={baseline_val['val_loss']:.4f} ppl={baseline_val['val_ppl']:.3f}",
        flush=True,
    )

    torch.manual_seed(cfg.seed)
    optimizer = torch.optim.AdamW(
        [p for p in model.parameters() if p.requires_grad],
        lr=lr,
        weight_decay=0.01,
    )
    opt_steps_per_epoch = max(1, math.ceil(len(encoded_train) / grad_accum))
    total_opt_steps = opt_steps_per_epoch * epochs
    scheduler = get_cosine_schedule_with_warmup(
        optimizer,
        num_warmup_steps=max(1, int(total_opt_steps * 0.08)),
        num_training_steps=total_opt_steps,
    )

    adapter_dir = paths.generator_dir / "adapter"
    candidate_dir = paths.generator_dir / "adapter_candidate"
    if candidate_dir.exists():
        shutil.rmtree(candidate_dir)
    candidate_dir.mkdir(parents=True, exist_ok=True)

    best_loss = baseline_val["val_loss"] if encoded_val else float("inf")
    improved = False
    history: list[dict] = []
    t_start = time.perf_counter()

    for epoch in range(1, epochs + 1):
        model.train()
        shuffled = list(encoded_train)
        rng.shuffle(shuffled)
        optimizer.zero_grad(set_to_none=True)
        epoch_loss = 0.0
        n_steps = 0

        for idx, (input_ids, labels) in enumerate(shuffled, start=1):
            inp = torch.tensor([input_ids], dtype=torch.long, device=device)
            lbl = torch.tensor([labels], dtype=torch.long, device=device)
            with torch.amp.autocast(device_type=device.type, dtype=load_dtype, enabled=device.type == "cuda"):
                out = model(input_ids=inp, labels=lbl)
                loss = out.loss / grad_accum

            loss.backward()
            epoch_loss += float(out.loss.item())
            n_steps += 1

            if idx % grad_accum == 0 or idx == len(shuffled):
                torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
                optimizer.step()
                scheduler.step()
                optimizer.zero_grad(set_to_none=True)

            if idx % 200 == 0 or idx == len(shuffled):
                vram_gb = (
                    torch.cuda.memory_allocated() / (1024**3) if device.type == "cuda" else 0.0
                )
                print(
                    f"[generator] Epoch {epoch}/{epochs} step {idx}/{len(shuffled)} | "
                    f"avg_loss={epoch_loss / n_steps:.4f} | vram_alloc={vram_gb:.2f} GB",
                    flush=True,
                )

        val_m = evaluate_generator_loss(model, encoded_val, device)
        history.append(
            {
                "epoch": epoch,
                "train_loss": round(epoch_loss / max(1, n_steps), 4),
                **val_m,
            }
        )
        print(
            f"[generator] Epoch {epoch}/{epochs} done | train_loss={epoch_loss / max(1, n_steps):.4f} "
            f"| val_loss={val_m['val_loss']:.4f} val_ppl={val_m['val_ppl']:.3f}",
            flush=True,
        )

        if val_m["val_loss"] <= best_loss or (not promote_only_if_better and not improved):
            best_loss = min(best_loss, val_m["val_loss"])
            improved = True
            model.save_pretrained(str(candidate_dir))
            tokenizer.save_pretrained(str(candidate_dir))

    elapsed = time.perf_counter() - t_start
    del model, base, optimizer, scheduler
    gc.collect()
    if device.type == "cuda":
        torch.cuda.empty_cache()

    promoted = improved and (not promote_only_if_better or best_loss <= baseline_val["val_loss"] + 0.02)
    export_info: dict[str, object] = {}
    if promoted:
        if adapter_dir.exists():
            shutil.rmtree(adapter_dir)
        candidate_dir.rename(adapter_dir)
        export_info = export_merged_to_q4_gguf(
            cfg.generator_base,
            adapter_dir,
            paths.generator_dir,
            paths.cache_dir,
            cfg.ollama_model,
        )
    else:
        shutil.rmtree(candidate_dir, ignore_errors=True)
        print("[generator] Validation loss did not improve; keeping previous adapter.", flush=True)

    meta = {
        "base_model": cfg.generator_base,
        "device": str(device),
        "dtype": str(load_dtype),
        "epochs": epochs,
        "train_examples": len(encoded_train),
        "val_examples": len(encoded_val),
        "trainable_params": trainable_params,
        "total_params": total_params,
        "elapsed_sec": round(elapsed, 2),
        "promoted": promoted,
        "baseline_val": baseline_val,
        "best_val_loss": round(best_loss, 4),
        "best_val_ppl": round(math.exp(min(best_loss, 20.0)), 3),
        "history": history,
        "export": export_info,
    }
    (paths.generator_dir / "train_meta.json").write_text(json.dumps(meta, indent=2), encoding="utf-8")
    return meta
