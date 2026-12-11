//! The repair of a formula's references after an insertion or deletion of
//! rows or columns (`specs/0055-reference-repair-rows-columns.md`, "The rule
//! on one reference" and "Which references name the shifted sheet").
//!
//! [`repair`] reads a formula's text with [`spans`], applies the shift rule
//! of `specs/0018-rows-and-columns.md` to each reference that names the
//! shifted sheet, and returns the new text, or that nothing changed. It
//! does no I/O and knows no package: the caller says which sheet was
//! shifted and whether the formula lives in it.
//!
//! - `$` changes nothing: an absolute component follows its cell as a
//!   relative one does, and keeps its `$`.
//! - A reference the rule leaves unchanged is copied as written, byte for
//!   byte. A changed one is written with upper-case column letters, its `$`
//!   flags and its qualifier as written.
//! - A reference wholly inside a deletion, or a cell an insertion moves past
//!   the grid, becomes `#REF!`, after its qualifier when it has one. An
//!   interval partly inside a deletion is cut; one an insertion grows or
//!   moves past the grid's edge is clipped to it, and one moved wholly past
//!   it becomes `#REF!`.
//! - Each span is repaired alone; the text between spans is copied.

// Until the write of P2 calls it, only the tests below do.
#![cfg_attr(not(feature = "rowcol"), allow(dead_code))]

use crate::shift::Moved;

use super::{
    Axis, Form, Kind, LAST_COLUMN, LAST_ROW, Qualifier, Reference, Sheets, Span, Unreadable, spans,
};

/// One insertion or deletion of `count` rows or columns at `at` (counted
/// from 1) on `axis`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shift {
    /// The axis the rows or columns are on.
    pub(crate) axis: Axis,
    /// The first row or column inserted or deleted, from 1.
    pub(crate) at: u32,
    /// How many are inserted or deleted, at least 1.
    pub(crate) count: u32,
    /// An insertion when true, a deletion when false.
    pub(crate) insert: bool,
}

/// What [`repair`] did to a formula.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Repaired {
    /// No reference changed: the caller keeps the input text.
    Unchanged,
    /// At least one reference changed.
    Changed {
        /// The repaired text.
        text: String,
        /// References moved, grown or cut, and written anew.
        changed: u32,
        /// References written as `#REF!`.
        removed: u32,
    },
}

/// What the rule does to one reference.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    /// Every component as it was.
    Unchanged,
    /// The new index of each component, in the order written.
    Moved(Vec<u32>),
    /// Wholly deleted, or moved wholly past the grid.
    Removed,
}

impl Shift {
    /// The last index on the shift's axis.
    fn limit(&self) -> u64 {
        u64::from(match self.axis {
            Axis::Column => LAST_COLUMN,
            Axis::Row => LAST_ROW,
        })
    }

    /// Where the index `i` goes, `None` when a deletion removes it. The
    /// answer may pass the grid.
    fn index(&self, i: u32) -> Option<u64> {
        crate::shift::index(self.insert, self.at, self.count, i)
    }

    /// What happens to the interval `[a, b]`, `a <= b`, by the one copy of
    /// the arithmetic (ruling B 3).
    fn interval(&self, a: u32, b: u32) -> Moved {
        crate::shift::interval(self.insert, self.at, self.count, a, b)
    }
}

