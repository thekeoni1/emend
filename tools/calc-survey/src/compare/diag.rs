//! One round of diagnosis of P4's differences (`specs/0063` planning's
//! ruling M). Each answer is a counted key, printed under `diag.<set>.`
//! where the set is `part2` or `first`; nothing of a cell's content is
//! kept. The plain keys and their sums are not touched.
//!
//! - a. A computed error against a cached text: `a.error.<error>`; the
//!   count of area references (`a.areas.<n>`); for each, its shape
//!   (`cell` is not an area; `row`, `column`, `block`, `whole_columns`,
//!   `whole_rows`), whether the own row, the own column and the own cell
//!   are inside it, whether it names a sheet; whether the cell is an array
//!   formula (the cell reader's `t="array"`) and whether it carries the
//!   `cm` attribute (read from the raw part); and whether the cached text
//!   equals a text cell of the area other than the own cell, by place:
//!   `own_row` first, then `own_column`, then `neither`, else `no`; when no
//!   text cell equals it, whether a number cell's General text does
//!   (`a.cached_in_area.as_number.<place>`). Ruling N 5 adds three:
//!   whether the area's top-left cell is a text cell equal to the cached
//!   text (`a.cached_cell_top_left.yes` or `.no`), whether the area is
//!   exactly one of its sheet's `mergeCell` ranges (`a.merged_range.yes`,
//!   `.no`, or `.unknown` when the sheet's part was not read), and whether
//!   every cell of the area but the top-left is empty
//!   (`a.others_empty.yes` or `.no`).
//! - b. Every number difference: whether the computed number, rounded to
//!   the cached text's significant digits (half to even on the exact
//!   decimal, as Rust's `{:e}` rounds), prints as the cached number does
//!   at those digits (`b.equal_at_cached_digits.yes` or `.no`;
//!   `.no_digits` when the cached text has none, a zero, or is not a
//!   number's text).
//! - c. A computed boolean against a cached number:
//!   `c.boolean_number.<true|false>.yes` when the number is 1 for TRUE or
//!   0 for FALSE, else `.no`.
//! - d. The first set's number differences: `d.<functions>.<band>.<b>`,
//!   the listed functions the cell calls joined by `+` in name order, the
//!   gap's band (`computed_zero` or `cached_zero` when one side is 0, else
//!   the gap band without `gap.`) and b's answer.
//! - e. A number difference whose cell calls `COUNTIF`, for each call: the
//!   criterion's kind and operator (`e.criterion.<kind>.<op>`), the kinds
//!   of the criteria area's cells in use (`e.range.<kind>`, one count per
//!   cell, the cells in use as the caller gives them), the cell's computed
//!   less cached value (`e.computed_less_cached.<minus_n|plus_n|zero|
//!   non_integer>`), whether the cell is the call alone, and whether the
//!   number criteria rule before ruling I 2 (a text cell that reads as a
//!   number counted under `<`, `<=`, `>`, `>=`) gives the cached count:
//!   the computed value plus the text cells that rule adds equals the
//!   cached value (`e.p3_rule_gives_cached.yes`, `.no`, or
//!   `.not_applicable` for any other criterion).
//! - f. A number difference whose cell calls `SUBTOTAL`, for each call:
//!   the function number (`f.function.<n>`) and its set
//!   (`f.set.1_to_11`, `.101_to_111`, `.other`), the count of the area's
//!   rows the part marks hidden (`f.hidden_rows.<n>`), whether the sheet
//!   has an `autoFilter` element (`f.autofilter.yes` or `.no`), the count
//!   of the area's cells in use that hold a SUBTOTAL
//!   (`f.subtotal_cells.<n>`), and the gap's band (`f.band.<band>`).
//!   Ruling O 1 adds, for every `SUBTOTAL` call whose areas hold a hidden
//!   row whatever its outcome, `f.filter_criterion` and
//!   `f.hidden_row_is_filter_first` ([`filter`]).
//!
//! A call's arguments are split in the text at the commas outside
//! quotes, parentheses and braces; an argument is evaluated alone with the
//! cell's own caller. An area's bounds are its reference's rows and
//! columns as written, a whole column's rows being 1 to the last row, and
//! its cells are read up to the sheet's last row and column in use.

