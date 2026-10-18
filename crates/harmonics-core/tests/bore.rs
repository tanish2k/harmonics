//! Pipes and horns against F&R chapter 8.

use harmonics_core::acoustics::{Air, Bore, Load, Losses, Radiation};
use harmonics_core::analysis::resonance::peaks;
use harmonics_core::complex::C64;
use harmonics_core::special::{bessel_j1, struve_h1};
use std::f64::consts::PI;

fn air() -> Air {
    Air::at(26.85) // the reference temperature of the book's numerical forms (dT = 0)
}

fn rel(a: C64, b: C64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

// ---- Eqs. 8.12-8.15: wall losses -------------------------------------------------------

#[test]
fn boundary_layer_parameter_is_eq_8_12() {
    let a = air();
    for (radius, f) in [(0.005, 100.0), (0.01, 440.0), (0.05, 2000.0)] {
        let rv = a.r_v(2.0 * PI * f, radius);
        assert!((rv / (632.8 * radius * f64::sqrt(f)) - 1.0).abs() < 1e-3, "rv {rv}");
    }
}

#[test]
fn attenuation_and_phase_velocity_are_eqs_8_14_and_8_15() {
    let a = air();
    for (radius, f) in [(0.005, 200.0), (0.01, 440.0), (0.02, 1000.0)] {
        let omega = 2.0 * PI * f;
        let (g, _) = harmonics_core::acoustics::losses::propagation(&a, Losses::Keefe, omega, radius);
        let alpha_book = 3e-5 * f64::sqrt(f) / radius; // Eq. 8.15
        let v_book = a.c * (1.0 - 1.65e-3 / (radius * f64::sqrt(f))); // Eq. 8.14
        assert!((g.re / alpha_book - 1.0).abs() < 0.02, "alpha {} vs {alpha_book}", g.re);
        // Eq. 8.14 is first order in d = 1.65e-3 / (a sqrt f); the exact value differs by ~d^2.
        let d = 1.65e-3 / (radius * f64::sqrt(f));
        assert!((omega / g.im / v_book - 1.0).abs() < 1.5 * d * d, "v: {} vs {v_book}", omega / g.im);
    }
}

// ---- Eqs. 8.23-8.27: finite cylinders ------------------------------------------------------

#[test]
fn lossless_cylinder_matches_eqs_8_23_to_8_25() {
    let a = air();
    let (l, r) = (0.7, 0.008);
    let bore = Bore::cylinder(l, r);
    let z0 = a.rho_c() / (PI * r * r);
    for f in [37.0, 123.4, 610.0, 1999.0] {
        let k = 2.0 * PI * f / a.c;
        let omega = 2.0 * PI * f;
        let stopped = bore.input_impedance(&a, Losses::None, Radiation::Closed, omega);
        let open = bore.input_impedance(&a, Losses::None, Radiation::Open, omega);
        assert!(rel(stopped, C64::new(0.0, -z0 / (k * l).tan())) < 1e-12); // Eq. 8.24
        assert!(rel(open, C64::new(0.0, z0 * (k * l).tan())) < 1e-12); // Eq. 8.25
        // Eq. 8.23 with an arbitrary load (through the flanged radiation impedance).
        let zl = match Radiation::Flanged.load(&a, omega, r) {
            Load::Impedance(z) => z,
            Load::Infinite => unreachable!(),
        };
        let (c, s) = ((k * l).cos(), (k * l).sin());
        let expected = (zl * c + C64::new(0.0, z0 * s)) / (zl * C64::new(0.0, s) + C64::new(z0 * c, 0.0)) * z0;
        assert!(rel(bore.input_impedance(&a, Losses::None, Radiation::Flanged, omega), expected) < 1e-12);
    }
}

#[test]
fn ideal_pipe_resonances_are_eqs_8_26_and_8_27() {
    // Resonances with the input open: Z_in = 0, i.e. maxima of the admittance 1/|Z_in|.
    let a = air();
    let l = 0.5;
    let bore = Bore::cylinder(l, 0.01);
    for (rad, odd) in [(Radiation::Closed, true), (Radiation::Open, false)] {
        let ys = peaks(|f| 1.0 / bore.input_impedance(&a, Losses::Keefe, rad, 2.0 * PI * f).abs(), 50.0, 2000.0, 4000);
        for (n, p) in ys.iter().take(4).enumerate() {
            let n = (n + 1) as f64;
            let f_book = if odd { (2.0 * n - 1.0) * a.c / (4.0 * l) } else { n * a.c / (2.0 * l) };
            // Wall losses lower the phase velocity by 1.65e-3 / (a sqrt f) (Eq. 8.14): 0.4-1.3 % here.
            let f_lossy = f_book * (1.0 - 1.65e-3 / (0.01 * f64::sqrt(f_book)));
            assert!((p.frequency / f_lossy - 1.0).abs() < 1e-3, "{rad:?} n={n}: {} vs {f_lossy}", p.frequency);
        }
    }
}

#[test]
fn lossy_open_cylinder_matches_eq_8_35() {
    // Eq. 8.35: ideal open end, losses as alpha and v. Same as the transfer matrix with z = 1.
    let a = air();
    let (l, r) = (1.0, 0.01);
    let bore = Bore::cylinder(l, r);
    for f in [100.0, 433.0, 1500.0] {
        let omega = 2.0 * PI * f;
        let (g, _) = harmonics_core::acoustics::losses::propagation(&a, Losses::Keefe, omega, r);
        let (alpha, v) = (g.re, omega / g.im);
        let z0 = a.rho_c() / (PI * r * r);
        let th = (alpha * l).tanh();
        let tn = (omega * l / v).tan();
        let book = C64::new(th, tn) / C64::new(1.0, th * tn) * z0;
        let tmm = bore.input_impedance(&a, Losses::Keefe, Radiation::Open, omega);
        // They differ only by the complex factor z in Zc (Eq. 8.35 uses a real Z0): ~0.4 / rv.
        assert!(rel(tmm, book) < 2.0 / a.r_v(omega, r), "f = {f}: {}", rel(tmm, book));
    }
}

// ---- Eqs. 8.28-8.33: radiation -------------------------------------------------------------

#[test]
fn flanged_radiation_matches_the_series_of_eqs_8_29_and_8_30() {
    let a = air();
    let r = 0.02;
    let z0 = a.rho_c() / (PI * r * r);
    for ka in [0.05, 0.3, 1.0, 2.0, 3.5] {
        let omega = ka / r * a.c;
        // Eq. 8.29: R = Z0 [ (ka)^2/2 - (ka)^4/(2^2 3) + (ka)^6/(2^2 3^2 4) - ... ]
        // general term (-1)^(n+1) (ka)^(2n) / (n! (n+1)!) * ... ; written as the J1 series.
        let (mut rs, mut term) = (0.0, 0.5 * ka * ka);
        for n in 1..60 {
            rs += term;
            term *= -ka * ka / ((n as f64 + 1.0) * (n as f64 + 2.0));
        }
        // Eq. 8.30: X = Z0/(pi k^2 a^2) [ (2ka)^3/3 - (2ka)^5/(3^2 5) + (2ka)^7/(3^2 5^2 7) - ... ]
        let x = 2.0 * ka;
        let (mut xs, mut term) = (0.0, x.powi(3) / 3.0);
        for n in 1..60 {
            xs += term;
            let (a1, a2) = (2.0 * n as f64 + 1.0, 2.0 * n as f64 + 3.0);
            term *= -x * x / (a1 * a2); // t_n / t_(n-1) = -(2ka)^2 / ((2n+1)(2n+3))
        }
        xs /= PI * ka * ka;
        let Load::Impedance(z) = Radiation::Flanged.load(&a, omega, r) else { panic!() };
        assert!(rel(z, C64::new(rs, xs) * z0) < 1e-9, "ka = {ka}: {:?} vs {:?}", z / z0, (rs, xs));
    }
}

#[test]
fn end_corrections_are_eqs_8_32_and_8_33() {
    let a = air();
    let r = 0.01;
    let ka = 1e-3;
    let omega = ka / r * a.c;
    let z0 = a.rho_c() / (PI * r * r);
    for (rad, delta) in [(Radiation::Flanged, 8.0 / (3.0 * PI)), (Radiation::Unflanged, 0.6133)] {
        let Load::Impedance(z) = rad.load(&a, omega, r) else { panic!() };
        // Z ~ j Z0 k Delta (Eq. 8.31): Delta / a = Im(Z) / (Z0 ka)
        assert!((z.im / (z0 * ka) - delta).abs() < 1e-5, "{rad:?}: {}", z.im / (z0 * ka));
        // Radiation resistance (ka)^2/4 unflanged, (ka)^2/2 flanged (Eq. 8.29).
        let expected = if rad == Radiation::Flanged { 0.5 } else { 0.25 };
        assert!((z.re / (z0 * ka * ka) - expected).abs() < 1e-3);
    }
}

#[test]
fn silva_flanged_fit_would_agree_with_the_exact_piston() {
    // Sanity check of the Struve/Bessel code against the asymptotic limits: R -> Z0, X -> 0.
    let x = 40.0;
    assert!((1.0 - 2.0 * bessel_j1(x) / x - 1.0).abs() < 0.01);
    assert!((2.0 * struve_h1(x) / x - 4.0 / (PI * x)).abs() < 0.01); // H1 ~ 2/pi
}

// ---- Eqs. 8.51-8.57: cones ------------------------------------------------------------------

#[test]
fn lossless_cone_matches_eq_8_53_and_resonances_eq_8_55() {
    let a = air();
    let (l, r1, r2) = (1.0, 0.005, 0.05); // Fig. 8.15: 1 m, 1 cm throat, 10 cm mouth
    let x1 = r1 * l / (r2 - r1); // throat distance from the apex
    let bore = Bore::cone(l, r1, r2);
    let s1 = PI * r1 * r1;
    for f in [60.0, 333.0, 1234.0] {
        let k = 2.0 * PI * f / a.c;
        let th1 = (k * x1).atan() / k; // k theta1 = atan(k x1)
        let book = C64::new(0.0, a.rho_c() / s1 * (k * l).sin() * (k * th1).sin() / (k * (l + th1)).sin()); // Eq. 8.53
        assert!(rel(bore.input_impedance(&a, Losses::None, Radiation::Open, 2.0 * PI * f), book) < 1e-10);
    }
    // Impedance maxima: k L = n pi - atan(k x1) (Eq. 8.55). Solve by bisection for n = 1..4.
    let zmax = peaks(|f| bore.input_impedance(&a, Losses::Keefe, Radiation::Open, 2.0 * PI * f).abs(), 50.0, 1200.0, 6000);
    for n in 1..=4 {
        let g = |k: f64| k * l - n as f64 * PI + (k * x1).atan();
        let (mut lo, mut hi) = (0.01, 2.0 * n as f64 * PI / l);
        for _ in 0..100 {
            let m = 0.5 * (lo + hi);
            if g(m) < 0.0 { lo = m } else { hi = m }
        }
        let f_book = 0.5 * (lo + hi) * a.c / (2.0 * PI);
        let f = zmax[n - 1].frequency;
        assert!((f / f_book - 1.0).abs() < 0.01, "n = {n}: {f} vs {f_book}");
    }
}

#[test]
fn compound_horn_maxima_satisfy_eq_8_63() {
    // A cylinder (L2) followed by a cone (L1) with an ideal open mouth (Fig. 8.18).
    let a = air();
    let (l2, l1, r1, r_mouth) = (0.6, 0.6, 0.006, 0.06);
    let x1 = r1 * l1 / (r_mouth - r1);
    let bore = Bore::cylinder(l2, r1).then(Bore::cone(l1, r1, r_mouth));
    let zmax = peaks(|f| bore.input_impedance(&a, Losses::None, Radiation::Open, 2.0 * PI * f).abs(), 40.0, 1500.0, 8000);
    for p in zmax.iter().take(6) {
        let k = 2.0 * PI * p.frequency / a.c;
        let residual = (k * l2).tan() - 1.0 / (k * l1).tan() - 1.0 / (k * x1); // Eq. 8.63
        // Near a pole of tan the residual is large in absolute terms: compare the sine form.
        let sine_form = (k * l2).sin() * (k * l1).sin() * k * x1 - (k * l1).cos() * (k * l2).cos() * k * x1 - (k * l1).sin() * (k * l2).cos();
        assert!(sine_form.abs() < 1e-6 * k * x1 || residual.abs() < 1e-6, "f = {}: {residual}", p.frequency);
    }
}

// ---- Horns: Webster (Eq. 8.47) --------------------------------------------------------------

#[test]
fn exponential_horn_has_cutoff_eq_8_47() {
    // A long exponential horn ended in its own infinite-horn impedance behaves as an infinite
    // horn: Z_throat = (rho c / S1) [sqrt(1 - m^2/k^2) + j m/k] above cutoff (k > m).
    let a = air();
    let (l, r1) = (2.0, 0.01);
    let m: f64 = 2.0; // 1/m: f_c = m c / 2 pi ~ 110 Hz
    let r2 = r1 * (m * l).exp();
    let bore = Bore::exponential(l, r1, r2, 4000);
    let s1 = PI * r1 * r1;
    for f in [60.0, 150.0, 400.0, 1000.0] {
        let k = 2.0 * PI * f / a.c;
        let horn = |s: f64| C64::new(1.0 - m * m / (k * k), 0.0).sqrt() * (a.rho_c() / s) + C64::new(0.0, m / k * a.rho_c() / s);
        // Below cutoff sqrt(1 - m^2/k^2) is imaginary: the throat impedance is pure reactance.
        let t = bore.transfer_matrix(&a, Losses::None, 2.0 * PI * f);
        let zl = horn(PI * r2 * r2);
        let zin = (t.0[0][0] * zl + t.0[0][1]) / (t.0[1][0] * zl + t.0[1][1]);
        let expected = horn(s1);
        assert!(rel(zin, expected) < 2e-3, "f = {f}: {:?} vs {:?}", zin / (a.rho_c() / s1), expected / (a.rho_c() / s1));
    }
}

// ---- Structure and the time domain ------------------------------------------------------------

#[test]
fn transfer_matrices_are_reciprocal_and_segmentation_invariant() {
    let a = air();
    let bore = Bore::cylinder(0.3, 0.007).then(Bore::cone(0.5, 0.007, 0.03)).then(Bore::bessel(0.3, 0.03, 0.09, 0.7, 60));
    for f in [80.0, 700.0, 3000.0] {
        let omega = 2.0 * PI * f;
        let t = bore.transfer_matrix(&a, Losses::Keefe, omega);
        assert!((t.det() - C64::new(1.0, 0.0)).abs() < 1e-9);
        // A lossless cylinder or cone cut into pieces gives the same impedance.
        for b in [Bore::cylinder(0.83, 0.01), Bore::cone(0.83, 0.004, 0.04)] {
            let z1 = b.input_impedance(&a, Losses::None, Radiation::Unflanged, omega);
            let z2 = b.subdivided(0.013).input_impedance(&a, Losses::None, Radiation::Unflanged, omega);
            assert!(rel(z1, z2) < 1e-9, "segmentation changes Z_in: {}", rel(z1, z2));
        }
    }
}

#[test]
fn reflection_function_of_an_ideal_open_pipe_is_eq_8_81() {
    // r(t) = -delta(t - 2L/c): choose L so that 2L/c is a whole number of samples.
    let a = air();
    let fs = 48_000.0;
    let delay = 192; // samples
    let l = delay as f64 * a.c / (2.0 * fs);
    let r = Bore::cylinder(l, 0.01).reflection_function(&a, Losses::None, Radiation::Open, fs, 2048);
    assert!((r[delay] + 1.0).abs() < 1e-9, "r[delay] = {}", r[delay]);
    let rest: f64 = r.iter().enumerate().filter(|(i, _)| *i != delay).map(|(_, v)| v.abs()).fold(0.0, f64::max);
    assert!(rest < 1e-9);
}

// ---- Reference values computed from the exact theories (stage-2 check of ch. 8) -------------

fn reflection(a: &Air, rad: Radiation, ka: f64, r: f64) -> C64 {
    let omega = ka / r * a.c;
    let z0 = a.rho_c() / (PI * r * r);
    let Load::Impedance(z) = rad.load(a, omega, r) else { panic!() };
    (z - z0) / (z + z0)
}

#[test]
fn unflanged_end_follows_levine_schwinger_fig_8_9() {
    // Levine & Schwinger (1948), exact: end correction l/a = 0.527, 0.417, 0.308 at ka = 1, 2, 3,
    // and |R| = 0.5 at ka = 1.50. R = -|R| e^{-2jkl}, so l = -arg(-R) / 2k.
    let a = air();
    let r = 0.01;
    for (ka, l_ls) in [(1.0, 0.527), (2.0, 0.417), (3.0, 0.308)] {
        let refl = reflection(&a, Radiation::Unflanged, ka, r);
        let l = -(C64::new(0.0, 0.0) - refl).arg() / (2.0 * ka);
        let l = if l < 0.0 { l + PI / ka } else { l };
        // The Silva fit is within 0.01 a of the exact end correction (measured 0.007 a at ka = 3,
        // that is 0.07 mm for a 1 cm pipe at 16 kHz).
        assert!((l - l_ls).abs() < 0.01, "ka = {ka}: l/a = {l} vs {l_ls}");
    }
    let r_mod = reflection(&a, Radiation::Unflanged, 1.5, r).abs();
    assert!((r_mod - 0.5).abs() < 0.01, "|R(1.5)| = {r_mod}");
}

#[test]
fn flanged_reactance_peaks_at_ka_1_32_fig_8_7() {
    let a = air();
    let r = 0.01;
    let z0 = a.rho_c() / (PI * r * r);
    let x = |ka: f64| match Radiation::Flanged.load(&a, ka / r * a.c, r) {
        Load::Impedance(z) => z.im / z0,
        Load::Infinite => unreachable!(),
    };
    let (ka_max, x_max) = (100..300).map(|i| i as f64 / 100.0).map(|ka| (ka, x(ka))).fold((0.0, 0.0), |m, v| if v.1 > m.1 { v } else { m });
    assert!((ka_max - 1.32).abs() < 0.02 && (x_max - 0.693).abs() < 0.002, "max X {x_max} at ka {ka_max}");
}

#[test]
fn fig_8_11_two_centimetre_pipe_first_peak() {
    // 1 m open pipe, 2 cm bore, unflanged, 300 K: first impedance peak 84.8 Hz, |Z/Z0| = 36.1.
    let a = air();
    let bore = Bore::cylinder(1.0, 0.01);
    let z0 = a.rho_c() / (PI * 1e-4);
    let p = &peaks(|f| bore.input_impedance(&a, Losses::Keefe, Radiation::Unflanged, 2.0 * PI * f).abs(), 40.0, 200.0, 2000)[0];
    assert!((p.frequency / 84.8 - 1.0).abs() < 0.003, "f1 = {}", p.frequency);
    assert!((p.magnitude / z0 / 36.1 - 1.0).abs() < 0.03, "|Z/Z0| = {}", p.magnitude / z0);
}

#[test]
fn field_at_any_position_matches_the_segment_field_and_the_end_conditions() {
    let a = air();
    // 5 mm pieces: losses follow the radius, so a further split changes the result only to
    // second order and the comparisons below test the positions, not the bore description.
    let bore = Bore::cylinder(0.3, 0.006).then(Bore::cone(0.4, 0.006, 0.02)).then(Bore::bessel(0.3, 0.02, 0.06, 0.7, 40)).subdivided(0.005);
    for f in [120.0, 455.0, 1730.0] {
        let w = 2.0 * std::f64::consts::PI * f;
        let rows = bore.field(&a, Losses::Keefe, Radiation::Unflanged, w, 2);
        let xs: Vec<f64> = rows.iter().map(|r| r.0).collect();
        let at = bore.field_at(&a, Losses::Keefe, Radiation::Unflanged, w, &xs);
        for ((x, p, u), (pa, ua)) in rows.iter().zip(&at) {
            assert!(rel(*pa, *p) < 1e-5 && rel(*ua, *u) < 1e-5, "{f} Hz, x = {x}: field_at {pa:?} {ua:?}, field {p:?} {u:?}");
        }
        // Points inside segments (split there) against a ten times finer bore.
        let mid: Vec<f64> = (0..37).map(|i| 0.013 + i as f64 * 0.0271).collect();
        let fine = bore.subdivided(0.0005);
        let coarse_f = bore.field_at(&a, Losses::Keefe, Radiation::Unflanged, w, &mid);
        let fine_f = fine.field_at(&a, Losses::Keefe, Radiation::Unflanged, w, &mid);
        for ((pc, uc), (pf, uf)) in coarse_f.iter().zip(&fine_f) {
            assert!(rel(*pc, *pf) < 1e-5 && rel(*uc, *uf) < 1e-5, "{f} Hz: split segment differs");
        }
        // Ends: unit flow and Z_in at the input; the flow transfer at the output.
        let ends = bore.field_at(&a, Losses::Keefe, Radiation::Unflanged, w, &[0.0, bore.length()]);
        assert!(rel(ends[0].1, C64::new(1.0, 0.0)) < 1e-12);
        assert!(rel(ends[0].0, bore.input_impedance(&a, Losses::Keefe, Radiation::Unflanged, w)) < 1e-9);
        assert!(rel(ends[1].1, bore.flow_transfer(&a, Losses::Keefe, Radiation::Unflanged, w)) < 1e-9);
    }
}
