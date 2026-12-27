//! `CONCAT` and `TEXTJOIN` (`specs/0074-calc-newer-functions.md`, "Logic,
//! text, by criteria, lookup and information (P2)", and planning's ruling
//! H), stored as `_xlfn.CONCAT` and `_xlfn.TEXTJOIN`.
//!
//! # As Microsoft's documentation states
//!
//! - `CONCAT(text1, ...)`: the texts of the arguments joined, an area's
//!   cells row by row.
//! - `TEXTJOIN(delimiter, ignore_empty, text1, ...)`: the same with the
//!   delimiter between the items; an area of delimiters is used in turn,
//!   row by row, and begins again at its end (the page's example 3). With
//!   `ignore_empty` TRUE an empty cell is no item.
//! - A result past 32767 UTF-16 units is `#VALUE!`.
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each goes to `specs/0074`'s reference run and to part 4's Excel check.
//!
//! - A value is the text `&` writes for it. An argument written empty is an
//!   empty item, as an empty cell is.
//! - An argument that is an expression over areas (`A1:A3&"x"`) is read as
//!   `SUM`'s is: the area inside gives one cell by implicit intersection
//!   (ruling H 5).
//! - The first error met in reading order is the result; the limit passed
//!   is one, so an error after it is not seen.
//! - `ignore_empty` TRUE skips the empty text too. It is read as a logical:
//!   written empty it is FALSE.
//! - A delimiter is spent only between two items that are joined. An error
//!   in a delimiter that is not reached is not seen.
//! - With `ignore_empty` FALSE every empty cell of an area is an item, those
//!   past the cells in use too: they are counted, not read one by one.

use super::area::Area;
use super::functions::{Function, logical};
use super::{Cells, Item, Refusal, extent_of, refuse_cell, scalar};
use crate::value::{ErrorValue, MAX_TEXT, Value};

/// The delimiters of one cycle that are not the empty text, each with its
/// place in the cycle, in order.
struct Delimiters {
    /// The delimiters in a cycle, the empty ones included; at least 1.
    cycle: u64,
    marks: Vec<(u64, Result<String, ErrorValue>)>,
}

/// The text joined so far.
struct Joined {
    text: String,
    units: usize,
    /// Whether an item was joined.
    any: bool,
    delimiters: Delimiters,
    /// The delimiters spent.
    spent: u64,
}

/// `text` put at the end of `to`, or `#VALUE!` past the limit.
fn append(to: &mut String, units: &mut usize, text: &str) -> Result<(), ErrorValue> {
    *units += text.encode_utf16().count();
    if *units > MAX_TEXT {
        return Err(ErrorValue::Value);
    }
    to.push_str(text);
    Ok(())
}

impl Joined {
    fn new(delimiters: Delimiters) -> Joined {
        Joined {
            text: String::new(),
            units: 0,
            any: false,
            delimiters,
            spent: 0,
        }
    }

    /// Spends the next `n` delimiters. Only those that are not empty are
    /// visited, and each adds a unit at least, so the limit ends the walk.
    fn spend(&mut self, n: u64) -> Result<(), ErrorValue> {
        let Delimiters { cycle, marks } = &self.delimiters;
        let end = self.spent + n;
        while let Some(first) = marks.first() {
            let place = self.spent % cycle;
            let next = marks.partition_point(|(at, _)| *at < place);
            let (to, text) = match marks.get(next) {
                Some((at, text)) => (at - place, text),
                None => (cycle - place + first.0, &first.1),
            };
            if self.spent + to >= end {
                break;
            }
            self.spent += to + 1;
            append(
                &mut self.text,
                &mut self.units,
                text.as_ref().map_err(|e| *e)?,
            )?;
        }
        self.spent = end;
        Ok(())
    }

    /// Joins one item.
    fn item(&mut self, text: &str) -> Result<(), ErrorValue> {
        if self.any {
            self.spend(1)?;
        }
        self.any = true;
        append(&mut self.text, &mut self.units, text)
    }

