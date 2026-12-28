"""Tests for incremental SQLite FTS5 + float16 vector index add/update/delete semantics."""

from pathlib import Path

import numpy as np

from orbital_nlp.config import PipelineConfig
from orbital_nlp.index import index_stats, mark_retrained, pending_retrain_ids, sync_index


class _FakeDeterministicEncoder:
    """Lightweight deterministic bag-of-hash encoder implementing the OnnxBiEncoder interface."""

    def __init__(self, marker: Path) -> None:
        self.model_path = marker

    def encode(self, texts: list[str], *, is_query: bool = False, batch_size: int = 32) -> np.ndarray:
        vecs = np.zeros((len(texts), 16), dtype=np.float32)
        for i, text in enumerate(texts):
            for tok in text.lower().split():
                vecs[i, hash(tok) % 16] += 1.0
            norm = np.linalg.norm(vecs[i])
            if norm > 0:
                vecs[i] /= norm
        return vecs


def test_sync_index_incremental_add_update_delete(tmp_path: Path) -> None:
    notion_dir = tmp_path / "notiondata"
    (notion_dir / "Firmware").mkdir(parents=True)
    p1 = notion_dir / "Firmware" / "RM46.md"
    p2 = notion_dir / "Firmware" / "CAN.md"
    p1.write_text(
        '---\ntitle: "RM46 Guide"\nnotion_id: "fw1"\nsection: "Firmware"\npath: "Firmware/RM46.md"\n---\n\nFlashing the RM46L852 microcontroller via JTAG debugger.\n',
        encoding="utf-8",
    )
    p2.write_text(
        '---\ntitle: "CAN Bus"\nnotion_id: "fw2"\nsection: "Firmware"\npath: "Firmware/CAN.md"\n---\n\nCAN bus arbitration and telemetry frames across satellite boards.\n',
        encoding="utf-8",
    )

    marker = tmp_path / "model_int8.onnx"
    marker.write_bytes(b"fake")
    enc = _FakeDeterministicEncoder(marker)
    db = tmp_path / "index.db"

    d1 = sync_index(notion_dir, db, enc, PipelineConfig())
    assert (d1.added, d1.updated, d1.deleted, d1.unchanged) == (2, 0, 0, 0)
    assert index_stats(db)["documents"] == 2

    # Second pass with no changes should be an instant no-op.
    d2 = sync_index(notion_dir, db, enc, PipelineConfig())
    assert (d2.added, d2.updated, d2.deleted, d2.unchanged) == (0, 0, 0, 2)

    # Modify p1, delete p2, add p3 -> exact incremental diff.
    p1.write_text(
        '---\ntitle: "RM46 Guide"\nnotion_id: "fw1"\nsection: "Firmware"\npath: "Firmware/RM46.md"\n---\n\nUpdated RM46L852 FreeRTOS flashing guide with new bootloader offsets.\n',
        encoding="utf-8",
    )
    p2.unlink()
    (notion_dir / "Firmware" / "SPI.md").write_text(
        '---\ntitle: "SPI Driver"\nnotion_id: "fw3"\nsection: "Firmware"\npath: "Firmware/SPI.md"\n---\n\nSPI clock polarity and DMA transfer settings for flash memory.\n',
        encoding="utf-8",
    )
    d3 = sync_index(notion_dir, db, enc, PipelineConfig())
    assert (d3.added, d3.updated, d3.deleted, d3.unchanged) == (1, 1, 1, 0)
    assert d3.deleted_ids == frozenset({"fw2"})
    assert index_stats(db)["documents"] == 2


def test_sync_index_records_zero_chunk_docs_as_unchanged(tmp_path: Path) -> None:
    notion_dir = tmp_path / "notiondata"
    (notion_dir / "General").mkdir(parents=True)
    # Heading-only template page passes corpus length check (>=30 chars) yet yields 0 chunks.
    (notion_dir / "General" / "Template.md").write_text(
        '---\ntitle: "Template"\nnotion_id: "stub1"\nsection: "General"\npath: "General/Template.md"\n---\n\n# Subsystem Design Overview\n\n## Mechanical Requirements\n',
        encoding="utf-8",
    )
    marker = tmp_path / "model_int8.onnx"
    marker.write_bytes(b"fake")
    enc = _FakeDeterministicEncoder(marker)
    db = tmp_path / "index.db"

    d1 = sync_index(notion_dir, db, enc, PipelineConfig())
    assert (d1.added, d1.unchanged) == (1, 0)
    d2 = sync_index(notion_dir, db, enc, PipelineConfig())
    assert (d2.added, d2.updated, d2.deleted, d2.unchanged) == (0, 0, 0, 1)


def test_pending_retrain_ids_tracks_changes_after_watermark(tmp_path: Path) -> None:
    notion_dir = tmp_path / "notiondata"
    (notion_dir / "Electrical").mkdir(parents=True)
    p1 = notion_dir / "Electrical" / "EPS.md"
    p1.write_text(
        '---\ntitle: "EPS"\nnotion_id: "e1"\nsection: "Electrical"\npath: "Electrical/EPS.md"\n---\n\nInitial solar bus design for CSDC-7 mission power subsystem.\n',
        encoding="utf-8",
    )
    marker = tmp_path / "model_int8.onnx"
    marker.write_bytes(b"fake")
    enc = _FakeDeterministicEncoder(marker)
    db = tmp_path / "index.db"

    sync_index(notion_dir, db, enc, PipelineConfig())
    mark_retrained(db)
    assert pending_retrain_ids(db) == set()

    # Add a new page in a subsequent sync-update -> pending_retrain_ids should report it.
    (notion_dir / "Electrical" / "Heater.md").write_text(
        '---\ntitle: "Heater"\nnotion_id: "e2"\nsection: "Electrical"\npath: "Electrical/Heater.md"\n---\n\nBattery heater nominal setpoint is 18.5 degrees Celsius.\n',
        encoding="utf-8",
    )
    sync_index(notion_dir, db, enc, PipelineConfig())
    assert pending_retrain_ids(db) == {"e2"}

    mark_retrained(db)
    assert pending_retrain_ids(db) == set()
