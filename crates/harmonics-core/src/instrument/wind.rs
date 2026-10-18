//! A pressure-controlled valve (the player's lips, or a cane reed) blown from the mouth and
//! coupled to a bore (F&R chapter 13, sections 13.1-13.6; chapter 14 for lips).
//!
//! Valve (one mechanical degree of freedom, F&R section 13.2): the opening x obeys
//!
//! ```text
//! x'' + (w_r/Q_r) x' + w_r^2 (x - x0) = s (p_mouth - p) / mu
//! ```
//!
//! with s = +1 for lips, which mouth pressure pushes open (outward striking, "(+,-)"), and
//! s = -1 for a reed, which mouth pressure pushes shut (inward striking, "(-,+)"). mu is the
//! mass per unit area. The valve cannot close past zero opening.
//!
//! Flow through the slit of width w (Bernoulli, F&R Eq. 13.3 form):
//! U = w x sqrt(2 |dp| / rho) sign(dp), dp = p_mouth - p.
//!
//! Bore: `acoustics::ModalBore`, p = z_inf U + sum_n (a_n q_n' + b_n q_n). Every resonator
//! (bore modes and the valve) steps with the exact transition of `Sdof`, the flow or force held
//! over one sample.
//!
//! Coupling within a sample: the modes are read at the middle of the step (the mean of their
//! states before and after it). The after-state depends on this sample's flow U, so
//! p = p_free + z U with z = z_inf + (1/2) sum_n (a_n gamma_v,n + b_n gamma_x,n), where gamma are
//! the modes' state changes per unit flow over one step. With K = w x sqrt(2/rho), Bernoulli
//! flow and this p give a quadratic in |U|, solved exactly every sample:
//! |U| = 2 |dp0| / (z + sqrt(z^2 + 4 |dp0| / K^2)), dp0 = p_mouth - p_free.
//! (Reading the modes only before the step puts a one-sample delay in the loop. With the lips
//! wide open and no breath, the flow conductance is unbounded and that delayed loop has a gain
//! above one: the model then oscillates by itself. The implicit form is stable there.) The radiated pressure at 1 m is the monopole
//! p_rad = rho / (4 pi) dU_out/dt (F&R ch. 7), with U_out from the same modes.

use crate::acoustics::modal::ModalBore;
use crate::osc::sdof::{Sdof, SdofParams};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValveKind {
    /// The player's lips: outward striking (+,-), brass instruments.
    Lips,
    /// A cane reed against a mouthpiece: inward striking (-,+), clarinet and saxophone.
    Reed,
}

/// Mechanical and geometric parameters of the valve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Valve {
    pub kind: ValveKind,
    /// Mechanical resonance (Hz). For lips the player sets it with muscle tension.
    pub frequency: f64,
    pub q: f64,
    /// Mass per unit area (kg/m^2).
    pub mu: f64,
    /// Width of the slit (m).
    pub width: f64,
    /// Opening at rest (m).
    pub rest_opening: f64,
}

impl Valve {
    /// Brass-player lips: a one-mass outward-striking valve (F&R ch. 13-14; the model studied by
/// Velut et al., Acta Acustica 2017). This model sounds above the impedance peak, more so far
/// above threshold; a two-mass lip is the known refinement.
    pub fn lips(frequency: f64) -> Self {
        // mu and Q chosen so a trumpet's threshold is ~0.7-1.3 kPa and normal playing (2-6 kPa)
        // stays within a few times the threshold (see tests/wind.rs).
        Self { kind: ValveKind::Lips, frequency, q: 10.0, mu: 6.0, width: 0.010, rest_opening: 0.0002 }
    }

    /// A clarinet reed: stiffness per area mu w_r^2 ~ 8.6e6 Pa/m (Dalmont et al. 2003),
    /// rest opening 0.4 mm, so it closes at about 3.5 kPa.
    pub fn reed() -> Self {
        Self { kind: ValveKind::Reed, frequency: 2500.0, q: 1.0, mu: 0.035, width: 0.012, rest_opening: 0.0004 }
    }

    fn sign(&self) -> f64 {
        match self.kind {
            ValveKind::Lips => 1.0,
            ValveKind::Reed => -1.0,
        }
    }

    fn oscillator(&self) -> SdofParams {
        let w = 2.0 * PI * self.frequency;
        SdofParams::new(1.0, w * w, w / self.q)
    }
}

/// Everything about one sample, for displays and tests.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindSample {
    /// Pressure in the player's mouth (Pa).
    pub p_mouth: f64,
    /// Pressure in the mouthpiece (Pa).
    pub p: f64,
    /// Volume flow through the valve (m^3/s).
    pub u: f64,
    /// Valve opening (m).
    pub opening: f64,
    /// Radiated pressure at 1 m (Pa).
    pub radiated: f64,
}

pub struct WindInstrument {
    fs: f64,
    rho: f64,
    bore: ModalBore,
    modes: Vec<Sdof>,
    /// Instantaneous impedance seen by the flow within one step (see the module notes).
    z_step: f64,
    valve: Valve,
    valve_osc: Sdof,
    target: f64,
    rise: f64,
    fall: f64,
    noise: f64,
    rng: u64,
    pub last: WindSample,
}

