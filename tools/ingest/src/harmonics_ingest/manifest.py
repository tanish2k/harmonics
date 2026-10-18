"""Build book/manifest.json: the page map (PDF page <-> printed page) and the section list.

The scan drops some blank pages, so the offset between PDF page and printed
page changes through the book. We read the printed number from each running
header and fill the gaps from the nearest page with a known number.
"""

from __future__ import annotations

import json
import re

from .book import (
    BOOK_DIR, CHAPTERS, NAME_INDEX_PAGE, PARTS, PDF_PATH, PDF_SHA256,
    SUBJECT_INDEX_PAGE, TOC_PDF_PAGES, chapter_end,
)
from .pdf import Page, open_pdf

HEADER_MAX_Y = 62.0  # running headers sit above this line (points from top)

SECTION_RE = re.compile(r"^(\d{1,2})\.(\d{1,2})\.\s+(.*?)(?:\s+(\d{1,3}))?$")
APPENDIX_RE = re.compile(r"^A\.([0-9lI])\.\s+(.*?)\s+(\d{1,3})$")


def _printed_number(page: Page) -> int | None:
    """Printed page number from the running header, if the page has one."""
    header = [ln for ln in page.lines if ln.y1 < HEADER_MAX_Y]
    if not header:
        return None
    words = [w.text for w in header[0].words]
    for candidate in (words[0], words[-1]):
        if candidate.isdigit():
            return int(candidate)
    return None


def _opener_number(page: Page) -> int | None:
    """Printed page number of a part or chapter opener (these have no header)."""
    top = " ".join(ln.text for ln in page.lines[:3])
    m = re.match(r"^CHAPTER\s+(\d+)", top)
    if m:
        num = int(m.group(1))
        return next(c.book_start for c in CHAPTERS if c.number == num)
    m = re.match(r"^Part\s+([0-9]+|[IVX]+)\b", top, re.IGNORECASE)
    if m:
        token = m.group(1).upper()
        num = int(token) if token.isdigit() else {"I": 1, "II": 2, "III": 3, "IV": 4, "V": 5}.get(token)
        if num is not None:
            return next(p.book_page for p in PARTS if p.number == num)
    if top.startswith("Name Index"):
        return NAME_INDEX_PAGE
    if top.startswith("Subject Index"):
        return SUBJECT_INDEX_PAGE
    return None


def build_page_map(doc) -> list[dict]:
    n = len(doc)
    printed: list[int | None] = [None] * n
    source: list[str | None] = [None] * n
    for i in range(n):
        page = Page(doc, i)
        num = _printed_number(page)
        if num is not None:
            printed[i], source[i] = num, "header"
            continue
        num = _opener_number(page)
        if num is not None:
            printed[i], source[i] = num, "opener"

    # The scan has some pages in the wrong order (pdf 165/166 hold printed 153/152).
    # Two adjacent header numbers that fit their neighbours only after a swap are a swap.
    for i in range(1, n - 2):
        a, b = printed[i], printed[i + 1]
        before, after = printed[i - 1], printed[i + 2]
        if None in (a, b, before, after) or source[i] != "header" or source[i + 1] != "header":
            continue
        if a == b + 1 and before + 1 == b and a + 1 == after:
            source[i] = source[i + 1] = "header-swapped"

    # Reject header numbers that disagree with both neighbours (OCR misreads).
    offsets = [(i + 1 - p) if p is not None else None for i, p in enumerate(printed)]
    for i in range(n):
        if source[i] != "header":
            continue
        nbrs = [offsets[j] for j in (i - 2, i - 1, i + 1, i + 2) if 0 <= j < n and offsets[j] is not None]
        if nbrs and offsets[i] not in nbrs:
            printed[i], source[i], offsets[i] = None, None, None

    # Fill gaps: carry the offset forward from the last known page.
    first_known = next(i for i in range(n) if offsets[i] is not None)
    pages = []
    last = None
    for i in range(n):
        if offsets[i] is not None:
            last = offsets[i]
        if i < first_known and source[i] is None:
            pages.append({"pdf": i + 1, "book": None, "source": "front-matter"})
            continue
        book = printed[i] if printed[i] is not None else i + 1 - last
        pages.append({"pdf": i + 1, "book": book, "source": source[i] or "inferred"})
    return pages


