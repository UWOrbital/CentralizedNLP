"""Paths, model defaults, cache redirection, and system resource guards."""

from __future__ import annotations

import os
import shutil
from dataclasses import dataclass
from pathlib import Path

import psutil

BASE_RETRIEVER_MODEL = "BAAI/bge-small-en-v1.5"
BASE_RERANKER_MODEL = "cross-encoder/ms-marco-MiniLM-L-6-v2"
BASE_GENERATOR_MODEL = "Qwen/Qwen2.5-1.5B-Instruct"
OLLAMA_MODEL_NAME = "uworbital-qa"
GGUF_FILENAME = "uworbital-1.5b-q4_k_m.gguf"

# Hard safety floors to prevent filling C:/ or OOM-crashing the host during overnight runs. (crashed for me :sob:)
DEFAULT_MIN_DISK_GB = 10.0
DEFAULT_MIN_RAM_GB = 2.5


@dataclass(frozen=True)
class ProjectPaths:
    root: Path
    notion_dir: Path
    artifacts_dir: Path
    cache_dir: Path
    models_dir: Path
    retriever_dir: Path
    reranker_dir: Path
    generator_dir: Path
    splits_dir: Path
    index_db: Path
    replay_path: Path
    eval_report_json: Path
    eval_report_md: Path

    @classmethod
    def resolve(cls, root: Path | None = None) -> ProjectPaths:
        base = (root or find_repo_root()).resolve()
        artifacts = base / "artifacts"
        models = artifacts / "models"
        return cls(
            root=base,
            notion_dir=base / "notiondata",
            artifacts_dir=artifacts,
            cache_dir=base / ".mlcache",
            models_dir=models,
            retriever_dir=models / "retriever",
            reranker_dir=models / "reranker",
            generator_dir=models / "generator",
            splits_dir=artifacts / "splits",
            index_db=artifacts / "index.db",
            replay_path=artifacts / "replay_buffer.jsonl",
            eval_report_json=artifacts / "eval_report.json",
            eval_report_md=artifacts / "EVAL_REPORT.md",
        )

    def ensure_dirs(self) -> None:
        for d in (
            self.artifacts_dir,
            self.cache_dir,
            self.models_dir,
            self.retriever_dir,
            self.reranker_dir,
            self.generator_dir,
            self.splits_dir,
        ):
            d.mkdir(parents=True, exist_ok=True)


@dataclass(frozen=True)
class PipelineConfig:
    excluded_sections: tuple[str, ...] = ("Private",)
    chunk_target_words: int = 280
    chunk_overlap_words: int = 45
    min_chunk_chars: int = 30
    seed: int = 42
    val_ratio: float = 0.10
    test_ratio: float = 0.10
    retriever_base: str = BASE_RETRIEVER_MODEL
    reranker_base: str = BASE_RERANKER_MODEL
    generator_base: str = BASE_GENERATOR_MODEL
    ollama_model: str = OLLAMA_MODEL_NAME


def find_repo_root(start: Path | None = None) -> Path:
    cur = (start or Path.cwd()).resolve()
    for candidate in (cur, *cur.parents):
        if (candidate / "pyproject.toml").is_file():
            return candidate
    return cur


def configure_cache_env(paths: ProjectPaths) -> None:
    """Keep all ML caches on the repo drive (F:) instead of filling C:."""
    cache = paths.cache_dir
    (cache / "hf").mkdir(parents=True, exist_ok=True)
    (cache / "torch").mkdir(parents=True, exist_ok=True)
    (cache / "tmp").mkdir(parents=True, exist_ok=True)
    (cache / "ollama").mkdir(parents=True, exist_ok=True)

    os.environ.setdefault("HF_HOME", str(cache / "hf"))
    os.environ.setdefault("TORCH_HOME", str(cache / "torch"))
    os.environ.setdefault("OLLAMA_MODELS", str(cache / "ollama"))
    os.environ.setdefault("TOKENIZERS_PARALLELISM", "false")


@dataclass(frozen=True)
class ResourceSnapshot:
    disk_free_gb: float
    disk_total_gb: float
    ram_free_gb: float
    ram_total_gb: float
    process_rss_mb: float
    vram_free_gb: float | None = None
    vram_total_gb: float | None = None


def snapshot_resources(path: Path) -> ResourceSnapshot:
    disk = shutil.disk_usage(path if path.exists() else path.parent)
    mem = psutil.virtual_memory()
    rss_mb = psutil.Process(os.getpid()).memory_info().rss / (1024 * 1024)

    vram_free: float | None = None
    vram_total: float | None = None
    try:
        import torch

        if torch.cuda.is_available():
            free_b, total_b = torch.cuda.mem_get_info()
            vram_free = free_b / (1024**3)
            vram_total = total_b / (1024**3)
    except (ImportError, RuntimeError):
        vram_free = None
        vram_total = None

    return ResourceSnapshot(
        disk_free_gb=disk.free / (1024**3),
        disk_total_gb=disk.total / (1024**3),
        ram_free_gb=mem.available / (1024**3),
        ram_total_gb=mem.total / (1024**3),
        process_rss_mb=rss_mb,
        vram_free_gb=vram_free,
        vram_total_gb=vram_total,
    )


def assert_safe_resources(
    path: Path,
    *,
    min_disk_gb: float = DEFAULT_MIN_DISK_GB,
    min_ram_gb: float = DEFAULT_MIN_RAM_GB,
    min_vram_gb: float | None = None,
    stage: str = "",
) -> ResourceSnapshot:
    snap = snapshot_resources(path)
    prefix = f"[{stage}] " if stage else ""
    if snap.disk_free_gb < min_disk_gb:
        raise RuntimeError(
            f"{prefix}Aborting for disk safety: {snap.disk_free_gb:.1f} GB free at {path} (need >= {min_disk_gb:.1f} GB)"
        )
    if snap.ram_free_gb < min_ram_gb:
        raise RuntimeError(
            f"{prefix}Aborting for RAM safety: {snap.ram_free_gb:.1f} GB available (need >= {min_ram_gb:.1f} GB)"
        )
    if min_vram_gb is not None:
        if snap.vram_free_gb is None:
            raise RuntimeError(f"{prefix}CUDA GPU requested but not available")
        if snap.vram_free_gb < min_vram_gb:
            raise RuntimeError(
                f"{prefix}Aborting for VRAM safety: {snap.vram_free_gb:.1f} GB free (need >= {min_vram_gb:.1f} GB)"
            )
    return snap


def format_resources(snap: ResourceSnapshot) -> str:
    base = (
        f"RAM {snap.ram_free_gb:.1f}/{snap.ram_total_gb:.1f} GB free "
        f"(proc {snap.process_rss_mb:.0f} MB) | "
        f"Disk {snap.disk_free_gb:.1f}/{snap.disk_total_gb:.1f} GB free"
    )
    if snap.vram_free_gb is not None and snap.vram_total_gb is not None:
        base += f" | VRAM {snap.vram_free_gb:.1f}/{snap.vram_total_gb:.1f} GB free"
    return base
