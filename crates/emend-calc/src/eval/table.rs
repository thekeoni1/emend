//! Table references (`specs/0065-calc-recalculation.md`, "Names and tables
//! (P2)", and planning's ruling D 4).
//!
//! A structured reference gives the area of cells its form names, from the
//! table the caller gives ([`Cells::table`]): by the table's name, or with
//! no name (`[@Qty]`) the table that holds the calling cell. A table's name
//! alone (`Sales`) and its empty brackets (`Sales[]`) give its data.
//!
//! # Forms
//!
//! - an item: `[#Data]`, `[#Headers]`, `[#Totals]`, `[#All]`,
//!   `[#This Row]`;
//! - a column, `[Qty]` or `[[Qty]]`, and a column range, `[[Qty]:[Price]]`,
//!   each over the data;
//! - an item with a column or a column range, `[[#Totals],[Qty]]`,
//!   `[[#This Row],[Qty]]`;
//! - the short form of this row, `[@]`, `[@Qty]`, `[@[Unit Price]]`,
//!   `[@[Qty]:[Price]]`: Excel shows this row so, but a file stores it as
//!   `[#This Row]`. Stored in a file, Excel loaded `Sales[@]` and
//!   `Sales[@Qty]` as `#REF!` (`specs/0066` ruling J 12, round 2's R66a,
//!   R67a, R66e), so the short form gives `#REF!`. The other short forms,
//!   and one with no table's name, give it too, unread.
//!
//! In a column's name `'` takes the character after it as written (`'[`,
//! `']`, `'#`, `''`). Spaces around `,` and `:` between brackets are read
//! past. Items and columns match in any case. Any other form (two items,
//! as `[[#Headers],[#Data]]`) is refused as [`Class::Table`].
//!
//! # Rules
//!
//! - The data are the table's rows below its header row and above its
//!   totals row; a table with none gives `#REF!`.
//! - The headers of a table with no header row, and the totals of one with
//!   no totals row, give `#REF!` (ruling D 4).
//! - A column the table does not hold gives `#REF!` (ruling D 4).
//! - This row needs the calling cell in a row of the table's data,
//!   whatever its column, on any sheet: Excel gave the table's row 3 for
//!   a cell in row 3 of another sheet (ruling J 12, round 2's R67b; this
//!   wording replaces "on the table's sheet" of `specs/0065` ruling D 4).
//!   Else `#VALUE!` (ruling D 4); this row from another sheet outside the
//!   data's rows is unread. With the calling cell not known it is refused
//!   as [`Class::Table`].
//! - A table the caller does not give, a qualifier before the reference,
//!   and a table whose columns the caller gives are not as many as its
//!   area's are refused as [`Class::Table`].
//! - A table that is no area of the grid (a row or a column 0, or past
//!   the grid's last) is refused as [`Class::Table`], so no sum of its
//!   rows or columns overflows (planning's ruling H 4).
//!
//! [`Class::Table`]: super::Class::Table
//! [`Cells::table`]: super::Cells::table

use super::area::{MAX_COLUMN, MAX_ROW};
use super::{Area, Sheet};
use crate::value::ErrorValue;

/// A table, as the caller gives it ([`Cells::table`]).
///
/// [`Cells::table`]: super::Cells::table
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Table {
    /// Its sheet; `None` when it is the calling cell's.
    pub sheet: Option<Sheet>,
    /// Its area's top row, from 1.
    pub top: u32,
    /// Its area's left column, from 1.
    pub left: u32,
    /// Its area's bottom row.
    pub bottom: u32,
    /// Its area's right column.
    pub right: u32,
    /// Whether its first row is a header row.
    pub header: bool,
    /// Whether its last row is a totals row.
    pub totals: bool,
    /// Its columns' names, left to right.
    pub columns: Vec<String>,
}

impl Table {
    /// A table on `sheet` (`None` for the calling cell's) over the area
    /// from `top_left` to `bottom_right`, each (row, column) from 1, with
    /// or without a header row and a totals row, and its columns' names.
    pub fn new(
        sheet: Option<Sheet>,
        top_left: (u32, u32),
        bottom_right: (u32, u32),
        header: bool,
        totals: bool,
        columns: Vec<String>,
    ) -> Table {
        Table {
            sheet,
            top: top_left.0,
            left: top_left.1,
            bottom: bottom_right.0,
            right: bottom_right.1,
            header,
            totals,
            columns,
        }
    }
}

/// The rows a reference names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Data,
    Headers,
    Totals,
    All,
    ThisRow,
    /// This row in its short form, `[@...]`, which a file does not store:
    /// `#REF!` (ruling J 12).
    Short,
}

/// A structured reference's form: its rows, and its first and last column
/// (`None` for every column).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Spec {
    pub(crate) part: Part,
    pub(crate) columns: Columns,
}

impl Spec {
    /// The data, every column: a table's name alone.
    pub(crate) fn data() -> Spec {
        Spec {
            part: Part::Data,
            columns: None,
        }
    }
}

/// A structured reference's table name as written (`None` when there is
/// none) and its form; `None` for a form not read.
pub(crate) fn split(text: &str) -> Option<(Option<&str>, Spec)> {
    let open = text.find('[')?;
    let name = &text[..open];
    let inner = text[open..].strip_prefix('[')?.strip_suffix(']')?;
    let spec = form(inner)?;
    Some(((!name.is_empty()).then_some(name), spec))
}

/// The item a `#` word names.
fn part_of(word: &str) -> Option<Part> {
    let w = word.trim().to_ascii_uppercase();
    match w.as_str() {
        "#DATA" => Some(Part::Data),
        "#HEADERS" => Some(Part::Headers),
        "#TOTALS" => Some(Part::Totals),
        "#ALL" => Some(Part::All),
        "#THIS ROW" => Some(Part::ThisRow),
        _ => None,
    }
}

