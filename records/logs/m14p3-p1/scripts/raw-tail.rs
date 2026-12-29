
pub fn raw(n: &str, x: f64, y: f64) -> Option<(f64, f64, i32)> {
    let p = |v: Pair| Some((v.0, v.1, 0));
    match n {
        "exp" if x.abs() < 700.0 => { let (m, k) = exponential(Pair::new(x)); Some((m.0, m.1, k)) }
        "ln" => p(logarithm(Pair::new(x))),
        "log10" => p(logarithm(Pair::new(x)).div(LN_10)),
        "log2" => p(logarithm(Pair::new(x)).div(LN_2)),
        "ln1p" => p(Growth::new(x).0),
        "pow" => { let z = logarithm(Pair::new(x)).mul(Pair::new(y)); if z.0.abs() > 700.0 || y.fract() == 0.0 && y.abs() <= WHOLE { return None; } let (m, k) = exponential(z); Some((m.0, m.1, k)) }
        "less" => { let z = Growth::new(x).0.mul(Pair::new(y)); if z.0.abs() < 0.34 { p(less_one(z)) } else { None } }
        _ => None,
    }
}
