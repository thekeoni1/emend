//! The nine aggregates (`specs/0063-calc-functions-first-set.md`, "Aggregates
//! (P3)", and planning's ruling H): `SUM`, `AVERAGE`, `MIN`, `MAX`,
//! `COUNTA`, `LARGE`, `RANK`, `SUBTOTAL` and `SUMPRODUCT`; and eleven of
//! `specs/0068-calc-functions-third-set.md`, "Logic, information, counting
//! and statistics (P1)", and planning's ruling A: `COUNT`, `COUNTBLANK`,
//! `AVERAGEA`, `MAXA`, `MINA`, `PRODUCT`, `STDEV`, `STDEVP`, `VAR`, `VARP`
//! and `SMALL`.
//!
//! An aggregate reads each area in one pass over its cells in use
//! ([`super::area`]), row by row, and keeps no copy of it; `LARGE`, `STDEV`,
//! `STDEVP`, `VAR` and `VARP` keep the numbers they read, and `SUMPRODUCT`
//! reads its areas side by side. A sum is a plain left-to-right sum of
//! doubles.
//!
//! # Values written as arguments and values read from an area
//!
//! As Microsoft's documentation of `SUM`, `AVERAGE`, `MIN` and `MAX`
//! states:
//!
//! - In an area, a reference to one cell included, only numbers are taken;
//!   texts, booleans and empty cells are skipped. An error is the result.
//! - A value written as an argument (or given by a function) is taken
//!   when it is a number, a boolean (1 or 0) or a text that reads as a
//!   number; any other text is `#VALUE!`; an error is the result.
//!
//! The first error in reading order (arguments left to right, an area row
//! by row) is the result, and reading stops there.
//!
//! # The functions
//!
//! - `SUM`; `AVERAGE` (the sum over the count, `#DIV/0!` when no number is
//!   taken, as documented); `MIN` and `MAX` (0 when no number is taken, as
//!   documented).
//! - `COUNTA`: the count of values that are not empty: in an area, every
//!   cell that is not empty, an error or an empty text included (as
//!   documented); as an argument, every value, an error included.
//! - `LARGE(array, k)`: the k-th largest number of the array; `#NUM!` when
//!   k is below 1 or above the count of numbers (as documented).
//! - `RANK(number, ref, order)`: one more than the count of numbers in
//!   `ref` above `number` (below it when `order` is not 0); equal numbers
//!   share a rank; `#N/A` when `number` is not in `ref` (as documented).
//! - `SUBTOTAL(n, ref, ...)`: function numbers 1 to 11 are `AVERAGE`,
//!   `COUNT`, `COUNTA`, `MAX`, `MIN`, `PRODUCT`, `STDEV`, `STDEVP`, `SUM`,
//!   `VAR` and `VARP` over the references, and 101 to 111 the same.
//!   2 and 102 take `COUNT`'s rule for a reference, so an error cell is
//!   skipped, as 3 and 103 skip none (`specs/0068` ruling H 5).
//! - An argument Excel reads as an array (each of `SUMPRODUCT`'s, the first
//!   of `LARGE`) must be a reference, a name, a table reference, those
//!   joined by the range operator, a literal, or one of those in
//!   parentheses, or must hold no reference, name, table reference or call
//!   anywhere (`-1`, `2*3`); anything else (`(A1:A3>0)*B1:B3`) would need
//!   array arithmetic the evaluator does not have, and the formula is
//!   refused as `array_argument` when the call is reached (planning's
//!   rulings I 1 and K 2). A name or a table reference there is refused as
//!   `name` or `table` when reached.
//! - `SUMPRODUCT(a, ...)`: the sum over the positions of the products of
//!   the arrays' values there; an entry that is not a number counts as 0
//!   (as documented); arrays of unequal shape are `#VALUE!` (as documented).
//!
//! # The eleven of `specs/0068`
//!
//! - `PRODUCT`, `STDEV`, `STDEVP`, `VAR` and `VARP` take their numbers as
//!   `SUM` does, and give what `SUBTOTAL` 6, 7, 8, 10 and 11 give: `STDEV`
//!   and `VAR` divide by n - 1 and are `#DIV/0!` for fewer than two
//!   numbers, `STDEVP` and `VARP` divide by n and are `#DIV/0!` for none,
//!   `PRODUCT` of no number is 0.
//! - `COUNT`: the count of numbers. In an area only numbers count; texts,
//!   booleans, empty cells and errors do not, and an error is never the
//!   result (as documented). A value written as an argument counts when it
//!   is a number, a boolean, or a text that reads as a number or a date;
//!   any other text and an error do not count.
//! - `COUNTBLANK(area)`: the count of the area's cells that are empty or
//!   hold the empty text (as documented), the cells past those in use
//!   included. An argument that is not an area is `#VALUE!`. An error cell
//!   is not blank and is not the result.
//! - `AVERAGEA`, `MAXA` and `MINA`: as `AVERAGE`, `MAX` and `MIN`, but in
//!   an area a text, the empty text included, is 0 and a boolean 1 or 0 (as
//!   documented); empty cells are skipped. A value written as an argument
//!   is read as `SUM` reads it. `AVERAGEA` of nothing is `#DIV/0!`; `MAXA`
//!   and `MINA` of nothing are 0.
//! - `SMALL(array, k)`: the k-th smallest number of the array, read as
//!   `LARGE` reads its arguments but for the fraction of `k`, which `SMALL`
//!   drops and `LARGE` rounds up.
//!
//! # `RANK.AVG` (`specs/0074`, "Statistics, rounding and dates (P3)")
//!
//! `RANK.AVG(number, ref, order)`: `RANK`'s rank, and for a number that is
//! in `ref` more than once the mean of the ranks the equal numbers take, as
//! the correction on Microsoft's page of `RANK.EQ` gives; its arguments are
//! read and its errors given by `RANK`'s own pass.
//!
//! # `STDEVA`, `STDEVPA`, `VARA` and `VARPA` (`specs/0075`, "Statistics (P2)")
//!
//! `STDEV`, `STDEVP`, `VAR` and `VARP` of the values `AVERAGEA` takes. Their
//! pages say of a text in a reference both that it counts as 0 and that it is
//! ignored; it is 0 here, as to `AVERAGEA`. Too few values are `#DIV/0!`, which
//! the pages do not state (a choice).
//!
//! # Limits stated
//!
//! - `SUBTOTAL` skips the rows a filter hides, with every function number,
//!   and with 101 to 111 the rows hidden by hand too (as documented). The
//!   evaluator asks the caller each row's state ([`Cells::row_state`]) and
//!   reads a skipped row's cells as empty; with the default (every row
//!   shown) every row is read and 101 to 111 behave as 1 to 11 (planning's
//!   ruling N 4).
//! - `SUBTOTAL` in Excel skips a cell that itself holds a `SUBTOTAL`, so a
//!   grand total over subtotals does not count them twice. The evaluator
//!   sees a cell's value, not its formula, so it asks the caller
//!   ([`Cells::holds_subtotal`]) and skips a cell the caller says holds one,
//!   as an empty cell; with the default (`false`) such cells are read as
//!   any other, a stated limit (planning's rulings I 3 and L 3).
//!
//! - `STDEV`, `STDEVP`, `VAR`, `VARP`, their four over `AVERAGEA`'s values and
//!   `SUBTOTAL` 7, 8, 10 and 11: where a number, a distance between two of
//!   them, or a result on the way lies above 2^900 or, not 0, below 2^-900 in
//!   size, a result can be `#NUM!` or lose digits (`specs/0075` ruling S 5).
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each is a rule chosen here and named in the P3 stop report.
//!
//! - A missing argument (`SUM(1,)`) is the number 0 to `SUM`, `AVERAGE`,
//!   `MIN` and `MAX` (so `AVERAGE(1,)` is 0.5), and a value to `COUNTA`.
//! - An empty value given by a function as an argument, and not as a cell
//!   of an area (as `IFERROR` gives for an empty cell), is the number 0 to
//!   `SUM`, `AVERAGE`, `MIN` and `MAX`, and a value to `COUNTA`. Excel gave
//!   so for `AVERAGE` and `COUNTA` (`specs/0066` ruling J 6, round 2's
//!   F07t005, F10t002, R14c); `SUM`, `MIN` and `MAX` share the reader and
//!   are unread. `SUBTOTAL` takes areas alone, so such a value there is
//!   `#VALUE!`; elsewhere a value is read as each function's rule below
//!   says (planning's ruling K 1).
//! - `LARGE`: its array written as one value is a list of that one number,
//!   read as arithmetic reads it; `k` is read as arithmetic reads it, and
//!   an error in `k` comes before one in the array (ruling J 7, round 2's
//!   F11t013). A `k` below 1 is `#NUM!` (`LARGE(x,0.5)`, F11t010); from 1
//!   it is rounded up to a whole number (`LARGE(x,1.2)` is the second
//!   largest).
//! - `RANK`: `number` is read as arithmetic reads it; `ref` must be an
//!   area, else `#VALUE!`; an error in `ref` is the result; numbers are
//!   compared exactly, as doubles.
//! - `SUBTOTAL`: the function number is read as arithmetic reads it and
//!   truncated toward 0; outside 1 to 11 and 101 to 111 it is `#VALUE!`; an
//!   argument after it that is not an area is `#VALUE!`. `COUNT` counts
//!   numbers; `PRODUCT` of no number is 0; `STDEV` and `VAR` of fewer than
//!   two numbers, and `STDEVP` and `VARP` of none, are `#DIV/0!`; the
//!   four are worked out by `super::precise`, whose sums keep about 32
//!   digits, so numbers far from 0 and close together lose none
//!   (`specs/0075` ruling K 1). Where the variance passes the doubles
//!   `STDEV` and `STDEVP` are `#NUM!`, and where it falls below them 0,
//!   though the deviation could be held (its ruling L 6).
//! - `SUMPRODUCT`: a value written as an argument is an array of one; a
//!   missing argument is `#VALUE!`; texts and booleans count as 0, written
//!   as arguments too; the first error in reading order (position by
//!   position, row by row, arguments left to right at each) is the result.
//!
//! For the eleven of `specs/0068`, each a choice named in the P1 design note
//! and given a case in P3 (ruling A 6):
//!
//! - A missing argument and an empty value a function gives are the number
//!   0, as to `SUM`: `COUNT(1,)` is 2; to `AVERAGEA`, `MAXA` and `MINA` they
//!   are 0 too. `PRODUCT` alone passes over a missing argument, as Excel
//!   gave 6 for `PRODUCT(2,,3)` (`specs/0071` ruling G 3, product-3), so
//!   `PRODUCT(2,)` is 2; an empty value a function gives is still 0 to it.
//! - `SMALL`'s `k` is read as `LARGE`'s, its error first, and below 1 or
//!   above the count of numbers it is `#NUM!`; otherwise its fraction is
//!   dropped, as Excel gave the smallest of three numbers for a `k` of 1.9
//!   and `#NUM!` for one of 3.5 (`specs/0071` rulings G 2 and K 2, small-6
//!   and small-11).
//! - `COUNTBLANK` counts a cell holding the empty text as blank, as Excel's
//!   documentation states; whether LibreOffice does is unread.

