//! Bores made of cylindrical and conical segments, and their acoustics in the frequency
//! domain (F&R chapter 8): transfer matrices, input impedance, the pressure and flow
//! along the bore, and the time-domain responses.
//!
//! State vector [p, U] (pressure, volume flow). Each segment maps its output state to its
//! input state: [p1, U1] = T [p2, U2], with det T = 1 (reciprocity).
//!
//! Cone segment, exact for spherical waves with S = Omega x^2 (x from the apex, signed, so
//! converging cones work too; derived from p = (A e^{-Gamma x} + B e^{Gamma x}) / x and
//! checked against the wave solution to 40 digits):
//!
//! ```text
//! T11 = (x2/x1) cosh(GL) - sinh(GL) / (G x1)
//! T12 = (rho c z / sqrt(S1 S2)) sinh(GL)
//! T21 = (sqrt(S1 S2) / (rho c z)) [(1 - 1/(G^2 x1 x2)) sinh(GL) + (1/(G x1) - 1/(G x2)) cosh(GL)]
//! T22 = (x1/x2) cosh(GL) + sinh(GL) / (G x2)
//! ```
//!
//! With G = j k and z = 1 it is the lossless cone of F&R Eqs. 8.51-8.53; for x1, x2 -> infinity
//! it is the cylinder of Eq. 8.23. Losses (Gamma, z) are taken at the segment's mean radius,
//! so long cones and curved horns are divided into short segments.

use super::air::Air;
use super::losses::{propagation, Losses};
use super::radiation::{Load, Radiation};
use crate::complex::C64;
use crate::fft::irfft;
use std::f64::consts::PI;

/// A 2x2 complex transfer matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tm(pub [[C64; 2]; 2]);

impl Tm {
    pub fn identity() -> Self {
        let (o, z) = (C64::new(1.0, 0.0), C64::default());
        Tm([[o, z], [z, o]])
    }

    pub fn mul(&self, b: &Tm) -> Tm {
        let a = &self.0;
        let b = &b.0;
        Tm([
            [a[0][0] * b[0][0] + a[0][1] * b[1][0], a[0][0] * b[0][1] + a[0][1] * b[1][1]],
            [a[1][0] * b[0][0] + a[1][1] * b[1][0], a[1][0] * b[0][1] + a[1][1] * b[1][1]],
        ])
    }

    pub fn det(&self) -> C64 {
        self.0[0][0] * self.0[1][1] - self.0[0][1] * self.0[1][0]
    }

    /// [p_in, U_in] for an output state [p_out, U_out].
    pub fn apply(&self, p: C64, u: C64) -> (C64, C64) {
        (self.0[0][0] * p + self.0[0][1] * u, self.0[1][0] * p + self.0[1][1] * u)
    }
}

/// One segment: a cylinder (r_in = r_out) or a cone frustum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub length: f64,
    pub r_in: f64,
    pub r_out: f64,
}

impl Segment {
    /// Transfer matrix at angular frequency omega.
    pub fn matrix(&self, air: &Air, losses: Losses, omega: f64) -> Tm {
        let r_mean = 0.5 * (self.r_in + self.r_out);
        let (g, z) = propagation(air, losses, omega, r_mean);
        let rhocz = z * air.rho_c();
        let gl = g * self.length;
        let (ch, sh) = (gl.cosh(), gl.sinh());
        let dr = self.r_out - self.r_in;
        if dr.abs() <= 1e-9 * self.r_in.max(self.r_out) {
            let zc = rhocz / (PI * r_mean * r_mean);
            return Tm([[ch, zc * sh], [sh / zc, ch]]);
        }
        // Signed distances from the apex.
        let x1 = self.r_in * self.length / dr;
        let x2 = self.r_out * self.length / dr;
        let sq = PI * self.r_in * self.r_out; // sqrt(S1 S2)
        let gx1 = g * x1;
        let gx2 = g * x2;
        let t11 = ch * (x2 / x1) - sh / gx1;
        let t12 = rhocz * sh / sq;
        let t21 = ((C64::new(1.0, 0.0) - (gx1 * gx2).recip()) * sh + (gx1.recip() - gx2.recip()) * ch) * sq / rhocz;
        let t22 = ch * (x1 / x2) + sh / gx2;
        Tm([[t11, t12], [t21, t22]])
    }
}

