# ADR 0001: Book ingestion in two stages

- Status: accepted
- Date: 2026-10-17

## Context

The source is a 628-page scan (600 dpi bilevel, JBIG2) with an OCR text layer. The OCR prose is
good. The OCR equations are damaged: `w6x` for $\omega_0^2 x$, `JK/m` for $\sqrt{K/m}$. The book
has about 400 figures and many numbered equations. We need text for reading and search, exact
equations for the engine work, and figures as images.

`pdftotext -bbox-layout` crashes on this file. `pypdfium2` reads character boxes without problems.

## Decision

1. **Stage 1 (deterministic, whole book):** `tools/ingest` reads the OCR layer with `pypdfium2`.
   It builds the page map, the section list, `ocr.md` per chapter, and figure crops. Figures are
   found by their `Fig. N.M.` captions; the crop is the ink above the caption, down to the nearest
   body text, equation or heading.
2. **Stage 2 (vision model, chapter by chapter):** an agent reads 170-dpi page images and writes
   one Markdown file per page with LaTeX equations, following `book/TRANSCRIBE.md`. A script
   assembles the chapter and indexes the equations. The same agent checks the figure crops and
   writes the study summary.
3. Page files are the source of truth for stage 2, so one page can be redone alone.
4. The PDF stays out of git. Derived text stays in this private repository.

## Alternatives

| Option | Why not (now) |
|---|---|
| OCR text only | Equations are not usable. |
| Marker, MinerU, Docling | Large installs (PyTorch). Formula quality on this scan is not known. MinerU stays an option as a cross-check for equations (see the research report). |
| Transcribe the whole book at once | Expensive, and we cannot improve the procedure between chapters. |

## Consequences

- Stage 1 takes about 2 minutes and is reproducible from the PDF.
- Stage 2 costs model tokens (about 30 page images per chapter) and needs a review step.
- Figure crops are correct for most figures. About 12 need manual boxes in `overrides.json`.
