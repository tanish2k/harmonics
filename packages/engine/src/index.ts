// Typed main-thread wrapper of the harmonics-wasm C ABI (crates/harmonics-wasm).
// All physics runs in Rust; this file only moves numbers in and out of linear memory.
// The AudioWorklet uses the same exports from apps/site/public/worklets/.

export * from "./params";
import type { SdofParams } from "./params";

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
