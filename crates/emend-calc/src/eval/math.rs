//! The sixteen functions of math (`specs/0068-calc-functions-third-set.md`,
//! "Math (P2)", and planning's ruling D): `ROUNDUP`, `ROUNDDOWN`, `TRUNC`,
//! `INT`, `CEILING`, `FLOOR`, `MROUND`, `SQRT`, `POWER`, `EXP`, `LN`, `LOG`,
//! `LOG10`, `SIGN`, `PI` and `SUMSQ`.
//!
//! Every argument but `SUMSQ`'s is one value (an area gives one cell by
//! implicit intersection) read as arithmetic reads it (`super::number`): a
//! number, a boolean 1 or 0, an empty cell or a missing argument 0, a text
//! that reads as a number or a date; any other text is `#VALUE!`. To
//! `MROUND` alone a boolean is `#VALUE!`. The
//! arguments are read left to right and the first one's error comes first.
//! A result that is not finite is `#NUM!`.
//!
//! # The functions
//!
//! - `ROUNDUP(n, digits)`, `ROUNDDOWN(n, digits)` and `TRUNC(n, digits)`
//!   (digits 0 when not given or written empty) work on the decimal `ROUND`
//!   works on, by `ROUND`'s own code (`functions::decimal_round`):
//!   the number's 15 significant digits, so `ROUNDDOWN(2.675,2)` is 2.67
//!   and does not fall to the double below 2.675. `ROUNDUP` goes away from
//!   0 when any figure it drops is not 0, `ROUNDDOWN` and `TRUNC` toward 0;
//!   negative digits round to tens, hundreds and so on, and `ROUNDUP(5,-2)`
//!   is 100.
//! - `INT(n)`: toward negative infinity (`INT(-0.5)` is -1), but a number
//!   whose 15-digit decimal is the next whole number up gives that whole
//!   number: `INT(3-2^-51)` is 3.
//! - `CEILING(n, s)` and `FLOOR(n, s)`: n to a multiple of s. The quotient
//!   n / s is taken as its 15-digit decimal, rounded up (`CEILING`) or down
//!   (`FLOOR`), and multiplied by s; the product is given as its 15-digit
//!   decimal. So for n and s both positive `CEILING` goes away from 0 and
//!   `FLOOR` toward 0; both negative, `CEILING` away from 0 and `FLOOR`
//!   toward 0; n negative and s positive, `CEILING` toward 0 and `FLOOR`
//!   away from 0, as Microsoft documents Excel 2010 and later; n positive
//!   and s negative is `#NUM!`. n 0 gives 0, whatever s. For any other n a
//!   significance of 0 is 0 to `CEILING` and `#DIV/0!` to `FLOOR`
//!   (`specs/0068`).
//! - `MROUND(n, m)`: n to the nearest multiple of m, half away from 0, by
//!   the quotient of the two doubles, where a fraction that falls short of
//!   a half by at most 2^-48 is a half; the product is given as
//!   `CEILING`'s is; `#NUM!` when n and m differ in sign (`specs/0068`); 0
//!   when either is 0; `#VALUE!` when either is a boolean.
//! - `SQRT(n)`, `LN(n)`, `LOG10(n)`, `LOG(n, base)`: `#NUM!` outside their
//!   domain (n below 0 for `SQRT`, n at or below 0 for the logarithms, a
//!   base at or below 0); `LOG`'s base is 10 when not given and a base of 1
//!   is `#DIV/0!`.
//! - `POWER(n, p)`: the `^` operator, by its own code (`super::arithmetic`),
//!   so its errors and choices are the operator's.
//! - `EXP(n)`; `SIGN(n)` (-1, 0 or 1); `PI()`.
//! - `SUMSQ(x, ...)`: the sum of the squares of the numbers it takes, taken
//!   as `SUM` takes them (an area's numbers alone, a written value read as
//!   arithmetic reads it, a missing argument 0); the first error in reading
//!   order is the result; no number gives 0.
//!
//! - `CEILING.MATH(n, s, mode)` and `FLOOR.MATH(n, s, mode)`
//!   (`specs/0074`, "Statistics, rounding and dates (P3)"): n to a multiple
//!   of the size of s (1 when not given), up or down. A mode that is not 0
//!   turns the direction round for an n below 0: `CEILING.MATH(-5.5,2)` is
//!   -4 and with a mode of -1 it is -6, as documented. The figures are
//!   `CEILING`'s and `FLOOR`'s, by their code.
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each is a rule chosen here, named in the P2 design note and given a
//! case in P3 (ruling D 4 and D 5).
//!
//! - `INT` of a number just below a whole one, by its 15-digit decimal:
//!   Excel gave 3 for the double one step below 3, written and in a cell
//!   (`specs/0071` rulings G 4 and H 1, int-8 and int-9), as `TRUNC` does.
//!   Where Excel's boundary lies, and that it is the same at other sizes
//!   and below 0, is unread. A whole number past 15 digits is kept as it is.
//! - `CEILING` and `FLOOR` take the quotient's 15-digit decimal:
//!   `CEILING(0.3,0.1)` is 0.3, though 0.3 / 0.1 is 2.9999999999999996 as a
//!   double.
//! - `MROUND` takes the double quotient, and a fraction of at least 0.5 -
//!   2^-48 rounds away from 0: `MROUND(1.15,0.1)` is 1.2, the quotient
//!   11.499999999999998, and `MROUND(6.05,0.1)` is 6, the quotient
//!   60.49999999999999. The rule fits the sixteen halves Excel was asked
//!   (`specs/0071` rulings G 7, N 2 and O 1; mround-15, -16, -19, -20 and
//!   -22 to -33). A stated limit: all sixteen have the multiple 0.1, and
//!   none falls short of a half by between 2^-48 and 2^-47.
//! - `MROUND` of a boolean is `#VALUE!`, in either argument, as Excel gave
//!   it for a cell holding one and for one written as the number
//!   (`specs/0071` ruling K 3, mround-2, mround-17 and mround-18). One a
//!   function gives is refused alike, which is unread (ruling L 11).
//! - `LOG` as `LOG10` with no base, exact for a power of 2 with a base of 2,
//!   and `ln(n) / ln(base)` with any other base written, 10 too, which can
//!   miss a whole result by one unit, as Excel does (`LOG(125,5)`,
//!   `LOG(1000,10)`; `specs/0076` ruling A 3).
//! - `FLOOR(0,0)` is 0, as Excel gave it (`specs/0071` ruling G 5,
//!   floor-13), and `FLOOR(5,0)` `#DIV/0!`.
//! - `ROUNDUP` and `ROUNDDOWN` read the 15-digit decimal, so
//!   `ROUNDUP(0.1+0.2,1)` is 0.3, not 0.4.
//! - A base written empty (`LOG(8,)`) is 0, so `#NUM!`, as a missing
//!   argument is 0 to arithmetic; whether Excel takes 10 there is unread.
//! - `CEILING.MATH` and `FLOOR.MATH` (`specs/0074` ruling L): the sign of s
//!   is not used; s 0 gives 0; s written empty is 1, and a reference to an
//!   empty cell is 0. `FLOOR.MATH`'s page says both that a mode of 0 and
//!   that one not 0 turns the direction; its default and its example say not
//!   0, which is taken.