use std::collections::{BTreeSet, HashSet};

use emend::refs::{self, Axis, Form, Kind, Sheets};
use emend_calc::eval::{self, area};
use emend_calc::parser;
use emend_calc::value::{self, Value, text_to_number};

use super::{Book, Cached, Caller, Candidate, gap_band, key};
use crate::analyse::{Counts, add};

/// What a sheet's raw part says that the cell reader does not give.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Raw {
    /// The rows marked `hidden="1"` or `hidden="true"`.
    pub hidden: BTreeSet<u32>,
    /// Whether the part holds an `autoFilter` element.
    pub autofilter: bool,
    /// The first and last row of the first `autoFilter` element's `ref`.
    pub filter_rows: Option<(u32, u32)>,
    /// Whether the first `autoFilter` element holds a `filterColumn`.
    pub filter_criterion: bool,
    /// The `mergeCell` ranges: first row, first column, last row, last
    /// column.
    pub merged: HashSet<(u32, u32, u32, u32)>,
    /// The cells, by row and column, that carry a `cm` attribute.
    pub cm: HashSet<(u32, u32)>,
}

/// Reads a sheet part's `row`, `c` and `mergeCell` start tags and its `autoFilter`
/// element, by local name; comments are skipped whole.
pub(super) fn raw(xml: &[u8]) -> Raw {
    let mut out = Raw::default();
    let mut i = 0;
    // Inside the first autoFilter element, which is not empty.
    let (mut in_filter, mut filters) = (false, 0u32);
    while let Some(at) = xml[i..].iter().position(|b| *b == b'<') {
        let start = i + at + 1;
        if xml[start..].starts_with(b"!--") {
            match find(&xml[start..], b"-->") {
                Some(end) => {
                    i = start + end + 3;
                    continue;
                }
                None => break,
            }
        }
        if xml.get(start) == Some(&b'/') {
            let close = &xml[start + 1..];
            let len = close.iter().position(|b| *b == b'>').unwrap_or(close.len());
            let name = &close[..len];
            if name.rsplit(|b| *b == b':').next() == Some(b"autoFilter".as_slice()) {
                in_filter = false;
            }
            i = start;
            continue;
        }
        if matches!(xml.get(start), Some(b'?' | b'!') | None) {
            i = start;
            continue;
        }
        let name_end = xml[start..]
            .iter()
            .position(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/')
            .map_or(xml.len(), |p| start + p);
        let name = &xml[start..name_end];
        let local = name.rsplit(|b| *b == b':').next().unwrap_or(name);
        let mut j = name_end;
        let mut quote = None;
        while j < xml.len() {
            let b = xml[j];
            match quote {
                Some(q) if b == q => quote = None,
                Some(_) => {}
                None if b == b'"' || b == b'\'' => quote = Some(b),
                None if b == b'>' => break,
                None => {}
            }
            j += 1;
        }
        let attrs = &xml[name_end..j];
        match local {
            b"row" => {
                let row = attr(attrs, b"r").and_then(|r| std::str::from_utf8(r).ok()?.parse().ok());
                if let Some(row) = row
                    && matches!(attr(attrs, b"hidden"), Some(b"1" | b"true"))
                {
                    out.hidden.insert(row);
                }
            }
            b"c" => {
                if attr(attrs, b"cm").is_some()
                    && let Some(at) = attr(attrs, b"r").and_then(cell_ref)
                {
                    out.cm.insert(at);
                }
            }
            b"filterColumn" if in_filter => out.filter_criterion = true,
            b"autoFilter" => {
                filters += 1;
                in_filter = filters == 1 && attrs.last() != Some(&b'/');
                out.autofilter = true;
                if out.filter_rows.is_none()
                    && let Some((r1, _, r2, _)) = attr(attrs, b"ref").and_then(range_ref)
                {
                    out.filter_rows = Some((r1, r2));
                }
            }
            b"mergeCell" => {
                if let Some(range) = attr(attrs, b"ref").and_then(range_ref) {
                    out.merged.insert(range);
                }
            }
            _ => {}
        }
        i = j;
    }
    out
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// An attribute's value in a start tag's attribute text, by its exact
/// name (a prefixed name does not match).
fn attr<'a>(attrs: &'a [u8], name: &[u8]) -> Option<&'a [u8]> {
    let mut from = 0;
    while let Some(p) = find(&attrs[from..], name) {
        let at = from + p;
        from = at + 1;
        if at == 0 || !attrs[at - 1].is_ascii_whitespace() {
            continue;
        }
        let mut k = at + name.len();
        while attrs.get(k).is_some_and(u8::is_ascii_whitespace) {
            k += 1;
        }
        if attrs.get(k) != Some(&b'=') {
            continue;
        }
        k += 1;
        while attrs.get(k).is_some_and(u8::is_ascii_whitespace) {
            k += 1;
        }
        let q = *attrs.get(k)?;
        if q != b'"' && q != b'\'' {
            continue;
        }
        let len = attrs[k + 1..].iter().position(|b| *b == q)?;
        return Some(&attrs[k + 1..k + 1 + len]);
    }
    None
}

