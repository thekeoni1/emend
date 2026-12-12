//! A formula's text split into spans, each reference in it found and
//! reported as written (`specs/0054-reference-lexer.md`, "The lexer"). The
//! Cargo feature `refs`.
//!
//! [`spans`] reads a formula's text, as a cell's `f` element or a defined
//! name holds it, and returns its spans in order. The spans cover the text
//! exactly: each starts where the one before it ends, the first at 0 and the
//! last at the text's end, so joined they are the text, byte for byte. A
//! span is one of the [`Kind`]s: a reference, a structured reference, a name,
//! a function's name, or text copied as written (operators, numbers, string
//! literals, error literals, the booleans, whitespace and separators).
//!
//! The lexer reads; it never rewrites. Letter case, `$`, quoting and spacing
//! are reported as written, each by its byte range in the text. It does not
//! parse the formula: it knows no operator precedence and no argument
//! structure, and it reads A1 text alone, never R1C1.
//!
//! # Rules
//!
//! - A token that looks like a reference is a name when Excel's grid says
//!   so: a column past `XFD` or a row past 1048576 makes it a name, as do a
//!   row written with a leading zero and a column of four or more letters.
//! - A token followed by `(` is a function's name, whatever its letters
//!   (`LOG10(` is a function, not the cell `LOG10`).
//! - A reference, a name, a function's name, a structured reference and an
//!   error literal may carry a [`Qualifier`]: a sheet, a sheet range, an
//!   external workbook's index, or Excel's `#REF!` in a sheet's place.
//! - An error literal is one of Excel's error values, case ignored, and
//!   ends where the value ends: in `#N/A/2` the `/` and `2` follow it.
//!   `#N/A` and `#GETTING_DATA`, which end in neither `!` nor `?`, end there
//!   only when no letter, digit or `_` follows. Other text after `#` runs
//!   over its letters, digits, `/` and `_`, to a `!` or `?` that ends it.
//!
//! # Errors
//!
//! [`Unreadable`], "a formula could not be read", and no spans, for a text
//! the lexer cannot split: a string literal, a quoted sheet name or a
//! structured reference's brackets that do not close, a quoted sheet name
//! not followed by `!`, and a qualifier followed by nothing a qualifier can
//! qualify.
//!
//! # Limits
//!
//! - The module is the Cargo feature `refs`, off by default and outside the
//!   core: nothing in the core calls it, and its cost is measured beside the
//!   core's size budget.
//! - Indices are `u32`. Byte offsets are `usize`: a formula is held in
//!   memory whole, and Excel caps its length at 8192 characters.

use std::fmt;
use std::ops::Range;

/// Excel's last column, `XFD`.
const LAST_COLUMN: u32 = 16384;
/// Excel's last row.
const LAST_ROW: u32 = 1_048_576;

/// One span of a formula's text: where it is, what it is, and the qualifier
/// written before it, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Span {
    /// The span's bytes in the text, its qualifier and the `!` after the
    /// qualifier included.
    pub range: Range<usize>,
    /// The qualifier written before the span's own token, if any.
    pub qualifier: Option<Qualifier>,
    /// What the span is.
    pub kind: Kind,
}

/// What a [`Span`] is.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Kind {
    /// An A1 reference: a cell, an area, whole columns or whole rows.
    Reference(Reference),
    /// A structured reference, a table's bracket form, kept whole.
    Structured {
        /// The table's name before the brackets, when one is written.
        table: Option<Range<usize>>,
    },
    /// An identifier that is not a reference and is not followed by `(`.
    Name,
    /// An identifier followed by `(`, the `(` not included.
    Function,
    /// Text copied as written: operators, numbers, string literals, error
    /// literals, `TRUE` and `FALSE`, whitespace and separators.
    Text,
}

/// An A1 reference: its form and its components in the order written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reference {
    /// The reference's form.
    pub form: Form,
    /// The columns and rows in the order written: a cell's column and row;
    /// an area's first column, first row, last column, last row; whole
    /// columns' first and last column; whole rows' first and last row.
    pub components: Vec<Component>,
}

/// The four forms of an A1 reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Form {
    /// One cell, as `B2`.
    Cell,
    /// Two cells' corners, as `B2:D4`.
    Area,
    /// Whole columns, as `B:D`.
    Columns,
    /// Whole rows, as `2:4`.
    Rows,
}

/// One column or row of a reference.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Component {
    /// Whether it is a column or a row.
    pub axis: Axis,
    /// The column's number from 1 (`A`) or the row's number from 1.
    pub index: u32,
    /// Whether a `$` holds it.
    pub absolute: bool,
    /// The letters or digits in the text, the `$` excluded.
    pub range: Range<usize>,
}

