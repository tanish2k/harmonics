//! `osc::Resonator` and `osc::ModalBank` against F&R Eq. 1.36 and `osc::Sdof`.

use harmonics_core::analysis::sdof as cf;
use harmonics_core::osc::resonator::{ModalBank, Mode, Resonator};
use harmonics_core::{Sdof, SdofParams};
use std::f64::consts::PI;

const FS: f64 = 48_000.0;

/// Output for a unit impulse at n = 0. The filter maps it to y[n] = h(n T), with y[0] = h(0) = 0.
fn impulse_response(r: &mut Resonator, n: usize) -> Vec<f64> {
    (0..n).map(|i| r.tick(if i == 0 { 1.0 } else { 0.0 })).collect()
}

#[test]
fn impulse_response_is_the_damped_sinusoid_of_eq_1_36() {
    for (f, q) in [(55.0, 3.0), (440.0, 50.0), (3000.0, 800.0), (15_000.0, 20.0)] {
        let mut r = Resonator::new(Mode { frequency: f, q, gain: 1.0 }, FS);
        let y = impulse_response(&mut r, 24_000);
        let w0 = 2.0 * PI * f;
        let alpha = w0 / (2.0 * q);
        let wd = (w0 * w0 - alpha * alpha).sqrt();
        let worst = (0..y.len())
            .map(|n| {
                let t = n as f64 / FS;
                (y[n] - (-alpha * t).exp() * (wd * t).sin() / wd).abs()
            })
            .fold(0.0, f64::max);
        // Direct-form round-off grows when the poles sit near z = 1 (low f / fs):
        // measured 3.6e-12 relative at 55 Hz over 0.5 s.
        assert!(worst < 1e-10 / wd, "f = {f}: worst {worst:e}");
        assert_eq!(y[0], 0.0);
    }
}

#[test]
fn matches_sdof_velocity_impulse() {
    // A velocity impulse of 1 m/s on a unit mass is a unit force impulse; Sdof then follows
    // Eq. 1.38 with x0 = 0, v0 = 1, which is the same damped sinusoid.
    let p = SdofParams::from_f0_q(330.0, 25.0, 1.0);
    let mut osc = Sdof::new(p, FS);
    osc.set_state(0.0, 1.0);
    let x = osc.free_response(4_800);
    let mut r = Resonator::new(Mode { frequency: 330.0, q: 25.0, gain: 1.0 }, FS);
    let y = impulse_response(&mut r, 4_800);
    let worst = x.iter().zip(&y).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    assert!(worst < 1e-15, "worst {worst:e}");
    // And both agree with the closed form.
    assert!((x[100] - cf::free_displacement(&p, 0.0, 1.0, 100.0 / FS)).abs() < 1e-15);
}

#[test]
fn modal_bank_is_the_sum_of_its_modes() {
    let modes = [
        Mode { frequency: 200.0, q: 100.0, gain: 1.0 },
        Mode { frequency: 551.0, q: 80.0, gain: 0.5 },
        Mode { frequency: 1080.0, q: 60.0, gain: 0.25 },
    ];
    let mut bank = ModalBank::new(&modes, FS);
    let input: Vec<f64> = (0..2_000).map(|i| ((i * 37) % 11) as f64 - 5.0).collect();
    let mut out = vec![0.0; input.len()];
    bank.process(&input, &mut out);
    let mut sum = vec![0.0; input.len()];
    for m in modes {
        let mut r = Resonator::new(m, FS);
        for (s, x) in sum.iter_mut().zip(&input) {
            *s += r.tick(*x);
        }
    }
    let worst = out.iter().zip(&sum).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    assert!(worst < 1e-12);
}

#[test]
fn decay_follows_q() {
    // The envelope falls as e^{-alpha t} with alpha = pi f / Q: 60 dB in T60 = 6.91 / alpha.
    let (f, q) = (1000.0, 300.0);
    let mut r = Resonator::new(Mode { frequency: f, q, gain: 1.0 }, FS);
    let y = impulse_response(&mut r, 96_000);
    let alpha = PI * f / q;
    let peak = |range: std::ops::Range<usize>| y[range].iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    let ratio = peak(48_000..48_100) / peak(0..100);
    assert!((ratio / (-alpha * 1.0).exp() - 1.0).abs() < 0.01, "ratio {ratio}");
}
