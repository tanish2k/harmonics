# Roadmap

This plan covers all 21 chapters over many sessions. Update the status columns at the end of
each session.

## Phases

| Phase | Scope | Main output | Status |
|---|---|---|---|
| 0. Foundation | Repo, book ingestion, research, plan | Stage 1 and MinerU import for all chapters; checks for ch. 1-3; research; tool evaluation; this plan | Done |
| 1. Platform slice | Stack decision; one model end to end | Damped oscillator (ch. 1): numpy reference -> Rust core -> WASM worklet -> web page with sliders, scope and sound; PyO3 notebook; tests | Done |
| 2. Part I: vibrating systems | Chapters 1-5 | Oscillators, strings, bars, membranes, plates, coupled and nonlinear systems | In progress (ch. 1 slice done) |
| 3. Part II: sound waves | Chapters 6-8 | Acoustic components, radiation, pipe and horn impedance, bores | In progress (ch. 8 bore engine, lab and notebook done) |
| 4. Part III: strings | Chapters 9-12 | Guitar, bowed string, harp and harpsichord, piano | |
| 5. Part IV: winds | Chapters 13-17 | Reed and lip valves, brass, woodwinds, flutes, organ | Started (HW 1 instrument, see below) |
| 6. Part V: percussion | Chapters 18-21 | Drums, mallet bars, cymbals and steelpans, bells | |
| Cross-cutting | All | Search over the book (SQLite FTS5), site, performance and accuracy tests | |

Stage-2 transcription runs one or two chapters ahead of the study work. Do not transcribe all
chapters at once: each run teaches us how to improve the procedure.

## Per-chapter loop

Each chapter is done when all five steps are done (see `AGENTS.md`):

1. **Book**: `chapter.md` + `summary.md` (procedure: `book/STAGE2.md`).
2. **Notebook**: derivations and numerical copies of the key figures.
3. **Engine**: components with a reference version and tests.
4. **Playground**: change parameters, see and hear the result.
5. **Validation**: list of equations and figures reproduced, with the error.

## Chapter plan

"Engine parts" are first proposals. The chapter summaries refine them.

### Part I: Vibrating systems (theory base)

| Ch | Physics | Engine parts | Playgrounds | Validate against |
|---|---|---|---|---|
| 1 | Simple, damped and forced oscillators; Q; impedance; transients; 2D oscillator; Lissajous figures; two-mass modes; Duffing oscillator | `Oscillator` (mass-spring-damper, exact or bilinear step), drivers (impulse, sine, sweep), frequency response, XY scope, 2-DOF modes, Duffing | Damped oscillator lab; beats; resonance curve and phase; Lissajous; Helmholtz resonator; coupled masses; Duffing jump | Eq. 1.32-1.34; Figs. 1.6, 1.12, 1.14, 1.15, 1.19, 1.21-1.22 |
| 2 | Wave equation; travelling and standing waves; plucked, struck and bowed strings; impedance; damping; bars (free, fixed); stiff strings; dispersion; torsion | Ideal and stiff string (waveguide and modal); Euler-Bernoulli bar modes; dispersion filters; pluck and strike excitation | Pluck position and spectrum; Helmholtz motion; inharmonicity; bar modes (xylophone) | Plucked-string spectra; bar mode ratios; stiff-string partials |
| 3 | Rectangular and circular membranes; Bessel functions; air loading; plates; Chladni patterns; wood plates; shells; driving-point impedance | Modal membrane (Bessel zeros); 2D FDTD membrane and plate (visual on GPU); FEM plate modes (offline data) | Membrane modes; Chladni plate; square-plate mode mixing | Fig. 3.6 ratios; Figs. 3.13-3.15 plate modes |
| 4 | Coupled oscillators; normal modes; weak and strong coupling; string on soundboard; two strings on a bridge; modal analysis; FEM | N-DOF linear system; modal analysis tools; string-soundboard coupling; coupled unison strings | Coupling strength explorer; double decay and beats | Figs. 4.x normal-mode splitting; two-stage decay |
| 5 | Harmonic balance; self-excited (van der Pol) oscillator; multimode systems; mode locking | Nonlinear ODE integrators; van der Pol; locked multimode oscillator | Self-oscillation from a static drive; mode locking | Limit-cycle amplitude; locking range |