def parse_sections(doc) -> dict[int, list[dict]]:
    """Section list per chapter, read from the printed table of contents."""
    lines: list[str] = []
    for pdf_page in TOC_PDF_PAGES:
        lines += [ln.text for ln in Page(doc, pdf_page - 1).lines]

    sections: dict[int, list[dict]] = {c.number: [] for c in CHAPTERS}
    current = None
    pending: tuple[int, int, str] | None = None
    for text in lines:
        if pending:  # a section title that wrapped onto a second line
            m = re.match(r"^(.*?)\s+(\d{1,3})$", text)
            if m:
                ch, sec, title = pending
                sections[ch].append({"id": f"{ch}.{sec}", "title": f"{title} {m.group(1)}", "book_page": int(m.group(2))})
            pending = None
            continue
        m = SECTION_RE.match(text)
        if m and int(m.group(1)) in sections:
            ch, sec, title, page = int(m.group(1)), int(m.group(2)), m.group(3), m.group(4)
            current = ch
            if page is None:
                pending = (ch, sec, title)
            else:
                sections[ch].append({"id": f"{ch}.{sec}", "title": title, "book_page": int(page)})
            continue
        m = APPENDIX_RE.match(text)
        if m and current is not None:
            idx = m.group(1).replace("l", "1").replace("I", "1")
            sections[current].append({"id": f"{current}.A{idx}", "title": m.group(2), "book_page": int(m.group(3))})
    for secs in sections.values():
        for s in secs:  # common OCR slips in the contents pages
            s["title"] = re.sub(r"\bofa\b", "of a", s["title"]).replace("ofthe", "of the")
    return sections


def build_manifest() -> dict:
    doc = open_pdf(PDF_PATH)
    pages = build_page_map(doc)
    by_book: dict[int, int] = {}
    for p in pages:
        if p["book"] is not None:
            by_book.setdefault(p["book"], p["pdf"])

    def pdf_for(book_page: int) -> int:
        # The printed page may be missing from the scan (blank page); use the next one.
        for b in range(book_page, book_page + 5):
            if b in by_book:
                return by_book[b]
        raise KeyError(book_page)

    sections = parse_sections(doc)
    chapters = []
    for ch in CHAPTERS:
        end = chapter_end(ch)
        pdf_start = pdf_for(ch.book_start)
        pdf_end = max(p["pdf"] for p in pages if p["book"] is not None and ch.book_start <= p["book"] <= end)
        chapters.append({
            "number": ch.number,
            "title": ch.title,
            "slug": ch.slug,
            "part": ch.part,
            "book_start": ch.book_start,
            "book_end": end,
            "pdf_start": pdf_start,
            "pdf_end": pdf_end,
            "sections": sections[ch.number],
        })
    return {
        "source": {
            "title": "The Physics of Musical Instruments",
            "authors": ["Neville H. Fletcher", "Thomas D. Rossing"],
            "publisher": "Springer-Verlag",
            "isbn": "978-0-387-94151-6",
            "doi": "10.1007/978-1-4612-2980-3",
            "file": str(PDF_PATH.relative_to(BOOK_DIR.parent)),
            "sha256": PDF_SHA256,
            "pdf_pages": len(doc),
        },
        "parts": [{"number": p.number, "title": p.title, "book_page": p.book_page} for p in PARTS],
        "chapters": chapters,
        "pages": pages,
    }


def write_manifest() -> dict:
    manifest = build_manifest()
    path = BOOK_DIR / "manifest.json"
    path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")
    return manifest


def load_manifest() -> dict:
    return json.loads((BOOK_DIR / "manifest.json").read_text())
