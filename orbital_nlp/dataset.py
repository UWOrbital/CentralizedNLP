"""Leak-free document splits, BM25 hard-negative mining, training datasets, and replay buffer."""

from __future__ import annotations

import json
import math
import random
import re
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path

from orbital_nlp.config import PipelineConfig
from orbital_nlp.corpus import Chunk, NotionDoc, chunk_document

TOKEN_RE = re.compile(r"[a-z0-9][a-z0-9_+.-]*[a-z0-9]|[a-z0-9]")
BULLET_KV_RE = re.compile(r"^[-*]\s+([^:\n]{3,60}):\s+(.{12,240})$")
TITLE_COLS = ("Doc name", "Part Name", "Task", "Project name", "Name", "Item", "Meeting", "Title")

QA_SYSTEM_PROMPT = (
    "You are the UW Orbital engineering knowledge assistant. "
    "Answer questions strictly using the provided Notion context excerpts. "
    "Cite supporting pages using [Title](path) format. "
    "If the provided excerpts do not contain the answer, clearly state that you do not have enough information in the provided UW Orbital Notion excerpts."
)


def tokenize_bm25(text: str) -> list[str]:
    return TOKEN_RE.findall(text.lower())


class SimpleBM25:
    """Compact in-memory BM25 index used for hard-negative mining within a single split."""

    def __init__(self, chunks: list[Chunk], k1: float = 1.5, b: float = 0.75) -> None:
        self.chunks = chunks
        self.k1 = k1
        self.b = b
        self.n_docs = len(chunks)
        self.doc_lens: list[int] = []
        self.postings: dict[str, list[tuple[int, int]]] = defaultdict(list)

        total_len = 0
        for idx, ch in enumerate(chunks):
            toks = tokenize_bm25(ch.text)
            self.doc_lens.append(len(toks))
            total_len += len(toks)
            counts = Counter(toks)
            for term, tf in counts.items():
                self.postings[term].append((idx, tf))

        self.avgdl = (total_len / self.n_docs) if self.n_docs else 1.0
        self.idf: dict[str, float] = {
            term: math.log(1.0 + (self.n_docs - len(plist) + 0.5) / (len(plist) + 0.5))
            for term, plist in self.postings.items()
        }

    def search(
        self,
        query: str,
        top_k: int = 15,
        *,
        exclude_base_id: str | None = None,
    ) -> list[tuple[int, float]]:
        scores: dict[int, float] = defaultdict(float)
        q_terms = set(tokenize_bm25(query))
        for term in q_terms:
            idf = self.idf.get(term)
            if idf is None:
                continue
            for idx, tf in self.postings[term]:
                dl = self.doc_lens[idx]
                denom = tf + self.k1 * (1.0 - self.b + self.b * (dl / self.avgdl))
                scores[idx] += idf * (tf * (self.k1 + 1.0)) / denom

        ranked = sorted(scores.items(), key=lambda x: x[1], reverse=True)
        out: list[tuple[int, float]] = []
        for idx, score in ranked:
            if exclude_base_id and base_notion_id(self.chunks[idx].notion_id) == exclude_base_id:
                continue
            out.append((idx, score))
            if len(out) >= top_k:
                break
        return out


def base_notion_id(notion_id: str) -> str:
    return notion_id.removesuffix(":csv")


@dataclass(frozen=True)
class DatasetSummary:
    train_docs: int
    val_docs: int
    test_docs: int
    retriever_train: int
    retriever_val: int
    retriever_test: int
    reranker_train: int
    reranker_val: int
    reranker_test: int
    qa_train: int
    qa_val: int
    qa_test: int