/// A range's first row, first column, last row and last column, as
/// `B2:C5` gives (2, 2, 5, 3); one cell is a range of one.
fn range_ref(r: &[u8]) -> Option<(u32, u32, u32, u32)> {
    let mut parts = r.splitn(2, |b| *b == b':');
    let a = cell_ref(parts.next()?)?;
    let b = match parts.next() {
        Some(p) => cell_ref(p)?,
        None => a,
    };
    Some((a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)))
}

/// A cell reference's row and column, as `B12` gives (12, 2).
fn cell_ref(r: &[u8]) -> Option<(u32, u32)> {
    let letters = r.iter().take_while(|b| b.is_ascii_uppercase()).count();
    if letters == 0 || letters == r.len() || !r[letters..].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let mut column: u32 = 0;
    for b in &r[..letters] {
        column = column
            .checked_mul(26)?
            .checked_add(u32::from(b - b'A' + 1))?;
    }
    let row = std::str::from_utf8(&r[letters..]).ok()?.parse().ok()?;
    Some((row, column))
}

/// One A1 reference's bounds as written.
struct Bounds {
    /// The sheet by name in lower case; `None` for the own sheet;
    /// `Some(None)` for a sheet the caller cannot read.
    sheet: Option<Option<String>>,
    qualified: bool,
    form: Form,
    rows: (u32, u32),
    columns: (u32, u32),
}

impl Bounds {
    fn shape(&self) -> &'static str {
        if self.form == Form::Columns {
            "whole_columns"
        } else if self.form == Form::Rows {
            "whole_rows"
        } else if self.rows.0 == self.rows.1 && self.columns.0 == self.columns.1 {
            "cell"
        } else if self.rows.0 == self.rows.1 {
            "row"
        } else if self.columns.0 == self.columns.1 {
            "column"
        } else {
            "block"
        }
    }

    /// The sheet's name in lower case, the own sheet's when none is named.
    fn sheet_name<'a>(&'a self, own: &'a str) -> Option<&'a str> {
        match &self.sheet {
            None => Some(own),
            Some(Some(name)) => Some(name),
            Some(None) => None,
        }
    }

    /// Calls `f` with each cell's place and stored value, the rows and
    /// columns cut at the sheet's last in use.
    fn each(
        &self,
        values: &Book,
        own: &str,
        mut f: impl FnMut((u32, u32), Option<&super::Stored>),
    ) {
        let Some(name) = self.sheet_name(own) else {
            return;
        };
        let (last_row, last_column) = values.used.get(name).copied().unwrap_or((0, 0));
        let cells = values.sheets.get(name);
        for row in self.rows.0..=self.rows.1.min(last_row) {
            for column in self.columns.0..=self.columns.1.min(last_column) {
                f((row, column), cells.and_then(|s| s.get(&(row, column))));
            }
        }
    }
}

