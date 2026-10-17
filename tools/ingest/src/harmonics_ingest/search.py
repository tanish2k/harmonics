"""Full-text search over the book with SQLite FTS5.

One row per printed page (from chapter.md when stage 2 exists, else ocr.md),
plus one row per figure caption and per numbered equation. The index lives in
book/.cache/search.sqlite and is rebuilt from the Markdown in seconds.
"""

from __future__ import annotations

import json
import re
import sqlite3

from .book import CACHE_DIR, CHAPTERS, chapter_dir

DB_PATH = CACHE_DIR / "search.sqlite"
PAGE_MARK_RE = re.compile(r"<!-- page: book (\S+) / pdf (\d+) -->")
HEADING_RE = re.compile(r"^#{2,3} (.+)$", re.M)


def _section_for(sections: list[dict], book_page: int | None) -> str | None:
    best = None
    for s in sections:
        if book_page is not None and s["book_page"] <= book_page:
            best = f"{s['id']}. {s['title']}"
    return best


def _split_pages(md: str) -> list[tuple[str, int, str]]:
    """(book_page, pdf_page, text) for each page marker in a chapter file."""
    parts = PAGE_MARK_RE.split(md)
    return [(parts[i], int(parts[i + 1]), parts[i + 2]) for i in range(1, len(parts), 3)]


def build_index(manifest: dict) -> int:
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    DB_PATH.unlink(missing_ok=True)
    db = sqlite3.connect(DB_PATH)
    db.execute(
        "CREATE VIRTUAL TABLE docs USING fts5("
        "kind UNINDEXED, chapter UNINDEXED, section, book_page UNINDEXED, pdf_page UNINDEXED,"
        "stage UNINDEXED, ref UNINDEXED, text, tokenize='porter unicode61')"
    )
    meta = {c["number"]: c for c in manifest["chapters"]}
    rows = []
    for ch in CHAPTERS:
        d = chapter_dir(ch)
        sections = meta[ch.number]["sections"]
        src = d / "chapter.md" if (d / "chapter.md").exists() else d / "ocr.md"
        stage = "2" if src.name == "chapter.md" else "1"
        section = None
        for book_page, pdf_page, text in _split_pages(src.read_text()):
            bp = int(book_page) if book_page.isdigit() else None
            if stage == "2":
                # Section in force at the top of the page; then follow its headings.
                headings = HEADING_RE.findall(text)
                sec = headings[0] if headings and text.lstrip().startswith("#") else section
                section = headings[-1] if headings else section
            else:
                sec = _section_for(sections, bp)
            rows.append(("page", ch.number, sec, bp, pdf_page, stage, None, text.strip()))
        figs = d / "figures" / "figures.json"
        if figs.exists():
            for f in json.loads(figs.read_text()):
                rows.append(("figure", ch.number, None, None, f["pdf_page"], "1",
                             f"Fig. {f['label']}", f["caption_ocr"]))
        eqs = d / "equations.json"
        if eqs.exists():
            for e in json.loads(eqs.read_text()):
                rows.append(("equation", ch.number, e["section"], e["book_page"], e["pdf_page"], "2",
                             f"Eq. ({e['tag']})", e["latex"]))
    db.executemany("INSERT INTO docs VALUES (?,?,?,?,?,?,?,?)", rows)
    db.commit()
    db.close()
    return len(rows)


def search(query: str, limit: int = 10, kind: str | None = None) -> list[dict]:
    if not DB_PATH.exists():
        raise SystemExit("No search index. Run: uv run harmonics-ingest index")
    db = sqlite3.connect(DB_PATH)
    db.row_factory = sqlite3.Row
    sql = ("SELECT kind, chapter, section, book_page, pdf_page, stage, ref, "
           "snippet(docs, 7, '[', ']', ' ... ', 24) AS snippet, bm25(docs) AS score "
           "FROM docs WHERE docs MATCH ?")
    args: list = [query]
    if kind:
        sql += " AND kind = ?"
        args.append(kind)
    sql += " ORDER BY score LIMIT ?"
    args.append(limit)
    try:
        rows = [dict(r) for r in db.execute(sql, args)]
    except sqlite3.OperationalError:
        # Plain words with FTS5 syntax characters: quote each term.
        args[0] = " ".join(f'"{t}"' for t in re.findall(r"\w+", query))
        rows = [dict(r) for r in db.execute(sql, args)]
    db.close()
    return rows


def format_hit(h: dict) -> str:
    cite = f"ch{h['chapter']}"
    if h["ref"]:
        cite += f" {h['ref']}"
    if h["book_page"]:
        cite += f" p.{h['book_page']}"
    cite += f" (pdf {h['pdf_page']}, stage {h['stage']})"
    if h["section"]:
        cite += f" - {h['section']}"
    snippet = re.sub(r"\s+", " ", h["snippet"]).strip()
    return f"[{h['kind']}] {cite}\n    {snippet}"
