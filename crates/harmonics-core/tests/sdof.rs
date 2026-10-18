//! `osc::Sdof` against F&R chapter 1: closed forms, an independent integrator,
//! energy, decay and the steady state of a driven oscillator.

use harmonics_core::analysis::sdof as cf;
use harmonics_core::drive::SineDrive;
use harmonics_core::{Damping, Sdof, SdofParams};
use std::f64::consts::PI;

const FS: f64 = 48_000.0;

fn max_abs_err(params: SdofParams, x0: f64, v0: f64, seconds: f64) -> f64 {
    let mut osc = Sdof::new(params, FS);
    osc.set_state(x0, v0);
    let xs = osc.free_response((seconds * FS) as usize);
    xs.iter()
        .enumerate()
        .map(|(n, x)| (x - cf::free_displacement(&params, x0, v0, n as f64 / FS)).abs())
        .fold(0.0, f64::max)
}

#[test]
fn underdamped_free_response_matches_eq_1_38() {
    let p = SdofParams::from_f0_q(440.0, 10.0, 0.01);
    assert_eq!(p.damping(), Damping::Under);
    assert!(max_abs_err(p, 1e-3, 0.0, 0.5) < 1e-14);
    assert!(max_abs_err(p, 0.0, 0.7, 0.5) < 1e-14);
}

#[test]
fn critical_free_response_matches_eq_1_40() {
    let m = 0.02;
    let w0 = 2.0 * PI * 50.0;
    let p = SdofParams::new(m, m * w0 * w0, 2.0 * m * w0); // alpha = omega0
    assert_eq!(p.damping(), Damping::Critical);
    assert!(max_abs_err(p, 1e-3, 0.0, 0.2) < 1e-15);
    // Just off critical: the series branch of the transition must stay accurate.
    let near = SdofParams::new(m, m * w0 * w0, 2.0 * m * w0 * (1.0 + 1e-7));
    assert!(max_abs_err(near, 1e-3, 0.2, 0.2) < 1e-13);
}

#[test]
fn overdamped_free_response_has_no_oscillation() {
    let p = SdofParams::from_f0_q(100.0, 0.1, 0.05);
    assert_eq!(p.damping(), Damping::Over);
    // Round-off grows like n * eps; 1e-12 of x0 leaves a wide margin (measured: 3e-17).
    assert!(max_abs_err(p, 1e-3, 0.0, 0.5) < 1e-15);
    let mut osc = Sdof::new(p, FS);
    osc.set_state(1e-3, 0.0);
    assert!(osc.free_response(24_000).iter().all(|x| *x > 0.0), "never crosses zero");
}

/// Independent check that does not share the matrix exponential: classical
/// RK4 with 64 sub-steps per sample on m x'' + R x' + K x = f.
#[test]
fn agrees_with_rk4_reference_under_a_changing_force() {
    let p = SdofParams::from_f0_q(220.0, 30.0, 0.003);
    let mut osc = Sdof::new(p, FS);
    let (mut x, mut v) = (0.0_f64, 0.0_f64);
    let sub = 64;
    let dt = 1.0 / FS / sub as f64;
    let accel = |x: f64, v: f64, f: f64| (f - p.r * v - p.k * x) / p.m;
    let mut worst: f64 = 0.0;
    for n in 0..4_800 {
        let f = if n < 1_000 { 0.5 } else { -0.2 * ((n as f64) * 0.01).sin() };
        osc.step(f);
        for _ in 0..sub {
            let (k1x, k1v) = (v, accel(x, v, f));
            let (k2x, k2v) = (v + 0.5 * dt * k1v, accel(x + 0.5 * dt * k1x, v + 0.5 * dt * k1v, f));
            let (k3x, k3v) = (v + 0.5 * dt * k2v, accel(x + 0.5 * dt * k2x, v + 0.5 * dt * k2v, f));
            let (k4x, k4v) = (v + dt * k3v, accel(x + dt * k3x, v + dt * k3v, f));
            x += dt / 6.0 * (k1x + 2.0 * k2x + 2.0 * k3x + k4x);
            v += dt / 6.0 * (k1v + 2.0 * k2v + 2.0 * k3v + k4v);
        }
        worst = worst.max((osc.x() - x).abs());
    }
    let scale = 0.5 / p.k; // static displacement of the first force
    assert!(worst < 1e-9 * scale, "worst error {worst:e} vs scale {scale:e}");
}

#[test]
fn energy_is_constant_without_loss_eq_1_31() {
    let p = SdofParams::new(0.01, 0.01 * (2.0 * PI * 440.0_f64).powi(2), 0.0);
    let mut osc = Sdof::new(p, FS);
    osc.set_state(1e-3, 0.0);
    let e0 = 0.5 * p.k * 1e-6;
    let mut worst: f64 = 0.0;
    for _ in 0..1_000_000 {
        osc.step(0.0);
        let (ep, ek) = osc.energy();
        worst = worst.max(((ep + ek) - e0).abs() / e0);
    }
    assert!(worst < 1e-9, "relative energy drift {worst:e}");
}