/// Each A1 reference of a text.
fn references(text: &str) -> Vec<Bounds> {
    let Ok(spans) = refs::spans(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for span in spans {
        let Kind::Reference(reference) = &span.kind else {
            continue;
        };
        let bounds = |axis: Axis, max: u32| {
            let v: Vec<u32> = reference
                .components
                .iter()
                .filter(|c| c.axis == axis)
                .map(|c| c.index)
                .collect();
            match (v.iter().min(), v.iter().max()) {
                (Some(a), Some(b)) => (*a, *b),
                _ => (1, max),
            }
        };
        let sheet = span.qualifier.as_ref().map(|q| {
            if q.workbook.is_some() || q.sheets != Sheets::One {
                return None;
            }
            let written = &text[q.range.clone()];
            let name = written
                .strip_prefix('\'')
                .and_then(|n| n.strip_suffix('\''))
                .map_or_else(|| written.to_string(), |n| n.replace("''", "'"));
            Some(name.to_lowercase())
        });
        out.push(Bounds {
            qualified: span.qualifier.is_some(),
            sheet,
            form: reference.form,
            rows: bounds(Axis::Row, area::MAX_ROW),
            columns: bounds(Axis::Column, area::MAX_COLUMN),
        });
    }
    out
}

/// Each call of `name` in a text: its arguments' texts, and whether the
/// call is the whole text.
fn calls<'t>(text: &'t str, name: &str) -> Vec<(Vec<&'t str>, bool)> {
    let Ok(spans) = refs::spans(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for span in spans {
        if span.kind != Kind::Function || !text[span.range.clone()].eq_ignore_ascii_case(name) {
            continue;
        }
        let open = span.range.end;
        if text.as_bytes().get(open) != Some(&b'(') {
            continue;
        }
        let mut args = Vec::new();
        let (mut depth, mut string, mut sheet) = (0u32, false, false);
        let mut start = open + 1;
        for (i, ch) in text[open + 1..].char_indices() {
            let at = open + 1 + i;
            match ch {
                '"' if !sheet => string = !string,
                '\'' if !string => sheet = !sheet,
                _ if string || sheet => {}
                '(' | '{' => depth += 1,
                ')' if depth == 0 => {
                    args.push(&text[start..at]);
                    let whole = text[..span.range.start].trim().is_empty()
                        && text[at + 1..].trim().is_empty();
                    out.push((args, whole));
                    break;
                }
                ')' | '}' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    args.push(&text[start..at]);
                    start = at + 1;
                }
                _ => {}
            }
        }
    }
    out
}

/// An argument's value, evaluated alone with the cell's caller.
fn argument(text: &str, c: &Candidate, values: &Book) -> Option<Value> {
    let formula = parser::parse(text.trim()).ok()?;
    let mut caller = Caller {
        book: values,
        own: &c.own,
        at: c.at,
        refused: None,
        magnitude: 0.0,
        formula_precedent: false,
        fewest: None,
        most: None,
    };
    eval::evaluate(&formula, &mut caller).ok()
}

fn yes(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

/// The band of d and f.
fn band(computed: f64, cached: f64) -> &'static str {
    if computed == 0.0 {
        "computed_zero"
    } else if cached == 0.0 {
        "cached_zero"
    } else {
        let gap = (computed - cached).abs() / computed.abs().max(cached.abs());
        gap_band(gap).trim_start_matches("gap.")
    }
}

/// A stored value's kind for e: `text_number` for a text that reads as a
/// number.
fn cell_kind(v: Option<&Cached>) -> &'static str {
    match v {
        None | Some(Ok(Value::Empty)) => "empty",
        Some(Ok(Value::Number(_))) => "number",
        Some(Ok(Value::Text(t))) if text_to_number(t).is_some() => "text_number",
        Some(Ok(Value::Text(_))) => "text",
        Some(Ok(Value::Boolean(_))) => "boolean",
        Some(Ok(Value::Error(_))) => "error",
        Some(_) => "other",
    }
}

