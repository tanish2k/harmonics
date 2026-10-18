# Stage 2: clean chapter text with exact equations

This file is the procedure for stage 2 of one chapter. Follow it exactly so all chapters have the
same shape. Background: [ADR 0003](../docs/decisions/0003-stage2-with-mineru.md).

## Hard rule

A model (Claude or other) **never writes the book's prose**. The book is copyrighted. All book text
comes from local tools that read our own copy of the PDF (stage 1: OCR layer; stage 2: MinerU).
A model may write only:

- LaTeX corrections for equations (`equations.review.json`),
- figure crop boxes (`figures/overrides.json`),
- its own study notes in its own words (`summary.md`).

Do not copy sentences from the book into `summary.md`. Short technical terms and equations are fine.

## Steps

| Step | Who | Command or action | Output |
|---|---|---|---|
| 1. Convert | script (about 15 s per page) | `cd tools/mineru && uv run python convert.py N` | `book/.cache/mineru/chNN/` |
| 2. Import | script | `uv run harmonics-ingest import-mineru -c N` | `pages/pdf-NNNN.md`, `book/.cache/mineru/chNN/equations.check.json` |
| 3. Assemble | script | `uv run harmonics-ingest assemble -c N` | `chapter.md`, `equations.json` |
| 4. Check equations | agent | see below | `equations.review.json` |
| 5. Check figures | agent | see below | `figures/overrides.json` (only if needed) |
| 6. Re-run 2 and 3 | script | import, then assemble; both must print no warnings | updated `chapter.md` |
| 7. Summarize | agent | see below | `summary.md` |

Page files are generated. Do not edit them by hand: the next import overwrites them. Fix equations
through `equations.review.json` and figures through `figures/overrides.json`.

## Step 4: equation check

