// Typed main-thread wrapper of the harmonics-wasm C ABI (crates/harmonics-wasm).
// All physics runs in Rust; this file only moves numbers in and out of linear memory.
// The AudioWorklet uses the same exports from apps/site/public/worklets/.

export * from "./params";
export * from "./wind";
import type { SdofParams } from "./params";
import { ModalFit, type Pitch, type Threshold, VALVE_CODE, type ValveParams } from "./wind";

interface Exports {
  memory: WebAssembly.Memory;
  hm_alloc_f32(n: number): number;
  hm_free_f32(p: number, n: number): void;
  hm_alloc_f64(n: number): number;
  hm_free_f64(p: number, n: number): void;
  sdof_new(m: number, k: number, r: number, fs: number): number;
  sdof_free(v: number): void;
  sdof_set_params(v: number, m: number, k: number, r: number): void;
  sdof_set_state(v: number, x: number, vel: number): void;
  sdof_strike(v: number, j: number): void;
  sdof_set_drive(v: number, on: number, amplitude: number, frequency: number): void;
  sdof_process(v: number, out: number, n: number, what: number, gain: number): void;
  sdof_x(v: number): number;
  sdof_v(v: number): number;
  sdof_force(v: number): number;
  sdof_free_response(m: number, k: number, r: number, x0: number, v0: number, fs: number, n: number, out: number): void;
  sdof_receptance(m: number, k: number, r: number, omega: number, n: number, mag: number, phase: number): void;
  sdof_impedance(m: number, k: number, r: number, omega: number, n: number, re: number, im: number): void;
  bore_shape(kind: number, length: number, rIn: number, rOut: number, eps: number, nOut: number, out: number): number;
  bore_impedance(pts: number, nPts: number, temp: number, rad: number, los: number, freqs: number, n: number, re: number, im: number): void;
  bore_peaks(pts: number, nPts: number, temp: number, rad: number, los: number, adm: number, fLo: number, fHi: number, max: number, out: number): number;
  bore_field(pts: number, nPts: number, temp: number, rad: number, los: number, freq: number, maxRows: number, out: number): number;
  bore_impulse_response(pts: number, nPts: number, temp: number, rad: number, los: number, fs: number, n: number, out: number): void;
  bore_reflection(pts: number, nPts: number, temp: number, rad: number, los: number, fs: number, n: number, out: number): void;
  bore_z0(temp: number, rIn: number): number;
  air_c(temp: number): number;
  bore_modal(pts: number, nPts: number, temp: number, rad: number, los: number, fLo: number, fMax: number, maxModes: number, out: number): number;
  tunable_new(pre: number, nPre: number, radius: number, post: number, nPost: number, temp: number, rad: number, los: number, fMax: number): number;
  tunable_free(tb: number): void;
  tunable_fit(tb: number, length: number, fLo: number, fMax: number, maxModes: number, out: number): number;
  wind_threshold(
    modes: number, nModes: number, tract: number, nTract: number, temp: number,
    kind: number, f: number, q: number, mu: number, width: number, rest: number, swept: number,
    fLo: number, fHi: number, pMax: number, out: number,
  ): number;
  pitch_nsdf(x: number, n: number, fs: number, fLo: number, fHi: number, out: number): number;
  wind_new(fs: number, temp: number): number;
  wind_free(w: number): void;
  wind_set_modes(w: number, modes: number, nModes: number): void;
  wind_set_valve(w: number, kind: number, f: number, q: number, mu: number, width: number, rest: number, swept: number): void;
  wind_set_breath(w: number, pressure: number, rise: number, fall: number): void;
  wind_set_noise(w: number, level: number): void;
  wind_process(w: number, n: number, gain: number, radiated: number, opening: number, p: number, u: number, mouth: number): void;
  wind_set_tract(w: number, modes: number, nModes: number): void;
  bore_field_at(pts: number, nPts: number, temp: number, rad: number, los: number, freqs: number, nFreqs: number, xs: number, nX: number, out: number): void;
  airway_modal(q1: number, q2: number, glottis: number, fMax: number, maxModes: number, out: number): number;
  airway_profile(q1: number, q2: number, glottis: number, maxPoints: number, out: number): number;
  airway_areas(q1: number, q2: number, out: number): number;
  airway_vowel(i: number, out: number): void;
  wind_mouth_pressure(w: number): number;
}

