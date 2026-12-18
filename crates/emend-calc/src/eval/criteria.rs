//! The five functions by criteria (`specs/0063-calc-functions-first-set.md`,
//! "Aggregates (P3)", and planning's ruling H): `SUMIF`, `SUMIFS`,
//! `COUNTIF`, `COUNTIFS` and `AVERAGEIF`; and `AVERAGEIFS`
//! (`specs/0068-calc-functions-third-set.md`, "Logic, information,
//! counting and statistics (P1)", and planning's ruling A 2), which reads
//! its criteria as `SUMIFS` does, its average area in the place of
//! `SUMIFS`'s sum area, and gives the mean of the numbers it would sum,
//! `#DIV/0!` when there is none. Microsoft's documentation of `AVERAGEIFS`
//! says an empty cell in a criteria area is treated as 0; the reader here
//! has no rule of its own for it, as ruling A 2 gives, and P3 and part 4
//! hold a case for it.
//!
//! Each reads its criteria areas and its sum area side by side, cell by
//! cell over the cells in use ([`super::area`]), and keeps no copy.
//!
//! # A criterion
//!
//! As Microsoft's documentation of `COUNTIF` and `SUMIF` states:
//!
//! - A number matches a cell equal to it; a text may begin with `=`, `<>`,
//!   `<`, `<=`, `>` or `>=` before what it is compared with.
//! - A text compared for equality may hold the wildcards `*` (any run of
//!   characters), `?` (one character) and `~` (the next character as
//!   written); case is ignored.
//! - The empty text `""` matches an empty cell; `=` alone matches an empty
//!   cell; `<>` alone matches a cell that is not empty.
//! - A criterion that is a reference to an empty cell is the number 0 (the
//!   documentation of `COUNTIFS`).
//! - `SUMIF` and `AVERAGEIF` with a sum area of another shape take its top
//!   left cell and the criteria area's shape (the documentation of
//!   `SUMIF`); `SUMIFS`, `AVERAGEIFS` and `COUNTIFS` with areas of unequal
//!   shape are `#VALUE!` (the documentation of `SUMIFS`).
//! - `AVERAGEIF` with no number to average is `#DIV/0!`.
//!
//! In a sum area only numbers are summed, as `SUM` takes an area's; an
//! error in a cell that is summed is the result.
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each is a rule chosen here and named in the P3 stop report.
//!
//! - A criterion's text after its operator is read: as a number when it
//!   reads as one ([`crate::value::text_to_number`]: no dates, no
//!   thousands separators); else as a date ([`super::dates::text_to_date`]
//!   in the caller's date system), a serial being a number criterion as a
//!   number text is and a text Excel may read as a date that the reader
//!   does not being refused as [`super::Class::DateTextNotRead`] at the
//!   function's name (planning's ruling L 3), and a day and a month name
//!   with no today given as [`super::Class::TodayNotGiven`] there
//!   (`specs/0065` ruling F 2); as a boolean when it is
//!   `TRUE` or `FALSE` in any case; as an error when it is one of the
//!   error values; else as a text.
//! - A number criterion compared by `=` matches a number cell equal to it
//!   and a text cell that reads as that number, or, reading as no number,
//!   as a date whose serial it is: Excel counted the text `15 Jan 2020`
//!   for `"2020-01-15"`, `"15 Jan 2020"` and `"43845"` (`specs/0066`
//!   ruling J 8, round 2's F14t045, F14t046, F14t050). A text cell the
//!   date reader does not read but Excel may read as a date is refused as
//!   [`super::Class::DateTextNotRead`] at the function's name. `<>`
//!   matches a number cell not equal to it and every other cell, a text
//!   that reads as the number included: Excel's `"<>2"` counted the text
//!   `2` (ruling J 7, round 2's F14t013, F14t042), though `=` takes it.
//!   `<`, `<=`, `>` and `>=` match number cells alone: a text that reads
//!   as 5 is not counted by `">0"` (planning's ruling I 2). Numbers are
//!   compared exactly, as doubles. A boolean or an empty cell is matched
//!   only by `<>`. These rules were read for `COUNTIF`; the other four
//!   functions share them and are unread.
//! - So for each other kind of criterion: `<>` matches every cell its `=`
//!   does not, empty cells included; `<`, `<=`, `>`, `>=` match only cells of
//!   the criterion's kind (numbers, texts, booleans with `FALSE` below
//!   `TRUE`), texts compared as `=` compares them, case ignored, with no
//!   wildcard.
//! - An error criterion (written, or a cell holding one) matches that
//!   error; an error cell is matched by no other criterion but a `<>` one,
//!   which matches every cell its `=` does not (planning's ruling K 1).
//! - `*` matches every text, the empty text included; a text that reads as
//!   a number is still a text to a text criterion.
//! - `""` matches an empty cell and a cell holding the empty text; `=`
//!   alone matches an empty cell only; `<>` alone matches every cell that
//!   is not empty, one holding the empty text included.
//! - A criterion that is an area gives one cell by implicit intersection;
//!   a missing criterion is the number 0, as an empty cell's.
//! - A criteria area or sum area that is not an area (a value or a missing
//!   argument) is `#VALUE!`. A `SUMIF` or `AVERAGEIF` sum area whose top
//!   left and the criteria area's shape would leave the sheet is cut at
//!   the sheet's edge, and the cells past it sum nothing: Excel gave 0 for
//!   `SUMIF(A1:A2,">0",B1048576)` (ruling J 7, round 2's R28b). A number
//!   in the part inside the sheet, `AVERAGEIF` so, and the edge past the
//!   last column are unread.
//! - The first error in a summed cell, in reading order, is the result.
//! - Cells past those in use are empty. `COUNTIF` and `COUNTIFS` count
//!   them when every criterion matches an empty cell, so
//!   `COUNTIF(A:A,"=")` is 1048576 less the cells of `A` not empty; `SUMIF`,
//!   `SUMIFS` and `AVERAGEIF` sum nothing there (planning's ruling K 1).

