# Tech stack research: harmonics

- Date: 2026-10-17
- Scope: tools for the Fletcher & Rossing study project (playgrounds, physics engine, lab notebooks, monorepo, book search).
- Method: We checked versions and dates on 2026-10-17 in the npm registry, PyPI, crates.io and the GitHub API. We checked other facts on the web pages in [Sources](#12-sources).
- Style: ASD-STE100 Simplified Technical English. Technical names stay exact.

---

## 1. Summary

### 1.1 Recommended stack (one choice per layer)

| Layer | Choice | Version (2026-10-17) | Why |
|---|---|---|---|
| Real-time audio host | Web Audio API `AudioWorklet` | Web Audio API 1.1 Working Draft, 2026-09-22 | All browsers have it. It runs your own code at sample rate on the audio thread. |
| Physics/DSP engine | Own Rust crate, compiled to WASM (`wasm32-unknown-unknown`, `simd128`) | Rust 1.99.1 (2026-10-15) | Near-native speed. The same code runs in native tests, in the browser and in Python. |
| Engine bridge in the worklet | Plain C-ABI exports, no JS glue inside the worklet | n/a | Avoids glue-code problems in `AudioWorkletGlobalScope`. Does not need `SharedArrayBuffer`. |
| Engine bridge to notebooks | PyO3 + maturin (Python wheel of the same crate) | PyO3 0.30.1, maturin 1.15.0 | Notebooks call the real engine. Tests compare it with numpy reference code. |
| DSP sketchpad and oracle | Faust + Faust IDE / `@grame/faustwasm` | Faust 2.88.0, faustwasm 0.19.0 | Fast prototypes with `physmodels.lib`, `fds.lib`, `mi.lib`. Second opinion for engine output. |
| Reference algorithms | STK, Mutable Instruments Rings/Elements, Bilbao, J. O. Smith | STK 5.0.1 | Permissive or MIT code to learn from and port. |
| Notebooks | marimo | 0.25.1 | Notebooks are plain `.py` files. Reactive. Good for git and for an AI agent. |
| Python science | numpy, scipy, matplotlib, sympy, numba | 2.5.4, 1.18.1, 3.11.2, 1.14.0, 0.68.0 | Standard, stable, fast enough for reference code. |
| FEM eigenmodes | scikit-fem (default), NGSolve (3D bells and shells), gmsh (meshes) | 12.0.2, 6.2.2608, 4.15.2 | All install with `uv` from PyPI wheels. No conda. |
| Wind impedance | openwind (notebooks only) | 0.12.4 | Inria library for bore impedance, toneholes, reed/lip time-domain models. GPLv3. |
| Radiation | scipy.special analytic models; bempp-cl for BEM when needed | scipy 1.18.1, bempp-cl 0.4.2 | Chapter 7 is mostly analytic. BEM covers arbitrary shapes. |
| Audio analysis | librosa, scipy.signal, soundfile | 1.0.0, 1.18.1, 0.14.0 | Spectra, spectrograms, pitch, file I/O. |
| Site framework | Astro (static output) with MDX chapters | Astro 7.4.0, `@astrojs/mdx` 8.1.0 | Content first. Interactive "islands" only where a widget is. |
| Widget UI | Svelte 5 islands (`@astrojs/svelte`) | Svelte 5.57.2, `@astrojs/svelte` 9.1.0 | Small runtime, simple reactive state for sliders and plots. |
| Real-time 2D plots | uPlot | 1.6.32 | Small and fast for scopes and spectra at 60 fps. |
| Static 2D plots | Observable Plot | 0.6.17 | Concise grammar for impedance curves, dispersion plots. |
| 3D | Three.js + Threlte | r186 (0.186.1), `@threlte/core` 8.6.1 | Mode shapes, bells, plates. `WebGPURenderer` falls back to WebGL 2. |
| GPU fields | WebGPU compute (visual rate only) | Browser feature | 2D wave fields and Chladni animations. Not for audio. |
| Math typesetting | KaTeX at build time | 0.19.0 | Fast. No client JS needed for static math. |
| Hosting | Vercel static, with COOP/COEP headers on playground routes | n/a | `vercel.json` sets the headers. GitHub Pages cannot. |
| JS monorepo | pnpm workspaces + Turborepo | pnpm 12.14.0, turbo 2.11.9 | Mature workspaces. Task cache across TS, Rust and Python jobs. |
| Python workspace | uv workspace (already in the repo) | uv 0.13.1 | One lockfile for all Python packages. |
| Tests | Vitest (+ browser mode), `cargo test` (+ `approx`, `insta`, `proptest`), pytest | Vitest 5.0.5, pytest 9.1.1 | Golden files from notebooks. Analytic checks for each chapter. |
| Book OCR (secondary) | Keep the current `tools/ingest` pipeline; add MinerU as a cross-check for equations | MinerU 4.0.12 | Runs on Apple Silicon. Strong formula output. Permissive for personal use. |
| Book search (secondary) | SQLite FTS5; add `sqlite-vec` later | SQLite 3.53.0 (local), sqlite-vec 0.1.9 | Zero services. One file. |

### 1.2 Architecture in one view

```
            notebooks (marimo .py)                 site (Astro + MDX + Svelte islands)
                   |                                        |
     numpy reference code  <-- golden files -->   widgets (TS controllers + Svelte UI)
                   |                                        |
          harmonics-py (PyO3 wheel)              audio-host (AudioWorkletProcessor, TS)
                   \                                        /
                    \------ harmonics-core (Rust crate) ----/
                                     |
                         harmonics-wasm (C-ABI exports, simd128)
```

### 1.3 Design rules that follow from the research

1. Write each model once, in the Rust core. Do not write a second copy in TypeScript.
2. Write a slow, clear numpy version of each model in Python. Use it as the reference for tests.
3. Make the engine work without `SharedArrayBuffer`. Add shared memory only as an option.
4. Compute large eigenproblems (FEM modes) offline in notebooks. Ship mode tables to the browser as data.
5. Keep GPL tools (openwind, magpie-python, gmsh) in notebooks only. Do not copy their code into the engine.
6. Keep the book PDF, OCR text and scanned figures out of any public repo or site.

---

## 2. Real-time audio in the browser

### 2.1 Platform facts (October 2026)

- The `AudioWorklet` runs JS or WASM on the audio thread. It processes 128-frame blocks by default. At 48 kHz, one block is 2.67 ms of compute budget.
- Web Audio API 1.1 is a W3C Working Draft dated 2026-09-22. It adds `renderSizeHint`, `renderQuantumSize`, `setSinkId()` and `playbackStats`.
- Chrome 153 shipped `renderSizeHint`. A test on Chrome 153 measured 2.90 ms lower round-trip latency at 64 frames than at 128 frames. CPU use was higher. We found no source that shows support in Firefox or Safari.
- `SharedArrayBuffer` needs cross-origin isolation (`Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy`). Without isolation, `SharedArrayBuffer` is undefined.
- `COEP: credentialless` works in Chrome 96+ and Firefox 119+. Safari does not support it (MDN compat data). Use `COEP: require-corp` for Safari.
- WebGPU is exposed only to `Window` and `Worker` (WebGPU spec IDL). An `AudioWorklet` is not a worker. GPU audio thus needs a worker plus a shared ring buffer, with extra latency.
- `TextDecoder` is not available in `AudioWorkletGlobalScope`. wasm-bindgen fixed its detection of this case for audio worklets (issue #4703, closed 2025-10-11).
- You can compile a `WebAssembly.Module` on the main thread. Then you pass it to the worklet in `processorOptions`. A Firefox test shows this pattern. A WebKit bug for this case is marked fixed.
- Emscripten "Wasm Audio Worklets" need `-sAUDIO_WORKLET -sWASM_WORKERS`. Wasm Workers need shared memory, so this path needs cross-origin isolation.

### 2.2 Comparison

| Option | Version | Last release | License | Strengths | Weaknesses | Verdict |
|---|---|---|---|---|---|---|
| Web Audio API + `AudioWorklet` | WD 1.1 (2026-09-22) | Spec; Chrome 153 adds `renderSizeHint` | W3C standard | In every browser. Sample-level code. Can host WASM. | 128-frame blocks. No `SharedArrayBuffer` without isolation. No WebGPU in the worklet. | **Use** as the host. |
| Tone.js | 15.1.22 (`latest`); 15.5.57 (`next`) | 2025-04-27; 2026-10-04 | MIT | Transport, scheduling, ready synths and effects. | Built on native nodes. No API for your own sample-level DSP. `latest` tag is 18 months old. | **Do not use** for the engine. Optional for sequencing demos. |
| Elementary Audio | `@elemaudio/core` 4.0.1; `next` 4.0.3 | 2024-12-10; 2025-09-18 | MIT | Declarative graphs. Native and web renderers. | Feedback through `tapIn`/`tapOut` has a one-block minimum delay. This breaks waveguide loops. Docs repo archived 2024-01. | **Reject.** |
| Faust + faustwasm | Faust 2.88.0; `@grame/faustwasm` 0.19.0 | 2026-09-09; 2026-10-01 | Compiler LGPL-2.1; libraries LGPL with an exception for generated code; faustwasm LGPL-3.0 | Sample-exact DSL. Large physical model libraries. Browser IDE. AudioWorklet output with TS wrappers. Very active. | Block-diagram language. Hard for large 2D grids, custom data and state readout for plots. A second language to learn. | **Use** as sketchpad and test oracle. Not as the core engine. |
| RNBO (Cycling '74) | `@rnbo/js` 1.4.5 | 2026-07-07 | Paid Max + RNBO for authoring. Export licence free below USD 200k revenue. | Visual patching. Web, C++, plugin exports. | Closed authoring tool. Not code-first. Bad fit for an AI agent. | **Reject.** |
| Csound WASM | `@csound/browser` 7.0.0-beta39; Csound 7.0.0-beta.18 | 2026-10-13; 2026-10-01 | Csound LGPL-2.1; npm wrapper Apache-2.0 | Large opcode set, with waveguide opcodes (`wgbow`, `wgclar`, `wgflute`, `wgbrass`, `wgbowedbar`). | Version 7 is beta. Large runtime. Custom FDTD needs C plugin opcodes. | **Reject** for the engine. Optional reference. |
| Rust to WASM (own crate) | Rust 1.99.1; wasm-bindgen 0.2.129; wasm-pack 0.15.0; fundsp 0.23.0 | 2026-10-15; 2026-09-25; 2026-05-15; 2026-01-07 | MIT / Apache-2.0 | Fast, with SIMD. One crate for native, WASM and Python. Strong test tools. Memory safe. | Build steps. Harder to debug inside the worklet. `fundsp` graphs do not fit FDTD grids. | **Use** for the core engine. |
| Cmajor | 1.0.3209 | 2026-09-24 | GPLv3 or commercial (Indie GBP 2000, below USD 300k) | C-like DSP language. JIT. `webaudio` export. | Web export runs at about half the native JIT speed (Cmajor docs). Small community. GPL. | **Reject.** Watch. |
| C++ via Emscripten (for example an STK port) | emsdk 6.0.12 | Repo active 2026-10-16 | MIT/NCSA (Emscripten) | Reuse of C++ code as-is. | Audio Worklet path needs shared memory. Less safe than Rust. | **Fallback** only. |
| Web Audio Modules 2.0 / WebCLAP | n/a | Drafts and small ecosystem | Various | Plugin standards for web DAWs. | Small ecosystem in 2026. Not needed for a textbook. | **Watch.** |

### 2.3 Recommended worklet pattern

1. Build the engine with `cargo build --target wasm32-unknown-unknown --release` and `-C target-feature=+simd128`.
2. Export plain C-ABI functions: `create`, `set_param`, `process`, `read_probe`, `destroy`.
3. Compile the `.wasm` on the main thread with `WebAssembly.compileStreaming`.
4. Pass the `WebAssembly.Module` to the `AudioWorkletNode` in `processorOptions`.
5. Instantiate it synchronously inside the processor constructor.
6. Read audio from `Float32Array` views on WASM memory. Make new views if memory grows.
7. Send parameter changes through the node `port`. Smooth them per sample inside the engine.
8. Send visual state (string shape, mode amplitudes, field slices) about 30-60 times per second, not per block. Transfer the buffers.
9. If the page is cross-origin isolated, use a lock-free ring buffer on `SharedArrayBuffer` instead (for example `ringbuf.js` 0.4.0, MPL-2.0).
10. Use `OfflineAudioContext` to render models that are too heavy for real time.

---

## 3. Physical modeling references and libraries

| Source | Version / last activity | License | What it gives you | Verdict |
|---|---|---|---|---|
| Synthesis ToolKit (STK) | 5.0.1 (2023-08-10); last push 2025-03-29 | MIT-style STK licence | Readable C++ classes: `Plucked`, `StifKarp`, `Mandolin`, `Sitar`, `Bowed`, `BowTable`, `Brass`, `Clarinet`, `ReedTable`, `Saxofony`, `BlowHole`, `Flute`, `JetTable`, `ModalBar`, `Modal`, `BandedWG`, `Mesh2D`, `Shakers`, `TubeBell`. | **Port** algorithms with credit. Use as a reference output. Low activity, but stable. |
| Faust libraries | Repo push 2026-10-17 | LGPL with exception | `physmodels.lib`: waveguide blocks, strings, bowed strings, brass lips, clarinet, flute, bells and marimba bar from `mesh2faust`. `fds.lib`: explicit 1D/2D finite-difference schemes, hammer and bow. `mi.lib`: mass-interaction. `wdmodels.lib`: wave digital filters. | **Learn and cross-check.** |
| Mutable Instruments `eurorack` (Elements, Rings) | Repo push 2026-10-12 | MIT (STM32 code), GPL-3.0 (AVR code), CC BY-SA 3.0 (hardware) | Modal resonator with up to 64 SVF band-pass modes. String, tube and exciter models. Efficient real-time code. | **Learn**, port ideas with attribution. Do not use the trademark. |
| S. Bilbao, *Numerical Sound Synthesis* (Wiley, 2009); NESS project (Edinburgh, ended) | Book; papers | Copyright | Finite-difference schemes, energy methods, stability, collisions. `fds.lib` cites this book. | **Primary text** for FDTD. |
| J. O. Smith, *Physical Audio Signal Processing* (CCRMA, online) | Online book | Free online | Waveguides, dispersion filters, bowed and reed models. | **Primary text** for waveguides. |
| Tablas de Paula, Smith, Välimäki, Reiss, "Four Decades of Digital Waveguides" | arXiv 2604.12878 (2026) | arXiv | Survey and parameter fitting (classical, evolutionary, DDSP). | **Read.** |
| S. Willemsen GitHub repos | 2018-2023 | Mostly MIT | Real-time FDTD in C++/JUCE: bowed string, dynamic grids, trombone work. | **Learn.** |
| magpie-python (Nemus Project) | Push 2025-10-12 | GPL-3.0 | Thin-plate modes with elastic boundary conditions. | **Notebooks only.** |
| Rust crates | `fundsp` 0.23.0; `biquad` 0.6.0 | MIT / Apache-2.0 | `fundsp` has Karplus-Strong and resonator units. A crates.io search found no maintained waveguide, modal or FDTD crate. | **Write your own** engine. Use `fundsp` only for small utilities. |
| JS/TS libraries | `suchipi/modal-synthesis` (2020, 3 stars) | MIT | Toy examples only. | **Write your own.** |

---

## 4. Numerical side: lab notebooks

### 4.1 Notebook environment

| Option | Version | Last release | License | Strengths | Weaknesses | Verdict |
|---|---|---|---|---|---|---|
| marimo | 0.25.1 | 2026-10-01 | Apache-2.0 | Plain `.py` files. Reactive cells. Runs as a script and as an app. Supports `anywidget`. `mo.audio` plays numpy arrays. WASM/HTML export. Works with `uv`. | Smaller ecosystem than Jupyter. Some `ipywidgets` do not work. | **Use.** |
| JupyterLab (+ jupytext) | 4.6.4 (+ 1.19.6) | 2026-09-21 | BSD-3-Clause (jupytext MIT) | Largest ecosystem. `ipywidgets`. | JSON files make bad diffs. Hidden state. jupytext adds a step. | **Fallback.** |

Note: `anywidget` (0.11.0, MIT) lets one TS widget run in marimo and on the site. Use this for mode-shape and Chladni viewers.

### 4.2 Core science libraries

| Library | Version | Last release | License | Use |
|---|---|---|---|---|
| numpy | 2.5.4 | 2026-10-10 | BSD-3-Clause | Arrays, reference implementations. |
| scipy | 1.18.1 | 2026-08-21 | BSD | `integrate.solve_ivp`, `linalg.eigh`, `sparse.linalg.eigsh`, `special` (Bessel, Struve), `signal`, `optimize`. |
| matplotlib | 3.11.2 | 2026-09-11 | PSF-based | Figures for comparison with the book. |
| sympy | 1.14.0 | 2025-04-27 | BSD | Derivations, dispersion relations, series. |
| numba | 0.68.0 | 2026-09-30 | BSD | Fast FDTD loops in notebooks. |
| jax | 0.11.2 | 2026-09-17 | Apache-2.0 | Optional. Gradient-based fit of model parameters. |
| pyvista | 0.49.1 | 2026-10-11 | MIT | 3D mode shapes in notebooks. |

### 4.3 FEM for plates, membranes, shells and bells

| Option | Version | Last release | License | Strengths | Weaknesses | Verdict |
|---|---|---|---|---|---|---|
| scikit-fem | 12.0.2 | 2026-06-05 | BSD-3-Clause | Pure Python. `uv add` works. Examples: Kirchhoff plate (ex. 2), Argyris element (ex. 8), elastic eigenproblems (ex. 3, ex. 21), Laplace eigenproblem (ex. 31). | Slower for large 3D meshes. You write the weak forms. | **Use** as default. |
| NGSolve (+ Netgen) | 6.2.2608 | 2026-10-01 | LGPL-2.1 | PyPI wheels (macOS universal2). Built-in mesher. High-order elements. Good for 3D bells and shells. | Larger API to learn. | **Use** for 3D bells, gongs, shells. |
| FEniCSx (`dolfinx`) | v0.11.0 | 2026-06-10 | LGPL-3.0 | Strong, parallel, SLEPc eigen solvers. | Install through conda or Spack, not pip. Conflicts with the `uv` workspace. | **Do not use** unless problems get very large. |
| gmsh | 4.15.2 | 2026-03-24 | GPLv2+ | Meshes for any geometry. macOS arm64 wheel. | GPL. | **Use** in notebooks only. |

Eigen solver: use `scipy.sparse.linalg.eigsh` with shift-invert (`sigma`) for the lowest modes.

### 4.4 Wind instruments, impedance and radiation

| Option | Version | Last release | License | Strengths | Weaknesses | Verdict |
|---|---|---|---|---|---|---|
| openwind (Inria, team Makutu) | 0.12.4 | 2026-05-29 | GPLv3 | Input impedance by TMM or spectral FEM. Visco-thermal losses, toneholes, radiation. Reed/lip time-domain sound. Bore reconstruction from impedance. | GPL. Flute embouchure is "coming soon". | **Use** in notebooks (chapters 8, 13-17). Make golden files for the engine TMM. |
| Own numpy TMM | n/a | n/a | Own | Full control. Same formulas as the engine. | You must validate it. | **Use** as reference for the Rust TMM. |
| scipy.special analytic radiation | scipy 1.18.1 | 2026-08-21 | BSD | Baffled piston (J1, Struve H1), monopole/dipole/quadrupole, arrays. | Simple geometry only. | **Use** (chapter 7). |
| bempp-cl | 0.4.2 | 2025-04-01 (repo push 2026-09-21) | MIT | Boundary elements for Helmholtz problems on any shape. | Slow release rhythm. Needs meshes and care. | **Optional** for bells and plates in 3D space. |
| pyroomacoustics | 0.10.1 | 2026-05-01 | MIT | Room simulation (image source, ray tracing). | Not for instrument radiation. | **Optional** for "instrument in a room" demos. |
| pyfar | 0.8.1 | 2026-08-14 | MIT | Acoustic signals, filters, transfer functions. | Smaller community. | **Optional.** |

### 4.5 Audio analysis

| Library | Version | Last release | License | Use |
|---|---|---|---|---|
| librosa | 1.0.0 | 2026-08-11 | ISC | Spectrograms, pitch, onset, features. |
| scipy.signal | 1.18.1 | 2026-08-21 | BSD | Filters, Welch spectra, resampling. |
| soundfile | 0.14.0 | 2026-06-06 | BSD-3-Clause | WAV/FLAC read and write. |

### 4.6 JS-side numerics

| Option | Version | Last release | License | Strengths | Weaknesses | Verdict |
|---|---|---|---|---|---|---|
| Rust in WASM: `nalgebra` / `faer` | 0.35.0 / 0.24.4 | 2026-05-24 / 2026-06-24 | Apache-2.0 / MIT | Fast dense and sparse linear algebra, eigen solvers. Same code as the engine. | Bigger WASM file. | **Use** inside the engine when needed. |
| Rust in WASM: `realfft` / `rustfft` | 3.5.0 / 6.4.1 | 2025-06-12 / 2025-09-18 | MIT / MIT-Apache | Fast FFT for spectra and impulse responses. | n/a | **Use.** |
| ml-matrix | 6.15.0 | 2026-08-05 | MIT | Eigen decomposition and SVD in TS for small matrices (coupled oscillators). | Slow for large matrices. | **Use** for small UI-side problems. |
| mathjs | 15.2.0 | 2026-04-07 | Apache-2.0 | Expression parser, complex numbers, `eigs`. | Large bundle. | **Optional** (formula input fields). |
| numeric | 1.2.6 | 2012-12-20 | n/a | Old eigen solver. | Not maintained. | **Reject.** |
| WebGPU compute | Chrome 113+ (Windows, macOS, ChromeOS); Firefox 141+ Windows, 145/147 macOS; Safari 26 | Browser feature | Standard | Large 2D fields at visual rate. | Linux and Android support is partial. Not available in the worklet. | **Use** for visuals with a WebGL/Canvas fallback. |

---

## 5. Visualization in the browser

| Option | Version | Last release | License | Strengths | Weaknesses | Verdict |
|---|---|---|---|---|---|---|
| uPlot | 1.6.32 | 2025-03-14 (repo push 2026-10-17) | MIT | About 45 KB. 60 fps streaming. Good for scopes and spectra. | README says it can struggle above about 100k points in view. Releases are rare. | **Use** for real-time plots. |
| webgl-plot | 1.1.2 | 2026-02-16 | MIT | WebGL lines for very high update rates. | Few chart features. | **Fallback** for dense scopes. |
| Observable Plot | 0.6.17 | 2025-02-14 | ISC | Short code for clear static charts. | Observable says Plot gets less attention now. | **Use** for static and slow plots. |
| D3 | 7.9.0 | 2024-03-12 | ISC | Scales, axes, shapes. | Low level. | **Use** modules (`d3-scale`) as needed. |
| Three.js | r186 (0.186.1) | 2026-09-24 | MIT | `WebGPURenderer` with automatic WebGL 2 fallback. TSL shaders. | Large API. | **Use** for 3D. |
| Threlte | `@threlte/core` 8.6.1 | 2026-09-24 | MIT | Svelte bindings for Three.js. | Smaller than R3F. | **Use** with Svelte. |
| react-three-fiber | 9.8.2 | 2026-10-14 | MIT | Largest Three.js ecosystem (drei). | Needs React. | **Use only** if widgets move to React. |
| KaTeX | 0.19.0 | 2026-10-01 | MIT | Fast. Renders at build time. | Smaller LaTeX coverage than MathJax. | **Use.** |
| MathJax | 4.1.3 | 2026-07-03 | Apache-2.0 | Line breaking, accessibility explorer on by default (4.0). | Heavier. Slower. | **Fallback** for hard equations. |

GPU field note: run 2D wave and plate fields in a WebGPU compute pass (Three.js TSL or raw WGSL). Use the same scheme as the engine but at visual rate. Do not feed GPU output to audio.

---

## 6. App and playground shell

### 6.1 Framework comparison

| Option | Version | Last release | License | Strengths | Weaknesses | Verdict |
|---|---|---|---|---|---|---|
| Astro | 7.4.0 (7.0 on 2026-06-22) | 2026-10-15 | MIT | Content collections, MDX, islands with any UI framework, static output. Built-in math option. Starlight docs theme. Cloudflare owns the company since January 2026 and keeps Astro MIT. | Astro 7 has a new Rust Markdown pipeline (Sätteri). remark/rehype plugins need the older `unified` pipeline. | **Use.** |
| SvelteKit | 3.1.0 (3.0 on 2026-10-01) | 2026-10-14 | MIT | Full app framework. Good static adapter. | Major version is two weeks old. Content pipeline needs `mdsvex` (0.12.8, pre-1.0). | **Second choice.** |
| Next.js | 16.4.2 | 2026-10-15 | MIT | Large ecosystem, MDX support. | Server-first design is not needed. Heavier for a static textbook. | **Reject.** |
| Vite + React SPA | Vite 8.3.4, React 19.3.1 | 2026-10-08, 2026-10-14 | MIT | Simple. Fast dev server. | No content pipeline, no static pages per chapter. | **Reject** for the site. |
| Observable Framework | 1.13.4 | 2026-03-02 | ISC | Data apps with Markdown. | Observable moved its focus to Notebooks 2.0 and Canvases (2025). | **Reject.** |
| Idyll | Last push 2023-02-04 | n/a | MIT | Explorable explanations DSL. | Not maintained. | **Reject.** |
| Living Papers (UW) | Last push 2025-12-28 | n/a | BSD-3-Clause | Research tool for interactive papers. | Small project. | **Reject.** |
| MyST (`mystmd`) / Jupyter Book | 1.11.0 / 2.1.7 | 2026-09-21 / 2026-09-23 | MIT / BSD | Publishes notebooks as books. | Weak fit for custom audio widgets. | **Optional** for notebook publishing. |
| Quarto | 1.10.19 | 2026-10-06 | MIT | Scientific publishing. | Same as MyST. | **Optional.** |

### 6.2 Widget framework inside Astro

| Option | Strength | Weakness | Verdict |
|---|---|---|---|
| Svelte 5 (5.57.2) | Small runtime. Fine-grained reactive state. Threlte for 3D. | Fewer 3D helpers than React. | **Use.** |
| React 19 (19.3.1) | Most training data for AI agents. R3F and drei. | More re-render control needed for 60 fps UIs. | Fallback. |

Rule: put physics, audio and drawing code in framework-free TS modules. Keep Svelte components thin. Then a change of UI framework does not touch the engine.

### 6.3 Hosting and cross-origin isolation

| Host | Custom headers | COOP/COEP possible | Verdict |
|---|---|---|---|
| Vercel | Yes, `headers` in `vercel.json` | Yes | **Use.** |
| Cloudflare Pages | Yes, `_headers` file (max 100 rules) | Yes | Good alternative. |
| GitHub Pages | No (community discussion #13309) | Only with `coi-serviceworker` (last push 2023-12-09) | **Reject.** |

Example `vercel.json` for playground routes only:

```json
{
  "headers": [
    {
      "source": "/lab/(.*)",
      "headers": [
        { "key": "Cross-Origin-Opener-Policy", "value": "same-origin" },
        { "key": "Cross-Origin-Embedder-Policy", "value": "require-corp" }
      ]
    }
  ]
}
```

- Use `require-corp`, because Safari does not support `credentialless`.
- Serve fonts, KaTeX CSS and WASM from your own origin. Cross-origin assets break under COEP.
- Keep isolation off on pages with third-party embeds (for example video).

---

## 7. Monorepo, build and testing

### 7.1 Tooling comparison

| Option | Version | Last release | License | Strengths | Weaknesses | Verdict |
|---|---|---|---|---|---|---|
| pnpm workspaces | 12.14.0 | 2026-10-15 | MIT | Strict `node_modules`. Catalogs for shared versions. Mature. | Major versions come fast (11 in April, 12 in August 2026). | **Use.** |
| bun workspaces | 1.4.3 | 2026-10-10 | MIT | Very fast install and test. | Less mature for complex monorepos. Vitest browser mode still needs Node tooling. | **Reject** for now. |
| Turborepo | 2.11.9 | 2026-10-16 | MIT | Task graph and cache. Wraps `cargo` and `uv` jobs through `package.json` scripts. | One more config file. | **Use.** |
| uv workspace | 0.13.1 | 2026-10-14 | MIT / Apache-2.0 | One lockfile. Already in the repo (`tools/ingest`). | One `requires-python` for all members. | **Use.** |
| cargo workspace | Rust 1.99.1 | 2026-10-15 | MIT / Apache-2.0 | Native tests, benches, WASM and PyO3 targets. | n/a | **Use.** |

### 7.2 Proposed layout

```
harmonics/
  apps/site/                 Astro + MDX chapters + Svelte islands
  packages/audio-host/       AudioWorkletProcessor, message protocol (TS)
  packages/widgets/          framework-free TS controllers + Svelte wrappers
  packages/viz/              uPlot, Plot, Three.js helpers
  crates/harmonics-core/     models (Rust)
  crates/harmonics-wasm/     C-ABI exports for the worklet
  crates/harmonics-py/       PyO3 bindings (maturin)
  python/harmonics-ref/      numpy reference models (uv member)
  notebooks/                 marimo .py notebooks, by chapter
  golden/                    small .npy/.json reference outputs
  tools/ingest/              existing book ingestion (uv member)
  book/                      book data (PDF git-ignored; derived text in git; repo private)
```

### 7.3 How to test DSP numerically

| Test type | What it checks | Tools |
|---|---|---|
| Analytic | Engine output against closed-form results. | `cargo test` + `approx` 0.5.1; Vitest `toBeCloseTo` |
| Golden file | Engine output against numpy reference output (same inputs, fixed seed). | pytest 9.1.1 writes `.npy`; Rust and TS tests read it |
| Energy | Discrete energy of lossless FDTD schemes stays constant to machine precision. | `cargo test` |
| Convergence | Error falls at the expected order when the grid gets finer. | pytest, `cargo test` |
| Stability | Schemes stay bounded at the CFL limit and fail above it. | `proptest` 1.12.0, `hypothesis` 6.170.1, `fast-check` 4.10.2 |
| Snapshot | Spectra and mode tables do not change by accident. | `insta` 1.49.0 |
| Performance | Each model fits the 2.67 ms block budget with margin. | `criterion` 0.8.2 (native); browser benchmark page |
| Browser | Worklet plus WASM render the same samples as native. | Vitest 5 browser mode + Playwright 1.64.1; `OfflineAudioContext` |
| Node audio graph | Worklet code without a browser. | `node-web-audio-api` 2.2.0 (has `AudioWorkletNode`) |

Analytic checks by chapter (examples):

- Ch. 1: free and forced oscillator response, resonance width, Q factor.
- Ch. 2: string modes `f_n = n c / 2L`; stiff string `f_n = n f_0 sqrt(1 + B n^2)`; bar modes with free and clamped ends.
- Ch. 3: membrane modes from Bessel zeros (`scipy.special.jn_zeros`); simply supported plate modes.
- Ch. 4: two coupled oscillators, normal-mode frequencies.
- Ch. 6: Helmholtz resonator frequency; cylinder input impedance with losses.
- Ch. 7: baffled piston directivity and radiation impedance.

---

## 8. Book ingestion and search (short)

Current state: `tools/ingest` reads the PDF text layer (stage 1) and plans a vision-model pass from page images (stage 2). The PDF has 628 pages.

| Tool | Version | Last release | License | Runs on this Mac | Notes | Verdict |
|---|---|---|---|---|---|---|
| MinerU | 4.0.12 | 2026-10-11 | MinerU Open Source License (Apache-2.0 + attribution for online services + thresholds of 100M MAU or USD 20M monthly revenue) | Yes (MPS, llama.cpp) | MinerU2.5-Pro scores 95.75 on OmniDocBench (secondary source). LaTeX and Markdown output. Cropped images. | **Use** as equation cross-check or stage 2. |
| Marker | 2.0.0 | 2026-07-20 | Code Apache-2.0; weights modified OpenRAIL-M (free for personal use and below USD 5M) | Yes | `$$` math, image extraction, optional LLM mode. | **Second choice.** |
| Docling | 2.140.0 | 2026-10-16 | MIT (code) | Yes | Strong layout and tables. Formula-to-LaTeX is not clear in the README. | **Optional.** |
| olmOCR | 0.4.27 | 2026-03-12 | Apache-2.0 | No (needs NVIDIA GPU with 12 GB or more) | Good math scores. | **Reject** locally. |
| Mistral OCR (API) | OCR 4.x | 2026 | Commercial API | Cloud | About USD 4 per 1,000 pages (secondary source). The whole book costs a few dollars. LaTeX output not confirmed. | **Fallback.** |
| Chandra 2 (Datalab) | 2026-03 | 2026-03 | Restricted weights | Unknown | Strong math claims (vendor numbers). | **Watch.** |
| Nougat | 0.1.17 | 2023-10-04 | MIT | Yes | Not maintained. | **Reject.** |

Search:

| Option | Version | License | Verdict |
|---|---|---|---|
| SQLite FTS5 | SQLite 3.53.0 (local Python has FTS5) | Public domain | **Use** first. Index one row per page or section, with chapter and page fields. |
| `sqlite-vec` | 0.1.9 (2026-03-31) | MIT / Apache-2.0 | **Add** when you need semantic search. Same database file. |
| LanceDB | 0.40.0 (2026-10-07) | Apache-2.0 | **Optional.** Use only if the corpus grows far beyond one book. |

Validation rule: render every OCR equation with KaTeX in a test. A parse failure marks the page for review.

---

## 9. Physics method to tool map

| Method (book chapters) | Notebook tool | Browser engine tool | Notes |
|---|---|---|---|
| Lumped ODE: oscillators, Helmholtz resonator, coupled masses (1, 4, 6) | `scipy.integrate.solve_ivp`, sympy | Rust core: fixed-step trapezoidal (bilinear) or symplectic integrator per sample | Faust `mi.lib` for quick sketches. |
| Normal modes of small systems (1, 4) | `numpy.linalg.eigh` | `ml-matrix` (UI side) or `nalgebra` (engine) | Animate eigenvectors directly. |
| Modal synthesis: bars, plates, drums, bells (2, 3, 18-21) | Mode data from analytic formulas or FEM; numpy sum of damped sinusoids | Rust bank of two-pole resonators; mode tables loaded as data | Mutable Instruments Rings/Elements and STK `Modal`/`ModalBar` as references. |
| Digital waveguide: strings, bores, Karplus-Strong, dispersion (2, 8-12, 14-16) | numpy reference; `scipy.signal` for allpass dispersion and fractional delay design | Rust delay lines with Thiran/Lagrange fractional delays and loss/dispersion filters | STK `Plucked`, `StifKarp`, `Bowed`, `Clarinet`, `Brass`, `Flute`; Faust `physmodels.lib`. |
| FDTD 1D: stiff strings, bars, bores (2, 8, 12, 13) | numpy + numba explicit schemes (Bilbao) | Rust explicit schemes with `simd128` | Test energy conservation and the CFL limit. |
| FDTD 2D: membranes, plates, Chladni (3, 18, 20) | numpy + numba; magpie-python for plates (GPL, notebook only) | Audio: Rust with small grids, size set by a measured budget. Visuals: WebGPU compute | Use `OfflineAudioContext` for grids too large for real time. |
| FEM eigenmodes: arbitrary plates, guitar tops, bells, shells (3, 9, 20, 21) | scikit-fem; NGSolve for 3D; gmsh meshes; `eigsh` shift-invert | No FEM in the browser. Ship frequencies, damping and vertex mode shapes as binary data | Display with Three.js + Threlte. |
| Impedance / transmission line: pipes, horns, toneholes (6, 8, 14-17) | openwind; own numpy TMM | Rust TMM with complex numbers; reflection function by inverse FFT (`realfft`) | Plot impedance curves with Observable Plot or uPlot. |
| Radiation: multipoles, arrays, pistons, open pipe ends (7, 8) | scipy.special analytic; bempp-cl for BEM | TS or Rust analytic directivity; WebGPU or Canvas for pressure maps | pyroomacoustics only for room demos. |
| Nonlinear and self-excited oscillators, mode locking (5) | `solve_ivp`; Poincaré sections; sympy | Rust ODE per sample | van der Pol and coupled-oscillator locking demos. |
| Nonlinear excitation: reed, bow, jet, lips, hammer, mallet (10, 12, 13-16, 19) | `scipy.optimize` Newton solves; `solve_ivp`; openwind reed/lip models | Rust: table lookup (STK `ReedTable`, `BowTable`) or Newton-Raphson with a fixed maximum number of iterations | Use energy-stable schemes for hammer and mallet contact (Bilbao). |
| Analysis: spectra, inharmonicity, decay times (all) | librosa, `scipy.signal` | `realfft` in WASM; `AnalyserNode` for quick views | Same window functions on both sides. |

---

## 10. Bounded decisions and Jev

The physics engine has no bounded decisions for a model. All physics is deterministic code. Jev does not apply there.

Possible bounded decisions in the secondary book-search part:

| Decision | Owner | Reason |
|---|---|---|
| Is this OCR equation valid LaTeX? | Deterministic check (KaTeX parse) | Code gives an exact answer. |
| Does this OCR page need human review? | Jev candidate (score with confidence gate) | Bounded yes/no from page features and parse results. Evaluate on labeled pages first. |
| Which index answers this query (text, equation, figure)? | Jev candidate | Fixed set of routes. Only if a query router is built. |

---

## 11. Risks and open questions

### 11.1 Risks

| # | Risk | Impact | Mitigation |
|---|---|---|---|
| 1 | Real-time CPU budget. 2D FDTD, large modal banks and Newton solves can exceed 2.67 ms per block. Phones and Safari are slower. | Audio dropouts. | Add a performance test for each model. Scale grid and mode count to the device. Render offline when needed. |
| 2 | Accuracy drift. The engine (Rust, maybe `f32`) and the reference (numpy, `f64`) can disagree. A model can sound right but be wrong. | Wrong physics in the textbook. | Golden files, analytic checks and energy checks in CI. Compare with digitized book figures. Use `f64` until tests prove `f32` is safe. |
| 3 | Licences and copyright. openwind, magpie-python and gmsh are GPL. Marker weights and MinerU have conditions. The book is copyrighted. | Legal problems if code or text is published. | GPL tools stay in notebooks. Write engine code from papers, not from GPL code. Keep `book/` private (done: `.gitignore` excludes the PDF; the repo stays private). Re-plot figures from your own computations. |
| 4 | Three languages (Rust, TS, Python) for one person and an AI agent. | Slow builds, setup errors. | Turborepo task graph. One `make`-style entry command per task. Start with one model end to end before you add more. |
| 5 | Browser gaps. No `credentialless` in Safari. WebGPU is partial on Linux and Android. `renderSizeHint` is Chrome only. No WebGPU in the worklet. | Features fail on some devices. | No-SAB baseline. WebGL/Canvas fallback for fields. Test Chromium, Firefox and WebKit with Playwright. |
| 6 | Framework change. Astro 7 has a new Markdown pipeline. SvelteKit 3, Vite 8, Vitest 5, pnpm 12 and TypeScript 7 are all new in 2026. | Upgrade work. | Pin versions with pnpm catalogs. Keep widgets framework-free. Upgrade on purpose, not by default. |
| 7 | Slow upstream releases. uPlot (2025-03), Observable Plot (2025-02), bempp-cl (2025-04), `coi-serviceworker` (2023-12). | Bugs stay unfixed. | Keep thin wrappers so you can swap libraries. |

### 11.2 Open questions

1. Svelte or React for widgets? This report recommends Svelte 5. React is the fallback.
2. `f64` or `f32` in the real-time engine? Measure speed and error per model.
3. Which devices must play audio: desktop only, or phones too?
4. Will the site be public? This decision affects copyright work and hosting headers.
5. Do you want notebooks on the site (marimo WASM export)? The PyO3 engine then needs a Pyodide build (`pyodide-build` 0.39.1).
6. Must Faust run in CI as a test oracle, or only by hand?
7. Which book figures do you digitize for validation, and with which tool?
8. Default sample rate: fixed 48 kHz, or the device rate?

---

## 12. Sources

Registries (checked 2026-10-17):

- npm registry: https://registry.npmjs.org/ (packages: tone, @elemaudio/core, @grame/faustwasm, @rnbo/js, @csound/browser, three, @react-three/fiber, @threlte/core, uplot, webgl-plot, d3, @observablehq/plot, @observablehq/framework, katex, mathjax, ml-matrix, mathjs, numeric, @sveltejs/kit, svelte, next, astro, @astrojs/mdx, @astrojs/svelte, mdsvex, vite, react, pnpm, bun, turbo, vitest, @vitest/browser, @playwright/test, fast-check, node-web-audio-api, ringbuf.js, @lancedb/lancedb)
- PyPI JSON API: https://pypi.org/pypi/{package}/json (numpy, scipy, matplotlib, marimo, jupyterlab, jupytext, scikit-fem, ngsolve, gmsh, openwind, pyroomacoustics, bempp-cl, pyfar, librosa, soundfile, sympy, numba, jax, pyvista, anywidget, maturin, uv, pytest, hypothesis, marker-pdf, mineru, docling, olmocr, sqlite-vec, lancedb, nougat-ocr, mystmd, jupyter-book, quarto-cli, pyodide-build)
- crates.io API: https://crates.io/api/v1/crates/{crate} (fundsp, wasm-bindgen, wasm-pack, pyo3, nalgebra, faer, realfft, rustfft, biquad, approx, insta, proptest, criterion)
- Rust stable channel: https://static.rust-lang.org/dist/channel-rust-stable.toml

Audio platform:

- Web Audio API 1.1 (W3C WD 2026-09-22): https://www.w3.org/TR/webaudio-1.1/
- Chromium Intent to Ship, configurable render quantum: https://groups.google.com/a/chromium.org/g/blink-dev/c/i4c1unRSmcE
- Chrome 153 `renderSizeHint` latency test: https://dev.classmethod.jp/en/articles/chrome-153-webaudio-render-size-hint-latency/
- Audio worklet design pattern (Chrome): https://developer.chrome.com/blog/audio-worklet-design-pattern
- Firefox test, `WebAssembly.Module` in `processorOptions`: https://searchfox.org/firefox-main/source/dom/worklet/tests/test_audioWorklet_options.html
- WebKit bug 220038 (Module to worklet): https://bugs.webkit.org/show_bug.cgi?id=220038
- Emscripten Wasm Audio Worklets: https://emscripten.org/docs/api_reference/wasm_audio_worklets.html
- wasm-bindgen issue #4703: https://github.com/wasm-bindgen/wasm-bindgen/issues/4703
- MDN browser-compat-data (COEP, GPU, AudioContext): https://github.com/mdn/browser-compat-data
- COEP header: https://developer.mozilla.org/docs/Web/HTTP/Reference/Headers/Cross-Origin-Embedder-Policy
- WebGPU spec source (IDL exposure): https://github.com/gpuweb/gpuweb/blob/main/spec/index.bs
- WebGPU implementation status (edited 2026-10-02): https://github.com/gpuweb/gpuweb/wiki/Implementation-Status
- WebGPU in major browsers: https://web.dev/blog/webgpu-supported-major-browsers
- Real-time audio in the browser, 2026 overview: https://audiolab.tools/insights/realtime-audio-in-the-browser
- ringbuf.js: https://github.com/padenot/ringbuf.js

Audio tools:

- Tone.js: https://tonejs.github.io/ and https://github.com/Tonejs/Tone.js
- Elementary: https://github.com/elemaudio/elementary and https://www.elementary.audio/docs/reference/tapOut
- Elementary v2 open source note: https://buttondown.com/elemaudio/archive/elementary-audio-now-open-source/
- Faust: https://github.com/grame-cncm/faust
- Faust libraries: https://github.com/grame-cncm/faustlibraries and https://faustlibraries.grame.fr/libs/physmodels/
- faustwasm: https://github.com/grame-cncm/faustwasm
- Ten Years of Web Audio Modules: https://www.researchgate.net/publication/398764786_Ten_Years_of_Web_Audio_Modules_Audio_Plug-ins_for_the_Web
- RNBO product: https://cycling74.com/products/rnbo
- RNBO export licence update: https://cycling74.com/forums/updated-license-terms-for-max-generated-code-for-export
- RNBO web export: https://rnbo.cycling74.com/learn/exporting-to-the-web-export-target
- Csound: https://github.com/csound/csound and https://csound.com/docs/manual/SiggenWavguide.html
- Cmajor licence: https://cmajor.dev/docs/Licence
- Cmajor examples (web export speed note): https://cmajor.dev/docs/Examples
- fundsp: https://github.com/SamiPerttu/fundsp
- wasm-pack: https://github.com/wasm-bindgen/wasm-pack
- WebCLAP: https://github.com/WebCLAP and https://github.com/free-audio/web-clap

Physical modeling references:

- STK: https://github.com/thestk/stk
- Mutable Instruments eurorack: https://github.com/pichenettes/eurorack
- NESS project end: https://www.epcc.ed.ac.uk/whats-happening/articles/ness-next-generation-sound-synthesis-project-bows-out
- NESS site: https://www.ness.music.ed.ac.uk/
- J. O. Smith, Physical Audio Signal Processing: https://www.dsprelated.com/freebooks/pasp/Digital_Waveguide_Model.html
- Four Decades of Digital Waveguides: https://arxiv.org/pdf/2604.12878
- Willemsen, trombone with dynamic grids (DAFx): https://dafx.de/paper-archive/details/2If-DHS-mT7wE3v8KgQG-w
- Willemsen PhD thesis: https://vbn.aau.dk/ws/files/549451765/PHD_SW_TECH_E_pdf.pdf
- Willemsen repos: https://github.com/SilvinWillemsen
- magpie-python: https://github.com/nemus-Project/magpie-python

Numerics:

- marimo docs: https://docs.marimo.io/
- marimo anywidget: https://docs.marimo.io/api/inputs/anywidget/
- marimo audio: https://docs.marimo.io/api/media/audio/
- scikit-fem examples: https://scikit-fem.readthedocs.io/en/latest/listofexamples.html
- FEniCSx install: https://docs.fenicsproject.org/dolfinx/v0.10.0/python/installation.html
- DOLFINx: https://github.com/FEniCS/dolfinx
- NGSolve: https://github.com/NGSolve/ngsolve
- openwind: https://openwind.inria.fr/
- pyroomacoustics: https://github.com/LCAV/pyroomacoustics
- bempp-cl: https://github.com/bempp/bempp-cl
- pyfar: https://github.com/pyfar/pyfar
- librosa: https://github.com/librosa/librosa
- uv workspaces: https://docs.astral.sh/uv/concepts/projects/workspaces/

Visualization:

- uPlot: https://github.com/leeoniya/uPlot
- webgl-plot: https://github.com/danchitnis/webgl-plot
- Observable Plot: https://github.com/observablehq/plot
- Observable Framework status discussion: https://github.com/observablehq/framework/discussions/2022
- Three.js: https://github.com/mrdoob/three.js
- Three.js WebGPURenderer manual: https://threejs.org/manual/en/webgpurenderer
- Threlte: https://github.com/threlte/threlte
- react-three-fiber: https://github.com/pmndrs/react-three-fiber
- KaTeX releases: https://github.com/KaTeX/KaTeX/releases
- MathJax 4.0 release: https://github.com/mathjax/MathJax-src/releases/tag/4.0.0

Shell and hosting:

- Astro 7 release: https://astro.build/blog/astro-7/
- Cloudflare acquires Astro: https://gigazine.net/gsc_news/en/20260119-cloudflare-acquires-astro
- SvelteKit 3 release candidate: https://svelte.dev/blog/sveltekit-3-release-candidate
- mdsvex: https://github.com/pngwn/MDsveX
- Idyll: https://github.com/idyll-lang/idyll
- Living Papers: https://github.com/uwdata/living-papers
- mystmd: https://github.com/jupyter-book/mystmd
- Vercel headers: https://vercel.com/docs/headers and https://vercel.com/docs/project-configuration/vercel-json#headers
- Cloudflare Pages headers: https://developers.cloudflare.com/pages/configuration/headers/
- GitHub Pages COOP/COEP discussion: https://github.com/orgs/community/discussions/13309
- coi-serviceworker: https://github.com/gzuidhof/coi-serviceworker

Monorepo and tests:

- pnpm releases: https://github.com/pnpm/pnpm/releases
- Turborepo: https://github.com/vercel/turborepo
- Vitest: https://github.com/vitest-dev/vitest
- node-web-audio-api: https://github.com/ircam-ismm/node-web-audio-api

Book ingestion and search:

- MinerU and licence: https://github.com/opendatalab/MinerU
- Marker: https://github.com/datalab-to/marker
- Docling: https://github.com/docling-project/docling
- olmOCR: https://github.com/allenai/olmocr
- Chandra: https://github.com/datalab-to/chandra
- OCR model comparison 2026 (secondary): https://www.docsumo.com/blog/best-ocr-models
- PDF-to-Markdown comparison (secondary): https://jimmysong.io/blog/pdf-to-markdown-open-source-deep-dive/
- Mistral OCR 4.1 pricing (secondary): https://pasqualepillitteri.it/en/news/11041/mistral-ocr-4-1-bounding-boxes-marked-up-pages
- sqlite-vec: https://github.com/asg017/sqlite-vec
- LanceDB: https://github.com/lancedb/lancedb
