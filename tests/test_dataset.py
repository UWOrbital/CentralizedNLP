"""Tests for leak-free splits, BM25 hard-negative mining, and continual replay buffer updates."""

from pathlib import Path

from orbital_nlp.config import PipelineConfig
from orbital_nlp.corpus import NotionDoc
from orbital_nlp.dataset import (
    base_notion_id,
    build_and_save_datasets,
    read_jsonl,
    split_documents_stratified,
    update_replay_and_build_continual_batch,
)


def _sample_docs() -> list[NotionDoc]:
    docs: list[NotionDoc] = []
    topics = [
        ("Electrical", "OBC Power Regulation", "Buck converters supply 3.3V and 5V rails to the OBC RM46 microcontroller."),
        ("Electrical", "BMS Protection", "MAX17320 monitors lithium-ion battery pack cell voltages and thermal cutoff."),
        ("Electrical", "Solar Panel Array", "Triple-junction solar cells feed MPPT trackers on each CubeSat face."),
        ("Electrical", "EPS Board Rev 2", "Electrical power system routes switched battery power over PC104 headers."),
        ("Electrical", "Ground Station LNA", "Low noise amplifier boosts 435 MHz UHF downlink signals at the rooftop antenna."),
        ("Mechanical", "CubeSat Frame 6061", "Aluminum 6061-T6 chassis rails meet CSDC-7 dimensional and mass tolerances."),
        ("Mechanical", "Thermal Vacuum Test", "TVAC hot and cold case simulations validate battery survival in LEO."),
        ("Mechanical", "Random Vibration FEA", "Ansys modal and random vibration analyses verify launch structural margins."),
        ("Mechanical", "Separation Springs", "Deployment switches and separation springs actuate when leaving the P-POD."),
        ("Mechanical", "Fastener Torque Guide", "Stainless M2.5 screws use threadlocker to resist launch vibration."),
    ]
    for i, (sec, title, body) in enumerate(topics):
        nid = f"id{i:04d}"
        docs.append(
            NotionDoc(
                notion_id=nid,
                path=f"{sec}/{title}.md",
                title=title,
                section=sec,
                notion_url=f"https://app.notion.com/p/uworbital/{nid}",
                kind="page",
                clean_text=f"# {title}\n\n- Spec: {body}\n\nAdditional notes on {title} for UW Orbital engineering.",
                content_hash=f"hash_{i}",
            )
        )
    # Companion CSV sharing base notion_id with id0000 to verify no cross-split leakage.
    docs.append(
        NotionDoc(
            notion_id="id0000:csv",
            path="Electrical/OBC Power Regulation.csv",
            title="OBC Power Regulation",
            section="Electrical",
            notion_url="https://app.notion.com/p/uworbital/id0000",
            kind="database",
            clean_text="- Part Name: Buck Converter IC | Rail: 3.3V | Max Current: 2A",
            content_hash="hash_0_csv",
        )
    )
    return docs


def test_stratified_split_has_zero_base_id_leakage() -> None:
    docs = _sample_docs()
    splits = split_documents_stratified(docs, PipelineConfig())

    train_ids = {base_notion_id(d.notion_id) for d in splits["train"]}
    val_ids = {base_notion_id(d.notion_id) for d in splits["val"]}
    test_ids = {base_notion_id(d.notion_id) for d in splits["test"]}

    assert train_ids.isdisjoint(val_ids)
    assert train_ids.isdisjoint(test_ids)
    assert val_ids.isdisjoint(test_ids)
    assert len(train_ids | val_ids | test_ids) == 10


def test_dataset_builder_and_continual_replay_prune_stale_entries(tmp_path: Path) -> None:
    docs = _sample_docs()
    splits_dir = tmp_path / "splits"
    replay_path = tmp_path / "replay.jsonl"

    summary = build_and_save_datasets(docs, splits_dir, replay_path, PipelineConfig())
    assert summary.retriever_train > 0
    assert summary.reranker_train > 0
    assert summary.qa_train > 0

    qa_rows = read_jsonl(splits_dir / "qa_train.jsonl")
    assert any(r["answerable"] for r in qa_rows)
    assert any(not r["answerable"] for r in qa_rows)

    # Simulate modifying doc 0 and deleting doc 1, then verify continual replay prunes stale entries.
    updated_doc = NotionDoc(
        notion_id="id0000",
        path="Electrical/OBC Power Regulation.md",
        title="OBC Power Regulation",
        section="Electrical",
        notion_url="https://app.notion.com/p/uworbital/id0000",
        kind="page",
        clean_text="# OBC Power Regulation\n\n- Updated Rail: Now upgraded to 3.3V dual-redundant buck converters.",
        content_hash="hash_0_v2",
    )
    current_docs = [updated_doc] + [d for d in docs if d.notion_id not in ("id0000", "id0001")]
    mix_ret, mix_rer, mix_qa = update_replay_and_build_continual_batch(
        current_docs, [updated_doc], {"id0001"}, replay_path, PipelineConfig()
    )
    assert any(r["notion_id"] == "id0000" for r in mix_ret)
    assert all(r["notion_id"] != "id0001" for r in mix_ret)
    assert all(r["notion_id"] != "id0001" for r in mix_rer)
    assert all(r["notion_id"] != "id0001" for r in mix_qa)

    replay_after = read_jsonl(replay_path)
    assert all(e["notion_id"] != "id0001" for e in replay_after)
