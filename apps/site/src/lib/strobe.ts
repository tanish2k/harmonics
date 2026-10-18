// A stroboscope for the player and the instrument: it keeps one real vibration cycle from the
// latest trace and replays it slowly. A real stroboscope does the same with a flash a little
// slower than the lips: each flash shows the next phase of a later cycle. Everything in the 3D
// scene (lips, air, sound waves) runs on the same slowed clock.

import type { WindTrace } from "./wind-audio";

export interface StrobeSample {
  /** Valve opening (m). */
  opening: number;
  /** Flow through the valve (m^3/s). */
  u: number;
  /** Mouthpiece pressure (Pa). */
  p: number;
  /** Mouth pressure behind the valve (Pa). */
  mouth: number;
  /** Phase of the shown cycle, 0..1 (0 when there is no oscillation). */
  phase: number;
  /** True when an oscillation is shown. */
  sounding: boolean;
}

export interface Cycle {
  opening: Float32Array;
  u: Float32Array;
  p: Float32Array;
  mouth: Float32Array;
}

export const CYCLE_POINTS = 256;

export class Strobe {
  /** How many times slower than real time the scene runs. */
  slowdown = 400;
  frequency: number | null = null;
  /** The replayed cycle, or null when nothing oscillates. */
  cycle: Cycle | null = null;
  /** Phase of the replayed cycle (0..1). */
  phase = 0;
  private latest = { opening: 0, u: 0, p: 0, mouth: 0 };
  /** Largest flow and opening seen recently, for scaling displays. */
  uMax = 1e-5;
  openingMax = 5e-4;

  /** Take the last whole cycle of the trace, starting where the opening rises through its mean. */
  update(t: WindTrace, frequency: number | null) {
    const n = t.opening.length;
    const tail = 256;
    const mean = (a: Float32Array, from: number) => {
      let s = 0;
      for (let i = from; i < a.length; i++) s += a[i];
      return s / (a.length - from);
    };
    this.latest = { opening: mean(t.opening, n - tail), u: mean(t.u, n - tail), p: mean(t.p, n - tail), mouth: mean(t.mouth, n - tail) };
    let uPeak = 0, oPeak = 0;
    for (let i = n - 2048; i < n; i++) {
      uPeak = Math.max(uPeak, Math.abs(t.u[i]));
      oPeak = Math.max(oPeak, t.opening[i]);
    }
    // Fast attack, slow release, so the scale does not jump between cycles.
    this.uMax = Math.max(uPeak, this.uMax * 0.97, 1e-6);
    this.openingMax = Math.max(oPeak, this.openingMax * 0.97, 1e-4);

    this.frequency = frequency;
    if (!frequency) {
      this.cycle = null;
      return;
    }
    const period = t.fs / frequency;
    const m = mean(t.opening, Math.max(0, Math.floor(n - 2 * period)));
    // Latest rising crossing with one whole period after it.
    let start = -1;
    for (let i = Math.floor(n - period) - 1; i > period; i--) {
      if (t.opening[i - 1] < m && t.opening[i] >= m) {
        start = i - 1 + (m - t.opening[i - 1]) / (t.opening[i] - t.opening[i - 1]);
        break;
      }
    }
    if (start < 0) {
      this.cycle = null;
      return;
    }
    const pick = (a: Float32Array) =>
      Float32Array.from({ length: CYCLE_POINTS }, (_, k) => {
        const x = start + (k / CYCLE_POINTS) * period;
        const i = Math.floor(x), f = x - i;
        return a[i] + (a[Math.min(n - 1, i + 1)] - a[i]) * f;
      });
    this.cycle = { opening: pick(t.opening), u: pick(t.u), p: pick(t.p), mouth: pick(t.mouth) };
  }

  /** Advance the slowed clock by `dt` seconds of screen time. */
  advance(dt: number) {
    if (this.frequency) this.phase = (this.phase + (dt * this.frequency) / this.slowdown) % 1;
  }

  /** The valve now: the slow replay, or the steady state. */
  sample(): StrobeSample {
    const c = this.cycle;
    if (!c) return { ...this.latest, phase: 0, sounding: false };
    const x = this.phase * CYCLE_POINTS;
    const i = Math.floor(x), f = x - i, j = (i + 1) % CYCLE_POINTS;
    const lerp = (a: Float32Array) => a[i] + (a[j] - a[i]) * f;
    return { opening: lerp(c.opening), u: lerp(c.u), p: lerp(c.p), mouth: lerp(c.mouth), phase: this.phase, sounding: true };
  }
}