export type Radiation = "closed" | "open" | "unflanged" | "flanged" | "matched";
export type ShapeKind = "cylinder" | "cone" | "exponential" | "bessel";

/** Acoustic conditions of a bore computation (F&R ch. 8). */
export interface BoreOptions {
  temperature: number;
  radiation: Radiation;
  wallLosses: boolean;
  /** Soft, yielding walls of the human airway (losses::Tissue) in place of rigid ones. */
  tissue?: boolean;
}

const lossCode = (o: BoreOptions) => (o.tissue ? 2 : +o.wallLosses);

/** The player's airway (vocal tract, glottis, the duct below) for one articulation. */
export interface Airway {
  /** Modal model of its impedance seen from the lips. */
  modes: ModalFit;
  /** Profile from the lips inward (x, r in m), for fields; use with `AIRWAY_OPTIONS`. */
  profile: Float64Array;
  /** The 44 tract areas (cm^2), glottis to lips. */
  areas: number[];
  /** Length of each tract section (cm). */
  sectionCm: number;
}

/** Air and walls of the airway: body temperature, soft walls, open below (or closed glottis). */
export const AIRWAY_OPTIONS: BoreOptions = { temperature: 37, radiation: "open", wallLosses: true, tissue: true };

const RADIATION_CODE: Record<Radiation, number> = { closed: 0, open: 1, unflanged: 2, flanged: 3, matched: 4 };
const SHAPE_CODE: Record<ShapeKind, number> = { cylinder: 0, cone: 1, exponential: 2, bessel: 3 };

export interface Peak {
  frequency: number;
  height: number;
  q: number;
}

/** Complex pressure (Pa) and flow (m^3/s) at one position, for a unit input flow. */
export interface FieldPoint {
  pRe: number;
  pIm: number;
  uRe: number;
  uIm: number;
}

export interface FieldRow {
  x: number;
  pAbs: number;
  pArg: number;
  uAbs: number;
  uArg: number;
}

export class Engine {
  readonly exports: Exports;

  constructor(module: WebAssembly.Module) {
    this.exports = new WebAssembly.Instance(module, {}).exports as unknown as Exports;
  }

  /** Allocate `count` f64 buffers of length `n`, run `fn`, copy the buffers out, free them. */
  private withBuffers(n: number, count: number, fill: Float64Array[] | null, fn: (ptrs: number[]) => void): Float64Array[] {
    const e = this.exports;
    const ptrs = Array.from({ length: count }, () => e.hm_alloc_f64(n));
    try {
      fill?.forEach((src, i) => new Float64Array(e.memory.buffer, ptrs[i], n).set(src));
      fn(ptrs);
      // Read after the call: memory.buffer may have grown and been replaced.
      return ptrs.map((p) => new Float64Array(e.memory.buffer, p, n).slice());
    } finally {
      ptrs.forEach((p) => e.hm_free_f64(p, n));
    }
  }

  /** Copy `data` into fresh f64 buffers, run `fn` with their pointers, free them. */
  private withInputs<T>(data: Float64Array[], outSizes: number[], fn: (inPtrs: number[], outPtrs: number[]) => T): { result: T; outs: Float64Array[] } {
    const e = this.exports;
    const ins = data.map((d) => {
      const ptr = e.hm_alloc_f64(Math.max(1, d.length));
      new Float64Array(e.memory.buffer, ptr, d.length).set(d);
      return ptr;
    });
    const outs = outSizes.map((n) => e.hm_alloc_f64(Math.max(1, n)));
    try {
      const result = fn(ins, outs);
      return { result, outs: outs.map((ptr, i) => new Float64Array(e.memory.buffer, ptr, outSizes[i]).slice()) };
    } finally {
      ins.forEach((ptr, i) => e.hm_free_f64(ptr, Math.max(1, data[i].length)));
      outs.forEach((ptr, i) => e.hm_free_f64(ptr, Math.max(1, outSizes[i])));
    }
  }

