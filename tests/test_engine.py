"""Tests for HybridRetriever FTS5+vector RRF fusion, section filtering, and prompt formatting."""

from pathlib import Path

import numpy as np

from orbital_nlp.config import PipelineConfig
from orbital_nlp.engine import HybridRetriever, format_grounded_prompt
from orbital_nlp.index import sync_index


class _KeywordVectorEncoder:
    """Deterministic encoder mapping domain keywords to orthogonal basis vectors."""

    VOCAB = ("battery", "solar", "mppt", "rm46", "firmware", "jtag", "chassis", "aluminum", "tvac")

    def __init__(self, marker: Path) -> None:
        self.model_path = marker

    def encode(self, texts: list[str], *, is_query: bool = False, batch_size: int = 32) -> np.ndarray:
        dim = len(self.VOCAB) + 1
        out = np.zeros((len(texts), dim), dtype=np.float32)
        for i, txt in enumerate(texts):
            low = txt.lower()
            for j, word in enumerate(self.VOCAB):
                if word in low:
                    out[i, j] += 1.0
            out[i, -1] = 0.05
            out[i] /= np.linalg.norm(out[i])
        return out


class _KeywordReranker:
    """Deterministic cross-encoder stub scoring overlap between query and passage."""

    def score(self, query: str, passages: list[str], *, batch_size: int = 16) -> np.ndarray:
        q_words = set(query.lower().split())
        scores = [float(len(q_words & set(p.lower().split()))) for p in passages]
        return np.array(scores, dtype=np.float32)


def test_hybrid_retriever_rrf_section_filter_and_reranking(tmp_path: Path) -> None:
    notion_dir = tmp_path / "notiondata"
    for sec, fname, title, body in (
        ("Electrical", "EPS.md", "EPS Power", "Solar panels feed the MPPT battery charger on CSDC-7."),
        ("Firmware", "MCU.md", "RM46 Flashing", "Use JTAG debugger to flash RM46 firmware binaries."),
        ("Mechanical", "Frame.md", "CubeSat Frame", "Chassis rails are CNC machined from 6061 aluminum for TVAC."),
    ):
        d = notion_dir / sec
        d.mkdir(parents=True, exist_ok=True)
        (d / fname).write_text(
            f'---\ntitle: "{title}"\nnotion_id: "{sec.lower()}1"\nsection: "{sec}"\npath: "{sec}/{fname}"\n---\n\n{body}\n',
            encoding="utf-8",
        )

    marker = tmp_path / "model_int8.onnx"
    marker.write_bytes(b"ok")
    enc = _KeywordVectorEncoder(marker)
    db = tmp_path / "index.db"
    sync_index(notion_dir, db, enc, PipelineConfig())

    # Construct HybridRetriever bypassing ONNX file load by wiring the deterministic encoder/reranker.
    ret = HybridRetriever.__new__(HybridRetriever)
    ret.db_path = db
    ret.encoder = enc
    ret.reranker = _KeywordReranker()
    ret._load_vectors()

    hits = ret.search("How do we flash RM46 firmware with JTAG?", top_k=3)
    assert len(hits) >= 1
    assert hits[0].title == "RM46 Flashing"
    assert hits[0].section == "Firmware"

    elec_hits = ret.search("battery solar MPPT", top_k=3, section="Electrical")
    assert len(elec_hits) == 1
    assert elec_hits[0].section == "Electrical"
    assert elec_hits[0].title == "EPS Power"

    prompt = format_grounded_prompt("How does EPS charge the battery?", elec_hits)
    assert "[1] Title: EPS Power | Section: Electrical | Path: Electrical/EPS.md" in prompt
    assert "Question: How does EPS charge the battery?" in prompt