use std::cmp::Ordering;

use super::area::{Area, MAX_COLUMN, MAX_ROW};
use super::dates::{DateText, text_to_date};
use super::functions::Function;
use super::{Cells, Class, Epoch, Item, Refusal, extent_of, refuse, refuse_cell, scalar};
use crate::value::{ErrorValue, Value, compare, text_to_number};

/// A comparison a criterion makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
}

impl Op {
    fn holds(self, o: Ordering) -> bool {
        match self {
            Op::Equal => o == Ordering::Equal,
            Op::NotEqual => o != Ordering::Equal,
            Op::Less => o == Ordering::Less,
            Op::LessOrEqual => o != Ordering::Greater,
            Op::Greater => o == Ordering::Greater,
            Op::GreaterOrEqual => o != Ordering::Less,
        }
    }
}

/// One piece of a wildcard pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Piece {
    /// `*`: any run of characters.
    Any,
    /// `?`: one character.
    One,
    /// A character as written, lower-cased.
    Char(char),
}

/// What a criterion compares a cell with.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Criterion {
    Number(Op, f64),
    Boolean(Op, bool),
    Error(Op, ErrorValue),
    /// A text: for `=` and `<>` its pattern; for the others its text.
    Text(Op, Vec<Piece>, String),
    /// `""`: an empty cell or the empty text.
    Blank,
    /// `=` alone: an empty cell.
    Empty,
    /// `<>` alone: not an empty cell.
    NotEmpty,
}

impl Criterion {
    /// The criterion a value gives in the date system `epoch` with
    /// `today`; the refusal's class for a text the date reader does not
    /// read but Excel may read as a date, or one that needs today when none
    /// is given (planning's ruling F 2).
    pub(crate) fn from_value(
        v: &Value,
        epoch: Epoch,
        today: Option<f64>,
    ) -> Result<Criterion, Class> {
        Ok(match v {
            Value::Number(n) => Criterion::Number(Op::Equal, *n),
            Value::Empty => Criterion::Number(Op::Equal, 0.0),
            Value::Boolean(b) => Criterion::Boolean(Op::Equal, *b),
            Value::Error(e) => Criterion::Error(Op::Equal, *e),
            Value::Text(t) => return Criterion::from_text(t, epoch, today),
        })
    }

