//! The functions of lookup and reference: the seven of
//! `specs/0063-calc-functions-first-set.md`, "Lookup and the comparison
//! (P4)", and planning's ruling L (`INDEX`, `MATCH`, `VLOOKUP`, `ROW`,
//! `ROWS`, `COLUMN` and `OFFSET`), and five of the six of
//! `specs/0069-calc-functions-fourth-set.md`, "Lookup (P3)", and its
//! ruling G (`HLOOKUP`, `LOOKUP`, `COLUMNS`, `ADDRESS` and `HYPERLINK`;
//! the sixth, `INDIRECT`, reads a text with the evaluator's own machine
//! and is in `super`). `XLOOKUP` and `XMATCH` (`specs/0074`) are in the
//! module's own `xlookup`.
//!
//! `INDEX` and `OFFSET` give a reference, an area of cells made by
//! [`Area::sub_area`], so `SUM(INDEX(...):A9)` and `ROW(OFFSET(...))` read
//! cells; the others give one value. Every function reads the values the
//! caller gives (part 2's caller: the cached values); `OFFSET`, volatile in
//! Excel, is a plain function of its cells here.
//!
//! The arguments Excel reads as arrays (`INDEX`'s, `ROWS`'s and
//! `COLUMNS`'s first, `MATCH`'s, `VLOOKUP`'s and `HLOOKUP`'s second,
//! `LOOKUP`'s second and third) follow the rule of planning's rulings
//! I 1 and K 2 (`super`): an argument there that would need array
//! arithmetic is refused as `array_argument`.
//!
//! # As Microsoft's documentation states
//!
//! - `INDEX(reference, row, column)`: the cell at `row` and `column` of the
//!   reference, counted from 1; a row of 0 gives the whole column, a column
//!   of 0 the whole row; for a reference of one row (or one column) the
//!   one number given picks a column (a row). A row or column past the
//!   reference is `#REF!`. A reference of more than one row and more than
//!   one column with the column not given is `#REF!`, as Excel gave
//!   `SUM(INDEX(A1:B2,2))` (`specs/0066` ruling J 7, round 2's R35a); the
//!   column written empty, a row of 0 so, and an array constant with one
//!   number are unread (an array constant keeps the row it names).
//! - `MATCH(value, array, type)`: the position, from 1, of `value` in an
//!   array of one row or one column, else `#N/A`. Type 0 is the first value
//!   equal to it, texts compared case ignored with the wildcards `*`, `?`
//!   and `~` when `value` is a text; type 1 (the default) the largest value
//!   not above it, the array taken as ascending; type -1 the smallest value
//!   not below it, the array taken as descending. Not found is `#N/A`.
//! - `VLOOKUP(value, table, column, approximate)`: the value in `column`
//!   of the row whose first cell matches `value`, the match approximate
//!   (as `MATCH`'s type 1) unless `approximate` is `FALSE` or 0 (as type
//!   0). A column below 1 is `#VALUE!`; past the table, `#REF!`.
//! - `ROW(reference)`, `COLUMN(reference)`: the sheet's row or column of
//!   the reference; with no argument, the formula's own.
//! - `ROWS(array)`: its number of rows.
//! - `OFFSET(reference, rows, columns, height, width)`: the reference moved
//!   down `rows` and right `columns`, `height` by `width` cells (the
//!   reference's own size when not given); a result that leaves the sheet
//!   is `#REF!`.
//! - `HLOOKUP(value, table, row, approximate)`: `VLOOKUP` across: the
//!   table's first row is searched and the value is in `row` of the column
//!   found. The two share their code; `HLOOKUP` takes each of `VLOOKUP`'s
//!   rules and choices, a row below 1 `#VALUE!`, past the table `#REF!`.
//! - `LOOKUP(value, lookup_vector, result_vector)`, the vector form, and
//!   `LOOKUP(value, array)`, the array form: an approximate match, as
//!   `MATCH`'s type 1; a value below the first, or of no kind present, is
//!   `#N/A`. In the vector form the result is the value at the position
//!   found in the result vector, read along its own direction, whatever
//!   the lookup vector's. In the array form the search is along the first
//!   row of an array with more columns than rows, with the result from its
//!   last row, and else along its first column, with the result from its
//!   last column; the shape is the array's own size.
//! - `COLUMNS(array)`: its number of columns.
//! - `ADDRESS(row, column, abs_num, a1, sheet_text)`: the text of a
//!   reference. `abs_num` 1 (missing, or written empty) is `$C$2`, 2 is
//!   `C$2`, 3 is `$C2`, 4 is `C2`; with `a1` FALSE the R1C1 style, `R2C3`,
//!   `R2C[3]`, `R[2]C3` and `R[2]C[3]`. A row below 1 or above 1048576, a
//!   column below 1 or above 16384, or `abs_num` outside 1 to 4 is
//!   `#VALUE!`. With `sheet_text`, the sheet's name and `!` come first.
//! - `HYPERLINK(link, friendly_name)`: the friendly name's value, or the
//!   link's when it is alone. No link is followed and no part of the
//!   package is touched.
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each is a rule chosen here and named in the P4 stop report.
//!
//! - Numbers that pick a row, column, area, height or width are read as
//!   arithmetic reads them and truncated toward 0; a missing one is 0.
//! - The approximate search is a binary search over the positions in use:
//!   `low` 1 and `high` the last position in use; the middle is
//!   `low + (high - low) / 2`. A middle value of another kind than
//!   `value` (a number against a text, a boolean against either), an empty
//!   cell or an error, is passed over by stepping down from the middle to
//!   the nearest value of `value`'s kind not below `low`; with none, `low`
//!   becomes the middle plus 1. A value found that matches (not above
//!   `value` for type 1, not below for type -1) is kept and `low` becomes
//!   the middle plus 1; else `high` becomes the position found less 1. The
//!   last kept is the result. Numbers compare as doubles; texts case
//!   ignored; `FALSE` is below `TRUE`.
//! - An exact match compares values of the same kind alone: the number 1
//!   does not match the text `"1"`. Error and empty cells match nothing.
//! - `MATCH`'s type is read as arithmetic reads it, not truncated: 1 when
//!   above 0 (0.5 included), -1 when below 0, and 0 at 0. A
//!   `value` that is empty (an empty cell) is `#N/A` for `MATCH` and
//!   `VLOOKUP`. An array of more than one row and column is `#N/A`.
//! - `INDEX`: with a reference of more than one row and column and no
//!   column given, the row given picks a whole row. A negative row or
//!   column is `#VALUE!`. An area number of 1 is the reference; any other
//!   is `#REF!` (no union of references is read here); below 1, `#VALUE!`.
//!   A value written in place of the reference is an array of that one
//!   value.
//! - `VLOOKUP`: a cell found that is empty gives 0. A missing fourth
//!   argument (`VLOOKUP(x,t,2,)`) is `FALSE`.
//! - `OFFSET`: a height or width of 0 is `#REF!`; a negative one counts up
//!   or left from the moved cell, which stays the bottom or right edge.
//!   A reference that is an array of values, not cells, is `#VALUE!`.
//! - `ROW` and `COLUMN` of an area of more than one cell give its top row
//!   or left column; of a value that is not a reference, `#VALUE!` (an
//!   error is itself). With no argument, or a missing one, they need the
//!   formula's own cell and are refused as [`Class::Area`] without it.
//! - `ROWS` of a value that is not an area is 1 (an error is itself). Its
//!   argument is an array place, as `INDEX`'s first. `COLUMNS` alike.
//!
//! The choices of `specs/0069` ruling G, each given a tagged case in P4:
//!
//! - `LOOKUP`: an empty value looked up is `#N/A`, and an empty cell found
//!   gives 0, as for `VLOOKUP`; a value in place of a vector or array is an
//!   array of one. A lookup vector of more than one row and more than one
//!   column is `#N/A`, as `MATCH`'s array. A result vector of one cell is
//!   read in the lookup vector's direction; of more rows and columns, its
//!   first column, or its first row when wider than tall. Past the result
//!   vector's end the cell at that place counted on along its direction is
//!   read, as Excel reads it; past the sheet that is `#REF!`, and for an
//!   array of values that is too short, `#N/A`.
//! - `ADDRESS`: the numbers are read as arithmetic reads them and
//!   truncated; `a1` written empty is FALSE, as `VLOOKUP`'s fourth; the
//!   first error in argument order is the result. The sheet's name is
//!   quoted as emend's reference repairer writes a qualifier, but for a
//!   full stop: bare when every character is `_`, `.` or alphanumeric, the
//!   first not numeric, and it reads as no A1 or R1C1 reference and as
//!   neither `TRUE` nor `FALSE`; the repairer quotes a name with `.`, and
//!   Excel's `ADDRESS` gave `a.b` bare (`specs/0071` ruling K 9,
//!   address-10); else, and for a text whose first character is `.`, as
//!   Excel gave `.a` (ruling O 6, address-15), between apostrophes, each
//!   apostrophe doubled. A name whose last character is `.`, and one that
//!   begins with `.` after a workbook part, stay bare: both are unread. A
//!   sheet value that is not a text takes its text as `&` gives it. An
//!   empty text gives `!` and the reference. A text that starts with a
//!   workbook part `[...]` keeps it as written; the whole text is quoted
//!   when the name after it is not bare.
//! - `HYPERLINK`: an empty friendly name gives 0; the first error in
//!   argument order is the result.