use super::area::Area;
use super::functions::Function;
use super::precise::List;
use super::{Cell, Cells, Item, Refusal, RowState, each, extent_of, number, scalar};
use crate::value::{ErrorValue, Value};

/// An aggregate applied to its arguments.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: &[Item],
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    Ok(match f {
        Function::Sum => over(args, at, cells, Kind::Sum)?,
        Function::Average => over(args, at, cells, Kind::Average)?,
        Function::Min => over(args, at, cells, Kind::Min)?,
        Function::Max => over(args, at, cells, Kind::Max)?,
        Function::CountA => counta(args, cells)?,
        Function::Rank => rank(args, at, cells, false)?,
        Function::RankAvg => rank(args, at, cells, true)?,
        Function::Subtotal => subtotal(args, at, cells)?,
        Function::SumProduct => sumproduct(args, cells)?,
        Function::Product => {
            // A missing argument is passed over (specs/0071 ruling G 3).
            let given: Vec<Item> = args
                .iter()
                .filter(|a| !matches!(a, Item::Missing))
                .cloned()
                .collect();
            over(&given, at, cells, Kind::Product)?
        }
        Function::Stdev => over(args, at, cells, Kind::Stdev)?,
        Function::StdevP => over(args, at, cells, Kind::StdevP)?,
        Function::Var => over(args, at, cells, Kind::Var)?,
        Function::VarP => over(args, at, cells, Kind::VarP)?,
        Function::Count => count(args, at, cells)?,
        Function::CountBlank => countblank(args, cells)?,
        Function::AverageA => over_a(args, at, cells, Kind::Average)?,
        Function::MaxA => over_a(args, at, cells, Kind::Max)?,
        Function::MinA => over_a(args, at, cells, Kind::Min)?,
        Function::StdevA => over_a(args, at, cells, Kind::Stdev)?,
        Function::StdevPA => over_a(args, at, cells, Kind::StdevP)?,
        Function::VarA => over_a(args, at, cells, Kind::Var)?,
        Function::VarPA => over_a(args, at, cells, Kind::VarP)?,
        Function::Large => large(args, at, cells, true)?,
        Function::Small => large(args, at, cells, false)?,
        _ => Value::Error(ErrorValue::Value),
    })
}

