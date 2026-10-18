"""Stage 2: turn MinerU output (book/.cache/mineru/chNN/middle_json.json) into page files.

Each PDF page becomes book/chapters/<slug>/pages/pdf-NNNN.md in the format of
book/STAGE2.md. Then `assemble` joins the pages into chapter.md.

What this step does to MinerU's blocks:
  * drops running headers and page numbers;
  * writes headings in our form ("## 1.4. Energy", "### 1.3.1. ...", "## Appendix A.1. ...");
  * writes display equations as $$ ... \\tag{N.M} $$ and inline math as $...$;
  * replaces MinerU's figure images with our checked crops (figures/figures.json);
  * marks a paragraph that continues from the previous page with <!-- continues -->;
  * applies equation corrections from equations.review.json (written by the math check).
"""

from __future__ import annotations

import json
import re
from html import unescape

from .book import CACHE_DIR, Chapter, chapter_dir

MINERU_DIR = CACHE_DIR / "mineru"
SKIP_TYPES = {"header", "page_number", "footer", "page_header", "page_footer"}
TAG_RE = re.compile(r"\\tag\*?\s*\{\s*([^}]*?)\s*\}")
FIG_CAPTION_RE = re.compile(r"^\s*Fig\.?\s*(A?)(\d{1,2})\s*\.\s*(\d{1,2})\.?")
TABLE_CAPTION_RE = re.compile(r"^\s*Table\s+(\d{1,2}\.\d{1,2})\.?")


def tidy_latex(s: str) -> str:
    """Remove MinerU's token spacing ("\\tilde {x} _ {1}") without changing the math."""
    s = s.strip()
    s = re.sub(r"\s*([_^])\s*", r"\1", s)
    s = re.sub(r"(\\[a-zA-Z]+)\s+(?=[{(\[])", r"\1", s)
    s = re.sub(r"\{\s+", "{", s)
    s = re.sub(r"\s+\}", "}", s)
    s = re.sub(r"([_^])\{([A-Za-z0-9])\}", r"\1\2", s)
    # MinerU spaces the digits of numbers ("3. 0 1 1"); join them so search finds "3.011".
    s = re.sub(r"(?<=\d)\s+(?=\d)", "", s)
    s = re.sub(r"(?<=\d)\s*\.\s*(?=\d)", ".", s)
    s = re.sub(r"\s{2,}", " ", s)
    return s


def _spans_text(content) -> str:
    """Text of a block's content: plain text spans plus $inline math$."""
    if isinstance(content, str):
        return content
    out = []
    for span in content:
        kind, value = span.get("type"), span.get("content")
        if kind == "equation_inline":
            out.append(f"${tidy_latex(value)}$")
        elif isinstance(value, str):
            out.append(value)
        elif isinstance(value, list):
            out.append(_spans_text(value))
    return re.sub(r"[ \t]+", " ", "".join(out)).strip()


def _heading(text: str, level: int | None) -> str:
    text = re.sub(r"\s+", " ", text).strip()
    if re.match(r"^\d+\.\d+\.\d+\.?\s", text):
        return f"### {text}"
    if re.match(r"^\d+\.\d+\.?\s", text):
        return f"## {text}"
    m = re.match(r"^A\s*\.?\s*(\d+)\.?\s+(.*)$", text)
    if m:
        return f"## Appendix A.{m.group(1)}. {m.group(2)}"
    if text.lower() == "references":
        return "## References"
    return f"### {text}"


def _figure_lines(block: dict, figures_by_label: dict[str, dict], used: set[str],
                  warnings: list[str], page: int) -> list[str]:
    """Our crop plus the printed caption for an image or chart block."""
    captions = [_spans_text(c.get("content", [])) for c in block.get("content", [])
                if isinstance(c, dict) and c.get("type", "").endswith("_caption")]
    # Panel labels ("(a)") and axis words can come before the real caption.
    start = next((i for i, c in enumerate(captions) if FIG_CAPTION_RE.match(c)), None)
    caption = " ".join(captions[start:]).strip() if start is not None else ""
    m = FIG_CAPTION_RE.match(caption)
    if not m:
        # MinerU splits multi-panel figures into one block per panel, and only
        # one panel carries the caption. Our crop already covers all panels.
        if not caption and any(f["pdf_page"] == page for f in figures_by_label.values()):
            return []
        warnings.append(f"pdf {page}: image block without a 'Fig.' caption (kept as a comment)")
        return [f"<!-- image without caption: {caption[:80]} -->" if caption else "<!-- image without caption -->"]
    return _figure_from_caption(caption, m, figures_by_label, used, warnings, page)


