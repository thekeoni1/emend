//! `INDIRECT`'s text before the parser reads it
//! (`specs/0076-calc-financial-database-and-limits.md`, "The limits (P4)",
//! and its ruling Q): a text in the R1C1 style written in the A1 style, and a
//! text that names a workbook by its file name.
//!
//! `[X]` an answer of Excel; `[D]` Microsoft's page of `INDIRECT`; `[C]` a
//! choice, given a tagged case for part 4's Excel check.
//!
//! - The forms, case ignored: a cell `R2C3`, a whole row `R2`, a whole column
//!   `C3` `[X]`, or two of these joined by `:`, the area that holds both, of
//!   one kind or two `[C]`; a sheet and `!` may stand before them, once.
//! - `R2` counts from the sheet's first row, `R[2]` and `R[-2]` from the
//!   formula's own row, and `R` is that row; so with columns. A plus in the
//!   brackets and a number's leading zeros are read `[C]`.
//! - A row past 1048576 or a column past 16384 is `#REF!` `[D]`; so are row 0,
//!   column 0 and one the brackets take off the sheet, which does not go round
//!   to its other end `[C]`.
//! - With no own cell known a form that counts from it is refused as
//!   [`super::Class::Area`], as `ROW()` is.
//! - Spaces round the text are dropped, as in the A1 style `[C]`.
//! - A bracket after a word that is no form, `3R[1]`, or after nothing is a
//!   table's, and refused as one that is not given (ruling R 2).
//! - A form in parentheses, `(R1C1:R3C1)`, with spaces round its colon,
//!   `R1C1 : R3C1`, of three parts, `R1C1:R2C1:R3C1`, or with a sheet on each
//!   side, `Data!R1C1:Data!R3C1`, is `#REF!`, where the A1 reader reads its
//!   like `[C]` (ruling S 3).

use super::area::{MAX_COLUMN, MAX_ROW};
use super::lookup::letters;

/// What a text is in the R1C1 style.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Read {
    /// A form of the style, written in the A1 style.
    A1(String),
    /// A form that is not on the sheet: `#REF!`.
    OffTheSheet,
    /// A form that counts from the formula's own cell, which is not known.
    NoOwnCell,
    /// Not a form of the style: a name's or a table's text may be.
    Not,
}

/// A row's or a column's number in a form.
#[derive(Clone, Copy)]
enum Place {
    /// From the sheet's first.
    At(i64),
    /// From the formula's own.
    By(i64),
}

/// A form's row and column, `None` for all of them.
type Form = (Option<Place>, Option<Place>);

/// The R1C1 `text` from the cell `own`, its row and column.
pub(super) fn read(text: &str, own: Option<(u32, u32)>) -> Read {
    let (sheet, body) = split(text.trim_matches(' '));
    let mut forms = Vec::new();
    for part in body.split(':') {
        match form(part) {
            Some(f) if forms.len() < 2 => forms.push(f),
            _ => return Read::Not,
        }
    }
    let rows: Vec<Option<Place>> = forms.iter().map(|f| f.0).collect();
    let columns: Vec<Option<Place>> = forms.iter().map(|f| f.1).collect();
    let rows = match span(&rows, own.map(|o| o.0), MAX_ROW) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let columns = match span(&columns, own.map(|o| o.1), MAX_COLUMN) {
        Ok(s) => s,
        Err(e) => return e,
    };
    Read::A1(match (rows, columns) {
        (None, None) => format!("{sheet}$1:${MAX_ROW}"),
        (Some((a, b)), None) => format!("{sheet}${a}:${b}"),
        (None, Some((a, b))) => format!("{sheet}${}:${}", letters(a), letters(b)),
        (Some((top, bottom)), Some((left, right))) => {
            let (left, right) = (letters(left), letters(right));
            format!("{sheet}${left}${top}:${right}${bottom}")
        }
    })
}

