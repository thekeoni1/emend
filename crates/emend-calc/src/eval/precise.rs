//! The routines under `SIN`, `COS`, `TAN`, their inverses, `ATAN2` and the
//! hyperbolic six (`specs/0075-calc-math-and-statistics.md`, "Math (P1)",
//! and planning's ruling A 1), and under the functions of spread (its
//! rulings K 1 and K 2), under `EXP`, `LN`, `LOG`, `LOG10`, `POWER` and `^`,
//! and under the growth of money in `PV`, `NPV`, `IRR` and their like
//! (`specs/0076-calc-financial-database-and-limits.md`, "The crate's own
//! routines (P1)", and planning's ruling A), and in `CUMIPMT` and `CUMPRINC`
//! ([`paid`], its "Financial (P2)" and ruling J 3).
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
//! - The power: the exponential of the logarithm times the exponent, but for a
//!   whole exponent up to 34, which multiplies; 1/2, which is the root; a power
//!   of 2 whose result is one too, which is the exponents' product; and a square
//!   to a power that is not whole, which goes by its root. The powers of
//!   1 + rate: [`Growth`].
//! - The rest by their identities from these.
//!
//! - The functions of spread of a list of numbers, or of two
//!   (`VAR`, `SKEW`, `CORREL`, `SLOPE` and their like; rulings K 1 and
//!   K 2): [`List`].
//! - The geometric mean: [`Product`], then the logarithm and the exponential.
//!
//! Near 0 `sinh` and `tanh` take their series, and `asinh` and `atanh` give
//! their argument back below 2^-27: their identities would lose it.
//!
//! # How near the exponential, the logarithms and the powers are
//!
//! Each works its value as a pair, worked to be off by less than 2^-89 of it:
//! 95 units of 2^-106 for the exponential, 135 for a logarithm, and for a power
//! the logarithm's error times up to 745. So the result is the nearest double
//! unless the exact value lies within 2^-36 of a last bit of the middle of two
//! doubles; there it can be the other of the two, the same one on both targets.
//! e^(2^-53) is one such, 2^-107 above the middle: 1 is given, the even one.
//! A whole power up to 34 that lies in the middle exactly goes to the even
//! double, and so does every other power there: it is a power of 2, or one of a
//! square, whose root is taken exactly (specs/0076 ruling F). A discount goes by
//! [`power`] where it can lie there. [`Growth`] itself takes no such care: it can
//! give the odd double of a middle.
//!
//! The claim leaves out [`Growth::less_one`] for results below 2^-969, about
//! 2E-292, where a product is not exact: the smallest can be more than a last
//! bit off, 1.51 at the most seen. The financial functions use these routines
//! in formulas of plain doubles, and carry no such bound.

/// The sum of two doubles, the second at most half a last bit of the first.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pair(f64, f64);

/// pi/2 is the sum of the pair and of a third double.
const HALF_PI: Pair = Pair(std::f64::consts::FRAC_PI_2, 6.123233995736766e-17);
const HALF_PI_THIRD: f64 = -1.4973849048591698e-33;
const LN_2: Pair = Pair(std::f64::consts::LN_2, 2.3190468138462996e-17);
const LN_10: Pair = Pair(std::f64::consts::LN_10, -2.1707562233822494e-16);
/// The largest whole power taken by multiplying: 3^34 has 54 bits, and no
/// larger power of a number but a power of 2 has so few.
const WHOLE: f64 = 34.0;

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

/// The exact product of two doubles, each below 2^996.9 in size, the product
/// itself within the doubles and 0 or from 2^-969: below that the second double
/// loses bits under the least double, as for the smallest arguments of the
/// routines here, whose result is their first term. From about 2^997 `halves`
/// passes the doubles and the second is no number: so for `COMBIN` and `PERMUT`
/// of such an n and a k from 2, and where [`line_at`] says, and the result is
/// `#NUM!`; and for such an exponent in [`power`], which then goes by the
/// logarithm.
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