/// What an aggregate makes of the numbers it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Sum,
    Average,
    Min,
    Max,
    Product,
    Stdev,
    StdevP,
    Var,
    VarP,
}

impl Kind {
    /// Whether it needs every number at the end.
    fn of_spread(self) -> bool {
        matches!(self, Kind::Stdev | Kind::StdevP | Kind::Var | Kind::VarP)
    }
}

/// The running state of one pass over numbers.
pub(super) struct Tally {
    kind: Kind,
    count: u64,
    sum: f64,
    product: f64,
    min: f64,
    max: f64,
    /// Every number taken, for a kind of spread alone.
    kept: Vec<f64>,
}

impl Tally {
    pub(super) fn new(kind: Kind) -> Tally {
        Tally {
            kind,
            count: 0,
            sum: 0.0,
            product: 0.0,
            min: 0.0,
            max: 0.0,
            kept: Vec::new(),
        }
    }

    pub(super) fn take(&mut self, n: f64) {
        if self.count == 0 {
            self.min = n;
            self.max = n;
            self.product = 1.0;
        }
        self.count += 1;
        self.sum += n;
        self.product *= n;
        self.min = self.min.min(n);
        self.max = self.max.max(n);
        if self.kind.of_spread() {
            self.kept.push(n);
        }
    }