use super::aggregate::numbers;
use super::functions::{Function, Mode, decimal_round};
use super::{Cells, Item, Refusal, number, precise, scalar};
use crate::parser::Binary;
use crate::value::{ErrorValue, Value};

/// One of the eighteen applied to its arguments.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    if f == Function::SumSq {
        let mut sum = 0.0;
        return Ok(match numbers(&args, at, cells, &mut |n| sum += n * n)? {
            Some(e) => Value::Error(e),
            None => Value::number(sum),
        });
    }
    if f == Function::Pi {
        return Ok(Value::Number(std::f64::consts::PI));
    }
    // Whether a second argument is given at all (LOG's base).
    let given = args.len();
    // CEILING.MATH's significance not given, or written empty.
    let no_step = matches!(args.get(1), None | Some(Item::Missing));
    // A boolean is no number to MROUND (specs/0071 ruling K 3).
    let ns = match one_value_each(args, at, cells, f != Function::MRound)? {
        Ok(ns) => ns,
        Err(e) => return Ok(Value::Error(e)),
    };
    let n = ns.first().copied().unwrap_or(0.0);
    let second = ns.get(1).copied().unwrap_or(0.0);
    Ok(match f {
        Function::RoundUp => decimal_round(n, second, Mode::Up),
        Function::RoundDown | Function::Trunc => decimal_round(n, second, Mode::Down),
        Function::Int => Value::number(int(n)),
        Function::Ceiling => multiple(n, second, Function::Ceiling),
        Function::Floor => multiple(n, second, Function::Floor),
        Function::MRound => multiple(n, second, Function::MRound),
        Function::CeilingMath | Function::FloorMath => {
            let s = if no_step { 1.0 } else { second.abs() };
            let turned = n < 0.0 && ns.get(2).is_some_and(|&mode| mode != 0.0);
            let whole = if f == Function::CeilingMath {
                Function::Ceiling
            } else {
                Function::Floor
            };
            if s == 0.0 {
                // FLOOR's is #DIV/0!; a choice (specs/0074 ruling L 7).
                Value::Number(0.0)
            } else {
                // Below 0, a step of n's own sign turns the direction.
                multiple(n, if turned { -s } else { s }, whole)
            }
        }
        Function::Sqrt if n < 0.0 => Value::Error(ErrorValue::Num),
        Function::Sqrt => Value::number(n.sqrt()),
        Function::Power => super::arithmetic(Binary::Power, n, second),
        Function::Exp => Value::number(precise::exp(n)),
        Function::Ln | Function::Log10 if n <= 0.0 => Value::Error(ErrorValue::Num),
        Function::Ln => Value::number(precise::ln(n)),
        Function::Log10 => Value::number(precise::log10(n)),
        Function::Log => log(n, (given > 1).then_some(second)),
        Function::Sign => Value::Number(if n > 0.0 {
            1.0
        } else if n < 0.0 {
            -1.0
        } else {
            0.0
        }),
        _ => Value::Error(ErrorValue::Value),
    })
}

