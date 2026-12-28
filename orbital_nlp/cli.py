"""CLI entrypoint for UW Orbital Notion NLP (sync-update, train, retrain, eval, search, ask, status)."""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

# Allow running `python orbital_nlp/cli.py` directly without installing the package first.
if __package__ in (None, ""):
    _repo_root = str(Path(__file__).resolve().parent.parent)
    if _repo_root not in sys.path:
        sys.path.insert(0, _repo_root)

from orbital_nlp.config import (
    GGUF_FILENAME,
    PipelineConfig,
    ProjectPaths,
    configure_cache_env,
    format_resources,
    snapshot_resources,
)
from orbital_nlp.corpus import load_notion_corpus
from orbital_nlp.dataset import (
    build_and_save_datasets,
    update_replay_and_build_continual_batch,
)
from orbital_nlp.engine import OrbitalQAEngine
from orbital_nlp.index import (
    OnnxBiEncoder,
    index_stats,
    mark_retrained,
    pending_retrain_ids,
    sync_index,
)


def _run_notion_pull(paths: ProjectPaths, *, skip_db_rows: bool, refresh_dbs: bool) -> None:
    """Invoke the read-only Rust notionextract binary (via WSL on Windows, natively on Linux)."""
    flags = ["sync"]
    if skip_db_rows:
        flags.append("--skip-db-rows")
    if refresh_dbs:
        flags.append("--refresh-dbs")

    if os.name == "nt":
        # Repo sits on F:\CentralizedNLP -> /mnt/f/CentralizedNLP in WSL2 UbuntuC.
        drive = paths.root.drive.rstrip(":").lower()
        rel = paths.root.as_posix().split(":", 1)[1]
        wsl_dir = f"/mnt/{drive}{rel}"
        flag_str = " ".join(flags)
        cmd = [
            "wsl",
            "-d",
            "UbuntuC",
            "bash",
            "-lc",
            f"cd '{wsl_dir}' && ./tools/notionpull/notionextract {flag_str}",
        ]
    else:
        binary = paths.root / "tools" / "notionpull" / "notionextract"
        if not binary.is_file():
            raise FileNotFoundError(f"notionextract binary not found at {binary}")
        cmd = [str(binary), *flags]

    print(f"[sync] Running read-only Notion pull: {' '.join(cmd)}", flush=True)
    proc = subprocess.run(cmd, cwd=str(paths.root), check=False)
    if proc.returncode != 0:
        raise RuntimeError(f"notionextract sync failed with exit code {proc.returncode}")


def cmd_train(args: argparse.Namespace, paths: ProjectPaths, cfg: PipelineConfig) -> int:
    from orbital_nlp.train_generator import train_generator
    from orbital_nlp.train_reranker import train_reranker
    from orbital_nlp.train_retriever import train_retriever

    configure_cache_env(paths)
    paths.ensure_dirs()

    print(f"[train] Loading Notion corpus from {paths.notion_dir} (excluding {cfg.excluded_sections})...", flush=True)
    docs = load_notion_corpus(paths.notion_dir, cfg)
    print(f"[train] Loaded {len(docs)} documents. Building leak-free train/val/test datasets...", flush=True)
    summary = build_and_save_datasets(docs, paths.splits_dir, paths.replay_path, cfg)
    print(f"[train] Dataset summary: {summary}", flush=True)

    train_retriever(paths, cfg, epochs=args.retriever_epochs, batch_size=args.batch_size)
    train_reranker(paths, cfg, epochs=args.reranker_epochs, batch_size=args.batch_size)
    if not args.skip_generator:
        train_generator(
            paths,
            cfg,
            epochs=args.generator_epochs,
            max_train_examples=args.max_qa_examples,
        )

    print("[train] Building CPU INT8 ONNX + SQLite FTS5 vector index...", flush=True)
    encoder = OnnxBiEncoder(paths.retriever_dir)
    diff = sync_index(paths.notion_dir, paths.index_db, encoder, cfg, force_rebuild=True)
    mark_retrained(paths.index_db)
    print(
        f"[train] Indexed {diff.added} docs ({diff.total_chunks} chunks) in {diff.elapsed_sec:.1f}s",
        flush=True,
    )

    if not args.skip_eval:
        from orbital_nlp.eval import run_evaluation

        run_evaluation(
            paths,
            cfg,
            include_base_comparison=True,
            include_qa_eval=not args.skip_generator,
        )
    return 0


