//! Single-degree-of-freedom oscillator: mass `m`, spring `K`, viscous
//! resistance `R`, driven by a force `f(t)` (F&R sections 1.1-1.8).
//!
//! Equation of motion (F&R Eq. 1.57):
//!
//! ```text
//! m x'' + R x' + K x = f(t),   alpha = R / 2m,   omega0^2 = K / m
//! ```
//!
//! Numerical method: the exact discrete state transition of this linear
//! system. For the state `s = [x, v]` and a force held constant over each step
//! of length `h` (zero-order hold),
//!
//! ```text
//! s[n+1] = Phi s[n] + Gamma f[n],   Phi = exp(A h),   Gamma = A^-1 (Phi - I) B
//! ```
//!
//! The free response is therefore exact to round-off for every damping regime
//! (F&R Eqs. 1.36-1.40), with no stability limit on `h`. A force that really is
//! piecewise constant (a step, a gated DC push) is also integrated exactly.

/// Physical parameters of a mass-spring-damper, in SI units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdofParams {
    /// Mass `m` in kg.
    pub m: f64,
    /// Spring constant `K` in N/m. Must be positive.
    pub k: f64,
    /// Mechanical resistance `R` in N s/m (F&R p. 10). Zero means no loss.
    pub r: f64,
}

/// Damping regime (F&R p. 11, Fig. 1.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damping {
    /// `alpha < omega0`: decaying oscillation at `omega_d` (Eq. 1.36).
    Under,
    /// `alpha = omega0`: fastest return without oscillation (Eq. 1.40).
    Critical,
    /// `alpha > omega0`: slow return without oscillation.
    Over,
}

impl SdofParams {
    pub fn new(m: f64, k: f64, r: f64) -> Self {
        assert!(m > 0.0 && k > 0.0 && r >= 0.0, "need m > 0, K > 0, R >= 0");
        Self { m, k, r }
    }

    /// Parameters from the natural frequency `f0` (Hz), quality factor `q` and
    /// mass `m`: `K = m omega0^2` and `R = m omega0 / Q` (from F&R Eq. 1.42,
    /// `Q = omega0 / 2 alpha`). Use `q = f64::INFINITY` for no loss.
    pub fn from_f0_q(f0: f64, q: f64, m: f64) -> Self {
        let w0 = 2.0 * std::f64::consts::PI * f0;
        Self::new(m, m * w0 * w0, m * w0 / q)
    }

    /// Natural angular frequency `omega0 = sqrt(K/m)` (F&R Eq. 1.2).
    pub fn omega0(&self) -> f64 {
        (self.k / self.m).sqrt()
    }

    /// Natural frequency `f0` in Hz.
    pub fn f0(&self) -> f64 {
        self.omega0() / (2.0 * std::f64::consts::PI)
    }

    /// Damping constant `alpha = R / 2m` (F&R Eq. 1.32).
    pub fn alpha(&self) -> f64 {
        self.r / (2.0 * self.m)
    }

    /// Quality factor `Q = omega0 / 2 alpha = K / (R omega0)` (F&R Eq. 1.42).
    pub fn q(&self) -> f64 {
        self.omega0() / (2.0 * self.alpha())
    }

    /// Decay time `tau = 1 / alpha` of the amplitude, to 1/e (F&R Eq. 1.39).
    pub fn decay_time(&self) -> f64 {
        1.0 / self.alpha()
    }

    /// Damped angular frequency `omega_d = sqrt(omega0^2 - alpha^2)` (F&R Eq. 1.34),
    /// or `None` when the system does not oscillate.
    pub fn omega_d(&self) -> Option<f64> {
        let d = self.omega0().powi(2) - self.alpha().powi(2);
        (d > 0.0).then(|| d.sqrt())
    }

    /// Damping regime. `alpha` within a relative `1e-9` of `omega0` counts as critical.
    pub fn damping(&self) -> Damping {
        let (a, w0) = (self.alpha(), self.omega0());
        if (a - w0).abs() <= 1e-9 * w0 {
            Damping::Critical
        } else if a < w0 {
            Damping::Under
        } else {
            Damping::Over
        }
    }
}