    fn from_text(t: &str, epoch: Epoch, today: Option<f64>) -> Result<Criterion, Class> {
        let ops = [
            ("<=", Op::LessOrEqual),
            (">=", Op::GreaterOrEqual),
            ("<>", Op::NotEqual),
            ("<", Op::Less),
            (">", Op::Greater),
            ("=", Op::Equal),
        ];
        let (op, rest, written) = ops
            .iter()
            .find_map(|(p, op)| t.strip_prefix(p).map(|rest| (*op, rest, true)))
            .unwrap_or((Op::Equal, t, false));
        if rest.is_empty() {
            return Ok(match (op, written) {
                (Op::Equal, false) => Criterion::Blank,
                (Op::Equal, true) => Criterion::Empty,
                (Op::NotEqual, _) => Criterion::NotEmpty,
                // `<` and the like alone compare with the empty text.
                _ => Criterion::Text(op, Vec::new(), String::new()),
            });
        }
        if let Some(n) = text_to_number(rest) {
            return Ok(Criterion::Number(op, n));
        }
        // Ruling L 3: a date is a number criterion; a text the reader does
        // not read but Excel may read as a date is refused.
        match text_to_date(rest, epoch, today) {
            DateText::Serial(n) => return Ok(Criterion::Number(op, n)),
            DateText::NotRead => return Err(Class::DateTextNotRead),
            DateText::TodayNotGiven => return Err(Class::TodayNotGiven),
            _ => {}
        }
        if rest.eq_ignore_ascii_case("TRUE") {
            return Ok(Criterion::Boolean(op, true));
        }
        if rest.eq_ignore_ascii_case("FALSE") {
            return Ok(Criterion::Boolean(op, false));
        }
        if let Some(e) = ErrorValue::from_text(rest) {
            return Ok(Criterion::Error(op, e));
        }
        Ok(Criterion::Text(op, pattern(rest), rest.to_string()))
    }

    /// Whether a cell's value matches, in the date system `epoch` with
    /// `today`; the refusal's class for a text cell `=` would read as a
    /// date that the date reader does not read (ruling J 8).
    pub(crate) fn matches(
        &self,
        v: &Value,
        epoch: Epoch,
        today: Option<f64>,
    ) -> Result<bool, Class> {
        Ok(match self {
            Criterion::Blank => {
                matches!(v, Value::Empty) || matches!(v, Value::Text(t) if t.is_empty())
            }
            Criterion::Empty => matches!(v, Value::Empty),
            Criterion::NotEmpty => !matches!(v, Value::Empty),
            Criterion::Number(op, n) => {
                let cell = match v {
                    Value::Number(x) => Some(*x),
                    Value::Text(t) if *op == Op::Equal => match text_to_number(t) {
                        Some(x) => Some(x),
                        None => match text_to_date(t, epoch, today) {
                            DateText::Serial(x) => Some(x),
                            DateText::NotRead => return Err(Class::DateTextNotRead),
                            DateText::TodayNotGiven => return Err(Class::TodayNotGiven),
                            DateText::NotADate => None,
                        },
                    },
                    _ => None,
                };
                match cell {
                    Some(x) => op.holds(cmp_f64(x, *n)),
                    None => *op == Op::NotEqual,
                }
            }
            Criterion::Boolean(op, b) => match v {
                Value::Boolean(x) => op.holds(x.cmp(b)),
                _ => *op == Op::NotEqual,
            },
            Criterion::Error(op, e) => match (v, op) {
                (Value::Error(x), Op::Equal) => x == e,
                (Value::Error(x), Op::NotEqual) => x != e,
                (_, Op::NotEqual) => true,
                _ => false,
            },
            Criterion::Text(op, pieces, text) => match (v, op) {
                (Value::Text(t), Op::Equal) => wildcard(pieces, t),
                (Value::Text(t), Op::NotEqual) => !wildcard(pieces, t),
                (_, Op::NotEqual) => true,
                (Value::Text(t), _) => compare(&Value::Text(t.clone()), &Value::Text(text.clone()))
                    .is_ok_and(|o| op.holds(o)),
                _ => false,
            },
        })
    }
}

/// A database function's condition cell (`specs/0070` ruling F 4): read as
/// [`Criterion::from_value`] reads a criterion, but a text written with no
/// operator that is read as a text matches a text that begins with it
/// (its pattern followed by `*`), a named choice. A text written with `=`
/// is the criterion's own: equal texts alone, wildcards kept.
pub(crate) fn database_condition(
    v: &Value,
    epoch: Epoch,
    today: Option<f64>,
) -> Result<Criterion, Class> {
    let criterion = Criterion::from_value(v, epoch, today)?;
    Ok(match (v, criterion) {
        (Value::Text(t), Criterion::Text(Op::Equal, mut pieces, text))
            if !t.starts_with(['=', '<', '>']) =>
        {
            pieces.push(Piece::Any);
            Criterion::Text(Op::Equal, pieces, text)
        }
        (_, criterion) => criterion,
    })
}

