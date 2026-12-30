//! The ten functions of information (`specs/0068-calc-functions-third-set.md`,
//! "Logic, information, counting and statistics (P1)", and planning's ruling
//! A): the seven that test a value's kind, `ISBLANK`, `ISTEXT`, `ISNONTEXT`,
//! `ISERROR`, `ISERR`, `ISNA` and `ISLOGICAL`; and `ISEVEN`, `ISODD` and
//! `N`. `ISFORMULA` (`specs/0074-calc-newer-functions.md`, "Logic, text, by
//! criteria, lookup and information (P2)", and planning's ruling H 4) is
//! the eleventh, and `TYPE`, `ERROR.TYPE`, `ISREF` and `AREAS`
//! (`specs/0076-calc-financial-database-and-limits.md`, "Database, information
//! and text (P3)", and its ruling N) the four after it.
//!
//! Each takes one argument, one value: an area gives one cell by implicit
//! intersection, as every one-value place does (`super::scalar`), to all
//! but `N`, which takes the area's first cell, and `TYPE`, `ISREF` and
//! `AREAS`, below. With no
//! own cell known, an area of more than one cell is refused as
//! [`super::Class::Area`]; where the intersection finds no cell the value
//! is `#VALUE!`.
//!
//! # The seven tests of a value's kind
//!
//! Each gives a boolean for any value, an error included, and never an
//! error (ruling A 1).
//!
//! - `ISBLANK(x)`: whether `x` is a cell that is empty. A cell holding the
//!   empty text is not empty.
//! - `ISTEXT(x)`: whether `x` is a text, the empty text included.
//!   `ISNONTEXT(x)` is its negation, so it is `TRUE` for an empty cell and
//!   an error.
//! - `ISERROR(x)`: whether `x` is any error; `ISERR(x)`: any error but
//!   `#N/A`; `ISNA(x)`: `#N/A` alone.
//! - `ISLOGICAL(x)`: whether `x` is a boolean; the text `TRUE` is not.
//!
//! # `ISEVEN`, `ISODD` and `N`
//!
//! - `ISEVEN(x)`, `ISODD(x)`: `x` is read as arithmetic reads it
//!   (`super::number`: an empty cell is 0, a text that reads as a number or
//!   a date gives it, any other text is `#VALUE!`), truncated toward 0, and
//!   tested. An error in `x` is the result, as Microsoft's documentation
//!   gives `#VALUE!` for an argument that is not numeric (ruling A 1).
//! - `N(x)`: a number as it is, a boolean 1 or 0, an error as it is, and 0
//!   for anything else, a text that reads as a number or a date and an
//!   empty cell included. An area gives `N` of its first cell, wherever the
//!   formula stands, as Excel gave `N` of two cells holding 3 and 4
//!   (`specs/0071` ruling G 1, n-8). A defined name that is an area is read
//!   as that area is. In a name's own text an area of more than one cell is
//!   refused as [`super::Class::NameArea`], as in every one-value place
//!   there (`specs/0071` ruling I 1).
//!
//! # `ISFORMULA`
//!
//! `ISFORMULA(reference)`: whether the cell holds a formula, as the caller
//! says ([`super::Cells::holds_formula`]); its value is not read. An area
//! gives one cell by implicit intersection. A value that is no reference,
//! and an area that gives no cell, are `#VALUE!`; an error is itself, a
//! choice. A caller that does not say is refused as
//! [`super::Class::CellRefused`].
//!
//! # `TYPE`, `ERROR.TYPE`, `ISREF` and `AREAS`
//!
//! `[D]` Microsoft's page states the rule; `[C]` a choice, given a tagged
//! case for part 4's Excel check. An error in the argument is not the result
//! of the first three.
//!
//! - `TYPE(x)`: 1 for a number, 2 for a text, 4 for a logical, 16 for an
//!   error, 64 for an array constant written in the call `[D]`; 1 for an empty
//!   cell `[C]`. An area of more than one cell is 64, and no cell of it is
//!   read: planning believes Excel gives it and holds no source (ruling N 5)
//!   `[C]`. The 128 of linked data `[D]` is not known here: such a cell gives
//!   the type of its cached value, a stated limit.
//! - `ERROR.TYPE(x)`: 1 to 8 for `#NULL!`, `#DIV/0!`, `#VALUE!`, `#REF!`,
//!   `#NAME?`, `#NUM!`, `#N/A` and `#GETTING_DATA`, and `#N/A` for a value that
//!   is no error `[D]`. For an error newer than the page's list (`#SPILL!`,
//!   `#CALC!` and their like) the call is refused as [`Class::Function`]
//!   (ruling N 6).
//! - `ISREF(x)`: whether `x` is a reference `[D]`; no cell of it is read. A
//!   value and an error are none, `IFERROR(A1,0)` among them, whose value is
//!   the cell's (ruling N 7) `[C]`, and `+A1` `[C]`. References joined by a
//!   comma in parentheses of their own are one when each is `[C]`.
//! - `AREAS(x)`: the count of the references so joined, 1 for one alone
//!   `[D]`; one written twice counts twice, an error is itself and any other
//!   value `#VALUE!` `[C]`.
//!
//! `TYPE` of an area of more than one cell, `ISREF` and `AREAS` are refused as
//! [`Class::CellRefused`] for a sheet the workbook does not hold or the
//! caller does not know ([`super::Cells::holds_sheet`]), for another
//! workbook's and for a range of sheets. References joined by a space, and a
//! defined name whose text joins references by a comma, are refused as they
//! are everywhere, a stated limit: Microsoft's page of `AREAS` gives 1 for
//! `AREAS(B2:D4 B2)` (ruling N 8).
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each is a rule chosen here, named in the P1 design note and given a
//! case in P3 (ruling A 6).
//!
//! - `ISBLANK` of an empty value a function gives, not a cell
//!   (`ISBLANK(IFERROR(A1,0))` with `A1` empty), is `FALSE`: such a value
//!   is the number 0 to `SUM` and `AND` (`specs/0066` ruling J 6). A
//!   reference a function gives as it is (`IF(TRUE,A1)`) is a cell.
//! - `ISEVEN` and `ISODD` of a boolean are `#VALUE!` (ruling A 1).
//! - `ISEVEN` and `ISODD` at or above 2^53 in magnitude, where every double
//!   is whole and even, test the double as it is; a limit of Excel's there,
//!   if it has one, is unread.

