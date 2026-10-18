"""Find figure captions on each page and crop the figure art above them.

Layout facts for this book (single column, Springer 1991):
  * Captions start with "Fig. N.M." and sit directly below the figure.
  * A few small figures have the caption at the side (caption starts far right).
  * Body text, equations with "(N.M)" tags, headings and running headers bound
    each figure above and below.

The crop is the ink bounding box of the band between the nearest bounding
line and the caption. Bad crops can be fixed by hand in
<chapter>/figures/overrides.json: {"fig-1-04": [x0, y0, x1, y1]} in PDF points
with a top-left origin.
"""

from __future__ import annotations

import json
import re
from dataclasses import dataclass

import numpy as np
from PIL import Image

from .book import Chapter, chapter_dir
from .pdf import Line, Page

CAPTION_RE = re.compile(r"^Fig\.?\s*(A?)([0-9SIlLO]{1,2})\s*\.?\s*([0-9SIlLO]{1,2})\.")
# OCR reads some digits in captions as letters: "Fig. 9.S." is Fig. 9.8,
# "Fig. IS.7." is Fig. 18.7 and "Fig. ALl." is Fig. A1.1.
OCR_DIGITS = str.maketrans("SIlLO", "81110")
EQ_TAG_RE = re.compile(r"\(\d{1,2}\.\d{1,3}[a-z]?\)[.,]?$")
HEADING_RE = re.compile(r"^\d{1,2}\.\d{1,2}(\.\d{1,2})?\.\s+[A-Z]")
HEADER_MAX_Y = 62.0
TOP_MARGIN = 24.0  # points; above this the scan holds no print
TEXT_X0, TEXT_X1 = 50.0, 392.0  # text block of the printed page, in points
ART_MARGIN = 22.0  # figure art can reach past the text block (axis labels)
LINE_GAP = 3.5  # max gap between two lines of the same paragraph or equation
WHITE_GAP = 5.0  # min white space between text and figure art, in points
CROP_DPI = 300
INK_THRESHOLD = 170  # 0..255 gray level counted as ink


@dataclass
class Figure:
    id: str  # "fig-1-04"
    label: str  # "1.4"
    pdf_page: int
    caption: str
    box: tuple[float, float, float, float]  # points, top-left origin
    method: str  # "below" | "side" | "override"
    rotate: int = 0  # degrees clockwise, for figures printed sideways


def _is_prose(line: Line) -> bool:
    """A line of running text. Rows of figure labels ("Balance rail  Mousehole
    Soundboard") also have several words, but with wide gaps between them."""
    words = [w.text for w in line.words]
    alpha = [w for w in words if re.fullmatch(r"[A-Za-z][a-z'\-]{2,}[.,;:]?", w)]
    gaps = [b.x0 - a.x1 for a, b in zip(line.words, line.words[1:])]
    return (
        len(alpha) >= 4
        and (line.x1 - line.x0) > 0.45 * (TEXT_X1 - TEXT_X0)
        and max(gaps, default=0) < 12
    )


def _is_untagged_equation(line: Line) -> bool:
    """A centred display equation without a number, such as "y + ... = 0,".

    Legends inside figures also contain "=", but they are not centred and do
    not end in a single punctuation mark after a symbol.
    """
    text = line.text
    centre = (line.x0 + line.x1) / 2
    return (
        "=" in text
        and bool(re.search(r"[\w)}\]][,.;]$", text))
        and line.x0 > TEXT_X0 + 30
        and abs(centre - (TEXT_X0 + TEXT_X1) / 2) < 50
    )


def _is_boundary(line: Line) -> bool:
    text = line.text
    return (
        line.y1 < HEADER_MAX_Y
        or _is_prose(line)
        or bool(EQ_TAG_RE.search(text))
        or _is_untagged_equation(line)
        or bool(HEADING_RE.match(text))
        or bool(CAPTION_RE.match(text))
        or text.startswith("Table ")
    )


def _boundary_flags(lines: list[Line]) -> list[bool]:
    """Boundary lines, spread to neighbours that are tightly spaced with them.

    A short last line of a paragraph ("this section.") or the denominator row of
    a fraction has no strong signal of its own, but it sits within LINE_GAP of a
    boundary line. Figure art is always separated from text by a wider gap.
    """
    flags = [_is_boundary(ln) for ln in lines]

    def tight(upper: Line, lower: Line) -> bool:
        return -2.0 < lower.y0 - upper.y1 < LINE_GAP

    for i in range(1, len(lines)):  # spread downward
        if flags[i - 1] and tight(lines[i - 1], lines[i]):
            flags[i] = True
    for i in range(len(lines) - 2, -1, -1):  # spread upward
        if flags[i + 1] and tight(lines[i], lines[i + 1]):
            flags[i] = True
    return flags


def _parse_caption(text: str, chapter: int) -> tuple[str, str] | None:
    """(id, label) of a caption line in this chapter, e.g. ("fig-9-08", "9.8")."""
    m = CAPTION_RE.match(text)
    if not m:
        return None
    appendix = m.group(1)
    major = int(m.group(2).translate(OCR_DIGITS))
    minor = int(m.group(3).translate(OCR_DIGITS))
    if appendix:  # appendix figures: "Fig. A4.2." in chapter 4
        return f"fig-{chapter}-a{major}-{minor:02d}", f"A{major}.{minor}"
    if major != chapter or minor == 0:
        return None
    return f"fig-{chapter}-{minor:02d}", f"{chapter}.{minor}"