use std::cmp::Ordering;

use super::area::{Area, MAX_COLUMN, MAX_ROW};
use super::criteria::{Piece, pattern, wildcard};
use super::functions::{Function, logical};
use super::{Cells, Class, Item, Refusal, extent_of, number, refuse, refuse_cell, scalar};
use crate::value::{ErrorValue, Value, compare};

mod xlookup;

/// One of the seven applied to its arguments, the byte offset of its name
/// at `at`.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Item, Refusal> {
    let value = |v: Value| Ok(Item::Value(v));
    match f {
        Function::Index => index(args, at, cells),
        Function::Match => value(lookup_match(args, at, cells)?),
        Function::VLookup | Function::HLookup => {
            value(table_lookup(args, at, cells, f == Function::HLookup)?)
        }
        Function::Lookup => value(lookup(args, at, cells)?),
        Function::Address => value(address(args, at, cells)?),
        Function::Hyperlink => value(hyperlink(args, cells)?),
        Function::Row | Function::Column => {
            value(row_or_column(f == Function::Row, args, at, cells)?)
        }
        Function::Rows | Function::Columns => value(match args.into_iter().next() {
            Some(Item::Area(area, _)) => Value::Number(f64::from(if f == Function::Rows {
                area.rows()
            } else {
                area.columns()
            })),
            Some(Item::Value(Value::Error(e))) => Value::Error(e),
            Some(Item::Value(_)) => Value::Number(1.0),
            Some(Item::Missing) | None => Value::Error(ErrorValue::Value),
        }),
        Function::Offset => offset(args, at, cells),
        Function::XLookup => xlookup::xlookup(args, at, cells),
        Function::XMatch => value(xlookup::xmatch(args, at, cells)?),
        _ => value(Value::Error(ErrorValue::Value)),
    }
}