Input: `book/.cache/mineru/chNN/equations.check.json`. Each entry has `key` (the tag, such as
`"1.58"`, or `"p0040.e3"` for the 3rd display equation on PDF page 40 when it has no number),
`latex`, and `image` (MinerU's crop of that equation from the page).

1. Run `uv run harmonics-ingest eqsheet -c N`. It writes `book/.cache/eqsheets/chNN-XX.png`, each
   with up to 8 equation crops labeled `[key]`. For each crop, compare it with the `latex` of the
   same key in `equations.check.json`, symbol by symbol: dots and double dots, tildes, hats, primes,
   subscripts and superscripts, signs, fractions, roots, brackets, Greek letters, and `j` (the
   book's imaginary unit) versus `i`. Symbol rule: write `\nu` where the print shows ν (Poisson's
   ratio) and `v` where it shows v (velocity); the two glyphs look alike.
2. If the crop is cut or unclear, open the page image (`uv run harmonics-ingest render -c N`,
   then `book/.cache/pages/pdf-NNNN.png`).
3. When the LaTeX is wrong, add an entry to `book/chapters/<slug>/equations.review.json`:

   ```json
   {
     "1.58": {"latex": "m\\ddot{\\tilde{x}} + R\\dot{\\tilde{x}} + K\\tilde{x} = Fe^{j\\omega t}.", "note": "double dots lost; i -> j"},
     "p0040.e3": {"latex": "...", "note": "..."}
   }
   ```

   `latex` is the full corrected equation without `\tag`. `note` says what changed and appears
   in `chapter.md` as `<!-- note: ... -->` below the equation. Other entry forms:

   - `{"note": "as printed; Eq. (3.4) has 1/2pi where 1/2 is meant"}`: keep MinerU's LaTeX, add the note
     (use it for print errors in the book);
   - `{"drop": true, "note": "row (c) of Fig. 3.12"}`: remove a block that is not an equation.
   When the book prints an earlier equation again (often in an appendix), the second copy has
   the key `<tag>@p<page>`, for example `"1.2@p0044"`.
4. Do not "improve" correct LaTeX (spacing, `\mathrm`, `aligned` vs `array` are fine as they are).
   Do not fix errors that are in the printed book; add `"note": "as printed"` only if you think
   a reader needs to know.
5. Inline math (`$...$` inside sentences) is not part of this check.

## Step 5: figure check

1. Run `uv run harmonics-ingest sheet -c N` and open `book/.cache/sheets/chNN.png`.
2. A crop is wrong when it cuts art, includes body text or an equation, or shows the wrong figure.
3. A figure is missing when a page shows a `Fig. N.M.` caption and `chapter.md` has no image for it.
4. Add each fix to `figures/overrides.json`:

   ```json
   { "fig-4-19": { "pdf_page": 129, "box": [36, 80, 404, 300], "caption": "Fig. 4.19. ..." } }
   ```

   Add `"rotate": 90` for a figure printed sideways (degrees clockwise).
   `box` is `[x0, y0, x1, y1]` in PDF points from the top-left corner. The page is
   439.37 x 666.14 pt; a 170-dpi page-image pixel is 0.4235 pt. Make the box a little larger
   than the art; the cropper trims white space. `caption` may be the OCR caption.
5. Run `uv run harmonics-ingest figures -c N`, then import and assemble again.

## Step 7: summary (`summary.md`)

A subagent may not be allowed to write `.md` files in the repository. In that case it writes the
summary to the scratchpad and returns the path; the main agent reviews it and copies it to
`summary.md`.

Write it in ASD-STE100 Simplified Technical English and in your own words: short sentences
(max 25 words), active voice, simple tenses, one word for one meaning, lists and tables.
Technical names and LaTeX stay exact. Cite pages as `(p. 10)` and equations as `Eq. (1.32)`.

```
---
chapter: N
title: "..."
---
# Chapter N summary: <title>

## Overview
5 to 8 sentences: what the chapter explains and why it matters for instruments.

## Sections
2-5 bullets per section, with the printed page: `### 1.4. Energy (p. 10)`.

## Key equations
| Eq. | Equation | Meaning | Symbols |
(the 10-25 equations that carry the chapter; LaTeX in `$...$`)

## Concepts
| Term | Definition |

## Figures
| Fig. | Shows | Can we compute it? |
("yes: <how>" when a simulation or formula can make the figure again; "no: measured data" otherwise)

## Data worth encoding
Tables, constants and measured values that the engine or tests can use.

## Experiments and playgrounds
For each idea: what the learner changes, what they see, what they hear, which engine part it needs,
and which equation or figure checks it.

## Engine parts this chapter needs
Model names, inputs and outputs, numerical method, validation target (equation or figure).

## Links to other chapters
Where these ideas come back later in the book.

## Open questions
Things that are unclear or that need checks.
```

## Page file format (made by the import step)

- `# Chapter N. Title` on the first page; sections `## 1.4. Energy`; subsections
  `### 1.3.1. ...`; appendix `## Appendix A.1. ...`; `## References`.
- Display math: a `$$` line, the LaTeX, `\tag{N.M}` when numbered, a `$$` line. Inline math: `$...$`.
- Figures: `![Fig. N.M](figures/fig-N-MM.png)`, a blank line, then `**Fig. N.M.** caption`.
- Tables: `**Table N.M.** caption`, then the table (HTML from MinerU).
- References: one per line, starting with `- `.
- A page that starts inside a paragraph from the previous page starts with `<!-- continues -->`
  (MinerU's flag). `assemble` joins such a page to the last paragraph line of the previous page.
  It also joins when the previous page stops without closing punctuation and the page starts in
  lower case. It never joins across a display equation, and it ignores MinerU's flag where the
  scan has pages out of order.

## Done checklist

- [ ] `import-mineru` and `assemble` print no warnings.
- [ ] Every entry of `equations.check.json` was compared with its image.
- [ ] Every figure in `figures.json` appears once in `chapter.md`, and every crop is correct.
- [ ] `summary.md` follows the format above and is in your own words.
- [ ] `book/README.md` status table is updated.

## Known tool gaps

Found in the chapter 2 and 3 checks. Items 1-6, 8 and 9 are fixed (review `drop` and note-only
entries, caption paragraphs and panel labels, running headers, continuation joins, table math,
digit spacing, top-of-page crops, `eqsheet`). Item 7 is open. The list stays as a record.

1. **Figure content read as equations.** MinerU reads the three rows of Fig. 2.19 (p. 57) as
   text ("Free end", ...) and display equations (`p0072.e5`-`e7`). They show in `chapter.md`
   next to the crop. `equations.review.json` cannot remove an equation. Fix: accept
   `{"drop": true}` in a review entry, or skip MinerU blocks that are inside a figure box.
2. **Missed caption leaves text behind.** When MinerU misses a caption (Figs. 2.19 and 2.21),
   the caption stays as a plain paragraph, panel labels "(a)", "(b)", "(c)" stay as paragraphs,
   and the crop goes to the end of the page with the OCR caption. The OCR caption of Fig. 2.21
   is damaged ("(nK/L2 )JEiP"). Fix: use a text block that starts with `Fig. N.M.` as the
   caption, put the crop there, and drop the panel-label paragraphs.
3. **Running header kept.** pdf 73 keeps the header "2. Continuous Systems in One Dimension:
   Strings and Bars" as a paragraph.
4. **Continued paragraph joined to a caption.** pdf 64/65: the text that continues on the next
   page is added to the end of the Fig. 2.14 caption.
5. **Table math.** Table 2.1 cells keep MinerU `<eq>...</eq>` tags instead of `$...$`.
6. **Digit spacing.** `tidy_latex` leaves `3. 0 1 1^2` in Eqs. (2.63) and (2.64). It renders
   correctly, but search for "3.011" fails. Fix: join spaced digit runs.
7. **Display line read as inline math.** On p. 58, the printed display line after "Cross
   multiply" (the $\cosh^2 \dots = \sinh^2 \dots$ line before Eq. (2.61)) became an inline
   `$...$` paragraph, so it is not in the check list.
8. **Figure at the page top is cut.** When no text is above a figure, the cropper uses
   `HEADER_MAX_Y` as the top. Fig. 2.7 (pdf 56, no running header) starts above it, so the top
   was cut. Fix: on such pages, search up for ink to the top margin. (Override added for now.)
9. **Check aids.** Two helpers made the check faster: (a) labeled montages of 6 equation crops
   per image, (b) page images with the `figures.json` boxes drawn on them. A command such as
   `harmonics-ingest eqsheet -c N` and `sheet --boxes` would give every agent the same aids.