def _figure_from_caption(caption: str, m: re.Match, figures_by_label: dict[str, dict], used: set[str],
                         warnings: list[str], page: int) -> list[str]:
    """Our crop and the caption text, for a caption that starts with "Fig. N.M."."""
    label = f"{'A' if m.group(1) else ''}{int(m.group(2))}.{int(m.group(3))}"
    fig = figures_by_label.get(label)
    body = caption[m.end():].strip()
    lines = []
    if fig and fig["file"]:
        used.add(label)
        lines += [f"![Fig. {label}](figures/{fig['file']})", ""]
    else:
        warnings.append(f"pdf {page}: Fig. {label} has no crop in figures.json")
    lines.append(f"**Fig. {label}.** {body}")
    return lines


def _table_lines(block: dict) -> list[str]:
    parts = block.get("content", [])
    caption = " ".join(_spans_text(c.get("content", [])) for c in parts
                       if isinstance(c, dict) and c.get("type", "").endswith("_caption"))
    body = [c for c in parts if isinstance(c, dict) and c.get("type") == "table_body"]
    footnotes = [_spans_text(c.get("content", [])) for c in parts
                 if isinstance(c, dict) and c.get("type", "").endswith("_footnote")]
    lines = []
    m = TABLE_CAPTION_RE.match(caption)
    if m:
        lines += [f"**Table {m.group(1)}.** {caption[m.end():].strip()}", ""]
    elif caption:
        lines += [caption, ""]
    for b in body:
        html = b.get("content")
        html = html if isinstance(html, str) else _spans_text(html)
        # MinerU marks math in table cells as <eq>...</eq> (sometimes HTML-escaped).
        html = re.sub(r"(?:<|&lt;)eq(?:>|&gt;)(.*?)(?:<|&lt;)/eq(?:>|&gt;)",
                      lambda m: f"${tidy_latex(unescape(m.group(1)))}$", html, flags=re.S)
        lines.append(html)
    for f in footnotes:
        lines += ["", f]
    return lines


PANEL_LABELS_RE = re.compile(r"(\(?[a-h]\)\s*)+")


def _is_running_header(text: str, block: dict, ch: Chapter, sections: list[dict]) -> bool:
    """A running header that MinerU kept as text: "2. Continuous Systems ..." or
    "64 2.13. Damping" near the top of the page."""
    top = block.get("bbox", [0, 1, 0, 1])[1]
    if top > 0.1:
        return False
    bare = re.sub(r"^\d{1,3}\s+|\s+\d{1,3}$", "", text.strip())  # page number either side
    titles = [f"{ch.number}. {ch.title}"] + [f"{s['id']}. {s['title']}" for s in sections]
    norm = lambda t: re.sub(r"[^a-z0-9]", "", t.lower())
    return any(norm(bare) == norm(t) for t in titles)