    pub(super) fn result(&self) -> Value {
        let n = self.count as f64;
        let div0 = Value::Error(ErrorValue::Div0);
        match self.kind {
            Kind::Sum => Value::number(self.sum),
            Kind::Average if self.count == 0 => div0,
            Kind::Average => Value::number(self.sum / n),
            Kind::Min | Kind::Max if self.count == 0 => Value::Number(0.0),
            Kind::Min => Value::number(self.min),
            Kind::Max => Value::number(self.max),
            Kind::Product if self.count == 0 => Value::Number(0.0),
            Kind::Product => Value::number(self.product),
            Kind::Stdev | Kind::Var if self.count < 2 => div0,
            Kind::StdevP | Kind::VarP if self.count == 0 => div0,
            // A number too far from the first: no number.
            _ => Value::number(
                List::new(&self.kept).map_or(f64::NAN, |list| match self.kind {
                    Kind::Var => list.variance(n - 1.0),
                    Kind::VarP => list.variance(n),
                    Kind::Stdev => list.deviation(n - 1.0),
                    _ => list.deviation(n),
                }),
            ),
        }
    }
}

/// The numbers of the arguments as `SUM` takes them, each given to `take`;
/// the first error, if any, after which nothing more is read.
pub(super) fn numbers<C: Cells + ?Sized>(
    args: &[Item],
    at: usize,
    cells: &mut C,
    take: &mut impl FnMut(f64),
) -> Result<Option<ErrorValue>, Refusal> {
    for arg in args {
        match arg {
            Item::Missing | Item::Value(Value::Empty) => take(0.0),
            Item::Value(Value::Number(n)) => take(*n),
            Item::Value(Value::Boolean(b)) => take(f64::from(u8::from(*b))),
            Item::Value(v @ Value::Text(_)) => match number(v, at, cells)? {
                Ok(n) => take(n),
                Err(e) => return Ok(Some(e)),
            },
            Item::Value(Value::Error(e)) => return Ok(Some(*e)),
            Item::Area(area, at) => {
                if let Some(e) = area_numbers(area, *at, cells, take)? {
                    return Ok(Some(e));
                }
            }
        }
    }
    Ok(None)
}

