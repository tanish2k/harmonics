"""Montages of equation crops for the stage-2 math check.

Each sheet holds up to PER_SHEET crops from book/.cache/mineru/chNN/equations.check.json,
each labeled with its key. The checker reads the LaTeX for the same keys from the JSON.
"""

from __future__ import annotations

import json
from pathlib import Path

from PIL import Image, ImageDraw

from .book import CACHE_DIR

PER_SHEET = 8
WIDTH = 1400
LABEL_H = 22


def make_sheets(chapter: int) -> list[Path]:
    check = CACHE_DIR / "mineru" / f"ch{chapter:02d}" / "equations.check.json"
    entries = [e for e in json.loads(check.read_text()) if e["image"]]
    out_dir = CACHE_DIR / "eqsheets"
    out_dir.mkdir(parents=True, exist_ok=True)
    for old in out_dir.glob(f"ch{chapter:02d}-*.png"):
        old.unlink()
    paths = []
    for start in range(0, len(entries), PER_SHEET):
        group = entries[start:start + PER_SHEET]
        crops = []
        for e in group:
            im = Image.open(e["image"]).convert("L")
            if im.width > WIDTH - 20:
                im = im.resize((WIDTH - 20, round(im.height * (WIDTH - 20) / im.width)))
            crops.append((e["key"], e["pdf_page"], im))
        height = sum(LABEL_H + im.height + 12 for _, _, im in crops)
        sheet = Image.new("L", (WIDTH, height), 255)
        draw = ImageDraw.Draw(sheet)
        y = 0
        for key, page, im in crops:
            draw.text((10, y + 4), f"[{key}]  pdf {page}", fill=0)
            y += LABEL_H
            sheet.paste(im, (10, y))
            y += im.height + 6
            draw.line([(0, y + 3), (WIDTH, y + 3)], fill=180)
            y += 6
        path = out_dir / f"ch{chapter:02d}-{start // PER_SHEET + 1:02d}.png"
        sheet.save(path, optimize=True)
        paths.append(path)
    return paths
