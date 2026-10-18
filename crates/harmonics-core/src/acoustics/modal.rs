//! Modal model of a bore: the input impedance and the flow transfer as sums of resonances.
//!
//! For real-time playing we need the bore in the time domain. Each impedance peak n is a
//! second-order resonance driven by the input flow U:
//!
//! ```text
//! q_n'' + (w_n/Q_n) q_n' + w_n^2 q_n = U(t)
//! p_in  = z_inf U + sum_n (a_n q_n' + b_n q_n)          (input impedance, F&R Eq. 8.23)
//! U_out =           sum_n (c_n q_n' + d_n q_n)          (flow at the open end)
//! ```
//!
//! Poles (w_n, Q_n) come from the peaks of the exact Z_in; the real coefficients come from a
//! linear least-squares fit to the exact Z_in and U_out/U_in over the playing range. Z_in and
//! U_out/U_in share their poles (both have the denominator T21 Z_L + T22), so one set of
//! resonators serves both. This is the modal approach used in brass synthesis
//! (e.g. Silva et al., Acta Acustica 2014).

use super::air::Air;
use super::bore::Bore;
use super::losses::Losses;
use super::radiation::Radiation;
use crate::analysis::resonance;
use crate::complex::C64;
use crate::linalg::least_squares;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoreMode {
    /// Angular frequency of the pole (rad/s).
    pub omega: f64,
    pub q: f64,
    /// Input-impedance coefficients (Pa s / m^3 times s^-1 and s^-2 units).
    pub a: f64,
    pub b: f64,
    /// Output-flow coefficients.
    pub c: f64,
    pub d: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModalBore {
    pub modes: Vec<BoreMode>,
    /// Instantaneous part of the input impedance (Pa s / m^3), at least 0.
    pub z_inf: f64,
}

/// Resonance response 1 / (w_n^2 - w^2 + j w w_n / Q_n).
fn resonance(omega_n: f64, q: f64, omega: f64) -> C64 {
    C64::new(omega_n * omega_n - omega * omega, omega * omega_n / q).recip()
}

impl ModalBore {
    /// Fit the impedance peaks of `bore` between `f_lo` and `f_max` (at most `max_modes`).
    pub fn fit(bore: &Bore, air: &Air, losses: Losses, radiation: Radiation, f_lo: f64, f_max: f64, max_modes: usize) -> Self {
        let w = 2.0 * PI;
        // Search beyond f_max, so we know where the next (unused) peak is.
        let all: Vec<_> = resonance::peaks(|f| bore.input_impedance(air, losses, radiation, w * f).abs(), f_lo, f_max * 1.4, 3000)
            .into_iter()
            .filter(|p| p.q.is_finite() && p.q > 0.5)
            .collect();
        let peaks: Vec<_> = all.iter().filter(|p| p.frequency <= f_max).take(max_modes).copied().collect();
        if peaks.is_empty() {
            return Self::default();
        }
        // Fit band: up to halfway to the next peak, so the last mode is whole and no unmodelled
        // resonance is inside the band.
        let last = peaks.last().unwrap().frequency;
        let f_top = all.get(peaks.len()).map_or(last * 1.08, |next| 0.5 * (last + next.frequency));
        // From 1 Hz, so the static (DC) flow resistance of the model stays right: a wrong DC
        // value shifts the player's operating point (the static mouthpiece pressure).
        let n_freq = 1600;
        let f_start = 1.0;
        let freqs: Vec<f64> = (0..n_freq).map(|i| f_start + (f_top - f_start) * i as f64 / (n_freq - 1) as f64).collect();
        let z: Vec<C64> = freqs.iter().map(|&f| bore.input_impedance(air, losses, radiation, w * f)).collect();
        let t: Vec<C64> = freqs.iter().map(|&f| bore.flow_transfer(air, losses, radiation, w * f)).collect();
        let poles: Vec<(f64, f64)> = peaks.iter().map(|p| (w * p.frequency, p.q)).collect();

        // Impedance: unknowns [z_inf, a_1, b_1, ...]; output flow: [a_1, b_1, ...] (no constant).
        // `weight_dc`: only for the impedance, whose static value sets the operating point. The
        // radiated sound comes from dU_out/dt, so the flow transfer at DC does not matter.
        let fit = |target: &[C64], with_constant: bool, weight_dc: bool| -> Vec<f64> {
            let n = 2 * poles.len() + usize::from(with_constant);
            let mut a = Vec::with_capacity(2 * n_freq * n);
            let mut y = Vec::with_capacity(2 * n_freq);
            for (k, &f) in freqs.iter().enumerate() {
                let om = w * f;
                // The error is absolute, so the large (playing) peaks dominate; weak peaks above
                // the bell's cutoff are fitted loosely. The lowest frequencies get extra weight:
                // they fix the static flow resistance.
                let wt = if weight_dc && f < 8.0 { 50.0 } else { 1.0 };
                let mut re_row = Vec::with_capacity(n);
                let mut im_row = Vec::with_capacity(n);
                if with_constant {
                    re_row.push(wt);
                    im_row.push(0.0);
                }
                for &(wn, q) in &poles {
                    let h = resonance(wn, q, om) * wt;
                    let jwh = C64::new(0.0, om) * h;
                    re_row.extend([jwh.re, h.re]);
                    im_row.extend([jwh.im, h.im]);
                }
                a.extend(re_row);
                a.extend(im_row);
                y.extend([target[k].re * wt, target[k].im * wt]);
            }
            least_squares(&a, 2 * n_freq, n, &y)
        };
        let mut zc = fit(&z, true, true);
        if zc[0] < 0.0 {
            // A negative instantaneous impedance is not physical: refit without it.
            let mut no_const = fit(&z, false, true);
            no_const.insert(0, 0.0);
            zc = no_const;
        }
        let tc = fit(&t, false, false);
        let modes = poles
            .iter()
            .enumerate()
            .map(|(i, &(omega, q))| BoreMode { omega, q, a: zc[1 + 2 * i], b: zc[2 + 2 * i], c: tc[2 * i], d: tc[2 * i + 1] })
            .collect();
        Self { modes, z_inf: zc[0] }
    }

    /// The model's input impedance at angular frequency omega.
    pub fn impedance(&self, omega: f64) -> C64 {
        self.modes.iter().fold(C64::new(self.z_inf, 0.0), |acc, m| {
            acc + C64::new(m.b, omega * m.a) * resonance(m.omega, m.q, omega)
        })
    }

    /// The model's flow transfer U_out / U_in at angular frequency omega.
    pub fn flow_transfer(&self, omega: f64) -> C64 {
        self.modes.iter().fold(C64::default(), |acc, m| acc + C64::new(m.d, omega * m.c) * resonance(m.omega, m.q, omega))
    }
}
