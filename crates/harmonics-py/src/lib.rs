//! Python bindings of `harmonics-core` (module `harmonics_engine`).
//!
//! Notebooks and tests call the same Rust code that runs in the browser.
//! Sequences come back as Python lists; wrap them with `numpy.asarray`.

use harmonics_core::acoustics::{Air, Bore, Losses, Radiation};
use harmonics_core::analysis::resonance;
use harmonics_core::analysis::sdof as cf;
use harmonics_core::drive::SineDrive;
use harmonics_core::{Sdof, SdofParams};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

fn params(m: f64, k: f64, r: f64) -> PyResult<SdofParams> {
    if !(m > 0.0 && k > 0.0 && r >= 0.0) {
        return Err(PyValueError::new_err("need m > 0, K > 0, R >= 0"));
    }
    Ok(SdofParams::new(m, k, r))
}

/// Mass-spring-damper `m x'' + R x' + K x = f(t)` (F&R ch. 1), stepped at `sample_rate`.
#[pyclass(name = "Sdof")]
struct PySdof {
    inner: Sdof,
}

#[pymethods]
impl PySdof {
    #[new]
    fn new(m: f64, k: f64, r: f64, sample_rate: f64) -> PyResult<Self> {
        Ok(Self { inner: Sdof::new(params(m, k, r)?, sample_rate) })
    }

    /// Build from natural frequency `f0` (Hz), quality factor `q` and mass `m` (F&R Eq. 1.42).
    #[staticmethod]
    fn from_f0_q(f0: f64, q: f64, m: f64, sample_rate: f64) -> PyResult<Self> {
        let p = SdofParams::from_f0_q(f0, q, m);
        Ok(Self { inner: Sdof::new(params(p.m, p.k, p.r)?, sample_rate) })
    }

    /// `(m, K, R)`.
    #[getter]
    fn params(&self) -> (f64, f64, f64) {
        let p = self.inner.params();
        (p.m, p.k, p.r)
    }

    #[getter]
    fn x(&self) -> f64 {
        self.inner.x()
    }

    #[getter]
    fn v(&self) -> f64 {
        self.inner.v()
    }

    fn set_state(&mut self, x: f64, v: f64) {
        self.inner.set_state(x, v);
    }

    /// Advance one sample with `force` held over the step.
    fn step(&mut self, force: f64) {
        self.inner.step(force);
    }

    /// Potential and kinetic energy (F&R Eqs. 1.28-1.31).
    fn energy(&self) -> (f64, f64) {
        self.inner.energy()
    }

    /// `n` samples of the free displacement, the first at t = 0.
    fn free_response(&mut self, n: usize) -> Vec<f64> {
        self.inner.free_response(n)
    }

    /// Displacement after each step, for a force sequence (one value per sample).
    fn process(&mut self, force: Vec<f64>) -> Vec<f64> {
        let mut out = vec![0.0; force.len()];
        self.inner.process(&force, &mut out);
        out
    }

    /// Displacement after each of `n` steps under `amplitude * sin(2 pi frequency t)`,
    /// switched on at t = 0 (F&R Fig. 1.15).
    fn drive_sine(&mut self, amplitude: f64, frequency: f64, n: usize) -> Vec<f64> {
        let mut drive = SineDrive::new(amplitude, frequency, self.inner.sample_rate());
        (0..n)
            .map(|_| {
                self.inner.step(drive.next_force());
                self.inner.x()
            })
            .collect()
    }
}

/// Free displacement from `x0`, `v0` at times `t` (closed form, F&R Eqs. 1.38-1.40).
#[pyfunction]
fn free_displacement(m: f64, k: f64, r: f64, x0: f64, v0: f64, t: Vec<f64>) -> PyResult<Vec<f64>> {
    let p = params(m, k, r)?;
    Ok(t.iter().map(|&ti| cf::free_displacement(&p, x0, v0, ti)).collect())
}

/// Steady-state x/F at angular frequencies `omega`: (magnitude, phase) (F&R Eqs. 1.60, 1.65).
#[pyfunction]
fn receptance(m: f64, k: f64, r: f64, omega: Vec<f64>) -> PyResult<(Vec<f64>, Vec<f64>)> {
    let p = params(m, k, r)?;
    Ok(omega.iter().map(|&w| cf::receptance(&p, w)).map(|h| (h.abs(), h.arg())).unzip())
}

/// Mechanical impedance Z = R + j(omega m - K/omega): (real, imaginary) (F&R Eq. 1.62).
#[pyfunction]
fn impedance(m: f64, k: f64, r: f64, omega: Vec<f64>) -> PyResult<(Vec<f64>, Vec<f64>)> {
    let p = params(m, k, r)?;
    Ok(omega.iter().map(|&w| cf::impedance(&p, w)).map(|z| (z.re, z.im)).unzip())
}