/// A [`Component`]'s axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Axis {
    /// A column, written in letters.
    Column,
    /// A row, written in digits.
    Row,
}

/// What is written before a `!`: the sheets a span names and the workbook
/// they are in.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Qualifier {
    /// The qualifier's bytes in the text, its quotes included and the `!`
    /// after it excluded.
    pub range: Range<usize>,
    /// Whether it is written between single quotes.
    pub quoted: bool,
    /// The external workbook's index when one is written, as the `1` of
    /// `[1]Sheet1!A1`.
    pub workbook: Option<u32>,
    /// The sheets it names.
    pub sheets: Sheets,
}

/// The sheets a [`Qualifier`] names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Sheets {
    /// One sheet, as `Sheet1!A1`.
    One,
    /// A range of sheets, as `First:Last!A1`.
    Range,
    /// No sheet: a workbook's own name, as `[1]!Rate`.
    NoSheet,
    /// Excel's `#REF!` where a deleted sheet's name was, as `#REF!A1`.
    Deleted,
}

/// A formula's text the lexer cannot split.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unreadable;

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a formula could not be read")
    }
}

impl std::error::Error for Unreadable {}

/// The spans of a formula's text, in order.
///
/// # Errors
///
/// [`Unreadable`] when the text cannot be split; the module header lists
/// when.
pub fn spans(formula: &str) -> Result<Vec<Span>, Unreadable> {
    let mut lexer = Lexer {
        bytes: formula.as_bytes(),
        spans: Vec::new(),
    };
    lexer.run()?;
    Ok(lexer.spans)
}

/// The text being read and the spans read so far.
struct Lexer<'a> {
    bytes: &'a [u8],
    spans: Vec<Span>,
}