  /** Profile points (x0, r0, x1, r1, ...) of a standard bore shape (F&R Eqs. 8.48, 8.58). */
  boreShape(kind: ShapeKind, length: number, rIn: number, rOut: number, epsilon = 0.7, n = 200): Float64Array {
    const { result, outs } = this.withInputs([], [2 * n], (_, [out]) =>
      this.exports.bore_shape(SHAPE_CODE[kind], length, rIn, rOut, epsilon, n, out),
    );
    return outs[0].subarray(0, 2 * result);
  }

  /** Input impedance (Pa s/m^3) of a profile at frequencies in Hz (F&R Eqs. 8.23, 8.51). */
  boreImpedance(profile: Float64Array, o: BoreOptions, freqs: Float64Array): { re: Float64Array; im: Float64Array } {
    const n = freqs.length;
    const { outs } = this.withInputs([profile, freqs], [n, n], ([pts, f], [re, im]) =>
      this.exports.bore_impedance(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], lossCode(o), f, n, re, im),
    );
    return { re: outs[0], im: outs[1] };
  }

  /** Peaks of |Z_in| (or of the admittance |1/Z_in|) with their Q. */
  borePeaks(profile: Float64Array, o: BoreOptions, fLo: number, fHi: number, admittance = false, max = 24): Peak[] {
    const { result, outs } = this.withInputs([profile], [3 * max], ([pts], [out]) =>
      this.exports.bore_peaks(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], lossCode(o), +admittance, fLo, fHi, max, out),
    );
    return Array.from({ length: result }, (_, i) => ({ frequency: outs[0][3 * i], height: outs[0][3 * i + 1], q: outs[0][3 * i + 2] }));
  }

  /** Pressure and flow along the bore for unit input flow at `freq` (standing waves). */
  boreField(profile: Float64Array, o: BoreOptions, freq: number, maxRows = 200): FieldRow[] {
    const { result, outs } = this.withInputs([profile], [5 * maxRows], ([pts], [out]) =>
      this.exports.bore_field(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], lossCode(o), freq, maxRows, out),
    );
    const v = outs[0];
    return Array.from({ length: result }, (_, i) => ({ x: v[5 * i], pAbs: v[5 * i + 1], pArg: v[5 * i + 2], uAbs: v[5 * i + 3], uArg: v[5 * i + 4] }));
  }

  /** Far-field pressure for a unit flow impulse at the input: the "tap" sound. n is a power of two. */
  boreImpulseResponse(profile: Float64Array, o: BoreOptions, fs: number, n: number): Float64Array {
    const { outs } = this.withInputs([profile], [n], ([pts], [out]) =>
      this.exports.bore_impulse_response(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], lossCode(o), fs, n, out),
    );
    return outs[0];
  }

  /** Reflection function r(t) at the input (F&R Eqs. 8.77-8.82). n is a power of two. */
  boreReflection(profile: Float64Array, o: BoreOptions, fs: number, n: number): Float64Array {
    const { outs } = this.withInputs([profile], [n], ([pts], [out]) =>
      this.exports.bore_reflection(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], lossCode(o), fs, n, out),
    );
    return outs[0];
  }

  /** rho c / S at the input radius. */
  boreZ0(temperature: number, rIn: number): number {
    return this.exports.bore_z0(temperature, rIn);
  }

  /** Speed of sound (m/s) at a temperature. */
  airC(temperature: number): number {
    return this.exports.air_c(temperature);
  }

  /** Modal model of a bore: its impedance peaks between fLo and fMax as resonances (F&R ch. 8, 13). */
  boreModal(profile: Float64Array, o: BoreOptions, fLo: number, fMax: number, maxModes = 32): ModalFit {
    const size = 1 + 6 * maxModes;
    const { result, outs } = this.withInputs([profile], [size], ([pts], [out]) =>
      this.exports.bore_modal(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], lossCode(o), fLo, fMax, maxModes, out),
    );
    return new ModalFit(outs[0].slice(0, 1 + 6 * result));
  }

  /**
   * A bore `pre` + a cylinder of variable length + `post` (valve loops, a trombone slide). The
   * fixed parts are computed once; each `fit(length)` is then fast enough to play with.
   */
  tunableBore(pre: Float64Array, radius: number, post: Float64Array, o: BoreOptions, fMax: number): TunableBore {
    const { result } = this.withInputs([pre, post], [], ([a, b]) =>
      this.exports.tunable_new(a, pre.length / 2, radius, b, post.length / 2, o.temperature, RADIATION_CODE[o.radiation], lossCode(o), fMax),
    );
    return new TunableBore(this.exports, result, fMax);
  }

  /**
   * Lowest breath pressure that starts the valve on the modal bore, and the starting frequency
   * (F&R section 13.3). A vocal tract `tract` adds in series with the bore (Eq. 13.11).
   */
  windThreshold(fit: ModalFit, v: ValveParams, temperature: number, fLo: number, fHi: number, pMax = 15000, tract: ModalFit | null = null): Threshold | null {
    const t = tract ?? new ModalFit(new Float64Array([0]));
    const { result, outs } = this.withInputs([fit.flat, t.flat], [2], ([m, tm], [out]) =>
      this.exports.wind_threshold(m, fit.count, tm, t.count, temperature, VALVE_CODE[v.kind], v.frequency, v.q, v.mu, v.width, v.restOpening, v.sweptArea, fLo, fHi, pMax, out),
    );
    return result ? { pressure: outs[0][0], frequency: outs[0][1] } : null;
  }

  /**
   * The sound field inside a bore: pressure and flow at positions `xs` (m) for a unit input
   * flow, at each frequency (Hz). Index the result as [freq][position].
   */
  boreFieldAt(profile: Float64Array, o: BoreOptions, freqs: ArrayLike<number>, xs: ArrayLike<number>): FieldPoint[][] {
    const nf = freqs.length, nx = xs.length;
    const { outs } = this.withInputs([profile, Float64Array.from(freqs), Float64Array.from(xs)], [4 * nf * nx], ([pts, f, x], [out]) =>
      this.exports.bore_field_at(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], lossCode(o), f, nf, x, nx, out),
    );
    const v = outs[0];
    return Array.from({ length: nf }, (_, k) =>
      Array.from({ length: nx }, (_, i) => {
        const j = (k * nx + i) * 4;
        return { pRe: v[j], pIm: v[j + 1], uRe: v[j + 2], uIm: v[j + 3] };
      }),
    );
  }

  /** Pitch of a periodic signal (NSDF), or null for silence and noise. */
  pitch(x: ArrayLike<number>, fs: number, fLo: number, fHi: number): Pitch | null {
    const { result, outs } = this.withInputs([Float64Array.from(x)], [2], ([buf], [out]) =>
      this.exports.pitch_nsdf(buf, x.length, fs, fLo, fHi, out),
    );
    return result ? { frequency: outs[0][0], clarity: outs[0][1] } : null;
  }

  /**
   * The player's airway for the articulation (q1, q2) of Story's (2005) vocal tract and a glottal
   * area in cm^2 (0: closed). F&R section 13.3: its impedance acts in series with the bore.
   */
  airway(q1: number, q2: number, glottisCm2: number, fMax = 4000, maxModes = 64): Airway {
    const e = this.exports;
    const size = 1 + 6 * maxModes;
    const { result, outs } = this.withInputs([], [size, 2 * 200, 44], (_, [m, pr, ar]) => {
      const n = e.airway_modal(q1, q2, glottisCm2, fMax, maxModes, m);
      const np = e.airway_profile(q1, q2, glottisCm2, 200, pr);
      const sectionCm = e.airway_areas(q1, q2, ar);
      return { n, np, sectionCm };
    });
    return {
      modes: new ModalFit(outs[0].slice(0, 1 + 6 * result.n)),
      profile: outs[1].slice(0, 2 * result.np),
      areas: Array.from(outs[2]),
      sectionCm: result.sectionCm,
    };
  }

  /** Articulations (q1, q2) closest to Story's (2008) measured vowels /i/, /ɑ/, /u/. */
  airwayVowels(): { name: string; q1: number; q2: number }[] {
    return ["i", "ɑ", "u"].map((name, i) => {
      const { outs } = this.withInputs([], [2], (_, [o]) => this.exports.airway_vowel(i, o));
      return { name, q1: outs[0][0], q2: outs[0][1] };
    });
  }

  /** The blown-instrument voice the AudioWorklet runs, stepped here (tests, offline rendering). */
  createWindVoice(fs: number, temperature = 20): WindVoice {
    return new WindVoice(this.exports, fs, temperature);
  }

  /** A stepper of the same voice the AudioWorklet runs, for animations on the main thread. */
  createStepper(p: SdofParams, fs: number): SdofStepper {
    return new SdofStepper(this.exports, p, fs);
  }

  /** Free displacement from x(0) = x0, x'(0) = v0, sampled at `fs` (simulated by osc::Sdof). */
  sdofFreeResponse(p: SdofParams, x0: number, v0: number, fs: number, n: number): Float64Array {
    const [out] = this.withBuffers(n, 1, null, ([o]) =>
      this.exports.sdof_free_response(p.m, p.k, p.r, x0, v0, fs, n, o),
    );
    return out;
  }

  /** Steady-state x/F over angular frequencies: magnitude and phase (F&R Eqs. 1.60, 1.65). */
  sdofReceptance(p: SdofParams, omega: Float64Array): { mag: Float64Array; phase: Float64Array } {
    const n = omega.length;
    const [, mag, phase] = this.withBuffers(n, 3, [omega], ([w, mg, ph]) =>
      this.exports.sdof_receptance(p.m, p.k, p.r, w, n, mg, ph),
    );
    return { mag, phase };
  }

  /** Mechanical impedance Z = R + j(omega m - K/omega) over angular frequencies (F&R Eq. 1.62). */
  sdofImpedance(p: SdofParams, omega: Float64Array): { re: Float64Array; im: Float64Array } {
    const n = omega.length;
    const [, re, im] = this.withBuffers(n, 3, [omega], ([w, a, b]) =>
      this.exports.sdof_impedance(p.m, p.k, p.r, w, n, a, b),
    );
    return { re, im };
  }
}

