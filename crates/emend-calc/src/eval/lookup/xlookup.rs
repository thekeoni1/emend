//! `XLOOKUP` and `XMATCH` (`specs/0074-calc-newer-functions.md`, "Logic,
//! text, by criteria, lookup and information (P2)", and planning's ruling
//! H), stored as `_xlfn.XLOOKUP` and `_xlfn.XMATCH`.
//!
//! # As Microsoft's documentation states
//!
//! - `XLOOKUP(value, lookup, return, if_not_found, match_mode,
//!   search_mode)`: the cell of the return area at the place where `value`
//!   is found in the lookup area; where it is not, `if_not_found`, else
//!   `#N/A`. `XMATCH(value, lookup, match_mode, search_mode)`: that place,
//!   from 1, or `#N/A`.
//! - Match mode 0, the default, finds an equal value; -1 an equal one, else
//!   the next smaller; 1 an equal one, else the next larger; 2 a text by
//!   the wildcards `*`, `?` and `~`.
//! - Search mode 1, the default, searches from the first cell, -1 from the
//!   last; 2 and -2 are binary searches of a line in ascending and in
//!   descending order.
//! - A value omitted finds the first empty cell.
//!
//! # What is not computed
//!
//! Refused as [`Class::LookupNotComputed`] (rulings H 1 to H 3): a value
//! that is an area of more than one cell; a lookup area that is not one row
//! or one column; a return area whose rows and columns are not the lookup
//! area's; and, under a binary search mode, a line that is not sorted, since
//! Microsoft's page says its result is invalid. Sorted means: no error
//! cell; empty cells only after the last value; and each value and the next
//! in the mode's order, by the comparison operators, the kinds included.
//! The whole line in use is read for it.
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each goes to `specs/0074`'s reference run and to part 4's Excel check.
//!
//! - The result of `XLOOKUP` is a reference, so an empty cell found is 0 as
//!   the formula's value and the empty text in `&`, and two joined by the
//!   range operator give the area between them.
//! - Texts are equal with their case ignored; mode 0 reads no wildcard.
//!   Values of the looked-up value's kind alone are compared, so an error
//!   cell matches nothing. Mode 2 with a value that is no text is mode 0.
//! - Of several values equally near, the first in the search's direction.
//!   A binary search finds the last of several equal values, as `MATCH`'s
//!   does, whose search it is.
//! - An empty cell as the value is a value omitted. The cells past those in
//!   use are empty cells.
//! - A mode is truncated toward 0. One not listed is `#VALUE!`, as is match
//!   mode 2 with a binary search. An optional argument written empty is one
//!   not given.
//! - `if_not_found` is evaluated whether or not it is needed (ruling H 6);
//!   an error in it is the result only when nothing is found. The first
//!   error in any other argument is the result, before any refusal of this
//!   module but that of the value's own shape.

use std::cmp::Ordering;

use super::{Line, Mode, as_area, line_of, order, search, whole};
use crate::eval::area::Area;
use crate::eval::criteria::{Piece, pattern, wildcard};
use crate::eval::{Cells, Class, Item, Refusal, refuse, refuse_cell, scalar};
use crate::value::{ErrorValue, Value, compare};

/// Which value matches, as the match mode says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Match {
    Exact,
    /// An equal value, else the next smaller.
    Smaller,
    /// An equal value, else the next larger.
    Larger,
    Wildcard,
}

/// How the line is searched, as the search mode says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    FirstToLast,
    LastToFirst,
    /// Binary; whether the line is in ascending order.
    Binary(bool),
}

