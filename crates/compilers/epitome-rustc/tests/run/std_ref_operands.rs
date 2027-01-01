//! An arithmetic operator whose right operand's type is not known when the left is
//! checked and ends as a reference (`f64 - &f64`): it is `impl Sub<&f64> for f64`, not the
//! built-in operator, though the left side is a number. The item of `zip(&v)` is such a
//! type until the iterator is worked out, and a method call on the result needs the
//! result's type at once.

fn main() {
    let a = [1.5f32, -2.25, 4.0];
    let b = vec![2.0f64, 0.25, 4.5];
    let mut worst = 0.0f64;
    let mut n = 0;
    for (g, w) in a.iter().zip(&b) {
        let d = (*g as f64 - w).abs();
        worst = worst.max(d);
        if d > 0.4 {
            n += 1;
        }
    }
    println!("{worst} {n}");

    // The same with the other operators, the reference on either side, and integers.
    let ints = vec![7i64, -3, 12];
    let mut s = 0i64;
    for (i, w) in (0i64..).zip(&ints) {
        s += (i * 10 + w).pow(2) - (w * i);
        s += (100 - w).abs() % 7;
        s += (i + w) / 2;
    }
    println!("{s}");

    let fs = vec![0.5f32, 1.5, -2.0];
    let t: f32 = fs.iter().map(|x| 2.0f32 * x + 1.0).sum();
    let u: Vec<f64> = b.iter().zip(&fs).map(|(x, y)| (*x * 2.0 + *y as f64).sqrt().max(1.0)).collect();
    println!("{t} {u:?}");

    // A comparison with a reference whose type is found late.
    let c = b.iter().zip(&a).filter(|(x, y)| **x > **y as f64).count();
    println!("{c}");
}
