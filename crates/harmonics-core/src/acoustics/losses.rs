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
    /// The human airway: Keefe's losses (attenuation scaled by `TISSUE_LOSS_FACTOR`) plus soft,
    /// yielding walls. Each square metre of wall is a mass on a spring with damping, per unit
    /// area z_w = r_w + j omega m_w + k_w / (j omega) (Ishizaka, French & Flanagan 1975). The
    /// wall adds a shunt admittance 2 pi r / z_w per metre of duct.
    Tissue,
}

/// Wall mass per unit area (kg/m^2). From Hanna et al. (2016), JASA 139, 2924, Table III:
/// wall inertance L_t = 1.4e3 kg/m^4 over the wall area 2 pi r l (r = 10 mm, l = 0.17 m)
/// gives 15 kg/m^2, Ishizaka et al.'s value for tense cheeks.
pub const WALL_MASS: f64 = 15.0;
/// Wall stiffness per unit area (Pa/m), from Hanna et al.'s wall compliance C_t = 2.9e-8 m^3/Pa
/// over the same area. With `WALL_MASS` it puts the wall resonance at 25 Hz, the lowest
/// impedance minimum they measured.
pub const WALL_STIFFNESS: f64 = 3.7e5;
/// Wall damping per unit area (Pa s/m). Fitted to the height of the 210 Hz impedance peak that
/// Hanna et al. (2016) measured with the glottis closed (3.9 MPa s/m^3; see tests/airway.rs).
/// It is much larger than Ishizaka et al.'s 1000-1600 for a single wall patch: the measured
/// airway (cheeks, tongue, lips) is far more damped than that.
pub const WALL_RESISTANCE: f64 = 24000.0;
/// Factor on the visco-thermal attenuation: the airway's wet, uneven walls lose more than a
/// smooth rigid tube. Hanna et al. (2018) use 5; with it the 940-3105 Hz peak heights of their
/// 2016 measurement come out at 9.6, 5.4 and 9.7 MPa s/m^3 (measured 8.3, 12 and 11).
pub const TISSUE_LOSS_FACTOR: f64 = 5.0;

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
        Losses::Tissue => {
            let (g, z) = propagation(air, Losses::Keefe, omega, radius);
            let g = C64::new(g.re * TISSUE_LOSS_FACTOR, g.im);
            let s = std::f64::consts::PI * radius * radius;
            let zc = z * (air.rho_c() / s);
            // Series impedance and shunt admittance per metre, then the wall in parallel.
            let series = g * zc;
            let wall = C64::new(WALL_RESISTANCE, omega * WALL_MASS - WALL_STIFFNESS / omega);
            let shunt = g / zc + wall.recip() * (2.0 * std::f64::consts::PI * radius);
            let gamma = (series * shunt).sqrt();
            let zc_new = (series / shunt).sqrt();
            (gamma, zc_new * (s / air.rho_c()))
        }
    }
}