/// A pair and a bound of its error: how far it can be from the value it stands
/// for (ruling P 1).
///
/// The bound is worked from the operations. With u = 2^-53, a pair's second
/// double is at most u times its first, and a double's `+` or `*` is off by at
/// most u times its result.
///
/// - [`Pair::add`] of a and b rounds twice: a sum of two parts, each at most
///   u (|a| + |b|), and one of at most u (|a| + |b|). Off by 3 u^2 (|a| + |b|).
/// - [`Pair::mul`] leaves out the product of the second doubles, u^2 |a b|. It
///   rounds two products of at most u |a b|, their sum of at most 2 u |a b|,
///   and a sum of at most 3 u |a b|. Off by (1 + 2 + 2 + 3) u^2 |a b|.
///
/// The constants below are one more each. That covers the terms in u^3, and the
/// rounding of the bound itself, a sum of doubles above 0. To these come the
/// errors the operands bring.
#[derive(Clone, Copy)]
struct Held {
    value: Pair,
    off: f64,
}

/// u^2.
const SQUARE_OF_U: f64 = 1.0 / (9_007_199_254_740_992.0 * 9_007_199_254_740_992.0);
const OFF_ADD: f64 = 4.0 * SQUARE_OF_U;
const OFF_MUL: f64 = 9.0 * SQUARE_OF_U;

impl Held {
    /// A pair that is exact.
    fn exact(value: Pair) -> Held {
        Held { value, off: 0.0 }
    }

    fn size(self) -> f64 {
        self.value.0.abs()
    }

    fn add(self, o: Held) -> Held {
        Held {
            value: self.value.add(o.value),
            off: self.off + o.off + OFF_ADD * (self.size() + o.size()),
        }
    }

    fn sub(self, o: Held) -> Held {
        self.add(Held {
            value: o.value.scale(-1.0),
            off: o.off,
        })
    }

    fn mul(self, o: Held) -> Held {
        Held {
            value: self.value.mul(o.value),
            off: self.off * o.size()
                + self.size() * o.off
                + self.off * o.off
                + OFF_MUL * (self.size() * o.size()),
        }
    }

    /// 0 for a value no larger than its error can be: it may be nothing else.
    fn or_0(self) -> Pair {
        self.or_exact_0().value
    }

    /// The same, for more work: that 0 is then exact, and another value keeps
    /// its bound.
    fn or_exact_0(self) -> Held {
        if self.size().is_finite() && self.size() <= self.off + BELOW {
            return Held::exact(Pair::new(0.0));
        }
        self
    }
}

/// More than the operations on a [`List`] can lose where a part of a number or
/// of a product falls below the doubles: each loses less than 2^-1070, and the
/// cube of the count bounds how often it is counted. Nothing limits the count,
/// and this holds to 2^50 numbers, more than a memory has.
const BELOW: f64 = f64::from_bits((1023 - 900) << 52);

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

/// e^r - 1, r at most half of ln 2 in size: a sixteenth of it by the series,
/// then four doublings.
fn less_one(r: Pair) -> Pair {
    let r = r.scale(1.0 / 16.0);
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
    total
}

/// e^x as m and k, the value m times 2^k; x at most 1000 in size, or a last bit
/// more, and from -1600 in [`paid`].
fn exponential(x: Pair) -> (Pair, i32) {
    let k = (x.0 / LN_2.0).round();
    (less_one(x.less(k, LN_2)).add(Pair::new(1.0)), k as i32)
}

/// A finite number above 0 as m, from 1 to below 2, and e, the number m times
/// 2^e. An infinite one gives an infinite m.
fn parts(x: Pair) -> (Pair, i32) {
    let (x, less) = if x.0 < f64::MIN_POSITIVE {
        (x.scale(power_of_two(54)), 54)
    } else {
        (x, 0)
    };
    let e = (x.0.to_bits() >> 52) as i32 - 1023;
    let half = e / 2;
    let m = x.scale(power_of_two(-half)).scale(power_of_two(half - e));
    (m, e - less)
}