### Part II: Sound waves

| Ch | Physics | Engine parts | Playgrounds | Validate against |
|---|---|---|---|---|
| 6 | Plane and spherical waves; SPL and intensity; reflection, diffraction, absorption; lumped acoustic components | Acoustic units and dB tools; lumped acoustic network (mass, compliance, resistance) | Helmholtz resonator designer; wave propagation | Helmholtz frequency formulas |
| 7 | Multipoles; source pairs and arrays; spherical source; line sources; baffled piston; unbaffled radiators | Radiation module: directivity, radiation impedance of a piston | Directivity explorer; dipole cancellation | Piston radiation impedance; directivity plots |
| 8 | Cylindrical pipes; wall losses; end correction; impedance curves; horns (Webster); conical, exponential and Bessel horns; time domain | Transmission-matrix (TMM) impedance calculator; Webster horn solver; waveguide bore; reflection function | Pipe and horn impedance lab; open and closed pipes | Impedance curves of F&R ch. 8 |

### Part III: String instruments

| Ch | Physics | Engine parts | Playgrounds | Validate against |
|---|---|---|---|---|
| 9 | Guitar as coupled vibrators (top plate, air cavity, back); string force; radiation; electric guitar; frets | 2- and 3-oscillator body model; string-to-bridge coupling; pickup model | Guitar body designer; pluck and hear | Two-oscillator response curves |
| 10 | Helmholtz motion; bow force and position (Schelleng); body modes; bridge; radiation; wolf tone | Bowed string (waveguide + friction curve); body filter; bridge filter | Bowing lab with playability map | Helmholtz motion; Schelleng limits |
| 11 | Koto; harp; harpsichord plucking; clavichord | Plucked string with soundboard admittance; plectrum model | Harpsichord pluck point and registers | Spectra of F&R ch. 11 |
| 12 | Piano action; strings and inharmonicity; felt hammer; soundboard; double decay; stretch tuning | Nonlinear hammer-string contact; coupled unisons; soundboard modal; tuning tables | Piano note builder; hammer hardness; stretch tuning | Inharmonicity B; decay curves |

### Part IV: Wind instruments

| Ch | Physics | Engine parts | Playgrounds | Validate against |
|---|---|---|---|---|
| 13 | Pressure-controlled valves (inward and outward striking); reservoir impedance; reed and horn coupling; nonlinearity; time domain | Reed and lip valve models; reflection-function model (bore + valve) | Reed generator lab; threshold of oscillation | Regeneration conditions of ch. 13 |
| 14 | Brass horn profiles; mouthpiece; valves and slides; nonlinear propagation; input impedance; mutes | Lip valve + bore (TMM and waveguide); valve combinations; brassiness | Trumpet lab: lips, valves, mutes | Input impedance peaks |
| 15 | Bore shapes; tone holes and cutoff; impedance curves; reed and air column; clarinet, oboe, bassoon, saxophone | Tone-hole lattice TMM; register hole; clarinet waveguide | Clarinet fingering and register | Tone-hole cutoff frequency |
| 16 | Air jets; jet instability; jet-resonator interaction; regeneration; mode transitions; recorder; flute | Jet-drive model (delay + nonlinearity); flue-pipe waveguide | Recorder and flute lab: blowing pressure and overblowing | Jet transit-time conditions |
| 17 | Organ ranks; scaling; mixtures and mutations; temperament; voicing; reed pipes | Rank and scaling tables; temperament system; stop mixer | Organ console | Scaling rules |

### Part V: Percussion instruments

