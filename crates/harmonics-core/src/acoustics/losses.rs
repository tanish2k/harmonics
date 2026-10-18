//! Plane-wave propagation in a tube with visco-thermal wall losses (F&R section 8.2).
//!
//! A wave e^{-Gamma x} has Gamma = alpha + j omega / v. The characteristic impedance
//! is Zc = (rho c / S) z with a complex factor z.
//!
//! `Losses::Keefe` uses the large-r_v expansions of Keefe (1984), J. Acoust. Soc. Am.
//! 75, 58-62, valid for r_v > ~2 (any bore wider than ~1 mm above ~20 Hz):
//!
//! ```text
//! z     = 1 + 0.369/rv - j (0.369/rv + 1.149/rv^2 + 0.303/rv^3)
//! Gamma = (omega/c) [1.045/rv + 1.080/rv^2 + 0.750/rv^3 + j (1 + 1.045/rv)]
//! ```
//!
//! To first order these are the book's Eqs. 8.14 and 8.15:
//! 1.045 = (1 + (gamma - 1)/nu) / sqrt(2), so alpha = (omega/c) 1.045 / rv and
//! v = c / (1 + 1.045 / rv). Likewise 0.369 = (1 - (gamma - 1)/nu) / sqrt(2). We compute these
//! two first-order coefficients from the air (so they follow temperature and humidity) and keep
//! Keefe's higher-order constants, which were fitted at 26.85 C.

use super::air::Air;
use crate::complex::C64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Losses {
    /// No wall losses: Gamma = j omega / c, z = 1.
    None,
    /// Keefe (1984) boundary-layer losses.
    #[default]
    Keefe,
}

/// Propagation constant Gamma (1/m) and impedance factor z at angular frequency omega
/// in a tube of radius r.
pub fn propagation(air: &Air, losses: Losses, omega: f64, radius: f64) -> (C64, C64) {
    let k = omega / air.c;
    match losses {
        Losses::None => (C64::new(0.0, k), C64::new(1.0, 0.0)),
        Losses::Keefe => {
            let rv = air.r_v(omega, radius);
            let (i1, i2, i3) = (1.0 / rv, 1.0 / (rv * rv), 1.0 / (rv * rv * rv));
            let thermal = (air.gamma - 1.0) / air.nu;
            let a1 = (1.0 - thermal) / std::f64::consts::SQRT_2; // 0.369 at 26.85 C
            let b1 = (1.0 + thermal) / std::f64::consts::SQRT_2; // 1.045 at 26.85 C
            let z = C64::new(1.0 + a1 * i1, -(a1 * i1 + 1.149 * i2 + 0.303 * i3));
            let gamma = C64::new(b1 * i1 + 1.080 * i2 + 0.750 * i3, 1.0 + b1 * i1) * k;
            (gamma, z)
        }
    }
}