def import_chapter(ch: Chapter, meta: dict) -> list[str]:
    """Write pages/pdf-NNNN.md for one chapter. Returns warnings."""
    src = MINERU_DIR / f"ch{ch.number:02d}" / "middle_json.json"
    if not src.exists():
        return [f"no MinerU output at {src}; run tools/mineru/convert.py {ch.number}"]
    d = chapter_dir(ch)
    pages_dir = d / "pages"
    pages_dir.mkdir(parents=True, exist_ok=True)
    for old in pages_dir.glob("pdf-*.md"):  # the page range can change with the manifest
        if not meta["pdf_start"] <= int(old.stem[4:]) <= meta["pdf_end"]:
            old.unlink()
    figures = json.loads((d / "figures" / "figures.json").read_text())
    figures_by_label = {f["label"]: f for f in figures}
    review_path = d / "equations.review.json"
    review = json.loads(review_path.read_text()) if review_path.exists() else {}

    warnings: list[str] = []
    used: set[str] = set()
    applied: set[str] = set()
    checks: list[dict] = []  # every display equation with its MinerU crop, for the math check
    seen_tags: set[str] = set()
    middle = json.loads(src.read_text())
    for page in middle["pages"]:
        pdf_page = page["page_idx"] + 1
        if not meta["pdf_start"] <= pdf_page <= meta["pdf_end"]:
            continue
        blocks = [b for b in page["blocks"] if b["type"] not in SKIP_TYPES]
        # A paragraph continued from the previous page must come first, even
        # when a figure is printed above it at the top of the page.
        cont = next((b for b in blocks if b.get("continues_prev")), None)
        if cont is not None:
            blocks.remove(cont)
            blocks.insert(0, cont)

        out: list[str] = []
        eq_on_page = 0
        for b in blocks:
            kind = b["type"]
            if b is cont:
                out.append("<!-- continues -->")
            if kind == "doc_title":
                out.append(f"# Chapter {ch.number}. {ch.title}")
            elif kind == "text" and re.fullmatch(r"CHAPTER\s+\w+|APPENDIX", _spans_text(b["content"]).strip()):
                continue  # printed chapter label and appendix label; the headings carry them
            elif kind in ("paragraph_title", "title"):
                title = _spans_text(b["content"])
                if title.strip().upper() == "APPENDIX":
                    continue  # the "## Appendix A.k." headings carry it
                if re.sub(r"\W", "", title.lower()) == re.sub(r"\W", "", ch.title.lower()):
                    out.append(f"# Chapter {ch.number}. {ch.title}")  # MinerU missed doc_title
                    continue
                out.append(_heading(title, b.get("level")))
            elif kind == "equation":
                eq_on_page += 1
                latex = b["content"] if isinstance(b["content"], str) else _spans_text(b["content"])
                # MinerU sometimes emits a stray tag next to the real one ("\tag{1}\tag{1.54}").
                tags = [re.sub(r"\s", "", t) for t in TAG_RE.findall(latex)]
                body = tidy_latex(TAG_RE.sub("", latex))
                numbered = [t for t in tags if re.fullmatch(r"[A-Z]?\d+\.\d+[a-z]?", t)]
                tag = (numbered or tags or [None])[-1]
                key = tag or f"p{pdf_page:04d}.e{eq_on_page}"
                if tag and tag in seen_tags:  # an appendix can print an earlier equation again
                    key = f"{tag}@p{pdf_page:04d}"
                if tag:
                    seen_tags.add(tag)
                checks.append({"key": key, "tag": tag, "pdf_page": pdf_page, "latex": body,
                               "image": str(src.parent / b["image_path"]) if b.get("image_path") else None,
                               "corrected": key in review})
                entry = review.get(key, {})
                if entry:
                    applied.add(key)
                if entry.get("drop"):
                    continue  # not an equation (for example a row of a figure)
                body = entry.get("latex", body)
                out += ["$$", body]
                if tag:
                    out.append(f"\\tag{{{tag}}}")
                out.append("$$")
                if entry.get("note"):
                    out.append(f"<!-- note: {entry['note']} -->")
            elif kind in ("image", "chart"):
                lines = _figure_lines(b, figures_by_label, used, warnings, pdf_page)
                if not lines:
                    continue
                out += lines
            elif kind == "table":
                # MinerU sometimes reads a labelled drawing as a table; its caption tells.
                caption = " ".join(_spans_text(c.get("content", [])) for c in b.get("content", [])
                                   if isinstance(c, dict) and c.get("type", "").endswith("_caption"))
                m = FIG_CAPTION_RE.match(caption)
                if m:
                    out += _figure_from_caption(caption, m, figures_by_label, used, warnings, pdf_page)
                else:
                    out += _table_lines(b)
            elif kind == "ref_text":
                out.append(f"- {_spans_text(b['content'])}")
            else:  # text, list, footnotes, and anything new: keep the words
                # MinerU leaves "____" where a sentence runs into a display equation.
                text = re.sub(r"\s*_{3,}\s*$", "", _spans_text(b["content"]))
                if not text or re.fullmatch(r"[_\-\s]+", text) or PANEL_LABELS_RE.fullmatch(text):
                    continue  # rule lines and panel labels "(a) (b)" of a figure
                if _is_running_header(text, b, ch, meta["sections"]):
                    continue
                m = FIG_CAPTION_RE.match(text)
                label = m and f"{'A' if m.group(1) else ''}{int(m.group(2))}.{int(m.group(3))}"
                fig = figures_by_label.get(label) if label else None
                if fig and fig["file"] and label not in used:
                    # MinerU read the caption as text: place our crop here, with this caption.
                    used.add(label)
                    out += [f"![Fig. {label}](figures/{fig['file']})", "", f"**Fig. {label}.** {text[m.end():].strip()}"]
                else:
                    out.append(text)
            out.append("")
        # Our crops on this page that MinerU did not report: place them at the
        # end of the page with the OCR caption, so no figure is lost.
        for f in figures:
            if f["pdf_page"] == pdf_page and f["file"] and f["label"] not in used:
                used.add(f["label"])
                caption = FIG_CAPTION_RE.sub("", f["caption_ocr"]).strip()
                out += [f"![Fig. {f['label']}](figures/{f['file']})", "", f"**Fig. {f['label']}.** {caption}", ""]
                warnings.append(f"pdf {pdf_page}: Fig. {f['label']} placed from figures.json (MinerU missed its caption)")
        text = "\n".join(out).strip() + "\n"
        text = text.replace("<!-- continues -->\n\n", "<!-- continues -->\n")
        (pages_dir / f"pdf-{pdf_page:04d}.md").write_text(text)

    (src.parent / "equations.check.json").write_text(json.dumps(checks, indent=2, ensure_ascii=False) + "\n")
    for key in sorted(set(review) - applied):
        warnings.append(f"equations.review.json entry {key} matches no equation")
    return warnings
