//! Properties of air as functions of temperature.
//!
//! Formulas of Benade (1968) and Keefe (1984), with dT = T - 26.85 C (300 K). They give
//! the book's boundary-layer numbers: r_v = a sqrt(omega rho / eta) = 632.8 a sqrt(f)
//! (1 - 0.0029 dT) (F&R Eq. 8.12).

/// Air at one temperature, SI units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    pub temperature_c: f64,
    /// Density rho (kg/m^3).
    pub rho: f64,
    /// Speed of sound c (m/s).
    pub c: f64,
    /// Shear viscosity eta (kg/(m s)).
    pub eta: f64,
    /// Ratio of specific heats gamma.
    pub gamma: f64,
    /// Square root of the Prandtl number, nu = r_t / r_v.
    pub nu: f64,
}

impl Air {
    pub fn at(temperature_c: f64) -> Self {
        let dt = temperature_c - 26.85;
        Self {
            temperature_c,
            rho: 1.1769 * (1.0 - 0.00335 * dt),
            c: 347.23 * (1.0 + 0.00166 * dt),
            eta: 1.846e-5 * (1.0 + 0.0025 * dt),
            gamma: 1.4017 * (1.0 - 0.00002 * dt),
            nu: 0.8410 * (1.0 - 0.0002 * dt),
        }
    }

    /// rho c, the characteristic impedance of free air (Pa s/m).
    pub fn rho_c(&self) -> f64 {
        self.rho * self.c
    }

    /// Viscous boundary-layer parameter r_v = a sqrt(omega rho / eta) (F&R Eq. 8.10).
    pub fn r_v(&self, omega: f64, radius: f64) -> f64 {
        radius * (omega * self.rho / self.eta).sqrt()
    }
}

impl Default for Air {
    /// 20 C, a room.
    fn default() -> Self {
        Self::at(20.0)
    }
}
