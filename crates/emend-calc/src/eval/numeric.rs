//! `PMT` and `SLOPE` (`specs/0064-calc-functions-second-set.md`, "Text and
//! the rest (P2)", and planning's ruling F 8); `INTERCEPT` and `CORREL`
//! (`specs/0068-calc-functions-third-set.md`, "Logic, information, counting
//! and statistics (P1)", and planning's ruling A 7), which pair their two
//! arguments as `SLOPE` does, by one reader.
//!
//! - `PMT(rate, periods, present, future, type)`: the payment each period
//!   that pays `present` down to `future` (0 when not given) over
//!   `periods`, paid at each period's end (`type` 0, the default) or
//!   start. Each argument is one value read as arithmetic reads it, a date
//!   text included (`super::number`); an error is the result, the first
//!   argument's first. With a rate of 0 the payment is
//!   `-(present + future) / periods`; otherwise
//!   `-(rate * (future + present * (1 + rate)^periods)) /
//!   ((1 + rate * type) * ((1 + rate)^periods - 1))`, worked out above a
//!   rate of -1 with numerator and denominator divided by the growth
//!   `(1 + rate)^periods` (`specs/0066` ruling G 2): Excel's two values
//!   read in the first round of part 6's check are given bit for bit. It
//!   is not claimed exact beyond the cases Excel has read. A rate of -1 or
//!   below is `#NUM!`, as Excel gave `PMT(-1,3,100)` and `PMT(-2,3,100)`
//!   (ruling J 7, round 2's F27t015, F27t017, R56b); a rate below -2 is
//!   unread.
//! - `SLOPE(ys, xs)`: the slope of the least-squares line through the
//!   pairs, `sum((x - mean x) * (y - mean y)) / sum((x - mean x)^2)`. Both
//!   arguments are read as arrays (`specs/0063` ruling I, the evaluator's
//!   array-argument rule): an area, or a value as an array of one. The
//!   values pair by place, row by row; a pair with a text, a boolean or an
//!   empty cell on either side is skipped. An error in either is the
//!   result, the first by place, `ys` before `xs` at one place. An
//!   argument written empty is `#VALUE!`, as Excel gave `SLOPE(A1:A3,)`
//!   (ruling J 7, round 2's R58b; the first argument empty is unread). Two
//!   arguments of different numbers of cells are `#N/A`; no pair, or `xs`
//!   all equal, is `#DIV/0!`.
//! - `INTERCEPT(ys, xs)`: where the same line meets x = 0,
//!   `mean y - slope * mean x`, its arguments read and its errors given as
//!   `SLOPE`'s.
//! - `CORREL(a, b)`: the correlation of the pairs,
//!   `sum((a - mean a) * (b - mean b)) / sqrt(sum((a - mean a)^2) *
//!   sum((b - mean b)^2))`, `a` read in `SLOPE`'s `ys` place and `b` in its
//!   `xs` place; its errors are `SLOPE`'s, and `#DIV/0!` also when `a`'s
//!   numbers are all equal.
//! - `COVARIANCE.P(a, b)` and `COVARIANCE.S(a, b)` (`specs/0074`,
//!   "Statistics, rounding and dates (P3)"): the sum over the pairs of
//!   `(a - mean a) * (b - mean b)`, over the count of pairs, or over that
//!   count less one. Their arguments are read by `SLOPE`'s reader, with its
//!   rules and errors: different numbers of cells are `#N/A`; no pair, and
//!   to `COVARIANCE.S` one pair, is `#DIV/0!`, as documented.
//!
//! Eight of `specs/0075` ("Statistics (P2)") pair their arguments the same
//! way; a rule their pages do not state is a choice.
//!
//! - `COVAR(a, b)` is `COVARIANCE.P` under its older name.
//! - `PEARSON(a, b)`: `CORREL`'s value and errors, but `#N/A` for no pair, as
//!   its page states where `CORREL`'s states `#DIV/0!`.
//! - `RSQ(ys, xs)`: the square of that value, rounded once. No pair is `#N/A`
//!   and one is `#DIV/0!`, as documented; so is no variance on either side.
//! - `STEYX(ys, xs)`: the standard error of the line's ys, by its page's
//!   formula. Fewer than three pairs are `#DIV/0!`, as documented; so are `xs`
//!   all equal. Points on a line give 0 where the doubles lie on it, as whole
//!   numbers do. Numbers with decimals give 0 or the rest their doubles leave:
//!   at most some 2 x 10^-16 of the largest y and of the slope times the
//!   largest x, together.
//! - `FORECAST(x, ys, xs)`: the line's value at `x`. No pair is `#N/A` and
//!   `xs` all equal `#DIV/0!`, as documented. In its last digits
//!   `FORECAST(0, ys, xs)` can differ from `INTERCEPT(ys, xs)` (ruling L 3).
//! - `SUMX2MY2(a, b)`, `SUMX2PY2(a, b)`, `SUMXMY2(a, b)`: the sums of
//!   `a^2 - b^2`, `a^2 + b^2` and `(a - b)^2`, in plain doubles, whose bits are
//!   one on every target. No pair gives 0; a square past the doubles `#NUM!`.
//!
//! But for those three sums, the functions of pairs are worked out by
//! `super::precise` (`specs/0075` ruling K 1): their sums keep about 32
//! digits, and `xs` are all equal when they are the same double. Each result
//! is rounded once, but `INTERCEPT`'s: its slope and its two means are each
//! rounded, and `mean y - slope * mean x` is worked out in plain doubles, as
//! Excel's recorded answers have it (ruling L 2). At the ends of the doubles
//! that step has a cost, the same as in 0.4.0: where the slope falls below the
//! doubles the result is the mean of `ys`, and where the product passes them
//! it is `#NUM!` (ruling S 2).
//!
//! A number further from the first of its list than the largest double gives
//! `#NUM!`. Where a number, a distance between two numbers of a list, or a
//! result on the way lies above 2^900 or, not 0, below 2^-900 in size, a
//! result can be `#NUM!` or lose digits (ruling S 5).
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each is a rule chosen here, marked `[C]` in the P2 record for part 6's
//! Excel check.
//!
//! 1. `PMT` with `periods` 0 is `#NUM!`, whatever the rate; a result that
//!    is not a finite number is `#NUM!`.
//! 2. `PMT`'s `type` is 0 when it reads as 0 and 1 otherwise.
//! 3. `SLOPE` over two arguments of different shapes but as many cells
//!    pairs the cells by their place row by row in each.
//! 4. `COVARIANCE.P` and `COVARIANCE.S` follow `SLOPE` where their pages
//!    are silent: a pair with a text, a boolean or an empty cell on either
//!    side is left out whole, an argument written empty is `#VALUE!`, and
//!    choice 3 holds.