def split_documents_stratified(
    docs: list[NotionDoc],
    cfg: PipelineConfig,
) -> dict[str, list[NotionDoc]]:
    """Split documents 80/10/10 by base notion_id, stratified by section (zero leakage)."""
    rng = random.Random(cfg.seed)
    by_section_group: dict[str, dict[str, list[NotionDoc]]] = defaultdict(lambda: defaultdict(list))
    for doc in docs:
        by_section_group[doc.section][base_notion_id(doc.notion_id)].append(doc)

    splits: dict[str, list[NotionDoc]] = {"train": [], "val": [], "test": []}
    for section in sorted(by_section_group):
        groups = list(by_section_group[section].values())
        rng.shuffle(groups)
        n = len(groups)
        if n == 1:
            n_val, n_test = 0, 0
        elif n == 2:
            n_val, n_test = 0, 1
        else:
            n_val = max(1, round(n * cfg.val_ratio))
            n_test = max(1, round(n * cfg.test_ratio))
            if n_val + n_test >= n:
                n_val = 1
                n_test = 1

        for grp in groups[:n_test]:
            splits["test"].extend(grp)
        for grp in groups[n_test : n_test + n_val]:
            splits["val"].extend(grp)
        for grp in groups[n_test + n_val :]:
            splits["train"].extend(grp)

    return splits


def _make_natural_query(ch: Chunk, rng: random.Random) -> str:
    title = ch.title.strip().rstrip(":")
    heading = ch.heading.strip().rstrip(":")
    section = ch.section.strip()
    low_title = title.lower()

    if ch.kind == "database":
        first_line = ch.raw_body.splitlines()[0] if ch.raw_body else ""
        for col in TITLE_COLS:
            m = re.search(rf"{re.escape(col)}:\s*([^|\n]{{3,80}})", first_line)
            if m:
                item = m.group(1).strip()
                return f"In UW Orbital {section} {title}, what is recorded for {item}?"
        return f"What entries are listed in the {section} {title} database?"

    if low_title.startswith(("how to ", "using ", "downloading ", "accessing ")):
        if heading and heading.lower() != low_title:
            return f"{title} ({heading})?"
        return f"{title}?"

    if heading and heading.lower() != low_title and len(heading) >= 4:
        templates = [
            f"What does UW Orbital {section} {title} say about {heading}?",
            f"{section} {title}: {heading}",
            f"Explain {heading} in {title} ({section}).",
        ]
        return rng.choice(templates)

    templates = [
        f"What is covered in UW Orbital's {section} page '{title}'?",
        f"{section} {title} overview and technical details",
        f"Summarize {title} in UW Orbital {section}.",
    ]
    return rng.choice(templates)


def _extract_detail_query_and_answer(ch: Chunk) -> tuple[str, str] | None:
    """Extract a focused factual query/answer pair from structured bullet lines if present."""
    for line in ch.raw_body.splitlines():
        m = BULLET_KV_RE.match(line.strip())
        if not m:
            continue
        key, val = m.group(1).strip(), m.group(2).strip()
        if len(key.split()) > 8 or key.lower() in ("note", "notes", "example", "todo"):
            continue
        q = f"According to UW Orbital {ch.section} ({ch.title}), what is {key}?"
        a = f"According to [{ch.title}]({ch.path}), {key} is: {val}\n\nSources: [{ch.title}]({ch.path})"
        return q, a
    return None


def _extract_grounded_answer(ch: Chunk, max_chars: int = 580) -> str:
    """Build a strictly grounded, citation-backed target answer directly from the chunk body."""
    lines = [ln.strip() for ln in ch.raw_body.splitlines() if ln.strip()]
    selected: list[str] = []
    total = 0
    for ln in lines:
        if total + len(ln) > max_chars and selected:
            break
        selected.append(ln)
        total += len(ln) + 1
        if len(selected) >= 6:
            break

    excerpt = "\n".join(selected).strip()
    if len(excerpt) > max_chars:
        excerpt = excerpt[:max_chars].rsplit(" ", 1)[0].rstrip(".,;:") + "..."

    heading_note = (
        f" under '{ch.heading}'"
        if ch.heading and ch.heading.lower() != ch.title.lower()
        else ""
    )
    return (
        f"Based on [{ch.title}]({ch.path}) ({ch.section}{heading_note}):\n\n"
        f"{excerpt}\n\n"
        f"Sources: [{ch.title}]({ch.path})"
    )


