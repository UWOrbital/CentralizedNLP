"""Tests for CLI argument parsing, ranking metrics, and status command."""

from pathlib import Path

from orbital_nlp.cli import build_parser, main
from orbital_nlp.train_retriever import compute_ranking_metrics


def test_compute_ranking_metrics_exact_values() -> None:
    ranked = [
        ["c1", "c2", "c3"],  # rank 1
        ["c9", "c2", "c3"],  # rank 2
        ["c9", "c8", "c7"],  # miss
    ]
    gold = ["c1", "c2", "c3"]
    m = compute_ranking_metrics(ranked, gold)
    assert m.queries == 3
    assert m.recall_at_1 == round(1 / 3, 4)
    assert m.recall_at_5 == round(2 / 3, 4)
    assert m.mrr_at_10 == round((1.0 + 0.5) / 3, 4)


def test_cli_parser_and_status_runs_cleanly(tmp_path: Path, capsys) -> None:
    parser = build_parser()
    parsed = parser.parse_args(["ask", "What MCU does UW Orbital use?", "-k", "4", "--section", "Firmware"])
    assert parsed.command == "ask"
    assert parsed.top_k == 4
    assert parsed.section == "Firmware"

    rc = main(["--root", str(tmp_path), "status"])
    assert rc == 0
    out = capsys.readouterr().out
    assert "Resources:" in out
    assert "[MISSING] Retriever ONNX INT8" in out
