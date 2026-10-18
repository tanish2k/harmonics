// The sound field inside a duct while the instrument plays (F&R ch. 6-8). In a steady note
// every quantity is periodic, so it is a sum of harmonics of the playing frequency f. For
// each harmonic the duct is linear: knowing the flow U_k entering it, the transfer matrices
// give the pressure and the flow at every point (Bore::field_at in the engine). Summing the
// harmonics rebuilds p(s, t) and U(s, t) exactly (for the linear duct), from one cycle of the
// real simulated flow.

import type { BoreOptions, Engine, FieldPoint } from "@harmonics/engine";

/** x(phase) = mean + sum_k Re[(re_k + j im_k) e^{j 2 pi k phase}], k = 1..K. */
export interface Harmonics {
  mean: number;
  re: Float64Array;
  im: Float64Array;
}

/** Harmonics of one period sampled at N equal steps. */
export function cycleHarmonics(cycle: ArrayLike<number>, K: number): Harmonics {
  const N = cycle.length;
  let mean = 0;
  for (let n = 0; n < N; n++) mean += cycle[n];
  mean /= N;
  const re = new Float64Array(K), im = new Float64Array(K);
  for (let k = 1; k <= K; k++) {
    let a = 0, b = 0;
    for (let n = 0; n < N; n++) {
      const w = (2 * Math.PI * k * n) / N;
      a += cycle[n] * Math.cos(w);
      b -= cycle[n] * Math.sin(w);
    }
    re[k - 1] = (2 * a) / N;
    im[k - 1] = (2 * b) / N;
  }
  return { mean, re, im };
}

/** The field of a duct at the harmonics of f0, at fixed positions, for a unit input flow. */
export class DuctField {
  readonly f0: number;
  readonly K: number;
  /** Positions (cm from the input). */
  readonly xs: number[];
  /** fields[k][i]: harmonic k + 1 at position i. */
  readonly fields: FieldPoint[][];

  constructor(engine: Engine, profile: Float64Array, o: BoreOptions, f0: number, K: number, xsCm: number[]) {
    this.f0 = f0;
    this.K = K;
    this.xs = xsCm;
    const freqs = Array.from({ length: K }, (_, k) => (k + 1) * f0);
    this.fields = engine.boreFieldAt(profile, o, freqs, xsCm.map((x) => x / 100));
  }

  /**
   * Pressure (Pa) and flow (m^3/s) at position i and cycle phase (0..1), for the input flow
   * harmonics `uIn` (only the oscillating part; the steady flow is added by the caller).
   * `sign` = -1 when the duct's input flow is opposite to `uIn` (the vocal tract).
   */
  at(i: number, uIn: Harmonics, phase: number, sign = 1): { p: number; u: number } {
    let p = 0, u = 0;
    for (let k = 0; k < this.K; k++) {
      const f = this.fields[k][i];
      const w = 2 * Math.PI * (k + 1) * phase;
      const c = Math.cos(w), s = Math.sin(w);
      // (U_k)(F) e^{jw}: real part.
      const ur = uIn.re[k] * sign, ui = uIn.im[k] * sign;
      const pr = ur * f.pRe - ui * f.pIm, pi = ur * f.pIm + ui * f.pRe;
      const qr = ur * f.uRe - ui * f.uIm, qi = ur * f.uIm + ui * f.uRe;
      p += pr * c - pi * s;
      u += qr * c - qi * s;
    }
    return { p, u };
  }

  /** Flow harmonics leaving the far end (the last position), for input flow `uIn`. */
  outFlow(uIn: Harmonics): Harmonics {
    const last = this.xs.length - 1;
    const re = new Float64Array(this.K), im = new Float64Array(this.K);
    for (let k = 0; k < this.K; k++) {
      const f = this.fields[k][last];
      re[k] = uIn.re[k] * f.uRe - uIn.im[k] * f.uIm;
      im[k] = uIn.re[k] * f.uIm + uIn.im[k] * f.uRe;
    }
    return { mean: uIn.mean, re, im };
  }
}

/**
 * Radiated pressure at 1 m on the axis for each harmonic of the flow out of the bell: a small
 * source (monopole) of volume velocity U gives p = j omega rho U / (4 pi r) (F&R ch. 7).
 * Returns amplitude and phase per harmonic.
 */
export function radiated(uOut: Harmonics, f0: number, rho = 1.204): { amp: Float32Array; phase: Float32Array } {
  const K = uOut.re.length;
  const amp = new Float32Array(K), phase = new Float32Array(K);
  for (let k = 0; k < K; k++) {
    const w = 2 * Math.PI * (k + 1) * f0;
    // j w rho U / (4 pi): rotate U by +90 degrees.
    const re = (-uOut.im[k] * w * rho) / (4 * Math.PI), im = (uOut.re[k] * w * rho) / (4 * Math.PI);
    amp[k] = Math.hypot(re, im);
    phase[k] = Math.atan2(im, re);
  }
  return { amp, phase };
}
