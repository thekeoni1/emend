//! The routines under `SIN`, `COS`, `TAN`, their inverses, `ATAN2` and the
//! hyperbolic six (`specs/0075-calc-math-and-statistics.md`, "Math (P1)",
//! and planning's ruling A 1), and under the functions of spread (its
//! rulings K 1 and K 2).
//!
//! The standard library's `f64::sin` and its like call the target's C
//! library, whose last digits differ from one target to the next. These use
//! `+ - * /`, the square root, rounding to a whole number and the bits of a
//! double alone, which IEEE 754 fixes, so a target that computes in SSE2
//! doubles gives the same bits as another: the tests hold them over the same
//! inputs on the host and on i686 musl. A target that computes in x87
//! registers is outside that claim.
//!
//! A number is held as the unevaluated sum of two doubles, about 32 digits
//! ([`Pair`]), and rounded once at the end. The tests compare each result
//! with a value of 90 digits made by another tool.
//!
//! The result is the nearest double for the inputs the tests hold, not for
//! every input. An input built so that the true value lies near the middle of
//! two doubles can give the other of the two, one unit in the last place off,
//! the same one on both targets. Independent checks have shown it of `cos`,
//! `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh` and
//! `atanh`; of `sin` and `acosh` it is likely, and not shown.
//!
//! For `atan2` such an input need not be built. A subnormal quotient y / x can
//! be the exact middle of two doubles, with the angle a hair below it: the
//! even one of the two is given, and the other may be the nearest.
//! `atan2(1.5e-323, 2.0)` is one such.
//!
//! # The methods
//!
//! - Sine and cosine: the angle less a multiple of pi/2, by the Taylor
//!   series. The caller keeps the angle below 2^27.
//! - The exponential: the exponent less a multiple of ln 2, a sixteenth of
//!   it by the series of `e^x - 1`, then four doublings.
//! - The logarithm and the angle of a tangent: a first value in doubles,
//!   then one correction by the exponential, or by the sine and cosine.
//! - The rest by their identities from these.
//!
//! - The functions of spread of a list of numbers, or of two
//!   (`VAR`, `SKEW`, `CORREL`, `SLOPE` and their like; rulings K 1 and
//!   K 2): [`List`].
//! - The geometric mean: [`Product`], then the logarithm and the exponential.
//!
//! Near 0 `sinh` and `tanh` take their series, and `asinh` and `atanh` give
//! their argument back below 2^-27: their identities would lose it.

/// The sum of two doubles, the second at most half a last bit of the first.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pair(f64, f64);

/// pi/2 is the sum of the pair and of a third double.
const HALF_PI: Pair = Pair(std::f64::consts::FRAC_PI_2, 6.123233995736766e-17);
const HALF_PI_THIRD: f64 = -1.4973849048591698e-33;
const LN_2: Pair = Pair(std::f64::consts::LN_2, 2.3190468138462996e-17);

/// 2^-27: below it the argument of `asinh` and `atanh` is the result, the
/// next term of the series being less than a quarter of the last bit.
const SMALL: f64 = 1.0 / 134_217_728.0;

/// The exact sum of two doubles, the first the larger in size.
fn ordered(a: f64, b: f64) -> Pair {
    let s = a + b;
    Pair(s, b - (s - a))
}

/// A double as two of half its length.
fn halves(a: f64) -> (f64, f64) {
    let c = 134_217_729.0 * a;
    let high = c - (c - a);
    (high, a - high)
}

