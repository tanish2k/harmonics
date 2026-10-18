//! Radiation impedance at the open end of a pipe (F&R sections 8.3-8.4, 7.6).

use super::air::Air;
use crate::complex::C64;
use crate::special::{bessel_j1, struve_h1};
use std::f64::consts::PI;

/// The end condition of a bore.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Radiation {
    /// Rigidly stopped: Z_L = infinity (F&R Eq. 8.24).
    Closed,
    /// Ideally open: Z_L = 0 (F&R Eq. 8.25). Not physical, but the book's reference case.
    Open,
    /// Open end of a thin-walled pipe without a flange (Levine & Schwinger 1948), from the
    /// rational fit of Silva et al., J. Sound Vib. 322 (2009) 255-263. End correction
    /// 0.6133 a at low frequency (F&R Eq. 8.33, Fig. 8.9).
    #[default]
    Unflanged,
    /// Pipe end in an infinite flange: the exact baffled piston,
    /// Z = (rho c / S) [1 - J1(2ka)/(ka) + j H1(2ka)/(ka)] (F&R Eqs. 8.28-8.32, Fig. 8.7).
    Flanged,
    /// The duct goes on without an end, so no wave comes back: Z_L = rho c / S (an anechoic
    /// termination). Used for long, lossy airways such as the bronchi below the trachea.
    Matched,
}

/// The load seen by the bore at its open end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Load {
    Infinite,
    Impedance(C64),
}

/// Coefficients (a1, a2, a3, b1, b2, b3, b4, beta, eta) of the Silva et al. (2009) fit.
const SILVA_UNFLANGED: [f64; 9] = [0.8, 0.266, 0.0263, 0.0599, 0.238, -0.0153, 0.0015, 0.5, 0.6133];

impl Radiation {
    /// The load at angular frequency omega for an end of radius a.
    pub fn load(self, air: &Air, omega: f64, radius: f64) -> Load {
        let zc = air.rho_c() / (PI * radius * radius);
        let ka = omega / air.c * radius;
        match self {
            Radiation::Closed => Load::Infinite,
            Radiation::Open => Load::Impedance(C64::default()),
            Radiation::Matched => Load::Impedance(C64::new(zc, 0.0)),
            Radiation::Unflanged => {
                // |R| and the end correction l/a as rational functions of ka; then
                // Z = Zc j tan(ka l/a + (j/2) ln|R|), from R = -|R| e^{-2jkl}.
                let [a1, a2, a3, b1, b2, b3, b4, beta, eta] = SILVA_UNFLANGED;
                let x2 = ka * ka;
                let r_mod = (1.0 + a1 * x2) / (1.0 + (beta + a1) * x2 + a2 * x2 * x2 + a3 * x2 * x2 * x2);
                let l = eta * (1.0 + b1 * x2) / (1.0 + b2 * x2 + b3 * x2 * x2 + b4 * x2 * x2 * x2);
                let arg = C64::new(ka * l, 0.5 * r_mod.ln());
                Load::Impedance(C64::J * arg.tan() * zc)
            }
            Radiation::Flanged => {
                if ka < 1e-8 {
                    return Load::Impedance(C64::new(0.5 * ka * ka, 8.0 * ka / (3.0 * PI)) * zc);
                }
                let x = 2.0 * ka;
                Load::Impedance(C64::new(1.0 - bessel_j1(x) / ka, struve_h1(x) / ka) * zc)
            }
        }
    }
}
