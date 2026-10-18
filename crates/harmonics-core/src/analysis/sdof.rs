//! Closed forms for the mass-spring-damper (F&R sections 1.5 and 1.7).

use crate::complex::C64;
use crate::osc::sdof::SdofParams;

/// Free displacement at time `t` from `x(0) = x0`, `x'(0) = v0`.
///
/// - underdamped: F&R Eq. 1.38, `x = e^{-at} (x0 cos(wd t) + (v0 + a x0)/wd sin(wd t))`;
/// - critical: Eq. 1.40 generalised to `v0 != 0`, `x = e^{-at} (x0 + (v0 + a x0) t)`;
/// - overdamped: the same form with `cosh`, `sinh` and `b = sqrt(a^2 - w0^2)`.
pub fn free_displacement(p: &SdofParams, x0: f64, v0: f64, t: f64) -> f64 {
    let a = p.alpha();
    let q = a * a - p.omega0().powi(2);
    if q.abs() <= 1e-12 * p.omega0().powi(2) {
        (-a * t).exp() * (x0 + (v0 + a * x0) * t)
    } else if q < 0.0 {
        let wd = (-q).sqrt();
        (-a * t).exp() * (x0 * (wd * t).cos() + (v0 + a * x0) / wd * (wd * t).sin())
    } else {
        // Combine the exponentials first: e^{-at} cosh(bt) overflows to 0 * inf for large t.
        let b = q.sqrt();
        let ep = ((b - a) * t).exp();
        let em = (-(b + a) * t).exp();
        x0 * (ep + em) / 2.0 + (v0 + a * x0) * (ep - em) / (2.0 * b)
    }
}

/// Mechanical impedance `Z = F/v = R + j(omega m - K/omega)` (F&R Eq. 1.62).
pub fn impedance(p: &SdofParams, omega: f64) -> C64 {
    C64::new(p.r, omega * p.m - p.k / omega)
}

/// Mobility (mechanical admittance) `Y = v/F = 1/Z` (F&R p. 17).
pub fn mobility(p: &SdofParams, omega: f64) -> C64 {
    impedance(p, omega).recip()
}

/// Displacement per unit force in the steady state,
/// `x/F = 1 / (K - m omega^2 + j omega R)` (F&R Eq. 1.60 divided by `F`).
///
/// Its argument is the phase of displacement relative to force. It runs from
/// 0 (stiffness controlled) through `-pi/2` at resonance to `-pi` (mass
/// controlled), which is Fig. 1.12(b). `C64::arg` is `atan2`, so this is the
/// full-range form of F&R Eq. 1.65.
pub fn receptance(p: &SdofParams, omega: f64) -> C64 {
    C64::new(p.k - p.m * omega * omega, omega * p.r).recip()
}

/// Steady-state amplitude relative to the static displacement `F/K`:
/// `|x| / x_s` (Fig. 1.12a). At `omega = omega0` it equals `Q` (Eq. 1.64).
pub fn amplitude_ratio(p: &SdofParams, omega: f64) -> f64 {
    receptance(p, omega).abs() * p.k
}