/// The logarithm of a finite number above 0. An infinite one gives no number.
fn logarithm(x: Pair) -> Pair {
    let (mut m, mut e) = parts(x);
    if m.0 > std::f64::consts::SQRT_2 {
        m = m.scale(0.5);
        e += 1;
    }
    // ln m = 2 (z + z^3/3 + ...), z = f / (2 + f), f = m - 1, in doubles.
    let f = m.sub(Pair::new(1.0));
    let z = f.0 / (2.0 + f.0);
    let mut y = 0.0;
    for i in (0..=20).rev() {
        y = y * z * z + 2.0 / f64::from(2 * i + 1);
    }
    y *= z;
    // Then y + 2q, q = (m - e^y) / (m + e^y), so small that q^3 is past the
    // pair's last digit. Both less 1, so that a number near 1 keeps its digits.
    let p = less_one(Pair::new(y));
    let q = f.sub(p).div(f.add(p).add(Pair::new(2.0)));
    LN_2.mul(Pair::new(f64::from(e)))
        .add(Pair::new(y).add(q.scale(2.0)))
}

/// The double nearest a pair above 0 times 2^k: infinite past the doubles, and
/// rounded once where it is subnormal.
fn rounded(x: Pair, k: i32) -> f64 {
    let e = (x.0.to_bits() >> 52) as i32 - 1023 + k;
    if e > 1023 {
        return f64::INFINITY;
    }
    if e < -1080 {
        return 0.0;
    }
    if e >= -1022 {
        return raised(x, k);
    }
    // The least double over 2^k, and a number whose last bit it is.
    let last = power_of_two(-1074 - k);
    let above = last * 4_503_599_627_370_496.0;
    let sum = Pair::sum(above, x.0);
    let half = last * 0.5;
    let more = if sum.1 == half && x.1 > 0.0 {
        last
    } else if sum.1 == -half && x.1 < 0.0 {
        -last
    } else {
        0.0
    };
    raised(Pair::new(sum.0 - above + more), k)
}

/// e^x.
fn exponential_of(x: Pair) -> f64 {
    if x.0.abs() > 1000.0 {
        return if x.0 > 0.0 { f64::INFINITY } else { 0.0 };
    }
    let (m, k) = exponential(x);
    rounded(m, k)
}

pub(super) fn exp(x: f64) -> f64 {
    exponential_of(Pair::new(x))
}

/// x above 0, as in the two below. `NPER`'s quotient can be infinite: no number,
/// as in [`logarithm`].
pub(super) fn ln(x: f64) -> f64 {
    logarithm(Pair::new(x)).double()
}

pub(super) fn log10(x: f64) -> f64 {
    logarithm(Pair::new(x)).div(LN_10).double()
}

pub(super) fn log2(x: f64) -> f64 {
    logarithm(Pair::new(x)).div(LN_2).double()
}

/// The square root of m times 2^e, m from 1 to below 2, where it is a double.
fn exact_root(m: f64, e: i32) -> Option<f64> {
    let odd = e.rem_euclid(2);
    let m = m * power_of_two(odd);
    let root = m.sqrt();
    let square = product(root, root);
    (square.0 == m && square.1 == 0.0).then(|| root * power_of_two((e - odd) / 2))
}

/// x^y: 1 for y 0 or x 1, infinite for x 0 and y below 0, and no number for x
/// below 0 and y not whole.
pub(super) fn power(x: f64, y: f64) -> f64 {
    if y == 0.0 || x == 1.0 {
        return 1.0;
    }
    if x == 0.0 {
        return if y > 0.0 { 0.0 } else { f64::INFINITY };
    }
    if x < 0.0 {
        return if y.fract() != 0.0 {
            f64::NAN
        } else if y.rem_euclid(2.0) == 1.0 {
            -power(-x, y)
        } else {
            power(-x, y)
        };
    }
    if y == 0.5 {
        return x.sqrt();
    }
    let size = y.abs();
    if y.fract() == 0.0 && size <= WHOLE {
        // The exact product while a double and one bit hold it, so that a
        // result halfway between two doubles goes to the even one.
        let (m, e) = parts(Pair::new(x));
        let n = size as u32;
        let mut p = m;
        for bit in (0..n.ilog2()).rev() {
            p = p.mul(p);
            if n >> bit & 1 == 1 {
                p = p.mul(m);
            }
        }
        // 1/x is then the division's own double for every x: each x whose 1/x
        // lies near enough the middle of two doubles to miss was tried.
        return if y > 0.0 {
            rounded(p, e * n as i32)
        } else {
            rounded(Pair::new(1.0).div(p), -e * n as i32)
        };
    }
    // A power of 2 whose result is one too, exact: 2^-1075, the middle of 0
    // and the least double, goes to 0, the even one.
    let (m, e) = parts(Pair::new(x));
    let whole = product(f64::from(e), y);
    if m.0 == 1.0 && whole.1 == 0.0 && whole.0.fract() == 0.0 {
        return rounded(m, whole.0 as i32);
    }
    // A power that is not whole is a double or a middle only of a square, and
    // is then the root to twice the power, which the way above takes exactly
    // once it is whole: past 34 no number but a power of 2 has one so short.
    if y.fract() != 0.0
        && let Some(root) = exact_root(m.0, e)
    {
        return power(root, 2.0 * y);
    }
    let l = logarithm(Pair::new(x));
    let about = l.0 * y;
    if about.abs() > 1000.0 {
        return if about > 0.0 { f64::INFINITY } else { 0.0 };
    }
    exponential_of(l.mul(Pair::new(y)))
}

