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

- Not found (caption OCR is damaged or the caption is not at the left margin): 4.19, 4.20,
  10.29, 12.12, 12.29, 15.8, 16.3, 16.15, 18.10, 19.3.
- Crop failed: 18.12, 19.6.

## Status by chapter

| Ch | Title | Stage 1 | Stage 2 |
|---|---|---|---|
| 1 | Free and Forced Vibrations of Simple Systems | done | done: MinerU, 118 equations checked (5 fixed), 1 figure override, summary |
| 2-21 | | done | MinerU conversion running; checks and summaries not started |