fn radiation(name: &str) -> PyResult<Radiation> {
    match name {
        "closed" => Ok(Radiation::Closed),
        "open" => Ok(Radiation::Open),
        "unflanged" => Ok(Radiation::Unflanged),
        "flanged" => Ok(Radiation::Flanged),
        _ => Err(PyValueError::new_err("radiation: closed, open, unflanged or flanged")),
    }
}

fn losses(on: bool) -> Losses {
    if on { Losses::Keefe } else { Losses::None }
}

/// Air at `temperature`, or explicit properties (rho, c, eta, gamma, nu) to match another tool.
fn make_air(temperature: f64, air: Option<(f64, f64, f64, f64, f64)>) -> Air {
    match air {
        Some((rho, c, eta, gamma, nu)) => Air { temperature_c: temperature, rho, c, eta, gamma, nu },
        None => Air::at(temperature),
    }
}

/// A bore of cylindrical and conical segments (F&R ch. 8). Radii and lengths in metres.
#[pyclass(name = "Bore")]
#[derive(Clone)]
struct PyBore {
    inner: Bore,
}

#[pymethods]
impl PyBore {
    #[staticmethod]
    fn cylinder(length: f64, radius: f64) -> Self {
        Self { inner: Bore::cylinder(length, radius) }
    }

    #[staticmethod]
    fn cone(length: f64, r_in: f64, r_out: f64) -> Self {
        Self { inner: Bore::cone(length, r_in, r_out) }
    }

    #[staticmethod]
    #[pyo3(signature = (length, r_in, r_out, n=400))]
    fn exponential(length: f64, r_in: f64, r_out: f64, n: usize) -> Self {
        Self { inner: Bore::exponential(length, r_in, r_out, n) }
    }

    #[staticmethod]
    #[pyo3(signature = (length, r_in, r_out, epsilon, n=400))]
    fn bessel(length: f64, r_in: f64, r_out: f64, epsilon: f64, n: usize) -> Self {
        Self { inner: Bore::bessel(length, r_in, r_out, epsilon, n) }
    }

    /// Piecewise-linear profile through (x, r) points.
    #[staticmethod]
    fn from_points(points: Vec<(f64, f64)>) -> Self {
        Self { inner: Bore::from_points(&points) }
    }

    /// This bore followed by `other`.
    fn then(&self, other: &PyBore) -> Self {
        Self { inner: self.inner.clone().then(other.inner.clone()) }
    }

    fn subdivided(&self, max_len: f64) -> Self {
        Self { inner: self.inner.subdivided(max_len) }
    }

    #[getter]
    fn length(&self) -> f64 {
        self.inner.length()
    }

    /// (x, r_in, r_out, length) of every segment.
    fn segments(&self) -> Vec<(f64, f64, f64)> {
        self.inner.segments.iter().map(|s| (s.length, s.r_in, s.r_out)).collect()
    }

    /// Input impedance at frequencies `freqs` (Hz): (real, imaginary) in Pa s / m^3.
    #[pyo3(signature = (freqs, radiation="unflanged", wall_losses=true, temperature=20.0, air=None))]
    fn input_impedance(&self, freqs: Vec<f64>, radiation: &str, wall_losses: bool, temperature: f64, air: Option<(f64, f64, f64, f64, f64)>) -> PyResult<(Vec<f64>, Vec<f64>)> {
        let (air, rad, los) = (make_air(temperature, air), self::radiation(radiation)?, losses(wall_losses));
        Ok(freqs
            .iter()
            .map(|&f| self.inner.input_impedance(&air, los, rad, 2.0 * std::f64::consts::PI * f))
            .map(|z| (z.re, z.im))
            .unzip())
    }

    /// Impedance maxima (frequency, |Z|, Q) between f_lo and f_hi.
    #[pyo3(signature = (f_lo, f_hi, radiation="unflanged", wall_losses=true, temperature=20.0, n=4000, air=None))]
    fn impedance_peaks(&self, f_lo: f64, f_hi: f64, radiation: &str, wall_losses: bool, temperature: f64, n: usize, air: Option<(f64, f64, f64, f64, f64)>) -> PyResult<Vec<(f64, f64, f64)>> {
        let (air, rad, los) = (make_air(temperature, air), self::radiation(radiation)?, losses(wall_losses));
        let w = 2.0 * std::f64::consts::PI;
        Ok(resonance::peaks(|f| self.inner.input_impedance(&air, los, rad, w * f).abs(), f_lo, f_hi, n)
            .into_iter()
            .map(|p| (p.frequency, p.magnitude, p.q))
            .collect())
    }