/// A column's name with each `'` escape read.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\'' {
            if let Some(next) = chars.next() {
                out.push(next);
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// What is between the outer brackets.
fn form(inner: &str) -> Option<Spec> {
    if inner.is_empty() {
        return Some(Spec::data());
    }
    if let Some(rest) = inner.strip_prefix('@') {
        let columns = if rest.is_empty() {
            None
        } else if rest.trim_start().starts_with('[') {
            let (parts, columns) = list(rest)?;
            if !parts.is_empty() {
                return None;
            }
            columns
        } else {
            let c = unescape(rest);
            Some((c.clone(), c))
        };
        return Some(Spec {
            part: Part::Short,
            columns,
        });
    }
    if inner.starts_with('#') {
        return Some(Spec {
            part: part_of(inner)?,
            columns: None,
        });
    }
    if inner.trim_start().starts_with('[') {
        let (parts, columns) = list(inner)?;
        let part = match parts.as_slice() {
            [] => Part::Data,
            [one] => *one,
            _ => return None,
        };
        if parts.is_empty() && columns.is_none() {
            return None;
        }
        return Some(Spec { part, columns });
    }
    let c = unescape(inner);
    Some(Spec {
        part: Part::Data,
        columns: Some((c.clone(), c)),
    })
}

/// A list of bracketed groups: the items first, separated by `,`, then at
/// most one column or column range after a `,`.
fn list(text: &str) -> Option<(Vec<Part>, Columns)> {
    let mut groups: Vec<String> = Vec::new();
    let mut seps: Vec<char> = Vec::new();
    let mut chars = text.chars().peekable();
    loop {
        while chars.peek() == Some(&' ') {
            chars.next();
        }
        if chars.next()? != '[' {
            return None;
        }
        let mut group = String::new();
        loop {
            match chars.next()? {
                '\'' => {
                    group.push('\'');
                    group.push(chars.next()?);
                }
                ']' => break,
                '[' => return None,
                c => group.push(c),
            }
        }
        groups.push(group);
        while chars.peek() == Some(&' ') {
            chars.next();
        }
        match chars.next() {
            None => break,
            Some(c @ (',' | ':')) => seps.push(c),
            Some(_) => return None,
        }
    }
    let mut parts = Vec::new();
    let mut i = 0;
    while i < groups.len() && groups[i].starts_with('#') {
        parts.push(part_of(&groups[i])?);
        if i < seps.len() && seps[i] != ',' {
            return None;
        }
        i += 1;
    }
    let columns = match groups.len() - i {
        0 => None,
        1 => {
            let c = unescape(&groups[i]);
            Some((c.clone(), c))
        }
        2 if seps.get(i) == Some(&':') && !groups[i + 1].starts_with('#') => {
            Some((unescape(&groups[i]), unescape(&groups[i + 1])))
        }
        _ => return None,
    };
    Some((parts, columns))
}

/// A first and a last column's names.
type Columns = Option<(String, String)>;

/// What a form gives on a table.
#[derive(Debug, PartialEq)]
pub(crate) enum Got {
    /// The area of cells it names.
    Area(Area),
    /// An error value.
    Error(ErrorValue),
    /// Refused as [`super::Class::Table`].
    Refused,
}

/// The area a form names on a table, for a formula at `own` (row, column)
/// on its own sheet, or at no known cell.
pub(crate) fn area(table: &Table, spec: &Spec, own: Option<(u32, u32)>) -> Got {
    // An area of the grid (ruling H 4): every sum below then stays within
    // u32.
    if table.top == 0
        || table.left == 0
        || table.top > table.bottom
        || table.left > table.right
        || table.bottom > MAX_ROW
        || table.right > MAX_COLUMN
        || table.columns.len() as u64 != u64::from(table.right) - u64::from(table.left) + 1
    {
        return Got::Refused;
    }
    let first_data = table.top + u32::from(table.header);
    let last_data = table.bottom.checked_sub(u32::from(table.totals));
    let data = last_data.filter(|last| first_data <= *last);
    let rows = match spec.part {
        Part::Data => match data {
            Some(last) => (first_data, last),
            None => return Got::Error(ErrorValue::Ref),
        },
        Part::Headers if table.header => (table.top, table.top),
        Part::Totals if table.totals => (table.bottom, table.bottom),
        Part::Headers | Part::Totals => return Got::Error(ErrorValue::Ref),
        Part::All => (table.top, table.bottom),
        Part::Short => return Got::Error(ErrorValue::Ref),
        Part::ThisRow => {
            let Some((row, _)) = own else {
                return Got::Refused;
            };
            match data {
                Some(last) if (first_data..=last).contains(&row) => (row, row),
                _ => return Got::Error(ErrorValue::Value),
            }
        }
    };
    let columns = match &spec.columns {
        None => (table.left, table.right),
        Some((a, b)) => {
            let find = |name: &str| {
                let upper = name.to_uppercase();
                table
                    .columns
                    .iter()
                    .position(|c| c.to_uppercase() == upper)
                    .and_then(|i| u32::try_from(i).ok())
                    .map(|i| table.left + i)
            };
            match (find(a), find(b)) {
                (Some(x), Some(y)) => (x, y),
                _ => return Got::Error(ErrorValue::Ref),
            }
        }
    };
    Got::Area(Area::cells(
        table.sheet.clone(),
        (rows.0, columns.0),
        (rows.1, columns.1),
    ))
}

#[cfg(test)]
mod tests;