/// `XLOOKUP(value, lookup, return, if_not_found, match_mode, search_mode)`.
pub(super) fn xlookup<C: Cells + ?Sized>(
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Item, Refusal> {
    let mut args = args.into_iter();
    let value = args.next().unwrap_or(Item::Missing);
    let lookup = args.next().unwrap_or(Item::Missing);
    let returned = args.next().unwrap_or(Item::Missing);
    let otherwise = args.next();
    let modes = (args.next(), args.next());
    let found = place(value, lookup, Some(returned), modes, at, cells)?;
    Ok(match found {
        Err(e) => Item::Value(Value::Error(e)),
        Ok((None, _)) => match otherwise {
            None | Some(Item::Missing) => Item::Value(Value::Error(ErrorValue::NA)),
            Some(item) => item,
        },
        Ok((Some(i), Some((area, from)))) => {
            let (row, column) = if area.columns() == 1 { (i, 1) } else { (1, i) };
            if area.is_array() {
                Item::Value(
                    area.value(row, column, cells)
                        .map_err(|_| refuse_cell(from))?,
                )
            } else {
                area.sub_area(i64::from(row), i64::from(column), 1, 1)
                    .map_or(Item::Value(Value::Error(ErrorValue::Ref)), |cell| {
                        Item::Area(cell, from)
                    })
            }
        }
        // Not reached: the return area was given.
        Ok((Some(_), None)) => Item::Value(Value::Error(ErrorValue::Value)),
    })
}

/// `XMATCH(value, lookup, match_mode, search_mode)`.
pub(super) fn xmatch<C: Cells + ?Sized>(
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let mut args = args.into_iter();
    let value = args.next().unwrap_or(Item::Missing);
    let lookup = args.next().unwrap_or(Item::Missing);
    let modes = (args.next(), args.next());
    Ok(match place(value, lookup, None, modes, at, cells)? {
        Err(e) => Value::Error(e),
        Ok((None, _)) => Value::Error(ErrorValue::NA),
        Ok((Some(i), _)) => Value::Number(f64::from(i)),
    })
}

/// A mode's number, truncated; `default` for one not given or written empty.
fn mode<C: Cells + ?Sized>(
    item: Option<Item>,
    default: f64,
    at: usize,
    cells: &mut C,
) -> Result<Result<f64, ErrorValue>, Refusal> {
    match item {
        None | Some(Item::Missing) => Ok(Ok(default)),
        Some(item) => whole(item, at, cells),
    }
}

/// The place found, from 1, and the return area with the byte offset it
/// came from; or the error that is the result.
type Placed = Result<(Option<u32>, Option<(Area, usize)>), ErrorValue>;

/// The arguments the two functions share, read and checked, and the search.
fn place<C: Cells + ?Sized>(
    value: Item,
    lookup: Item,
    returned: Option<Item>,
    modes: (Option<Item>, Option<Item>),
    at: usize,
    cells: &mut C,
) -> Result<Placed, Refusal> {
    let not_computed = || refuse(Class::LookupNotComputed, at);
    if let Item::Area(area, _) = &value
        && (area.rows() > 1 || area.columns() > 1)
    {
        return Err(not_computed());
    }
    let sought = scalar(value, cells)?;
    let match_mode = mode(modes.0, 0.0, at, cells)?;
    let search_mode = mode(modes.1, 1.0, at, cells)?;
    if let Value::Error(e) = sought {
        return Ok(Err(e));
    }
    let (area, from) = match as_area(lookup, at) {
        Ok(a) => a,
        Err(e) => return Ok(Err(e)),
    };
    let returned = match returned.map(|item| as_area(item, at)) {
        None => None,
        Some(Ok(a)) => Some(a),
        Some(Err(e)) => return Ok(Err(e)),
    };
    let (match_mode, search_mode) = match (match_mode, search_mode) {
        (Err(e), _) | (_, Err(e)) => return Ok(Err(e)),
        (Ok(m), Ok(s)) => (m, s),
    };
    // Each is whole, so the comparisons are exact.
    let how = match match_mode {
        0.0 => Match::Exact,
        -1.0 => Match::Smaller,
        1.0 => Match::Larger,
        2.0 => Match::Wildcard,
        _ => return Ok(Err(ErrorValue::Value)),
    };
    let way = match search_mode {
        1.0 => Way::FirstToLast,
        -1.0 => Way::LastToFirst,
        2.0 => Way::Binary(true),
        -2.0 => Way::Binary(false),
        _ => return Ok(Err(ErrorValue::Value)),
    };
    if how == Match::Wildcard && matches!(way, Way::Binary(_)) {
        return Ok(Err(ErrorValue::Value));
    }
    let shape = (area.rows(), area.columns());
    if (shape.0 > 1 && shape.1 > 1)
        || returned
            .as_ref()
            .is_some_and(|(r, _)| (r.rows(), r.columns()) != shape)
    {
        return Err(not_computed());
    }
    let line = line_of(&area, from, shape.1 == 1, cells)?;
    if let Way::Binary(ascending) = way
        && !sorted(&line, ascending, cells)?
    {
        return Err(not_computed());
    }
    let found = if sought == Value::Empty {
        first_empty(&line, shape.0.max(shape.1), way, cells)?
    } else if let Way::Binary(ascending) = way {
        binary(&sought, &line, how, ascending, cells)?
    } else {
        linear(&sought, &line, how, way, cells)?
    };
    Ok(Ok((found, returned)))
}

/// Whether a line is sorted, as ruling H 3 defines it: no error cell, empty
/// cells only after the last value, and no value after one it should come
/// before, by the comparison operators.
fn sorted<C: Cells + ?Sized>(
    line: &Line<'_>,
    ascending: bool,
    cells: &mut C,
) -> Result<bool, Refusal> {
    let wrong = if ascending {
        Ordering::Greater
    } else {
        Ordering::Less
    };
    let mut before: Option<Value> = None;
    let mut ended = false;
    for i in 1..=line.length {
        let v = line.get(i, cells)?;
        if v == Value::Empty {
            ended = true;
            continue;
        }
        if ended || matches!(v, Value::Error(_)) {
            return Ok(false);
        }
        if let Some(b) = &before
            && compare(b, &v) == Ok(wrong)
        {
            return Ok(false);
        }
        before = Some(v);
    }
    Ok(true)
}

/// The first empty cell in the search's direction, of a line whose area is
/// `whole` cells long: every cell past those in use is empty.
fn first_empty<C: Cells + ?Sized>(
    line: &Line<'_>,
    whole: u32,
    way: Way,
    cells: &mut C,
) -> Result<Option<u32>, Refusal> {
    let past = line.length < whole;
    if way == Way::LastToFirst {
        if past {
            return Ok(Some(whole));
        }
        for i in (1..=line.length).rev() {
            if line.get(i, cells)? == Value::Empty {
                return Ok(Some(i));
            }
        }
        return Ok(None);
    }
    for i in 1..=line.length {
        if line.get(i, cells)? == Value::Empty {
            return Ok(Some(i));
        }
    }
    Ok(past.then_some(line.length + 1))
}

/// The place found cell by cell.
fn linear<C: Cells + ?Sized>(
    sought: &Value,
    line: &Line<'_>,
    how: Match,
    way: Way,
    cells: &mut C,
) -> Result<Option<u32>, Refusal> {
    let pieces: Option<Vec<Piece>> = match sought {
        Value::Text(t) if how == Match::Wildcard => Some(pattern(t)),
        _ => None,
    };
    // The nearest value on the side asked for, and its place.
    let mut nearest: Option<(Value, u32)> = None;
    for step in 1..=line.length {
        let i = if way == Way::LastToFirst {
            line.length + 1 - step
        } else {
            step
        };
        let found = line.get(i, cells)?;
        if let Some(pieces) = &pieces {
            if matches!(&found, Value::Text(t) if wildcard(pieces, t)) {
                return Ok(Some(i));
            }
            continue;
        }
        // The order in which a value found is nearer than the one held.
        let nearer = match (order(&found, sought), how) {
            (Some(Ordering::Equal), _) => return Ok(Some(i)),
            (Some(Ordering::Less), Match::Smaller) => Ordering::Greater,
            (Some(Ordering::Greater), Match::Larger) => Ordering::Less,
            _ => continue,
        };
        if nearest
            .as_ref()
            .is_none_or(|(held, _)| order(&found, held) == Some(nearer))
        {
            nearest = Some((found, i));
        }
    }
    Ok(nearest.map(|(_, i)| i))
}

/// The place found in a sorted line by `MATCH`'s binary search.
fn binary<C: Cells + ?Sized>(
    sought: &Value,
    line: &Line<'_>,
    how: Match,
    ascending: bool,
    cells: &mut C,
) -> Result<Option<u32>, Refusal> {
    // The last value not past the one sought, in the line's order.
    let side = if ascending {
        Mode::AtMost
    } else {
        Mode::AtLeast
    };
    let kept = search(sought, line, side, cells)?;
    if let Some(i) = kept
        && order(&line.get(i, cells)?, sought) == Some(Ordering::Equal)
    {
        return Ok(kept);
    }
    match how {
        Match::Smaller if ascending => Ok(kept),
        Match::Larger if !ascending => Ok(kept),
        Match::Smaller | Match::Larger => {
            // The next value of the kind: the line is sorted, so it is the
            // nearest on the other side.
            for i in kept.unwrap_or(0) + 1..=line.length {
                if order(&line.get(i, cells)?, sought).is_some() {
                    return Ok(Some(i));
                }
            }
            Ok(None)
        }
        Match::Exact | Match::Wildcard => Ok(None),
    }
}

#[cfg(test)]
mod tests;
