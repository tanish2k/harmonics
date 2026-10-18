//! Two-pole modal resonator: the cheap building block of modal synthesis.
//!
//! One normal mode of any linear structure (bar, membrane, plate, bell) rings
//! like the damped oscillator of F&R section 1.5. After a unit impulse its
//! displacement is the damped sinusoid of F&R Eq. 1.36,
//!
//! ```text
//! h(t) = e^{-alpha t} sin(omega_d t) / omega_d,
//! ```
//!
//! and this filter reproduces `h` exactly at the sample instants
//! (impulse-invariant mapping): two multiplies and two adds per sample,
//! against six for [`crate::osc::sdof::Sdof`]. Use `Sdof` when you need the
//! velocity or a force held between samples; use this for banks of modes.

/// Mode frequency `f`, quality factor `q` (F&R Eq. 1.42) and output gain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode {
    pub frequency: f64,
    pub q: f64,
    pub gain: f64,
}

#[derive(Clone, Debug)]
pub struct Resonator {
    a1: f64,
    a2: f64,
    b1: f64,
    y1: f64,
    y2: f64,
    x1: f64,
}

impl Resonator {
    /// A resonator for `mode` at `sample_rate`. Needs `0 < f < fs/2` and `Q > 1/2`
    /// (the mode must oscillate, F&R Eq. 1.34).
    pub fn new(mode: Mode, sample_rate: f64) -> Self {
        let mut r = Self { a1: 0.0, a2: 0.0, b1: 0.0, y1: 0.0, y2: 0.0, x1: 0.0 };
        r.set_mode(mode, sample_rate);
        r
    }

    /// Change the mode; the state is kept.
    pub fn set_mode(&mut self, mode: Mode, sample_rate: f64) {
        assert!(mode.frequency > 0.0 && mode.frequency < sample_rate / 2.0, "need 0 < f < fs/2");
        assert!(mode.q > 0.5, "need Q > 1/2 for an oscillating mode");
        let h = 1.0 / sample_rate;
        let w0 = 2.0 * std::f64::consts::PI * mode.frequency;
        let alpha = w0 / (2.0 * mode.q);
        let wd = (w0 * w0 - alpha * alpha).sqrt();
        let r = (-alpha * h).exp();
        // Poles at r e^{+-j wd h}; numerator chosen so h[n] = r^n sin(wd n h) / wd.
        self.a1 = 2.0 * r * (wd * h).cos();
        self.a2 = -r * r;
        self.b1 = mode.gain * r * (wd * h).sin() / wd;
    }

    /// The next output for input `x` (an impulse of unit area gives `gain * h(t)`).
    #[inline]
    pub fn tick(&mut self, x: f64) -> f64 {
        let y = self.a1 * self.y1 + self.a2 * self.y2 + self.b1 * self.x1;
        self.y2 = self.y1;
        self.y1 = y;
        self.x1 = x;
        y
    }

    pub fn reset(&mut self) {
        self.y1 = 0.0;
        self.y2 = 0.0;
        self.x1 = 0.0;
    }
}

/// A sum of independent modes: the output of a struck structure whose modes
/// are known (from a formula, a table in the book, or FEM).
#[derive(Clone, Debug, Default)]
pub struct ModalBank {
    resonators: Vec<Resonator>,
}

impl ModalBank {
    pub fn new(modes: &[Mode], sample_rate: f64) -> Self {
        Self { resonators: modes.iter().map(|m| Resonator::new(*m, sample_rate)).collect() }
    }

    pub fn len(&self) -> usize {
        self.resonators.len()
    }

    pub fn is_empty(&self) -> bool {
        self.resonators.is_empty()
    }

    /// The next output: every mode gets the same input; outputs add.
    #[inline]
    pub fn tick(&mut self, x: f64) -> f64 {
        self.resonators.iter_mut().map(|r| r.tick(x)).sum()
    }

    pub fn process(&mut self, input: &[f64], out: &mut [f64]) {
        for (x, y) in input.iter().zip(out.iter_mut()) {
            *y = self.tick(*x);
        }
    }

    pub fn reset(&mut self) {
        self.resonators.iter_mut().for_each(Resonator::reset);
    }
}
