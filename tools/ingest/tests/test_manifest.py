"""Invariants of book/manifest.json. These run without the PDF."""

import json
from pathlib import Path

import pytest

from harmonics_ingest.book import BOOK_DIR, CHAPTERS, chapter_dir

MANIFEST = json.loads((BOOK_DIR / "manifest.json").read_text())


def test_all_chapters_present():
    assert [c["number"] for c in MANIFEST["chapters"]] == list(range(1, 22))


def test_page_map_is_monotonic_except_known_swaps():
    pages = [p for p in MANIFEST["pages"] if p["book"] is not None]
    assert all(b["pdf"] == a["pdf"] + 1 for a, b in zip(pages, pages[1:]))
    swapped = [p["pdf"] for p in pages if p["source"] == "header-swapped"]
    assert swapped == [165, 166]  # the scan has printed pages 152 and 153 in the wrong order
    in_order = sorted(pages, key=lambda p: p["book"])
    assert all(b["book"] > a["book"] for a, b in zip(in_order, in_order[1:]))


def test_chapters_do_not_overlap():
    chapters = MANIFEST["chapters"]
    for a, b in zip(chapters, chapters[1:]):
        assert a["pdf_end"] < b["pdf_start"]
        assert a["book_end"] < b["book_start"]


@pytest.mark.parametrize("ch", MANIFEST["chapters"], ids=lambda c: f"ch{c['number']}")
def test_chapter_start_maps_to_its_pdf_page(ch):
    by_pdf = {p["pdf"]: p["book"] for p in MANIFEST["pages"]}
    assert by_pdf[ch["pdf_start"]] == ch["book_start"]


@pytest.mark.parametrize("ch", MANIFEST["chapters"], ids=lambda c: f"ch{c['number']}")
def test_sections_are_in_page_order_and_inside_chapter(ch):
    pages = [s["book_page"] for s in ch["sections"]]
    assert ch["sections"], "every chapter has sections"
    assert pages == sorted(pages)
    assert ch["book_start"] <= pages[0] and pages[-1] <= ch["book_end"]


@pytest.mark.parametrize("c", CHAPTERS, ids=lambda c: f"ch{c.number}")
def test_figure_records_point_to_files(c):
    figs_path = chapter_dir(c) / "figures" / "figures.json"
    figs = json.loads(figs_path.read_text())
    for f in figs:
        if f["file"]:
            assert (figs_path.parent / f["file"]).exists(), f["file"]


@pytest.mark.parametrize("c", CHAPTERS, ids=lambda c: f"ch{c.number}")
def test_every_tag_in_chapter_md_is_indexed(c):
    d = chapter_dir(c)
    if not (d / "chapter.md").exists():
        pytest.skip("stage 2 not done")
    tags = (d / "chapter.md").read_text().count("\\tag{")
    assert tags == len(json.loads((d / "equations.json").read_text()))
