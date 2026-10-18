// Parameter algebra for the mass-spring-damper (F&R ch. 1). These are unit
// conversions for the user interface, not a model; the model is osc::Sdof in Rust.

export interface SdofParams {
  /** Mass m in kg. */
  m: number;
  /** Spring constant K in N/m. */
  k: number;
  /** Mechanical resistance R in N s/m. */
  r: number;
}

export type Damping = "under" | "critical" | "over";

/** K = m omega0^2, R = m omega0 / Q (from F&R Eq. 1.42). */
export function fromF0Q(f0: number, q: number, m: number): SdofParams {
  const w0 = 2 * Math.PI * f0;
  return { m, k: m * w0 * w0, r: (m * w0) / q };
}

export function describe(p: SdofParams) {
  const omega0 = Math.sqrt(p.k / p.m); // Eq. 1.2
  const alpha = p.r / (2 * p.m); // Eq. 1.32
  const q = omega0 / (2 * alpha); // Eq. 1.42
  const d = omega0 * omega0 - alpha * alpha;
  const damping: Damping = Math.abs(alpha - omega0) <= 1e-9 * omega0 ? "critical" : alpha < omega0 ? "under" : "over";
  return {
    omega0,
    f0: omega0 / (2 * Math.PI),
    alpha,
    q,
    tau: 1 / alpha, // Eq. 1.39
    omegaD: d > 0 ? Math.sqrt(d) : null, // Eq. 1.34
    damping,
  };
}