use super::area::{Area, Located};
use super::{Cell, Cells, Class, Item, Refusal, number, refuse, refuse_cell, scalar, sheet_held};
use crate::eval::functions::{self, Function};
use crate::value::{ErrorValue, Value};

/// `TYPE` of an array constant.
pub(crate) const ARRAY: f64 = 64.0;

/// A function of information applied to its one argument, and `ISREF` and
/// `AREAS` to the references joined by a comma in theirs.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    if matches!(f, Function::IsRef | Function::Areas) {
        return references(f == Function::Areas, args, cells);
    }
    let arg = args.into_iter().next().unwrap_or(Item::Missing);
    if let (Function::Type, Item::Area(area, at)) = (f, &arg)
        && (area.rows() > 1 || area.columns() > 1)
    {
        held(area, *at, cells)?;
        return Ok(Value::Number(ARRAY));
    }
    if f == Function::IsFormula {
        return is_formula(arg, cells);
    }
    // Whether the argument is a cell (an area), before it is made one
    // value.
    let a_cell = matches!(arg, Item::Area(..));
    let v = match arg {
        // N of an area is N of its first cell (specs/0071 ruling G 1).
        Item::Area(area, at) if f == Function::N && !area.in_name() => {
            area.value(1, 1, cells).map_err(|_| refuse_cell(at))?
        }
        arg => scalar(arg, cells)?,
    };
    let test = |b: bool| Ok(Value::Boolean(b));
    match f {
        Function::IsBlank => test(a_cell && v == Value::Empty),
        Function::IsText => test(matches!(v, Value::Text(_))),
        Function::IsNonText => test(!matches!(v, Value::Text(_))),
        Function::IsError => test(matches!(v, Value::Error(_))),
        Function::IsErr => test(matches!(v, Value::Error(e) if e != ErrorValue::NA)),
        Function::IsNa => test(v == Value::Error(ErrorValue::NA)),
        Function::IsLogical => test(matches!(v, Value::Boolean(_))),
        Function::IsEven | Function::IsOdd => {
            let n = match v {
                Value::Boolean(_) => return Ok(Value::Error(ErrorValue::Value)),
                v => match number(&v, at, cells)? {
                    Ok(n) => n.trunc(),
                    Err(e) => return Ok(Value::Error(e)),
                },
            };
            let even = n % 2.0 == 0.0;
            test(if f == Function::IsEven { even } else { !even })
        }
        Function::N => Ok(match v {
            Value::Number(n) => Value::Number(n),
            Value::Boolean(b) => Value::Number(f64::from(u8::from(b))),
            Value::Error(e) => Value::Error(e),
            Value::Text(_) | Value::Empty => Value::Number(0.0),
        }),
        Function::Type => Ok(Value::Number(match v {
            Value::Number(_) | Value::Empty => 1.0,
            Value::Text(_) => 2.0,
            Value::Boolean(_) => 4.0,
            Value::Error(_) => 16.0,
        })),
        Function::ErrorType => Ok(match v {
            Value::Error(e) => Value::Number(match e {
                ErrorValue::Null => 1.0,
                ErrorValue::Div0 => 2.0,
                ErrorValue::Value => 3.0,
                ErrorValue::Ref => 4.0,
                ErrorValue::Name => 5.0,
                ErrorValue::Num => 6.0,
                ErrorValue::NA => 7.0,
                ErrorValue::GettingData => 8.0,
                _ => return Err(functions::refused(Class::Function, at, "ERROR.TYPE")),
            }),
            _ => Value::Error(ErrorValue::NA),
        }),
        _ => Ok(Value::Error(ErrorValue::Value)),
    }
}

