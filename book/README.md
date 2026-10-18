# Book data

This folder holds the book as data for reading, search and tests.

## Two stages

| Stage | Output | How | Quality |
|---|---|---|---|
| 1 | `manifest.json`, `chapters/*/ocr.md`, `chapters/*/figures/` | `uv run harmonics-ingest all` (about 2 minutes, deterministic) | Prose good, equations damaged |
| 2 | `chapters/*/pages/*.md` -> `chapter.md`, `equations.json`, `summary.md` | MinerU (local) converts each chapter; `import-mineru` and `assemble` build the chapter; an agent checks equations and figures and writes the summary (`STAGE2.md`) | Clean text, LaTeX equations with numbers, checked figures |

## Commands

```sh
uv run harmonics-ingest manifest          # page map and contents -> manifest.json
uv run harmonics-ingest figures -c 3      # crop figures of chapter 3
uv run harmonics-ingest ocr               # stage-1 text for all chapters
uv run harmonics-ingest render -c 3       # page images for stage 2 -> .cache/pages/
uv run harmonics-ingest sheet -c 3        # contact sheet of figure crops -> .cache/sheets/
uv run harmonics-ingest import-mineru -c 3  # MinerU output -> stage-2 pages
uv run harmonics-ingest assemble -c 3     # stage-2 pages -> chapter.md + equations.json
uv run harmonics-ingest index             # rebuild the search index
uv run harmonics-ingest search "bessel"   # search pages, figure captions and equations
```

## Figure crops

The cropper finds each `Fig. N.M.` caption and crops the art above it, down to the nearest body
text. It finds 396 figures in the book. Known gaps (fix them with `figures/overrides.json` in
the stage-2 figure check):

- Not found or failed (fix in the stage-2 figure check): A4.1, A4.2, 10.29, 12.29, 15.8, 16.3,
  16.15, 18.10, 18.12, 19.6. `import-mineru` lists them as warnings.

## Status by chapter

| Ch | Title | Stage 1 | Stage 2 |
|---|---|---|---|
| 1 | Free and Forced Vibrations of Simple Systems | done | checked: 118 equations (5 fixed), 1 figure override, summary |
| 2 | Continuous Systems in One Dimension: Strings and Bars | done | checked: 104 equations (8 fixed), 2 figure overrides, summary |
| 3 | Two-Dimensional Systems: Membranes and Plates | done | checked: 56 equations (14 fixed, 6 print errors noted), summary |
| 4 | Coupled Vibrating Systems | done | checked: 64 equations (3 fixed, 3 print errors noted), 5 figure overrides, summary |
| 5 | Nonlinear Systems | done | checked: 38 equations (2 fixed, 2 print errors noted), summary |
| 6 | Sound Waves in Air | done | checked: 70 equations (4 fixed), summary; page-swap joins fixed in the tools |
| 7 | Sound Radiation | done | checked: 36 equations (3 fixed, 2 print errors noted), summary |
| 8 | Pipes and Horns | done | checked: 86 equations (4 fixed, 3 print errors noted), 3 figure overrides, summary |
| 9-21 | | done | imported and assembled (MinerU); checks and summaries not started |

Notes:
- The scan has printed pages 152 and 153 in the wrong order (pdf 166 and 165). The manifest marks
  them `header-swapped`, and `ocr.md` and `chapter.md` follow the printed order.
- Chapters 9, 19 and 21 have no numbered equations in the book.