/// The powers of 1 + rate, the rate above -1, by ln(1 + rate): 1 + rate is
/// taken as an exact pair, so a small rate keeps its digits.
pub(super) struct Growth(Pair);

/// 2^-60: below it the terms after the second of the series of ln(1 + x) and
/// of e^x - 1 are under 2^-121 of the result. The second is kept, and the
/// longer ways would lose the digits of the smallest numbers.
const TINY: f64 = 1.0 / (1u64 << 60) as f64;

impl Growth {
    /// The rate finite and above -1, for each caller to see to.
    pub(super) fn new(rate: f64) -> Growth {
        #[cfg(test)]
        assert!(rate.is_nan() || rate > -1.0, "no growth at {rate}");
        if rate.abs() < TINY {
            return Growth(ordered(rate, -0.5 * rate * rate));
        }
        Growth(logarithm(Pair::sum(1.0, rate)))
    }

    /// The growth that is a number above 0, for each caller to see to.
    pub(super) fn of(x: f64) -> Growth {
        #[cfg(test)]
        assert!(x > 0.0, "no logarithm of {x}");
        Growth(logarithm(Pair::new(x)))
    }

    /// This growth over some periods as one.
    pub(super) fn over(&self, periods: f64) -> Growth {
        Growth(self.0.mul(Pair::new(periods)))
    }

    /// Both growths, one after the other.
    pub(super) fn and(&self, other: &Growth) -> Growth {
        Growth(self.0.add(other.0))
    }

    /// The root of this growth to some steps.
    pub(super) fn root(&self, steps: f64) -> Growth {
        Growth(self.0.div(Pair::new(steps)))
    }

    /// ln(1 + rate).
    pub(super) fn logarithm(&self) -> f64 {
        self.0.double()
    }

    /// (1 + rate)^periods.
    pub(super) fn at(&self, periods: f64) -> f64 {
        match self.exponent(periods) {
            Ok(x) => exponential_of(x),
            Err(end) => end,
        }
    }

    /// (1 + rate)^periods - 1. The smallest results can be more than a last bit
    /// off: below 2^-969 [`product`] is not exact.
    pub(super) fn less_one(&self, periods: f64) -> f64 {
        let x = match self.exponent(periods) {
            Ok(x) => x,
            Err(end) => return end - 1.0,
        };
        if x.0.abs() < TINY {
            return x.add(Pair::new(0.5 * x.0 * x.0)).double();
        }
        if x.0.abs() < 0.34 {
            return less_one(x).double();
        }
        let (m, k) = exponential(x);
        if k > 1000 {
            return rounded(m, k);
        }
        // Below 2^-200 it is far under the last bit of 1, and stops there.
        m.scale(power_of_two(k.max(-200)))
            .sub(Pair::new(1.0))
            .double()
    }

    /// ln(1 + rate) times the periods, or the power itself where that is past
    /// the doubles or 0.
    fn exponent(&self, periods: f64) -> Result<Pair, f64> {
        let about = self.0.0 * periods;
        if about > 1000.0 {
            return Err(f64::INFINITY);
        }
        if about < -1000.0 {
            return Err(0.0);
        }
        // A product of a pair takes numbers below 2^996 alone.
        let (log, periods) = if periods.abs() > power_of_two(900) {
            (
                self.0.scale(power_of_two(200)),
                periods * power_of_two(-200),
            )
        } else {
            (self.0, periods)
        };
        Ok(log.mul(Pair::new(periods)))
    }
}