/// The shift rule on one reference: a cell is an index on each axis, an
/// area an interval on each, whole columns an interval on the column axis
/// and whole rows one on the row axis. A component on the other axis is
/// untouched. An interval that covers the whole axis is left as written
/// (ruling H 1).
fn outcome(reference: &Reference, shift: &Shift) -> Outcome {
    let limit = shift.limit();
    let on_axis: Vec<usize> = (0..reference.components.len())
        .filter(|&i| reference.components[i].axis == shift.axis)
        .collect();
    let mut new: Vec<u32> = reference.components.iter().map(|c| c.index).collect();
    match (reference.form, on_axis.as_slice()) {
        (Form::Cell, &[i]) => match shift.index(new[i]) {
            Some(to) if to <= limit => new[i] = to as u32,
            _ => return Outcome::Removed,
        },
        (Form::Area | Form::Columns | Form::Rows, &[i, j]) => {
            // Written corners may be in either order; the lower takes the
            // interval's start.
            let (lo, hi) = if new[i] <= new[j] { (i, j) } else { (j, i) };
            // An interval over the whole axis means all of it, and still
            // does: left as written by an insertion and a deletion
            // (ruling H 1).
            if new[lo] == 1 && u64::from(new[hi]) == limit {
                return Outcome::Unchanged;
            }
            match shift.interval(new[lo], new[hi]) {
                Moved::Whole(a, b) | Moved::Changed(a, b) if a <= limit => {
                    new[lo] = a as u32;
                    new[hi] = b.min(limit) as u32;
                }
                _ => return Outcome::Removed,
            }
        }
        // Whole columns on a row shift, whole rows on a column shift.
        _ => return Outcome::Unchanged,
    }
    if reference
        .components
        .iter()
        .zip(&new)
        .all(|(c, &to)| c.index == to)
    {
        Outcome::Unchanged
    } else {
        Outcome::Moved(new)
    }
}

/// Whether a span with this qualifier names the shifted sheet `sheet`.
fn names_sheet(text: &str, qualifier: Option<&Qualifier>, sheet: &str, in_sheet: bool) -> bool {
    let Some(qualifier) = qualifier else {
        return in_sheet;
    };
    if qualifier.workbook.is_some() || qualifier.sheets != Sheets::One {
        return false;
    }
    let written = &text[qualifier.range.clone()];
    if qualifier.quoted {
        let inner = &written[1..written.len() - 1];
        inner.replace("''", "'").eq_ignore_ascii_case(sheet)
    } else {
        written.eq_ignore_ascii_case(sheet)
    }
}

/// Whether any reference of `formula` is qualified with the sheet `sheet`,
/// compared as [`repair`] compares it; an unqualified reference does not
/// count (a chart's series range, ruling C 4).
///
/// # Errors
///
/// [`Unreadable`] when [`spans`] cannot read the text.
pub(crate) fn names_sheet_in(formula: &str, sheet: &str) -> Result<bool, Unreadable> {
    Ok(spans(formula)?.iter().any(|span| {
        matches!(span.kind, Kind::Reference(_))
            && span.qualifier.is_some()
            && names_sheet(formula, span.qualifier.as_ref(), sheet, false)
    }))
}

/// A column's letters for its number from 1.
fn push_column(out: &mut String, mut index: u32) {
    let mut letters = [0u8; 3];
    let mut at = letters.len();
    while index > 0 {
        index -= 1;
        at -= 1;
        letters[at] = b'A' + (index % 26) as u8;
        index /= 26;
    }
    for &b in &letters[at..] {
        out.push(char::from(b));
    }
}

/// A moved reference written anew: each component with its `$`, columns in
/// upper case, `:` between an area's corners and between whole columns or
/// rows.
fn push_reference(out: &mut String, reference: &Reference, new: &[u32]) {
    // The index of the component the `:` is written before, if any.
    let colon = match reference.form {
        Form::Cell => None,
        Form::Area => Some(2),
        Form::Columns | Form::Rows => Some(1),
    };
    for (n, (component, &index)) in reference.components.iter().zip(new).enumerate() {
        if colon == Some(n) {
            out.push(':');
        }
        if component.absolute {
            out.push('$');
        }
        match component.axis {
            Axis::Column => push_column(out, index),
            Axis::Row => out.push_str(&index.to_string()),
        }
    }
}

