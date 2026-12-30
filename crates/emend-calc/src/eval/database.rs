//! The twelve database functions: the five of
//! `specs/0070-calc-functions-fifth-set.md`, "Database (P2)", and planning's
//! ruling F, `DAVERAGE`, `DSUM`, `DCOUNT`, `DMAX` and `DMIN`; and the seven of
//! `specs/0076-calc-financial-database-and-limits.md`, "Database, information
//! and text (P3)", and its ruling N, `DCOUNTA`, `DGET`, `DPRODUCT`, `DSTDEV`,
//! `DSTDEVP`, `DVAR` and `DVARP`. Each takes a database, a field and a criteria
//! area.
//!
//! Marks: `[D]` Microsoft's documentation of `DSUM` and `DCOUNT` states the
//! rule (as planning read it, ruling F 4); `[S]` the spec does; `[C]` a
//! named choice, stated by a test, given a tagged case in P3 and decided
//! by part 4's Excel values.
//!
//! # The database and the field
//!
//! The database is an area whose first row holds the field names, each
//! row below it a record `[D]`. The records end at the last row in use of
//! the database's sheet ([`super::area`]), whatever column holds it: Excel
//! counted 237 records for whole columns and for 1000 rows alike, on a
//! sheet whose last row in use is 241 (`specs/0071` ruling K 13, dcount-9
//! and dcount-10). A row is in use when the sheet holds a cell in it, one
//! with a style alone included (ruling L 9), which Excel has not been
//! asked; what Excel counts for a row with no cell is unread. When the
//! caller does not give the rows in use, the records run to the area's
//! end, a stated limit.
//!
//! The field is a name or a position `[D]`:
//!
//! - a number is a column from 1, a fraction truncated toward 0 `[C]`; a
//!   column below 1 or past the database's is `#VALUE!` `[S]`;
//! - a text is a name, matched with a header case ignored, with no
//!   wildcard `[S]`; a text that reads as a number is still a name `[C]`;
//!   the empty text and a name found in no header are `#VALUE!` `[S]`;
//! - a logical is its number, so `TRUE` is the first column, as Excel gave
//!   for one written and one in a cell (`specs/0071` rulings K 12 and O 7,
//!   dsum-9 and dsum-14), and `FALSE` is `#VALUE!`, as Excel gave for one
//!   written (dsum-13); `FALSE` in a cell has not been asked. One a
//!   function gives is read alike, which is unread; an error is the
//!   result;
//! - written empty, left out, or a reference to an empty cell: `DCOUNT` and
//!   `DCOUNTA` count the records that pass `[D]`, and the others are
//!   `#VALUE!` `[C]`.
//!
//! A header cell that is a text is matched as written; a number by its
//! text as `&` writes it, a logical by `TRUE` or `FALSE` `[C]`. An empty
//! header and an error match no name, and of two equal headers the first
//! from the left is the field `[C]`.
//!
//! # The criteria
//!
//! A row of headers over one row or more of conditions `[D]`: a
//! condition's cells in one row all hold, and the rows are alternatives
//! `[S]`. Each criteria header is matched to a field as the field's name
//! is; a field named twice gives two conditions that both hold.
//!
//! - A condition cell is read as `SUMIF` reads a criterion `[S]`
//!   ([`super::criteria`]), but for two named choices `[C]` (ruling F 4):
//!   a text written with no operator, read as a text, matches a text that
//!   begins with it; a text written `=text` matches equal texts alone.
//! - An empty condition cell, or one holding the empty text, holds for
//!   every record `[S]`, `[C]` for the empty text; a condition row with no
//!   condition takes every record `[D]`, and so does a criteria area that
//!   runs past its rows in use, whose rows past them are empty.
//! - A criteria area of the header row alone, one cell included, is
//!   `#VALUE!` `[C]` (ruling F 5): Microsoft's page asks for a cell below
//!   the label.
//! - A header that is no field name, or is empty, with a condition under
//!   it, is the computed criterion of Excel. It is not read: the call is
//!   refused as [`Class::ComputedCriterion`] (ruling F 3). With no
//!   condition under it the column takes no part `[C]`.
//! - A row with no condition takes every record wherever it stands
//!   (ruling H 2) `[C]`. Every row in use is read; a refusal met in a row
//!   (a computed criterion, a date text not read, today not given) is
//!   kept, and raised only when no row is without a condition: the first
//!   by row, then by column. So no order of the rows changes the answer.
//!   An area past its rows in use takes every record before a row is
//!   read.
//!
//! # The records taken
//!
//! In each record that passes, the field's cell: a number is taken; a
//! text, a logical and an empty cell are skipped `[S]`; an error is the
//! result of `DSUM`, `DAVERAGE`, `DMAX` and `DMIN` `[S]`, the first by
//! record, and skipped by `DCOUNT`, as `COUNT` skips it `[C]` (ruling F 6).
//! A record that does not pass is not read past its conditions. With no
//! number taken, `DAVERAGE` is `#DIV/0!` `[S]` and `DSUM`, `DCOUNT`, `DMAX`
//! and `DMIN` are 0 `[C]` for the last two, as `MAX` and `MIN`.
//!
//! Of the seven of `specs/0076`:
//!
//! - `DCOUNTA` counts the cells that are not empty `[D]`: as `COUNTA`, one
//!   holding the empty text or an error counts `[C]`.
//! - `DGET` is the cell of the one record that passes, as it is, an error and a
//!   text too. No record is `#VALUE!` and more than one `#NUM!`, whatever
//!   their cells hold `[D]`; an empty cell is `#VALUE!` `[C]` (ruling N 4).
//!   It counts records, so they end where `DCOUNT`'s with no field do.
//! - `DPRODUCT`, `DSTDEV`, `DSTDEVP`, `DVAR` and `DVARP` take their numbers as
//!   `DSUM` does and give what `PRODUCT`, `STDEV`, `STDEVP`, `VAR` and `VARP`
//!   give of them ([`super::aggregate`]): of no number `DPRODUCT` is 0 and the
//!   other four `#DIV/0!`, as `DSTDEV` and `DVAR` are of one `[C]`. Where a
//!   step on the way leaves the doubles they give what those five do: `DPRODUCT`
//!   of 1E200, 1E200 and 1E-300 is `#NUM!`, though 1E100 is a double, and
//!   `DSTDEV` and `DSTDEVP` of numbers whose squares fall under the doubles
//!   are 0 (ruling O 3).
//!
//! The database and the criteria are array places (`specs/0063` ruling I):
//! an expression that holds a reference is refused as
//! [`Class::ArrayArgument`]. A written value there is `#VALUE!`, an error
//! the result `[C]`. Each area is read over its cells in use, so no
//! argument makes a call walk or allocate by its size.