/// n A and n B, for y = n ln(1 + rate): A is (1 - e^-y) / y, the mean of e^-t
/// over t from 0 to y, and B is 1 - A. Near 0 B is worked by its series, so that
/// it keeps its digits.
fn shares(n: Pair, log: Pair) -> (Pair, Pair) {
    let about = n.0 * log.0;
    if about.abs() < 0.34 {
        // y/2 - y^2/6 + y^3/24 and so on.
        let y = n.mul(log);
        let mut term = y.scale(0.5);
        let (mut total, mut i) = (term, 3.0);
        while term.0.abs() > total.0.abs() * 1e-33 {
            term = term.mul(y).div(Pair::new(-i));
            total = total.add(term);
            i += 1.0;
        }
        let b = n.mul(total);
        return (n.sub(b), b);
    }
    let one = Pair::new(1.0);
    let gone = if about > 1000.0 {
        one
    } else {
        // Below 2^-200 it is far under the last bit of 1, and stops there.
        let (m, k) = exponential(n.mul(log).scale(-1.0));
        one.sub(m.scale(power_of_two(k.max(-200))))
    };
    let a = gone.div(log);
    (a, n.sub(a))
}

/// What a loan of `present` pays from the period `first` to `last` of
/// `periods`, as (interest, principal): `CUMIPMT` and `CUMPRINC` with the sign
/// turned. `due` is a payment at each period's start, where the first one is
/// all principal. The rate and the present are above 0; the periods whole
/// numbers, 1 <= first <= last <= periods.
///
/// With L = ln(1 + rate), n the periods, m those paid, h those left after
/// `last`, and A and B of [`shares`]:
///
/// - principal: present m e^(-h L) A(m) / (n A(n));
/// - interest: present m ((rate - L) / L + B(m) + (1 - e^(-h L)) A(m)) /
///   (n A(n));
///
/// both over 1 + rate where `due`. The interest is the payments less the
/// principal, written so that no two terms cancel: each is 0 or above.
///
/// Each result is off by less than 2^-88 of itself, and rounded once: it is the
/// nearest double unless the exact value lies within 2^-35 of a last bit of the
/// middle of two doubles, for periods below 2^190 and a rate up to 1E299 over
/// the periods. A rate of 1 or 2 a period meets such: over a long loan its
/// interest is a hair under present times rate times m, which can be a middle.
/// There it can be the other of the two, the same one on both targets.
/// So can a result that lies on a middle exactly, but for the interest of a first
/// period: it is the one product present times rate, and goes to the even one. Past those limits digits can be
/// lost, or the result be no number.
pub(super) fn paid(
    rate: f64,
    periods: f64,
    present: f64,
    first: f64,
    last: f64,
    due: bool,
) -> (f64, f64) {
    // So small a rate leaves the principal alone and stands in the interest as
    // a factor, to far under the pair's last digit: taken times 2^300.
    let (scaled, less) = if rate < power_of_two(-600) && periods < power_of_two(190) {
        (rate * power_of_two(300), 300)
    } else {
        (rate, 0)
    };
    let log = Growth::new(scaled).0;
    let one = Pair::new(1.0);
    let opening = due && first == 1.0;
    let from = if opening { 2.0 } else { first };
    let paid = Pair::sum(last, -from).add(one);
    let left = Pair::sum(periods, -last);
    let (all, _) = shares(Pair::new(periods), log);
    let (a, b) = shares(paid, log);
    // (rate - L) / L.
    let (_, above) = shares(Pair::new(-1.0), log);
    let gone = shares(left, log).0.mul(log);
    // The balance after `last` over what it was: 0 where no present brings it
    // back into the doubles.
    let (m, k) = if left.0 * log.0 > 1600.0 {
        (Pair::new(0.0), 0)
    } else {
        exponential(left.mul(log).scale(-1.0))
    };
    let turn = if due { Pair::sum(1.0, scaled) } else { one };
    let over = all.mul(turn);
    let (money, e) = parts(Pair::new(present));
    // Of its own size first: a principal of 0 beside a present below 1 is else
    // no number.
    let whole = |x: Pair, k: i32| {
        let (x, j) = parts(x.mul(money).div(over));
        rounded(x, j + k + e)
    };
    let interest = if first == 1.0 && last == 1.0 && !due {
        present * rate
    } else {
        whole(paid.mul(above).add(b).add(a.mul(gone)), -less)
    };
    let principal = if opening {
        // The first payment, rate / L of the present over n A(n), and the rest.
        whole(
            a.mul(m.scale(power_of_two(k.max(-1000))))
                .add(above.add(one)),
            0,
        )
    } else {
        whole(a.mul(m), k)
    };
    (interest, principal)
}

