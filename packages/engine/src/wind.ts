// Parameters of blown instruments (F&R ch. 13-15): the valve (lips or a reed) and the modal
// bore. The defaults mirror instrument::Valve::lips and ::reed in harmonics-core.

export type ValveKind = "lips" | "reed";

export interface ValveParams {
  kind: ValveKind;
  /** Mechanical resonance in Hz. For lips the player sets it with muscle tension. */
  frequency: number;
  q: number;
  /** Mass per unit area in kg/m^2. */
  mu: number;
  /** Width of the slit in m. */
  width: number;
  /** Opening at rest in m. */
  restOpening: number;
  /** Area the valve sweeps per metre of opening (m^2): the swept flow (Adachi and Sato 1996). */
  sweptArea: number;
}

export const VALVE_CODE: Record<ValveKind, number> = { lips: 0, reed: 1 };

/** Brass-player lips: a one-mass outward-striking valve. */
export function lips(frequency: number): ValveParams {
  return { kind: "lips", frequency, q: 10, mu: 6, width: 0.01, restOpening: 0.0002, sweptArea: 0 };
}

/** A clarinet reed: inward striking, closes at about 3.5 kPa. */
export function reed(): ValveParams {
  return { kind: "reed", frequency: 2500, q: 1, mu: 0.035, width: 0.012, restOpening: 0.0004, sweptArea: 0 };
}

export interface BoreMode {
  /** Angular frequency of the pole in rad/s. */
  omega: number;
  q: number;
  /** Input-impedance coefficients. */
  a: number;
  b: number;
  /** Output-flow coefficients. */
  c: number;
  d: number;
}

/** A bore as a sum of resonances (acoustics::ModalBore), kept in its flat ABI form. */
export class ModalFit {
  /** [z_inf, then omega, q, a, b, c, d per mode]. */
  readonly flat: Float64Array;

  constructor(flat: Float64Array) {
    this.flat = flat;
  }

  get zInf(): number {
    return this.flat[0];
  }

  get count(): number {
    return (this.flat.length - 1) / 6;
  }

  mode(i: number): BoreMode {
    const o = 1 + 6 * i;
    const f = this.flat;
    return { omega: f[o], q: f[o + 1], a: f[o + 2], b: f[o + 3], c: f[o + 4], d: f[o + 5] };
  }

  /** Resonance frequencies in Hz. */
  get frequencies(): number[] {
    return Array.from({ length: this.count }, (_, i) => this.flat[1 + 6 * i] / (2 * Math.PI));
  }
}

export interface Threshold {
  /** Lowest mouth pressure that starts the oscillation, in Pa. */
  pressure: number;
  /** Frequency the oscillation starts at, in Hz. */
  frequency: number;
}

export interface Pitch {
  frequency: number;
  /** 1 for an exactly periodic signal, near 0 for noise. */
  clarity: number;
}