/// The numbers of one area's cells in use; its first error, if any.
fn area_numbers<C: Cells + ?Sized>(
    area: &Area,
    at: usize,
    cells: &mut C,
    take: &mut impl FnMut(f64),
) -> Result<Option<ErrorValue>, Refusal> {
    let mut error = None;
    each(area, at, cells, |v| match v {
        Value::Number(n) => {
            take(n);
            true
        }
        Value::Error(e) => {
            error = Some(e);
            false
        }
        _ => true,
    })?;
    Ok(error)
}

/// `SUM`, `AVERAGE`, `MIN` or `MAX` (and `SUBTOTAL`'s forms) over the
/// arguments.
fn over<C: Cells + ?Sized>(
    args: &[Item],
    at: usize,
    cells: &mut C,
    kind: Kind,
) -> Result<Value, Refusal> {
    let mut tally = Tally::new(kind);
    Ok(match numbers(args, at, cells, &mut |n| tally.take(n))? {
        Some(e) => Value::Error(e),
        None => tally.result(),
    })
}

/// `AVERAGEA`, `MAXA`, `MINA`, `STDEVA`, `STDEVPA`, `VARA` or `VARPA` over
/// the arguments: in an area a text is 0 and a boolean 1 or 0; a value written is read as `SUM` reads it.
fn over_a<C: Cells + ?Sized>(
    args: &[Item],
    at: usize,
    cells: &mut C,
    kind: Kind,
) -> Result<Value, Refusal> {
    let mut tally = Tally::new(kind);
    for arg in args {
        let error = match arg {
            Item::Area(area, at) => {
                let mut error = None;
                each(area, *at, cells, |v| match v {
                    Value::Number(n) => {
                        tally.take(n);
                        true
                    }
                    Value::Boolean(b) => {
                        tally.take(f64::from(u8::from(b)));
                        true
                    }
                    Value::Text(_) => {
                        tally.take(0.0);
                        true
                    }
                    Value::Empty => true,
                    Value::Error(e) => {
                        error = Some(e);
                        false
                    }
                })?;
                error
            }
            value => numbers(std::slice::from_ref(value), at, cells, &mut |n| {
                tally.take(n)
            })?,
        };
        if let Some(e) = error {
            return Ok(Value::Error(e));
        }
    }
    Ok(tally.result())
}

