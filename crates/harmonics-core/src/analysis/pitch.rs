//! Pitch of a periodic signal from its normalised square difference function (NSDF), after
//! McLeod and Wyvill (2005), "A smarter way to find pitch". It reads the note that an
//! instrument model plays. The autocorrelation inside comes from an FFT.

use crate::complex::C64;
use crate::fft::fft;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pitch {
    pub frequency: f64,
    /// NSDF at the chosen period: 1 for an exactly periodic signal, near 0 for noise.
    pub clarity: f64,
}

/// Lowest clarity accepted as a pitch.
const MIN_CLARITY: f64 = 0.5;
/// The first key maximum within this fraction of the highest one is the period. Below 1, so a
/// strong second harmonic does not halve the period (it does if the fundamental is weaker than
/// about 0.25 of it: then the signal is ambiguous).
const KEY_FRACTION: f64 = 0.9;

/// Fundamental frequency of `x` (sampled at `fs`) between `f_lo` and `f_hi`, or None for a
/// silent or aperiodic signal. Periods up to half the length of `x` are searched.
pub fn nsdf(x: &[f64], fs: f64, f_lo: f64, f_hi: f64) -> Option<Pitch> {
    let n = x.len();
    if n < 8 {
        return None;
    }
    let mean = x.iter().sum::<f64>() / n as f64;
    let y: Vec<f64> = x.iter().map(|v| v - mean).collect();
    let energy: f64 = y.iter().map(|v| v * v).sum();
    if energy.is_nan() || energy <= 0.0 {
        return None;
    }
    let tau_max = ((fs / f_lo).ceil() as usize).min(n / 2 - 1);
    let tau_min = ((fs / f_hi).floor() as usize).max(1);
    if tau_min + 2 >= tau_max {
        return None;
    }

    // r(tau) = sum_j y_j y_{j+tau}: inverse FFT of |Y|^2, zero-padded so it does not wrap.
    let size = (2 * n).next_power_of_two();
    let mut buf = vec![C64::default(); size];
    for (b, &v) in buf.iter_mut().zip(&y) {
        *b = C64::new(v, 0.0);
    }
    fft(&mut buf, false);
    for b in buf.iter_mut() {
        *b = C64::new(b.re * b.re + b.im * b.im, 0.0);
    }
    fft(&mut buf, true);

    // m(tau) = sum_j (y_j^2 + y_{j+tau}^2) over the overlap, updated as tau grows.
    let mut m = 2.0 * energy;
    let mut d = vec![0.0; tau_max + 2];
    for (tau, dv) in d.iter_mut().enumerate() {
        if tau > 0 {
            m -= y[tau - 1] * y[tau - 1] + y[n - tau] * y[n - tau];
        }
        *dv = if m > 0.0 { 2.0 * buf[tau].re / m } else { 0.0 };
    }

    // Key maxima: the highest point of each positive lobe after the one around tau = 0.
    let mut keys = Vec::new();
    let mut tau = 1;
    while tau <= tau_max && d[tau] > 0.0 {
        tau += 1;
    }
    while tau <= tau_max {
        while tau <= tau_max && d[tau] <= 0.0 {
            tau += 1;
        }
        let mut best = tau;
        while tau <= tau_max && d[tau] > 0.0 {
            if d[tau] > d[best] {
                best = tau;
            }
            tau += 1;
        }
        if best >= tau_min && best < tau_max {
            keys.push(best);
        }
    }
    let top = keys.iter().map(|&k| d[k]).fold(0.0, f64::max);
    if top < MIN_CLARITY {
        return None;
    }
    let k = keys.into_iter().find(|&k| d[k] >= KEY_FRACTION * top)?;
    // Parabola through the three samples around the key maximum.
    let (a, b, c) = (d[k - 1], d[k], d[k + 1]);
    let curve = a - 2.0 * b + c;
    let shift = if curve < 0.0 { (0.5 * (a - c) / curve).clamp(-0.5, 0.5) } else { 0.0 };
    Some(Pitch { frequency: fs / (k as f64 + shift), clarity: b - 0.25 * (a - c) * shift })
}