/// A bore: segments from the input (mouthpiece) to the open end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bore {
    pub segments: Vec<Segment>,
}

impl Bore {
    pub fn cylinder(length: f64, radius: f64) -> Self {
        Self { segments: vec![Segment { length, r_in: radius, r_out: radius }] }
    }

    pub fn cone(length: f64, r_in: f64, r_out: f64) -> Self {
        Self { segments: vec![Segment { length, r_in, r_out }] }
    }

    /// Exponential horn r = r_in e^{m x} with m = ln(r_out/r_in)/L (F&R Eq. 8.48), as `n`
    /// short cones.
    pub fn exponential(length: f64, r_in: f64, r_out: f64, n: usize) -> Self {
        let m = (r_out / r_in).ln() / length;
        Self::from_fn(length, n, |x| r_in * (m * x).exp())
    }

    /// Bessel horn r = b (x_m + L - x)^(-eps) ending in a mouth of radius r_out at x = L
    /// (F&R Eq. 8.58, with x measured from the throat), as `n` short cones.
    pub fn bessel(length: f64, r_in: f64, r_out: f64, epsilon: f64, n: usize) -> Self {
        // (x_m + L) / x_m = (r_out / r_in)^(1/eps) fixes the distance x_m from the mouth to the
        // singular point.
        let q = (r_out / r_in).powf(1.0 / epsilon);
        let xm = length / (q - 1.0);
        Self::from_fn(length, n, |x| r_out * ((xm + length - x) / xm).powf(-epsilon))
    }

    /// Any smooth profile r(x), 0 <= x <= length, as `n` cones with exact end radii.
    pub fn from_fn(length: f64, n: usize, r: impl Fn(f64) -> f64) -> Self {
        let dx = length / n as f64;
        let segments = (0..n)
            .map(|i| Segment { length: dx, r_in: r(i as f64 * dx), r_out: r((i + 1) as f64 * dx) })
            .collect();
        Self { segments }
    }

    /// Piecewise-linear profile through (x, r) points, x increasing.
    pub fn from_points(points: &[(f64, f64)]) -> Self {
        let segments = points
            .windows(2)
            .filter(|w| w[1].0 > w[0].0)
            .map(|w| Segment { length: w[1].0 - w[0].0, r_in: w[0].1, r_out: w[1].1 })
            .collect();
        Self { segments }
    }

    /// This bore followed by another (for compound horns, F&R section 8.9).
    pub fn then(mut self, other: Bore) -> Self {
        self.segments.extend(other.segments);
        self
    }

    /// The same bore with every segment cut into pieces no longer than `max_len`.
    pub fn subdivided(&self, max_len: f64) -> Self {
        self.split_each(|s| (s.length / max_len).ceil().max(1.0) as usize)
    }

    /// The same bore with each cone cut so that no piece changes its radius by more than the
    /// factor `max_ratio` (losses are taken at a segment's mean radius). Cylinders stay whole,
    /// so this is much cheaper than `subdivided` for long instruments.
    pub fn refined(&self, max_ratio: f64) -> Self {
        self.split_each(|s| {
            let ratio = s.r_in.max(s.r_out) / s.r_in.min(s.r_out);
            (ratio.ln() / max_ratio.ln()).ceil().max(1.0) as usize
        })
    }

    fn split_each(&self, pieces: impl Fn(&Segment) -> usize) -> Self {
        let mut segments = Vec::new();
        for s in &self.segments {
            let n = pieces(s);
            for i in 0..n {
                let (a, b) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
                segments.push(Segment {
                    length: s.length / n as f64,
                    r_in: s.r_in + (s.r_out - s.r_in) * a,
                    r_out: s.r_in + (s.r_out - s.r_in) * b,
                });
            }
        }
        Self { segments }
    }