/// A number read from an argument and truncated toward 0, or its error.
fn whole<C: Cells + ?Sized>(
    item: Item,
    at: usize,
    cells: &mut C,
) -> Result<Result<f64, ErrorValue>, Refusal> {
    let v = scalar(item, cells)?;
    Ok(number(&v, at, cells)?.map(f64::trunc))
}

/// An argument that is a reference or an array, as an area and the byte
/// offset it came from; a value is an array of one; an error is itself.
fn as_area(item: Item, at: usize) -> Result<(Area, usize), ErrorValue> {
    match item {
        Item::Area(area, at) => Ok((area, at)),
        Item::Value(Value::Error(e)) => Err(e),
        Item::Value(v) => Area::from_values(1, 1, vec![v])
            .map(|a| (a, at))
            .ok_or(ErrorValue::Value),
        Item::Missing => Err(ErrorValue::Value),
    }
}

/// `INDEX(reference, row, column, area)`.
fn index<C: Cells + ?Sized>(args: Vec<Item>, at: usize, cells: &mut C) -> Result<Item, Refusal> {
    let mut args = args.into_iter();
    let first = args.next().unwrap_or(Item::Missing);
    let row = whole(args.next().unwrap_or(Item::Missing), at, cells)?;
    let column = match args.next() {
        Some(item) => Some(whole(item, at, cells)?),
        None => None,
    };
    let area_number = match args.next() {
        Some(item) => Some(whole(item, at, cells)?),
        None => None,
    };
    let error = |e| Ok(Item::Value(Value::Error(e)));
    let (area, from) = match as_area(first, at) {
        Ok(a) => a,
        Err(e) => return error(e),
    };
    let row = match row {
        Ok(n) => n,
        Err(e) => return error(e),
    };
    let column = match column {
        Some(Err(e)) => return error(e),
        Some(Ok(n)) => Some(n),
        None => None,
    };
    match area_number {
        Some(Err(e)) => return error(e),
        Some(Ok(n)) if n < 1.0 => return error(ErrorValue::Value),
        Some(Ok(n)) if n > 1.0 => return error(ErrorValue::Ref),
        _ => {}
    }
    let (rows, columns) = (area.rows(), area.columns());
    // With one number, a reference of one row takes it as a column.
    let (r, c) = match column {
        Some(c) => (row, c),
        None if rows == 1 => (1.0, row),
        None if columns == 1 => (row, 1.0),
        // Ruling J 7.
        None if !area.is_array() => return error(ErrorValue::Ref),
        None => (row, 0.0),
    };
    if r < 0.0 || c < 0.0 {
        return error(ErrorValue::Value);
    }
    if r > f64::from(rows) || c > f64::from(columns) {
        return error(ErrorValue::Ref);
    }
    // Both are now whole numbers from 0 to the area's size.
    let (r, c) = (r as u32, c as u32);
    let (first_row, height) = if r == 0 { (1, rows) } else { (r, 1) };
    let (first_column, width) = if c == 0 { (1, columns) } else { (c, 1) };
    if area.is_array() {
        if height == 1 && width == 1 {
            return Ok(Item::Value(
                area.value(first_row, first_column, cells)
                    .map_err(|_| refuse_cell(from))?,
            ));
        }
        let mut values = Vec::new();
        for i in 0..height {
            for j in 0..width {
                values.push(
                    area.value(first_row + i, first_column + j, cells)
                        .map_err(|_| refuse_cell(from))?,
                );
            }
        }
        return Ok(Area::from_values(height, width, values)
            .map_or(Item::Value(Value::Error(ErrorValue::Ref)), |a| {
                Item::Area(a, from)
            }));
    }
    Ok(
        match area.sub_area(i64::from(first_row), i64::from(first_column), height, width) {
            Some(sub) => Item::Area(sub, from),
            None => Item::Value(Value::Error(ErrorValue::Ref)),
        },
    )
}