/// A criterion text's operator key and the rest.
fn operator(t: &str) -> (&'static str, &str) {
    for (written, k) in [
        ("<=", "le"),
        (">=", "ge"),
        ("<>", "ne"),
        ("<", "lt"),
        (">", "gt"),
        ("=", "eq"),
    ] {
        if let Some(rest) = t.strip_prefix(written) {
            return (k, rest);
        }
    }
    ("none", t)
}

/// The diagnosis of one evaluated cell, its keys added to `d`.
pub(super) fn cell(
    c: &Candidate,
    text: &str,
    computed: &Value,
    values: &Book,
    first: bool,
    d: &mut Counts,
) {
    match (computed, &c.value) {
        (Value::Error(e), Ok(Value::Text(t))) => error_text(c, text, *e, t, values, d),
        (Value::Boolean(b), Ok(Value::Number(x))) => {
            let one = if *b { 1.0 } else { 0.0 };
            add(d, &format!("c.boolean_number.{b}.{}", yes(*x == one)), 1);
        }
        (Value::Number(cv), Ok(Value::Number(x)))
            if cv != x && format!("{cv:.14e}") != format!("{x:.14e}") =>
        {
            number(c, text, *cv, *x, values, first, d);
        }
        _ => {}
    }
    if c.functions.contains("SUBTOTAL") {
        for (args, _) in calls(text, "SUBTOTAL") {
            filter(c, &args, values, d);
        }
    }
}

/// Ruling O 1: for a `SUBTOTAL` call whose areas hold a hidden row,
/// whatever its outcome, whether its sheet's first `autoFilter` holds a
/// `filterColumn` (`f.filter_criterion`) and whether a hidden row of its
/// areas is the filter's first row (`f.hidden_row_is_filter_first`).
fn filter(c: &Candidate, args: &[&str], values: &Book, d: &mut Counts) {
    let mut seen: Option<(bool, bool)> = None;
    for arg in args.iter().skip(1) {
        for b in references(arg) {
            let Some(raw) = b.sheet_name(&c.own).and_then(|s| values.raw.get(s)) else {
                continue;
            };
            let mut hidden = raw.hidden.range(b.rows.0..=b.rows.1).peekable();
            if hidden.peek().is_none() {
                continue;
            }
            let first_row = raw.filter_rows.map(|(f, _)| f);
            let is_first = hidden.any(|r| Some(*r) == first_row);
            let (criterion, any_first) = seen.unwrap_or((false, false));
            seen = Some((criterion || raw.filter_criterion, any_first || is_first));
        }
    }
    if let Some((criterion, first)) = seen {
        add(d, &format!("f.filter_criterion.{}", yes(criterion)), 1);
        add(
            d,
            &format!("f.hidden_row_is_filter_first.{}", yes(first)),
            1,
        );
    }
}

