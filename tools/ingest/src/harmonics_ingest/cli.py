"""Command line entry point: `uv run harmonics-ingest <command> [--chapter N ...]`.

Commands
  manifest  read the page map and contents into book/manifest.json
  figures   crop figures into book/chapters/<slug>/figures/ (+ figures.json)
  ocr       write stage-1 text to book/chapters/<slug>/ocr.md
  render    render page images for stage-2 transcription into book/.cache/pages/
  sheet     write a contact sheet of a chapter's figures (for visual checks)
  import-mineru  write stage-2 pages/*.md from MinerU output (book/.cache/mineru/chNN)
  assemble  join stage-2 pages/*.md into chapter.md and equations.json
  eqsheet   montages of equation crops with their keys, for the math check (book/.cache/eqsheets/)
  index     build the full-text search index (book/.cache/search.sqlite)
  search    search the book: harmonics-ingest search "helmholtz resonator" [-n 10] [--kind figure]
  all       manifest, figures, ocr
"""

from __future__ import annotations

import argparse
import hashlib
import sys

from .assemble import assemble_chapter
from .book import CACHE_DIR, CHAPTERS, PDF_PATH, PDF_SHA256, chapter_dir, get_chapter
from .eqsheet import make_sheets
from .figures import contact_sheet, extract_chapter_figures
from .manifest import load_manifest, write_manifest
from .mineru_import import import_chapter
from .ocr import write_chapter_ocr
from .pdf import Page, open_pdf
from .search import build_index, format_hit, search

RENDER_DPI = 170  # page images for the vision model: ~1040 x 1570 px


def _check_source() -> None:
    if not PDF_PATH.exists():
        sys.exit(f"Source PDF not found: {PDF_PATH}\nSee book/source/README.md.")
    digest = hashlib.sha256(PDF_PATH.read_bytes()).hexdigest()
    if digest != PDF_SHA256:
        sys.exit(f"Source PDF checksum mismatch ({digest}). Page numbers may not match.")


def main(argv: list[str] | None = None) -> None:
    ap = argparse.ArgumentParser(prog="harmonics-ingest", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("command", choices=["manifest", "figures", "ocr", "render", "sheet", "import-mineru", "assemble", "eqsheet", "index", "search", "all"])
    ap.add_argument("query", nargs="?", help="search query (FTS5 syntax: AND, OR, NEAR, \"phrase\")")
    ap.add_argument("-n", type=int, default=10, help="number of search results")
    ap.add_argument("--kind", choices=["page", "figure", "equation"], help="limit search results")
    ap.add_argument("--chapter", "-c", type=int, action="append",
                    help="chapter number (repeatable); default: all chapters")
    args = ap.parse_args(argv)

    if args.command == "search":  # needs only the index, not the PDF
        if not args.query:
            ap.error("search needs a query")
        for hit in search(args.query, args.n, args.kind):
            print(format_hit(hit))
        return
    if args.command == "index":
        print(f"index: {build_index(load_manifest())} rows -> book/.cache/search.sqlite")
        return

    _check_source()
    doc = open_pdf(PDF_PATH)
    numbers = args.chapter or [c.number for c in CHAPTERS]

    if args.command in ("manifest", "all"):
        m = write_manifest()
        print(f"manifest: {len(m['chapters'])} chapters, {len(m['pages'])} pages")
    manifest = load_manifest()
    meta = {c["number"]: c for c in manifest["chapters"]}
    pages_by_pdf = {p["pdf"]: p for p in manifest["pages"]}

    for n in numbers:
        ch, cm = get_chapter(n), meta[n]
        if args.command in ("figures", "all"):
            recs = extract_chapter_figures(doc, ch, cm["pdf_start"], cm["pdf_end"])
            failed = [r["label"] for r in recs if not r["file"]]
            print(f"ch{n:02d} figures: {len(recs)} found" + (f", FAILED {failed}" if failed else ""))
        if args.command in ("ocr", "all"):
            write_chapter_ocr(doc, ch, cm, pages_by_pdf)
            print(f"ch{n:02d} ocr.md written")
        if args.command == "render":
            out = CACHE_DIR / "pages"
            out.mkdir(parents=True, exist_ok=True)
            for pdf_page in range(cm["pdf_start"], cm["pdf_end"] + 1):
                path = out / f"pdf-{pdf_page:04d}.png"
                if not path.exists():
                    Page(doc, pdf_page - 1).render(RENDER_DPI).save(path, optimize=True)
            print(f"ch{n:02d} pages rendered to {out}")
        if args.command == "import-mineru":
            warnings = import_chapter(ch, cm)
            print(f"ch{n:02d} pages imported from MinerU" + "".join(f"\n  WARNING: {w}" for w in warnings))
        if args.command == "assemble":
            if not (chapter_dir(ch) / "pages").is_dir():
                continue
            warnings = assemble_chapter(ch, cm, pages_by_pdf)
            print(f"ch{n:02d} chapter.md assembled" + "".join(f"\n  WARNING: {w}" for w in warnings))
        if args.command == "eqsheet":
            paths = make_sheets(n)
            print(f"ch{n:02d}: {len(paths)} equation sheets in book/.cache/eqsheets/")
        if args.command == "sheet":
            import json
            recs = json.loads((chapter_dir(ch) / "figures" / "figures.json").read_text())
            out = CACHE_DIR / "sheets"
            out.mkdir(parents=True, exist_ok=True)
            contact_sheet(ch, recs).save(out / f"ch{n:02d}.png")
            print(f"ch{n:02d} contact sheet: {out / f'ch{n:02d}.png'}")


if __name__ == "__main__":
    main()
