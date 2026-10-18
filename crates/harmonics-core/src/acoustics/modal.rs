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
use super::bore::{Bore, Tm};
use super::losses::{propagation, Losses};
use super::radiation::{Load, Radiation};
use crate::analysis::resonance;
use crate::complex::C64;
use crate::linalg::least_squares;
use std::f64::consts::PI;

/// Spacing of the frequency grid (Hz). The narrowest resonances we play (the lowest modes of a
/// trombone) have half-power half-widths of about 2 Hz, so 1 Hz resolves them by interpolation.
pub const GRID_HZ: f64 = 1.0;
/// First grid frequency (Hz): the fit needs the static flow resistance (see `ModalBore::fit`).
const F_START: f64 = 1.0;
/// Most frequencies used by the least-squares fit.
const FIT_ROWS: usize = 1600;
/// Lowest quality factor of a peak taken as a bore mode.
const Q_MIN: f64 = 5.0;

fn grid(f_hi: f64) -> Vec<f64> {
    let n = ((f_hi - F_START) / GRID_HZ).ceil().max(2.0) as usize + 1;
    (0..n).map(|i| F_START + i as f64 * GRID_HZ).collect()
}

/// Input impedance Z_in and flow transfer U_out / U_in of a bore on the grid: what a modal fit
/// needs. One transfer matrix per frequency serves both.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoreResponse {
    pub freqs: Vec<f64>,
    pub z: Vec<C64>,
    pub t: Vec<C64>,
}

impl BoreResponse {
    /// The response from `F_START` to at least `f_hi`.
    pub fn of(bore: &Bore, air: &Air, losses: Losses, radiation: Radiation, f_hi: f64) -> Self {
        let freqs = grid(f_hi);
        let (z, t) = freqs.iter().map(|&f| bore.response(air, losses, radiation, 2.0 * PI * f)).unzip();
        Self { freqs, z, t }
    }
}

/// A bore with one cylinder of variable length between two fixed parts: the valve loops of a
/// trumpet, the slide of a trombone. The fixed parts are computed once on the grid; a new length
/// then costs one cylinder matrix per frequency, so the bore can be refitted while it is played.
#[derive(Clone, Debug)]
pub struct TunableBore {
    freqs: Vec<f64>,
    /// Transfer matrix of the part before the cylinder.
    pre: Vec<Tm>,
    /// Pressure and flow at the input of the part after the cylinder, per unit flow out of the
    /// open end (per unit pressure at a closed end, where no flow leaves).
    post: Vec<(C64, C64)>,
    closed: bool,
    /// Propagation constant and characteristic impedance of the cylinder.
    gamma: Vec<C64>,
    zc: Vec<C64>,
}

impl TunableBore {
    pub fn new(pre: &Bore, radius: f64, post: &Bore, air: &Air, losses: Losses, radiation: Radiation, f_hi: f64) -> Self {
        let freqs = grid(f_hi);
        let r_end = if post.segments.is_empty() { radius } else { post.output_radius() };
        let mut closed = false;
        let mut out = Self { freqs: Vec::new(), pre: Vec::new(), post: Vec::new(), closed, gamma: Vec::new(), zc: Vec::new() };
        for &f in &freqs {
            let w = 2.0 * PI * f;
            out.pre.push(pre.transfer_matrix(air, losses, w));
            let end = match radiation.load(air, w, r_end) {
                Load::Infinite => {
                    closed = true;
                    (C64::new(1.0, 0.0), C64::default())
                }
                Load::Impedance(zl) => (zl, C64::new(1.0, 0.0)),
            };
            out.post.push(post.transfer_matrix(air, losses, w).apply(end.0, end.1));
            let (g, z) = propagation(air, losses, w, radius);
            out.gamma.push(g);
            out.zc.push(z * air.rho_c() / (PI * radius * radius));
        }
        out.freqs = freqs;
        out.closed = closed;
        out
    }