/// Two numbers' order, exactly.
fn cmp_f64(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

/// A text's wildcard pattern, lower-cased by Unicode's full mapping.
pub(crate) fn pattern(text: &str) -> Vec<Piece> {
    pattern_by(text, Fold::Full)
}

/// How a pattern's characters are lower-cased.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fold {
    /// Unicode's full mapping: one character may become two (`MATCH` and
    /// the criteria).
    Full,
    /// One character for one: a character whose lower case is more than
    /// one character is kept as written ([`fold_one`]; `SEARCH`, so a
    /// position counts one per character, `specs/0069` ruling A 3).
    One,
}

/// A character's lower case when that is one character, else itself.
pub(crate) fn fold_one(c: char) -> char {
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(l), None) => l,
        _ => c,
    }
}

/// A text's wildcard pattern, lower-cased by `fold`.
pub(crate) fn pattern_by(text: &str, fold: Fold) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let push = |pieces: &mut Vec<Piece>, c: char| match fold {
        Fold::Full => pieces.extend(c.to_lowercase().map(Piece::Char)),
        Fold::One => pieces.push(Piece::Char(fold_one(c))),
    };
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '*' => pieces.push(Piece::Any),
            '?' => pieces.push(Piece::One),
            '~' => match chars.next() {
                Some(next) => push(&mut pieces, next),
                None => pieces.push(Piece::Char('~')),
            },
            _ => push(&mut pieces, c),
        }
    }
    pieces
}

/// Whether the pieces match a prefix of `chars` (already lower-cased as
/// the pieces were): the backtracking of [`wildcard`], ended as soon as
/// the pieces are spent. A `*` returned to is moved on one character at a
/// time, so the cost is at most the text's length times the pieces'.
pub(crate) fn wildcard_prefix(pieces: &[Piece], chars: &[char]) -> bool {
    let (mut p, mut t) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    loop {
        let Some(piece) = pieces.get(p) else {
            return true;
        };
        match piece {
            Piece::Any => {
                star = Some((p, t));
                p += 1;
            }
            Piece::One if t < chars.len() => {
                p += 1;
                t += 1;
            }
            Piece::Char(c) if t < chars.len() && *c == chars[t] => {
                p += 1;
                t += 1;
            }
            _ => match star {
                Some((sp, st)) if st < chars.len() => {
                    p = sp + 1;
                    t = st + 1;
                    star = Some((sp, st + 1));
                }
                _ => return false,
            },
        }
    }
}

/// Whether a text matches a pattern, case ignored; without recursion (the
/// last `*` is returned to when a later piece fails).
pub(crate) fn wildcard(pieces: &[Piece], text: &str) -> bool {
    let chars: Vec<char> = text.chars().flat_map(char::to_lowercase).collect();
    let (mut p, mut t) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    while t < chars.len() {
        match pieces.get(p) {
            Some(Piece::Any) => {
                star = Some((p, t));
                p += 1;
            }
            Some(Piece::One) => {
                p += 1;
                t += 1;
            }
            Some(Piece::Char(c)) if *c == chars[t] => {
                p += 1;
                t += 1;
            }
            _ => match star {
                Some((sp, st)) => {
                    p = sp + 1;
                    t = st + 1;
                    star = Some((sp, st + 1));
                }
                None => return false,
            },
        }
    }
    pieces[p.min(pieces.len())..]
        .iter()
        .all(|piece| *piece == Piece::Any)
}

