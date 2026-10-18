//! Special functions for radiation: Bessel J1, Y1 and the Struve function H1.
//!
//! Power series below `ASYMPTOTIC_X`, Hankel-type asymptotic series above it.
//! Accuracy is about 1e-12 relative over the range used in acoustics (x < 50).
//! The tests compare with SciPy (python/harmonics-ref).

use std::f64::consts::{FRAC_PI_4, PI};

const ASYMPTOTIC_X: f64 = 12.0;

/// Bessel function of the first kind, order 1.
pub fn bessel_j1(x: f64) -> f64 {
    if x < 0.0 {
        return -bessel_j1(-x);
    }
    if x < ASYMPTOTIC_X {
        // J1(x) = sum_k (-1)^k (x/2)^(2k+1) / (k! (k+1)!)
        let h = 0.5 * x;
        let mut term = h;
        let mut sum = term;
        for k in 0..60 {
            let k = k as f64;
            term *= -h * h / ((k + 1.0) * (k + 2.0));
            sum += term;
            if term.abs() < 1e-17 * sum.abs() {
                break;
            }
        }
        sum
    } else {
        let (p, q) = hankel_pq(x);
        let chi = x - 3.0 * FRAC_PI_4;
        (2.0 / (PI * x)).sqrt() * (p * chi.cos() - q * chi.sin())
    }
}

/// Bessel function of the second kind, order 1, for x >= ASYMPTOTIC_X only
/// (we need it only for the asymptotic form of H1).
fn bessel_y1_large(x: f64) -> f64 {
    let (p, q) = hankel_pq(x);
    let chi = x - 3.0 * FRAC_PI_4;
    (2.0 / (PI * x)).sqrt() * (p * chi.sin() + q * chi.cos())
}

/// Hankel's asymptotic series P1(x), Q1(x) (mu = 4 nu^2 = 4).
fn hankel_pq(x: f64) -> (f64, f64) {
    let mu = 4.0;
    let z = 8.0 * x;
    // term_m = prod_{i=1..m} (mu - (2i-1)^2) / (m! z^m); P takes even m with alternating
    // signs, Q takes odd m with alternating signs.
    let (mut p, mut q) = (1.0, 0.0);
    let mut term = 1.0;
    let mut last = f64::INFINITY;
    for m in 1..40 {
        let odd = (2 * m - 1) as f64;
        term *= (mu - odd * odd) / (m as f64 * z);
        if term.abs() > last {
            break; // asymptotic series: stop at the smallest term
        }
        last = term.abs();
        match m % 4 {
            1 => q += term,
            2 => p -= term,
            3 => q -= term,
            _ => p += term,
        }
        if term.abs() < 1e-17 {
            break;
        }
    }
    (p, q)
}

/// Struve function H1.
pub fn struve_h1(x: f64) -> f64 {
    if x < 0.0 {
        return struve_h1(-x); // H1 is even
    }
    if x < ASYMPTOTIC_X {
        // H1(x) = sum_k (-1)^k (x/2)^(2k+2) / (Gamma(k + 3/2) Gamma(k + 5/2))
        let h2 = 0.25 * x * x;
        let mut term = h2 * 8.0 / (3.0 * PI); // k = 0: Gamma(3/2) Gamma(5/2) = 3 pi / 8
        let mut sum = term;
        for k in 0..80 {
            let k = k as f64;
            term *= -h2 / ((k + 1.5) * (k + 2.5));
            sum += term;
            if term.abs() < 1e-17 * sum.abs().max(1e-300) {
                break;
            }
        }
        sum
    } else if x < 60.0 {
        // H1(x) = (2x/pi) int_0^{pi/2} cos^2(t) sin(x sin t) dt: smooth, no cancellation.
        // Composite 8-point Gauss-Legendre; panels scale with the number of oscillations.
        let panels = (x * 1.5) as usize + 16;
        let h = 0.5 * PI / panels as f64;
        let mut sum = 0.0;
        for p in 0..panels {
            let mid = (p as f64 + 0.5) * h;
            for (node, w) in GL8 {
                let t = mid + 0.5 * h * node;
                let c = t.cos();
                sum += w * c * c * (x * t.sin()).sin();
            }
        }
        2.0 * x / PI * sum * 0.5 * h
    } else {
        // H1(x) - Y1(x) ~ (1/pi) sum_k Gamma(k + 1/2) / Gamma(3/2 - k) (x/2)^(-2k)
        let mut term = 2.0 / PI; // k = 0
        let mut sum = term;
        let mut last = term.abs();
        for k in 0..30 {
            let k = k as f64;
            term *= (k + 0.5) * (0.5 - k) * 4.0 / (x * x);
            if term.abs() > last {
                break;
            }
            last = term.abs();
            sum += term;
            if term.abs() < 1e-17 {
                break;
            }
        }
        bessel_y1_large(x) + sum
    }
}

/// 8-point Gauss-Legendre nodes and weights on [-1, 1].
const GL8: [(f64, f64); 8] = [
    (-0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
    (-0.796_666_477_413_626_7, 0.222_381_034_453_374_47),
    (-0.525_532_409_916_329_0, 0.313_706_645_877_887_3),
    (-0.183_434_642_495_649_8, 0.362_683_783_378_362_0),
    (0.183_434_642_495_649_8, 0.362_683_783_378_362_0),
    (0.525_532_409_916_329_0, 0.313_706_645_877_887_3),
    (0.796_666_477_413_626_7, 0.222_381_034_453_374_47),
    (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
];