use super::aggregate::{Kind, Tally};
use super::criteria::{Criterion, database_condition};
use super::functions::Function;
use super::{Cells, Class, Item, Refusal, extent_of, refuse, refuse_cell, scalar};
use crate::eval::area::Area;
use crate::value::{ErrorValue, Value};

/// A database function applied to its three arguments; `at` is the offset
/// of the function's name.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    mut args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let criteria = args.pop().unwrap_or(Item::Missing);
    let field = args.pop().unwrap_or(Item::Missing);
    let database = args.pop().unwrap_or(Item::Missing);
    let (database, database_at) = match area_of(database) {
        Ok(a) => a,
        Err(e) => return Ok(Value::Error(e)),
    };
    let (rows_used, columns_used) = extent_of(&database, database_at, cells)?;
    let columns_used = columns_used.min(database.columns());
    // The field's column, or none for the records of DCOUNT and DCOUNTA.
    let column = match field {
        Item::Missing => None,
        item => match scalar(item, cells)? {
            Value::Empty => None,
            Value::Number(n) => {
                let n = n.trunc();
                if n < 1.0 || n > f64::from(database.columns()) {
                    return Ok(Value::Error(ErrorValue::Value));
                }
                Some(n as u32)
            }
            Value::Text(name) => match find(&database, database_at, columns_used, &name, cells)? {
                Some(c) => Some(c),
                None => return Ok(Value::Error(ErrorValue::Value)),
            },
            // A logical is its number (specs/0071 rulings K 12 and O 7).
            Value::Boolean(true) => Some(1),
            Value::Boolean(false) => return Ok(Value::Error(ErrorValue::Value)),
            Value::Error(e) => return Ok(Value::Error(e)),
        },
    };
    if column.is_none() && !matches!(f, Function::DCount | Function::DCountA) {
        return Ok(Value::Error(ErrorValue::Value));
    }
    let (criteria, criteria_at) = match area_of(criteria) {
        Ok(a) => a,
        Err(e) => return Ok(Value::Error(e)),
    };
    // The header row alone (ruling F 5).
    if criteria.rows() < 2 {
        return Ok(Value::Error(ErrorValue::Value));
    }
    let conditions = conditions(
        &criteria,
        criteria_at,
        &database,
        database_at,
        columns_used,
        at,
        cells,
    )?;
    let epoch = cells.date_system();
    let today = cells.today();
    let passes = |row: u32, cells: &mut C| -> Result<bool, Refusal> {
        let Conditions::Rows(rows) = &conditions else {
            return Ok(true);
        };
        for conditions in rows {
            let mut all = true;
            for (c, criterion) in conditions {
                let v = database
                    .value(row, *c, cells)
                    .map_err(|_| refuse_cell(database_at))?;
                if !criterion
                    .matches(&v, epoch, today)
                    .map_err(|class| refuse(class, at))?
                {
                    all = false;
                    break;
                }
            }
            if all {
                return Ok(true);
            }
        }
        Ok(false)
    };
    // The records end at the sheet's last row in use (specs/0071 ruling
    // K 13). Right of its last column in use they are empty records, which
    // only DCOUNT and DCOUNTA with no field, and DGET, can count.
    let last = match column {
        _ if f == Function::DGet => database.rows_in_use(cells).unwrap_or(rows_used),
        None => database.rows_in_use(cells).unwrap_or(rows_used),
        Some(_) => rows_used.min(database.rows()),
    };
    let (mut count, mut total, mut numbers) = (0u64, 0.0, 0u64);
    let (mut max, mut min) = (f64::NEG_INFINITY, f64::INFINITY);
    let mut tally = match f {
        Function::DProduct => Some(Tally::new(Kind::Product)),
        Function::DStdev => Some(Tally::new(Kind::Stdev)),
        Function::DStdevP => Some(Tally::new(Kind::StdevP)),
        Function::DVar => Some(Tally::new(Kind::Var)),
        Function::DVarP => Some(Tally::new(Kind::VarP)),
        _ => None,
    };
    // DGET's one record.
    let mut one = None;
    for row in 2..=last {
        if !passes(row, cells)? {
            continue;
        }
        let Some(c) = column else {
            count += 1;
            continue;
        };
        if f == Function::DGet {
            if one.replace(row).is_some() {
                return Ok(Value::Error(ErrorValue::Num));
            }
            continue;
        }
        match database
            .value(row, c, cells)
            .map_err(|_| refuse_cell(database_at))?
        {
            v if f == Function::DCountA => count += u64::from(v != Value::Empty),
            Value::Number(n) => {
                if let Some(tally) = &mut tally {
                    tally.take(n);
                }
                numbers += 1;
                total += n;
                max = max.max(n);
                min = min.min(n);
            }
            Value::Error(e) if f != Function::DCount => return Ok(Value::Error(e)),
            _ => {}
        }
    }
    if let Some(tally) = tally {
        return Ok(match tally.result() {
            // No 0 with a sign, which a product can end as.
            Value::Number(n) => Value::Number(n + 0.0),
            other => other,
        });
    }
    Ok(match f {
        Function::DGet => match one.zip(column) {
            None => Value::Error(ErrorValue::Value),
            Some((row, c)) => match database
                .value(row, c, cells)
                .map_err(|_| refuse_cell(database_at))?
            {
                Value::Empty => Value::Error(ErrorValue::Value),
                v => v,
            },
        },
        Function::DCountA => Value::Number(count as f64),
        Function::DCount if column.is_none() => Value::Number(count as f64),
        Function::DCount => Value::Number(numbers as f64),
        Function::DAverage if numbers == 0 => Value::Error(ErrorValue::Div0),
        Function::DAverage => Value::number(total / numbers as f64),
        Function::DMax if numbers == 0 => Value::Number(0.0),
        Function::DMax => Value::number(max),
        Function::DMin if numbers == 0 => Value::Number(0.0),
        Function::DMin => Value::number(min),
        _ => Value::number(total),
    })
}

