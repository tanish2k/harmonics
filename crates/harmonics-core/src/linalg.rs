//! Small dense linear algebra: least squares by Householder QR.

/// Solve min ||A x - y|| for an m x n matrix A (row-major, m >= n) by Householder QR.
/// Columns are scaled to unit norm first, so badly scaled columns do not lose accuracy.
pub fn least_squares(a: &[f64], m: usize, n: usize, y: &[f64]) -> Vec<f64> {
    assert!(m >= n && a.len() == m * n && y.len() == m);
    // Work on columns (column-major copy): every inner loop below then reads memory in order.
    let mut cols: Vec<Vec<f64>> = (0..n).map(|j| (0..m).map(|i| a[i * n + j]).collect()).collect();
    let mut b = y.to_vec();
    let scale: Vec<f64> = cols
        .iter_mut()
        .map(|c| {
            let s = c.iter().map(|v| v * v).sum::<f64>().sqrt();
            let s = if s > 0.0 { s } else { 1.0 };
            c.iter_mut().for_each(|v| *v /= s);
            s
        })
        .collect();
    let mut v = vec![0.0; m];
    for k in 0..n {
        let norm = cols[k][k..].iter().map(|x| x * x).sum::<f64>().sqrt();
        if norm == 0.0 {
            continue;
        }
        let alpha = if cols[k][k] > 0.0 { -norm } else { norm };
        // v = x - alpha e1 (rows k..m).
        let v = &mut v[k..];
        v.copy_from_slice(&cols[k][k..]);
        v[0] -= alpha;
        let vv: f64 = v.iter().map(|x| x * x).sum();
        if vv == 0.0 {
            continue;
        }
        let reflect = |target: &mut [f64]| {
            let f = 2.0 * dot(v, target) / vv;
            target.iter_mut().zip(v.iter()).for_each(|(t, vi)| *t -= f * vi);
        };
        for col in cols.iter_mut().skip(k) {
            reflect(&mut col[k..]);
        }
        reflect(&mut b[k..]);
    }
    // Back substitution on the upper triangle.
    let mut x = vec![0.0; n];
    for k in (0..n).rev() {
        let mut s = b[k];
        for j in k + 1..n {
            s -= cols[j][k] * x[j];
        }
        let d = cols[k][k];
        x[k] = if d.abs() > 1e-300 { s / d } else { 0.0 };
    }
    x.iter().zip(&scale).map(|(xi, s)| xi / s).collect()
}

/// Dot product with four partial sums (the compiler may not reorder a single float sum).
fn dot(a: &[f64], b: &[f64]) -> f64 {
    let mut acc = [0.0; 4];
    let (ac, bc) = (a.chunks_exact(4), b.chunks_exact(4));
    let tail: f64 = ac.remainder().iter().zip(bc.remainder()).map(|(x, y)| x * y).sum();
    for (x, y) in ac.zip(bc) {
        for i in 0..4 {
            acc[i] += x[i] * y[i];
        }
    }
    acc[0] + acc[1] + acc[2] + acc[3] + tail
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
