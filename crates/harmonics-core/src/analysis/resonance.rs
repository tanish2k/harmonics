//! Peaks of a response curve: frequency, height and quality factor.

/// One peak of |H(f)|.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peak {
    pub frequency: f64,
    pub magnitude: f64,
    /// f / (half-power bandwidth); NaN when the curve does not fall to half power on both sides.
    pub q: f64,
}

/// All local maxima of `mag(f)` between `f_lo` and `f_hi`: found on a log grid of `n` points,
/// refined by golden-section search, with Q from the half-power points (F&R Eq. 1.42 analogue).
pub fn peaks(mag: impl Fn(f64) -> f64, f_lo: f64, f_hi: f64, n: usize) -> Vec<Peak> {
    let grid: Vec<f64> = (0..n).map(|i| f_lo * (f_hi / f_lo).powf(i as f64 / (n - 1) as f64)).collect();
    let vals: Vec<f64> = grid.iter().map(|&f| mag(f)).collect();
    let mut out = Vec::new();
    for i in 1..n - 1 {
        if vals[i] > vals[i - 1] && vals[i] >= vals[i + 1] {
            let f = golden_max(&mag, grid[i - 1], grid[i + 1]);
            let m = mag(f);
            let half = m / std::f64::consts::SQRT_2;
            let lo = find_level(&mag, f, (f / 2.0).max(f_lo), half);
            let hi = find_level(&mag, f, (f * 2.0).min(f_hi), half);
            let q = match (lo, hi) {
                (Some(a), Some(b)) => f / (b - a),
                _ => f64::NAN,
            };
            out.push(Peak { frequency: f, magnitude: m, q });
        }
    }
    out
}

fn golden_max(f: &impl Fn(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    let g = 0.5 * (5f64.sqrt() - 1.0);
    let (mut c, mut d) = (b - g * (b - a), a + g * (b - a));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..80 {
        if fc > fd {
            b = d;
            d = c;
            fd = fc;
            c = b - g * (b - a);
            fc = f(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + g * (b - a);
            fd = f(d);
        }
        if (b - a).abs() < 1e-10 * b {
            break;
        }
    }
    0.5 * (a + b)
}

/// First crossing of `level` going from `from` towards `to` (bisection after a scan).
fn find_level(f: &impl Fn(f64) -> f64, from: f64, to: f64, level: f64) -> Option<f64> {
    let steps = 400;
    let mut prev = from;
    for i in 1..=steps {
        let x = from + (to - from) * i as f64 / steps as f64;
        if f(x) <= level {
            let (mut a, mut b) = (prev, x);
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if f(m) > level { a = m } else { b = m }
            }
            return Some(0.5 * (a + b));
        }
        prev = x;
    }
    None
}

/// Peaks of a curve already sampled at `freqs` (increasing): local maxima refined by a
/// parabola through ln|H| at the three nearest samples, with Q from the half-power points
/// (linear interpolation between samples, searched within f/2 .. 2f as in `peaks`).
/// Accurate when the spacing is below about half of each peak's half-power half-width.
pub fn peaks_on_grid(freqs: &[f64], mag: &[f64]) -> Vec<Peak> {
    let n = freqs.len().min(mag.len());
    let mut out = Vec::new();
    for i in 1..n.saturating_sub(1) {
        if !(mag[i] > mag[i - 1] && mag[i] >= mag[i + 1]) || mag[i - 1] <= 0.0 {
            continue;
        }
        // Newton form of the parabola: y = y0 + d1 (x - x0) + a (x - x0)(x - x1).
        let (x0, x1, x2) = (freqs[i - 1], freqs[i], freqs[i + 1]);
        let (y0, y1, y2) = (mag[i - 1].ln(), mag[i].ln(), mag[i + 1].ln());
        let d1 = (y1 - y0) / (x1 - x0);
        let a = ((y2 - y1) / (x2 - x1) - d1) / (x2 - x0);
        let (f, m) = if a < 0.0 {
            let x = (0.5 * (x0 + x1) - d1 / (2.0 * a)).clamp(x0, x2);
            (x, (y0 + d1 * (x - x0) + a * (x - x0) * (x - x1)).exp())
        } else {
            (x1, mag[i])
        };
        let half = m / std::f64::consts::SQRT_2;
        let crossing = |j: usize, k: usize| freqs[j] + (half - mag[j]) / (mag[k] - mag[j]) * (freqs[k] - freqs[j]);
        let lo = (0..i).rev().take_while(|&j| freqs[j] >= 0.5 * f).find(|&j| mag[j] <= half).map(|j| crossing(j, j + 1));
        let hi = (i + 1..n).take_while(|&j| freqs[j] <= 2.0 * f).find(|&j| mag[j] <= half).map(|j| crossing(j - 1, j));
        let q = match (lo, hi) {
            (Some(a), Some(b)) => f / (b - a),
            _ => f64::NAN,
        };
        out.push(Peak { frequency: f, magnitude: m, q });
    }
    out
}