def _split_caption_lines(lines: list[Line]) -> list[Line]:
    """Split a line where a caption starts after a figure label on the same row.

    Example: "soundboard Fig. 12.29. Relative intensity ..." where "soundboard"
    is a label inside the figure art to the left of a side caption.
    """
    out = []
    for line in lines:
        ws = line.words
        cut = next((k for k in range(1, len(ws))
                    if ws[k].text.startswith("Fig") and ws[k].x0 - ws[k - 1].x1 > 12), None)
        if cut is None:
            out.append(line)
        else:
            out += [Line(ws[:cut]), Line(ws[cut:])]
    return out


def _caption_blocks(lines: list[Line], chapter: int) -> list[tuple[int, int]]:
    """(first_line_index, last_line_index) for each caption on the page."""
    blocks = []
    for i, line in enumerate(lines):
        if not _parse_caption(line.text, chapter):
            continue
        # Body text can also start a line with "Fig. 1.3."; a real caption has
        # clear space above it (the figure), body text does not.
        above = [ln.y1 for ln in lines[:i] if ln.y1 < line.y0 and ln.x1 > line.x0]
        if above and line.y0 - max(above) < 4.5:
            continue
        j = i
        while j + 1 < len(lines):
            nxt = lines[j + 1]
            gap = nxt.y0 - lines[j].y1
            if gap > 4.5 or abs(nxt.x0 - line.x0) > 12 or _parse_caption(nxt.text, chapter):
                break
            j += 1
        blocks.append((i, j))
    return blocks


def _ink_box(img: Image.Image) -> tuple[int, int, int, int] | None:
    a = np.asarray(img.convert("L")) < INK_THRESHOLD
    rows, cols = np.where(a.any(axis=1))[0], np.where(a.any(axis=0))[0]
    if rows.size == 0:
        return None
    return int(cols[0]), int(rows[0]), int(cols[-1]) + 1, int(rows[-1]) + 1


def _has_ink_left_of(page: Page, line: Line) -> bool:
    """True when figure art sits beside the caption line (a side caption)."""
    if line.x0 - TEXT_X0 < 60:
        return False
    strip = page.render_crop((TEXT_X0 - ART_MARGIN, line.y0, line.x0 - 6, line.y1), 100)
    return _ink_box(strip) is not None


def _end_of_attached_ink(page: Page, line: Line, limit: float) -> float:
    """Bottom of the ink that hangs together with a boundary line.

    The OCR layer often keeps only the tag "(1.15)" of a display equation and
    drops the fraction rows below it. We follow ink rows down from the line
    until a white gap of WHITE_GAP points, and return the y of that gap.
    """
    dpi = 100
    band = page.render_crop((TEXT_X0 - ART_MARGIN, line.y0, TEXT_X1 + ART_MARGIN, limit), dpi)
    ink_rows = (np.asarray(band.convert("L")) < INK_THRESHOLD).any(axis=1)
    px_per_pt = dpi / 72
    need = int(WHITE_GAP * px_per_pt)
    start = int((line.y1 - line.y0) * px_per_pt)  # begin below the text line itself
    white = 0
    for r in range(start, len(ink_rows)):
        white = 0 if ink_rows[r] else white + 1
        if white >= need:
            return line.y0 + (r - white + 1) / px_per_pt + 1.0
    return line.y1 + 1.5


def find_figures(page: Page, chapter: int) -> list[Figure]:
    lines = _split_caption_lines(page.lines)
    flags = _boundary_flags(lines)
    figures = []
    for first, last in _caption_blocks(lines, chapter):
        cap = lines[first]
        fig_id, label = _parse_caption(cap.text, chapter)
        caption = " ".join(ln.text for ln in lines[first:last + 1])
        caption = re.sub(r"(\w)- (\w)", r"\1\2", caption)

        if _has_ink_left_of(page, cap):  # side caption: art to the left of the caption
            above = [ln for k, ln in enumerate(lines[:first]) if flags[k] and ln.x0 < cap.x0 - 20]
            below = [ln for k, ln in enumerate(lines[last + 1:], last + 1) if flags[k]]
            top = above[-1].y1 + 1.5 if above else HEADER_MAX_Y
            bottom = below[0].y0 - 1.5 if below else page.height - 40
            box = (TEXT_X0 - ART_MARGIN, top, cap.x0 - 4, bottom)
            method = "side"
        else:
            above = [ln for k, ln in enumerate(lines[:first]) if flags[k]]
            # No text above (a page without a running header): start at the top margin.
            top = _end_of_attached_ink(page, above[-1], cap.y0) if above else TOP_MARGIN
            box = (TEXT_X0 - ART_MARGIN, top, TEXT_X1 + ART_MARGIN, cap.y0 - 1.0)
            method = "below"
        figures.append(Figure(fig_id, label, page.number, caption, box, method))
    return figures


