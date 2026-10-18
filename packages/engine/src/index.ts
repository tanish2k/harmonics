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
    modes: number, nModes: number, temp: number,
    kind: number, f: number, q: number, mu: number, width: number, rest: number,
    fLo: number, fHi: number, pMax: number, out: number,
  ): number;
  pitch_nsdf(x: number, n: number, fs: number, fLo: number, fHi: number, out: number): number;
  wind_new(fs: number, temp: number): number;
  wind_free(w: number): void;
  wind_set_modes(w: number, modes: number, nModes: number): void;
  wind_set_valve(w: number, kind: number, f: number, q: number, mu: number, width: number, rest: number): void;
  wind_set_breath(w: number, pressure: number, rise: number, fall: number): void;
  wind_set_noise(w: number, level: number): void;
  wind_process(w: number, n: number, gain: number, radiated: number, opening: number, p: number, u: number): void;
  wind_mouth_pressure(w: number): number;
}

export type Radiation = "closed" | "open" | "unflanged" | "flanged";
export type ShapeKind = "cylinder" | "cone" | "exponential" | "bessel";

/** Acoustic conditions of a bore computation (F&R ch. 8). */
export interface BoreOptions {
  temperature: number;
  radiation: Radiation;
  wallLosses: boolean;
}

const RADIATION_CODE: Record<Radiation, number> = { closed: 0, open: 1, unflanged: 2, flanged: 3 };
const SHAPE_CODE: Record<ShapeKind, number> = { cylinder: 0, cone: 1, exponential: 2, bessel: 3 };

export interface Peak {
  frequency: number;
  height: number;
  q: number;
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
      this.exports.bore_impedance(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], +o.wallLosses, f, n, re, im),
    );
    return { re: outs[0], im: outs[1] };
  }

  /** Peaks of |Z_in| (or of the admittance |1/Z_in|) with their Q. */
  borePeaks(profile: Float64Array, o: BoreOptions, fLo: number, fHi: number, admittance = false, max = 24): Peak[] {
    const { result, outs } = this.withInputs([profile], [3 * max], ([pts], [out]) =>
      this.exports.bore_peaks(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], +o.wallLosses, +admittance, fLo, fHi, max, out),
    );
    return Array.from({ length: result }, (_, i) => ({ frequency: outs[0][3 * i], height: outs[0][3 * i + 1], q: outs[0][3 * i + 2] }));
  }

  /** Pressure and flow along the bore for unit input flow at `freq` (standing waves). */
  boreField(profile: Float64Array, o: BoreOptions, freq: number, maxRows = 200): FieldRow[] {
    const { result, outs } = this.withInputs([profile], [5 * maxRows], ([pts], [out]) =>
      this.exports.bore_field(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], +o.wallLosses, freq, maxRows, out),
    );
    const v = outs[0];
    return Array.from({ length: result }, (_, i) => ({ x: v[5 * i], pAbs: v[5 * i + 1], pArg: v[5 * i + 2], uAbs: v[5 * i + 3], uArg: v[5 * i + 4] }));
  }

  /** Far-field pressure for a unit flow impulse at the input: the "tap" sound. n is a power of two. */
  boreImpulseResponse(profile: Float64Array, o: BoreOptions, fs: number, n: number): Float64Array {
    const { outs } = this.withInputs([profile], [n], ([pts], [out]) =>
      this.exports.bore_impulse_response(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], +o.wallLosses, fs, n, out),
    );
    return outs[0];
  }

  /** Reflection function r(t) at the input (F&R Eqs. 8.77-8.82). n is a power of two. */
  boreReflection(profile: Float64Array, o: BoreOptions, fs: number, n: number): Float64Array {
    const { outs } = this.withInputs([profile], [n], ([pts], [out]) =>
      this.exports.bore_reflection(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], +o.wallLosses, fs, n, out),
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
      this.exports.bore_modal(pts, profile.length / 2, o.temperature, RADIATION_CODE[o.radiation], +o.wallLosses, fLo, fMax, maxModes, out),
    );
    return new ModalFit(outs[0].slice(0, 1 + 6 * result));
  }

  /**
   * A bore `pre` + a cylinder of variable length + `post` (valve loops, a trombone slide). The
   * fixed parts are computed once; each `fit(length)` is then fast enough to play with.
   */
  tunableBore(pre: Float64Array, radius: number, post: Float64Array, o: BoreOptions, fMax: number): TunableBore {
    const { result } = this.withInputs([pre, post], [], ([a, b]) =>
      this.exports.tunable_new(a, pre.length / 2, radius, b, post.length / 2, o.temperature, RADIATION_CODE[o.radiation], +o.wallLosses, fMax),
    );
    return new TunableBore(this.exports, result, fMax);
  }

  /** Lowest mouth pressure that starts the valve on the modal bore, and the starting frequency (F&R section 13.3). */
  windThreshold(fit: ModalFit, v: ValveParams, temperature: number, fLo: number, fHi: number, pMax = 15000): Threshold | null {
    const { result, outs } = this.withInputs([fit.flat], [2], ([m], [out]) =>
      this.exports.wind_threshold(m, fit.count, temperature, VALVE_CODE[v.kind], v.frequency, v.q, v.mu, v.width, v.restOpening, fLo, fHi, pMax, out),
    );
    return result ? { pressure: outs[0][0], frequency: outs[0][1] } : null;
  }

  /** Pitch of a periodic signal (NSDF), or null for silence and noise. */
  pitch(x: ArrayLike<number>, fs: number, fLo: number, fHi: number): Pitch | null {
    const { result, outs } = this.withInputs([Float64Array.from(x)], [2], ([buf], [out]) =>
      this.exports.pitch_nsdf(buf, x.length, fs, fLo, fHi, out),
    );
    return result ? { frequency: outs[0][0], clarity: outs[0][1] } : null;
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

  setValve(v: ValveParams) {
    this.e.wind_set_valve(this.ptr, VALVE_CODE[v.kind], v.frequency, v.q, v.mu, v.width, v.restOpening);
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
      this.bufs = [0, 1, 2, 3].map(() => e.hm_alloc_f32(n));
    }
    const [r, o, p, u] = this.bufs;
    e.wind_process(this.ptr, n, gain, r, o, p, u);
    const read = (b: number) => new Float32Array(e.memory.buffer, b, n).slice();
    return { radiated: read(r), opening: read(o), p: read(p), u: read(u) };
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