| Ch | Physics | Engine parts | Playgrounds | Validate against |
|---|---|---|---|---|
| 18 | Timpani (membrane + air loading + kettle); bass and side drums; snares; Indian drums; tom-toms | Membrane modal with air loading; coupled membranes; loaded membrane (tabla) | Timpani tuning; tabla loading | Timpani mode ratios |
| 19 | Glockenspiel; marimba bar tuning (undercut); resonators; xylophone; vibes; mallets; chimes; triangles; gamelan | Bar FEM and tuning optimizer; mallet contact; tube resonator | Marimba bar designer | Bar tuning ratios 1:4:10 |
| 20 | Cymbals; tam-tams; gongs; nonlinear mode coupling; steelpans | Plate and shell modal with nonlinear coupling; steelpan note areas | Gong pitch glide; steelpan tuning | Pitch glide; mode spectra |
| 21 | Church bells: modes, strike note, tuning, major-third bell, warble, scaling; handbells; Chinese two-tone bells | Bell FEM modal data; warble (split degenerate modes); strike-note tools | Bell designer and ringer | Bell partial ratios (hum, prime, tierce, quint, nominal) |

## Wind instruments: status (chapters 13-15)

Done:

- Engine (`crates/harmonics-core`): `acoustics::ModalBore` (modal fit of the exact input
  impedance on a 1 Hz grid; `fit_broad` for broad airway resonances), `acoustics::TunableBore`
  (valves and slides refit in about 2 ms), `Bore::field_at` (pressure and flow at any point),
  `acoustics::airway` (the player's airway from MRI area functions, soft walls `Losses::Tissue`,
  the duct below the glottis), `instrument::WindInstrument` (lip or reed valve, Bernoulli flow,
  optional swept flow, implicit coupling to the bore and to the airway in series),
  `threshold` and `modal_threshold` (F&R section 13.3), `analysis::pitch::nsdf`.
- WASM exports and the TypeScript wrapper, with Vitest tests.
- Playground `/ch13/wind-instrument`: the HW 1 device. The player and the instrument in one 3D
  space, cut through the middle: head and airway from the area function, lips replaying one real
  cycle, folded trumpet, trombone, alphorn, didgeridoo, clarinet; pressure and air motion inside
  both ducts and the sound in the room, rebuilt harmonic by harmonic. Tongue pad, glottis, views,
  slow motion.
- Validation (tests/wind.rs, tests/airway.rs, tests/pitch.rs): see the table on the playground
  page and `docs/research/player-airway-and-lips.md`.

Open:

1. Python reference and pytest for the wind model and the airway (AGENTS.md rule): a slow numpy
   fit of `ModalBore`, an independent integrator (for example RK4 at 8x oversampling) for
   `WindInstrument`, and a numpy transfer-matrix airway, compared with the engine through new
   `harmonics-py` bindings.
2. Two-mass lips (start from Richards 2003), lip Q nearer the human 1.2-2.4, then the swept flow.
3. Airway peaks while playing are 2-3 times too high (Boutin et al. 2015): find the cause (wall
   damping, lungs) with the playing data, not the closed-glottis data.
4. Chapter 13 notebook: thresholds against lip tension and airway, the regeneration conditions.
5. Tone holes (chapter 15) for the clarinet; a radiation path above the bell's cutoff.
6. Didgeridoo formants (Tarnopolsky et al. 2005): turn the dips near airway maxima into a test.

## Next session (phase 1)

1. Read the summaries of chapters 1-7 (`book/chapters/0[1-7]-*/summary.md`). Each one lists
   engine parts, playground ideas, validation targets and print errors found in the book.
2. Complete chapter 1 in the engine: `synth::PartialBank`, `osc::Mdof`, `osc::Planar2d`,
   `osc::Duffing` and `analysis::HarmonicBalance` (`osc::Resonator` and `osc::ModalBank` are
   done), each with a reference model, tests and a playground.
3. Chapter 2: strings and bars (`string::Modal`, `string::Waveguide`, `bar::Euler`), with
   plucked and struck string playgrounds.
4. Add a CI workflow (GitHub Actions) that runs `pnpm test` (it uses Actions minutes on the
   private repo; decide first).
5. Stage-2 checks for chapters 8-21, one or two chapters ahead of the engine work.