fn error_text(
    c: &Candidate,
    text: &str,
    e: value::ErrorValue,
    t: &str,
    values: &Book,
    d: &mut Counts,
) {
    add(d, &format!("a.error.{}", key(e)), 1);
    let areas: Vec<Bounds> = references(text)
        .into_iter()
        .filter(|b| b.shape() != "cell")
        .collect();
    add(d, &format!("a.areas.{}", areas.len()), 1);
    for b in &areas {
        let own_sheet = b.sheet_name(&c.own) == Some(c.own.as_str());
        let row_in = (b.rows.0..=b.rows.1).contains(&c.at.0);
        let column_in = (b.columns.0..=b.columns.1).contains(&c.at.1);
        add(d, &format!("a.shape.{}", b.shape()), 1);
        add(
            d,
            &format!("a.own_row_inside.{}", yes(own_sheet && row_in)),
            1,
        );
        add(
            d,
            &format!("a.own_column_inside.{}", yes(own_sheet && column_in)),
            1,
        );
        add(
            d,
            &format!(
                "a.own_cell_inside.{}",
                yes(own_sheet && row_in && column_in)
            ),
            1,
        );
        add(d, &format!("a.qualified.{}", yes(b.qualified)), 1);
        // The best place of a text cell, then of a number cell, that
        // equals the cached text: 0 own row, 1 own column, 2 neither.
        let (mut as_text, mut as_number) = (None::<u8>, None::<u8>);
        let top_left = (b.rows.0, b.columns.0);
        let (mut top_left_equal, mut others_empty) = (false, true);
        b.each(values, &c.own, |at, stored| {
            let v = stored.map(|s| &s.value);
            if at == top_left {
                top_left_equal = matches!(v, Some(Ok(Value::Text(x))) if x == t);
            } else if !matches!(v, None | Some(Ok(Value::Empty))) {
                others_empty = false;
            }
            if own_sheet && at == c.at {
                return;
            }
            let place = if own_sheet && at.0 == c.at.0 {
                0
            } else if own_sheet && at.1 == c.at.1 {
                1
            } else {
                2
            };
            match stored.map(|s| &s.value) {
                Some(Ok(Value::Text(v))) if v == t => {
                    as_text = Some(as_text.map_or(place, |p| p.min(place)));
                }
                Some(Ok(Value::Number(n))) if value::general(*n) == t => {
                    as_number = Some(as_number.map_or(place, |p| p.min(place)));
                }
                _ => {}
            }
        });
        let name = |p: Option<u8>| match p {
            Some(0) => "own_row",
            Some(1) => "own_column",
            Some(_) => "neither",
            None => "no",
        };
        add(d, &format!("a.cached_in_area.{}", name(as_text)), 1);
        if as_text.is_none() {
            add(
                d,
                &format!("a.cached_in_area.as_number.{}", name(as_number)),
                1,
            );
        }
        add(
            d,
            &format!("a.cached_cell_top_left.{}", yes(top_left_equal)),
            1,
        );
        let merged = match b.sheet_name(&c.own).and_then(|s| values.raw.get(s)) {
            Some(raw) => yes(raw
                .merged
                .contains(&(b.rows.0, b.columns.0, b.rows.1, b.columns.1))),
            None => "unknown",
        };
        add(d, &format!("a.merged_range.{merged}"), 1);
        add(d, &format!("a.others_empty.{}", yes(others_empty)), 1);
    }
    add(d, &format!("a.array.{}", yes(c.array)), 1);
    let cm = match values.raw.get(&c.own) {
        Some(raw) => yes(raw.cm.contains(&c.at)),
        None => "unknown",
    };
    add(d, &format!("a.cm.{cm}"), 1);
}