/// How a lookup matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    /// The first value equal.
    Exact,
    /// The largest value not above (type 1), by binary search.
    AtMost,
    /// The smallest value not below (type -1), by binary search.
    AtLeast,
}

/// A line of an area to search: its first column (`down`) or its first
/// row, over the positions in use.
struct Line<'a> {
    area: &'a Area,
    from: usize,
    down: bool,
    length: u32,
}

impl Line<'_> {
    fn get<C: Cells + ?Sized>(&self, i: u32, cells: &mut C) -> Result<Value, Refusal> {
        let (row, column) = if self.down { (i, 1) } else { (1, i) };
        self.area
            .value(row, column, cells)
            .map_err(|_| refuse_cell(self.from))
    }
}

/// The order of a value found against the value looked up, when both are
/// of one kind (numbers, texts, booleans); `None` otherwise.
fn order(found: &Value, sought: &Value) -> Option<Ordering> {
    let same = matches!(
        (found, sought),
        (Value::Number(_), Value::Number(_))
            | (Value::Text(_), Value::Text(_))
            | (Value::Boolean(_), Value::Boolean(_))
    );
    if same {
        compare(found, sought).ok()
    } else {
        None
    }
}

/// The position, from 1, of the value looked up in a line, or `None`.
fn search<C: Cells + ?Sized>(
    sought: &Value,
    line: &Line<'_>,
    mode: Mode,
    cells: &mut C,
) -> Result<Option<u32>, Refusal> {
    if mode == Mode::Exact {
        let pieces: Option<Vec<Piece>> = match sought {
            Value::Text(t) if t.contains(['*', '?', '~']) => Some(pattern(t)),
            _ => None,
        };
        for i in 1..=line.length {
            let found = line.get(i, cells)?;
            let equal = match (&pieces, &found) {
                (Some(p), Value::Text(t)) => wildcard(p, t),
                _ => order(&found, sought) == Some(Ordering::Equal),
            };
            if equal {
                return Ok(Some(i));
            }
        }
        return Ok(None);
    }
    let (mut low, mut high) = (1i64, i64::from(line.length));
    let mut kept = None;
    while low <= high {
        let middle = low + (high - low) / 2;
        // The nearest value of the sought kind at or below the middle.
        let mut at = middle;
        let mut seen = None;
        while at >= low {
            // `at` is from 1 to the line's length, so it fits a u32.
            let found = line.get(at as u32, cells)?;
            if let Some(o) = order(&found, sought) {
                seen = Some(o);
                break;
            }
            at -= 1;
        }
        let Some(o) = seen else {
            low = middle + 1;
            continue;
        };
        let matches = match mode {
            Mode::AtMost => o != Ordering::Greater,
            _ => o != Ordering::Less,
        };
        if matches {
            kept = Some(at as u32);
            low = middle + 1;
        } else {
            high = at - 1;
        }
    }
    Ok(kept)
}