use super::area::Area;
use super::precise::{self, List};
use super::{Cells, Item, Refusal, extent_of, financial, number, refuse_cell, scalar};
use crate::eval::functions::Function;
use crate::value::{ErrorValue, Value};

/// One of the thirteen applied to its arguments, all read.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    match f {
        Function::Pmt => pmt(args, at, cells),
        Function::Slope | Function::Intercept | Function::Correl => line(f, args, cells),
        Function::CovarianceP | Function::CovarianceS => covariance(f, args, cells),
        Function::Pearson | Function::Rsq | Function::Steyx => line(f, args, cells),
        Function::Forecast => forecast(args, at, cells),
        Function::SumX2MY2 | Function::SumX2PY2 | Function::SumXMY2 => squares(f, args, cells),
        _ => Ok(Value::Error(ErrorValue::Value)),
    }
}

/// `PMT(rate, periods, present, future, type)`: its reader, its type and
/// its shrink are `super::financial`'s, shared with the five of that
/// module that solve its equation (`specs/0070` ruling A 1).
fn pmt<C: Cells + ?Sized>(args: Vec<Item>, at: usize, cells: &mut C) -> Result<Value, Refusal> {
    let [rate, periods, present, future, kind] = match financial::read::<5, C>(args, at, cells)? {
        Ok(read) => read,
        Err(e) => return Ok(Value::Error(e)),
    };
    Ok(
        match financial::payment(rate, periods, present, future, kind) {
            Ok(payment) => Value::number(payment),
            Err(e) => Value::Error(e),
        },
    )
}

/// One argument of `SLOPE` as an array: an area and where it came from, or
/// a value as an array of one.
enum Array {
    Area(Area, usize),
    One(Value),
}

impl Array {
    fn of(item: Item) -> Array {
        match item {
            Item::Area(area, at) => Array::Area(area, at),
            Item::Value(v) => Array::One(v),
            Item::Missing => Array::One(Value::Empty),
        }
    }