fn number(c: &Candidate, text: &str, cv: f64, x: f64, values: &Book, first: bool, d: &mut Counts) {
    let b = match c.digits {
        Some(n) if n > 0 => {
            let p = usize::from(n - 1);
            yes(format!("{cv:.p$e}") == format!("{x:.p$e}"))
        }
        _ => "no_digits",
    };
    add(d, &format!("b.equal_at_cached_digits.{b}"), 1);
    let band = band(cv, x);
    if first {
        let functions: Vec<&str> = c.functions.iter().map(String::as_str).collect();
        add(d, &format!("d.{}.{band}.{b}", functions.join("+")), 1);
    }
    let less = cv - x;
    let less = if less == 0.0 {
        "zero".to_string()
    } else if less.fract() != 0.0 || less.abs() > 1e15 {
        "non_integer".to_string()
    } else if less < 0.0 {
        format!("minus_{}", -less as u64)
    } else {
        format!("plus_{}", less as u64)
    };
    if c.functions.contains("COUNTIF") {
        for (args, whole) in calls(text, "COUNTIF") {
            countif(c, &args, whole, cv, x, &less, values, d);
        }
    }
    if c.functions.contains("SUBTOTAL") {
        for (args, _) in calls(text, "SUBTOTAL") {
            subtotal(c, &args, band, values, d);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn countif(
    c: &Candidate,
    args: &[&str],
    whole: bool,
    cv: f64,
    x: f64,
    less: &str,
    values: &Book,
    d: &mut Counts,
) {
    add(d, &format!("e.cell_is_the_call.{}", yes(whole)), 1);
    add(d, &format!("e.computed_less_cached.{less}"), 1);
    let criterion = args.get(1).and_then(|a| argument(a, c, values));
    let (kind, op, n) = match &criterion {
        None => ("unread", "none", None),
        Some(Value::Number(n)) => ("number", "none", Some(*n)),
        Some(Value::Boolean(_)) => ("boolean", "none", None),
        Some(Value::Empty) => ("empty", "none", None),
        Some(Value::Error(_)) => ("error", "none", None),
        Some(Value::Text(t)) => {
            let (op, rest) = operator(t);
            match text_to_number(rest) {
                Some(n) => ("number_text", op, Some(n)),
                None if rest.eq_ignore_ascii_case("TRUE") || rest.eq_ignore_ascii_case("FALSE") => {
                    ("boolean_text", op, None)
                }
                None if rest.is_empty() => ("empty_text", op, None),
                None => ("text", op, None),
            }
        }
        Some(_) => ("other", "none", None),
    };
    add(d, &format!("e.criterion.{kind}.{op}"), 1);
    let range = args.first().map(|a| references(a)).unwrap_or_default();
    if range.len() != 1 {
        add(d, "e.range.not_one_reference", 1);
        add(d, "e.p3_rule_gives_cached.not_applicable", 1);
        return;
    }
    let mut extra: u64 = 0;
    let ordering = matches!(op, "lt" | "le" | "gt" | "ge");
    range[0].each(values, &c.own, |_, stored| {
        let v = stored.map(|s| &s.value);
        add(d, &format!("e.range.{}", cell_kind(v)), 1);
        if let (Some(n), true, Some(Ok(Value::Text(t)))) = (n, ordering, v)
            && let Some(m) = text_to_number(t)
        {
            let counted = match op {
                "lt" => m < n,
                "le" => m <= n,
                "gt" => m > n,
                _ => m >= n,
            };
            extra += u64::from(counted);
        }
    });
    let answer = if n.is_some() && ordering {
        add(d, &format!("e.p3_rule_extra.{extra}"), 1);
        yes(cv + extra as f64 == x)
    } else {
        "not_applicable"
    };
    add(d, &format!("e.p3_rule_gives_cached.{answer}"), 1);
}

fn subtotal(c: &Candidate, args: &[&str], band: &str, values: &Book, d: &mut Counts) {
    add(d, &format!("f.band.{band}"), 1);
    let number = args.first().and_then(|a| argument(a, c, values));
    let (n, set) = match number {
        Some(Value::Number(n)) if n.fract() == 0.0 && (1.0..=111.0).contains(&n) => {
            let n = n as u32;
            let set = match n {
                1..=11 => "1_to_11",
                101..=111 => "101_to_111",
                _ => "other",
            };
            (n.to_string(), set)
        }
        _ => ("other".to_string(), "other"),
    };
    add(d, &format!("f.function.{n}"), 1);
    add(d, &format!("f.set.{set}"), 1);
    let autofilter = match values.raw.get(&c.own) {
        Some(raw) => yes(raw.autofilter),
        None => "unknown",
    };
    add(d, &format!("f.autofilter.{autofilter}"), 1);
    let (mut hidden, mut holding) = (0u64, 0u64);
    for arg in args.iter().skip(1) {
        for b in references(arg) {
            if let Some(raw) = b.sheet_name(&c.own).and_then(|s| values.raw.get(s)) {
                hidden += raw.hidden.range(b.rows.0..=b.rows.1).count() as u64;
            }
            b.each(values, &c.own, |_, stored| {
                holding += u64::from(stored.is_some_and(|s| s.subtotal));
            });
        }
    }
    add(d, &format!("f.hidden_rows.{hidden}"), 1);
    add(d, &format!("f.subtotal_cells.{holding}"), 1);
}