/// The discounts (1 + rate)^-1, (1 + rate)^-2 and so on, the rate above -1:
/// each the last one times the first, as pairs. The i-th loses at most i times
/// (120 |ln(1 + rate)| + 108) 2^-106 of itself: less than 2^-79 over 2^20, a full
/// column, and more in proportion over a longer list, which nothing refuses.
pub(super) struct Discounts {
    growth: Growth,
    /// 1 + rate, exact.
    base: Pair,
    first: Pair,
    now: Pair,
    period: f64,
}

impl Discounts {
    /// The rate finite and above -1, for each caller to see to.
    pub(super) fn new(rate: f64) -> Discounts {
        let growth = Growth::new(rate);
        let (m, k) = exponential(growth.0.scale(-1.0));
        Discounts {
            first: m.scale(power_of_two(k.max(-1022))),
            now: Pair::new(1.0),
            period: 0.0,
            base: Pair::sum(1.0, rate),
            growth,
        }
    }

    pub(super) fn next(&mut self) -> f64 {
        self.period += 1.0;
        let next = self.now.0 * self.first.0;
        if next > power_of_two(-900) && next < power_of_two(900) {
            self.now = self.now.mul(self.first);
            return self.now.double();
        }
        // Past these a pair loses its second double, and from here on each
        // discount is worked by itself: the running one stands still. One of a
        // double can be 2^-1075, a middle, which `power` takes to 0.
        if self.base.1 == 0.0 {
            return power(self.base.0, -self.period);
        }
        self.growth.at(-self.period)
    }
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
    let (up, k) = exponential(Pair::new(x));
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
/// Where a sum of products, or a difference of two, is no larger than the error
/// its own arithmetic can have made ([`Held`]), the result is 0 (ruling P 1).
/// So a covariance, a slope, a correlation, a skewness, a kurtosis and what a
/// line leaves are 0 wherever the numbers' own value is 0. So is a line's value,
/// but where its slope is given as 0 ([`line_at`]).
///
/// The limits. A value that is not 0 and lies below that bound is given as 0:
/// for a short list, one below some 10^-29 of what the widest distances of the
/// lists alone would give; the bound grows as the count. So a sum whose terms
/// cancel that far is lost, and so is one whose terms are all that small beside
/// them: the covariance of 1, -1, 1E-40, -1E-40 and 0, 0, 1, -1 is 5E-41, and
/// is given as 0 (ruling R 1). Above the bound, below about 10^-12 of the same,
/// the last digits can be wrong. For what a line leaves, both go by the
/// squares, before the root. For a line's value they go by the size of the `y`,
/// and by their widest distance carried as far as the line is.
///
/// The mean is not under that rule: where the numbers cancel to less than
/// about 10^-14 of their size its last digits can be wrong, and to less than
/// 10^-30 all of them.
///
/// Where a number, a distance between two numbers of a list, or a result on the
/// way lies above 2^900 or, not 0, below 2^-900 in size, a result can be
/// `#NUM!` or lose digits (ruling S 5).
///
/// A value halfway between two doubles can give either, where the pair is a
/// hair to one side of it. A result below 2^-1021 can be rounded twice, and be
/// the other of two doubles.
pub(super) struct List {
    first: f64,
    /// The power of 2: 2^k.
    k: i32,
    /// The sum of the numbers less the first, over 2^k.
    sum: Pair,
    /// The sum of the sizes of the same.
    sizes: f64,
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
        let sizes = from_mean.iter().map(|d| d.0.abs()).sum();
        let count = Pair::new(numbers.len() as f64);
        for d in &mut from_mean {
            *d = d.mul(count).sub(sum);
        }
        Some(List {
            first,
            k,
            sum,
            sizes,
            from_mean,
            equal: wide == 0.0,
        })
    }