/// The line of an area to search, over its positions in use.
fn line_of<'a, C: Cells + ?Sized>(
    area: &'a Area,
    from: usize,
    down: bool,
    cells: &mut C,
) -> Result<Line<'a>, Refusal> {
    let (rows, columns) = extent_of(area, from, cells)?;
    Ok(Line {
        area,
        from,
        down,
        length: if down { rows } else { columns },
    })
}

/// `MATCH(value, array, type)`.
fn lookup_match<C: Cells + ?Sized>(
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let mut args = args.into_iter();
    let sought = scalar(args.next().unwrap_or(Item::Missing), cells)?;
    let array = args.next().unwrap_or(Item::Missing);
    // The type's sign, not truncated: 0.5 is 1.
    let kind = match args.next() {
        Some(item) => number(&scalar(item, cells)?, at, cells)?,
        None => Ok(1.0),
    };
    if let Value::Error(e) = sought {
        return Ok(Value::Error(e));
    }
    let (area, from) = match array {
        Item::Missing => return Ok(Value::Error(ErrorValue::NA)),
        other => match as_area(other, at) {
            Ok(a) => a,
            Err(e) => return Ok(Value::Error(e)),
        },
    };
    let mode = match kind {
        Err(e) => return Ok(Value::Error(e)),
        Ok(n) if n > 0.0 => Mode::AtMost,
        Ok(n) if n < 0.0 => Mode::AtLeast,
        Ok(_) => Mode::Exact,
    };
    if sought == Value::Empty || (area.rows() > 1 && area.columns() > 1) {
        return Ok(Value::Error(ErrorValue::NA));
    }
    let line = line_of(&area, from, area.columns() == 1, cells)?;
    Ok(match search(&sought, &line, mode, cells)? {
        Some(i) => Value::Number(f64::from(i)),
        None => Value::Error(ErrorValue::NA),
    })
}

/// `VLOOKUP(value, table, column, approximate)`, or `HLOOKUP(value,
/// table, row, approximate)` when `across`: the same code, the table's
/// first row searched and a row picked in place of its first column and a
/// column (`specs/0069` ruling G 1).
fn table_lookup<C: Cells + ?Sized>(
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
    across: bool,
) -> Result<Value, Refusal> {
    let mut args = args.into_iter();
    let sought = scalar(args.next().unwrap_or(Item::Missing), cells)?;
    let table = args.next().unwrap_or(Item::Missing);
    let column = whole(args.next().unwrap_or(Item::Missing), at, cells)?;
    let approximate = match args.next() {
        Some(item) => logical(&scalar(item, cells)?),
        None => Ok(true),
    };
    if let Value::Error(e) = sought {
        return Ok(Value::Error(e));
    }
    let (area, from) = match as_area(table, at) {
        Ok(a) => a,
        Err(e) => return Ok(Value::Error(e)),
    };
    let column = match column {
        Err(e) => return Ok(Value::Error(e)),
        Ok(n) if n < 1.0 => return Ok(Value::Error(ErrorValue::Value)),
        Ok(n) if n > f64::from(if across { area.rows() } else { area.columns() }) => {
            return Ok(Value::Error(ErrorValue::Ref));
        }
        // From 1 to the table's columns (rows when `across`).
        Ok(n) => n as u32,
    };
    let mode = match approximate {
        Err(e) => return Ok(Value::Error(e)),
        Ok(true) => Mode::AtMost,
        Ok(false) => Mode::Exact,
    };
    if sought == Value::Empty {
        return Ok(Value::Error(ErrorValue::NA));
    }
    let line = line_of(&area, from, !across, cells)?;
    Ok(match search(&sought, &line, mode, cells)? {
        Some(found) => match area
            .value(
                if across { column } else { found },
                if across { found } else { column },
                cells,
            )
            .map_err(|_| refuse_cell(from))?
        {
            Value::Empty => Value::Number(0.0),
            v => v,
        },
        None => Value::Error(ErrorValue::NA),
    })
}

/// An argument that is a reference or an array as an area, or its error.
fn area_or_error(item: Item, at: usize) -> Result<(Area, usize), Value> {
    as_area(item, at).map_err(Value::Error)
}