    pub fn length(&self) -> f64 {
        self.segments.iter().map(|s| s.length).sum()
    }

    pub fn input_radius(&self) -> f64 {
        self.segments.first().map_or(0.0, |s| s.r_in)
    }

    pub fn output_radius(&self) -> f64 {
        self.segments.last().map_or(0.0, |s| s.r_out)
    }

    /// Product of the segment matrices, input to output.
    pub fn transfer_matrix(&self, air: &Air, losses: Losses, omega: f64) -> Tm {
        self.segments.iter().fold(Tm::identity(), |acc, s| acc.mul(&s.matrix(air, losses, omega)))
    }

    /// Input impedance Z_in = p/U at the input end (F&R Eqs. 8.23, 8.51).
    pub fn input_impedance(&self, air: &Air, losses: Losses, radiation: Radiation, omega: f64) -> C64 {
        let t = self.transfer_matrix(air, losses, omega);
        match radiation.load(air, omega, self.output_radius()) {
            Load::Infinite => t.0[0][0] / t.0[1][0],
            Load::Impedance(zl) => (t.0[0][0] * zl + t.0[0][1]) / (t.0[1][0] * zl + t.0[1][1]),
        }
    }

    /// Input impedance and flow transfer U_out / U_in together, from one transfer matrix.
    pub fn response(&self, air: &Air, losses: Losses, radiation: Radiation, omega: f64) -> (C64, C64) {
        let t = self.transfer_matrix(air, losses, omega);
        match radiation.load(air, omega, self.output_radius()) {
            Load::Infinite => (t.0[0][0] / t.0[1][0], C64::default()),
            Load::Impedance(zl) => {
                let d = t.0[1][0] * zl + t.0[1][1];
                ((t.0[0][0] * zl + t.0[0][1]) / d, d.recip())
            }
        }
    }

    /// Output flow per unit input flow, U_out / U_in (zero for a closed end).
    pub fn flow_transfer(&self, air: &Air, losses: Losses, radiation: Radiation, omega: f64) -> C64 {
        let t = self.transfer_matrix(air, losses, omega);
        match radiation.load(air, omega, self.output_radius()) {
            Load::Infinite => C64::default(),
            Load::Impedance(zl) => (t.0[1][0] * zl + t.0[1][1]).recip(),
        }
    }

    /// Pressure and flow along the bore for a unit input flow at angular frequency omega:
    /// (x, p, U) at `per_segment` points per segment plus the ends. Used to draw standing waves.
    pub fn field(&self, air: &Air, losses: Losses, radiation: Radiation, omega: f64, per_segment: usize) -> Vec<(f64, C64, C64)> {
        let fine = self.subdivided(self.length() / (self.segments.len() * per_segment.max(1)) as f64);
        // Start at the open end with U = 1 (p = Z_L) or, if closed, p = 1 and U = 0.
        let (mut p, mut u) = match radiation.load(air, omega, self.output_radius()) {
            Load::Infinite => (C64::new(1.0, 0.0), C64::default()),
            Load::Impedance(zl) => (zl, C64::new(1.0, 0.0)),
        };
        let mut x = self.length();
        let mut out = vec![(x, p, u)];
        for s in fine.segments.iter().rev() {
            (p, u) = s.matrix(air, losses, omega).apply(p, u);
            x -= s.length;
            out.push((x.max(0.0), p, u));
        }
        out.reverse();
        let scale = out[0].2.recip(); // normalise to U_in = 1
        out.into_iter().map(|(x, p, u)| (x, p * scale, u * scale)).collect()
    }

