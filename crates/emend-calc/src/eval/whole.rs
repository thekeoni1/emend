//! Eight functions of whole numbers
//! (`specs/0075-calc-math-and-statistics.md`, "Math (P1)", and planning's
//! ruling A): `EVEN`, `ODD`, `FACT`, `COMBIN`, `PERMUT`, `QUOTIENT`, `GCD`
//! and `LCM`.
//!
//! Every argument but `GCD`'s and `LCM`'s is one value, read as
//! `super::math` reads its own. The first argument's error comes first. A
//! result that is not finite is `#NUM!`, and one of 0 is never -0.
//!
//! The whole part of a number is taken as `TRUNC` takes it: of its 15-digit
//! decimal, toward 0. A number that is whole already is kept.
//!
//! - `EVEN(n)`, `ODD(n)`: away from 0 to the next even or odd whole number;
//!   one already so is kept (as documented).
//! - `FACT(n)`: n's whole part; `#NUM!` below 0 (as documented) and from
//!   171, past the doubles.
//! - `COMBIN(n, k)`: whole parts; `#NUM!` for one below 0 or for k above n
//!   (as documented). `PERMUT(n, k)`: the same, and `#NUM!` for an n of 0
//!   (as documented).
//! - `QUOTIENT(n, d)`: the whole part of n / d; `#DIV/0!` for a d of 0.
//! - `GCD(x, ...)`, `LCM(x, ...)`: the whole parts of the numbers, areas
//!   taken as `SUM` takes them; `#NUM!` for a number below 0, for one from
//!   2^53, and for a least common multiple from 2^53 (as documented, but for
//!   a number from 2^53 to `LCM`). An argument's error comes before these.
//!
//! `FACT`, `COMBIN` and `PERMUT` multiply in whole numbers of 128 bits while
//! they hold the product, each step of `COMBIN` a whole number, and then in
//! `super::precise`'s pairs of doubles.
//!
//! # Choices where Excel's behaviour was not certain
//!
//! - The whole part is taken before the range is judged, so `FACT(-0.5)` is
//!   1 (ruling A 6), as `QUARTILE` does it.
//! - The 15-digit decimal, in every whole part and in `EVEN` and `ODD` of a
//!   number that is not whole: `FACT(3-2^-51)` is 6, `QUOTIENT(0.3,0.1)` 3
//!   and `EVEN(2.0000000000000004)` 2 (ruling A 8).
//! - `EVEN(0)` is 0 and `ODD(0)` 1. From 2^53 every double is even, and
//!   `ODD` gives it back.
//! - `COMBIN` and `PERMUT` take a number of any size.
//! - A boolean to `QUOTIENT`, `GCD` or `LCM`, written or in a cell read as
//!   one value, is `#VALUE!` (ruling A 4). In an area of `GCD` or `LCM` it
//!   is passed over, as a text and an empty cell are (ruling A 5); a
//!   reference to one cell is an area.
//! - `GCD` and `LCM` of no number are 0; `LCM` with a 0 is 0, whatever the
//!   other numbers.

use super::aggregate::numbers;
use super::functions::Function;
use super::math::{fifteen, one_value_each};
use super::precise::Pair;
use super::{Cells, Item, Refusal};
use crate::value::{ErrorValue, Value};

const NUM: Value = Value::Error(ErrorValue::Num);

/// 2^53: from it `GCD` and `LCM` are `#NUM!`.
const LIMIT: u64 = 1 << 53;

/// 2^520: from it two factors pass the doubles.
const TWO_PASS: f64 = f64::from_bits((520 + 1023) << 52);

/// 2^64: below it a factor is multiplied as a whole number.
const WORD: f64 = f64::from_bits((64 + 1023) << 52);

/// 2^-100: the pairs hold a product times this, so that no step before the
/// last passes the doubles.
const DOWN: f64 = f64::from_bits((1023 - 100) << 52);

/// One of the eight applied to its arguments.
pub(super) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    if matches!(f, Function::Gcd | Function::Lcm) {
        return divisors(f, args, at, cells);
    }
    let ns = match one_value_each(args, at, cells, f != Function::Quotient)? {
        Ok(ns) => ns,
        Err(e) => return Ok(Value::Error(e)),
    };
    let n = ns.first().copied().unwrap_or(0.0);
    let second = ns.get(1).copied().unwrap_or(0.0);
    let k = whole(second);
    Ok(match f {
        Function::Even | Function::Odd => Value::number(away(n, f == Function::Odd)),
        Function::Fact => match whole(n) {
            n if n < 0.0 || n > 170.0 => NUM,
            n => choices(n, n, false),
        },
        Function::Combin => match whole(n) {
            n if n < 0.0 || k < 0.0 || k > n => NUM,
            // The smaller of k and the rest, which is exact when k is the
            // larger.
            n => choices(n, if k > n / 2.0 { n - k } else { k }, true),
        },
        Function::Permut => match whole(n) {
            n if n <= 0.0 || k < 0.0 || k > n => NUM,
            n => choices(n, k, false),
        },
        Function::Quotient if second == 0.0 => Value::Error(ErrorValue::Div0),
        Function::Quotient => Value::number(whole(n / second)),
        _ => Value::Error(ErrorValue::Value),
    })
}