/// A function by criteria applied to its arguments; `name_at` is the
/// offset of the function's name, where a criterion's date text not read is
/// refused.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: &[Item],
    name_at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let epoch = cells.date_system();
    // (criteria area and its token, criterion) pairs, and the sum area.
    let mut pairs: Vec<(&Area, usize, Criterion)> = Vec::new();
    let mut sum: Option<(Area, usize)> = None;
    let area = |item: Option<&Item>| match item {
        Some(Item::Area(a, at)) => Some((a.clone(), *at)),
        _ => None,
    };
    // Where each (criteria area, criterion) pair begins; the argument
    // counts were checked when the call was reached.
    let starts: Vec<usize> = match f {
        Function::SumIf | Function::AverageIf | Function::CountIf => vec![0],
        Function::SumIfs | Function::AverageIfs => (1..args.len()).step_by(2).collect(),
        _ => (0..args.len()).step_by(2).collect(),
    };
    for i in starts {
        let Some(Item::Area(a, at)) = args.get(i) else {
            return Ok(Value::Error(ErrorValue::Value));
        };
        let criterion = scalar(args.get(i + 1).cloned().unwrap_or(Item::Missing), cells)?;
        let criterion = match Criterion::from_value(&criterion, epoch, cells.today()) {
            Ok(c) => c,
            Err(class) => return Err(refuse(class, name_at)),
        };
        pairs.push((a, *at, criterion));
    }
    let Some((range, _, _)) = pairs.first() else {
        return Ok(Value::Error(ErrorValue::Value));
    };
    let shape = (range.rows(), range.columns());
    match f {
        Function::SumIfs | Function::AverageIfs => {
            let Some((a, at)) = area(args.first()) else {
                return Ok(Value::Error(ErrorValue::Value));
            };
            sum = Some((a, at));
        }
        Function::SumIf | Function::AverageIf => match args.get(2) {
            None => sum = Some(((*pairs[0].0).clone(), pairs[0].1)),
            Some(Item::Area(a, at)) => {
                // Cut at the sheet's edge (ruling J 7).
                let fit = a.top_left().map(|(top, left)| {
                    (
                        shape.0.min(MAX_ROW - top + 1),
                        shape.1.min(MAX_COLUMN - left + 1),
                    )
                });
                match fit.and_then(|(r, c)| a.sub_area(1, 1, r, c)) {
                    Some(s) => sum = Some((s, *at)),
                    None => return Ok(Value::Error(ErrorValue::Value)),
                }
            }
            Some(_) => return Ok(Value::Error(ErrorValue::Value)),
        },
        _ => {}
    }
    let same_shape = |a: &Area| (a.rows(), a.columns()) == shape;
    if matches!(
        f,
        Function::SumIfs | Function::AverageIfs | Function::CountIfs
    ) && (!pairs.iter().all(|(a, ..)| same_shape(a))
        || sum.as_ref().is_some_and(|(a, _)| !same_shape(a)))
    {
        return Ok(Value::Error(ErrorValue::Value));
    }
    // The rows and columns in use over every area read.
    let (mut rows, mut columns) = (0u32, 0u32);
    for (a, at, _) in &pairs {
        let (r, c) = extent_of(a, *at, cells)?;
        rows = rows.max(r);
        columns = columns.max(c);
    }
    if let Some((a, at)) = &sum {
        let (r, c) = extent_of(a, *at, cells)?;
        rows = rows.max(r);
        columns = columns.max(c);
    }
    let mut count = 0u64;
    let mut total = 0.0;
    let mut numbers = 0u64;
    for row in 1..=rows {
        for column in 1..=columns {
            let mut all = true;
            for (a, at, criterion) in &pairs {
                let v = a.value(row, column, cells).map_err(|_| refuse_cell(*at))?;
                let today = cells.today();
                if !criterion
                    .matches(&v, epoch, today)
                    .map_err(|class| refuse(class, name_at))?
                {
                    all = false;
                    break;
                }
            }
            if !all {
                continue;
            }
            count += 1;
            if let Some((a, at)) = &sum
                && row <= a.rows()
                && column <= a.columns()
            {
                match a.value(row, column, cells).map_err(|_| refuse_cell(*at))? {
                    Value::Number(n) => {
                        total += n;
                        numbers += 1;
                    }
                    Value::Error(e) => return Ok(Value::Error(e)),
                    _ => {}
                }
            }
        }
    }
    // Past the extents every cell is empty: it counts when every criterion
    // matches an empty cell.
    if pairs
        .iter()
        .all(|(_, _, c)| c.matches(&Value::Empty, epoch, None) == Ok(true))
    {
        let all = u64::from(shape.0) * u64::from(shape.1);
        count += all - u64::from(rows.min(shape.0)) * u64::from(columns.min(shape.1));
    }
    Ok(match f {
        Function::CountIf | Function::CountIfs => Value::Number(count as f64),
        Function::AverageIf | Function::AverageIfs if numbers == 0 => {
            Value::Error(ErrorValue::Div0)
        }
        Function::AverageIf | Function::AverageIfs => Value::number(total / numbers as f64),
        _ => Value::number(total),
    })
}

#[cfg(test)]
mod tests;