/// A value found in a result: an empty cell gives 0, as `VLOOKUP`'s does.
fn found_value(v: Value) -> Value {
    match v {
        Value::Empty => Value::Number(0.0),
        v => v,
    }
}

/// `LOOKUP(value, lookup_vector, result_vector)` or `LOOKUP(value,
/// array)`: an approximate match, as `MATCH`'s type 1.
fn lookup<C: Cells + ?Sized>(args: Vec<Item>, at: usize, cells: &mut C) -> Result<Value, Refusal> {
    let mut args = args.into_iter();
    let sought = scalar(args.next().unwrap_or(Item::Missing), cells)?;
    let searched = args.next().unwrap_or(Item::Missing);
    let result = args.next();
    if let Value::Error(e) = sought {
        return Ok(Value::Error(e));
    }
    let (area, from) = match area_or_error(searched, at) {
        Ok(a) => a,
        Err(e) => return Ok(e),
    };
    let result = match result.map(|r| area_or_error(r, at)) {
        None => None,
        Some(Ok(r)) => Some(r),
        Some(Err(e)) => return Ok(e),
    };
    if sought == Value::Empty {
        return Ok(Value::Error(ErrorValue::NA));
    }
    let Some((result, result_from)) = result else {
        // The array form: along the first row when wider than tall, else
        // the first column; the result from the last row or column.
        let across = area.columns() > area.rows();
        let line = line_of(&area, from, !across, cells)?;
        return Ok(match search(&sought, &line, Mode::AtMost, cells)? {
            Some(found) => {
                let (row, column) = if across {
                    (area.rows(), found)
                } else {
                    (found, area.columns())
                };
                found_value(
                    area.value(row, column, cells)
                        .map_err(|_| refuse_cell(from))?,
                )
            }
            None => Value::Error(ErrorValue::NA),
        });
    };
    // The vector form: a lookup vector of one row or one column (choice:
    // of more, `#N/A`, as `MATCH`'s array).
    let down = match (area.rows(), area.columns()) {
        (_, 1) => true,
        (1, _) => false,
        _ => return Ok(Value::Error(ErrorValue::NA)),
    };
    let line = line_of(&area, from, down, cells)?;
    let Some(found) = search(&sought, &line, Mode::AtMost, cells)? else {
        return Ok(Value::Error(ErrorValue::NA));
    };
    // The result along its own direction: one cell takes the lookup
    // vector's; more rows and columns, its first column, or its first row
    // when wider than tall (choice).
    let result_down = match (result.rows(), result.columns()) {
        (1, 1) => down,
        (rows, columns) => rows >= columns,
    };
    let (row, column) = if result_down { (found, 1) } else { (1, found) };
    if result.is_array() {
        // An array of values too short has no cell past its end.
        if row > result.rows() || column > result.columns() {
            return Ok(Value::Error(ErrorValue::NA));
        }
        return Ok(found_value(
            result
                .value(row, column, cells)
                .map_err(|_| refuse_cell(result_from))?,
        ));
    }
    // Past the result's end, the cell at that place counted on along its
    // direction, as Excel reads it (choice); past the sheet, `#REF!`.
    Ok(
        match result.sub_area(i64::from(row), i64::from(column), 1, 1) {
            Some(cell) => found_value(
                cell.value(1, 1, cells)
                    .map_err(|_| refuse_cell(result_from))?,
            ),
            None => Value::Error(ErrorValue::Ref),
        },
    )
}

