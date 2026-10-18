//! Excitation signals (forces) for the oscillators.

/// A sinusoidal force `F sin(omega t)` that starts at `t = 0`, as in F&R
/// section 1.8 (Fig. 1.15).
///
/// [`crate::osc::sdof::Sdof::step`] holds each force value over one sample
/// step. A held sine has its fundamental delayed by half a step and scaled by
/// `sinc(omega h / 2)` (-5.8e-4 at 900 Hz and 48 kHz). We sample at the middle
/// of each step, which removes the delay, and divide by the sinc, which makes
/// the fundamental of the held force exactly `F sin(omega t)`.
#[derive(Clone, Debug)]
pub struct SineDrive {
    pub amplitude: f64,
    omega_h: f64,
    gain: f64,
    phase: f64,
}

fn hold_gain(omega_h: f64) -> f64 {
    let half = 0.5 * omega_h;
    if half.abs() < 1e-8 { 1.0 } else { half / half.sin() }
}

impl SineDrive {
    pub fn new(amplitude: f64, frequency: f64, sample_rate: f64) -> Self {
        let omega_h = 2.0 * std::f64::consts::PI * frequency / sample_rate;
        Self { amplitude, omega_h, gain: hold_gain(omega_h), phase: 0.5 * omega_h }
    }

    /// Change the frequency without a jump in phase.
    pub fn set_frequency(&mut self, frequency: f64, sample_rate: f64) {
        self.omega_h = 2.0 * std::f64::consts::PI * frequency / sample_rate;
        self.gain = hold_gain(self.omega_h);
    }

    /// The force for the next sample step.
    #[inline]
    pub fn next_force(&mut self) -> f64 {
        let f = self.amplitude * self.gain * self.phase.sin();
        self.phase += self.omega_h;
        if self.phase > std::f64::consts::TAU {
            self.phase -= std::f64::consts::TAU;
        }
        f
    }
}