/// A formula's text repaired for one shift.
///
/// `sheet` is the shifted sheet's name as the workbook part holds it, and
/// `in_sheet` whether the formula is a cell or rule formula of that sheet. A
/// reference names the shifted sheet when it has no qualifier and
/// `in_sheet` is true, or when its qualifier names one sheet, of no other
/// workbook, whose name equals `sheet` without regard to ASCII case once a
/// quoted name's doubled quotes are undone. Every other span is copied as
/// written: a sheet range, an external workbook, a deleted sheet's
/// qualifier, a structured reference, a name, a function's name and text.
///
/// # Errors
///
/// [`Unreadable`] when [`spans`] cannot read the text.
pub(crate) fn repair(
    formula: &str,
    shift: &Shift,
    sheet: &str,
    in_sheet: bool,
) -> Result<Repaired, Unreadable> {
    let mut ranges = 0;
    repair_counting(formula, shift, sheet, in_sheet, &mut ranges)
}

/// [`repair`], adding to `ranges` the references the text qualifies with a
/// sheet range, which are left as written (the report's count, ruling C 4).
///
/// # Errors
///
/// As [`repair`].
pub(crate) fn repair_counting(
    formula: &str,
    shift: &Shift,
    sheet: &str,
    in_sheet: bool,
    ranges: &mut u64,
) -> Result<Repaired, Unreadable> {
    // The caller refuses any other shift before it gets here (ruling B 4).
    debug_assert!(
        shift.at >= 1 && shift.count >= 1,
        "a shift from 1, of at least 1"
    );
    let mut out = String::new();
    let (mut changed, mut removed) = (0u32, 0u32);
    let mut copied = 0;
    for span in spans(formula)? {
        let Kind::Reference(reference) = &span.kind else {
            continue;
        };
        if span
            .qualifier
            .as_ref()
            .is_some_and(|q| q.sheets == Sheets::Range)
        {
            *ranges += 1;
        }
        if !names_sheet(formula, span.qualifier.as_ref(), sheet, in_sheet) {
            continue;
        }
        let moved = match outcome(reference, shift) {
            Outcome::Unchanged => continue,
            Outcome::Moved(new) => Some(new),
            Outcome::Removed => None,
        };
        let body = span
            .qualifier
            .as_ref()
            .map_or(span.range.start, |q| q.range.end + 1);
        out.push_str(&formula[copied..body]);
        if let Some(new) = moved {
            push_reference(&mut out, reference, &new);
            changed += 1;
        } else {
            out.push_str("#REF!");
            removed += 1;
        }
        copied = span.range.end;
    }
    if changed == 0 && removed == 0 {
        return Ok(Repaired::Unchanged);
    }
    out.push_str(&formula[copied..]);
    Ok(Repaired::Changed {
        text: out,
        changed,
        removed,
    })
}

/// What [`rename_qualifiers`] or [`remove_qualifiers`] did to a formula
/// (`specs/0056-reference-repair-sheets.md`, P1).
#[derive(Clone, Debug, PartialEq, Eq)]
// Until the write of P2 calls the two rules, only the tests below do.
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
pub(crate) enum Requalified {
    /// No qualifier changed: the caller keeps the input text.
    Unchanged,
    /// At least one qualifier changed.
    Changed {
        /// The new text.
        text: String,
        /// Qualifiers rewritten.
        qualifiers: u32,
    },
}

/// Whether a rename writes the sheet name `name` bare (`specs/0056`, "The
/// rule on a rename", narrowed by ruling A 1). All of these must hold:
///
/// - the lexer reads `<name>!A1` as one reference whose unquoted qualifier
///   is the whole name, one sheet of no other workbook;
/// - every character is `_` or alphanumeric by [`char::is_alphanumeric`],
///   and the first is not numeric;
/// - it is not one to three ASCII letters followed only by ASCII digits
///   ([`reads_as_a1`]);
/// - it is not an R1C1 form ([`reads_as_r1c1`]);
/// - without regard to ASCII case it is not `TRUE` or `FALSE`.
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
fn bare(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if first.is_numeric()
        || !name.chars().all(|c| c == '_' || c.is_alphanumeric())
        || reads_as_a1(name)
        || reads_as_r1c1(name)
        || name.eq_ignore_ascii_case("TRUE")
        || name.eq_ignore_ascii_case("FALSE")
    {
        return false;
    }
    let probe = format!("{name}!A1");
    let Ok(spans) = spans(&probe) else {
        return false;
    };
    matches!(
        spans.as_slice(),
        [Span {
            range,
            qualifier: Some(Qualifier {
                range: written,
                quoted: false,
                workbook: None,
                sheets: Sheets::One,
            }),
            kind: Kind::Reference(_),
        }] if *range == (0..probe.len()) && *written == (0..name.len())
    )
}

