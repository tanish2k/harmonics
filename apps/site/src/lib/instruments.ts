// Instrument presets for the wind instrument: bore geometry, valve and playing ranges.
//
// Every bore is "pre + variable cylinder + post": the valve loops of the trumpet and the
// slide of the trombone change only the cylinder's length, so the engine refits the bore
// in a few milliseconds (TunableBore). The bells and the valve and slide lengths were tuned
// with the same engine: the trumpet's resonances 2-8 lie within 6 cents rms of a harmonic
// series, each valve lowers the 4th resonance by its nominal semitones, and each slide
// position by one more semitone (crates/harmonics-core, see docs/roadmap.md).

import { type Engine, lips, reed, type ValveParams } from "@harmonics/engine";

export type Section =
  | { shape: "cylinder"; length: number; r: number }
  | { shape: "cone"; length: number; rIn: number; rOut: number }
  | { shape: "bessel"; length: number; rIn: number; rOut: number; epsilon: number };

export type Control =
  | { kind: "valves"; extra: [number, number, number] }
  | { kind: "slide"; positions: number[] }
  | { kind: "none" };

export type PresetId = "trumpet" | "trombone" | "alphorn" | "didgeridoo" | "clarinet";

export interface Preset {
  id: PresetId;
  name: string;
  /** One line for the display. */
  about: string;
  /** Valve at the start; `frequency` is the starting lip (or reed) resonance. */
  valve: ValveParams;
  pre: Section[];
  /** Radius (m) and base length (m) of the variable cylinder. */
  radius: number;
  baseLength: number;
  post: Section[];
  control: Control;
  /** Highest bore mode (Hz) in the model; the bell's ripples above it are left out. */
  fMax: number;
  /** Range of the dial and of the pitch reader (Hz). */
  dial: [number, number];
  /** Range of the valve's resonance control (Hz). */
  valveRange: [number, number];
  /** Breath pressure: fader maximum and the start value (Pa). */
  pressureMax: number;
  pressure: number;
  /** Microphone gain: radiated pressure (Pa at 1 m) to output samples. */
  gain: number;
  finish: "metal" | "matte";
}

const SEMITONE = 2 ** (1 / 12);

export const PRESETS: Record<PresetId, Preset> = {
  trumpet: {
    id: "trumpet",
    name: "Trumpet",
    about: "B♭ trumpet: a cylinder and a Bessel bell, three valves",
    valve: lips(276), // 0.8 x mode 3 (345 Hz)
    pre: [
      { shape: "cylinder", length: 0.0035, r: 0.008 }, // cup
      { shape: "cylinder", length: 0.007, r: 0.0018 }, // throat
      { shape: "cone", length: 0.06, rIn: 0.0018, rOut: 0.0042 }, // backbore
      { shape: "cone", length: 0.25, rIn: 0.0042, rOut: 0.0056 }, // leadpipe
    ],
    radius: 0.0058,
    baseLength: 0.5606,
    post: [
      { shape: "cone", length: 0.2, rIn: 0.0058, rOut: 0.0075 },
      { shape: "bessel", length: 0.35, rIn: 0.0075, rOut: 0.061, epsilon: 0.85 },
    ],
    // Valve 1 lowers by 2 semitones, valve 2 by 1, valve 3 by 3.
    control: { kind: "valves", extra: [0.177, 0.0854, 0.2759] },
    fMax: 3000,
    dial: [60, 1300],
    valveRange: [60, 1100],
    pressureMax: 15000,
    pressure: 4500,
    gain: 0.4,
    finish: "metal",
  },
  trombone: {
    id: "trombone",
    name: "Trombone",
    about: "B♭ tenor trombone: a slide with seven positions",
    valve: { ...lips(138), width: 0.012 }, // 0.8 x mode 3 (173 Hz)
    pre: [
      { shape: "cylinder", length: 0.009, r: 0.0125 },
      { shape: "cylinder", length: 0.008, r: 0.0033 },
      { shape: "cone", length: 0.07, rIn: 0.0033, rOut: 0.0045 },
      { shape: "cone", length: 0.23, rIn: 0.0045, rOut: 0.0062 },
    ],
    radius: 0.0064,
    baseLength: 1.5211,
    post: [
      { shape: "cone", length: 0.25, rIn: 0.0064, rOut: 0.009 },
      { shape: "bessel", length: 0.7, rIn: 0.009, rOut: 0.108, epsilon: 0.65 },
    ],
    // Slide travel (m) for positions 1-7; the tube gets twice this longer.
    control: { kind: "slide", positions: [0, 0.0819, 0.1716, 0.2708, 0.3796, 0.4975, 0.6219] },
    fMax: 2500,
    dial: [30, 800],
    valveRange: [30, 650],
    pressureMax: 8000,
    pressure: 2000,
    gain: 1.6,
    finish: "metal",
  },
  alphorn: {
    id: "alphorn",
    name: "Alphorn",
    about: "Alphorn: a long cone with a wide bell",
    valve: { ...lips(150), width: 0.012 }, // 0.8 x mode 4 (188 Hz)
    pre: [
      { shape: "cylinder", length: 0.006, r: 0.01 },
      { shape: "cylinder", length: 0.007, r: 0.0025 },
      { shape: "cone", length: 0.08, rIn: 0.0025, rOut: 0.005 },
    ],
    radius: 0.005,
    baseLength: 0,
    post: [
      { shape: "cone", length: 2.6, rIn: 0.005, rOut: 0.028 },
      { shape: "bessel", length: 0.75, rIn: 0.028, rOut: 0.085, epsilon: 0.6 },
    ],
    control: { kind: "none" },
    fMax: 2000,
    dial: [35, 900],
    valveRange: [35, 800],
    pressureMax: 6000,
    pressure: 2000,
    gain: 1.6,
    finish: "matte",
  },
  didgeridoo: {
    id: "didgeridoo",
    name: "Didgeridoo",
    about: "Didgeridoo: a wide cone, 3 to 8.4 cm, no mouthpiece",
    // Heavier, more damped, wider lips: with the airway they drone from 0.5 to 3 kPa, as players
    // do at 0.8-2 kPa (Tarnopolsky et al. 2006).
    valve: { ...lips(66), mu: 12, q: 5, width: 0.025 },
    pre: [],
    radius: 0.015,
    baseLength: 0,
    post: [{ shape: "cone", length: 1.45, rIn: 0.015, rOut: 0.042 }],
    control: { kind: "none" },
    fMax: 2500,
    dial: [40, 900],
    valveRange: [40, 500],
    pressureMax: 4000,
    pressure: 1200,
    gain: 4,
    finish: "matte",
  },
  clarinet: {
    id: "clarinet",
    name: "Clarinet",
    about: "Clarinet-like: a cylinder with a small flare and a cane reed, no tone holes",
    valve: reed(),
    pre: [],
    radius: 0.0075,
    baseLength: 0.58,
    post: [{ shape: "cone", length: 0.06, rIn: 0.0075, rOut: 0.02 }],
    control: { kind: "none" },
    fMax: 3000,
    dial: [100, 3200],
    valveRange: [1200, 4000],
    pressureMax: 5000,
    pressure: 2200,
    gain: 1.4,
    finish: "matte",
  },
};

