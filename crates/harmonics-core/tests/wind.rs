//! The modal bore and the blown instrument (F&R chapters 8, 13, 14).

use harmonics_core::acoustics::airway::{self, Glottis};
use harmonics_core::acoustics::{Air, Bore, BoreResponse, Losses, ModalBore, Radiation, TunableBore};
use harmonics_core::analysis::resonance::{peaks, peaks_on_grid};
use harmonics_core::instrument::{modal_threshold, threshold, Valve, WindInstrument};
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
    // A breath far below the threshold must not oscillate either. Near zero breath the open
    // lips have an unbounded flow conductance; a one-sample delay in the bore coupling made
    // the model oscillate by itself there (0.5 Pa at 1e-9 Pa of breath).
    for breath in [1e-9, 1e-3, 1.0, 50.0] {
        let (sd, _) = analyse(&play(&trumpet(), Valve::lips(300.0), breath, 1.0));
        assert!(sd < 1e-6, "oscillates at {breath} Pa of breath: sd {sd} Pa");
    }
}

#[test]
fn stops_when_the_breath_stops() {
    // Releasing the breath drives the lips' flow conductance to infinity (dp -> 0), which
    // short-circuits the bore's input: the model must then be passive and fall silent.
    for (name, bore, valve) in [("clarinet", clarinet(), Valve::reed()), ("trumpet", trumpet(), Valve::lips(0.9 * 357.7))] {
        let a = air();
        let m = ModalBore::fit(&bore, &a, Losses::Keefe, Radiation::Unflanged, 30.0, 3000.0, 20);
        let mut inst = WindInstrument::new(m, valve, a.rho, FS);
        inst.set_noise(0.01);
        inst.set_breath(3000.0, 0.02, 0.05);
        let mut loud = 0.0f64;
        for _ in 0..(FS as usize) {
            inst.step();
            loud = loud.max(inst.last.p.abs());
        }
        inst.set_breath(0.0, 0.02, 0.05);
        let mut tail = 0.0f64;
        for i in 0..(2 * FS as usize) {
            inst.step();
            assert!(inst.last.p.is_finite(), "{name}: not finite after release");
            if i > FS as usize {
                tail = tail.max(inst.last.p.abs());
            }
        }
        eprintln!("{name}: playing peak {loud:.0} Pa, 1-2 s after release {tail:.2e} Pa");
        assert!(loud > 500.0, "{name}: did not play");
        assert!(tail < 1e-3 * loud, "{name}: still sounds after the breath stopped");
    }
}

/// The trumpet split around its main cylinder (where the valve loops add length).
fn trumpet_parts() -> (Bore, f64, Bore) {
    let pre = Bore::cylinder(0.0035, 0.008)
        .then(Bore::cylinder(0.007, 0.0018))
        .then(Bore::cone(0.06, 0.0018, 0.0042))
        .then(Bore::cone(0.25, 0.0042, 0.0056));
    (pre, 0.0058, Bore::bessel(0.50, 0.0058, 0.061, 0.75, 120))
}

#[test]
fn tunable_bore_equals_the_whole_bore() {
    let a = air();
    let (pre, r, post) = trumpet_parts();
    for radiation in [Radiation::Unflanged, Radiation::Closed] {
        for (post, label) in [(post.clone(), "bell"), (Bore::default(), "no bell")] {
            let tb = TunableBore::new(&pre, r, &post, &a, Losses::Keefe, radiation, 2000.0);
            for length in [0.0, 0.55, 0.85] {
                let whole = pre.clone().then(Bore::cylinder(length, r)).then(post.clone());
                let exact = BoreResponse::of(&whole, &a, Losses::Keefe, radiation, 2000.0);
                let fast = tb.response(length);
                assert_eq!(fast.freqs, exact.freqs);
                for k in 0..exact.freqs.len() {
                    let ez = (fast.z[k] - exact.z[k]).abs() / exact.z[k].abs();
                    let et = (fast.t[k] - exact.t[k]).abs() / exact.t[k].abs().max(1e-300);
                    assert!(ez < 1e-9, "{label} {radiation:?} L={length}: Z off by {ez} at {} Hz", exact.freqs[k]);
                    assert!(et < 1e-9 || exact.t[k].abs() == 0.0, "{label} L={length}: U_out/U_in off by {et}");
                }
            }
        }
    }
}

