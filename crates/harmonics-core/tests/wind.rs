//! The modal bore and the blown instrument (F&R chapters 8, 13, 14).

use harmonics_core::acoustics::{Air, Bore, Losses, ModalBore, Radiation};
use harmonics_core::analysis::resonance::peaks;
use harmonics_core::instrument::{threshold, Valve, WindInstrument};
use std::f64::consts::PI;

const FS: f64 = 48_000.0;

fn air() -> Air {
    Air::at(20.0)
}

/// A clarinet-like bore: 58 cm cylinder of 7.5 mm radius with a small flare.
fn clarinet() -> Bore {
    Bore::cylinder(0.58, 0.0075).then(Bore::cone(0.06, 0.0075, 0.02))
}

/// A trumpet-like bore: mouthpiece, leadpipe, cylinder, Bessel bell (about 1.37 m).
fn trumpet() -> Bore {
    Bore::cylinder(0.0035, 0.008) // cup
        .then(Bore::cylinder(0.007, 0.0018)) // throat
        .then(Bore::cone(0.06, 0.0018, 0.0042)) // backbore
        .then(Bore::cone(0.25, 0.0042, 0.0056)) // leadpipe
        .then(Bore::cylinder(0.55, 0.0058))
        .then(Bore::bessel(0.50, 0.0058, 0.061, 0.75, 120))
}

fn bore_peaks(b: &Bore, f_max: f64) -> Vec<f64> {
    peaks(|f| b.input_impedance(&air(), Losses::Keefe, Radiation::Unflanged, 2.0 * PI * f).abs(), 30.0, f_max, 3000)
        .iter()
        .map(|p| p.frequency)
        .collect()
}

#[test]
fn modal_fit_reproduces_the_impedance_peaks() {
    for (name, bore) in [("clarinet", clarinet()), ("trumpet", trumpet())] {
        let a = air();
        let m = ModalBore::fit(&bore, &a, Losses::Keefe, Radiation::Unflanged, 30.0, 2500.0, 24);
        assert!(m.modes.len() >= 6, "{name}: {} modes", m.modes.len());
        for mode in &m.modes {
            let w = mode.omega;
            let exact = bore.input_impedance(&a, Losses::Keefe, Radiation::Unflanged, w);
            let model = m.impedance(w);
            let err = (model.abs() / exact.abs() - 1.0).abs();
            let f = w / (2.0 * PI);
            eprintln!("{name}: f = {f:7.1} Hz  |Z| model/exact - 1 = {err:.4}");
            // Strict where notes are played; the weak peaks above the bell's cutoff only colour
            // the timbre and are fitted loosely (measured up to 20 % at 1.5 kHz).
            let tol = if f < 1000.0 { 0.03 } else { 0.25 };
            assert!(err < tol, "{name}: peak height at {f:.0} Hz off by {err}");
        }
        // Flow transfer at the peaks too (it sets the radiated sound).
        for mode in m.modes.iter().take(6) {
            let exact = bore.flow_transfer(&a, Losses::Keefe, Radiation::Unflanged, mode.omega);
            let model = m.flow_transfer(mode.omega);
            let err = (model - exact).abs() / exact.abs();
            eprintln!("{name}: flow transfer at {:.1} Hz, relative error {err:.3}", mode.omega / (2.0 * PI));
            assert!(err < 0.1, "{name}: flow transfer at {:.0} Hz off by {err}", mode.omega / (2.0 * PI));
        }
    }
}

/// Run the instrument for `seconds`, return the mouthpiece pressure of the last half second.
fn play(bore: &Bore, valve: Valve, pressure: f64, seconds: f64) -> Vec<f64> {
    let a = air();
    let m = ModalBore::fit(bore, &a, Losses::Keefe, Radiation::Unflanged, 30.0, 3000.0, 20);
    let mut inst = WindInstrument::new(m, valve, a.rho, FS);
    inst.set_breath(pressure, 0.02, 0.05);
    let n = (seconds * FS) as usize;
    let mut p = Vec::with_capacity(n);
    for _ in 0..n {
        let out = inst.step();
        assert!(out.is_finite() && inst.last.p.is_finite());
        p.push(inst.last.p);
    }
    p[n - (FS * 0.5) as usize..].to_vec()
}

/// Oscillation amplitude (standard deviation) and frequency from rising zero crossings.
fn analyse(x: &[f64]) -> (f64, f64) {
    let mean = x.iter().sum::<f64>() / x.len() as f64;
    let sd = (x.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / x.len() as f64).sqrt();
    let crossings: Vec<f64> = (1..x.len())
        .filter(|&i| x[i - 1] < mean && x[i] >= mean)
        .map(|i| i as f64 - 1.0 + (mean - x[i - 1]) / (x[i] - x[i - 1]))
        .collect();
    let f = if crossings.len() > 2 { (crossings.len() - 1) as f64 * FS / (crossings[crossings.len() - 1] - crossings[0]) } else { 0.0 };
    (sd, f)
}