impl Lexer<'_> {
    /// Reads the whole text into spans.
    fn run(&mut self) -> Result<(), Unreadable> {
        let mut i = 0;
        while i < self.bytes.len() {
            i = match self.bytes[i] {
                b'"' => {
                    let end = string_end(self.bytes, i)?;
                    self.text(i..end);
                    end
                }
                b'\'' => {
                    let (qualifier, after) = quoted_qualifier(self.bytes, i)?;
                    self.qualified(i, qualifier, after)?
                }
                b'[' => self.bracket(i)?,
                b'#' => self.error(i)?,
                byte if byte == b'$' || byte.is_ascii_digit() || ident_start(byte) => {
                    self.token(i)?
                }
                _ => {
                    self.text(i..i + 1);
                    i + 1
                }
            };
        }
        Ok(())
    }

    /// Adds a text span, joined to the text span before it when that one
    /// ends where this starts and has no qualifier.
    fn text(&mut self, range: Range<usize>) {
        if let Some(last) = self.spans.last_mut()
            && last.kind == Kind::Text
            && last.qualifier.is_none()
            && last.range.end == range.start
        {
            last.range.end = range.end;
            return;
        }
        self.push(range, None, Kind::Text);
    }

    fn push(&mut self, range: Range<usize>, qualifier: Option<Qualifier>, kind: Kind) {
        self.spans.push(Span {
            range,
            qualifier,
            kind,
        });
    }

    /// A `[` with no table name before it: an external workbook's index
    /// starting an unquoted qualifier, or a structured reference. The index
    /// past what it read.
    fn bracket(&mut self, i: usize) -> Result<usize, Unreadable> {
        if let Some((workbook, after)) = external_index(self.bytes, i)
            && let Some((sheets, bang)) = unquoted_sheets(self.bytes, after)
        {
            let qualifier = Qualifier {
                range: i..bang,
                quoted: false,
                workbook: Some(workbook),
                sheets,
            };
            return self.qualified(i, qualifier, bang + 1);
        }
        let end = bracket_end(self.bytes, i)?;
        self.push(i..end, None, Kind::Structured { table: None });
        Ok(end)
    }

    /// An error literal at `i`; `#REF!` before a reference or a name is a
    /// deleted sheet's qualifier. The index past what it read.
    fn error(&mut self, i: usize) -> Result<usize, Unreadable> {
        let end = error_end(self.bytes, i);
        if self.bytes[i..end].eq_ignore_ascii_case(b"#REF!")
            && (reference_at(self.bytes, end).is_some()
                || self.bytes.get(end).is_some_and(|&b| ident_start(b)))
        {
            let qualifier = Qualifier {
                range: i..end - 1,
                quoted: false,
                workbook: None,
                sheets: Sheets::Deleted,
            };
            return self.qualified(i, qualifier, end);
        }
        self.text(i..end);
        Ok(end)
    }

    /// A token with no qualifier before it, at `i`: a reference, a number,
    /// an unquoted qualifier and what it qualifies, a name or a function's
    /// name. The index past what it read.
    fn token(&mut self, i: usize) -> Result<usize, Unreadable> {
        if let Some((reference, end)) = reference_at(self.bytes, i) {
            self.push(i..end, None, Kind::Reference(reference));
            return Ok(end);
        }
        let first = self.bytes[i];
        if first.is_ascii_digit() {
            let end = number_end(self.bytes, i);
            self.text(i..end);
            return Ok(end);
        }
        if first == b'$' {
            self.text(i..i + 1);
            return Ok(i + 1);
        }
        if let Some((sheets, bang)) = unquoted_sheets(self.bytes, i) {
            let qualifier = Qualifier {
                range: i..bang,
                quoted: false,
                workbook: None,
                sheets,
            };
            return self.qualified(i, qualifier, bang + 1);
        }
        let end = ident_end(self.bytes, i);
        self.named(i, i..end, None)
    }

    /// What a qualifier qualifies, at `at`; the span starts at `start`, the
    /// qualifier's first byte. The index past what it read.
    fn qualified(
        &mut self,
        start: usize,
        qualifier: Qualifier,
        at: usize,
    ) -> Result<usize, Unreadable> {
        let Some(&first) = self.bytes.get(at) else {
            return Err(Unreadable);
        };
        if first == b'#' {
            let end = error_end(self.bytes, at);
            self.push(start..end, Some(qualifier), Kind::Text);
            return Ok(end);
        }
        if let Some((reference, end)) = reference_at(self.bytes, at) {
            self.push(start..end, Some(qualifier), Kind::Reference(reference));
            return Ok(end);
        }
        if ident_start(first) {
            let end = ident_end(self.bytes, at);
            return self.named(start, at..end, Some(qualifier));
        }
        Err(Unreadable)
    }

    /// An identifier at `ident`, the span starting at `start`: a function's
    /// name before `(`, a structured reference's table before `[`, a
    /// boolean, or a name. The index past what it read.
    fn named(
        &mut self,
        start: usize,
        ident: Range<usize>,
        qualifier: Option<Qualifier>,
    ) -> Result<usize, Unreadable> {
        let end = ident.end;
        match self.bytes.get(end) {
            Some(b'(') => self.push(start..end, qualifier, Kind::Function),
            Some(b'[') => {
                let close = bracket_end(self.bytes, end)?;
                self.push(
                    start..close,
                    qualifier,
                    Kind::Structured { table: Some(ident) },
                );
                return Ok(close);
            }
            _ if qualifier.is_none()
                && (self.bytes[ident.clone()].eq_ignore_ascii_case(b"TRUE")
                    || self.bytes[ident.clone()].eq_ignore_ascii_case(b"FALSE")) =>
            {
                self.text(ident);
            }
            _ => self.push(start..end, qualifier, Kind::Name),
        }
        Ok(end)
    }
}

/// Whether `byte` may start an identifier. A byte past ASCII belongs to a
/// character a name may hold.
fn ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_' || byte == b'\\' || !byte.is_ascii()
}

/// Whether `byte` may continue an identifier.
fn ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'\\' | b'?') || !byte.is_ascii()
}

/// The index past the identifier starting at `start`.
fn ident_end(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    while i < bytes.len() && ident_byte(bytes[i]) {
        i += 1;
    }
    i
}

/// The index past a number's digits, fraction and exponent from `start`.
fn number_end(bytes: &[u8], start: usize) -> usize {
    let digits = |mut i: usize| {
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        i
    };
    let mut i = digits(start);
    if bytes.get(i) == Some(&b'.') {
        i = digits(i + 1);
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(i + 1), Some(b'+' | b'-')));
        if bytes.get(i + 1 + sign).is_some_and(u8::is_ascii_digit) {
            i = digits(i + 1 + sign);
        }
    }
    i
}

/// The index past a string literal from the `"` at `start`, a doubled quote
/// being one escaped.
fn string_end(bytes: &[u8], start: usize) -> Result<usize, Unreadable> {
    quote_close(bytes, start, b'"').map(|close| close + 1)
}

