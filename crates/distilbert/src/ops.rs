//! The tensor operations of a transformer, on row-major `f32` slices.

/// `y = x · wᵀ + b`: `x` is `rows × inp`, `w` is `out × inp` (a PyTorch `Linear`'s
/// layout), `b` is `out`; the result is `rows × out`. Sums are in `f32`, in order.
pub fn linear(x: &[f32], rows: usize, inp: usize, w: &[f32], b: &[f32], out: usize) -> Vec<f32> {
    assert_eq!(x.len(), rows * inp);
    assert_eq!(w.len(), out * inp);
    assert_eq!(b.len(), out);
    let mut y = vec![0f32; rows * out];
    for r in 0..rows {
        let xr = &x[r * inp..(r + 1) * inp];
        for o in 0..out {
            let wo = &w[o * inp..(o + 1) * inp];
            let mut s = 0f32;
            for i in 0..inp {
                s += xr[i] * wo[i];
            }
            y[r * out + o] = s + b[o];
        }
    }
    y
}

/// Layer normalisation of each row of `x` (`rows × dim`): subtract the mean, divide by
/// the standard deviation (with `eps` under the root), scale by `gamma`, add `beta`.
pub fn layer_norm(x: &[f32], rows: usize, dim: usize, gamma: &[f32], beta: &[f32], eps: f32) -> Vec<f32> {
    let mut y = vec![0f32; x.len()];
    for r in 0..rows {
        let row = &x[r * dim..(r + 1) * dim];
        let mean = row.iter().sum::<f32>() / dim as f32;
        let var = row.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / dim as f32;
        let inv = 1.0 / (var + eps).sqrt();
        for i in 0..dim {
            y[r * dim + i] = (row[i] - mean) * inv * gamma[i] + beta[i];
        }
    }
    y
}

/// Softmax of a row, in place.
pub fn softmax(row: &mut [f32]) {
    let max = row.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0f32;
    for v in row.iter_mut() {
        *v = (*v - max).exp();
        sum += *v;
    }
    for v in row.iter_mut() {
        *v /= sum;
    }
}

/// The error function, to near `f64` accuracy: a Taylor series near zero, a continued
/// fraction for the complement beyond.
pub fn erf(x: f64) -> f64 {
    let a = x.abs();
    let r = if a < 2.5 {
        // erf x = 2/√π · Σ (-1)ⁿ x^(2n+1) / (n! (2n+1))
        let (mut term, mut sum, mut n) = (a, a, 0.0f64);
        while term.abs() > 1e-17 * sum.abs() && n < 200.0 {
            n += 1.0;
            term *= -a * a / n;
            sum += term / (2.0 * n + 1.0);
        }
        sum * 2.0 / std::f64::consts::PI.sqrt()
    } else if a > 6.0 {
        1.0
    } else {
        // erfc x = e^(-x²)/(x√π) · 1/(1+ 1/(2x²)/(1+ 2/(2x²)/(1+ …))), evaluated bottom up.
        let t = 2.0 * a * a;
        let mut f = 1.0f64;
        for k in (1..=60).rev() {
            f = 1.0 + (k as f64 / t) / f;
        }
        1.0 - (-a * a).exp() / (a * std::f64::consts::PI.sqrt() * f)
    };
    if x < 0.0 { -r } else { r }
}

/// GELU, the exact form `x · Φ(x)` PyTorch's `gelu` computes.
pub fn gelu(x: f32) -> f32 {
    let x = x as f64;
    (0.5 * x * (1.0 + erf(x / std::f64::consts::SQRT_2))) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erf_values() {
        // From tables of the error function.
        for (x, want) in [(0.0, 0.0), (0.5, 0.5204998778130465), (1.0, 0.8427007929497149), (2.0, 0.9953222650189527), (3.0, 0.9999779095030014), (-1.0, -0.8427007929497149), (7.0, 1.0)] {
            assert!((erf(x) - want).abs() < 1e-14, "erf({x}) = {}", erf(x));
        }
    }

    #[test]
    fn gelu_values() {
        assert_eq!(gelu(0.0), 0.0);
        assert!((gelu(1.0) - 0.8413447).abs() < 1e-6);
        assert!((gelu(-1.0) + 0.15865526).abs() < 1e-6);
        assert!((gelu(10.0) - 10.0).abs() < 1e-6);
    }

    #[test]
    fn softmax_sums_to_one() {
        let mut r = [1.0f32, 2.0, 3.0, 1000.0];
        softmax(&mut r);
        assert!((r.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert!(r[3] > 0.999);
    }

    #[test]
    fn linear_and_layer_norm() {
        // y = x wᵀ + b with x 2×3, w 2×3.
        let y = linear(&[1.0, 2.0, 3.0, 0.0, 1.0, 0.0], 2, 3, &[1.0, 0.0, 1.0, 0.0, 2.0, 0.0], &[10.0, 20.0], 2);
        assert_eq!(y, [14.0, 24.0, 10.0, 22.0]);
        let n = layer_norm(&[1.0, 2.0, 3.0, 4.0], 1, 4, &[1.0; 4], &[0.0; 4], 0.0);
        assert!(n.iter().sum::<f32>().abs() < 1e-6);
        assert!((n.iter().map(|v| v * v).sum::<f32>() / 4.0 - 1.0).abs() < 1e-6);
    }
}
