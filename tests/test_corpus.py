"""Tests for Notion corpus parsing, Private/ exclusion, XML cleaning, and chunking."""

from pathlib import Path

from orbital_nlp.config import PipelineConfig
from orbital_nlp.corpus import (
    chunk_document,
    clean_notion_markdown,
    extract_internal_links,
    load_notion_corpus,
    parse_frontmatter,
)


def test_parse_frontmatter_and_strip_notion_xml_noise() -> None:
    raw = (
        '---\n'
        'title: "CSDC-7 Power Budget"\n'
        'notion_id: "abc123"\n'
        'notion_url: "https://app.notion.com/p/uworbital/abc123"\n'
        'section: "Electrical"\n'
        'path: "Electrical/Power.md"\n'
        '---\n\n'
        '<data-source-state>{"huge":"json"}</data-source-state>\n'
        '<columns><column ratio="50">\n'
        '<h1 color="blue_bg">Solar Input</h1>\n'
        '<p><b>Peak power:</b> 12W via MPPT.</p>\n'
        '<unknown url="https://app.notion.com/p/x" alt="alias" />\n'
        '<image source="notion-file-block://a/b?name=Screenshot_2026.png" />\n'
        '<image source="notion-file-block://a/b?name=EPS_Block_Diagram.png" />\n'
        '</column></columns>\n'
    )
    meta, body = parse_frontmatter(raw)
    assert meta["title"] == "CSDC-7 Power Budget"
    assert meta["section"] == "Electrical"

    clean = clean_notion_markdown(body)
    assert '{"huge":"json"}' not in clean
    assert "<unknown" not in clean
    assert "Screenshot_2026" not in clean
    assert "[Figure: EPS Block Diagram]" in clean
    assert "# Solar Input" in clean
    assert "Peak power: 12W via MPPT." in clean


def test_clean_notion_markdown_strips_blank_row_schema_and_formats_dates_and_todos() -> None:
    blank_row = (
        'Here is the result of "fetch" for the Page with URL https://app.notion.com/p/abc as of 2025-01-07T01:17:41Z:\n'
        "This page is blank and has no content.\n"
        "<parent-data-source-schema>{\"Name\":{\"type\":\"title\"}}</parent-data-source-schema>\n"
        "<blank-page/>\n"
    )
    assert clean_notion_markdown(blank_row) == ""

    rich = (
        '<p>Deadline: <date start="2026-09-01" end="2026-09-15" /></p>\n'
        '<todo checked="true">Verify PC104 pinout</todo>\n'
        '<todo checked="false">Run TVAC soak</todo>\n'
    )
    out = clean_notion_markdown(rich)
    assert "2026-09-01 to 2026-09-15" in out
    assert "- [x] Verify PC104 pinout" in out
    assert "- [ ] Run TVAC soak" in out
    assert "<date" not in out
    assert "<todo" not in out


def test_extract_internal_links_resolves_relative_paths_and_ignores_external() -> None:
    body = (
        "See [Onboarding](UW%20Orbital%20Home/Onboarding.md#start) and "
        "[External](https://example.com) and ![Img](pic.png)."
    )
    links = extract_internal_links(body, "General/UW Orbital Home.md")
    assert links == ("General/UW Orbital Home/Onboarding.md",)


def test_load_notion_corpus_excludes_private_and_parses_csv(tmp_path: Path) -> None:
    (tmp_path / "Private").mkdir()
    (tmp_path / "Private" / "1-1 notes.md").write_text(
        '---\ntitle: "1:1 notes"\nnotion_id: "priv1"\nsection: "Private"\npath: "Private/1-1 notes.md"\n---\n\nPersonal private content that must never enter training or indexing.\n',
        encoding="utf-8",
    )
    (tmp_path / "Software").mkdir()
    (tmp_path / "Software" / "Wiki.md").write_text(
        '---\ntitle: "Software Wiki"\nnotion_id: "sw1"\nsection: "Software"\npath: "Software/Wiki.md"\n---\n\n# Architecture\n\nFastAPI backend handles telemetry packets from the ground station.\n',
        encoding="utf-8",
    )
    (tmp_path / "Software" / "Wiki.csv").write_text(
        'Author,Doc name,Status,date:Due:is_datetime,url\n'
        '"[""user://11111111-2222-3333-4444-555566667777""]",Telemetry Spec,Published,0,https://app.notion.com/p/1\n',
        encoding="utf-8",
    )

    docs = load_notion_corpus(tmp_path, PipelineConfig(excluded_sections=("Private",)))
    sections = {d.section for d in docs}
    assert "Private" not in sections
    assert sections == {"Software"}
    assert len(docs) == 2

    csv_doc = next(d for d in docs if d.kind == "database")
    assert "Telemetry Spec" in csv_doc.clean_text
    assert "is_datetime" not in csv_doc.clean_text
    assert "user://" not in csv_doc.clean_text

    chunks = chunk_document(next(d for d in docs if d.kind == "page"))
    assert len(chunks) == 1
    assert "Section: Software | Page: Software Wiki | Heading: Architecture" in chunks[0].text