impl WindInstrument {
    pub fn new(bore: ModalBore, valve: Valve, rho: f64, sample_rate: f64) -> Self {
        let modes = Self::mode_oscillators(&bore, sample_rate);
        let mut valve_osc = Sdof::new(valve.oscillator(), sample_rate);
        valve_osc.set_state(valve.rest_opening, 0.0);
        let mut s = Self {
            fs: sample_rate,
            rho,
            z_step: Self::step_impedance(&bore, &modes),
            bore,
            modes,
            valve,
            valve_osc,
            target: 0.0,
            rise: 0.0,
            fall: 0.0,
            noise: 0.0,
            rng: 0x9E37_79B9_7F4A_7C15,
            last: WindSample::default(),
        };
        s.set_breath(0.0, 0.02, 0.06);
        s
    }

    fn mode_oscillators(bore: &ModalBore, fs: f64) -> Vec<Sdof> {
        bore.modes.iter().map(|m| Sdof::new(SdofParams::new(1.0, m.omega * m.omega, m.omega / m.q), fs)).collect()
    }

    fn step_impedance(bore: &ModalBore, modes: &[Sdof]) -> f64 {
        let half: f64 = bore.modes.iter().zip(modes).map(|(m, o)| m.a * o.transition().gamma[1] + m.b * o.transition().gamma[0]).sum();
        bore.z_inf + 0.5 * half
    }

    /// Swap the bore (a valve pressed, the slide moved). Mode states are kept by index, so a
    /// sounding note glides to the new resonances.
    pub fn set_bore(&mut self, bore: ModalBore) {
        let mut modes = Self::mode_oscillators(&bore, self.fs);
        for (new, old) in modes.iter_mut().zip(&self.modes) {
            new.set_state(old.x(), old.v());
        }
        self.z_step = Self::step_impedance(&bore, &modes);
        self.modes = modes;
        self.bore = bore;
    }

    /// Change the valve (lip tension, aperture, ...) without a jump in its motion.
    pub fn set_valve(&mut self, valve: Valve) {
        self.valve = valve;
        self.valve_osc.set_params(valve.oscillator());
    }

    pub fn valve(&self) -> Valve {
        self.valve
    }

    /// Mouth pressure target (Pa) and its rise and fall times (s), like a breath.
    pub fn set_breath(&mut self, pressure: f64, rise_s: f64, fall_s: f64) {
        self.target = pressure.max(0.0);
        self.rise = 1.0 - (-1.0 / (rise_s.max(1e-4) * self.fs)).exp();
        self.fall = 1.0 - (-1.0 / (fall_s.max(1e-4) * self.fs)).exp();
    }

    /// Relative turbulence noise on the flow (0 = none, 0.02 = breathy).
    pub fn set_noise(&mut self, level: f64) {
        self.noise = level.max(0.0);
    }

