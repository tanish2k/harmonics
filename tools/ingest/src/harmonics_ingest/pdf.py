"""Low-level access to the scanned PDF: OCR words, text lines and page renders.

pypdfium2 gives one rectangle per OCR word (in PDF points, origin bottom-left).
We convert everything to a top-left origin so it matches rendered images.
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from functools import cached_property

import pypdfium2 as pdfium
from PIL import Image


@dataclass
class Word:
    x0: float
    y0: float  # top
    x1: float
    y1: float  # bottom
    text: str


@dataclass
class Line:
    words: list[Word] = field(default_factory=list)

    @property
    def x0(self) -> float:
        return min(w.x0 for w in self.words)

    @property
    def x1(self) -> float:
        return max(w.x1 for w in self.words)

    @property
    def y0(self) -> float:
        return min(w.y0 for w in self.words)

    @property
    def y1(self) -> float:
        return max(w.y1 for w in self.words)

    @property
    def text(self) -> str:
        return re.sub(r"\s+", " ", " ".join(w.text for w in self.words)).strip()


class Page:
    def __init__(self, doc: pdfium.PdfDocument, index: int):
        self.index = index  # 0-based
        self._page = doc[index]
        self.width, self.height = self._page.get_size()

    @property
    def number(self) -> int:
        """1-based PDF page number."""
        return self.index + 1

    @cached_property
    def words(self) -> list[Word]:
        """Build words from character boxes; whitespace separates words.

        (Rectangle-based text with get_text_bounded() leaks letters from
        neighbouring words, so we work at the character level.)
        """
        tp = self._page.get_textpage()
        text = tp.get_text_range()
        out: list[Word] = []
        chars: list[tuple[str, tuple[float, float, float, float]]] = []

        def flush() -> None:
            if chars:
                boxes = [b for _, b in chars]
                out.append(Word(
                    min(b[0] for b in boxes), self.height - max(b[3] for b in boxes),
                    max(b[2] for b in boxes), self.height - min(b[1] for b in boxes),
                    "".join(c for c, _ in chars),
                ))
                chars.clear()

        for i in range(min(tp.count_chars(), len(text))):
            ch = text[i]
            if ch.isspace():
                flush()
                continue
            chars.append((ch, tp.get_charbox(i)))
        flush()
        return out

    @cached_property
    def lines(self) -> list[Line]:
        """Group words into lines, top to bottom.

        A word joins a line when its vertical midpoint falls inside the line's
        median band. Using the median (not min/max) stops tall glyphs such as
        radical signs from merging two neighbouring text lines.
        """
        lines: list[Line] = []
        bands: list[tuple[float, float]] = []
        for w in sorted(self.words, key=lambda w: (w.y1 - w.y0, (w.y0 + w.y1) / 2)):
            mid = (w.y0 + w.y1) / 2
            for k, (top, bottom) in enumerate(bands):
                if top - 1.0 <= mid <= bottom + 1.0:
                    lines[k].words.append(w)
                    ws = lines[k].words
                    bands[k] = (_median([x.y0 for x in ws]), _median([x.y1 for x in ws]))
                    break
            else:
                lines.append(Line([w]))
                bands.append((w.y0, w.y1))
        for line in lines:
            line.words.sort(key=lambda w: w.x0)
        lines.sort(key=lambda ln: ln.y0)
        return lines

    @cached_property
    def text(self) -> str:
        return self._page.get_textpage().get_text_range()

    def render(self, dpi: float, grayscale: bool = True) -> Image.Image:
        return self._page.render(scale=dpi / 72, grayscale=grayscale).to_pil()

    def render_crop(self, box: tuple[float, float, float, float], dpi: float) -> Image.Image:
        """Render a box (x0, y0, x1, y1 in points, top-left origin)."""
        x0, y0, x1, y1 = box
        crop = (x0, self.height - y1, self.width - x1, y0)  # left, bottom, right, top margins
        return self._page.render(scale=dpi / 72, grayscale=True, crop=crop).to_pil()


def open_pdf(path) -> pdfium.PdfDocument:
    return pdfium.PdfDocument(str(path))


def _median(xs: list[float]) -> float:
    s = sorted(xs)
    return s[len(s) // 2]


def clean_text(text: str) -> str:
    """Normalise pdfium page text: join soft-hyphenated words, unify newlines."""
    text = text.replace("\r\n", "\n")
    text = re.sub(r"￾\n", "", text)  # soft hyphen at line end -> join word
    return text.replace("￾", "")