/// `COUNT`: numbers alone, never an error.
fn count<C: Cells + ?Sized>(args: &[Item], at: usize, cells: &mut C) -> Result<Value, Refusal> {
    let mut count = 0u64;
    for arg in args {
        match arg {
            Item::Missing | Item::Value(Value::Empty | Value::Number(_) | Value::Boolean(_)) => {
                count += 1
            }
            Item::Value(v @ Value::Text(_)) => {
                if number(v, at, cells)?.is_ok() {
                    count += 1;
                }
            }
            Item::Value(Value::Error(_)) => {}
            Item::Area(area, at) => each(area, *at, cells, |v| {
                if matches!(v, Value::Number(_)) {
                    count += 1;
                }
                true
            })?,
        }
    }
    Ok(Value::Number(count as f64))
}

/// `COUNTBLANK(area)`: empty cells and cells holding the empty text, those
/// past the cells in use included.
fn countblank<C: Cells + ?Sized>(args: &[Item], cells: &mut C) -> Result<Value, Refusal> {
    let Some(Item::Area(area, at)) = args.first() else {
        return Ok(Value::Error(ErrorValue::Value));
    };
    let mut read = 0u64;
    let mut blank = 0u64;
    each(area, *at, cells, |v| {
        read += 1;
        if matches!(&v, Value::Empty) || matches!(&v, Value::Text(t) if t.is_empty()) {
            blank += 1;
        }
        true
    })?;
    let all = u64::from(area.rows()) * u64::from(area.columns());
    Ok(Value::Number((blank + (all - read)) as f64))
}

/// `COUNTA`.
fn counta<C: Cells + ?Sized>(args: &[Item], cells: &mut C) -> Result<Value, Refusal> {
    let mut count = 0u64;
    for arg in args {
        match arg {
            Item::Value(_) | Item::Missing => count += 1,
            Item::Area(area, at) => each(area, *at, cells, |v| {
                if v != Value::Empty {
                    count += 1;
                }
                true
            })?,
        }
    }
    Ok(Value::Number(count as f64))
}

/// The second argument read as a number, for `LARGE`, `SMALL`,
/// `PERCENTILE` and `QUARTILE`.
pub(super) fn second<C: Cells + ?Sized>(
    args: &[Item],
    at: usize,
    cells: &mut C,
) -> Result<Result<f64, ErrorValue>, Refusal> {
    number(
        &scalar(args.get(1).cloned().unwrap_or(Item::Missing), cells)?,
        at,
        cells,
    )
}

/// The first argument as `LARGE` reads its array: an area's numbers, or a
/// value as a list of one number read as arithmetic reads it.
pub(super) fn array<C: Cells + ?Sized>(
    args: &[Item],
    at: usize,
    cells: &mut C,
) -> Result<Result<Vec<f64>, ErrorValue>, Refusal> {
    let mut list: Vec<f64> = Vec::new();
    match args.first().unwrap_or(&Item::Missing) {
        Item::Area(area, at) => {
            if let Some(e) = area_numbers(area, *at, cells, &mut |n| list.push(n))? {
                return Ok(Err(e));
            }
        }
        other => match number(&scalar(other.clone(), cells)?, at, cells)? {
            Ok(n) => list.push(n),
            Err(e) => return Ok(Err(e)),
        },
    }
    Ok(Ok(list))
}