/** Compile the module once; pass the same bytes to the AudioWorklet. */
export async function loadEngine(bytes: ArrayBuffer | Uint8Array): Promise<Engine> {
  return new Engine(await WebAssembly.compile(bytes as BufferSource));
}

/**
 * One osc::Sdof voice stepped on the main thread. Animations use it in slow motion: the
 * same Q and drive ratio f/f0 as the sound, with every frequency divided by a factor.
 */
export class SdofStepper {
  private readonly ptr: number;
  private buf: number;
  private capacity = 256;

  constructor(private readonly e: Exports, p: SdofParams, readonly fs: number) {
    this.ptr = e.sdof_new(p.m, p.k, p.r, fs);
    this.buf = e.hm_alloc_f32(this.capacity);
  }

  setParams(p: SdofParams) {
    this.e.sdof_set_params(this.ptr, p.m, p.k, p.r);
  }

  setState(x: number, v: number) {
    this.e.sdof_set_state(this.ptr, x, v);
  }

  /** Add a force impulse j (N s). */
  strike(j: number) {
    this.e.sdof_strike(this.ptr, j);
  }

  setDrive(on: boolean, amplitude: number, frequency: number) {
    this.e.sdof_set_drive(this.ptr, on ? 1 : 0, amplitude, frequency);
  }