#[test]
fn amplitude_falls_to_1_over_e_in_one_decay_time_eq_1_39() {
    let p = SdofParams::from_f0_q(100.0, 10.0, 0.01);
    let tau = p.decay_time();
    assert!((tau - 10.0 / (PI * 100.0)).abs() < 1e-15); // tau = Q / (pi f0)
    // Successive positive peaks are one damped period apart and shrink by exp(-alpha Td).
    let mut osc = Sdof::new(p, FS);
    osc.set_state(1.0, 0.0);
    let xs = osc.free_response((7.0 * FS / 100.0) as usize);
    let peaks: Vec<f64> = (1..xs.len() - 1)
        .filter(|&i| xs[i] > xs[i - 1] && xs[i] >= xs[i + 1] && xs[i] > 0.0)
        .map(|i| xs[i])
        .collect();
    let td = 2.0 * PI / p.omega_d().unwrap();
    let ratio = (-p.alpha() * td).exp();
    for w in peaks.windows(2) {
        assert!((w[1] / w[0] - ratio).abs() < 2e-3, "peak ratio {} vs {}", w[1] / w[0], ratio);
    }
    // Fig. 1.14 (Q = 10): about 0.14 of the start after six cycles; exactly exp(-6 alpha Td).
    let after_six = (-p.alpha() * 6.0 * td).exp();
    assert!((after_six - 0.15).abs() < 0.01);
}

/// Least-squares amplitude and phase of `a sin(w t) + b cos(w t)` over the samples.
fn fit_sine(xs: &[f64], omega: f64, t0: f64) -> (f64, f64) {
    let (mut ss, mut sc, mut cc, mut xs_s, mut xs_c) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (n, x) in xs.iter().enumerate() {
        let t = t0 + n as f64 / FS;
        let (s, c) = (omega * t).sin_cos();
        ss += s * s;
        sc += s * c;
        cc += c * c;
        xs_s += x * s;
        xs_c += x * c;
    }
    let det = ss * cc - sc * sc;
    let a = (xs_s * cc - xs_c * sc) / det;
    let b = (xs_c * ss - xs_s * sc) / det;
    (a.hypot(b), b.atan2(a))
}

#[test]
fn driven_steady_state_matches_eq_1_60_and_1_65() {
    let p = SdofParams::from_f0_q(200.0, 20.0, 0.01);
    let force = 0.3;
    for drive_hz in [60.0, 180.0, 200.0, 230.0, 900.0] {
        let omega = 2.0 * PI * drive_hz;
        let mut osc = Sdof::new(p, FS);
        let mut drive = SineDrive::new(force, drive_hz, FS);
        let total = (2.0 * FS) as usize; // 2 s = 63 decay times: transient gone
        let tail = (0.5 * FS) as usize;
        let mut xs = Vec::with_capacity(tail);
        for n in 0..total {
            osc.step(drive.next_force());
            if n >= total - tail {
                xs.push(osc.x());
            }
        }
        // x[n] is the state at t = (n + 1) h.
        let t0 = (total - tail + 1) as f64 / FS;
        let (amp, phase) = fit_sine(&xs, omega, t0);
        let h = cf::receptance(&p, omega);
        let rel = (amp / (force * h.abs()) - 1.0).abs();
        assert!(rel < 1e-4, "{drive_hz} Hz amplitude, relative error {rel:e}");
        assert!((phase - h.arg()).abs() < 1e-4, "{drive_hz} Hz phase {phase} vs {}", h.arg());
    }
}

#[test]
fn resonance_gain_is_q_eq_1_64() {
    for q in [2.0, 10.0, 300.0] {
        let p = SdofParams::from_f0_q(150.0, q, 0.02);
        assert!((cf::amplitude_ratio(&p, p.omega0()) - q).abs() < 1e-9 * q);
        assert!((cf::receptance(&p, p.omega0()).arg() + PI / 2.0).abs() < 1e-12);
    }
}

#[test]
fn mobility_traces_a_circle_of_diameter_1_over_r() {
    let p = SdofParams::from_f0_q(150.0, 8.0, 0.02);
    for i in 1..200 {
        let y = cf::mobility(&p, p.omega0() * i as f64 / 50.0);
        let centre = harmonics_core::C64::new(0.5 / p.r, 0.0);
        assert!(((y - centre).abs() - 0.5 / p.r).abs() < 1e-12 / p.r);
    }
}

#[test]
fn step_force_without_loss_is_exact() {
    // A constant force is held exactly: x = F/K (1 - cos w0 t).
    let p = SdofParams::new(0.01, 1.0e4, 0.0);
    let mut osc = Sdof::new(p, FS);
    let f = 2.0;
    for n in 1..=48_000 {
        osc.step(f);
        let t = n as f64 / FS;
        let exact = f / p.k * (1.0 - (p.omega0() * t).cos());
        assert!((osc.x() - exact).abs() < 1e-14, "n = {n}");
    }
}
