# harmonics

A long-term study of the physics of musical instruments. The guide is Fletcher & Rossing,
*The Physics of Musical Instruments* (Springer, 21 chapters).

## Goals

1. Build a solid theoretical base from chapters 1-7, with an experiment for each idea.
2. Build models of real instruments from chapters 8-21: pipes, horns, strings, harps, piano,
   brass, woodwinds, flutes, organs, drums, bars, plates and bells.
3. Build reusable engines and components that model the instruments with high accuracy.
4. Make interactive web playgrounds where you change physical parameters and see and hear the result.
5. Keep the book as searchable Markdown chapters with figures and summaries.

## Status

| Area | Status |
|---|---|
| Book ingestion, stage 1 (OCR text, figures, page map), all 21 chapters | Done |
| Book ingestion, stage 2 (Markdown + LaTeX, summaries) | Chapter 1 done; MinerU conversion of all chapters in progress (ADR 0003) |
| Technology research | Done: [docs/research/tech-stack-research.md](docs/research/tech-stack-research.md) |
| Stack decision | Accepted, Rust core: [docs/decisions/0002-technology-stack.md](docs/decisions/0002-technology-stack.md) |
| Engine slice: `osc::Sdof` in Rust, WASM, PyO3, numpy reference | Done, with tests (Rust 10, Vitest 5, pytest 8) |
| Playground: damped oscillator lab (ch. 1) | Done: `apps/site`, sound + plots from the same WASM engine |
| Notebook: ch. 1 lab (Figs. 1.6, 1.12, 1.14, 1.15) | Done: `notebooks/ch01_oscillators.py` |

See [docs/roadmap.md](docs/roadmap.md) for the plan, chapter by chapter.

## Repository layout

```
book/                     the book as data (see book/README.md)
  source/                 the PDF (not in git) and how to get it
  manifest.json           chapters, sections, PDF page <-> printed page map
  STAGE2.md               procedure for stage 2 (MinerU + checks + summary)
  chapters/<NN-slug>/     ocr.md, chapter.md, summary.md, figures/, pages/
docs/
  roadmap.md              phases and the per-chapter plan
  research/               technology research
  decisions/              architecture decision records (ADRs)
tools/ingest/             Python package: PDF -> page map, OCR text, figures, chapters, search
tools/mineru/             isolated MinerU environment and converter (stage 2)
tools/eval/               benchmark for PDF-to-LaTeX tools
pyproject.toml            uv workspace root (Python); Cargo.toml and package.json: Rust and JS
crates/harmonics-core/    the physics engine (Rust, f64); every model cites F&R equations
crates/harmonics-wasm/    plain C-ABI exports for the browser (AudioWorklet and main thread)
crates/harmonics-py/      PyO3 bindings (module harmonics_engine), built by uv through maturin
packages/engine/          typed TS wrapper of the WASM exports, with Vitest tests
apps/site/                Astro 7 + MDX + KaTeX + Svelte 5 playgrounds
python/harmonics-ref/     slow numpy/scipy reference models and the engine-vs-reference tests
notebooks/                marimo lab notebooks, one per chapter
```

## Quick start

Requirements: [uv](https://docs.astral.sh/uv/) and the source PDF.

```sh
# 1. Put the PDF at book/source/fletcher-rossing-physics-of-musical-instruments.pdf
#    (see book/source/README.md for the checksum)
uv sync

# 2. Stage 1 for the whole book (about 2 minutes)
uv run harmonics-ingest all

# 3. Stage 2 (see book/STAGE2.md): convert with MinerU (local), import, assemble
(cd tools/mineru && uv sync && uv run python convert.py 1)
uv run harmonics-ingest import-mineru -c 1
uv run harmonics-ingest assemble -c 1

# 4. Search the book
uv run harmonics-ingest index
uv run harmonics-ingest search "helmholtz resonator"
```

## Engine, site and notebooks

Requirements: Rust (with `rustup target add wasm32-unknown-unknown`), Node 22 + pnpm, uv.

```sh
pnpm install && uv sync --all-groups
pnpm test                 # build WASM; Rust, Vitest and pytest suites
pnpm dev                  # site with the playgrounds at http://localhost:4321
pnpm notebook             # marimo notebooks
```

## Copyright

The book is copyrighted by Springer-Verlag. The PDF is not in git. The text in `book/chapters/`
is a private study copy. Keep this repository private. Do not publish `book/` content.
