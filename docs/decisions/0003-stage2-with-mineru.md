# ADR 0003: Stage 2 uses MinerU; Claude checks equations and writes summaries

- Status: accepted
- Date: 2026-10-18
- Changes: ADR 0001, item 2 (stage 2 by a vision model)
- Evidence: [research/ocr-tool-evaluation.md](../research/ocr-tool-evaluation.md)

## Context

In ADR 0001, stage 2 had Claude write each page word for word from the page image. The API
stopped the pilot with a content-filter error, after 23 of 30 pages. The book is copyrighted.
We do not work around the filter. The model must not write out the book's prose.

We compared four local tool settings on chapter 1. MinerU `standard` kept all 74 equation numbers,
and 73 of 74 equations had a similarity of 0.95 or more. The Docling settings lost the equation
numbers and had more errors.

## Decision

1. **Convert**: `tools/mineru/convert.py` runs MinerU 4.0.12 (tier `standard`) locally on each
   chapter's page range. The output goes to `book/.cache/mineru/chNN/` (not in git).
2. **Import**: `harmonics-ingest import-mineru -c N` turns the MinerU output into our page files
   (`pages/pdf-NNNN.md`). It adds page markers, puts headings into our format, normalizes
   `\tag{}`, links our own figure crops and removes running headers. Then `assemble` builds
   `chapter.md` and `equations.json`.
3. **Check (Claude, math only)**: an agent compares each numbered equation with the page image and
   writes only corrections to `equations.review.json` (tag -> corrected LaTeX). The import step
   applies them. The agent also checks the figure crops (`overrides.json`).
4. **Summarize (Claude, own words)**: `summary.md` in the format of `book/STAGE2.md`.
5. The 23 pilot pages stay out of git, in `book/.cache/reference/`. They are the benchmark for
   any later change to the tool.

## Consequences

- No book prose comes from the model. The model writes LaTeX corrections and its own notes.
- The full conversion takes about 4 hours, once. It runs offline after the model download.
- MinerU has its own environment (`tools/mineru`), which keeps PyTorch out of the main uv workspace.
- Docling was removed on 2026-10-18 (environment and models, about 3.5 GB). Its test runner is in
  git history (commit `7fc55f4`, `tools/docling/run.py`) if we need to test it again.
