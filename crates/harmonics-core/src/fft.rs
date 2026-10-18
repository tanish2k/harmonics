//! Radix-2 complex FFT, enough for impulse responses and reflection functions.

use crate::complex::C64;
use std::f64::consts::PI;

/// In-place FFT. `inverse` uses e^{+j...} and divides by n. `data.len()` must be a power of two.
pub fn fft(data: &mut [C64], inverse: bool) {
    let n = data.len();
    assert!(n.is_power_of_two(), "FFT length must be a power of two");
    // Bit-reversal permutation.
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            data.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    // Twiddles of the last stage, each computed directly (no error build-up for long
    // transforms); stage `len` uses every (n / len)-th of them.
    let tw: Vec<C64> = (0..n / 2)
        .map(|k| {
            let ang = sign * 2.0 * PI * k as f64 / n as f64;
            C64::new(ang.cos(), ang.sin())
        })
        .collect();
    let mut len = 2;
    while len <= n {
        let stride = n / len;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let u = data[start + k];
                let v = data[start + k + len / 2] * tw[k * stride];
                data[start + k] = u + v;
                data[start + k + len / 2] = u - v;
            }
        }
        len <<= 1;
    }
    if inverse {
        for d in data.iter_mut() {
            *d = *d / n as f64;
        }
    }
}

/// Real signal of length n from the spectrum at bins 0..=n/2 (Hermitian symmetry assumed).
pub fn irfft(half: &[C64], n: usize) -> Vec<f64> {
    assert_eq!(half.len(), n / 2 + 1);
    let mut full = vec![C64::default(); n];
    full[..=n / 2].copy_from_slice(half);
    for k in 1..n / 2 {
        full[n - k] = half[k].conj();
    }
    fft(&mut full, true);
    full.into_iter().map(|c| c.re).collect()
}