    /// Pressure and flow at the positions `xs` (m from the input, any order) for a unit input
    /// flow at angular frequency omega. Exact: a position inside a segment splits it into two
    /// shorter cones. Used to rebuild the sound field inside the bore, harmonic by harmonic.
    pub fn field_at(&self, air: &Air, losses: Losses, radiation: Radiation, omega: f64, xs: &[f64]) -> Vec<(C64, C64)> {
        // State at the open end, then the state at the input of each segment, going back.
        let (mut p, mut u) = match radiation.load(air, omega, self.output_radius()) {
            Load::Infinite => (C64::new(1.0, 0.0), C64::default()),
            Load::Impedance(zl) => (zl, C64::new(1.0, 0.0)),
        };
        let mut ends = vec![(p, u); self.segments.len() + 1]; // state at the output of segment i is ends[i + 1]
        for (i, s) in self.segments.iter().enumerate().rev() {
            (p, u) = s.matrix(air, losses, omega).apply(p, u);
            ends[i] = (p, u);
        }
        let scale = ends[0].1.recip(); // unit input flow
        let mut starts = Vec::with_capacity(self.segments.len());
        let mut x = 0.0;
        for s in &self.segments {
            starts.push(x);
            x += s.length;
        }
        xs.iter()
            .map(|&xq| {
                let xq = xq.clamp(0.0, x);
                let i = starts.partition_point(|&a| a <= xq).saturating_sub(1).min(self.segments.len().saturating_sub(1));
                let Some(s) = self.segments.get(i) else { return (ends[0].0 * scale, ends[0].1 * scale) };
                let rest = starts[i] + s.length - xq;
                let (pq, uq) = if rest <= 0.0 {
                    ends[i + 1]
                } else {
                    let t = (xq - starts[i]) / s.length;
                    let piece = Segment { length: rest, r_in: s.r_in + (s.r_out - s.r_in) * t, r_out: s.r_out };
                    let (pe, ue) = ends[i + 1];
                    piece.matrix(air, losses, omega).apply(pe, ue)
                };
                (pq * scale, uq * scale)
            })
            .collect()
    }

    /// Impulse response from input flow to radiated far-field pressure at 1 m on the axis
    /// (monopole for a small open end; twice that with a flange), sampled at `fs` with `n`
    /// samples (n a power of two). The "tap" sound of the bore.
    pub fn radiated_impulse_response(&self, air: &Air, losses: Losses, radiation: Radiation, fs: f64, n: usize) -> Vec<f64> {
        let solid = if radiation == Radiation::Flanged { 2.0 } else { 1.0 };
        let half: Vec<C64> = (0..=n / 2)
            .map(|k| {
                let omega = 2.0 * PI * k as f64 * fs / n as f64;
                if k == 0 {
                    return C64::default();
                }
                // p_far = j omega rho U_out e^{-jkr} / (4 pi r) * solid, at r = 1 m (delay dropped).
                C64::new(0.0, omega * air.rho * solid / (4.0 * PI)) * self.flow_transfer(air, losses, radiation, omega)
            })
            .collect();
        irfft(&half, n).into_iter().map(|v| v * fs).collect()
    }

    /// Reflection function r(t) at the input (F&R Eqs. 8.77-8.82): the inverse transform of
    /// r(omega) = (Z_in - Z0) / (Z_in + Z0), Z0 = rho c / S_in, sampled at `fs`. Each sample is
    /// the integral of r(t) over one sample period, so an ideal echo of strength -1 is -1.
    pub fn reflection_function(&self, air: &Air, losses: Losses, radiation: Radiation, fs: f64, n: usize) -> Vec<f64> {
        let z0 = air.rho_c() / (PI * self.input_radius().powi(2));
        let r_at = |omega: f64| {
            let zin = self.input_impedance(air, losses, radiation, omega);
            (zin - z0) / (zin + z0)
        };
        let half: Vec<C64> = (0..=n / 2)
            .map(|k| {
                // At DC the losses formula is singular: use a very low frequency instead.
                let omega = 2.0 * PI * (k as f64).max(1e-3) * fs / n as f64;
                let r = r_at(omega);
                if k == 0 || k == n / 2 { C64::new(r.re, 0.0) } else { r }
            })
            .collect();
        irfft(&half, n)
    }
}
