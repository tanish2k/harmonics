# Evaluation: PDF to Markdown + LaTeX tools for the book

- Date: 2026-10-18
- Question: which local tool gives the best clean chapter text, with exact equations, for stage 2?
- Result: **MinerU 4.0.12, tier `standard`**. See [ADR 0003](../decisions/0003-stage2-with-mineru.md).

## Why we needed a tool

The first stage-2 design used Claude to write each page word for word from the page image. The
API stopped that run after 23 of 30 pages with a content-filter error. The book is copyrighted,
so we do not try to work around this. Claude must not write out the book's prose. A local tool
runs on our own copy of the PDF, the same way stage 1 does.

## Test set

- Input: chapter 1, PDF pages 18-47 (30 pages, 1 chapter, 25 figures).
- Reference: the 23 pilot pages (PDF 18-40) that Claude wrote before the stop. They hold 74 numbered
  equations. We checked samples against the page images.
- Script: `tools/eval/ocr_equations.py`. For each reference equation it finds the candidate with the
  same number (or the most similar one when the tool lost the numbers). It compares normalized LaTeX:
  spacing, `\mathrm`, `\left`/`\right`, `\tilde` vs `\widetilde` and similar variants do not count.
  When the book prints two lines under one number, a tool can split them into two blocks; the
  script accepts this.
- Machine: Apple Silicon Mac, local models only, no network calls during parsing.

## Results

| Candidate | Equation numbers kept | Exact match | Similarity >= 0.95 | Mean similarity | Inline math | Time, 30 pages |
|---|---|---|---|---|---|---|
| **MinerU `standard`** (hybrid, VLM via llama.cpp) | **74/74** | **64/74** | **73/74** | **0.997** | Yes, `$...$` | 13 min (shared CPU) |
| MinerU `advanced` (more VLM effort) | 68/74 | 55/74 | 66/74 | 0.964 | Yes | 12 min |
| Docling 2.140.0 `vlm` (GraniteDocling-258M, MLX) | 0/74 | 43/74 | 58/74 | 0.944 | Partly | 15 min |
| Docling 2.140.0 `standard` (OCR layer + CodeFormula) | 1/74 | 37/74 | 50/74 | 0.901 | No (raw OCR) | 5.3 h |

The Docling numbers are generous. Without equation numbers, the script compares each reference
equation with the most similar block in the whole output.

## Observations

**MinerU `standard`**

- It keeps every equation number as `\tag{N.M}`.
- Headings are correct, including subsections, the appendix and references. One paragraph per line. No running headers.
- Real errors in 74 equations: 3. Eq. (1.58) lost the double dots over $\tilde{x}$; Eq. (1.33)
  put an exponent outside the bracket; Eq. (1.12) has `i` for the book's `j`. The other
  differences are format only (`array` vs `aligned`).
- The Markdown has no page markers, and it embeds images as base64. The `middle_json.json` output
  keeps page numbers and boxes, so our import step can add page markers and link our own crops.
- About 22-26 s per page. The whole book takes about 4 hours, once.

**MinerU `advanced`**: lower scores than `standard` and no faster. It loses some equation numbers.

**Docling `standard`**: the equations it finds are mostly correct, but it drops all equation
numbers, and the prose keeps the broken OCR math (`x = Ae yt`). The formula model runs at about
10 minutes per page on this Mac.

**Docling `vlm`**: fast and clean headings, but no equation numbers and more equation errors.

## Privacy checks (MinerU)

- `mineru-kit parse` without `--remote` calls the local parser only (checked in `mineru/kit/commands/parse.py`).
- LLM-aided features (title leveling, table merging) are off by default and need an API key.
- The VLM engine is local (llama.cpp). `model.vlm.server_url` is empty.
- Telemetry: we ran `mineru telemetry disable` before the first parse. Nothing was sent.
- Models come from Hugging Face on the first run (download only).

## Follow-up

- Claude checks the numbered equations against the page images and writes only corrections (math).
- Re-run this benchmark when we change the tool, the tier or the VLM engine (for example MLX).
- Docling is removed from the repo. Its runner is in git history (commit `7fc55f4`, `tools/docling/run.py`).
