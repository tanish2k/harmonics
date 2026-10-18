"""Static facts about the source book: parts, chapters and back matter.

Chapter titles and start pages come from the printed table of contents.
They are typed by hand because the OCR of the contents pages is noisy
("CHAPTERS" for "CHAPTER 5", "ofa" for "of a").
"""

from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[4]
BOOK_DIR = REPO_ROOT / "book"
PDF_PATH = BOOK_DIR / "source" / "fletcher-rossing-physics-of-musical-instruments.pdf"
PDF_SHA256 = "b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675"
CHAPTERS_DIR = BOOK_DIR / "chapters"
CACHE_DIR = BOOK_DIR / ".cache"

# PDF pages (1-based) that hold the printed table of contents.
TOC_PDF_PAGES = range(8, 17)


@dataclass(frozen=True)
class Part:
    number: int
    title: str
    book_page: int


@dataclass(frozen=True)
class Chapter:
    number: int
    title: str
    book_start: int
    part: int

    @property
    def slug(self) -> str:
        words = re.sub(r"[^a-z0-9]+", "-", self.title.lower()).strip("-")
        return f"{self.number:02d}-{words}"


PARTS = [
    Part(1, "Vibrating Systems", 1),
    Part(2, "Sound Waves", 137),
    Part(3, "String Instruments", 205),
    Part(4, "Wind Instruments", 345),
    Part(5, "Percussion Instruments", 495),
]

CHAPTERS = [
    Chapter(1, "Free and Forced Vibrations of Simple Systems", 3, 1),
    Chapter(2, "Continuous Systems in One Dimension: Strings and Bars", 33, 1),
    Chapter(3, "Two-Dimensional Systems: Membranes and Plates", 65, 1),
    Chapter(4, "Coupled Vibrating Systems", 95, 1),
    Chapter(5, "Nonlinear Systems", 125, 1),
    Chapter(6, "Sound Waves in Air", 139, 2),
    Chapter(7, "Sound Radiation", 156, 2),
    Chapter(8, "Pipes and Horns", 172, 2),
    Chapter(9, "Guitars and Lutes", 207, 3),
    Chapter(10, "Bowed String Instruments", 235, 3),
    Chapter(11, "Harps, Harpsichords, and Clavichords", 287, 3),
    Chapter(12, "The Piano", 305, 3),
    Chapter(13, "Sound Generation by Reed and Lip Vibrations", 347, 4),
    Chapter(14, "Lip-Driven Brass Instruments", 365, 4),
    Chapter(15, "Woodwind Reed Instruments", 394, 4),
    Chapter(16, "Flutes and Flue Organ Pipes", 426, 4),
    Chapter(17, "Pipe Organs", 467, 4),
    Chapter(18, "Drums", 497, 5),
    Chapter(19, "Mallet Percussion Instruments", 533, 5),
    Chapter(20, "Cymbals, Gongs, Plates, and Steel Drums", 555, 5),
    Chapter(21, "Bells", 577, 5),
]

# First page after the last chapter.
NAME_INDEX_PAGE = 607
SUBJECT_INDEX_PAGE = 613


def chapter_end(ch: Chapter) -> int:
    """Last book page of a chapter (inclusive), before the next chapter or part opener."""
    later = [c.book_start for c in CHAPTERS if c.book_start > ch.book_start]
    later += [p.book_page for p in PARTS if p.book_page > ch.book_start]
    later.append(NAME_INDEX_PAGE)
    return min(later) - 1


def get_chapter(number: int) -> Chapter:
    for ch in CHAPTERS:
        if ch.number == number:
            return ch
    raise KeyError(f"no chapter {number}")


def chapter_dir(ch: Chapter) -> Path:
    return CHAPTERS_DIR / ch.slug


def reading_order(meta: dict, pages_by_pdf: dict[int, dict]) -> list[int]:
    """PDF pages of a chapter in printed order. The scan has pages out of order
    (pdf 165/166 hold printed 153/152), so sort by the printed page number."""
    pdf_pages = range(meta["pdf_start"], meta["pdf_end"] + 1)
    return sorted(pdf_pages, key=lambda p: (pages_by_pdf[p]["book"] or 0, p))