/// Whether `name` is one to three ASCII letters followed by one or more
/// ASCII digits and nothing else (`A1`, `XFD1`, `ZZZ99999999`), whatever
/// the grid (ruling A 1 as ruling B reads it). Letters alone, as `Q` or
/// `Tax`, do not.
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
fn reads_as_a1(name: &str) -> bool {
    let bytes = name.as_bytes();
    let letters = bytes.iter().take_while(|b| b.is_ascii_alphabetic()).count();
    (1..=3).contains(&letters)
        && bytes.len() > letters
        && bytes[letters..].iter().all(u8::is_ascii_digit)
}

/// Whether `name`, without regard to ASCII case, is an R1C1 form (ruling A
/// 1): `R`, `C` or `RC`; `R` or `C` followed only by digits; `R`, digits,
/// `C` and digits or nothing; `RC` and digits. Together: `R`, digits or
/// none, then `C` and digits or none, or nothing more; or `C` and digits
/// or none.
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
fn reads_as_r1c1(name: &str) -> bool {
    let bytes = name.as_bytes();
    let digits = |from: usize| {
        from + bytes[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let end = match bytes.first().map(u8::to_ascii_uppercase) {
        Some(b'R') => {
            let i = digits(1);
            if bytes.get(i).map(u8::to_ascii_uppercase) == Some(b'C') {
                digits(i + 1)
            } else {
                i
            }
        }
        Some(b'C') => digits(1),
        _ => return false,
    };
    end == bytes.len()
}

/// A sheet's name as a qualifier writes it: bare when [`bare`] says so,
/// otherwise between apostrophes with each apostrophe in it doubled, so a
/// name that reads as a cell reference, an R1C1 reference or a boolean, or
/// holds a character other than `_` or an alphanumeric one, is quoted.
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
fn qualifier_text(name: &str) -> String {
    if bare(name) {
        name.to_owned()
    } else {
        format!("'{}'", name.replace('\'', "''"))
    }
}

/// Each qualifier of `formula` that names the sheet `sheet`, as [`repair`]
/// compares it, replaced with `with`; every other byte copied as written.
/// Each reference qualified with a sheet range is counted in `ranges`, as
/// [`repair_counting`] counts them (ruling A 6).
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
fn requalify(
    formula: &str,
    sheet: &str,
    with: &str,
    ranges: &mut u64,
) -> Result<Requalified, Unreadable> {
    let mut out = String::new();
    let mut qualifiers = 0u32;
    let mut copied = 0;
    for span in spans(formula)? {
        let Some(qualifier) = span.qualifier.as_ref() else {
            continue;
        };
        if matches!(span.kind, Kind::Reference(_)) && qualifier.sheets == Sheets::Range {
            *ranges += 1;
        }
        if !names_sheet(formula, Some(qualifier), sheet, false) {
            continue;
        }
        if formula[qualifier.range.clone()] == *with {
            continue;
        }
        out.push_str(&formula[copied..qualifier.range.start]);
        out.push_str(with);
        copied = qualifier.range.end;
        qualifiers += 1;
    }
    if qualifiers == 0 {
        return Ok(Requalified::Unchanged);
    }
    out.push_str(&formula[copied..]);
    Ok(Requalified::Changed {
        text: out,
        qualifiers,
    })
}

/// A formula's text after the sheet `old` is renamed `new`
/// (`specs/0056-reference-repair-sheets.md`, "The rule on a rename").
///
/// A qualifier names the renamed sheet when it names one sheet, of no other
/// workbook, whose name equals `old` without regard to ASCII case once a
/// quoted name's doubled quotes are undone; it is rewritten to `new`.
/// `new` is written bare when [`bare`] holds (the lexer reads `<new>!A1` as
/// one reference whose unquoted qualifier is the whole name, the name is
/// `_` and alphanumeric characters not starting with a numeric one, and it
/// reads as no A1 or R1C1 reference and no boolean; ruling A 1), and
/// otherwise between apostrophes with each apostrophe doubled. The
/// qualifier of any span is read so, a reference's, a name's, a function's,
/// a structured reference's or an error literal's.
/// Everything else is copied byte for byte: an unqualified span, a sheet
/// range, an external workbook's qualifier, a deleted sheet's, the text
/// after each `!`, and all text. A qualifier already written as the rule
/// would write it is neither rewritten nor counted: the count is of
/// qualifiers whose bytes changed (ruling A 5).
///
/// # Errors
///
/// [`Unreadable`] when [`spans`] cannot read the text.
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
pub(crate) fn rename_qualifiers(
    formula: &str,
    old: &str,
    new: &str,
) -> Result<Requalified, Unreadable> {
    rename_qualifiers_counting(formula, old, new, &mut 0)
}

/// [`rename_qualifiers`], and each reference qualified with a sheet range
/// counted in `ranges`, as [`repair_counting`] counts them: every one the
/// text holds, since a sheet range's members are not known from the text
/// (ruling A 6).
///
/// # Errors
///
/// As [`rename_qualifiers`].
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
pub(crate) fn rename_qualifiers_counting(
    formula: &str,
    old: &str,
    new: &str,
    ranges: &mut u64,
) -> Result<Requalified, Unreadable> {
    requalify(formula, old, &qualifier_text(new), ranges)
}

/// A formula's text after the sheet `removed` is removed
/// (`specs/0056-reference-repair-sheets.md`, "The rule on a removal", as
/// `specs/0058-excel-check-and-release-0-2-0.md` rulings H 3 and I 1 and 2
/// supersede it), `order` being the workbook's worksheets in tab order,
/// the removed one among them:
///
/// - a span qualified with the removed sheet alone, read as
///   [`rename_qualifiers`] reads one, becomes `#REF!` whole, qualifier,
///   `!` and what follows together: a reference whatever its form, a
///   name, a call's name, a structured reference, an error literal;
/// - a span qualified with a sheet range whose ends are both in `order`:
///   with the removed sheet strictly between the ends, or at neither end,
///   it is left; with both ends the removed sheet it becomes `#REF!`
///   whole; with one end the removed sheet, that end moves to the
///   neighbouring worksheet toward the other end, and when the two ends
///   then name one sheet the qualifier is that sheet alone. The new
///   qualifier is written as [`range_text`] writes it and the text after
///   its `!` is copied;
/// - everything else is copied byte for byte: a range with an end not in
///   `order`, an external workbook's qualifier, a deleted sheet's, an
///   unqualified span, and all text.
///
/// # Errors
///
/// [`Unreadable`] when [`spans`] cannot read the text.
#[cfg(test)]
pub(crate) fn remove_qualifiers(
    formula: &str,
    removed: &str,
    order: &[&str],
) -> Result<Requalified, Unreadable> {
    remove_qualifiers_counting(formula, removed, order, &mut RangeCounts::default())
}

/// The sheet-range references a rule read and those a removal rewrote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
pub(crate) struct RangeCounts {
    /// References qualified with a sheet range, every one read.
    pub(crate) read: u64,
    /// Spans whose sheet range a removal rewrote: an end moved, or the
    /// whole span written `#REF!`.
    pub(crate) changed: u64,
}

/// [`remove_qualifiers`], with each reference qualified with a sheet range
/// counted in `ranges.read`, as [`rename_qualifiers_counting`] counts them,
/// and each span whose sheet range it rewrote in `ranges.changed`. The
/// count in [`Requalified::Changed`] is of the spans rewritten.
///
/// # Errors
///
/// As [`remove_qualifiers`].
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
pub(crate) fn remove_qualifiers_counting(
    formula: &str,
    removed: &str,
    order: &[&str],
    ranges: &mut RangeCounts,
) -> Result<Requalified, Unreadable> {
    let mut out = String::new();
    let mut rewritten = 0u32;
    let mut copied = 0;
    for span in spans(formula)? {
        let Some(qualifier) = span.qualifier.as_ref() else {
            continue;
        };
        if matches!(span.kind, Kind::Reference(_)) && qualifier.sheets == Sheets::Range {
            ranges.read += 1;
        }
        let (bytes, with) = if names_sheet(formula, Some(qualifier), removed, false) {
            (span.range.clone(), "#REF!".to_owned())
        } else if qualifier.sheets == Sheets::Range && qualifier.workbook.is_none() {
            match moved_range(formula, qualifier, removed, order) {
                None => continue,
                Some(Moved3d::Whole) => {
                    ranges.changed += 1;
                    (span.range.clone(), "#REF!".to_owned())
                }
                Some(Moved3d::Qualifier(text)) => {
                    ranges.changed += 1;
                    (qualifier.range.clone(), text)
                }
            }
        } else {
            continue;
        };
        out.push_str(&formula[copied..bytes.start]);
        out.push_str(&with);
        copied = bytes.end;
        rewritten += 1;
    }
    if rewritten == 0 {
        return Ok(Requalified::Unchanged);
    }
    out.push_str(&formula[copied..]);
    Ok(Requalified::Changed {
        text: out,
        qualifiers: rewritten,
    })
}

/// What a removal does to a sheet range's qualifier.
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
enum Moved3d {
    /// The span becomes `#REF!` whole.
    Whole,
    /// The qualifier becomes this text.
    Qualifier(String),
}

/// A sheet range's qualifier after `removed` is removed, or `None` when it
/// stays: see [`remove_qualifiers`]. Names are compared without regard to
/// ASCII case, a quoted qualifier's doubled quotes undone.
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
fn moved_range(
    formula: &str,
    qualifier: &Qualifier,
    removed: &str,
    order: &[&str],
) -> Option<Moved3d> {
    let written = &formula[qualifier.range.clone()];
    let inner = if qualifier.quoted {
        written[1..written.len() - 1].replace("''", "'")
    } else {
        written.to_owned()
    };
    let (first, last) = inner.split_once(':')?;
    let at = |name: &str| order.iter().position(|n| n.eq_ignore_ascii_case(name));
    let (a, b) = (at(first)?, at(last)?);
    let r = at(removed)?;
    match (a == r, b == r) {
        (true, true) => Some(Moved3d::Whole),
        (false, false) => None,
        (moving_first, _) => {
            let (moving, other) = if moving_first { (a, b) } else { (b, a) };
            let next = if other > moving {
                moving + 1
            } else {
                moving - 1
            };
            let other_text = if moving_first { last } else { first };
            if next == other {
                return Some(Moved3d::Qualifier(qualifier_text(other_text)));
            }
            let new = order[next];
            Some(Moved3d::Qualifier(if moving_first {
                range_text(new, other_text)
            } else {
                range_text(other_text, new)
            }))
        }
    }
}

/// A sheet range's qualifier as a removal writes it: `first:last` bare when
/// [`bare`] holds for both names, otherwise the pair between one pair of
/// apostrophes with each apostrophe in either name doubled.
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
fn range_text(first: &str, last: &str) -> String {
    if bare(first) && bare(last) {
        format!("{first}:{last}")
    } else {
        format!(
            "'{}:{}'",
            first.replace('\'', "''"),
            last.replace('\'', "''")
        )
    }
}

/// Whether the lexer reads `text` as one reference and nothing else: a
/// hyperlink's `location` the rename or removal reads
/// (`specs/0056-reference-repair-sheets.md`, "Where a rename is applied").
/// A name, a text the lexer cannot read, or anything more is not.
#[cfg_attr(not(any(test, feature = "rowcol")), allow(dead_code))]
pub(crate) fn reads_as_one_reference(text: &str) -> bool {
    matches!(
        spans(text).as_deref(),
        Ok([span]) if matches!(span.kind, Kind::Reference(_)) && span.range == (0..text.len())
    )
}

#[cfg(test)]
mod tests;