def cmd_retrain(
    args: argparse.Namespace,
    paths: ProjectPaths,
    cfg: PipelineConfig,
    *,
    precomputed_diff=None,
) -> int:
    """Continual learning pass: mix modified/added Notion pages with historical replay buffer."""
    from orbital_nlp.train_generator import train_generator
    from orbital_nlp.train_reranker import train_reranker
    from orbital_nlp.train_retriever import train_retriever

    configure_cache_env(paths)
    if not (paths.retriever_dir / "model_int8.onnx").is_file():
        raise FileNotFoundError("No base trained retriever found; run `orbital-nlp train` first.")

    docs = load_notion_corpus(paths.notion_dir, cfg)
    doc_by_id = {d.notion_id: d for d in docs}
    if precomputed_diff is not None:
        changed_by_id = {d.notion_id: d for d in precomputed_diff.changed_docs}
        deleted_ids = set(precomputed_diff.deleted_ids)
    else:
        encoder = OnnxBiEncoder(paths.retriever_dir)
        diff = sync_index(paths.notion_dir, paths.index_db, encoder, cfg)
        changed_by_id = {d.notion_id: d for d in diff.changed_docs}
        deleted_ids = set(diff.deleted_ids)

    # Also include pages synced in earlier `sync-update` runs since the last completed retrain.
    for nid in pending_retrain_ids(paths.index_db):
        if nid in doc_by_id and nid not in changed_by_id:
            changed_by_id[nid] = doc_by_id[nid]
    changed_docs = list(changed_by_id.values())

    if not changed_docs and not deleted_ids and not args.force:
        print("[retrain] Notion corpus has 0 added/modified/deleted documents since last retrain; nothing to do.")
        return 0

    print(
        f"[retrain] Continual adaptation on {len(changed_docs)} changed docs + {len(deleted_ids)} deletions (with replay buffer)...",
        flush=True,
    )
    mix_ret, mix_rer, mix_qa = update_replay_and_build_continual_batch(
        docs, changed_docs, deleted_ids, paths.replay_path, cfg
    )

    ret_ckpt = paths.retriever_dir / "checkpoint_best"
    rer_ckpt = paths.reranker_dir / "checkpoint_best"
    gen_adapter = paths.generator_dir / "adapter"

    ret_meta = train_retriever(
        paths,
        cfg,
        train_rows=mix_ret,
        init_from=ret_ckpt if ret_ckpt.is_dir() else None,
        epochs=args.epochs,
        lr=8e-6,
        promote_only_if_better=True,
    )
    train_reranker(
        paths,
        cfg,
        train_rows=mix_rer,
        init_from=rer_ckpt if rer_ckpt.is_dir() else None,
        epochs=args.epochs,
        lr=8e-6,
        promote_only_if_better=True,
    )
    if not args.skip_generator and mix_qa:
        train_generator(
            paths,
            cfg,
            train_rows=mix_qa,
            resume_adapter=gen_adapter if gen_adapter.is_dir() else None,
            epochs=args.epochs,
            lr=6e-5,
            promote_only_if_better=True,
        )

    # Re-embed index automatically if the retriever weights were updated.
    encoder = OnnxBiEncoder(paths.retriever_dir)
    diff_after = sync_index(
        paths.notion_dir,
        paths.index_db,
        encoder,
        cfg,
        force_rebuild=bool(ret_meta.get("promoted")),
    )
    mark_retrained(paths.index_db)
    print(
        f"[retrain] Index ready: {diff_after.total_chunks} chunks "
        f"(+{diff_after.added} ~{diff_after.updated} -{diff_after.deleted} ={diff_after.unchanged})",
        flush=True,
    )
    return 0