  /** Advance n samples. */
  advance(n: number) {
    while (n > 0) {
      const k = Math.min(n, this.capacity);
      this.e.sdof_process(this.ptr, this.buf, k, 0, 1);
      n -= k;
    }
  }

  get x(): number {
    return this.e.sdof_x(this.ptr);
  }

  get v(): number {
    return this.e.sdof_v(this.ptr);
  }

  /** The force in the last step (zero without a drive). */
  get force(): number {
    return this.e.sdof_force(this.ptr);
  }

  free() {
    this.e.hm_free_f32(this.buf, this.capacity);
    this.e.sdof_free(this.ptr);
  }
}

/** A bore with one cylinder of variable length; see Engine.tunableBore. Call free() when done. */
export class TunableBore {
  private readonly e: Exports;
  private readonly ptr: number;
  readonly fMax: number;

  constructor(e: Exports, ptr: number, fMax: number) {
    this.e = e;
    this.ptr = ptr;
    this.fMax = fMax;
  }

  /** Modal fit with the variable cylinder `length` metres long. */
  fit(length: number, fLo: number, fMax = this.fMax, maxModes = 32): ModalFit {
    const e = this.e;
    const size = 1 + 6 * maxModes;
    const out = e.hm_alloc_f64(size);
    try {
      const n = e.tunable_fit(this.ptr, length, fLo, Math.min(fMax, this.fMax), maxModes, out);
      return new ModalFit(new Float64Array(e.memory.buffer, out, 1 + 6 * n).slice());
    } finally {
      e.hm_free_f64(out, size);
    }
  }

