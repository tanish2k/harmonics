//! Small dense linear algebra: least squares by Householder QR.

/// Solve min ||A x - y|| for an m x n matrix A (row-major, m >= n) by Householder QR.
/// Columns are scaled to unit norm first, so badly scaled columns do not lose accuracy.
pub fn least_squares(a: &[f64], m: usize, n: usize, y: &[f64]) -> Vec<f64> {
    assert!(m >= n && a.len() == m * n && y.len() == m);
    let mut r = a.to_vec();
    let mut b = y.to_vec();
    let scale: Vec<f64> = (0..n)
        .map(|j| {
            let s = (0..m).map(|i| r[i * n + j] * r[i * n + j]).sum::<f64>().sqrt();
            if s > 0.0 { s } else { 1.0 }
        })
        .collect();
    for i in 0..m {
        for j in 0..n {
            r[i * n + j] /= scale[j];
        }
    }
    for k in 0..n {
        let norm = (k..m).map(|i| r[i * n + k] * r[i * n + k]).sum::<f64>().sqrt();
        if norm == 0.0 {
            continue;
        }
        let alpha = if r[k * n + k] > 0.0 { -norm } else { norm };
        // v = x - alpha e1, stored in place of column k below the diagonal.
        let mut v: Vec<f64> = (k..m).map(|i| r[i * n + k]).collect();
        v[0] -= alpha;
        let vv: f64 = v.iter().map(|x| x * x).sum();
        if vv == 0.0 {
            continue;
        }
        for j in k..n {
            let dot: f64 = (k..m).map(|i| v[i - k] * r[i * n + j]).sum();
            let f = 2.0 * dot / vv;
            for i in k..m {
                r[i * n + j] -= f * v[i - k];
            }
        }
        let dot: f64 = (k..m).map(|i| v[i - k] * b[i]).sum();
        let f = 2.0 * dot / vv;
        for i in k..m {
            b[i] -= f * v[i - k];
        }
    }
    // Back substitution on the upper triangle.
    let mut x = vec![0.0; n];
    for k in (0..n).rev() {
        let mut s = b[k];
        for j in k + 1..n {
            s -= r[k * n + j] * x[j];
        }
        let d = r[k * n + k];
        x[k] = if d.abs() > 1e-300 { s / d } else { 0.0 };
    }
    x.iter().zip(&scale).map(|(xi, s)| xi / s).collect()
}

#[cfg(test)]
mod tests {
    use super::least_squares;

    #[test]
    fn recovers_an_exact_fit_and_minimises_residuals() {
        // y = 2 + 3 t - 0.5 t^2 exactly, with badly scaled columns.
        let ts: Vec<f64> = (0..50).map(|i| i as f64 * 0.1).collect();
        let a: Vec<f64> = ts.iter().flat_map(|&t| [1.0, 1e6 * t, t * t]).collect();
        let y: Vec<f64> = ts.iter().map(|&t| 2.0 + 3.0 * t - 0.5 * t * t).collect();
        let x = least_squares(&a, ts.len(), 3, &y);
        assert!((x[0] - 2.0).abs() < 1e-10 && (x[1] - 3e-6).abs() < 1e-16 && (x[2] + 0.5).abs() < 1e-10, "{x:?}");
    }
}