/// The index of the quote closing the span opened at `start`, a doubled
/// quote being one escaped.
fn quote_close(bytes: &[u8], start: usize, quote: u8) -> Result<usize, Unreadable> {
    let mut i = start + 1;
    while i < bytes.len() {
        if bytes[i] == quote {
            if bytes.get(i + 1) == Some(&quote) {
                i += 2;
                continue;
            }
            return Ok(i);
        }
        i += 1;
    }
    Err(Unreadable)
}

/// A quoted qualifier from the `'` at `start`: the qualifier and the index
/// past its `!`.
fn quoted_qualifier(bytes: &[u8], start: usize) -> Result<(Qualifier, usize), Unreadable> {
    let close = quote_close(bytes, start, b'\'')?;
    if bytes.get(close + 1) != Some(&b'!') {
        return Err(Unreadable);
    }
    let inner = &bytes[start + 1..close];
    // A sheet's name holds no `[`, `]` or `:`, so the workbook part ends at
    // the last `]` and a `:` after it separates two sheets.
    let sheet_from = inner.iter().rposition(|&b| b == b']').map_or(0, |p| p + 1);
    let workbook = external_index(inner, 0)
        .filter(|&(_, after)| after == sheet_from)
        .map(|(index, _)| index);
    let sheets = if workbook.is_some() && sheet_from == inner.len() {
        Sheets::NoSheet
    } else if inner[sheet_from..].contains(&b':') {
        Sheets::Range
    } else {
        Sheets::One
    };
    let qualifier = Qualifier {
        range: start..close + 1,
        quoted: true,
        workbook,
        sheets,
    };
    Ok((qualifier, close + 2))
}

/// An external workbook's index, `[` digits `]`, at `start`: the index and
/// the index past the `]`.
fn external_index(bytes: &[u8], start: usize) -> Option<(u32, usize)> {
    if bytes.get(start) != Some(&b'[') {
        return None;
    }
    let from = start + 1;
    let count = bytes[from..]
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .count();
    let to = from + count;
    if count == 0 || bytes.get(to) != Some(&b']') {
        return None;
    }
    let mut index: u32 = 0;
    for &b in &bytes[from..to] {
        index = index.checked_mul(10)?.checked_add(u32::from(b - b'0'))?;
    }
    Some((index, to + 1))
}

/// Unquoted sheets at `start` followed by `!`: one name, two names joined by
/// `:`, or, right after an external workbook's index, none. The sheets and
/// the index of the `!`.
fn unquoted_sheets(bytes: &[u8], start: usize) -> Option<(Sheets, usize)> {
    match bytes.get(start) {
        Some(b'!') => return Some((Sheets::NoSheet, start)),
        Some(&b) if ident_start(b) => {}
        _ => return None,
    }
    let end = ident_end(bytes, start);
    match bytes.get(end) {
        Some(b'!') => Some((Sheets::One, end)),
        Some(b':') if bytes.get(end + 1).is_some_and(|&b| ident_start(b)) => {
            let last = ident_end(bytes, end + 1);
            (bytes.get(last) == Some(&b'!')).then_some((Sheets::Range, last))
        }
        _ => None,
    }
}

/// The index past a structured reference's bracket text from the `[` at
/// `start`, nested brackets counted and a `'` escaping the byte after it.
fn bracket_end(bytes: &[u8], start: usize) -> Result<usize, Unreadable> {
    let mut depth = 0usize;
    let mut i = start;
    while i < bytes.len() {
        match bytes[i] {
            b'\'' => i += 1,
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(i + 1);
                }
            }
            _ => {}
        }
        i += 1;
    }
    Err(Unreadable)
}

/// Excel's error values: the standard's seven and the later ones Excel
/// writes, longest first, so that no value is read where a longer one
/// starts (`specs/0062-calc-values-and-operators.md`, "The lexer fix").
const ERROR_VALUES: [&[u8]; 15] = [
    b"#GETTING_DATA",
    b"#BLOCKED!",
    b"#CONNECT!",
    b"#UNKNOWN!",
    b"#DIV/0!",
    b"#VALUE!",
    b"#SPILL!",
    b"#FIELD!",
    b"#NULL!",
    b"#NAME?",
    b"#CALC!",
    b"#BUSY!",
    b"#REF!",
    b"#NUM!",
    b"#N/A",
];