/// `(e^{-alpha h} C, e^{-alpha h} S)`, where `C` and `S` are the even and odd
/// parts of `exp(A h)` around `-alpha`: `C = cosh(beta h)`, `S = sinh(beta h)/beta`
/// with `beta^2 = q = alpha^2 - omega0^2`. For `q < 0` these become `cos` and
/// `sin/omega_d`; near `q = 0` (critical damping) we use the Taylor series.
/// The overdamped branch avoids overflow by combining the exponentials first.
fn decayed_even_odd(alpha: f64, q: f64, h: f64) -> (f64, f64) {
    let z = q * h * h;
    if z.abs() < 1e-6 {
        let e = (-alpha * h).exp();
        let c = 1.0 + z / 2.0 + z * z / 24.0 + z * z * z / 720.0;
        let s = h * (1.0 + z / 6.0 + z * z / 120.0 + z * z * z / 5040.0);
        (e * c, e * s)
    } else if q > 0.0 {
        let b = q.sqrt();
        let ep = ((b - alpha) * h).exp();
        let em = (-(b + alpha) * h).exp();
        ((ep + em) / 2.0, (ep - em) / (2.0 * b))
    } else {
        let w = (-q).sqrt();
        let e = (-alpha * h).exp();
        (e * (w * h).cos(), e * (w * h).sin() / w)
    }
}

/// Exact one-step transition of the state `[x, v]` over a time `h`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    pub phi: [[f64; 2]; 2],
    pub gamma: [f64; 2],
}

impl Transition {
    pub fn new(p: &SdofParams, h: f64) -> Self {
        let w0sq = p.k / p.m;
        let a = p.alpha();
        let (ec, es) = decayed_even_odd(a, a * a - w0sq, h);
        // exp(A h) = e^{-alpha h} [C I + S (A + alpha I)],  A + alpha I = [[alpha, 1], [-w0^2, -alpha]]
        let phi = [[ec + a * es, es], [-w0sq * es, ec - a * es]];
        // Gamma = A^-1 (Phi - I) B with B = [0, 1/m] and A^-1 = [[-2 alpha, -1], [w0^2, 0]] / w0^2
        let gamma = [(1.0 - phi[1][1] - 2.0 * a * phi[0][1]) / p.k, phi[0][1] / p.m];
        Self { phi, gamma }
    }
}

/// A mass-spring-damper that advances one sample at a time.
#[derive(Clone, Debug)]
pub struct Sdof {
    params: SdofParams,
    h: f64,
    tr: Transition,
    x: f64,
    v: f64,
}

impl Sdof {
    /// A resting oscillator stepped at `sample_rate` (Hz).
    pub fn new(params: SdofParams, sample_rate: f64) -> Self {
        let h = 1.0 / sample_rate;
        Self { params, h, tr: Transition::new(&params, h), x: 0.0, v: 0.0 }
    }

    pub fn params(&self) -> SdofParams {
        self.params
    }

    /// Change `m`, `K`, `R`. The state (`x`, `v`) is kept, so changes are smooth.
    pub fn set_params(&mut self, params: SdofParams) {
        self.params = params;
        self.tr = Transition::new(&params, self.h);
    }

    pub fn sample_rate(&self) -> f64 {
        1.0 / self.h
    }

    /// Set displacement and velocity, for example to "pluck" the mass.
    pub fn set_state(&mut self, x: f64, v: f64) {
        self.x = x;
        self.v = v;
    }

    /// The exact one-step transition: next state = phi [x, v] + gamma force.
    pub fn transition(&self) -> &Transition {
        &self.tr
    }

    /// Displacement `x` in m.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Velocity `v = x'` in m/s.
    pub fn v(&self) -> f64 {
        self.v
    }

    /// Acceleration `x'' = (f - R v - K x) / m` for the current state and force `f`.
    pub fn acceleration(&self, force: f64) -> f64 {
        (force - self.params.r * self.v - self.params.k * self.x) / self.params.m
    }

    /// Potential and kinetic energy `(K x^2 / 2, m v^2 / 2)` in J (F&R Eqs. 1.28-1.31).
    pub fn energy(&self) -> (f64, f64) {
        (0.5 * self.params.k * self.x * self.x, 0.5 * self.params.m * self.v * self.v)
    }

    /// Advance one sample with the force `force` (N) held over the step.
    #[inline]
    pub fn step(&mut self, force: f64) {
        let [[p00, p01], [p10, p11]] = self.tr.phi;
        let [g0, g1] = self.tr.gamma;
        let (x, v) = (self.x, self.v);
        self.x = p00 * x + p01 * v + g0 * force;
        self.v = p10 * x + p11 * v + g1 * force;
    }

    /// Advance `force.len()` samples; write the displacement after each step.
    pub fn process(&mut self, force: &[f64], x_out: &mut [f64]) {
        for (f, out) in force.iter().zip(x_out.iter_mut()) {
            self.step(*f);
            *out = self.x;
        }
    }

    /// Free response from the current state: `n` displacement samples, the
    /// first one at `t = 0` (before any step).
    pub fn free_response(&mut self, n: usize) -> Vec<f64> {
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(self.x);
            self.step(0.0);
        }
        out
    }
}