    /// Whether the numbers are all equal.
    pub(super) fn equal(&self) -> bool {
        self.equal
    }

    /// How far the sum can be off: an addition for each number, none of more
    /// than all the sizes.
    fn sum_off(&self) -> f64 {
        self.from_mean.len() as f64 * OFF_ADD * self.sizes
    }

    /// A distance times the count, n d - sum, with the bound of its own error:
    /// the product's and the difference's, n |d| being at most the distance's
    /// size and the sum's. The error of the sum, one and the same in every
    /// distance, is not in it.
    fn held(&self, distance: Pair) -> Held {
        let (size, sum) = (distance.0.abs(), self.sum.0.abs());
        Held {
            value: distance,
            off: (OFF_MUL + OFF_ADD) * (size + sum) + OFF_ADD * sum,
        }
    }

    /// The same, the error of the sum in it.
    fn held_all(&self, distance: Pair) -> Held {
        let held = self.held(distance);
        Held {
            off: held.off + self.sum_off(),
            ..held
        }
    }

    /// The sum of the products of the two lists' distances from their means,
    /// over 2^(k + the other's k); the lists have one length.
    ///
    /// The error of a list's sum moves all its distances alike. Times the
    /// other's distances, which add up to 0, it is nothing, but for its product
    /// with the errors of these: at most three times the count times the
    /// largest error of each list.
    fn with(&self, other: &List) -> Held {
        let sum = self
            .from_mean
            .iter()
            .zip(&other.from_mean)
            .fold(Held::exact(Pair::new(0.0)), |sum, (&a, &b)| {
                sum.add(self.held(a).mul(other.held(b)))
            });
        // No distance times the count is larger than all the sizes and 2 n.
        let n = self.from_mean.len() as f64;
        let most = |list: &List| list.held_all(Pair::new(2.0 * n + list.sizes)).off;
        Held {
            off: sum.off + 3.0 * n * most(self) * most(other),
            ..sum
        }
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
        raised(self.with(self).value.div(over).sqrt(), self.k)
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
        let variance = self.with(self).value.div(one);
        let cubes = self
            .from_mean
            .iter()
            .fold(Held::exact(Pair::new(0.0)), |sum, &d| {
                let d = self.held_all(d);
                sum.add(d.mul(d).mul(d))
            });
        cubes
            .or_0()
            .div(variance.mul(variance.sqrt()))
            .mul(n)
            .div(one.mul(two))
            .double()
    }