    /// Pressure and flow along the bore for unit input flow: (x, |p|, arg p, |U|, arg U).
    #[pyo3(signature = (freq, radiation="unflanged", wall_losses=true, temperature=20.0, per_segment=8, air=None))]
    fn field(&self, freq: f64, radiation: &str, wall_losses: bool, temperature: f64, per_segment: usize, air: Option<(f64, f64, f64, f64, f64)>) -> PyResult<Vec<(f64, f64, f64, f64, f64)>> {
        let (air, rad, los) = (make_air(temperature, air), self::radiation(radiation)?, losses(wall_losses));
        Ok(self
            .inner
            .field(&air, los, rad, 2.0 * std::f64::consts::PI * freq, per_segment)
            .into_iter()
            .map(|(x, p, u)| (x, p.abs(), p.arg(), u.abs(), u.arg()))
            .collect())
    }

    /// Far-field pressure at 1 m per unit input flow impulse, n samples at fs.
    #[pyo3(signature = (fs, n, radiation="unflanged", wall_losses=true, temperature=20.0, air=None))]
    fn radiated_impulse_response(&self, fs: f64, n: usize, radiation: &str, wall_losses: bool, temperature: f64, air: Option<(f64, f64, f64, f64, f64)>) -> PyResult<Vec<f64>> {
        let (air, rad, los) = (make_air(temperature, air), self::radiation(radiation)?, losses(wall_losses));
        Ok(self.inner.radiated_impulse_response(&air, los, rad, fs, n))
    }

    /// Reflection function r(t) at the input (F&R Eqs. 8.77-8.82), n samples at fs.
    #[pyo3(signature = (fs, n, radiation="unflanged", wall_losses=true, temperature=20.0, air=None))]
    fn reflection_function(&self, fs: f64, n: usize, radiation: &str, wall_losses: bool, temperature: f64, air: Option<(f64, f64, f64, f64, f64)>) -> PyResult<Vec<f64>> {
        let (air, rad, los) = (make_air(temperature, air), self::radiation(radiation)?, losses(wall_losses));
        Ok(self.inner.reflection_function(&air, los, rad, fs, n))
    }
}

/// Air properties at a temperature: (rho, c, eta, gamma, nu).
#[pyfunction]
fn air(temperature: f64) -> (f64, f64, f64, f64, f64) {
    let a = Air::at(temperature);
    (a.rho, a.c, a.eta, a.gamma, a.nu)
}

/// Wall-loss propagation in a tube (F&R Eqs. 8.10-8.15): (r_v, alpha 1/m, v/c, Re z, Im z) per frequency.
#[pyfunction]
#[pyo3(signature = (freqs, radius, temperature=26.85))]
fn propagation(freqs: Vec<f64>, radius: f64, temperature: f64) -> Vec<(f64, f64, f64, f64, f64)> {
    let a = Air::at(temperature);
    freqs
        .iter()
        .map(|&f| {
            let w = 2.0 * std::f64::consts::PI * f;
            let (g, z) = harmonics_core::acoustics::losses::propagation(&a, Losses::Keefe, w, radius);
            (a.r_v(w, radius), g.re, w / g.im / a.c, z.re, z.im)
        })
        .collect()
}

/// Radiation impedance Z / (rho c / S) at ka values for an end type: (real, imaginary).
#[pyfunction]
fn radiation_impedance(ka: Vec<f64>, kind: &str) -> PyResult<(Vec<f64>, Vec<f64>)> {
    let (a, r) = (Air::at(20.0), 0.01);
    let rad = radiation(kind)?;
    let z0 = a.rho_c() / (std::f64::consts::PI * r * r);
    Ok(ka
        .iter()
        .map(|&x| match rad.load(&a, x / r * a.c, r) {
            harmonics_core::acoustics::Load::Impedance(z) => (z.re / z0, z.im / z0),
            harmonics_core::acoustics::Load::Infinite => (f64::INFINITY, f64::INFINITY),
        })
        .unzip())
}

#[pyfunction]
fn bessel_j1(x: Vec<f64>) -> Vec<f64> {
    x.into_iter().map(harmonics_core::special::bessel_j1).collect()
}

#[pyfunction]
fn struve_h1(x: Vec<f64>) -> Vec<f64> {
    x.into_iter().map(harmonics_core::special::struve_h1).collect()
}

#[pymodule]
fn harmonics_engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PySdof>()?;
    m.add_class::<PyBore>()?;
    m.add_function(wrap_pyfunction!(air, m)?)?;
    m.add_function(wrap_pyfunction!(propagation, m)?)?;
    m.add_function(wrap_pyfunction!(radiation_impedance, m)?)?;
    m.add_function(wrap_pyfunction!(bessel_j1, m)?)?;
    m.add_function(wrap_pyfunction!(struve_h1, m)?)?;
    m.add_function(wrap_pyfunction!(free_displacement, m)?)?;
    m.add_function(wrap_pyfunction!(receptance, m)?)?;
    m.add_function(wrap_pyfunction!(impedance, m)?)?;
    Ok(())
}