/// The index past an error literal at `start`. One of Excel's error values,
/// case ignored, ends where the value ends, so `#N/A/2` is `#N/A`, `/` and
/// `2`. The two values that end in neither `!` nor `?`, `#N/A` and
/// `#GETTING_DATA`, end there only when no letter, digit or `_` follows
/// (`specs/0062` ruling D). Any other text after `#` is read as `#` and its
/// letters, digits, `/` and `_`, with the `!` or `?` that ends it, if one
/// does.
fn error_end(bytes: &[u8], start: usize) -> usize {
    let rest = &bytes[start..];
    if let Some(value) = ERROR_VALUES
        .iter()
        .find(|value| rest.len() >= value.len() && rest[..value.len()].eq_ignore_ascii_case(value))
    {
        let end = start + value.len();
        let closed = matches!(value.last(), Some(b'!' | b'?'));
        if closed
            || !bytes
                .get(end)
                .is_some_and(|&b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return end;
        }
    }
    let mut i = start + 1;
    while i < bytes.len()
        && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'/' || bytes[i] == b'_')
    {
        i += 1;
    }
    if i < bytes.len() && (bytes[i] == b'!' || bytes[i] == b'?') {
        i += 1;
    }
    i
}

/// An optional `$` and one to three letters naming a column up to `XFD`, at
/// `i`: the component and the index past it.
fn column_at(bytes: &[u8], i: usize) -> Option<(Component, usize)> {
    let absolute = bytes.get(i) == Some(&b'$');
    let from = i + usize::from(absolute);
    let count = bytes
        .get(from..)?
        .iter()
        .take_while(|b| b.is_ascii_alphabetic())
        .count();
    if count == 0 || count > 3 {
        return None;
    }
    let to = from + count;
    let index = bytes[from..to].iter().fold(0u32, |sum, b| {
        sum * 26 + u32::from(b.to_ascii_uppercase() - b'A') + 1
    });
    (index <= LAST_COLUMN).then_some((
        Component {
            axis: Axis::Column,
            index,
            absolute,
            range: from..to,
        },
        to,
    ))
}

/// An optional `$` and a row number from 1 to 1048576 with no leading zero,
/// at `i`: the component and the index past it.
fn row_at(bytes: &[u8], i: usize) -> Option<(Component, usize)> {
    let absolute = bytes.get(i) == Some(&b'$');
    let from = i + usize::from(absolute);
    let count = bytes
        .get(from..)?
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .count();
    if count == 0 || count > 7 || bytes[from] == b'0' {
        return None;
    }
    let to = from + count;
    let index = bytes[from..to]
        .iter()
        .fold(0u32, |sum, b| sum * 10 + u32::from(b - b'0'));
    (index <= LAST_ROW).then_some((
        Component {
            axis: Axis::Row,
            index,
            absolute,
            range: from..to,
        },
        to,
    ))
}

/// A cell at `i`: its column, its row and the index past it.
fn cell_at(bytes: &[u8], i: usize) -> Option<(Component, Component, usize)> {
    let (column, after) = column_at(bytes, i)?;
    let (row, end) = row_at(bytes, after)?;
    Some((column, row, end))
}

/// Whether a reference may end before `end`: not inside a longer
/// identifier, and not a function's, a sheet's or a table's name.
fn ends_reference(bytes: &[u8], end: usize) -> bool {
    bytes
        .get(end)
        .is_none_or(|&b| !(ident_byte(b) || matches!(b, b'(' | b'!' | b'[')))
}

/// The longest reference at `i` that ends where a reference may: an area,
/// a cell, whole columns or whole rows, in that order. The reference and
/// the index past it.
fn reference_at(bytes: &[u8], i: usize) -> Option<(Reference, usize)> {
    let found = |form, components, end| {
        ends_reference(bytes, end).then_some((Reference { form, components }, end))
    };
    if let Some((c1, r1, end)) = cell_at(bytes, i) {
        if bytes.get(end) == Some(&b':')
            && let Some((c2, r2, end2)) = cell_at(bytes, end + 1)
            && let Some(area) = found(Form::Area, vec![c1.clone(), r1.clone(), c2, r2], end2)
        {
            return Some(area);
        }
        if let Some(cell) = found(Form::Cell, vec![c1, r1], end) {
            return Some(cell);
        }
    }
    if let Some((c1, end)) = column_at(bytes, i)
        && bytes.get(end) == Some(&b':')
        && let Some((c2, end)) = column_at(bytes, end + 1)
        && let Some(columns) = found(Form::Columns, vec![c1, c2], end)
    {
        return Some(columns);
    }
    if let Some((r1, end)) = row_at(bytes, i)
        && bytes.get(end) == Some(&b':')
        && let Some((r2, end)) = row_at(bytes, end + 1)
        && let Some(rows) = found(Form::Rows, vec![r1, r2], end)
    {
        return Some(rows);
    }
    None
}

pub(crate) mod repair;

#[cfg(test)]
mod tests;