#[test]
fn clarinet_needs_a_threshold_pressure_and_plays_its_first_resonance() {
    let first = bore_peaks(&clarinet(), 1000.0)[0];
    let (quiet, _) = analyse(&play(&clarinet(), Valve::reed(), 600.0, 1.0));
    let (loud, f) = analyse(&play(&clarinet(), Valve::reed(), 2500.0, 1.0));
    eprintln!("clarinet: first peak {first:.1} Hz; 600 Pa -> sd {quiet:.2} Pa; 2500 Pa -> sd {loud:.0} Pa at {f:.1} Hz");
    assert!(quiet < 1.0, "should not sound at 600 Pa");
    assert!(loud > 200.0, "should sound at 2500 Pa");
    assert!((f / first - 1.0).abs() < 0.03, "plays {f} Hz, first resonance {first} Hz");
}

fn autocorr_f(x: &[f64]) -> f64 {
    let n = x.len();
    let mean = x.iter().sum::<f64>() / n as f64;
    let y: Vec<f64> = x.iter().map(|v| v - mean).collect();
    let r0: f64 = y.iter().map(|v| v * v).sum();
    let (lo, hi) = ((FS / 2000.0) as usize, (FS / 40.0) as usize);
    let r: Vec<f64> = (0..=hi).map(|l| y[..n - l].iter().zip(&y[l..]).map(|(a, b)| a * b).sum::<f64>() / r0).collect();
    let mut crossed = false;
    for l in lo..hi {
        crossed |= r[l] < 0.0;
        if crossed && r[l] > 0.4 && r[l] >= r[l - 1] && r[l] >= r[l + 1] {
            let (a, b, c) = (r[l - 1], r[l], r[l + 1]);
            return FS / (l as f64 + 0.5 * (a - c) / (a - 2.0 * b + c));
        }
    }
    0.0
}

/// Linear threshold (pressure, frequency) of a valve on a bore, from the exact impedance.
fn linear_threshold(bore: &Bore, valve: &Valve) -> (f64, f64) {
    let a = air();
    let freqs: Vec<f64> = (0..6000).map(|i| 40.0 + i as f64 * 0.2).collect();
    let z: Vec<_> = freqs.iter().map(|&f| bore.input_impedance(&a, Losses::Keefe, Radiation::Unflanged, 2.0 * PI * f)).collect();
    let z_dc = bore.input_impedance(&a, Losses::Keefe, Radiation::Unflanged, 2.0 * PI).re;
    threshold(valve, &freqs, &z, z_dc, a.rho, 15_000.0).expect("no threshold below 15 kPa")
}

#[test]
fn simulation_agrees_with_the_linear_threshold() {
    // Two independent methods on the same equations: the time-domain simulation must be
    // silent below the linear threshold and must start near the predicted frequency above it.
    for (name, bore, valve) in [
        ("clarinet", clarinet(), Valve::reed()),
        ("trumpet, lips 0.9 x mode 2", trumpet(), Valve::lips(0.9 * 240.3)),
        ("trumpet, lips 0.9 x mode 3", trumpet(), Valve::lips(0.9 * 357.7)),
    ] {
        let (p_th, f_th) = linear_threshold(&bore, &valve);
        let (below, _) = analyse(&play(&bore, valve, 0.85 * p_th, 1.5));
        let above = play(&bore, valve, 1.3 * p_th, 2.0);
        let (sd, _) = analyse(&above);
        let f = autocorr_f(&above);
        eprintln!("{name}: threshold {p_th:.0} Pa at {f_th:.1} Hz; 0.85x: sd {below:.2}; 1.3x: sd {sd:.0} at {f:.1} Hz");
        assert!(below < 1.0, "{name}: sounds below the threshold");
        assert!(sd > 50.0, "{name}: silent above the threshold");
        assert!((f / f_th - 1.0).abs() < 0.04, "{name}: plays {f}, linear prediction {f_th}");
    }
}

#[test]
fn lip_tension_selects_the_brass_mode() {
    let fp = bore_peaks(&trumpet(), 1200.0);
    eprintln!("trumpet peaks: {:?}", fp.iter().map(|f| (f * 10.0).round() / 10.0).collect::<Vec<_>>());
    for n in [1usize, 2, 3, 4] {
        // Outward-striking lips sound above their own resonance: tune them below the peak.
        // Higher modes need more breath (a higher threshold); blow each at twice its own.
        let target = fp[n];
        let valve = Valve::lips(0.9 * target);
        let (p_th, _) = linear_threshold(&trumpet(), &valve);
        let out = play(&trumpet(), valve, 2.0 * p_th, 1.5);
        let (sd, _) = analyse(&out);
        let f = autocorr_f(&out);
        eprintln!("mode {}: lips {:.1} Hz -> sd {sd:.0} Pa at {f:.1} Hz (peak {target:.1}, {:+.0} cents)", n + 1, 0.9 * target, 1200.0 * (f / target).log2());
        assert!(sd > 100.0, "mode {}: no sound", n + 1);
        // Measured: +30..+40 cents. Real trumpets play within a few tens of cents of the peaks.
        let cents = 1200.0 * (f / target).log2();
        assert!((-20.0..80.0).contains(&cents), "mode {}: plays {f} ({cents:+.0} cents), peak {target}", n + 1);
    }
}

#[test]
fn silent_without_breath() {
    let out = play(&trumpet(), Valve::lips(300.0), 0.0, 0.5);
    assert!(out.iter().all(|p| p.abs() < 1e-9));
}
