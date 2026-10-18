"""Stage 2: join pages/pdf-NNNN.md into chapter.md and index its equations.

Page files are the source of truth (see book/STAGE2.md). This step adds
front matter and page markers, joins paragraphs split across pages, checks
equation numbers and figures, and writes equations.json for search and tests.
"""

from __future__ import annotations

import json
import re

from .book import PDF_SHA256, Chapter, chapter_dir, reading_order

CONTINUES = "<!-- continues -->"
TAG_RE = re.compile(r"\\tag\{([^}]*)\}")
FIG_RE = re.compile(r"!\[[^\]]*\]\(figures/([^)]+)\)")
HEADING_RE = re.compile(r"^(#{2,3}) (.+)$")


def _is_prose(line: str) -> bool:
    """A paragraph line, not markup (heading, figure, caption, math, list, comment, table)."""
    t = line.strip()
    return bool(t) and not t.startswith(("#", "![", "**Fig.", "**Table", "$$", "\\tag", "<", "- ", "|")) and t != "$$"


def _prose_indices(lines: list[str], start: int = 0) -> list[int]:
    """Indices of paragraph lines from `start` on, never inside a $$ ... $$ block."""
    inside, found = False, []
    for i in range(start, len(lines)):
        if lines[i].strip() == "$$":
            inside = not inside
        elif not inside and _is_prose(lines[i]):
            found.append(i)
    return found


def _first_prose(body: list[str]) -> int | None:
    """Index of the first paragraph line of a page, if only blank lines, figures and
    captions come before it (a heading or an equation first means a new start)."""
    for j, line in enumerate(body):
        t = line.strip()
        if not t or t.startswith(("![", "**Fig.", "<!--")):
            continue
        return j if _is_prose(line) else None
    return None


def _looks_continued(prev_line: str, first_line: str) -> bool:
    """Layout rule for a paragraph split at a page break: the previous page stops without
    closing punctuation and the next page starts in lower case (or a number or math)."""
    return not re.search(r"[.!?:]['\")\]]*\s*$", prev_line) and bool(re.match(r"[a-z0-9$(]", first_line.strip()))


def _tag_key(tag: str) -> tuple:
    """Sort key for tags such as "1.32", "1.32a", "A1.2"."""
    m = re.match(r"^(A?)(\d+)\.(\d+)([a-z]?)$", tag)
    return (m.group(1), int(m.group(2)), int(m.group(3)), m.group(4)) if m else (tag,)


def assemble_chapter(ch: Chapter, meta: dict, pages_by_pdf: dict[int, dict]) -> list[str]:
    """Write chapter.md and equations.json. Returns a list of warnings."""
    d = chapter_dir(ch)
    warnings: list[str] = []
    out: list[str] = [
        "---",
        f"chapter: {ch.number}",
        f'title: "{ch.title}"',
        f"part: {ch.part}",
        f"book_pages: {meta['book_start']}-{meta['book_end']}",
        f"pdf_pages: {meta['pdf_start']}-{meta['pdf_end']}",
        "stage: 2-transcribed",
        f"source_sha256: {PDF_SHA256}",
        "generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)",
        "---",
        "",
    ]
    equations: list[dict] = []
    section = None
    body_start = len(out)  # never join a continuation onto the front matter
    prev_pdf = None
    for pdf_page in reading_order(meta, pages_by_pdf):
        book_page = pages_by_pdf[pdf_page]["book"]
        marker = f"<!-- page: book {book_page} / pdf {pdf_page} -->"
        path = d / "pages" / f"pdf-{pdf_page:04d}.md"
        if not path.exists():
            warnings.append(f"missing page file {path.name}")
            continue
        body = path.read_text().strip("\n").splitlines()
        flagged = bool(body) and body[0].strip() == CONTINUES
        if flagged:
            body = body[1:]
        # MinerU sets its flag in PDF order; it is wrong where the scan has pages out of order.
        trusted = prev_pdf is not None and pdf_page == prev_pdf + 1
        prev_pdf = pdf_page
        # Join onto the last paragraph line of the previous page, skipping back over a figure,
        # caption or equation printed at the foot of that page.
        prose = _prose_indices(out, body_start)
        last = prose[-1] if prose else None
        first = _first_prose(body)
        # A display equation after that line means the sentence goes on after the equation
        # ("... so that [eq] and the ..."): keep the printed order and do not join.
        eq_after = last is not None and any(line.strip() == "$$" for line in out[last + 1:])
        joined = last is not None and first is not None and not eq_after and (
            (flagged and trusted) or _looks_continued(out[last], body[first]))
        if joined:
            out[last] = f"{out[last]} {marker} {body[first]}"
            body = body[:first] + body[first + 1:]
            out += [""]
        else:
            out += ["", marker, ""]
        out += body

        # Index equations in reading order, each under the heading in force at that point.
        text = "\n".join(body)
        for m in re.finditer(r"^(#{1,3}) ([^\n]+)$|\$\$\n(.*?)\n\$\$", text, re.S | re.M):
            if m.group(2):
                section = m.group(2)
                continue
            block = m.group(3)
            for tag in TAG_RE.findall(block):
                latex = TAG_RE.sub("", block).strip()
                equations.append({"tag": tag, "latex": latex, "book_page": book_page,
                                  "pdf_page": pdf_page, "section": section})

    chapter_md = re.sub(r"\n{3,}", "\n\n", "\n".join(out)).strip() + "\n"
    (d / "chapter.md").write_text(chapter_md)
    (d / "equations.json").write_text(json.dumps(equations, indent=2, ensure_ascii=False) + "\n")

    # Checks: equation numbers unique and in order; every figure used once.
    # An appendix may print earlier equations again with their old numbers
    # (F&R ch. 1 appendix shows (1.2) and (1.3)); check the main text only.
    tags = [e["tag"] for e in equations
            if e["tag"].startswith("A") or not (e["section"] or "").startswith("Appendix")]
    dups = sorted({t for t in tags if tags.count(t) > 1})
    if dups:
        warnings.append(f"duplicate equation tags: {dups}")
    # Order check on this chapter's plain numbers only: the book also has primed
    # variants ("3.18'") and re-prints from other chapters ("2.73'").
    main = [t for t in tags if re.fullmatch(rf"{ch.number}\.\d+[a-z]?", t)]
    if main != sorted(main, key=_tag_key):
        warnings.append("equation tags are out of order")
    figs_path = d / "figures" / "figures.json"
    if figs_path.exists():
        files = [f["file"] for f in json.loads(figs_path.read_text()) if f["file"]]
        used = FIG_RE.findall(chapter_md)
        for f in files:
            if used.count(f) != 1:
                warnings.append(f"figure {f} used {used.count(f)} times")
        for f in used:
            if f not in files:
                warnings.append(f"chapter.md links {f}, which is not in figures.json")
    return warnings