/// An area whose sheet the workbook holds; else refused, as a written
/// reference to such a sheet is.
fn held<C: Cells + ?Sized>(area: &Area, at: usize, cells: &mut C) -> Result<(), Refusal> {
    match sheet_held(area, cells) {
        Some(true) => Ok(()),
        _ => Err(refuse_cell(at)),
    }
}

/// `AREAS` (`count`) or `ISREF` of the references its argument joins, none of
/// their cells read.
fn references<C: Cells + ?Sized>(
    count: bool,
    args: Vec<Item>,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let joined = args.len();
    for arg in args {
        match arg {
            Item::Area(area, at) => held(&area, at, cells)?,
            _ if !count => return Ok(Value::Boolean(false)),
            Item::Value(Value::Error(e)) => return Ok(Value::Error(e)),
            _ => return Ok(Value::Error(ErrorValue::Value)),
        }
    }
    Ok(if count {
        Value::Number(joined as f64)
    } else {
        Value::Boolean(true)
    })
}

/// `ISFORMULA(reference)`.
fn is_formula<C: Cells + ?Sized>(arg: Item, cells: &mut C) -> Result<Value, Refusal> {
    let (area, at) = match arg {
        Item::Area(area, at) => (area, at),
        Item::Value(Value::Error(e)) => return Ok(Value::Error(e)),
        Item::Value(_) | Item::Missing => return Ok(Value::Error(ErrorValue::Value)),
    };
    if area.in_name() && (area.rows() > 1 || area.columns() > 1) {
        return Err(refuse(Class::NameArea, at));
    }
    let Some((sheet, top, left, ..)) = area.corners() else {
        return Ok(Value::Error(ErrorValue::Value));
    };
    match area.locate(cells.own_cell()) {
        Located::At(row, column) => {
            let cell = Cell {
                sheet: sheet.cloned(),
                row: top + row - 1,
                column: left + column - 1,
            };
            cells
                .holds_formula(&cell)
                .map(Value::Boolean)
                .ok_or_else(|| refuse_cell(at))
        }
        Located::None => Ok(Value::Error(ErrorValue::Value)),
        Located::Unknown => Err(refuse(Class::Area, at)),
    }
}

#[cfg(test)]
mod tests;
