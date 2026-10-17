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

## Open questions (decide before the related work starts)

1. Svelte (proposed) or React for widgets? Decide when we scaffold `apps/site`.
2. Desktop only, or phones too, for real-time audio? This sets the performance budget.
3. Will the site be public one day? The book text cannot be published, so a public build must exclude `book/`.