  free() {
    this.e.tunable_free(this.ptr);
  }
}

/** Traces of one processed block. */
export interface WindBlock {
  radiated: Float32Array;
  opening: Float32Array;
  p: Float32Array;
  u: Float32Array;
  /** Mouth pressure behind the valve (Pa). */
  mouth: Float32Array;
}

/** One instrument::WindInstrument voice stepped on the main thread. Call free() when done. */
export class WindVoice {
  private readonly e: Exports;
  private readonly ptr: number;
  private capacity = 0;
  private bufs: number[] = [];
  readonly fs: number;

  constructor(e: Exports, fs: number, temperature: number) {
    this.e = e;
    this.fs = fs;
    this.ptr = e.wind_new(fs, temperature);
  }

  setModes(fit: ModalFit) {
    const e = this.e;
    const n = Math.max(1, fit.flat.length);
    const buf = e.hm_alloc_f64(n);
    new Float64Array(e.memory.buffer, buf, fit.flat.length).set(fit.flat);
    e.wind_set_modes(this.ptr, buf, fit.count);
    e.hm_free_f64(buf, n);
  }

  /** The player's vocal tract as modes of its impedance at the lips; null for an ideal reservoir. */
  setTract(fit: ModalFit | null) {
    const e = this.e;
    const flat = fit?.flat ?? new Float64Array([0]);
    const buf = e.hm_alloc_f64(flat.length);
    new Float64Array(e.memory.buffer, buf, flat.length).set(flat);
    e.wind_set_tract(this.ptr, buf, fit ? fit.count : 0);
    e.hm_free_f64(buf, flat.length);
  }

  setValve(v: ValveParams) {
    this.e.wind_set_valve(this.ptr, VALVE_CODE[v.kind], v.frequency, v.q, v.mu, v.width, v.restOpening, v.sweptArea);
  }

  /** Mouth pressure target (Pa), with rise and fall times (s). */
  setBreath(pressure: number, rise = 0.02, fall = 0.05) {
    this.e.wind_set_breath(this.ptr, pressure, rise, fall);
  }

  /** Relative turbulence noise on the flow (0.01 is breathy). */
  setNoise(level: number) {
    this.e.wind_set_noise(this.ptr, level);
  }

  /** Run n samples: radiated pressure at 1 m (Pa) times `gain`, valve opening (m), mouthpiece pressure (Pa), flow (m^3/s). */
  process(n: number, gain = 1): WindBlock {
    const e = this.e;
    if (n > this.capacity) {
      this.bufs.forEach((b) => e.hm_free_f32(b, this.capacity));
      this.capacity = n;
      this.bufs = [0, 1, 2, 3, 4].map(() => e.hm_alloc_f32(n));
    }
    const [r, o, p, u, m] = this.bufs;
    e.wind_process(this.ptr, n, gain, r, o, p, u, m);
    const read = (b: number) => new Float32Array(e.memory.buffer, b, n).slice();
    return { radiated: read(r), opening: read(o), p: read(p), u: read(u), mouth: read(m) };
  }

  /** Pressure in the player's mouth now (Pa). */
  get mouthPressure(): number {
    return this.e.wind_mouth_pressure(this.ptr);
  }

  free() {
    this.bufs.forEach((b) => this.e.hm_free_f32(b, this.capacity));
    this.e.wind_free(this.ptr);
  }
}