/// The exact product of two doubles, each below 2^996.9 in size: from about
/// 2^997 `halves` passes the doubles.
fn product(a: f64, b: f64) -> Pair {
    let p = a * b;
    let (ah, al) = halves(a);
    let (bh, bl) = halves(b);
    Pair(p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

impl Pair {
    /// A double.
    pub(super) fn new(a: f64) -> Pair {
        Pair(a, 0.0)
    }

    /// The exact sum of two doubles.
    pub(super) fn sum(a: f64, b: f64) -> Pair {
        let s = a + b;
        let t = s - a;
        Pair(s, (a - (s - t)) + (b - t))
    }

    /// The double nearest the sum.
    pub(super) fn double(self) -> f64 {
        self.0
    }

    fn add(self, o: Pair) -> Pair {
        let s = Pair::sum(self.0, o.0);
        let t = Pair::sum(self.1, o.1);
        let u = ordered(s.0, s.1 + t.0);
        ordered(u.0, u.1 + t.1)
    }

    fn sub(self, o: Pair) -> Pair {
        self.add(o.scale(-1.0))
    }

    pub(super) fn mul(self, o: Pair) -> Pair {
        let p = product(self.0, o.0);
        ordered(p.0, p.1 + (self.0 * o.1 + self.1 * o.0))
    }

    /// Three quotients in doubles, each of what the last one leaves.
    pub(super) fn div(self, o: Pair) -> Pair {
        let q = self.0 / o.0;
        let left = self.sub(o.mul(Pair::new(q)));
        let r = left.0 / o.0;
        let left = left.sub(o.mul(Pair::new(r)));
        ordered(q, r).add(Pair::new(left.0 / o.0))
    }

    fn sqrt(self) -> Pair {
        if self.0 <= 0.0 {
            return Pair::new(0.0);
        }
        let s = self.0.sqrt();
        ordered(s, self.sub(product(s, s)).0 / (2.0 * s))
    }

    /// Times a power of two, or -1: exact.
    pub(super) fn scale(self, by: f64) -> Pair {
        Pair(self.0 * by, self.1 * by)
    }

    /// Less `k` times a constant.
    fn less(self, k: f64, constant: Pair) -> Pair {
        self.sub(product(k, constant.0)).sub(product(k, constant.1))
    }
}

/// 2^k, k from -1022 to 1023.
fn power_of_two(k: i32) -> f64 {
    f64::from_bits(((k + 1023) as u64) << 52)
}

/// The sum of `first` and the terms after it, each the last one times
/// `square` over n (n + 1), n going up by 2.
fn series(first: Pair, square: Pair, mut n: f64) -> Pair {
    let (mut term, mut total) = (first, first);
    while term.0.abs() > total.0.abs() * 1e-33 {
        term = term.mul(square).div(Pair::new(n * (n + 1.0)));
        total = total.add(term);
        n += 2.0;
    }
    total
}

/// The sine and the cosine of an angle below 2^27 in size.
fn sine_cosine(x: f64) -> (Pair, Pair) {
    let k = (x / HALF_PI.0).round();
    let r = Pair::new(x)
        .less(k, HALF_PI)
        .sub(Pair::new(k * HALF_PI_THIRD));
    let square = r.mul(r).scale(-1.0);
    let sine = series(r, square, 2.0);
    let cosine = series(Pair::new(1.0), square, 1.0);
    match k.rem_euclid(4.0) as u8 {
        0 => (sine, cosine),
        1 => (cosine, sine.scale(-1.0)),
        2 => (sine.scale(-1.0), cosine.scale(-1.0)),
        _ => (cosine.scale(-1.0), sine),
    }
}

/// e^x as m and k, the value m times 2^k; x below 1000 in size.
fn exponential(x: f64) -> (Pair, i32) {
    let k = (x / LN_2.0).round();
    let r = Pair::new(x).less(k, LN_2).scale(1.0 / 16.0);
    let (mut term, mut total, mut n) = (r, r, 2.0);
    while term.0.abs() > total.0.abs() * 1e-33 {
        term = term.mul(r).div(Pair::new(n));
        total = total.add(term);
        n += 1.0;
    }
    // e^2x - 1 is 2 (e^x - 1) + (e^x - 1)^2.
    for _ in 0..4 {
        total = total.scale(2.0).add(total.mul(total));
    }
    (total.add(Pair::new(1.0)), k as i32)
}

/// The logarithm of a number from 1.
fn logarithm(x: Pair) -> Pair {
    let e = ((x.0.to_bits() >> 52) & 0x7ff) as i32 - 1023;
    let half = e / 2;
    let m = x.scale(power_of_two(-half)).scale(power_of_two(half - e));
    // ln m = 2 (z + z^3/3 + ...), z = (m - 1) / (m + 1), in doubles.
    let z = (m.0 - 1.0) / (m.0 + 1.0);
    let mut y = 0.0;
    for i in (0..=20).rev() {
        y = y * z * z + 2.0 / f64::from(2 * i + 1);
    }
    y *= z;
    // Then y + 2q, q = (m - e^y) / (m + e^y), so small that q^3 is past the
    // pair's last digit.
    let (p, k) = exponential(y);
    let p = p.scale(power_of_two(k));
    let q = m.sub(p).div(m.add(p));
    LN_2.mul(Pair::new(f64::from(e)))
        .add(Pair::new(y).add(q.scale(2.0)))
}

/// The angle whose tangent is t, t from -1 to 1.
fn small_angle(t: Pair) -> Pair {
    // The angle is four times that of u, in doubles.
    let mut u = t.0;
    for _ in 0..2 {
        u /= 1.0 + (1.0 + u * u).sqrt();
    }
    let mut y = 0.0;
    for i in (0..=16).rev() {
        y = 1.0 / f64::from(2 * i + 1) - y * u * u;
    }
    y *= 4.0 * u;
    // Then y + d, d the tangent of what is left, so small that d^3 is past
    // the pair's last digit.
    let (sine, cosine) = sine_cosine(y);
    let d = t.mul(cosine).sub(sine).div(cosine.add(t.mul(sine)));
    Pair::new(y).add(d)
}

/// The angle of the point (x, y), not both 0; -0 is taken as 0.
fn angle(y: Pair, x: Pair) -> f64 {
    let steep = y.0.abs() > x.0.abs();
    let (a, b) = if steep { (x, y) } else { (y, x) };
    let q = a.0 / b.0;
    // The angle from the nearer axis. A quotient below 2^-60 is more than that
    // angle by less than 2^-121 of it, and is taken for it, rounded once; its
    // numbers may be too far apart for a pair.
    let from_axis = if q.abs() < 1.0 / (1u64 << 60) as f64 {
        Pair::new(q)
    } else {
        let by = if b.0.abs() > power_of_two(500) {
            power_of_two(-600)
        } else if b.0.abs() < power_of_two(-400) {
            power_of_two(600)
        } else {
            1.0
        };
        small_angle(a.scale(by).div(b.scale(by)))
    };
    let turn = |from: Pair| if y.0 < 0.0 { from.scale(-1.0) } else { from };
    if steep {
        turn(HALF_PI).sub(from_axis).double()
    } else if x.0 < 0.0 {
        turn(HALF_PI.scale(2.0)).add(from_axis).double()
    } else {
        from_axis.double()
    }
}

pub(super) fn sin(x: f64) -> f64 {
    sine_cosine(x).0.double()
}

pub(super) fn cos(x: f64) -> f64 {
    sine_cosine(x).1.double()
}

pub(super) fn tan(x: f64) -> f64 {
    let (sine, cosine) = sine_cosine(x);
    sine.div(cosine).double()
}

/// The square root of 1 - x^2, x from -1 to 1.
fn other_side(x: f64) -> Pair {
    Pair::new(1.0).sub(product(x, x)).sqrt()
}

pub(super) fn asin(x: f64) -> f64 {
    angle(Pair::new(x), other_side(x))
}

pub(super) fn acos(x: f64) -> f64 {
    angle(other_side(x), Pair::new(x))
}

pub(super) fn atan(x: f64) -> f64 {
    atan2(x, 1.0)
}

/// The angle of the point (x, y), not both 0; -0 is taken as 0.
pub(super) fn atan2(y: f64, x: f64) -> f64 {
    angle(Pair::new(y), Pair::new(x))
}

/// Half of e^x - e^-x and of e^x + e^-x, x from 0 to 1000, each to be
/// multiplied by 2^k.
fn half_sums(x: f64) -> (Pair, Pair, i32) {
    let (up, k) = exponential(x);
    // Below 2^-1000 the other is far under the last bit, and stops there.
    let down = Pair::new(1.0)
        .div(up)
        .scale(power_of_two((-2 * k).max(-1000)));
    (up.sub(down).scale(0.5), up.add(down).scale(0.5), k)
}

/// A pair times 2^k, k from -2045 to 2046, past the doubles infinite.
fn raised(x: Pair, k: i32) -> f64 {
    x.double() * power_of_two(k / 2) * power_of_two(k - k / 2)
}

/// Past the doubles, infinite.
pub(super) fn sinh(x: f64) -> f64 {
    let size = x.abs();
    let result = if size < 0.3 {
        series(Pair::new(size), product(size, size), 2.0).double()
    } else if size < 1000.0 {
        let (sine, _, k) = half_sums(size);
        raised(sine, k)
    } else {
        f64::INFINITY
    };
    result.copysign(x)
}

/// Past the doubles, infinite.
pub(super) fn cosh(x: f64) -> f64 {
    if x.abs() >= 1000.0 {
        return f64::INFINITY;
    }
    let (_, cosine, k) = half_sums(x.abs());
    raised(cosine, k)
}

pub(super) fn tanh(x: f64) -> f64 {
    let size = x.abs();
    let result = if size < 0.3 {
        let square = product(size, size);
        series(Pair::new(size), square, 2.0)
            .div(series(Pair::new(1.0), square, 1.0))
            .double()
    } else if size < 1000.0 {
        let (sine, cosine, _) = half_sums(size);
        sine.div(cosine).double()
    } else {
        1.0
    };
    result.copysign(x)
}

/// ln(x + sqrt(x^2 + one)), one 1 or -1; x from 0, or from 1 with -1.
fn inverse(x: f64, one: f64) -> f64 {
    if x > 1e8 {
        // ln 2x + one / 4x^2, the next term below 1e-32.
        return logarithm(Pair::new(x))
            .add(LN_2)
            .add(Pair::new(0.25 * one / x / x))
            .double();
    }
    let root = product(x, x).add(Pair::new(one)).sqrt();
    logarithm(root.add(Pair::new(x))).double()
}

pub(super) fn asinh(x: f64) -> f64 {
    if x.abs() < SMALL {
        return x;
    }
    inverse(x.abs(), 1.0).copysign(x)
}

/// x from 1.
pub(super) fn acosh(x: f64) -> f64 {
    inverse(x, -1.0)
}

/// x between -1 and 1.
pub(super) fn atanh(x: f64) -> f64 {
    if x.abs() < SMALL {
        return x;
    }
    let size = Pair::new(x.abs());
    let one = Pair::new(1.0);
    logarithm(one.add(size).div(one.sub(size)))
        .scale(0.5)
        .double()
        .copysign(x)
}

/// A list of numbers for the functions of spread: each number less the first,
/// over a power of 2 near the widest distance from the first; then times how
/// many there are, less the sum of these, as a pair. That is the distance from
/// the mean times the count, and the count is divided out last (ruling N 1).
///
/// Taking the first away loses nothing, so numbers far from 0 and close
/// together keep their digits, and equal numbers have a spread of 0. The
/// power of 2 keeps every product of two or more inside the doubles.
///
/// Whole numbers stay whole: while the sums stay below 2^53 nothing is rounded
/// before the last division or root, so a result that is truly 0 is 0.
///
/// Three limits. A value halfway between two doubles can give either, where
/// the pair is a hair to one side of it. Where the terms summed cancel to less
/// than about 10^-14 of their size, the last digits can be wrong, and to less
/// than 10^-30 all of them: over numbers such as 0.7, which no double holds,
/// a result that is truly 0 can be a number of that size. A result below
/// 2^-1021 can be rounded twice, and be the other of two doubles.
pub(super) struct List {
    first: f64,
    /// The power of 2: 2^k.
    k: i32,
    /// The sum of the numbers less the first, over 2^k.
    sum: Pair,
    /// Each number less the mean, over 2^k and times how many there are: whole
    /// numbers stay whole.
    from_mean: Vec<Pair>,
    equal: bool,
}

impl List {
    /// `None` when a number is further from the first than the largest double.
    /// The mean of no number is no number.
    pub(super) fn new(numbers: &[f64]) -> Option<List> {
        let first = numbers.first().copied().unwrap_or(0.0);
        let wide = numbers
            .iter()
            .fold(0.0_f64, |wide, x| wide.max((x - first).abs()));
        if !wide.is_finite() {
            return None;
        }
        // The widest distance over 2^k is from 1 to below 2, or below 1 where
        // it is subnormal.
        let k = ((wide.to_bits() >> 52) as i32 - 1023).max(-1022);
        let (a, b) = (power_of_two(-(k / 2)), power_of_two(-(k - k / 2)));
        let mut from_mean: Vec<Pair> = numbers
            .iter()
            .map(|&x| Pair::sum(x, -first).scale(a).scale(b))
            .collect();
        let sum = from_mean.iter().fold(Pair::new(0.0), |sum, &d| sum.add(d));
        let count = Pair::new(numbers.len() as f64);
        for d in &mut from_mean {
            *d = d.mul(count).sub(sum);
        }
        Some(List {
            first,
            k,
            sum,
            from_mean,
            equal: wide == 0.0,
        })
    }

    /// Whether the numbers are all equal.
    pub(super) fn equal(&self) -> bool {
        self.equal
    }

    /// The sum of the products of the two lists' distances from their means,
    /// over 2^(k + the other's k); the lists have one length.
    fn with(&self, other: &List) -> Pair {
        self.from_mean
            .iter()
            .zip(&other.from_mean)
            .fold(Pair::new(0.0), |sum, (&a, &b)| sum.add(a.mul(b)))
    }

    /// The sum of the squared distances from the mean, over `count`.
    pub(super) fn variance(&self, count: f64) -> f64 {
        covariance(self, self, count)
    }

    /// The sum of the squared distances from the mean.
    pub(super) fn squares(&self) -> f64 {
        self.variance(1.0)
    }

    /// The square root of [`List::variance`]; infinite or 0 where that is,
    /// though the root alone could be inside the doubles (ruling L 6).
    pub(super) fn deviation(&self, count: f64) -> f64 {
        let variance = self.variance(count);
        if variance == 0.0 || variance.is_infinite() {
            return variance;
        }
        let over = self.count().mul(self.count()).mul(Pair::new(count));
        raised(self.with(self).div(over).sqrt(), self.k)
    }

    /// The mean of the distances from the mean, each taken as above 0.
    pub(super) fn distance(&self) -> f64 {
        let sum = self.from_mean.iter().fold(Pair::new(0.0), |sum, &d| {
            sum.add(if d.0 < 0.0 { d.scale(-1.0) } else { d })
        });
        raised(sum.div(self.count().mul(self.count())), self.k)
    }

    /// `SKEW`: n / ((n - 1) (n - 2)) times the sum of the cubed distances
    /// over the cube of the deviation; three numbers or more, not all equal.
    pub(super) fn skewness(&self) -> f64 {
        let n = self.count();
        let (one, two) = (n.sub(Pair::new(1.0)), n.sub(Pair::new(2.0)));
        let variance = self.with(self).div(one);
        let cubes = self
            .from_mean
            .iter()
            .fold(Pair::new(0.0), |sum, &d| sum.add(d.mul(d).mul(d)));
        cubes
            .div(variance.mul(variance.sqrt()))
            .mul(n)
            .div(one.mul(two))
            .double()
    }

    /// `KURT`: n (n + 1) / ((n - 1) (n - 2) (n - 3)) times the sum of the
    /// fourth powers of the distances over that of the deviation, less
    /// 3 (n - 1)^2 / ((n - 2) (n - 3)); four numbers or more, not all equal.
    pub(super) fn kurtosis(&self) -> f64 {
        let n = self.count();
        let less = |by: f64| n.sub(Pair::new(by));
        let squares = self.with(self);
        let squares = squares.mul(squares);
        let fourths = self.from_mean.iter().fold(Pair::new(0.0), |sum, &d| {
            let square = d.mul(d);
            sum.add(square.mul(square))
        });
        fourths
            .mul(n.mul(less(-1.0)))
            .sub(squares.mul(less(1.0)).mul(Pair::new(3.0)))
            .div(squares)
            .mul(less(1.0))
            .div(less(2.0).mul(less(3.0)))
            .double()
    }

    /// How many numbers.
    fn count(&self) -> Pair {
        Pair::new(self.from_mean.len() as f64)
    }

    /// The mean of the numbers.
    pub(super) fn mean(&self) -> f64 {
        if self.equal {
            return self.first;
        }
        raised(self.start().add(self.sum.div(self.count())), self.k)
    }

    /// The first number over 2^k; the numbers not equal.
    fn start(&self) -> Pair {
        let (a, b) = (
            power_of_two(-(self.k / 2)),
            power_of_two(-(self.k - self.k / 2)),
        );
        Pair::new(self.first).scale(a).scale(b)
    }
}

/// The sum of the products of the distances from the means, over `count`.
pub(super) fn covariance(x: &List, y: &List, count: f64) -> f64 {
    let over = x.count().mul(x.count()).mul(Pair::new(count));
    raised(x.with(y).div(over), x.k + y.k)
}

/// The correlation of two lists, neither of equal numbers.
pub(super) fn correlation(x: &List, y: &List) -> f64 {
    let spreads = x.with(x).sqrt().mul(y.with(y).sqrt());
    x.with(y).div(spreads).double()
}

/// The slope of the least-squares line of `y` over `x`, the `x` not equal.
pub(super) fn slope(x: &List, y: &List) -> f64 {
    raised(x.with(y).div(x.with(x)), y.k - x.k)
}

/// The square of the correlation, rounded once.
pub(super) fn determination(x: &List, y: &List) -> f64 {
    let across = x.with(y);
    across.div(x.with(x)).mul(across.div(y.with(y))).double()
}

/// `STEYX`: the root of what the least-squares line leaves of the squared
/// distances of `y`, over the count less 2; the `x` not equal. For points very
/// near a line what is left can have few right digits, and below 0 it is 0.
pub(super) fn error_of_line(x: &List, y: &List) -> f64 {
    let (across, squares) = (x.with(y), x.with(x));
    let left = y.with(y).mul(squares).sub(across.mul(across));
    let n = x.count();
    let over = squares.mul(n).mul(n).mul(n.sub(Pair::new(2.0)));
    raised(left.div(over).sqrt(), y.k)
}

/// The least-squares line's value at `at`, the `x` not equal: the mean of `y`
/// and the slope times the distance of `at` from the mean of `x`, over one
/// divisor. It can be no number where `at` is more than about 2^950 times the
/// widest distance of `x` away.
pub(super) fn line_at(at: f64, x: &List, y: &List) -> f64 {
    if y.equal {
        return y.first;
    }
    let (a, b) = (power_of_two(-(x.k / 2)), power_of_two(-(x.k - x.k / 2)));
    let n = x.count();
    let from = Pair::sum(at, -x.first).scale(a).scale(b).mul(n).sub(x.sum);
    let squares = x.with(x);
    let above = y
        .start()
        .mul(n)
        .add(y.sum)
        .mul(squares)
        .add(x.with(y).mul(from));
    raised(above.div(squares.mul(n)), y.k)
}

/// The product of numbers above 0, as a pair from 1 to below 2 and a power of
/// 2, so that it never passes the doubles.
pub(super) struct Product {
    m: Pair,
    /// The power of 2.
    e: i64,
    count: i64,
}

impl Product {
    pub(super) fn new() -> Product {
        Product {
            m: Pair::new(1.0),
            e: 0,
            count: 0,
        }
    }

    /// Times a number above 0.
    pub(super) fn take(&mut self, x: f64) {
        // A subnormal number has its first bit in another place.
        let (x, less) = if x < f64::MIN_POSITIVE {
            (x * power_of_two(54), 54)
        } else {
            (x, 0)
        };
        let bits = x.to_bits();
        let m = f64::from_bits(bits & 0xf_ffff_ffff_ffff | 1023 << 52);
        self.m = self.m.mul(Pair::new(m));
        self.e += (bits >> 52) as i64 - 1023 - less;
        if self.m.0 >= 2.0 {
            self.m = self.m.scale(0.5);
            self.e += 1;
        }
        self.count += 1;
    }

    /// The geometric mean of the numbers taken, one or more: e^(ln of the
    /// product, over the count), the whole part of the power's share last.
    pub(super) fn mean(&self) -> f64 {
        let (whole, rest) = (self.e.div_euclid(self.count), self.e.rem_euclid(self.count));
        let l = logarithm(self.m)
            .add(LN_2.mul(Pair::new(rest as f64)))
            .div(Pair::new(self.count as f64));
        let (p, k) = exponential(l.0);
        raised(p.add(p.scale(l.1)), whole as i32 + k)
    }
}

/// The mean of numbers whose sum is held as a pair, over a power of 2 near the
/// largest, so that it never passes the doubles. The limits of [`List`] on
/// terms that cancel and on a result below 2^-1021 are its limits too.
pub(super) fn plain_mean(numbers: &[f64]) -> f64 {
    let size = numbers.iter().fold(0.0_f64, |size, x| size.max(x.abs()));
    let k = ((size.to_bits() >> 52) as i32 - 1023).max(-1022);
    let (a, b) = (power_of_two(-(k / 2)), power_of_two(-(k - k / 2)));
    let sum = numbers
        .iter()
        .fold(Pair::new(0.0), |sum, &x| sum.add(Pair::new(x * a * b)));
    raised(sum.div(Pair::new(numbers.len() as f64)), k)
}

#[cfg(test)]
mod tests;