def format_qa_user_prompt(question: str, context_chunks: list[Chunk]) -> str:
    blocks = []
    for idx, ch in enumerate(context_chunks, start=1):
        blocks.append(
            f"[{idx}] Title: {ch.title} | Section: {ch.section} | Path: {ch.path}\n{ch.text}"
        )
    joined = "\n\n---\n\n".join(blocks)
    return f"Context excerpts from UW Orbital Notion:\n\n{joined}\n\nQuestion: {question}"


def build_pairs_for_chunks(
    chunks: list[Chunk],
    *,
    seed: int,
    max_pairs_per_doc: int = 4,
    qa_limit: int = 2200,
    unanswerable_ratio: float = 0.20,
) -> tuple[list[dict], list[dict], list[dict]]:
    """Build retriever, reranker, and grounded QA datasets strictly within one split."""
    if not chunks:
        return [], [], []

    rng = random.Random(seed)
    bm25 = SimpleBM25(chunks)
    path_to_lead: dict[str, Chunk] = {}
    chunks_by_doc: dict[str, list[Chunk]] = defaultdict(list)

    for ch in chunks:
        chunks_by_doc[ch.notion_id].append(ch)
        if ch.chunk_idx == 0 and ch.path not in path_to_lead:
            path_to_lead[ch.path] = ch

    retriever_rows: list[dict] = []
    reranker_rows: list[dict] = []
    qa_positive_candidates: list[tuple[str, Chunk, str]] = []

    for nid in sorted(chunks_by_doc):
        doc_chunks = chunks_by_doc[nid]
        picked = doc_chunks[:max_pairs_per_doc]
        if len(doc_chunks) > max_pairs_per_doc:
            extra = rng.sample(doc_chunks[1:], min(max_pairs_per_doc - 1, len(doc_chunks) - 1))
            picked = [doc_chunks[0], *extra]

        for ch in picked:
            q = _make_natural_query(ch, rng)
            base_id = base_notion_id(ch.notion_id)
            negs = [chunks[i] for i, _ in bm25.search(q, top_k=6, exclude_base_id=base_id)]
            hard_neg_text = negs[0].text if negs else ""

            retriever_rows.append(
                {
                    "query": q,
                    "positive": ch.text,
                    "negative": hard_neg_text,
                    "chunk_id": ch.chunk_id,
                    "notion_id": ch.notion_id,
                    "section": ch.section,
                    "title": ch.title,
                    "path": ch.path,
                }
            )

            reranker_rows.append(
                {
                    "query": q,
                    "passage": ch.text,
                    "label": 1.0,
                    "chunk_id": ch.chunk_id,
                    "notion_id": ch.notion_id,
                }
            )
            for neg in negs[:3]:
                reranker_rows.append(
                    {
                        "query": q,
                        "passage": neg.text,
                        "label": 0.0,
                        "chunk_id": neg.chunk_id,
                        "notion_id": neg.notion_id,
                    }
                )

            qa_positive_candidates.append((q, ch, _extract_grounded_answer(ch)))

            detail = _extract_detail_query_and_answer(ch)
            if detail is not None:
                dq, da = detail
                retriever_rows.append(
                    {
                        "query": dq,
                        "positive": ch.text,
                        "negative": hard_neg_text,
                        "chunk_id": ch.chunk_id,
                        "notion_id": ch.notion_id,
                        "section": ch.section,
                        "title": ch.title,
                        "path": ch.path,
                    }
                )
                qa_positive_candidates.append((dq, ch, da))

        # Add internal human-authored Notion links as cross-document positive pairs within the same split.
        lead = doc_chunks[0]
        for target_path in lead.out_links[:3]:
            target_ch = path_to_lead.get(target_path)
            if target_ch is None or base_notion_id(target_ch.notion_id) == base_notion_id(lead.notion_id):
                continue
            lq = f"From {lead.section} ({lead.title}), what is documented in {target_ch.title}?"
            negs = [
                chunks[i]
                for i, _ in bm25.search(lq, top_k=3, exclude_base_id=base_notion_id(target_ch.notion_id))
            ]
            retriever_rows.append(
                {
                    "query": lq,
                    "positive": target_ch.text,
                    "negative": negs[0].text if negs else "",
                    "chunk_id": target_ch.chunk_id,
                    "notion_id": target_ch.notion_id,
                    "section": target_ch.section,
                    "title": target_ch.title,
                    "path": target_ch.path,
                }
            )

    # Assemble balanced grounded QA SFT dataset (section-balanced, rich chunks prioritized, distinct distractors).
    by_section_qa: dict[str, list[tuple[str, Chunk, str]]] = defaultdict(list)
    for item in qa_positive_candidates:
        by_section_qa[item[1].section].append(item)
    for sec_list in by_section_qa.values():
        # Prefer richer technical chunks (>= 35 words) ahead of tiny stubs while keeping diversity.
        rng.shuffle(sec_list)
        sec_list.sort(key=lambda it: 0 if len(it[1].raw_body.split()) >= 35 else 1)

    n_pos_target = int(qa_limit * (1.0 - unanswerable_ratio))
    selected_pos: list[tuple[str, Chunk, str]] = []
    sec_names = sorted(by_section_qa)
    weights = {s: max(1.0, len(by_section_qa[s]) ** 0.65) for s in sec_names}
    total_w = sum(weights.values()) or 1.0
    cursors = {s: 0 for s in sec_names}
    for s in sec_names:
        quota = min(len(by_section_qa[s]), max(1, round(n_pos_target * weights[s] / total_w)))
        selected_pos.extend(by_section_qa[s][:quota])
        cursors[s] = quota
    if len(selected_pos) < n_pos_target:
        leftovers = [
            item for s in sec_names for item in by_section_qa[s][cursors[s] :]
        ]
        rng.shuffle(leftovers)
        selected_pos.extend(leftovers[: n_pos_target - len(selected_pos)])
    selected_pos = selected_pos[:n_pos_target]

    qa_rows: list[dict] = []

    def _pick_distinct_distractors(
        query: str,
        gold_ch: Chunk,
        count: int,
        *,
        exclude_same_title: bool = False,
    ) -> list[Chunk]:
        base_id = base_notion_id(gold_ch.notion_id)
        gold_title_low = gold_ch.title.strip().lower()
        picked: list[Chunk] = []
        seen_docs: set[str] = {base_id}
        for idx, _ in bm25.search(query, top_k=24, exclude_base_id=base_id):
            cand = chunks[idx]
            cand_base = base_notion_id(cand.notion_id)
            if cand_base in seen_docs:
                continue
            if exclude_same_title and cand.title.strip().lower() == gold_title_low:
                continue
            seen_docs.add(cand_base)
            picked.append(cand)
            if len(picked) >= count:
                break
        return picked

    for q, gold_ch, ans in selected_pos:
        distractors = _pick_distinct_distractors(q, gold_ch, count=2)
        ctx = [gold_ch, *distractors]
        rng.shuffle(ctx)
        qa_rows.append(
            {
                "system": QA_SYSTEM_PROMPT,
                "user": format_qa_user_prompt(q, ctx),
                "assistant": ans,
                "question": q,
                "answerable": True,
                "gold_path": gold_ch.path,
                "gold_title": gold_ch.title,
                "notion_id": gold_ch.notion_id,
            }
        )

    n_unans_target = min(
        qa_limit - len(qa_rows),
        max(1, int(len(qa_rows) * (unanswerable_ratio / max(0.05, 1.0 - unanswerable_ratio)))),
    )
    selected_keys = {(q, ch.chunk_id) for q, ch, _ in selected_pos}
    unans_pool = [
        it for it in qa_positive_candidates if (it[0], it[1].chunk_id) not in selected_keys
    ] or list(selected_pos)
    rng.shuffle(unans_pool)
    for q, gold_ch, _ in unans_pool:
        if len(qa_rows) >= len(selected_pos) + n_unans_target:
            break
        distractors = _pick_distinct_distractors(q, gold_ch, count=3, exclude_same_title=True)
        if len(distractors) < 2:
            continue
        titles = ", ".join(f"[{d.title}]({d.path})" for d in distractors[:2])
        refusal = (
            "I do not have enough information in the provided UW Orbital Notion excerpts to answer this question. "
            f"The retrieved excerpts cover {titles}, which do not contain the requested details."
        )
        qa_rows.append(
            {
                "system": QA_SYSTEM_PROMPT,
                "user": format_qa_user_prompt(q, distractors),
                "assistant": refusal,
                "question": q,
                "answerable": False,
                "gold_path": "",
                "gold_title": "",
                "notion_id": gold_ch.notion_id,
            }
        )

    rng.shuffle(reranker_rows)
    rng.shuffle(qa_rows)
    return retriever_rows, reranker_rows, qa_rows