#[test]
fn grid_peaks_match_the_exact_peaks() {
    // The modal fit takes its poles from the 1 Hz grid; check them against golden-section
    // search on the exact impedance.
    let a = air();
    for (name, bore) in [("clarinet", clarinet()), ("trumpet", trumpet())] {
        let resp = BoreResponse::of(&bore, &a, Losses::Keefe, Radiation::Unflanged, 1300.0);
        let mag: Vec<f64> = resp.z.iter().map(|z| z.abs()).collect();
        let grid: Vec<_> = peaks_on_grid(&resp.freqs, &mag).into_iter().filter(|p| p.frequency >= 30.0).collect();
        let exact = peaks(|f| bore.input_impedance(&a, Losses::Keefe, Radiation::Unflanged, 2.0 * PI * f).abs(), 30.0, 1290.0, 3000);
        assert_eq!(grid.len(), exact.len(), "{name}: number of peaks");
        for (g, e) in grid.iter().zip(&exact) {
            let df = (g.frequency / e.frequency - 1.0).abs();
            let dq = (g.q / e.q - 1.0).abs();
            eprintln!("{name}: {:.2} Hz (exact {:.2}), Q {:.2} (exact {:.2})", g.frequency, e.frequency, g.q, e.q);
            assert!(df < 2e-4, "{name}: peak at {} Hz off by {df}", e.frequency);
            // NaN on both when the curve does not fall to half power within the range.
            assert!(dq < 0.02 || (e.q.is_nan() && g.q.is_nan()), "{name}: Q at {} Hz off by {dq}", e.frequency);
        }
    }
}

#[test]
fn modal_threshold_predicts_the_simulation() {
    // The instrument runs on the modal model, so its threshold is the one the player meets.
    // It is near the exact one too: the fit is best at the peaks, and the lips start a little
    // off the peak, where the model's impedance is within about 10 %.
    let a = air();
    for (name, bore, valve) in [
        ("clarinet", clarinet(), Valve::reed()),
        ("trumpet mode 2", trumpet(), Valve::lips(0.9 * 240.3)),
        ("trumpet mode 4", trumpet(), Valve::lips(0.9 * 472.7)),
    ] {
        let m = ModalBore::fit(&bore, &a, Losses::Keefe, Radiation::Unflanged, 30.0, 3000.0, 20);
        let (p_m, f_m) = modal_threshold(&m, &ModalBore::default(), &valve, a.rho, 40.0, 1240.0, 15_000.0).expect("no modal threshold");
        let (p_e, f_e) = linear_threshold(&bore, &valve);
        let (below, _) = analyse(&play(&bore, valve, 0.92 * p_m, 1.5));
        let above = play(&bore, valve, 1.15 * p_m, 2.5);
        let (sd, _) = analyse(&above);
        let f = autocorr_f(&above);
        eprintln!("{name}: modal {p_m:.0} Pa at {f_m:.1} Hz, exact {p_e:.0} Pa at {f_e:.1} Hz; 0.92x: sd {below:.2}; 1.15x: sd {sd:.0} at {f:.1} Hz");
        assert!((p_m / p_e - 1.0).abs() < 0.08, "{name}: pressure");
        assert!((f_m / f_e - 1.0).abs() < 0.003, "{name}: frequency");
        assert!(below < 1.0, "{name}: sounds below the modal threshold");
        assert!(sd > 20.0, "{name}: silent above the modal threshold");
        assert!((f / f_m - 1.0).abs() < 0.04, "{name}: plays {f}, predicted {f_m}");
    }
}

#[test]
fn modal_bore_survives_the_flat_form() {
    let m = ModalBore::fit(&clarinet(), &air(), Losses::Keefe, Radiation::Unflanged, 30.0, 2000.0, 8);
    assert_eq!(ModalBore::from_flat(&m.to_flat()), m);
    assert_eq!(ModalBore::from_flat(&[]), ModalBore::default());
}

