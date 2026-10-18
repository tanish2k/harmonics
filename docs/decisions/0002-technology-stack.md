# ADR 0002: Technology stack

- Status: accepted (Rust core confirmed by the project owner on 2026-10-17)
- Date: 2026-10-17
- Evidence: [research/tech-stack-research.md](../research/tech-stack-research.md)

## Context

We need (a) real-time sound from physical models in the browser, (b) one accurate engine that
grows over 21 chapters, (c) lab notebooks for derivations and validation, and (d) an interactive
textbook site. One person and an AI agent build it over many sessions.

## Proposal

| Layer | Choice |
|---|---|
| Physics and DSP engine | One Rust crate (`harmonics-core`) |
| Browser audio | Rust compiled to WASM, run in an `AudioWorklet`, plain C-ABI exports, no `SharedArrayBuffer` needed |
| Notebooks | marimo (`.py` notebooks) in the uv workspace; the engine as a Python wheel (PyO3 + maturin) |
| Reference models | Slow, clear numpy versions of each model; golden files for tests |
| Prototyping and cross-check | Faust (`physmodels.lib`), STK and Mutable Instruments code as references |
| FEM (modes of plates, bars, bells) | scikit-fem; NGSolve for 3D shells; gmsh meshes (offline; results ship as data) |
| Wind instrument impedance | openwind (notebooks only, GPLv3) plus our own transmission-matrix code |
| Site | Astro (static) with MDX chapters and Svelte 5 widgets; KaTeX |
| Plots and 3D | uPlot (real time), Observable Plot (static), Three.js + Threlte (3D), WebGPU for 2D fields at visual rate |
| Monorepo | pnpm workspaces + Turborepo, cargo workspace, uv workspace |
| Tests | cargo test, Vitest, pytest; analytic, energy and golden-file checks |
| Hosting (later, if public) | Vercel (it can set COOP/COEP headers) |

## Main alternative

A TypeScript-only engine (no Rust). It is simpler to start and has one fewer language. It is
slower for large models (2D grids, big mode banks, Newton solves) and cannot run in notebooks,
so we would need a second copy of each model in Python. The research recommends Rust.

## Decision

The owner chose the Rust core (option 1 above) on 2026-10-17. The other layers follow the proposal.

## Notes from the first slice (2026-10-18)

- Widgets use Svelte 5 (the proposal). The physics stays in Rust and the widget logic is small,
  so a change to React later is cheap.
- `@astrojs/svelte` 9.1 supports TypeScript up to 6, so the JS packages pin TypeScript 6.0.3.
- Astro 7 uses a new default Markdown processor. KaTeX through `remark-math`/`rehype-katex`
  needs `@astrojs/markdown-remark`.
- Astro does not link the CSS of `client:only` Svelte islands imported from MDX. Widget styles
  live in `apps/site/src/styles/playground.css`.
- `harmonics-py` is outside the cargo workspace (its own `[workspace]`): the PyO3
  `extension-module` feature cannot link in a plain `cargo test`. uv builds it with maturin.
- Telemetry is off for project tools: Astro (`ASTRO_TELEMETRY_DISABLED`), marimo
  (`MARIMO_TELEMETRY=0`), MinerU (`mineru telemetry disable`).

## Open questions (decide before the related work starts)

1. (Decided: Svelte 5.)
2. Desktop only, or phones too, for real-time audio? This sets the performance budget.
3. Will the site be public one day? The book text cannot be published, so a public build must exclude `book/`.