    fn white(&mut self) -> f64 {
        // xorshift64*: cheap, deterministic noise in [-1, 1).
        self.rng ^= self.rng >> 12;
        self.rng ^= self.rng << 25;
        self.rng ^= self.rng >> 27;
        let r = self.rng.wrapping_mul(0x2545_F491_4F6C_DD1D);
        (r >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }

    /// Advance one sample; returns the radiated pressure at 1 m (Pa).
    pub fn step(&mut self) -> f64 {
        let p_mouth = self.last.p_mouth;
        // Mode pressure at the middle of the step if no flow entered (see the module notes).
        let p_free: f64 = self
            .bore
            .modes
            .iter()
            .zip(&self.modes)
            .map(|(m, o)| {
                let [[p00, p01], [p10, p11]] = o.transition().phi;
                let (x, v) = (o.x(), o.v());
                0.5 * (m.a * (v + p10 * x + p11 * v) + m.b * (x + p00 * x + p01 * v))
            })
            .sum();

        // Flow through the valve, solved together with the bore's response within the step.
        let opening = self.valve_osc.x().max(0.0);
        let k = self.valve.width * opening * (2.0 / self.rho).sqrt();
        let dp0 = p_mouth - p_free;
        let z = self.z_step.max(0.0);
        // Written without cancellation, so no flow appears from rounding when dp0 = 0.
        let mag = if k == 0.0 { 0.0 } else { 2.0 * dp0.abs() / (z + (z * z + 4.0 * dp0.abs() / (k * k)).sqrt()) };
        let mut u = mag * dp0.signum();
        if self.noise > 0.0 {
            u *= 1.0 + self.noise * self.white();
        }
        let p = p_free + z * u;
        let dp = p_mouth - p;

        // Radiated pressure from dU_out/dt, with each mode's acceleration under this flow.
        let du_out: f64 = self
            .bore
            .modes
            .iter()
            .zip(&self.modes)
            .map(|(m, o)| {
                let acc = u - m.omega / m.q * o.v() - m.omega * m.omega * o.x();
                m.c * acc + m.d * o.v()
            })
            .sum();
        let radiated = self.rho / (4.0 * PI) * du_out;

        // Advance the bore modes and the valve over the sample.
        for o in &mut self.modes {
            o.step(u);
        }
        let w_r = 2.0 * PI * self.valve.frequency;
        self.valve_osc.step(self.valve.sign() * dp / self.valve.mu + w_r * w_r * self.valve.rest_opening);
        if self.valve.kind == ValveKind::Reed && self.valve_osc.x() < 0.0 {
            // The reed hits the hard lay of the mouthpiece and stays there while pushed.
            // (Lips are soft: they meet, press together a little (x < 0, no flow) and part
            // again, so they are not clamped.)
            self.valve_osc.set_state(0.0, self.valve_osc.v().max(0.0));
        }

        // Breath: the mouth pressure follows its target.
        let rate = if self.target > p_mouth { self.rise } else { self.fall };
        let next_mouth = p_mouth + (self.target - p_mouth) * rate;

        self.last = WindSample { p_mouth: next_mouth, p, u, opening, radiated };
        radiated
    }
}

/// Static operating point for a mouth pressure: (pressure drop across the valve, opening).
/// Solves dp + z_dc U(dp) = p_mouth with U = w x sqrt(2 dp / rho), x = x0 + s dp / (mu w_r^2).
pub fn operating_point(valve: &Valve, p_mouth: f64, z_dc: f64, rho: f64) -> (f64, f64) {
    let w_r = 2.0 * PI * valve.frequency;
    let stiff = valve.mu * w_r * w_r;
    let (mut lo, mut hi) = (0.0, p_mouth.max(0.0));
    for _ in 0..80 {
        let dp = 0.5 * (lo + hi);
        let x = (valve.rest_opening + valve.sign() * dp / stiff).max(0.0);
        let u = valve.width * x * (2.0 * dp / rho).sqrt();
        if dp + z_dc * u > p_mouth { hi = dp } else { lo = dp }
    }
    let dp = 0.5 * (lo + hi);
    (dp, (valve.rest_opening + valve.sign() * dp / stiff).max(0.0))
}

/// Linear stability of the blown valve on a bore (F&R section 13.3; Fletcher 1979):
/// the lowest mouth pressure at which the static state becomes unstable, and the frequency
/// of the oscillation that starts there.
///
/// Small changes about the operating point give the valve admittance
/// Y_v(w) = s A H(w) + B, with A = w_s v / mu, B = w_s x / (rho v), v = sqrt(2 dp / rho) and
/// H = 1 / (w_r^2 - w^2 + j w w_r / Q). With the bore impedance Z(w), oscillation needs
/// D(w) = 1 + Z(w) Y_v(w) = 0 for a real w: we take the first pressure at which
/// Re D <= 0 where Im D changes sign (the harmonic-balance threshold).
///
/// `z` is sampled at `freqs` (Hz); `z_dc` is the bore's static flow resistance.
pub fn threshold(valve: &Valve, freqs: &[f64], z: &[crate::complex::C64], z_dc: f64, rho: f64, p_max: f64) -> Option<(f64, f64)> {
    use crate::complex::C64;
    let w_r = 2.0 * PI * valve.frequency;
    let h: Vec<C64> = freqs
        .iter()
        .map(|&f| {
            let w = 2.0 * PI * f;
            C64::new(w_r * w_r - w * w, w * w_r / valve.q).recip()
        })
        .collect();
    let step = (p_max / 600.0).max(5.0);
    let mut p = step;
    while p <= p_max {
        let (dp, x) = operating_point(valve, p, z_dc, rho);
        if x > 0.0 && dp > 0.0 {
            let v = (2.0 * dp / rho).sqrt();
            let a = valve.width * v / valve.mu * valve.sign();
            let b = valve.width * x / (rho * v);
            let d: Vec<C64> = z.iter().zip(&h).map(|(zk, hk)| C64::new(1.0, 0.0) + *zk * (*hk * a + b)).collect();
            for i in 0..d.len() - 1 {
                if d[i].im.signum() != d[i + 1].im.signum() && d[i].re <= 0.0 {
                    // Interpolate the frequency of the Im D = 0 crossing.
                    let t = d[i].im / (d[i].im - d[i + 1].im);
                    return Some((p, freqs[i] + t * (freqs[i + 1] - freqs[i])));
                }
            }
        }
        p += step;
    }
    None
}

/// `threshold` with the bore's modal model in place of its exact impedance: cheap enough to
/// run on every change of the lips while playing. Frequencies from `f_lo` to `f_hi` (Hz).
pub fn modal_threshold(bore: &ModalBore, valve: &Valve, rho: f64, f_lo: f64, f_hi: f64, p_max: f64) -> Option<(f64, f64)> {
    let n = ((f_hi - f_lo) / 0.25).ceil().max(2.0) as usize + 1;
    let freqs: Vec<f64> = (0..n).map(|i| f_lo + (f_hi - f_lo) * i as f64 / (n - 1) as f64).collect();
    let z: Vec<_> = freqs.iter().map(|&f| bore.impedance(2.0 * PI * f)).collect();
    threshold(valve, &freqs, &z, bore.impedance(2.0 * PI).re, rho, p_max)
}