def cmd_sync_update(args: argparse.Namespace, paths: ProjectPaths, cfg: PipelineConfig) -> int:
    configure_cache_env(paths)
    if not args.skip_pull:
        _run_notion_pull(paths, skip_db_rows=args.skip_db_rows, refresh_dbs=args.refresh_dbs)

    encoder = OnnxBiEncoder(paths.retriever_dir)
    diff = sync_index(paths.notion_dir, paths.index_db, encoder, cfg)
    changed_total = diff.added + diff.updated + diff.deleted
    print(
        f"[sync-update] Index updated in {diff.elapsed_sec:.2f}s: "
        f"+{diff.added} added, ~{diff.updated} updated, -{diff.deleted} deleted, "
        f"={diff.unchanged} unchanged ({diff.total_chunks} total chunks)"
    )

    if args.retrain_threshold is not None and changed_total >= args.retrain_threshold:
        retrain_ns = argparse.Namespace(
            epochs=1,
            skip_generator=args.skip_generator,
            force=True,
        )
        return cmd_retrain(retrain_ns, paths, cfg, precomputed_diff=diff)
    return 0


def cmd_search(args: argparse.Namespace, paths: ProjectPaths) -> int:
    engine = OrbitalQAEngine(paths, num_threads=args.threads)
    hits = engine.search(
        args.query,
        top_k=args.top_k,
        section=args.section,
        use_reranker=not args.no_rerank,
    )
    if not hits:
        print("No matching UW Orbital Notion passages found.")
        return 0

    for rank, h in enumerate(hits, start=1):
        print(f"\n[{rank}] {h.title} ({h.section}) | score={h.score:.3f} | {h.path}")
        if h.notion_url:
            print(f"    URL: {h.notion_url}")
        preview = " ".join(h.text.splitlines()[1:])[:300]
        print(f"    {preview}")
    return 0


def _print_answer(res, *, show_context: bool) -> None:
    print(f"\n{res.answer}\n")
    print(
        f"[backend={res.backend} | retrieval={res.retrieval_ms:.0f} ms | "
        f"generation={res.generation_ms:.0f} ms]"
    )
    if res.hits:
        print("Retrieved sources:")
        for idx, h in enumerate(res.hits, start=1):
            url_part = f" - {h.notion_url}" if h.notion_url else ""
            print(f"  [{idx}] {h.title} ({h.section}: {h.path}){url_part}")
            if show_context:
                snippet = " ".join(h.text.splitlines()[1:])[:240]
                print(f"      {snippet}")


def cmd_ask(args: argparse.Namespace, paths: ProjectPaths) -> int:
    engine = OrbitalQAEngine(paths, num_threads=args.threads)
    if args.question:
        res = engine.ask(
            args.question,
            top_k=args.top_k,
            section=args.section,
            max_tokens=args.max_tokens,
        )
        _print_answer(res, show_context=args.show_context)
        return 0

    print("UW Orbital Notion QA (interactive CPU mode). Type 'exit' or Ctrl-D to quit.")
    while True:
        try:
            q = input("\norbital> ").strip()
        except (EOFError, KeyboardInterrupt):
            print()
            break
        if not q:
            continue
        if q.lower() in ("exit", "quit", ":q"):
            break
        res = engine.ask(q, top_k=args.top_k, section=args.section, max_tokens=args.max_tokens)
        _print_answer(res, show_context=args.show_context)
    return 0