/// The first and the last of the places, `None` where one of them is all.
fn span(places: &[Option<Place>], own: Option<u32>, most: u32) -> Result<Option<(u32, u32)>, Read> {
    let mut ends: Option<(u32, u32)> = None;
    let mut all = false;
    for place in places {
        let n = match place {
            None => {
                all = true;
                continue;
            }
            Some(Place::At(n)) => *n,
            Some(Place::By(n)) => i64::from(own.ok_or(Read::NoOwnCell)?).saturating_add(*n),
        };
        let n = u32::try_from(n)
            .ok()
            .filter(|n| (1..=most).contains(n))
            .ok_or(Read::OffTheSheet)?;
        ends = Some(ends.map_or((n, n), |(a, b)| (a.min(n), b.max(n))));
    }
    Ok(ends.filter(|_| !all))
}

/// The sheet before a reference, its `!` with it, and the rest.
fn split(text: &str) -> (&str, &str) {
    let end = if text.starts_with('\'') {
        // A quote in the name is written twice, so the last is the name's end.
        text.rfind("'!").map(|i| i + 2)
    } else {
        text.find('!').map(|i| i + 1)
    };
    text.split_at(end.unwrap_or(0))
}

/// One form, `R`, `C` or both, each with its number.
fn form(text: &str) -> Option<Form> {
    let (row, rest) = match text.strip_prefix(['R', 'r']) {
        Some(rest) => {
            let (place, rest) = place(rest)?;
            (Some(place), rest)
        }
        None => (None, text),
    };
    if rest.is_empty() && row.is_some() {
        return Some((row, None));
    }
    let (column, rest) = place(rest.strip_prefix(['C', 'c'])?)?;
    rest.is_empty().then_some((row, Some(column)))
}

/// The number after an `R` or a `C`, and what is after it. One past an i64 is
/// off every sheet, as the largest i64 is.
fn place(text: &str) -> Option<(Place, &str)> {
    if let Some(rest) = text.strip_prefix('[') {
        let (inside, rest) = rest.split_once(']')?;
        let (minus, digits) = match inside.strip_prefix('-') {
            Some(d) => (true, d),
            None => (false, inside.strip_prefix('+').unwrap_or(inside)),
        };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let n = digits.parse::<i64>().unwrap_or(i64::MAX);
        return Some((Place::By(if minus { -n } else { n }), rest));
    }
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let (digits, rest) = text.split_at(end);
    if digits.is_empty() {
        return Some((Place::By(0), rest));
    }
    Some((Place::At(digits.parse().unwrap_or(i64::MAX)), rest))
}

/// Whether what stands before the first bracket of `text` is a form, which
/// can be no table's name.
pub(super) fn before_a_bracket(text: &str) -> bool {
    text.split_once('[')
        .is_some_and(|(name, _)| form(name).is_some())
}

/// `text` with its quotes written, where it names a workbook by its file name
/// in brackets with none: `[Book1.xlsx]Data!A1`, which the parser does not
/// take. A workbook by its number, `[1]Data!A1`, is as it was.
pub(super) fn quoted(text: &str) -> Option<String> {
    let text = text.trim_matches(' ');
    let (book, rest) = text.strip_prefix('[')?.split_once(']')?;
    let (sheet, reference) = rest.split_once('!')?;
    // No name in the brackets is all digits too.
    if sheet.is_empty() || book.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let name = format!("[{book}]{sheet}").replace('\'', "''");
    Some(format!("'{name}'!{reference}"))
}

/// Whether a sheet's name is a workbook's file name, or holds one in
/// brackets: `Book1.xlsx!Rate`, `'[Book1.xlsx]Data'!A1`. The workbook may be
/// the formula's own.
pub(super) fn names_a_workbook(sheet: &str) -> bool {
    let ending = sheet.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    sheet.contains('[')
        || ending.is_some_and(|e| {
            [
                "xlsx", "xlsm", "xlsb", "xls", "xltx", "xltm", "xlt", "xlam", "xla",
            ]
            .contains(&e.as_str())
        })
}

#[cfg(test)]
mod tests;
