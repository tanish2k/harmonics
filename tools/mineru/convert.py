"""Convert the book with MinerU (local, tier "standard"), one chapter at a time.

Writes book/.cache/mineru/chNN/ with markdown.md, middle_json.json,
structured_content.json, markdown_markers.md and images/. Chapters that are
already converted are skipped, so the run can resume after an interruption.

Runs fully offline after the first model download: no --remote, no LLM-aided
features, image analysis off. Telemetry is disabled with `mineru telemetry disable`.

Usage (from tools/mineru): uv run python convert.py [CHAPTER ...]
"""

from __future__ import annotations

import json
import sys
import time
from pathlib import Path

from mineru.parser.writer import FileBasedDataWriter
from mineru.parser import MinerUParser

REPO = Path(__file__).resolve().parents[2]
PDF = REPO / "book" / "source" / "fletcher-rossing-physics-of-musical-instruments.pdf"
OUT = REPO / "book" / ".cache" / "mineru"


def main() -> None:
    manifest = json.loads((REPO / "book" / "manifest.json").read_text())
    wanted = {int(a) for a in sys.argv[1:]}
    chapters = [c for c in manifest["chapters"] if not wanted or c["number"] in wanted]
    with MinerUParser(tier="standard", parse_mode="auto", image_analysis=False) as parser:
        for ch in chapters:
            out = OUT / f"ch{ch['number']:02d}"
            if (out / "middle_json.json").exists():
                print(f"ch{ch['number']:02d}: already converted, skip", flush=True)
                continue
            t0 = time.time()
            pages = f"{ch['pdf_start']}-{ch['pdf_end']}"
            result = parser.parse(PDF, page_range=pages)
            result.save(FileBasedDataWriter(str(out)))
            (out / "markdown_markers.md").write_text(result.markdown(add_markers=True))
            (out / "run.json").write_text(json.dumps({
                "chapter": ch["number"], "pdf_pages": pages, "tier": "standard",
                "seconds": round(time.time() - t0), "finished": time.strftime("%Y-%m-%d %H:%M:%S"),
            }, indent=2) + "\n")
            n = ch["pdf_end"] - ch["pdf_start"] + 1
            print(f"ch{ch['number']:02d}: {n} pages in {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    main()