/// `LARGE(array, k)` (`largest`) or `SMALL(array, k)`.
fn large<C: Cells + ?Sized>(
    args: &[Item],
    at: usize,
    cells: &mut C,
    largest: bool,
) -> Result<Value, Refusal> {
    // k first: its error comes before the array's (ruling J 7).
    let k = match second(args, at, cells)? {
        Ok(k) => k,
        Err(e) => return Ok(Value::Error(e)),
    };
    let mut list = match array(args, at, cells)? {
        Ok(list) => list,
        Err(e) => return Ok(Value::Error(e)),
    };
    // Below 1 or above the count, before rounding (ruling J 7, and
    // specs/0071 ruling K 2); to LARGE the same as after rounding up.
    if k < 1.0 || k > list.len() as f64 {
        return Ok(Value::Error(ErrorValue::Num));
    }
    // LARGE rounds k up (F11t009); SMALL drops its fraction (specs/0071
    // ruling G 2).
    let k = if largest { k.ceil() } else { k.trunc() };
    let index = k as usize - 1;
    let (_, kth, _) = if largest {
        list.select_nth_unstable_by(index, |a, b| b.total_cmp(a))
    } else {
        list.select_nth_unstable_by(index, f64::total_cmp)
    };
    Ok(Value::number(*kth))
}

/// `RANK(number, ref, order)`, or `RANK.AVG` when `average`.
fn rank<C: Cells + ?Sized>(
    args: &[Item],
    at: usize,
    cells: &mut C,
    average: bool,
) -> Result<Value, Refusal> {
    let sought = match number(
        &scalar(args.first().cloned().unwrap_or(Item::Missing), cells)?,
        at,
        cells,
    )? {
        Ok(n) => n,
        Err(e) => return Ok(Value::Error(e)),
    };
    let ascending = match args.get(2) {
        None => false,
        Some(order) => match number(&scalar(order.clone(), cells)?, at, cells)? {
            Ok(o) => o != 0.0,
            Err(e) => return Ok(Value::Error(e)),
        },
    };
    let Some(Item::Area(area, at)) = args.get(1) else {
        return Ok(Value::Error(ErrorValue::Value));
    };
    let mut before = 0u64;
    let mut equal = 0u64;
    let error = area_numbers(area, *at, cells, &mut |n| {
        if n == sought {
            equal += 1;
        } else if (ascending && n < sought) || (!ascending && n > sought) {
            before += 1;
        }
    })?;
    Ok(match error {
        Some(e) => Value::Error(e),
        None if equal == 0 => Value::Error(ErrorValue::NA),
        // The mean of the ranks before + 1 to before + equal.
        None if average => Value::Number(before as f64 + (equal as f64 + 1.0) / 2.0),
        None => Value::Number(before as f64 + 1.0),
    })
}

/// `SUBTOTAL(n, ref, ...)`.
fn subtotal<C: Cells + ?Sized>(args: &[Item], at: usize, cells: &mut C) -> Result<Value, Refusal> {
    let n = match number(
        &scalar(args.first().cloned().unwrap_or(Item::Missing), cells)?,
        at,
        cells,
    )? {
        Ok(n) => n.trunc(),
        Err(e) => return Ok(Value::Error(e)),
    };
    let by_hand = (101.0..=111.0).contains(&n);
    let plain = if by_hand { n - 100.0 } else { n };
    let kind = match plain as i64 {
        _ if !(1.0..=11.0).contains(&plain) => return Ok(Value::Error(ErrorValue::Value)),
        1 => Kind::Average,
        // COUNT's rule for a reference: an error cell is skipped
        // (specs/0068 ruling H 5).
        2 => {
            if args[1..].iter().any(|a| !matches!(a, Item::Area(..))) {
                return Ok(Value::Error(ErrorValue::Value));
            }
            return count(&args[1..], at, &mut SkipSubtotals(cells, by_hand));
        }
        3 => {
            if args[1..].iter().any(|a| !matches!(a, Item::Area(..))) {
                return Ok(Value::Error(ErrorValue::Value));
            }
            return counta(&args[1..], &mut SkipSubtotals(cells, by_hand));
        }
        4 => Kind::Max,
        5 => Kind::Min,
        6 => Kind::Product,
        7 => Kind::Stdev,
        8 => Kind::StdevP,
        9 => Kind::Sum,
        10 => Kind::Var,
        _ => Kind::VarP,
    };
    if args[1..].iter().any(|a| !matches!(a, Item::Area(..))) {
        return Ok(Value::Error(ErrorValue::Value));
    }
    over(&args[1..], at, &mut SkipSubtotals(cells, by_hand), kind)
}

