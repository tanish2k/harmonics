//! Python bindings of `harmonics-core` (module `harmonics_engine`).
//!
//! Notebooks and tests call the same Rust code that runs in the browser.
//! Sequences come back as Python lists; wrap them with `numpy.asarray`.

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

#[pymodule]
fn harmonics_engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PySdof>()?;
    m.add_function(wrap_pyfunction!(free_displacement, m)?)?;
    m.add_function(wrap_pyfunction!(receptance, m)?)?;
    m.add_function(wrap_pyfunction!(impedance, m)?)?;
    Ok(())
}
