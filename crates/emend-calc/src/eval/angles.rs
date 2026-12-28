//! Sixteen functions of angles, hyperbolas and pi
//! (`specs/0075-calc-math-and-statistics.md`, "Math (P1)", and planning's
//! ruling A): `SIN`, `COS`, `TAN`, `ASIN`, `ACOS`, `ATAN`, `ATAN2`, `SINH`,
//! `COSH`, `TANH`, `ASINH`, `ACOSH`, `ATANH`, `DEGREES`, `RADIANS` and
//! `SQRTPI`.
//!
//! Every argument is one value, read as `super::math` reads its own. The
//! first argument's error comes first. A result that is not finite is
//! `#NUM!`, and one of 0 is never -0. The first thirteen are computed by
//! `super::precise`, whose bits do not depend on the target.
//!
//! - `SIN(x)`, `COS(x)`, `TAN(x)`: x in radians.
//! - `ASIN(x)` and `ACOS(x)`: `#NUM!` outside -1 to 1. `ATAN(x)`: any x.
//! - `ATAN2(x, y)`: the angle of the point, x first, above -pi and up to pi
//!   (as documented); `#DIV/0!` for the point (0, 0) (as documented).
//! - `SINH(x)`, `COSH(x)`, `TANH(x)`, `ASINH(x)`: any x. `ACOSH(x)`:
//!   `#NUM!` below 1. `ATANH(x)`: `#NUM!` at -1 and 1 and outside them.
//! - `FISHER(x)` and `FISHERINV(x)` are `ATANH` and `TANH` under other names:
//!   the formulas on their pages are those functions, `#NUM!` at -1 and 1 and
//!   outside them included.
//! - `DEGREES(x)` and `RADIANS(x)`: x times 180/pi, or times pi/180.
//! - `SQRTPI(x)`: the square root of x times pi; `#NUM!` below 0 (as
//!   documented).
//!
//! # Choices where Excel's behaviour was not certain
//!
//! - `SIN`, `COS` and `TAN` give `#NUM!` from 2^27 (134217728) in size.
//!   Microsoft states that limit for `COT`, `SEC` and `CSC`, not for these
//!   (ruling A 7).
//! - `DEGREES` and `RADIANS` multiply by one double, 180/pi or pi/180; a
//!   product and a division could give another last digit.
//! - `SQRTPI` of a boolean is `#VALUE!` (ruling A 4); the others read 1 or 0.

use super::functions::Function;
use super::{Cells, Item, Refusal, math, precise};
use crate::value::{ErrorValue, Value};
use std::f64::consts::PI;

/// The size of angle from which `SIN`, `COS` and `TAN` are `#NUM!`: 2^27.
const LARGEST_ANGLE: f64 = 134_217_728.0;

/// One of the sixteen applied to its arguments.
pub(super) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let ns = match math::one_value_each(args, at, cells, f != Function::SqrtPi)? {
        Ok(ns) => ns,
        Err(e) => return Ok(Value::Error(e)),
    };
    let x = ns.first().copied().unwrap_or(0.0);
    let y = ns.get(1).copied().unwrap_or(0.0);
    let outside = match f {
        Function::Sin | Function::Cos | Function::Tan => x.abs() >= LARGEST_ANGLE,
        Function::Asin | Function::Acos => x.abs() > 1.0,
        Function::Acosh => x < 1.0,
        Function::Atanh => x.abs() >= 1.0,
        _ => false,
    };
    if outside {
        return Ok(Value::Error(ErrorValue::Num));
    }
    if f == Function::Atan2 && x == 0.0 && y == 0.0 {
        return Ok(Value::Error(ErrorValue::Div0));
    }
    let result = match f {
        Function::Sin => precise::sin(x),
        Function::Cos => precise::cos(x),
        Function::Tan => precise::tan(x),
        Function::Asin => precise::asin(x),
        Function::Acos => precise::acos(x),
        Function::Atan => precise::atan(x),
        Function::Atan2 => precise::atan2(y, x),
        Function::Sinh => precise::sinh(x),
        Function::Cosh => precise::cosh(x),
        Function::Tanh => precise::tanh(x),
        Function::Asinh => precise::asinh(x),
        Function::Acosh => precise::acosh(x),
        Function::Atanh => precise::atanh(x),
        Function::Degrees => x * (180.0 / PI),
        Function::Radians => x * (PI / 180.0),
        // Below 0 no number, which is #NUM!.
        Function::SqrtPi => (x * PI).sqrt(),
        _ => return Ok(Value::Error(ErrorValue::Value)),
    };
    // Adding 0 makes a -0 a 0.
    Ok(Value::number(result + 0.0))
}

#[cfg(test)]
mod tests;