    /// Rows and columns.
    fn shape(&self) -> (u32, u32) {
        match self {
            Array::Area(area, _) => (area.rows(), area.columns()),
            Array::One(_) => (1, 1),
        }
    }

    /// Rows and columns in use: past them every cell is empty.
    fn in_use<C: Cells + ?Sized>(&self, cells: &mut C) -> Result<(u32, u32), Refusal> {
        match self {
            Array::Area(area, at) => extent_of(area, *at, cells),
            Array::One(_) => Ok((1, 1)),
        }
    }

    /// The value at a place, counted from 1.
    fn value<C: Cells + ?Sized>(
        &self,
        row: u32,
        column: u32,
        cells: &mut C,
    ) -> Result<Value, Refusal> {
        match self {
            Array::Area(area, at) => area.value(row, column, cells).map_err(|_| refuse_cell(*at)),
            Array::One(v) => Ok(v.clone()),
        }
    }
}

/// The (x, y) pairs of `SLOPE(ys, xs)`, read by place; the error the
/// arguments give instead, if any.
fn pairs<C: Cells + ?Sized>(
    args: impl IntoIterator<Item = Item>,
    cells: &mut C,
) -> Result<Result<Vec<(f64, f64)>, ErrorValue>, Refusal> {
    let mut args = args.into_iter();
    let (ys, xs) = (
        args.next().unwrap_or(Item::Missing),
        args.next().unwrap_or(Item::Missing),
    );
    // An argument written empty is #VALUE! (ruling J 7).
    if matches!(ys, Item::Missing) || matches!(xs, Item::Missing) {
        return Ok(Err(ErrorValue::Value));
    }
    let mut pairs = Vec::new();
    let walked = by_place(ys, xs, cells, |y, x| {
        match (y, x) {
            (Value::Error(e), _) | (_, Value::Error(e)) => return Err(e),
            (Value::Number(y), Value::Number(x)) => pairs.push((x, y)),
            _ => {}
        }
        Ok(())
    })?;
    Ok(match walked {
        Walked::Counts => Err(ErrorValue::NA),
        Walked::Stopped(e) => Err(e),
        Walked::Whole | Walked::InUse => Ok(pairs),
    })
}

/// How a walk of two arrays by place ended ([`by_place`]).
pub(super) enum Walked {
    /// They hold different counts of places: nothing was read.
    Counts,
    /// The reader gave this error.
    Stopped(ErrorValue),
    /// Every place was read.
    Whole,
    /// Every place in use was read; those left out are empty in both.
    InUse,
}

/// Two arguments read as arrays, by place: the first of one with the first of
/// the other, along the rows. An argument written empty is one empty value.
pub(super) fn by_place<C: Cells + ?Sized>(
    ys: Item,
    xs: Item,
    cells: &mut C,
    mut take: impl FnMut(Value, Value) -> Result<(), ErrorValue>,
) -> Result<Walked, Refusal> {
    let (ys, xs) = (Array::of(ys), Array::of(xs));
    let (ys_shape, xs_shape) = (ys.shape(), xs.shape());
    let count = |(r, c): (u32, u32)| u64::from(r) * u64::from(c);
    if count(ys_shape) != count(xs_shape) {
        return Ok(Walked::Counts);
    }
    // The places to read: within the extents in use when the shapes are
    // one, every place otherwise (choice 3).
    let places: Vec<((u32, u32), (u32, u32))> = if ys_shape == xs_shape {
        let (yr, yc) = ys.in_use(cells)?;
        let (xr, xc) = xs.in_use(cells)?;
        let (rows, columns) = (yr.max(xr), yc.max(xc));
        (1..=rows)
            .flat_map(|r| (1..=columns).map(move |c| ((r, c), (r, c))))
            .collect()
    } else {
        let place = |i: u64, (_, columns): (u32, u32)| {
            let columns = u64::from(columns);
            ((i / columns + 1) as u32, (i % columns + 1) as u32)
        };
        (0..count(ys_shape))
            .map(|i| (place(i, ys_shape), place(i, xs_shape)))
            .collect()
    };
    let whole = places.len() as u64 == count(ys_shape);
    for ((yr, yc), (xr, xc)) in places {
        let y = ys.value(yr, yc, cells)?;
        let x = xs.value(xr, xc, cells)?;
        if let Err(e) = take(y, x) {
            return Ok(Walked::Stopped(e));
        }
    }
    Ok(if whole { Walked::Whole } else { Walked::InUse })
}