/// `ADDRESS(row, column, abs_num, a1, sheet_text)`: a reference's text.
fn address<C: Cells + ?Sized>(args: Vec<Item>, at: usize, cells: &mut C) -> Result<Value, Refusal> {
    let mut args = args.into_iter();
    let row = whole(args.next().unwrap_or(Item::Missing), at, cells)?;
    let column = whole(args.next().unwrap_or(Item::Missing), at, cells)?;
    // Missing or written empty, 1.
    let kind = match args.next() {
        None | Some(Item::Missing) => Ok(1.0),
        Some(item) => whole(item, at, cells)?,
    };
    let a1 = match args.next() {
        None => Ok(true),
        Some(item) => logical(&scalar(item, cells)?),
    };
    let sheet = match args.next() {
        None => None,
        Some(item) => Some(scalar(item, cells)?.to_text()),
    };
    let (row, column, kind, a1) = match (row, column, kind, a1) {
        (Err(e), ..) | (_, Err(e), ..) | (_, _, Err(e), _) | (.., Err(e)) => {
            return Ok(Value::Error(e));
        }
        (Ok(r), Ok(c), Ok(k), Ok(a)) => (r, c, k, a),
    };
    let sheet = match sheet {
        Some(Err(e)) => return Ok(Value::Error(e)),
        Some(Ok(t)) => Some(t),
        None => None,
    };
    if !(1.0..=f64::from(MAX_ROW)).contains(&row)
        || !(1.0..=f64::from(MAX_COLUMN)).contains(&column)
        || !(1.0..=4.0).contains(&kind)
    {
        return Ok(Value::Error(ErrorValue::Value));
    }
    // Whole and within the sheet, and 1 to 4.
    let (row, column, kind) = (row as u32, column as u32, kind as u32);
    let (row_fixed, column_fixed) = (kind <= 2, kind % 2 == 1);
    let reference = if a1 {
        let letters = letters(column);
        let dollar = |fixed: bool| if fixed { "$" } else { "" };
        format!(
            "{}{letters}{}{row}",
            dollar(column_fixed),
            dollar(row_fixed)
        )
    } else {
        let part = |axis: char, n: u32, fixed: bool| {
            if fixed {
                format!("{axis}{n}")
            } else {
                format!("{axis}[{n}]")
            }
        };
        format!(
            "{}{}",
            part('R', row, row_fixed),
            part('C', column, column_fixed)
        )
    };
    Ok(Value::Text(match sheet {
        None => reference,
        Some(name) => format!("{}!{reference}", sheet_text(&name)),
    }))
}

/// A column's letters, the column within the sheet.
pub(super) fn letters(column: u32) -> String {
    let name = emend::CellRef {
        row: 1,
        col: column,
    }
    .a1();
    name.trim_end_matches('1').to_string()
}

/// A sheet's name as `ADDRESS` writes it before `!`: as emend's reference
/// repairer writes a qualifier (`specs/0069` ruling G 1), but for a full
/// stop (`specs/0071` rulings K 9 and O 6): bare when [`bare`] says so and
/// the text's first character is no full stop, else between apostrophes
/// with each apostrophe doubled. A workbook part `[...]` at its start is
/// kept as written, and the whole text is quoted when the name after it is
/// not bare (choice); an empty text stays empty (choice).
fn sheet_text(text: &str) -> String {
    let name = match text.strip_prefix('[').and_then(|t| t.find(']')) {
        Some(close) => &text[close + 2..],
        None => text,
    };
    if text.is_empty() || (bare(name) && !text.starts_with('.')) {
        text.to_string()
    } else {
        format!("'{}'", text.replace('\'', "''"))
    }
}

