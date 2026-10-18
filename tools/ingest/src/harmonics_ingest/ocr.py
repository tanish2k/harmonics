"""Stage 1: write <chapter>/ocr.md from the PDF's OCR text layer.

This text is fast to produce and good for search, but equations are damaged.
Stage 2 (chapter.md, written by a vision model from page images) replaces it
for reading. Each page keeps a marker so any line can be traced to its page.
"""

from __future__ import annotations

import json
import re

from .book import Chapter, chapter_dir, reading_order
from .pdf import Page, clean_text

HEADER_MAX_Y = 62.0


def page_body(page: Page) -> str:
    """Page text without the running header line."""
    text = clean_text(page.text)
    header = [ln for ln in page.lines if ln.y1 < HEADER_MAX_Y]
    if header:
        first, _, rest = text.partition("\n")
        # The header is the first text line; drop it when it matches.
        if first.split()[:1] == header[0].text.split()[:1]:
            text = rest
    text = "\n".join(line.rstrip() for line in text.splitlines())
    return re.sub(r"\n{3,}", "\n\n", text).strip()


def write_chapter_ocr(doc, ch: Chapter, meta: dict, pages_by_pdf: dict[int, dict]) -> str:
    out_dir = chapter_dir(ch)
    out_dir.mkdir(parents=True, exist_ok=True)
    figures_path = out_dir / "figures" / "figures.json"
    figures = json.loads(figures_path.read_text()) if figures_path.exists() else []

    parts = [
        "---",
        f"chapter: {ch.number}",
        f'title: "{ch.title}"',
        f"book_pages: {meta['book_start']}-{meta['book_end']}",
        f"pdf_pages: {meta['pdf_start']}-{meta['pdf_end']}",
        "stage: 1-ocr",
        "note: Raw OCR text layer. Prose is reliable; equations and symbols are not.",
        "---",
        "",
        f"# Chapter {ch.number}. {ch.title}",
        "",
    ]
    for pdf_page in reading_order(meta, pages_by_pdf):
        book_page = pages_by_pdf[pdf_page]["book"]
        parts.append(f"<!-- page: book {book_page} / pdf {pdf_page} -->")
        parts.append("")
        parts.append(page_body(Page(doc, pdf_page - 1)))
        parts.append("")
        for fig in figures:
            if fig["pdf_page"] == pdf_page and fig["file"]:
                parts.append(f"![Fig. {fig['label']}](figures/{fig['file']})")
                parts.append("")
    text = "\n".join(parts).rstrip() + "\n"
    (out_dir / "ocr.md").write_text(text)
    return text