export const PRESET_ORDER: PresetId[] = ["trumpet", "trombone", "alphorn", "didgeridoo", "clarinet"];

/** Profile points (x0, r0, x1, r1, ...) of sections placed one after another from x = 0. */
export function sectionPoints(engine: Engine, sections: Section[], x0 = 0): number[] {
  const out: number[] = [];
  let x = x0;
  for (const s of sections) {
    let pts: Float64Array;
    if (s.shape === "cylinder") pts = new Float64Array([0, s.r, s.length, s.r]);
    else if (s.shape === "cone") pts = new Float64Array([0, s.rIn, s.length, s.rOut]);
    else pts = engine.boreShape("bessel", s.length, s.rIn, s.rOut, s.epsilon, 60);
    // A radius step between sections is two points at one x (Bore::from_points keeps it).
    for (let i = 0; i < pts.length; i += 2) out.push(x + pts[i], pts[i + 1]);
    x += s.length;
  }
  return out;
}

export function sectionsLength(sections: Section[]): number {
  return sections.reduce((a, s) => a + s.length, 0);
}

/** The whole bore with the variable cylinder `length` long, for drawing. */
export function wholeProfile(engine: Engine, p: Preset, length: number): Float64Array {
  const pre = sectionPoints(engine, p.pre);
  const x1 = sectionsLength(p.pre);
  const cyl = length > 0 ? [x1, p.radius, x1 + length, p.radius] : [];
  const post = sectionPoints(engine, p.post, x1 + length);
  return new Float64Array([...pre, ...cyl, ...post]);
}

/** Length of the variable cylinder for the pressed valves or the slide position (m). */
export function variableLength(p: Preset, valves: boolean[], slide: number): number {
  if (p.control.kind === "valves") return p.baseLength + p.control.extra.reduce((a, e, i) => a + (valves[i] ? e : 0), 0);
  if (p.control.kind === "slide") return p.baseLength + 2 * slide;
  return p.baseLength;
}

/** The longest air column of a preset (all valves down, slide out), for a fixed 3D scale. */
export function maxLength(p: Preset): number {
  const pos = p.control.kind === "slide" ? p.control.positions : [0];
  const v = variableLength(p, [true, true, true], pos[pos.length - 1]);
  return sectionsLength(p.pre) + v + sectionsLength(p.post);
}

const NAMES = ["C", "C♯", "D", "E♭", "E", "F", "F♯", "G", "A♭", "A", "B♭", "B"];

/** Nearest equal-tempered note (A4 = 440 Hz) and the offset in cents. */
export function noteOf(f: number): { name: string; octave: number; cents: number } {
  const midi = 69 + 12 * Math.log2(f / 440);
  const n = Math.round(midi);
  return { name: NAMES[((n % 12) + 12) % 12], octave: Math.floor(n / 12) - 1, cents: 100 * (midi - n) };
}

export function semitones(f: number, k: number): number {
  return f * SEMITONE ** k;
}