/// `SLOPE`, `INTERCEPT`, `RSQ` or `STEYX` of (ys, xs), or `CORREL` or
/// `PEARSON` of (a, b).
fn line<C: Cells + ?Sized>(f: Function, args: Vec<Item>, cells: &mut C) -> Result<Value, Refusal> {
    let pairs = match pairs(args, cells)? {
        Ok(pairs) => pairs,
        Err(e) => return Ok(Value::Error(e)),
    };
    if pairs.is_empty() && matches!(f, Function::Pearson | Function::Rsq) {
        return Ok(Value::Error(ErrorValue::NA));
    }
    if pairs.is_empty() || (f == Function::Steyx && pairs.len() < 3) {
        return Ok(Value::Error(ErrorValue::Div0));
    }
    let Some((x, y)) = lists(&pairs) else {
        return Ok(Value::Error(ErrorValue::Num));
    };
    let of_both = matches!(f, Function::Correl | Function::Pearson | Function::Rsq);
    if x.equal() || (of_both && y.equal()) {
        return Ok(Value::Error(ErrorValue::Div0));
    }
    let result = match f {
        Function::Intercept => y.mean() - precise::slope(&x, &y) * x.mean(),
        Function::Correl | Function::Pearson => precise::correlation(&x, &y),
        Function::Rsq => precise::determination(&x, &y),
        Function::Steyx => precise::error_of_line(&x, &y),
        _ => precise::slope(&x, &y),
    };
    // Adding 0 makes a -0 a 0.
    Ok(Value::number(result + 0.0))
}

/// `FORECAST(x, ys, xs)`: `x` is read first, as one value, and its error
/// comes before the areas'.
fn forecast<C: Cells + ?Sized>(
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let mut args = args.into_iter();
    let x = scalar(args.next().unwrap_or(Item::Missing), cells)?;
    let to = match number(&x, at, cells)? {
        Ok(to) => to,
        Err(e) => return Ok(Value::Error(e)),
    };
    let pairs = match pairs(args, cells)? {
        Ok(pairs) => pairs,
        Err(e) => return Ok(Value::Error(e)),
    };
    if pairs.is_empty() {
        return Ok(Value::Error(ErrorValue::NA));
    }
    let Some((x, y)) = lists(&pairs) else {
        return Ok(Value::Error(ErrorValue::Num));
    };
    if x.equal() {
        return Ok(Value::Error(ErrorValue::Div0));
    }
    // Adding 0 makes a -0 a 0.
    Ok(Value::number(precise::line_at(to, &x, &y) + 0.0))
}

/// `SUMX2MY2`, `SUMX2PY2` or `SUMXMY2` of (a, b), in plain doubles.
fn squares<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let pairs = match pairs(args, cells)? {
        Ok(pairs) => pairs,
        Err(e) => return Ok(Value::Error(e)),
    };
    let mut sum = 0.0;
    // The reader gives (xs, ys) of SLOPE(ys, xs): the first argument second.
    for (b, a) in pairs {
        sum += match f {
            Function::SumX2MY2 => a * a - b * b,
            Function::SumX2PY2 => a * a + b * b,
            _ => (a - b) * (a - b),
        };
    }
    Ok(Value::number(sum))
}

/// The xs and the ys of the pairs; `None` when a number of one is further from
/// its first than the largest double.
fn lists(pairs: &[(f64, f64)]) -> Option<(List, List)> {
    let (xs, ys): (Vec<f64>, Vec<f64>) = pairs.iter().copied().unzip();
    Some((List::new(&xs)?, List::new(&ys)?))
}

/// `COVARIANCE.P(a, b)` or `COVARIANCE.S(a, b)`.
fn covariance<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let pairs = match pairs(args, cells)? {
        Ok(pairs) => pairs,
        Err(e) => return Ok(Value::Error(e)),
    };
    let n = pairs.len() as f64;
    let over = if f == Function::CovarianceS {
        n - 1.0
    } else {
        n
    };
    if over <= 0.0 {
        return Ok(Value::Error(ErrorValue::Div0));
    }
    let Some((x, y)) = lists(&pairs) else {
        return Ok(Value::Error(ErrorValue::Num));
    };
    // Adding 0 makes a -0 a 0.
    Ok(Value::number(precise::covariance(&x, &y, over) + 0.0))
}

#[cfg(test)]
mod tests;