// ---- the player's airway in series (F&R section 13.3) -----------------------------------------

/// The trumpet of the web instrument (bell and leadpipe tuned with this engine).
fn tuned_trumpet() -> Bore {
    Bore::cylinder(0.0035, 0.008)
        .then(Bore::cylinder(0.007, 0.0018))
        .then(Bore::cone(0.06, 0.0018, 0.0042))
        .then(Bore::cone(0.25, 0.0042, 0.0056))
        .then(Bore::cylinder(0.5606, 0.0058))
        .then(Bore::cone(0.2, 0.0058, 0.0075))
        .then(Bore::bessel(0.35, 0.0075, 0.061, 0.85, 60))
        .refined(1.05)
}

/// The airway's modal model for a tongue position, glottis open (1 cm^2).
fn tract(x: f64, y: f64) -> ModalBore {
    let (areas, dx) = airway::blend(x, y);
    let (b, rad) = airway::airway(&areas, dx, Glottis::Open(1.0));
    let resp = BoreResponse::of(&b, &airway::body_air(), airway::AIRWAY_LOSSES, rad, 5600.0);
    ModalBore::fit_broad(&resp, 60.0, 4000.0, 6.0, 1e-3)
}

fn sd(x: &[f64]) -> f64 {
    let m = x.iter().sum::<f64>() / x.len() as f64;
    (x.iter().map(|v| (v - m).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

#[test]
fn trumpet_with_the_airway_plays_like_players() {
    // Players sound about +15 cents above the bore's resonance on regimes 3-6 (Eveno et al.
    // 2014, 2160 notes; all players 8-20 cents) and start a note at 4-8 Pa per Hz (Fletcher and
    // Tarnopolsky 1999). The model, lips at 0.8 x the resonance, with the airway: modes 2-4.
    let a = air();
    let m = ModalBore::fit(&tuned_trumpet(), &a, Losses::Keefe, Radiation::Unflanged, 20.0, 3000.0, 30);
    let t = tract(0.0, 0.0);
    for n in 2..=4 {
        let peak = m.modes[n - 1].omega / (2.0 * PI);
        let valve = Valve::lips(0.8 * peak);
        let (p_th, _) = modal_threshold(&m, &t, &valve, a.rho, 40.0, 1500.0, 15_000.0).expect("no threshold");
        let mut inst = WindInstrument::new(m.clone(), valve, a.rho, FS);
        inst.set_tract(t.clone());
        inst.set_noise(0.005);
        inst.set_breath(2.0 * p_th, 0.03, 0.07);
        let (mut p, mut mouth) = (Vec::new(), Vec::new());
        for i in 0..(FS as usize + 8192) {
            inst.step();
            if i >= FS as usize {
                p.push(inst.last.p);
                mouth.push(inst.last.p_mouth);
            }
        }
        let f = autocorr_f(&p);
        let cents = 1200.0 * (f / peak).log2();
        let k = p_th / peak;
        let ratio = sd(&mouth) / sd(&p);
        eprintln!("mode {n}: {f:.1} Hz on a {peak:.1} Hz resonance ({cents:+.0} cents), start {p_th:.0} Pa = {k:.1} Pa/Hz, mouth/mouthpiece {ratio:.3}");
        assert!((0.0..35.0).contains(&cents), "mode {n}: {cents:+.0} cents");
        // Measured: 6.0, 8.3 and 11.7 Pa/Hz; mode 4 is above the players' range.
        assert!((4.0..14.0).contains(&k), "mode {n}: {k:.1} Pa/Hz");
        // F&R ch. 14 (Elliott and Bowsher 1982): the mouth oscillates up to about a quarter as much.
        assert!((0.02..0.3).contains(&ratio), "mode {n}: mouth/mouthpiece {ratio}");
    }
}

#[test]
fn the_airway_does_not_oscillate_by_itself() {
    let a = air();
    let m = ModalBore::fit(&tuned_trumpet(), &a, Losses::Keefe, Radiation::Unflanged, 20.0, 3000.0, 30);
    for breath in [0.0, 1e-3, 1.0, 50.0] {
        let mut inst = WindInstrument::new(m.clone(), Valve::lips(300.0), a.rho, FS);
        inst.set_tract(tract(0.0, 0.0));
        inst.set_breath(breath, 0.02, 0.05);
        let mut p = Vec::new();
        for _ in 0..(FS as usize) {
            inst.step();
            p.push(inst.last.p);
        }
        assert!(sd(&p[24_000..]) < 1e-6, "oscillates at {breath} Pa of breath");
    }
}

#[test]
fn swept_flow_is_in_the_threshold_too() {
    // The lips' swept flow (Adachi and Sato 1996) enters the linear analysis and the simulation
    // the same way: the threshold still predicts where the simulation starts.
    let a = air();
    let m = ModalBore::fit(&tuned_trumpet(), &a, Losses::Keefe, Radiation::Unflanged, 20.0, 3000.0, 30);
    let peak = m.modes[2].omega / (2.0 * PI);
    let valve = Valve { swept_area: 4e-5, ..Valve::lips(0.8 * peak) };
    let plain = modal_threshold(&m, &ModalBore::default(), &Valve::lips(0.8 * peak), a.rho, 40.0, 1500.0, 15_000.0).unwrap();
    let (p_th, f_th) = modal_threshold(&m, &ModalBore::default(), &valve, a.rho, 40.0, 1500.0, 15_000.0).unwrap();
    assert!(p_th != plain.0, "the swept flow changes the threshold");
    let run = |p: f64| {
        let mut inst = WindInstrument::new(m.clone(), valve, a.rho, FS);
        inst.set_breath(p, 0.03, 0.07);
        let mut v = Vec::new();
        for i in 0..(2 * FS as usize) {
            inst.step();
            if i >= FS as usize {
                v.push(inst.last.p);
            }
        }
        v
    };
    assert!(sd(&run(0.9 * p_th)) < 1.0, "sounds below the threshold");
    let above = run(1.2 * p_th);
    assert!(sd(&above) > 20.0, "silent above the threshold");
    assert!((autocorr_f(&above) / f_th - 1.0).abs() < 0.04);
}

#[test]
fn didgeridoo_drones_with_a_neutral_or_high_tongue() {
    // Players drone at 0.8-2 kPa with a neutral or a high tongue (Tarnopolsky et al. 2006). The
    // model's didgeridoo lips (heavier, more damped, wider) drone at 1.2 kPa for the neutral
    // tract and the measured /i/ and /u/ shapes (Story 2008), on the bore's first resonance.
    // (With the measured /ɑ/, whose pharynx narrows to 0.15 cm^2, the drone stays weak.)
    let a = air();
    let m = ModalBore::fit(&Bore::cone(1.45, 0.015, 0.042).refined(1.05), &a, Losses::Keefe, Radiation::Unflanged, 20.0, 3500.0, 48);
    let first = m.modes[0].omega / (2.0 * PI);
    let valve = Valve { mu: 12.0, q: 5.0, width: 0.025, ..Valve::lips(0.8 * first) };
    let points = [(0.0, 0.0), airway::coefficients(&airway::VOWELS[0]), airway::coefficients(&airway::VOWELS[2])];
    for (x, y) in points {
        let mut inst = WindInstrument::new(m.clone(), valve, a.rho, FS);
        inst.set_tract(tract(x, y));
        inst.set_noise(0.005);
        inst.set_breath(1200.0, 0.03, 0.07);
        // The drone builds up slowly with an open (low) back tongue: measure 2.5-3 s.
        let mut p = Vec::new();
        for i in 0..(3 * FS as usize) {
            inst.step();
            if i >= 5 * FS as usize / 2 {
                p.push(inst.last.p);
            }
        }
        let f = autocorr_f(&p);
        eprintln!("tongue ({x:.1}, {y:.1}): drone {f:.1} Hz on a {first:.1} Hz resonance, sd {:.0} Pa", sd(&p));
        assert!(sd(&p) > 100.0 && (f / first - 1.0).abs() < 0.06, "no drone at tongue ({x}, {y})");
    }
}