    /// `KURT`: n (n + 1) / ((n - 1) (n - 2) (n - 3)) times the sum of the
    /// fourth powers of the distances over that of the deviation, less
    /// 3 (n - 1)^2 / ((n - 2) (n - 3)); four numbers or more, not all equal.
    /// The squares are taken times n - 1 and then times 3: at once, some last
    /// digits differ (ruling R 3).
    pub(super) fn kurtosis(&self) -> f64 {
        let n = self.count();
        let less = |by: f64| n.sub(Pair::new(by));
        let squares = self.with(self);
        let squares = squares.mul(squares);
        let fourths = self
            .from_mean
            .iter()
            .fold(Held::exact(Pair::new(0.0)), |sum, &d| {
                let d = self.held_all(d);
                let square = d.mul(d);
                sum.add(square.mul(square))
            });
        fourths
            .mul(Held::exact(n.mul(less(-1.0))))
            .sub(
                squares
                    .mul(Held::exact(less(1.0)))
                    .mul(Held::exact(Pair::new(3.0))),
            )
            .or_0()
            .div(squares.value)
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
    raised(x.with(y).or_0().div(over), x.k + y.k)
}

/// The correlation of two lists, neither of equal numbers.
pub(super) fn correlation(x: &List, y: &List) -> f64 {
    let spreads = x.with(x).value.sqrt().mul(y.with(y).value.sqrt());
    x.with(y).or_0().div(spreads).double()
}

/// The slope of the least-squares line of `y` over `x`, the `x` not equal.
pub(super) fn slope(x: &List, y: &List) -> f64 {
    raised(x.with(y).or_0().div(x.with(x).value), y.k - x.k)
}

/// The square of the correlation, rounded once.
pub(super) fn determination(x: &List, y: &List) -> f64 {
    let across = x.with(y).or_0();
    across
        .div(x.with(x).value)
        .mul(across.div(y.with(y).value))
        .double()
}

/// `STEYX`: the root of what the least-squares line leaves of the squared
/// distances of `y`, over the count less 2; the `x` not equal. For points on a
/// line it is 0, and for points very near one it can have few right digits.
pub(super) fn error_of_line(x: &List, y: &List) -> f64 {
    let (across, squares) = (x.with(y), x.with(x));
    let left = y.with(y).mul(squares).sub(across.mul(across));
    let n = x.count();
    let over = squares.value.mul(n).mul(n).mul(n.sub(Pair::new(2.0)));
    raised(left.or_0().div(over).sqrt(), y.k)
}

/// The least-squares line's value at `at`, the `x` not equal: the mean of `y`
/// and the slope times the distance of `at` from the mean of `x`, over one
/// divisor. A slope below its bound is 0 here too, and the value then the mean
/// wherever `at` is, also where the line's own value is 0. It can be no number
/// where `at` is more than about 2^950 times the widest distance of `x` away.
pub(super) fn line_at(at: f64, x: &List, y: &List) -> f64 {
    if y.equal {
        return y.first;
    }
    let (a, b) = (power_of_two(-(x.k / 2)), power_of_two(-(x.k - x.k / 2)));
    let n = Held::exact(x.count());
    let sum = |list: &List| Held {
        value: list.sum,
        off: list.sum_off(),
    };
    // Past the doubles the distance is taken by halves, which are exact for
    // numbers that large.
    let from = if (at - x.first).is_finite() {
        Pair::sum(at, -x.first).scale(a).scale(b)
    } else {
        Pair::sum(at * 0.5, x.first * -0.5)
            .scale(a)
            .scale(b)
            .scale(2.0)
    };
    let from = Held::exact(from);
    let from = from.mul(n).sub(sum(x));
    let squares = x.with(x);
    let above = Held::exact(y.start())
        .mul(n)
        .add(sum(y))
        .mul(squares)
        .add(x.with(y).or_exact_0().mul(from));
    raised(above.or_0().div(squares.value.mul(n.value)), y.k)
}

/// The product of numbers above 0, as a pair from 1 to below 2 and a power of
/// 2, so that it never passes the doubles. A mean halfway between two doubles
/// can give either, and one below 2^-1021 can be rounded twice, and be the
/// other of two doubles.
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
        let (p, k) = exponential(Pair::new(l.0));
        raised(p.add(p.scale(l.1)), whole as i32 + k)
    }
}

/// The mean of numbers whose sum is held as a pair, over a power of 2 where the
/// largest is near an end of the doubles, so that it never passes them. Where
/// the numbers cancel to less than about 10^-14 of their size, the last digits
/// can be wrong, and to less than 10^-30 all of them. A mean halfway between two
/// doubles can give either, where the pair is a hair to one side of it. A result
/// below 2^-1021 can be rounded twice, and be the other of two doubles.
pub(super) fn plain_mean(numbers: &[f64]) -> f64 {
    let size = numbers.iter().fold(0.0_f64, |size, x| size.max(x.abs()));
    // Only near an end of the doubles, and by no more than keeps a small
    // number beside a large one.
    let k = match (size.to_bits() >> 52) as i32 - 1023 {
        900.. => 100,
        ..=-900 => -100,
        _ => 0,
    };
    let scale = power_of_two(-k);
    let sum = numbers
        .iter()
        .fold(Pair::new(0.0), |sum, &x| sum.add(Pair::new(x * scale)));
    raised(sum.div(Pair::new(numbers.len() as f64)), k)
}

#[cfg(test)]
mod tests;