/// Every argument read to one number, left to right, before any error is
/// returned; the first argument's error first. A boolean is 1 or 0, or
/// `#VALUE!` where `booleans` is false.
pub(super) fn one_value_each<C: Cells + ?Sized>(
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
    booleans: bool,
) -> Result<Result<Vec<f64>, ErrorValue>, Refusal> {
    let mut read = Vec::with_capacity(args.len());
    for arg in args {
        read.push(match scalar(arg, cells)? {
            Value::Boolean(_) if !booleans => Err(ErrorValue::Value),
            v => number(&v, at, cells)?,
        });
    }
    Ok(read.into_iter().collect())
}

/// A double as its 15-digit decimal, the figures `ROUND` reads.
pub(super) fn fifteen(x: f64) -> f64 {
    format!("{x:.14e}").parse().unwrap_or(x)
}

/// How far below a half a quotient's fraction may fall and still round
/// away from 0 in `MROUND`: 2^-48 (`specs/0071` ruling O 1).
const SHORT_OF_HALF: f64 = 16.0 * f64::EPSILON;

/// `INT` of n: the next whole number up when that is n's 15-digit decimal,
/// else the floor of the double (`specs/0071` ruling H 1).
fn int(n: f64) -> f64 {
    let up = n.ceil();
    if fifteen(n) == up { up } else { n.floor() }
}

/// `CEILING`, `FLOOR` or `MROUND` of n by s.
fn multiple(n: f64, s: f64, f: Function) -> Value {
    // n 0 before s 0: FLOOR(0,0) is 0 (specs/0071 ruling G 5).
    if n == 0.0 {
        return Value::Number(0.0);
    }
    if s == 0.0 {
        return if f == Function::Floor {
            Value::Error(ErrorValue::Div0)
        } else {
            Value::Number(0.0)
        };
    }
    let differ = (n < 0.0) != (s < 0.0);
    if (n > 0.0 && s < 0.0) || (f == Function::MRound && differ) {
        return Value::Error(ErrorValue::Num);
    }
    // MROUND reads the plain quotient (specs/0071 ruling G 7), which is
    // not below 0 here: n and s have one sign.
    let q = if f == Function::MRound {
        n / s
    } else {
        fifteen(n / s)
    };
    if !q.is_finite() {
        return Value::Error(ErrorValue::Num);
    }
    let whole = match f {
        Function::Ceiling => q.ceil(),
        Function::Floor => q.floor(),
        _ if q - q.floor() >= 0.5 - SHORT_OF_HALF => q.floor() + 1.0,
        _ => q.floor(),
    };
    let product = whole * s;
    if product == 0.0 {
        return Value::Number(0.0);
    }
    Value::number(fifteen(product))
}

/// `LOG(n, base)`. With no base it is `LOG10`. With one written it is the
/// quotient of the two logarithms, each a double, for 10 too: Excel gives
/// 2.9999999999999996 for `LOG(1000,10)`. A base of 2 is exact for a power of
/// 2, a choice: Excel was asked `LOG(8,2)` alone (specs/0076 ruling A 3).
fn log(n: f64, base: Option<f64>) -> Value {
    let written = base.is_some();
    let base = base.unwrap_or(10.0);
    if n <= 0.0 || base <= 0.0 {
        return Value::Error(ErrorValue::Num);
    }
    if base == 1.0 {
        return Value::Error(ErrorValue::Div0);
    }
    Value::number(if !written {
        precise::log10(n)
    } else if base == 2.0 {
        precise::log2(n)
    } else {
        precise::ln(n) / precise::ln(base)
    })
}

#[cfg(test)]
mod tests;