    /// The whole bore's response with the cylinder `length` metres long.
    pub fn response(&self, length: f64) -> BoreResponse {
        let mut z = Vec::with_capacity(self.freqs.len());
        let mut t = Vec::with_capacity(self.freqs.len());
        for k in 0..self.freqs.len() {
            let gl = self.gamma[k] * length;
            let (ch, sh, zc) = (gl.cosh(), gl.sinh(), self.zc[k]);
            let cyl = Tm([[ch, zc * sh], [sh / zc, ch]]);
            let (p_mid, u_mid) = cyl.apply(self.post[k].0, self.post[k].1);
            let (p, u) = self.pre[k].apply(p_mid, u_mid);
            z.push(p / u);
            t.push(if self.closed { C64::default() } else { u.recip() });
        }
        BoreResponse { freqs: self.freqs.clone(), z, t }
    }
}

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
        Self::fit_response(&BoreResponse::of(bore, air, losses, radiation, f_max * 1.4), f_lo, f_max, max_modes)
    }

    /// Fit a response computed on the grid (`BoreResponse::of` or `TunableBore::response`).
    /// The grid should reach 1.4 f_max, so we know where the next (unused) peak is.
    pub fn fit_response(resp: &BoreResponse, f_lo: f64, f_max: f64, max_modes: usize) -> Self {
        Self::fit_response_q(resp, f_lo, f_max, max_modes, Q_MIN)
    }

    /// `fit_response` taking peaks down to quality factor `q_min`. The player's airway has broad,
    /// genuine resonances (Q of 1-5), unlike the ripples above a bell's cutoff.
    pub fn fit_response_q(resp: &BoreResponse, f_lo: f64, f_max: f64, max_modes: usize, q_min: f64) -> Self {
        let w = 2.0 * PI;
        let mag: Vec<f64> = resp.z.iter().map(|z| z.abs()).collect();
        let all: Vec<_> = resonance::peaks_on_grid(&resp.freqs, &mag).into_iter().filter(|p| p.frequency >= f_lo).collect();
        // Above the bell's cutoff |Z| only ripples (Q of 1-3). Those are not resonances, and
        // fitting them gives huge cancelling coefficients whose impedance has zeros in the right
        // half-plane: the model then oscillates by itself when the lips short-circuit the input
        // (breath stopped, valve open). So the modes end at the first peak below Q_MIN.
        let usable = all.iter().take_while(|p| p.q.is_finite() && p.q >= q_min && p.frequency <= f_max).count();
        let peaks: Vec<_> = all[..usable.min(max_modes)].to_vec();
        if peaks.is_empty() {
            return Self::default();
        }
        // Fit band: up to halfway to the next peak, so the last mode is whole and no unmodelled
        // resonance is inside the band.
        let last = peaks.last().unwrap().frequency;
        let f_top = all.get(peaks.len()).map_or(last * 1.08, |next| 0.5 * (last + next.frequency));
        let poles: Vec<(f64, f64)> = peaks.iter().map(|p| (w * p.frequency, p.q)).collect();
        Self::fit_poles(resp, f_top, &poles, 0.0)
    }

    /// A model for broad, overlapping resonances (the player's airway, Q of 1-15): the poles are
    /// the peaks found up to `f_max` plus a fixed set spaced `per_octave` per octave with Q 2.5,
    /// which together can follow any smooth curve. A small ridge term keeps the coefficients
    /// from cancelling each other (which would make the model non-passive).
    pub fn fit_broad(resp: &BoreResponse, f_lo: f64, f_max: f64, per_octave: f64, ridge: f64) -> Self {
        let w = 2.0 * PI;
        let mag: Vec<f64> = resp.z.iter().map(|z| z.abs()).collect();
        let found: Vec<_> = resonance::peaks_on_grid(&resp.freqs, &mag)
            .into_iter()
            .filter(|p| p.frequency >= f_lo && p.frequency <= f_max && p.q.is_finite() && p.q > 0.7)
            .collect();
        let mut poles: Vec<(f64, f64)> = found.iter().map(|p| (w * p.frequency, p.q)).collect();
        let mut f = f_lo;
        while f <= f_max * 1.1 {
            if found.iter().all(|p| (p.frequency / f).ln().abs() > 0.12) {
                poles.push((w * f, 2.5));
            }
            f *= 2f64.powf(1.0 / per_octave);
        }
        poles.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self::fit_poles(resp, f_max * 1.2, &poles, ridge)
    }

    /// Least-squares coefficients for given poles (rad/s, Q), over the grid up to `f_top`.
    fn fit_poles(resp: &BoreResponse, f_top: f64, poles: &[(f64, f64)], ridge: f64) -> Self {
        let w = 2.0 * PI;
        // From 1 Hz (the grid start), so the static (DC) flow resistance of the model stays
        // right: a wrong DC value shifts the player's operating point (the static mouthpiece
        // pressure).
        let in_band: Vec<usize> = (0..resp.freqs.len()).filter(|&k| resp.freqs[k] <= f_top).collect();
        let stride = in_band.len().div_ceil(FIT_ROWS).max(1);
        let rows: Vec<usize> = in_band.into_iter().step_by(stride).collect();

        // Impedance: unknowns [z_inf, a_1, b_1, ...]; output flow: [a_1, b_1, ...] (no constant).
        // `weight_dc`: only for the impedance, whose static value sets the operating point. The
        // radiated sound comes from dU_out/dt, so the flow transfer at DC does not matter.
        let fit = |target: &[C64], with_constant: bool, weight_dc: bool| -> Vec<f64> {
            let n = 2 * poles.len() + usize::from(with_constant);
            let mut a = Vec::with_capacity((2 * rows.len() + n) * n);
            let mut y = Vec::with_capacity(2 * rows.len() + n);
            for &k in &rows {
                let f = resp.freqs[k];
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
                for &(wn, q) in poles {
                    let h = resonance(wn, q, om) * wt;
                    let jwh = C64::new(0.0, om) * h;
                    re_row.extend([jwh.re, h.re]);
                    im_row.extend([jwh.im, h.im]);
                }
                a.extend(re_row);
                a.extend(im_row);
                y.extend([target[k].re * wt, target[k].im * wt]);
            }
            let mut m = 2 * rows.len();
            if ridge > 0.0 {
                // Ridge rows sqrt(ridge) |column| e_j: a penalty on each coefficient in the
                // solver's unit-norm column scale (the constant term is not penalised).
                for j in usize::from(with_constant)..n {
                    let norm = (0..m).map(|i| a[i * n + j] * a[i * n + j]).sum::<f64>().sqrt();
                    let mut row = vec![0.0; n];
                    row[j] = ridge.sqrt() * norm;
                    a.extend(row);
                    y.push(0.0);
                }
                m += n - usize::from(with_constant);
            }
            least_squares(&a, m, n, &y)
        };
        let mut zc = fit(&resp.z, true, true);
        if zc[0] < 0.0 {
            // A negative instantaneous impedance is not physical: refit without it.
            let mut no_const = fit(&resp.z, false, true);
            no_const.insert(0, 0.0);
            zc = no_const;
        }
        let tc = fit(&resp.t, false, false);
        let modes = poles
            .iter()
            .enumerate()
            .map(|(i, &(omega, q))| BoreMode { omega, q, a: zc[1 + 2 * i], b: zc[2 + 2 * i], c: tc[2 * i], d: tc[2 * i + 1] })
            .collect();
        Self { modes, z_inf: zc[0] }
    }

    /// Flat form for passing across an ABI: [z_inf, then omega, q, a, b, c, d per mode].
    pub fn to_flat(&self) -> Vec<f64> {
        let mut v = vec![self.z_inf];
        for m in &self.modes {
            v.extend([m.omega, m.q, m.a, m.b, m.c, m.d]);
        }
        v
    }

    /// Inverse of `to_flat`.
    pub fn from_flat(v: &[f64]) -> Self {
        let z_inf = v.first().copied().unwrap_or(0.0);
        let modes = v
            .get(1..)
            .unwrap_or(&[])
            .chunks_exact(6)
            .map(|c| BoreMode { omega: c[0], q: c[1], a: c[2], b: c[3], c: c[4], d: c[5] })
            .collect();
        Self { modes, z_inf }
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