    /// Joins `n` empty items.
    fn empties(&mut self, n: u64) -> Result<(), ErrorValue> {
        let between = if self.any { n } else { n.saturating_sub(1) };
        self.any |= n > 0;
        self.spend(between)
    }

    /// Joins a value; an empty one is no item when `ignoring`.
    fn value(&mut self, v: &Value, ignoring: bool) -> Result<(), ErrorValue> {
        let text = v.to_text()?;
        if ignoring && text.is_empty() {
            return Ok(());
        }
        self.item(&text)
    }
}

/// `CONCAT` or `TEXTJOIN` applied to its arguments.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let mut args = args.into_iter();
    let (delimiters, ignoring) = if f == Function::TextJoin {
        let delimiters = delimiters(args.next().unwrap_or(Item::Missing), cells)?;
        let ignoring = scalar(args.next().unwrap_or(Item::Missing), cells)?;
        match (delimiters, logical(&ignoring)) {
            (Err(e), _) | (_, Err(e)) => return Ok(Value::Error(e)),
            (Ok(d), Ok(b)) => (d, b),
        }
    } else {
        let none = Delimiters {
            cycle: 1,
            marks: Vec::new(),
        };
        (none, true)
    };
    let mut joined = Joined::new(delimiters);
    for arg in args {
        let done = match arg {
            Item::Missing => joined.value(&Value::Empty, ignoring),
            Item::Value(v) => joined.value(&v, ignoring),
            Item::Area(area, from) => area_joined(&mut joined, &area, from, ignoring, cells)?,
        };
        if let Err(e) = done {
            return Ok(Value::Error(e));
        }
    }
    Ok(Value::Text(joined.text))
}

/// Joins an area's cells, row by row.
fn area_joined<C: Cells + ?Sized>(
    joined: &mut Joined,
    area: &Area,
    from: usize,
    ignoring: bool,
    cells: &mut C,
) -> Result<Result<(), ErrorValue>, Refusal> {
    let (rows, columns) = extent_of(area, from, cells)?;
    // The empty cells past those in use: at each row's end, and below.
    let beside = u64::from(area.columns() - columns);
    let below = u64::from(area.rows() - rows) * u64::from(area.columns());
    for row in 1..=rows {
        for column in 1..=columns {
            let v = area
                .value(row, column, cells)
                .map_err(|_| refuse_cell(from))?;
            if let Err(e) = joined.value(&v, ignoring) {
                return Ok(Err(e));
            }
        }
        if !ignoring && let Err(e) = joined.empties(beside) {
            return Ok(Err(e));
        }
    }
    Ok(if ignoring {
        Ok(())
    } else {
        joined.empties(below)
    })
}

/// The delimiters an argument gives: one value's text, or an area's in
/// turn; the error of one written as a value.
fn delimiters<C: Cells + ?Sized>(
    item: Item,
    cells: &mut C,
) -> Result<Result<Delimiters, ErrorValue>, Refusal> {
    let mut marks = Vec::new();
    let mut mark = |place: u64, v: &Value| match v.to_text() {
        Ok(text) if text.is_empty() => {}
        other => marks.push((place, other)),
    };
    let cycle = match item {
        Item::Missing => 1,
        Item::Value(Value::Error(e)) => return Ok(Err(e)),
        Item::Value(v) => {
            mark(0, &v);
            1
        }
        Item::Area(area, from) => {
            let (rows, columns) = extent_of(&area, from, cells)?;
            let across = u64::from(area.columns());
            for row in 1..=rows {
                for column in 1..=columns {
                    let v = area
                        .value(row, column, cells)
                        .map_err(|_| refuse_cell(from))?;
                    mark(u64::from(row - 1) * across + u64::from(column - 1), &v);
                }
            }
            u64::from(area.rows()) * across
        }
    };
    Ok(Ok(Delimiters { cycle, marks }))
}

#[cfg(test)]
mod tests;