/// The caller's cells as `SUBTOTAL` reads them: a cell the caller says
/// holds a `SUBTOTAL`, and a cell of a row a filter hides, are empty; with
/// 101 to 111 (the `bool`), so is a cell of a row hidden by hand.
struct SkipSubtotals<'c, C: ?Sized>(&'c mut C, bool);

impl<C: Cells + ?Sized> Cells for SkipSubtotals<'_, C> {
    fn value(&mut self, cell: &Cell) -> Option<Value> {
        let skipped = match self.0.row_state(cell.sheet.as_ref(), cell.row) {
            RowState::Filtered => true,
            RowState::HiddenByHand => self.1,
            _ => false,
        };
        if skipped || self.0.holds_subtotal(cell) {
            Some(Value::Empty)
        } else {
            self.0.value(cell)
        }
    }

    fn own_cell(&self) -> Option<(u32, u32)> {
        self.0.own_cell()
    }

    fn used(&mut self, sheet: Option<&super::Sheet>) -> Option<(u32, u32)> {
        self.0.used(sheet)
    }

    fn holds_subtotal(&mut self, cell: &Cell) -> bool {
        self.0.holds_subtotal(cell)
    }

    fn holds_formula(&mut self, cell: &Cell) -> Option<bool> {
        self.0.holds_formula(cell)
    }

    fn holds_sheet(&mut self, sheet: &super::Sheet) -> Option<bool> {
        self.0.holds_sheet(sheet)
    }

    fn row_state(&mut self, sheet: Option<&super::Sheet>, row: u32) -> RowState {
        self.0.row_state(sheet, row)
    }

    fn date_system(&self) -> super::Epoch {
        self.0.date_system()
    }

    fn today(&self) -> Option<f64> {
        self.0.today()
    }

    fn now(&self) -> Option<f64> {
        self.0.now()
    }
}

/// `SUMPRODUCT(a, ...)`.
fn sumproduct<C: Cells + ?Sized>(args: &[Item], cells: &mut C) -> Result<Value, Refusal> {
    // The shape of each argument: an area's, or one for a value.
    let mut shape = None;
    let mut rows_in_use = 0u32;
    let mut columns_in_use = 0u32;
    for arg in args {
        let this = match arg {
            Item::Missing => return Ok(Value::Error(ErrorValue::Value)),
            Item::Value(_) => (1, 1),
            Item::Area(area, _) => (area.rows(), area.columns()),
        };
        if shape.is_some_and(|s| s != this) {
            return Ok(Value::Error(ErrorValue::Value));
        }
        shape = Some(this);
    }
    for arg in args {
        let (r, c) = match arg {
            Item::Area(area, at) => extent_of(area, *at, cells)?,
            _ => (1, 1),
        };
        rows_in_use = rows_in_use.max(r);
        columns_in_use = columns_in_use.max(c);
    }
    // Past the extents every entry is empty, so every product is 0.
    let mut sum = 0.0;
    for row in 1..=rows_in_use {
        for column in 1..=columns_in_use {
            let mut product = 1.0;
            for arg in args {
                let v = match arg {
                    Item::Area(area, at) => area
                        .value(row, column, cells)
                        .map_err(|_| super::refuse_cell(*at))?,
                    Item::Value(v) => v.clone(),
                    Item::Missing => Value::Empty,
                };
                match v {
                    Value::Number(n) => product *= n,
                    Value::Error(e) => return Ok(Value::Error(e)),
                    _ => product = 0.0,
                }
            }
            sum += product;
        }
    }
    Ok(Value::number(sum))
}

#[cfg(test)]
mod tests;