/// Whether a sheet name is written bare: the rule of emend's reference
/// repairer (`refs/repair.rs`), written again here over emend's public
/// lexer, the core not touched, and with `.` taken, which the repairer
/// quotes (`specs/0071` ruling K 9). All of these hold: every character is
/// `_`, `.` or alphanumeric and the first is not numeric; it is not one to three
/// ASCII letters followed only by ASCII digits; it is not an R1C1 form;
/// it is not `TRUE` or `FALSE`, ASCII case ignored; and the lexer reads
/// `<name>!A1`, each `.` as `_`, as one reference whose unquoted qualifier
/// is the whole name, one sheet of no other workbook.
fn bare(name: &str) -> bool {
    use emend::refs::{Kind, Qualifier, Sheets, Span, spans};
    let Some(first) = name.chars().next() else {
        return false;
    };
    let bytes = name.as_bytes();
    let letters = bytes.iter().take_while(|b| b.is_ascii_alphabetic()).count();
    let reads_as_a1 = (1..=3).contains(&letters)
        && bytes.len() > letters
        && bytes[letters..].iter().all(u8::is_ascii_digit);
    let digits = |from: usize| {
        from + bytes[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let reads_as_r1c1 = match bytes.first().map(u8::to_ascii_uppercase) {
        Some(b'R') => {
            let i = digits(1);
            let end = if bytes.get(i).map(u8::to_ascii_uppercase) == Some(b'C') {
                digits(i + 1)
            } else {
                i
            };
            end == bytes.len()
        }
        Some(b'C') => digits(1) == bytes.len(),
        _ => false,
    };
    if first.is_numeric()
        || !name
            .chars()
            .all(|c| matches!(c, '_' | '.') || c.is_alphanumeric())
        || reads_as_a1
        || reads_as_r1c1
        || name.eq_ignore_ascii_case("TRUE")
        || name.eq_ignore_ascii_case("FALSE")
    {
        return false;
    }
    // The lexer reads no name that begins with a full stop; which names
    // it reads is asked without them (specs/0071 ruling K 9).
    let probe = format!("{}!A1", name.replace('.', "_"));
    let Ok(found) = spans(&probe) else {
        return false;
    };
    matches!(
        found.as_slice(),
        [Span {
            range,
            qualifier: Some(Qualifier {
                range: written,
                quoted: false,
                workbook: None,
                sheets: Sheets::One,
                ..
            }),
            kind: Kind::Reference(_),
            ..
        }] if *range == (0..probe.len()) && *written == (0..name.len())
    )
}

/// `HYPERLINK(link, friendly_name)`: the friendly name's value, or the
/// link's when it is alone; an empty friendly name gives 0 (choice). No
/// link is followed.
fn hyperlink<C: Cells + ?Sized>(args: Vec<Item>, cells: &mut C) -> Result<Value, Refusal> {
    let mut values = Vec::with_capacity(2);
    for item in args {
        values.push(scalar(item, cells)?);
    }
    if let Some(e) = values.iter().find_map(|v| match v {
        Value::Error(e) => Some(*e),
        _ => None,
    }) {
        return Ok(Value::Error(e));
    }
    Ok(match values.pop() {
        Some(Value::Empty) if !values.is_empty() => Value::Number(0.0),
        Some(v) => v,
        None => Value::Error(ErrorValue::Value),
    })
}

/// `ROW(reference)` or `COLUMN(reference)`.
fn row_or_column<C: Cells + ?Sized>(
    row: bool,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let pick = |(r, c): (u32, u32)| Value::Number(f64::from(if row { r } else { c }));
    Ok(match args.into_iter().next() {
        None | Some(Item::Missing) => match cells.own_cell() {
            Some(own) => pick(own),
            None => return Err(refuse(Class::Area, at)),
        },
        Some(Item::Area(area, _)) => area
            .top_left()
            .map_or(Value::Error(ErrorValue::Value), pick),
        Some(Item::Value(Value::Error(e))) => Value::Error(e),
        Some(Item::Value(_)) => Value::Error(ErrorValue::Value),
    })
}

/// `OFFSET(reference, rows, columns, height, width)`.
fn offset<C: Cells + ?Sized>(args: Vec<Item>, at: usize, cells: &mut C) -> Result<Item, Refusal> {
    let mut args = args.into_iter();
    let reference = args.next().unwrap_or(Item::Missing);
    let mut numbers = Vec::with_capacity(4);
    for _ in 0..4 {
        numbers.push(match args.next() {
            None | Some(Item::Missing) => None,
            Some(item) => Some(whole(item, at, cells)?),
        });
    }
    let error = |e| Ok(Item::Value(Value::Error(e)));
    let (area, from) = match reference {
        Item::Area(area, from) if !area.is_array() => (area, from),
        Item::Value(Value::Error(e)) => return error(e),
        _ => return error(ErrorValue::Value),
    };
    let mut read = [0.0; 4];
    let defaults = [0.0, 0.0, f64::from(area.rows()), f64::from(area.columns())];
    for (i, n) in numbers.into_iter().enumerate() {
        read[i] = match n {
            None => defaults[i],
            Some(Ok(n)) => n,
            Some(Err(e)) => return error(e),
        };
    }
    let [down, right, height, width] = read;
    // A move or a size past the sheet's own leaves it.
    let limit = f64::from(MAX_ROW.max(MAX_COLUMN)) * 2.0;
    if height == 0.0 || width == 0.0 || [down, right, height, width].iter().any(|n| n.abs() > limit)
    {
        return error(ErrorValue::Ref);
    }
    // Each is now a whole number within +-limit.
    let (down, right, height, width) = (down as i64, right as i64, height as i64, width as i64);
    let first_row = if height > 0 {
        down + 1
    } else {
        down + height + 2
    };
    let first_column = if width > 0 {
        right + 1
    } else {
        right + width + 2
    };
    Ok(
        match area.sub_area(
            first_row,
            first_column,
            height.unsigned_abs() as u32,
            width.unsigned_abs() as u32,
        ) {
            Some(sub) => Item::Area(sub, from),
            None => Item::Value(Value::Error(ErrorValue::Ref)),
        },
    )
}

#[cfg(test)]
mod tests;