/// An array place's area, or the error a value there gives: its own
/// error, else `#VALUE!`.
fn area_of(item: Item) -> Result<(Area, usize), ErrorValue> {
    match item {
        Item::Area(a, at) => Ok((a, at)),
        Item::Value(Value::Error(e)) => Err(e),
        _ => Err(ErrorValue::Value),
    }
}

/// A header cell's name: a text as written, a number as `&` writes it, a
/// logical as `TRUE` or `FALSE`; none for an empty cell or an error.
fn header_name(v: &Value) -> Option<String> {
    match v {
        Value::Empty | Value::Error(_) => None,
        v => v.to_text().ok(),
    }
}

/// The column of the first header from the left whose name is `name`,
/// case ignored, over the header row's columns in use.
fn find<C: Cells + ?Sized>(
    database: &Area,
    database_at: usize,
    columns_used: u32,
    name: &str,
    cells: &mut C,
) -> Result<Option<u32>, Refusal> {
    if name.is_empty() {
        return Ok(None);
    }
    let name = name.to_lowercase();
    for c in 1..=columns_used {
        let v = database
            .value(1, c, cells)
            .map_err(|_| refuse_cell(database_at))?;
        if header_name(&v).is_some_and(|h| h.to_lowercase() == name) {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

/// The criteria as read: every record passes, or rows of (field column,
/// condition), one row of which must hold.
enum Conditions {
    All,
    Rows(Vec<Vec<(u32, Criterion)>>),
}

/// The criteria area read: its headers matched to fields, its conditions
/// parsed once, over its cells in use.
fn conditions<C: Cells + ?Sized>(
    criteria: &Area,
    criteria_at: usize,
    database: &Area,
    database_at: usize,
    columns_used: u32,
    at: usize,
    cells: &mut C,
) -> Result<Conditions, Refusal> {
    let (rows_used, criteria_columns) = extent_of(criteria, criteria_at, cells)?;
    let last = rows_used.min(criteria.rows());
    // A row past the rows in use is empty, so takes every record.
    if criteria.rows() > last.max(1) {
        return Ok(Conditions::All);
    }
    let criteria_columns = criteria_columns.min(criteria.columns());
    let epoch = cells.date_system();
    let today = cells.today();
    // Each criteria column's field, found when a condition needs it.
    let mut fields: Vec<Option<Option<u32>>> = vec![None; criteria_columns as usize];
    let mut rows = Vec::new();
    // The first refusal met, raised when no row takes every record
    // (ruling H 2).
    let mut refused = None;
    for row in 2..=last {
        let mut conditions = Vec::new();
        let mut row_refused = false;
        for c in 1..=criteria_columns {
            let v = criteria
                .value(row, c, cells)
                .map_err(|_| refuse_cell(criteria_at))?;
            if matches!(&v, Value::Empty) || matches!(&v, Value::Text(t) if t.is_empty()) {
                continue;
            }
            let slot = &mut fields[(c - 1) as usize];
            let field = match slot {
                Some(field) => *field,
                None => {
                    let header = criteria
                        .value(1, c, cells)
                        .map_err(|_| refuse_cell(criteria_at))?;
                    let field = match header_name(&header) {
                        Some(name) => find(database, database_at, columns_used, &name, cells)?,
                        None => None,
                    };
                    *slot = Some(field);
                    field
                }
            };
            // A computed criterion (ruling F 3), or a condition not read.
            let condition = match field {
                None => Err(refuse(Class::ComputedCriterion, criteria_at)),
                Some(field) => database_condition(&v, epoch, today)
                    .map(|condition| (field, condition))
                    .map_err(|class| refuse(class, at)),
            };
            match condition {
                Ok(condition) => conditions.push(condition),
                Err(refusal) => {
                    refused.get_or_insert(refusal);
                    row_refused = true;
                    break;
                }
            }
        }
        if row_refused {
            continue;
        }
        if conditions.is_empty() {
            return Ok(Conditions::All);
        }
        rows.push(conditions);
    }
    match refused {
        Some(refusal) => Err(refusal),
        None => Ok(Conditions::Rows(rows)),
    }
}

#[cfg(test)]
mod tests;