def cmd_status(paths: ProjectPaths) -> int:
    configure_cache_env(paths)
    snap = snapshot_resources(paths.root)
    print(f"Repo root:   {paths.root}")
    print(f"Resources:   {format_resources(snap)}")
    print(f"Index stats: {json.dumps(index_stats(paths.index_db), indent=2)}")
    for label, p in (
        ("Retriever ONNX INT8", paths.retriever_dir / "model_int8.onnx"),
        ("Reranker ONNX INT8", paths.reranker_dir / "model_int8.onnx"),
        ("Generator Q4_K_M GGUF", paths.generator_dir / GGUF_FILENAME),
        ("Replay buffer", paths.replay_path),
        ("Eval report", paths.eval_report_md),
    ):
        if p.is_file():
            mb = p.stat().st_size / (1024 * 1024)
            print(f"  [OK]      {label}: {p} ({mb:.2f} MB)")
        else:
            print(f"  [MISSING] {label}: {p}")
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="orbital-nlp",
        description="Compact continual-learning Notion NLP and grounded QA CLI for UW Orbital",
    )
    parser.add_argument("--root", type=Path, default=None, help="Repository root path")
    sub = parser.add_subparsers(dest="command", required=True)

    p_train = sub.add_parser("train", help="Build datasets, train models on GPU, quantize for CPU, index, and evaluate")
    p_train.add_argument("--retriever-epochs", type=int, default=3)
    p_train.add_argument("--reranker-epochs", type=int, default=3)
    p_train.add_argument("--generator-epochs", type=int, default=2)
    p_train.add_argument("--batch-size", type=int, default=24)
    p_train.add_argument("--max-qa-examples", type=int, default=1600)
    p_train.add_argument("--skip-generator", action="store_true")
    p_train.add_argument("--skip-eval", action="store_true")

    p_retrain = sub.add_parser("retrain", help="Continual replay-buffered adaptation on modified Notion pages")
    p_retrain.add_argument("--epochs", type=int, default=1)
    p_retrain.add_argument("--skip-generator", action="store_true")
    p_retrain.add_argument("--force", action="store_true")

    p_sync = sub.add_parser("sync-update", help="Pull Notion updates (read-only) and incrementally update the index")
    p_sync.add_argument("--skip-pull", action="store_true", help="Skip calling notionextract; only re-index notiondata/")
    p_sync.add_argument("--skip-db-rows", action="store_true")
    p_sync.add_argument("--refresh-dbs", action="store_true")
    p_sync.add_argument("--retrain-threshold", type=int, default=None, help="Run continual retrain if >= N docs changed")
    p_sync.add_argument("--skip-generator", action="store_true")

    p_eval = sub.add_parser("eval", help="Run held-out test set and CPU latency/RAM benchmark")
    p_eval.add_argument("--no-base", action="store_true", help="Skip re-running untrained baseline comparisons")
    p_eval.add_argument("--skip-qa", action="store_true")

    p_search = sub.add_parser("search", help="Fast CPU hybrid + reranked Notion search")
    p_search.add_argument("query", type=str)
    p_search.add_argument("-k", "--top-k", type=int, default=5)
    p_search.add_argument("--section", type=str, default=None)
    p_search.add_argument("--no-rerank", action="store_true")
    p_search.add_argument("--threads", type=int, default=None)

    p_ask = sub.add_parser("ask", help="Grounded QA over UW Orbital Notion (pass a question or omit for interactive REPL)")
    p_ask.add_argument("question", nargs="?", default=None)
    p_ask.add_argument("-k", "--top-k", type=int, default=5)
    p_ask.add_argument("--section", type=str, default=None)
    p_ask.add_argument("--max-tokens", type=int, default=384)
    p_ask.add_argument("--show-context", action="store_true")
    p_ask.add_argument("--threads", type=int, default=None)

    sub.add_parser("status", help="Show index, model artifact, and system resource status")
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    paths = ProjectPaths.resolve(args.root)
    cfg = PipelineConfig()

    if args.command == "train":
        return cmd_train(args, paths, cfg)
    if args.command == "retrain":
        return cmd_retrain(args, paths, cfg)
    if args.command == "sync-update":
        return cmd_sync_update(args, paths, cfg)
    if args.command == "eval":
        from orbital_nlp.eval import run_evaluation

        run_evaluation(
            paths,
            cfg,
            include_base_comparison=not args.no_base,
            include_qa_eval=not args.skip_qa,
        )
        return 0
    if args.command == "search":
        return cmd_search(args, paths)
    if args.command == "ask":
        return cmd_ask(args, paths)
    if args.command == "status":
        return cmd_status(paths)
    parser.error(f"Unknown command: {args.command}")
    return 2


if __name__ == "__main__":
    sys.exit(main())