def write_jsonl(path: Path, rows: list[dict]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(path.suffix + ".tmp")
    with tmp.open("w", encoding="utf-8") as f:
        for row in rows:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
    tmp.replace(path)


def read_jsonl(path: Path) -> list[dict]:
    if not path.is_file():
        return []
    rows: list[dict] = []
    with path.open("r", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                rows.append(json.loads(line))
    return rows


def build_and_save_datasets(
    docs: list[NotionDoc],
    splits_dir: Path,
    replay_path: Path,
    cfg: PipelineConfig | None = None,
) -> DatasetSummary:
    """Create leak-free train/val/test datasets + seed the continual-learning replay buffer."""
    cfg = cfg or PipelineConfig()
    splits_dir.mkdir(parents=True, exist_ok=True)
    doc_splits = split_documents_stratified(docs, cfg)

    split_meta: dict[str, list[dict]] = {}
    counts: dict[str, int] = {}

    for split_name, qa_cap in (("train", 2400), ("val", 260), ("test", 260)):
        sdocs = doc_splits[split_name]
        schunks: list[Chunk] = []
        for d in sdocs:
            schunks.extend(chunk_document(d, cfg))

        seed_offset = {"train": 0, "val": 101, "test": 202}[split_name]
        ret, rer, qa = build_pairs_for_chunks(
            schunks,
            seed=cfg.seed + seed_offset,
            max_pairs_per_doc=4 if split_name == "train" else 2,
            qa_limit=qa_cap,
        )

        write_jsonl(splits_dir / f"chunks_{split_name}.jsonl", [
            {
                "chunk_id": c.chunk_id,
                "notion_id": c.notion_id,
                "chunk_idx": c.chunk_idx,
                "section": c.section,
                "title": c.title,
                "path": c.path,
                "notion_url": c.notion_url,
                "kind": c.kind,
                "heading": c.heading,
                "text": c.text,
            }
            for c in schunks
        ])
        write_jsonl(splits_dir / f"retriever_{split_name}.jsonl", ret)
        write_jsonl(splits_dir / f"reranker_{split_name}.jsonl", rer)
        write_jsonl(splits_dir / f"qa_{split_name}.jsonl", qa)

        split_meta[split_name] = [
            {
                "notion_id": d.notion_id,
                "path": d.path,
                "section": d.section,
                "content_hash": d.content_hash,
            }
            for d in sdocs
        ]
        counts[f"retriever_{split_name}"] = len(ret)
        counts[f"reranker_{split_name}"] = len(rer)
        counts[f"qa_{split_name}"] = len(qa)

    (splits_dir / "doc_splits.json").write_text(
        json.dumps(split_meta, indent=2),
        encoding="utf-8",
    )

    # Seed continual-learning replay buffer from train split so future incremental retraining avoids forgetting.
    rng = random.Random(cfg.seed)
    train_ret = read_jsonl(splits_dir / "retriever_train.jsonl")
    train_rer = read_jsonl(splits_dir / "reranker_train.jsonl")
    train_qa = read_jsonl(splits_dir / "qa_train.jsonl")
    doc_hashes = {d.notion_id: d.content_hash for d in doc_splits["train"]}

    replay_entries: list[dict] = []
    for task_name, pool, cap in (
        ("retriever", train_ret, 1800),
        ("reranker", train_rer, 1800),
        ("qa", train_qa, 800),
    ):
        sample = rng.sample(pool, min(cap, len(pool))) if pool else []
        for row in sample:
            nid = row.get("notion_id", "")
            replay_entries.append(
                {
                    "task": task_name,
                    "notion_id": nid,
                    "content_hash": doc_hashes.get(nid, ""),
                    "payload": row,
                }
            )
    write_jsonl(replay_path, replay_entries)

    return DatasetSummary(
        train_docs=len(doc_splits["train"]),
        val_docs=len(doc_splits["val"]),
        test_docs=len(doc_splits["test"]),
        retriever_train=counts["retriever_train"],
        retriever_val=counts["retriever_val"],
        retriever_test=counts["retriever_test"],
        reranker_train=counts["reranker_train"],
        reranker_val=counts["reranker_val"],
        reranker_test=counts["reranker_test"],
        qa_train=counts["qa_train"],
        qa_val=counts["qa_val"],
        qa_test=counts["qa_test"],
    )


def update_replay_and_build_continual_batch(
    all_docs: list[NotionDoc],
    changed_docs: list[NotionDoc],
    deleted_ids: set[str],
    replay_path: Path,
    cfg: PipelineConfig | None = None,
) -> tuple[list[dict], list[dict], list[dict]]:
    """Prune stale docs from replay buffer, generate fresh pairs for changed docs, and mix for continual training."""
    cfg = cfg or PipelineConfig()
    rng = random.Random(cfg.seed)

    changed_ids = {d.notion_id for d in changed_docs}
    stale_ids = changed_ids | deleted_ids

    existing_replay = [
        entry for entry in read_jsonl(replay_path) if entry.get("notion_id") not in stale_ids
    ]

    # Mine hard negatives for changed docs against the full current corpus so negatives stay realistic.
    all_chunks: list[Chunk] = []
    changed_chunks: list[Chunk] = []
    for d in all_docs:
        dchunks = chunk_document(d, cfg)
        all_chunks.extend(dchunks)
        if d.notion_id in changed_ids:
            changed_chunks.extend(dchunks)

    new_ret, new_rer, new_qa = build_pairs_for_chunks(
        changed_chunks if len(changed_chunks) >= 8 else all_chunks,
        seed=cfg.seed + len(changed_docs),
        max_pairs_per_doc=4,
        qa_limit=max(120, len(changed_docs) * 4),
    )
    if len(changed_chunks) < 8:
        new_ret = [r for r in new_ret if r.get("notion_id") in changed_ids]
        new_rer = [r for r in new_rer if r.get("notion_id") in changed_ids]
        new_qa = [r for r in new_qa if r.get("notion_id") in changed_ids]

    old_ret = [e["payload"] for e in existing_replay if e.get("task") == "retriever"]
    old_rer = [e["payload"] for e in existing_replay if e.get("task") == "reranker"]
    old_qa = [e["payload"] for e in existing_replay if e.get("task") == "qa"]

    # Mix 1:2 new-to-replay ratio so new Notion updates adapt weights without catastrophic forgetting.
    mix_ret = new_ret + rng.sample(old_ret, min(len(old_ret), max(200, len(new_ret) * 2)))
    mix_rer = new_rer + rng.sample(old_rer, min(len(old_rer), max(300, len(new_rer) * 2)))
    mix_qa = new_qa + rng.sample(old_qa, min(len(old_qa), max(120, len(new_qa) * 2)))

    doc_hashes = {d.notion_id: d.content_hash for d in all_docs}
    updated_replay = list(existing_replay)
    for task_name, rows in (("retriever", new_ret), ("reranker", new_rer), ("qa", new_qa)):
        for r in rows:
            nid = r.get("notion_id", "")
            updated_replay.append(
                {
                    "task": task_name,
                    "notion_id": nid,
                    "content_hash": doc_hashes.get(nid, ""),
                    "payload": r,
                }
            )

    # Cap replay buffer per task to keep disk and retrain time bounded.
    capped: list[dict] = []
    for task_name, cap in (("retriever", 1800), ("reranker", 1800), ("qa", 800)):
        t_items = [e for e in updated_replay if e.get("task") == task_name]
        if len(t_items) > cap:
            t_items = rng.sample(t_items, cap)
        capped.extend(t_items)
    write_jsonl(replay_path, capped)

    rng.shuffle(mix_ret)
    rng.shuffle(mix_rer)
    rng.shuffle(mix_qa)
    return mix_ret, mix_rer, mix_qa
