"""Notion Markdown/CSV loader, Notion-XML cleaner, and section-aware chunker."""

from __future__ import annotations

import csv
import hashlib
import json
import posixpath
import re
from dataclasses import dataclass, field
from pathlib import Path
from urllib.parse import unquote

from orbital_nlp.config import PipelineConfig

FRONTMATTER_RE = re.compile(r"\A---\r?\n(.*?)\r?\n---\r?\n?", re.DOTALL)
YAML_KV_RE = re.compile(r'^([a-zA-Z0-9_]+):\s*"((?:\\.|[^"\\])*)"\s*$')

# Raw Notion MCP metadata/schema blocks that pollute database .md wrapper pages and blank row shells.
STRIP_BLOCK_TAGS_RE = re.compile(
    r"<(?:data-source-state|parent-data-source-schema|views|ancestor-path|properties|iconMetadata|sqlite-table|templates|template)\b[^>]*>.*?</(?:data-source-state|parent-data-source-schema|views|ancestor-path|properties|iconMetadata|sqlite-table|templates|template)>",
    re.DOTALL | re.IGNORECASE,
)
FETCH_HEADER_RE = re.compile(
    r'^Here is the result of "fetch" for the (?:Page|Database|Data Source) with URL .*?:\s*$',
    re.IGNORECASE | re.MULTILINE,
)
NOTION_MCP_BOILERPLATE_RE = re.compile(
    r"(?:This page is blank and has no content\.?"
    r"|Here are the Database's Data Sources:"
    r"|You can use the \"fetch\" tool on the URL of any Data Source to see its full schema configuration\."
    r"|Here is the database's configurable state:"
    r"|Properties with `?readOnly:\s*true`? are synced or system-managed\."
    r"|Do not try to update their values with page update tools\."
    r"|The title of this (?:Database|Data Source) is:[^\n]*)",
    re.IGNORECASE,
)
CLOSING_NOISE_RE = re.compile(
    r"</(?:parent-data-source-schema|data-source-state|views|ancestor-path|properties|templates|template|blank-page)>",
    re.IGNORECASE,
)
IMAGE_TAG_RE = re.compile(r"<image\b([^>]*)>(.*?)</image>|<image\b([^>]*)/>", re.DOTALL | re.IGNORECASE)
DATE_TAG_RE = re.compile(r"<date\b([^>]*)/?>(?:</date>)?", re.IGNORECASE)
TODO_TAG_RE = re.compile(r"<todo\b([^>]*)>(.*?)</todo>", re.DOTALL | re.IGNORECASE)
BOOKMARK_TAG_RE = re.compile(
    r"<(?:bookmark|link-preview|embed|file|pdf|video)\b([^>]*)/?>(?:</(?:bookmark|link-preview|embed|file|pdf|video)>)?",
    re.DOTALL | re.IGNORECASE,
)
HEADING_TAG_RE = re.compile(r"<h([1-6])\b[^>]*>(.*?)</h\1>", re.DOTALL | re.IGNORECASE)
BREAK_TAG_RE = re.compile(r"</?br\b[^>]*/?>", re.IGNORECASE)
TABLE_CELL_END_RE = re.compile(r"</(?:td|th)>", re.IGNORECASE)
TABLE_ROW_END_RE = re.compile(r"</tr>", re.IGNORECASE)
LIST_ITEM_START_RE = re.compile(r"<li\b[^>]*>", re.IGNORECASE)
BLOCK_WRAPPER_RE = re.compile(
    r"</?(?:columns|column|p|div|ul|ol|li|table|thead|tbody|tr|td|th|col|colgroup|toggle|callout|quote|page|database|data-sources|data-source|content|synced_block|synced-block|details|summary|blank-page)\b[^>]*>",
    re.IGNORECASE,
)
INLINE_HTML_RE = re.compile(
    r"</?(?:b|i|u|s|em|strong|code|span|mark|sub|sup|font|mention|mention-page|mention-user|mention-date)\b[^>]*/?>",
    re.IGNORECASE,
)
MD_LINK_RE = re.compile(r"(!?)\[([^\]]+)\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
USER_URI_RE = re.compile(r"user://[0-9a-f-]{32,36}", re.IGNORECASE)
MULTI_BLANK_RE = re.compile(r"\n{3,}")
MD_HEADING_RE = re.compile(r"^(#{1,6})\s+(.+?)\s*$")
GENERIC_IMG_RE = re.compile(r"^(?:screenshot|image|img|untitled|photo|dsc|pxl|ahxt|\d+)", re.IGNORECASE)


@dataclass(frozen=True)
class NotionDoc:
    notion_id: str
    path: str
    title: str
    section: str
    notion_url: str
    kind: str  # "page" | "database"
    clean_text: str
    content_hash: str
    out_links: tuple[str, ...] = ()
    csv_rows: tuple[dict[str, str], ...] = ()


@dataclass(frozen=True)
class Chunk:
    chunk_id: str
    notion_id: str
    chunk_idx: int
    section: str
    title: str
    path: str
    notion_url: str
    kind: str
    heading: str
    text: str
    raw_body: str
    out_links: tuple[str, ...] = field(default_factory=tuple)


def parse_frontmatter(raw: str) -> tuple[dict[str, str], str]:
    m = FRONTMATTER_RE.match(raw)
    if not m:
        return {}, raw
    meta: dict[str, str] = {}
    for line in m.group(1).splitlines():
        kv = YAML_KV_RE.match(line.strip())
        if kv:
            val = kv.group(2).replace('\\"', '"').replace("\\\\", "\\")
            meta[kv.group(1)] = val
    return meta, raw[m.end() :]


def _image_replacement(match: re.Match[str]) -> str:
    attrs = match.group(1) or match.group(3) or ""
    caption = (match.group(2) or "").strip()
    if caption:
        clean_cap = INLINE_HTML_RE.sub("", caption).strip()
        if len(clean_cap) >= 4:
            return f"[Figure: {clean_cap}]"
    name_m = re.search(r"name=([^&\"'\s>]+)", attrs)
    if not name_m:
        return ""
    name = unquote(name_m.group(1)).strip()
    stem = Path(name).stem.replace("_", " ").replace("-", " ").strip()
    if len(stem) < 4 or GENERIC_IMG_RE.match(stem):
        return ""
    return f"[Figure: {stem}]"


def _date_replacement(match: re.Match[str]) -> str:
    attrs = match.group(1)
    start_m = re.search(r'start="([^"]+)"', attrs)
    end_m = re.search(r'end="([^"]+)"', attrs)
    if start_m and end_m:
        return f"{start_m.group(1)} to {end_m.group(1)}"
    if start_m:
        return start_m.group(1)
    return ""


def _todo_replacement(match: re.Match[str]) -> str:
    attrs, inner = match.group(1), match.group(2).strip()
    checked = 'checked="true"' in attrs.lower()
    mark = "x" if checked else " "
    return f"\n- [{mark}] {inner}\n" if inner else ""


def _bookmark_replacement(match: re.Match[str]) -> str:
    attrs = match.group(1)
    url_m = re.search(r'(?:url|source)="([^"]+)"', attrs)
    name_m = re.search(r"name=([^&\"'\s>]+)", attrs)
    if name_m:
        return f"[Attachment: {unquote(name_m.group(1)).strip()}]"
    if url_m:
        url = url_m.group(1).strip()
        if url.startswith(("http://", "https://")):
            return f"[Link: {url}]"
    return ""


def extract_internal_links(body: str, doc_rel_path: str) -> tuple[str, ...]:
    base_dir = posixpath.dirname(doc_rel_path.replace("\\", "/"))
    links: list[str] = []
    seen: set[str] = set()
    for m in MD_LINK_RE.finditer(body):
        if m.group(1) == "!":
            continue
        dest = m.group(3).split("#", 1)[0].strip()
        if not dest or "://" in dest or dest.startswith("mailto:"):
            continue
        decoded = unquote(dest)
        resolved = posixpath.normpath(posixpath.join(base_dir, decoded))
        if resolved.startswith(".."):
            continue
        if resolved.endswith(".md") and resolved not in seen:
            seen.add(resolved)
            links.append(resolved)
    return tuple(links)


def clean_notion_markdown(body: str) -> str:
    text = body.replace("\r\n", "\n").replace("\r", "\n")
    text = STRIP_BLOCK_TAGS_RE.sub("\n", text)
    text = re.sub(
        r"<(?:unknown|blank-page|empty-block|table_of_contents|synced-block-reference|parent-data-source-schema|templates|template)\b[^>]*/?>",
        "",
        text,
        flags=re.IGNORECASE,
    )
    text = CLOSING_NOISE_RE.sub("", text)
    text = FETCH_HEADER_RE.sub("", text)
    text = DATE_TAG_RE.sub(_date_replacement, text)
    text = TODO_TAG_RE.sub(_todo_replacement, text)
    text = IMAGE_TAG_RE.sub(_image_replacement, text)
    text = BOOKMARK_TAG_RE.sub(_bookmark_replacement, text)

    def _heading_sub(m: re.Match[str]) -> str:
        level = min(int(m.group(1)), 4)
        inner = INLINE_HTML_RE.sub("", m.group(2)).strip()
        inner = re.sub(r"\s+", " ", inner)
        return f"\n{'#' * level} {inner}\n" if inner else "\n"

    text = HEADING_TAG_RE.sub(_heading_sub, text)
    text = BREAK_TAG_RE.sub("\n", text)
    text = TABLE_CELL_END_RE.sub(" | ", text)
    text = TABLE_ROW_END_RE.sub("\n", text)
    text = LIST_ITEM_START_RE.sub("\n- ", text)
    text = BLOCK_WRAPPER_RE.sub("\n", text)
    text = INLINE_HTML_RE.sub("", text)

    # Convert Markdown links into readable text while keeping external URLs when useful.
    def _link_sub(m: re.Match[str]) -> str:
        is_img, label, dest = m.group(1), m.group(2).strip(), m.group(3).strip()
        if is_img:
            return f"[Image: {label}]" if label else ""
        if dest.startswith(("http://", "https://")) and label != dest:
            return f"{label} ({dest})"
        return label

    text = MD_LINK_RE.sub(_link_sub, text)
    text = USER_URI_RE.sub("[member]", text)
    text = FETCH_HEADER_RE.sub("", text)
    text = NOTION_MCP_BOILERPLATE_RE.sub("", text)

    cleaned_lines: list[str] = []
    for raw_line in text.splitlines():
        line = re.sub(r"[ \t]+", " ", raw_line).strip()
        if line in ("", "-", "---"):
            if cleaned_lines and cleaned_lines[-1] != "":
                cleaned_lines.append("")
            continue
        cleaned_lines.append(line)

    out = "\n".join(cleaned_lines)
    out = MULTI_BLANK_RE.sub("\n\n", out).strip()
    return out


def _clean_csv_cell(val: str) -> str:
    s = val.strip()
    if not s:
        return ""
    if s.startswith("[") and s.endswith("]"):
        try:
            parsed = json.loads(s)
            if isinstance(parsed, list):
                items = [USER_URI_RE.sub("[member]", str(x).strip()) for x in parsed if str(x).strip()]
                s = ", ".join(items)
        except (json.JSONDecodeError, ValueError):
            pass
    s = BREAK_TAG_RE.sub("; ", s)
    s = DATE_TAG_RE.sub(_date_replacement, s)
    s = INLINE_HTML_RE.sub("", s)
    s = USER_URI_RE.sub("[member]", s)
    return re.sub(r"\s+", " ", s).strip()


def parse_notion_csv(csv_path: Path) -> tuple[str, tuple[dict[str, str], ...]]:
    rows: list[dict[str, str]] = []
    with csv_path.open("r", encoding="utf-8", errors="replace", newline="") as f:
        reader = csv.DictReader(f)
        if not reader.fieldnames:
            return "", ()
        keep_cols = [
            col
            for col in reader.fieldnames
            if col
            and not col.endswith(":is_datetime")
            and col.lower() not in ("url",)
        ]
        for raw_row in reader:
            cleaned: dict[str, str] = {}
            for col in keep_cols:
                val = _clean_csv_cell(raw_row.get(col) or "")
                if val:
                    cleaned[col] = val
            if cleaned:
                rows.append(cleaned)

    if not rows:
        return "", ()

    lines: list[str] = []
    for row in rows:
        parts = [f"{k}: {v}" for k, v in row.items()]
        lines.append("- " + " | ".join(parts))
    return "\n".join(lines), tuple(rows)


def stable_hash(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def load_notion_corpus(
    notion_dir: Path,
    cfg: PipelineConfig | None = None,
) -> list[NotionDoc]:
    """Load all synced Markdown pages and CSV databases, excluding configured sections."""
    cfg = cfg or PipelineConfig()
    if not notion_dir.is_dir():
        raise FileNotFoundError(f"Notion data directory not found: {notion_dir}")

    excluded = {s.strip().lower() for s in cfg.excluded_sections}
    manifest_map: dict[str, dict[str, str]] = {}
    manifest_path = notion_dir / "manifest.json"
    if manifest_path.is_file():
        for rec in json.loads(manifest_path.read_text(encoding="utf-8")):
            rel = str(rec.get("path", "")).replace("\\", "/")
            if rel:
                manifest_map[rel] = rec

    docs: list[NotionDoc] = []
    all_files = sorted(
        p
        for p in notion_dir.rglob("*")
        if p.is_file() and p.suffix.lower() in (".md", ".csv") and p.name != "INDEX.md"
    )

    for fp in all_files:
        rel = fp.relative_to(notion_dir).as_posix()
        top_section = rel.split("/", 1)[0]
        rec = manifest_map.get(rel, {})
        section = (rec.get("section") or top_section).strip()
        if section.lower() in excluded:
            continue

        suffix = fp.suffix.lower()
        if suffix == ".md":
            raw = fp.read_text(encoding="utf-8", errors="replace")
            fm, body = parse_frontmatter(raw)
            title = (fm.get("title") or rec.get("title") or fp.stem).strip()
            notion_id = (fm.get("notion_id") or rec.get("notion_id") or f"md:{stable_hash(rel)[:16]}").strip()
            notion_url = (fm.get("notion_url") or rec.get("notion_url") or "").strip()
            out_links = extract_internal_links(body, rel)
            clean_text = clean_notion_markdown(body)
            if len(clean_text) < cfg.min_chunk_chars:
                continue
            docs.append(
                NotionDoc(
                    notion_id=notion_id,
                    path=rel,
                    title=title,
                    section=section,
                    notion_url=notion_url,
                    kind="page",
                    clean_text=clean_text,
                    content_hash=stable_hash(f"{title}\n{section}\n{clean_text}"),
                    out_links=out_links,
                )
            )
        else:
            clean_text, csv_rows = parse_notion_csv(fp)
            if len(clean_text) < cfg.min_chunk_chars:
                continue
            title = (rec.get("title") or fp.stem).strip()
            base_id = (rec.get("notion_id") or stable_hash(rel)[:16]).strip()
            # Distinguish companion .csv from its .md wrapper page with a deterministic key.
            notion_id = f"{base_id}:csv"
            notion_url = (rec.get("notion_url") or "").strip()
            docs.append(
                NotionDoc(
                    notion_id=notion_id,
                    path=rel,
                    title=title,
                    section=section,
                    notion_url=notion_url,
                    kind="database",
                    clean_text=clean_text,
                    content_hash=stable_hash(f"{title}\n{section}\n{clean_text}"),
                    csv_rows=csv_rows,
                )
            )

    return docs


def _split_markdown_sections(text: str, default_heading: str) -> list[tuple[str, str]]:
    sections: list[tuple[str, str]] = []
    heading = default_heading
    buf: list[str] = []

    for line in text.splitlines():
        m = MD_HEADING_RE.match(line)
        if m:
            body = "\n".join(buf).strip()
            if body:
                sections.append((heading, body))
            heading = m.group(2).strip()
            buf = []
        else:
            buf.append(line)

    tail = "\n".join(buf).strip()
    if tail:
        sections.append((heading, tail))
    return sections


def _split_words_with_overlap(text: str, target_words: int, overlap_words: int) -> list[str]:
    paras = [p.strip() for p in text.split("\n\n") if p.strip()]
    if not paras:
        return []

    chunks: list[str] = []
    cur_parts: list[str] = []
    cur_words = 0

    for para in paras:
        pw = len(para.split())
        if pw > target_words * 1.4:
            if cur_parts:
                chunks.append("\n\n".join(cur_parts))
                cur_parts, cur_words = [], 0
            words = para.split()
            step = max(1, target_words - overlap_words)
            for start in range(0, len(words), step):
                piece = " ".join(words[start : start + target_words]).strip()
                if piece:
                    chunks.append(piece)
                if start + target_words >= len(words):
                    break
            continue

        if cur_words + pw > target_words and cur_parts:
            chunks.append("\n\n".join(cur_parts))
            # Retain trailing overlap words for continuity across chunk boundaries.
            tail_words = " ".join(cur_parts).split()[-overlap_words:] if overlap_words > 0 else []
            cur_parts = [" ".join(tail_words), para] if tail_words else [para]
            cur_words = len(tail_words) + pw
        else:
            cur_parts.append(para)
            cur_words += pw

    if cur_parts:
        chunks.append("\n\n".join(cur_parts))
    return chunks


def _chunk_csv_doc(doc: NotionDoc, cfg: PipelineConfig) -> list[Chunk]:
    lines = [ln for ln in doc.clean_text.splitlines() if ln.strip()]
    chunks: list[Chunk] = []
    cur_lines: list[str] = []
    cur_words = 0

    def flush() -> None:
        if not cur_lines:
            return
        body = "\n".join(cur_lines).strip()
        if len(body) < cfg.min_chunk_chars:
            return
        idx = len(chunks)
        header = f"Section: {doc.section} | Database: {doc.title} | Rows {idx + 1}"
        chunks.append(
            Chunk(
                chunk_id=f"{doc.notion_id}#{idx}",
                notion_id=doc.notion_id,
                chunk_idx=idx,
                section=doc.section,
                title=doc.title,
                path=doc.path,
                notion_url=doc.notion_url,
                kind=doc.kind,
                heading=f"{doc.title} (table part {idx + 1})",
                text=f"{header}\n{body}",
                raw_body=body,
            )
        )

    for ln in lines:
        w = len(ln.split())
        if cur_words + w > cfg.chunk_target_words and cur_lines:
            flush()
            cur_lines = [ln]
            cur_words = w
        else:
            cur_lines.append(ln)
            cur_words += w
    flush()
    return chunks


def chunk_document(doc: NotionDoc, cfg: PipelineConfig | None = None) -> list[Chunk]:
    cfg = cfg or PipelineConfig()
    if doc.kind == "database":
        return _chunk_csv_doc(doc, cfg)

    sections = _split_markdown_sections(doc.clean_text, default_heading=doc.title)
    chunks: list[Chunk] = []
    for heading, body in sections:
        pieces = _split_words_with_overlap(body, cfg.chunk_target_words, cfg.chunk_overlap_words)
        for piece in pieces:
            if len(piece) < cfg.min_chunk_chars:
                continue
            idx = len(chunks)
            breadcrumb = f"Section: {doc.section} | Page: {doc.title}"
            if heading and heading.lower() != doc.title.lower():
                breadcrumb += f" | Heading: {heading}"
            chunks.append(
                Chunk(
                    chunk_id=f"{doc.notion_id}#{idx}",
                    notion_id=doc.notion_id,
                    chunk_idx=idx,
                    section=doc.section,
                    title=doc.title,
                    path=doc.path,
                    notion_url=doc.notion_url,
                    kind=doc.kind,
                    heading=heading or doc.title,
                    text=f"{breadcrumb}\n{piece}",
                    raw_body=piece,
                    out_links=doc.out_links if idx == 0 else (),
                )
            )
    return chunks


def chunk_corpus(docs: list[NotionDoc], cfg: PipelineConfig | None = None) -> list[Chunk]:
    cfg = cfg or PipelineConfig()
    all_chunks: list[Chunk] = []
    for doc in docs:
        all_chunks.extend(chunk_document(doc, cfg))
    return all_chunks