def crop_figure(page: Page, fig: Figure) -> Image.Image | None:
    x0, y0, x1, y1 = fig.box
    if y1 - y0 < 10 or x1 - x0 < 10:
        return None
    img = page.render_crop(fig.box, CROP_DPI)
    ink = _ink_box(img)  # trim white space, also inside hand-set override boxes
    if ink is None:
        return None
    pad = int(CROP_DPI * 0.04)  # ~3 pt of white margin
    l, t, r, b = ink
    l, t = max(0, l - pad), max(0, t - pad)
    r, b = min(img.width, r + pad), min(img.height, b + pad)
    img = img.crop((l, t, r, b))
    return img.rotate(-fig.rotate, expand=True) if fig.rotate else img


def label_from_id(fig_id: str) -> str:
    """'fig-4-19' -> '4.19'; 'fig-4-a4-01' -> 'A4.1'."""
    parts = fig_id.split("-")[1:]
    if len(parts) == 3 and parts[1].startswith("a"):
        return f"A{int(parts[1][1:])}.{int(parts[2])}"
    return f"{int(parts[0])}.{int(parts[1])}"


def extract_chapter_figures(doc, ch: Chapter, pdf_start: int, pdf_end: int) -> list[dict]:
    out_dir = chapter_dir(ch) / "figures"
    out_dir.mkdir(parents=True, exist_ok=True)
    overrides_path = out_dir / "overrides.json"
    overrides = json.loads(overrides_path.read_text()) if overrides_path.exists() else {}

    found: list[Figure] = []
    for pdf_page in range(pdf_start, pdf_end + 1):
        found += find_figures(Page(doc, pdf_page - 1), ch.number)

    # Overrides fix a box, or add a figure the caption search missed:
    #   {"fig-4-19": {"pdf_page": 129, "box": [x0, y0, x1, y1], "caption": "...", "rotate": 90}}
    #   {"fig-1-04": [x0, y0, x1, y1]}   (short form: same page, new box)
    # "rotate" turns a figure printed sideways, in degrees clockwise.
    for fig_id, spec in overrides.items():
        spec = {"box": spec} if isinstance(spec, list) else spec
        matches = [f for f in found if f.id == fig_id]
        if matches:
            for f in matches:
                f.box, f.method = tuple(spec["box"]), "override"
                f.pdf_page = spec.get("pdf_page", f.pdf_page)
                f.caption = spec.get("caption", f.caption)
                f.rotate = spec.get("rotate", 0)
        else:
            found.append(Figure(fig_id, label_from_id(fig_id), spec["pdf_page"], spec.get("caption", ""),
                                tuple(spec["box"]), "override", spec.get("rotate", 0)))

    records: dict[str, dict] = {}
    for fig in sorted(found, key=lambda f: f.pdf_page):
        img = crop_figure(Page(doc, fig.pdf_page - 1), fig)
        ok = img is not None and img.height > 40
        if fig.id in records and (records[fig.id]["file"] or not ok):
            continue  # a duplicate caption match (body text that starts with "Fig. N.M.")
        path = out_dir / f"{fig.id}.png"
        if ok:
            # 16 gray levels: the scan is bilevel line art or coarse halftone,
            # so this halves the file size with no visible change.
            img.convert("L").quantize(16, dither=Image.Dither.NONE).save(path, optimize=True)
        records[fig.id] = {
            "id": fig.id,
            "label": fig.label,
            "pdf_page": fig.pdf_page,
            "caption_ocr": fig.caption,
            "box_pt": [round(v, 1) for v in fig.box],
            "method": fig.method,
            "file": path.name if ok else None,
        }
    out = sorted(records.values(), key=lambda r: (r["pdf_page"], r["id"]))
    (out_dir / "figures.json").write_text(json.dumps(out, indent=2, ensure_ascii=False) + "\n")
    return out


def contact_sheet(ch: Chapter, records: list[dict], width: int = 1400) -> Image.Image:
    """All crops of a chapter on one sheet, for a quick visual check."""
    from PIL import ImageDraw

    out_dir = chapter_dir(ch) / "figures"
    thumbs = []
    for r in records:
        if r["file"]:
            im = Image.open(out_dir / r["file"]).convert("L")
            im.thumbnail((width // 3 - 20, 420))
        else:
            im = Image.new("L", (300, 60), 200)
        thumbs.append((r["label"], im))
    col_w = width // 3
    rows = [thumbs[i:i + 3] for i in range(0, len(thumbs), 3)]
    height = sum(max(im.height for _, im in row) + 30 for row in rows) or 10
    sheet = Image.new("L", (width, height), 255)
    draw = ImageDraw.Draw(sheet)
    y = 0
    for row in rows:
        for k, (label, im) in enumerate(row):
            draw.text((k * col_w + 5, y + 2), f"Fig. {label}", fill=0)
            sheet.paste(im, (k * col_w + 5, y + 20))
            draw.rectangle([k * col_w + 4, y + 19, k * col_w + 6 + im.width, y + 21 + im.height], outline=160)
        y += max(im.height for _, im in row) + 30
    return sheet
