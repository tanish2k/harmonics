//! The pitch reader that names the notes the instrument models play.

use harmonics_core::analysis::pitch::nsdf;
use std::f64::consts::PI;

const FS: f64 = 48_000.0;

fn cents(f: f64, reference: f64) -> f64 {
    1200.0 * (f / reference).log2()
}

fn signal(n: usize, f: impl Fn(f64) -> f64) -> Vec<f64> {
    (0..n).map(|i| f(i as f64 / FS)).collect()
}

#[test]
fn sine_within_half_a_cent() {
    for f0 in [55.0, 233.08, 440.0, 1046.5] {
        let x = signal(4096, |t| (2.0 * PI * f0 * t + 0.3).sin() + 0.2);
        let p = nsdf(&x, FS, 40.0, 1500.0).expect("no pitch");
        assert!(cents(p.frequency, f0).abs() < 0.5, "{f0} Hz read as {}", p.frequency);
        assert!(p.clarity > 0.99);
    }
}

#[test]
fn rich_tones_give_their_fundamental() {
    // Sawtooth (all harmonics, 1/k) and a tone whose second harmonic is three times the
    // fundamental, like a brass mouthpiece pressure.
    let f0 = 110.0;
    let saw = signal(4096, |t| (1..=30).map(|k| (2.0 * PI * k as f64 * f0 * t).sin() / k as f64).sum());
    let p = nsdf(&saw, FS, 40.0, 1500.0).expect("no pitch for the sawtooth");
    assert!(cents(p.frequency, f0).abs() < 1.0, "sawtooth read as {}", p.frequency);
    let f0 = 220.0;
    let brassy = signal(4096, |t| 0.3 * (2.0 * PI * f0 * t).sin() + (4.0 * PI * f0 * t + 1.0).sin());
    let p = nsdf(&brassy, FS, 40.0, 1500.0).expect("no pitch for the strong second harmonic");
    assert!(cents(p.frequency, f0).abs() < 1.0, "strong second harmonic read as {}", p.frequency);
}

#[test]
fn silence_and_noise_have_no_pitch() {
    assert!(nsdf(&vec![0.0; 4096], FS, 40.0, 1500.0).is_none());
    assert!(nsdf(&vec![3.0; 4096], FS, 40.0, 1500.0).is_none());
    let mut s = 0x2545_F491_4F6C_DD1Du64;
    let noise: Vec<f64> = (0..4096)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        })
        .collect();
    assert!(nsdf(&noise, FS, 40.0, 1500.0).is_none());
}