/// The whole part of n, never -0: of its 15-digit decimal unless n is whole.
fn whole(n: f64) -> f64 {
    let n = if n.fract() == 0.0 { n } else { fifteen(n) };
    n.trunc() + 0.0
}

/// `EVEN` or `ODD` of n.
fn away(n: f64, odd: bool) -> f64 {
    let size = if n.fract() == 0.0 {
        n.abs()
    } else {
        fifteen(n.abs())
    };
    if size >= LIMIT as f64 {
        return n;
    }
    let size = if odd {
        2.0 * ((size - 1.0) / 2.0).ceil().max(0.0) + 1.0
    } else {
        2.0 * (size / 2.0).ceil()
    };
    if n < 0.0 { -size } else { size }
}

/// n (n - 1) ... over k factors, and with `divide` over k!: `PERMUT` and
/// `COMBIN` of whole numbers, k from 0 to n. The product at least doubles at
/// each step of `COMBIN` and passes k! in `PERMUT`, so one past the doubles
/// is found within some 1100 steps.
fn choices(n: f64, k: f64, divide: bool) -> Value {
    if k == 0.0 {
        return Value::Number(1.0);
    }
    if k == 1.0 {
        return Value::number(n);
    }
    if n >= TWO_PASS {
        return NUM;
    }
    let mut exact = (n < WORD).then_some(1u128);
    let mut wide = Pair::new(DOWN);
    let mut done = 0.0;
    while done < k {
        // COMBIN goes up to n, so that each product is a COMBIN itself.
        let back = if divide { k - 1.0 - done } else { done };
        done += 1.0;
        if let Some(so_far) = exact {
            if let Some(next) = so_far.checked_mul(n as u128 - back as u128) {
                exact = Some(if divide {
                    over(next, done as u32)
                } else {
                    next
                });
                continue;
            }
            exact = None;
            let near = so_far as f64;
            let left = so_far.wrapping_sub(near as u128) as i128 as f64;
            wide = Pair::sum(near, left).scale(DOWN);
        }
        if wide.double() * (n - back) > f64::MAX * DOWN * 2.0 * if divide { done } else { 1.0 } {
            return NUM;
        }
        wide = wide.mul(Pair::sum(n, -back));
        if divide {
            wide = wide.div(Pair::new(done));
        }
    }
    Value::number(match exact {
        Some(product) => product as f64,
        None => wide.double() / DOWN,
    })
}

/// A whole number of 128 bits over a small one, 32 bits at a time.
fn over(n: u128, by: u32) -> u128 {
    let mut quotient = 0u128;
    let mut left = 0u64;
    for at in [96, 64, 32, 0] {
        let part = left << 32 | u64::from((n >> at) as u32);
        quotient |= u128::from(part / u64::from(by)) << at;
        left = part % u64::from(by);
    }
    quotient
}

/// `GCD` or `LCM`.
fn divisors<C: Cells + ?Sized>(
    f: Function,
    mut args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    // SUM's reader takes a boolean written as an argument as 1 or 0; here it
    // is #VALUE!, in its place among the arguments.
    for arg in &mut args {
        if matches!(arg, Item::Value(Value::Boolean(_))) {
            *arg = Item::Value(Value::Error(ErrorValue::Value));
        }
    }
    let mut outside = false;
    let mut zero = false;
    let mut result: Option<u64> = None;
    let mut past = false;
    let error = numbers(&args, at, cells, &mut |n| {
        let n = whole(n);
        if n < 0.0 || n >= LIMIT as f64 {
            outside = true;
            return;
        }
        let n = n as u64;
        zero |= n == 0;
        result = Some(match result {
            None => n,
            Some(r) if f == Function::Gcd => common(r, n),
            // A 0 decides LCM whatever the others are.
            Some(_) if zero || past => 0,
            Some(r) => match (r / common(r, n)).checked_mul(n) {
                Some(multiple) if multiple < LIMIT => multiple,
                _ => {
                    past = true;
                    0
                }
            },
        });
    })?;
    Ok(match error {
        Some(e) => Value::Error(e),
        None if outside || (past && !zero) => NUM,
        None => Value::Number(result.unwrap_or(0) as f64),
    })
}

/// The greatest common divisor; of n and 0, n.
fn common(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests;
