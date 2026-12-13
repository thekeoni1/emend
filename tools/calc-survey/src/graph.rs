//! The survey for part 5 (`specs/0065-calc-recalculation.md`, "The survey
//! for part 5 (P1)", planning's ruling A): defined names, table spans, the
//! graph over every formula cell, and the once-volatile cells, counts
//! alone, by workbook id and in total (`--graph`).
//!
//! The graph here is the tool's own, built to count (ruling A 4); the
//! crate's graph is P3's. Nothing of a name, a table name, a column name, a
//! sheet name, a formula text or a value is printed or kept in a key: a form
//! or a name text outside the listed kinds goes under one `other` key
//! (ruling A 3).
//!
//! # Defined names
//!
//! Each `<definedName>`, by scope (`name.scope.workbook`,
//! `name.scope.sheet`) and by what its text is, read by emend's lexer
//! (`emend::refs::spans`) and, for a text the lexer reads, emend-calc's
//! parser (`name.kind.<kind>`), the first that holds of:
//! - `refused`: the lexer or the parser refuses the text;
//! - `other_workbook`: a qualifier with a workbook index;
//! - `formula_call`: the text calls a function;
//! - `one_cell`, `one_area`, `whole_column_or_row`: the text is one A1
//!   reference of that form and nothing else but space;
//! - `union`: two or more A1 references, with only commas and space
//!   between them, parentheses allowed around the whole;
//! - `constant`: no reference, name, table reference or call (a number, a
//!   text, a boolean, an error literal such as `#REF!`, an array constant,
//!   with operators);
//! - `other`: anything else (a name in a name, a table reference, a
//!   reference with operators).
//!
//! Their use, over formula texts (a shared formula's member has none, as
//! the survey counts): each name span by what it names
//! (`name.spans.defined`, `name.spans.table` for a table's name alone,
//! `name.spans.unknown`); the texts that name a defined name by how many
//! such spans they hold (`name.texts_using.<1|2|3_plus>`); and the defined
//! names some text names (`name.used`).
//!
//! # Table spans
//!
//! Each structured reference span of a formula text (as above, over texts),
//! by its form (`table.form.<form>`), read by [`structured`]: `column`
//! (`T[C]`), `column_range` (`T[[C1]:[C2]]`), `this_row` (`#This Row` or
//! `@`), `headers`, `totals`, `data`, `all` (one special item, with or
//! without columns), `name_alone` (`T[]`), `not_read` (the brackets do not
//! read), `other` (two or more special items, or anything else read). A
//! name span that is a table's name alone counts as `name_alone` too.
//! Where the table is: `table.sheet.own` (on the formula's sheet),
//! `table.sheet.other`, `table.sheet.unknown` (no table of that name; for
//! a span with no table name, no table holds the formula's cell).
//!
//! # The graph
//!
//! Over every formula cell of every worksheet, a member included (its
//! master's text with its relative references moved, as `compare`
//! translates it). A cell's precedents are the cells its A1 references,
//! its names (followed, a name in a name to depth 16) and its table
//! references cover; an edge joins a cell to each formula cell among its
//! precedents, once (`graph.edges`). A reference is a precedent whatever
//! function it is given to (`ROWS(T[])` reads its table here). Keys:
//! - `graph.cells`, split as `graph.cells.read` (a text the lexer reads),
//!   `graph.cells.unlexed`, `graph.cells.member_out_of_grid`,
//!   `graph.cells.member_without_master` and `graph.cells.empty_text`;
//! - `graph.cells.with_formula_precedent` and
//!   `graph.cells.no_formula_precedent`, which add up to the cells;
//! - `graph.cells.in_cycle`: a cell in a strongly connected component of
//!   two or more cells, or one that reads itself; `graph.cells.reads_itself`
//!   for the latter (a cell in a table whose formula names the whole
//!   table, say); `graph.cycles`, the components counted once;
//! - `max.graph.longest_chain`: the most cells on one path of edges among
//!   the cells in no cycle (a cell alone is 1);
//! - `graph.cells.kept`: a cell the survey's plan keeps for a reason part
//!   5 does not lift ([`KEPT`]); `graph.cells.reading_kept`: a cell with a
//!   kept cell among its edges;
//! - `graph.cells.unfollowed`: a read cell with a span the tool cannot
//!   follow, which marks the cell and adds no precedent for that span
//!   (ruling A 4), and `graph.unfollowed.<reason>` for each reason a cell
//!   has ([`REASONS`]; a cell may have more than one).
//!
//! # The once-volatile cells
//!
//! The cells the survey's plan puts under `plan.kept.volatile` (70 in
//! `records/logs/m11p1-p1/survey.txt`), by what `--compare` now does with
//! each: `volatile.<set>.<outcome>` for a cell one of its sets holds
//! (`<set>` one of `part2`, `first`, `second`; `<outcome>` `agree`,
//! `differ`, `refused.<class>`, `unparsed`, `member_out_of_grid`), else
//! `volatile.not_compared.name_or_table` for a cell holding a name or a
//! table reference, or `volatile.not_compared.other`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{Read, Seek};

use emend::cells::FormulaKind;
use emend::package::{Package, SheetKind};
use emend::refs::{self, Form, Kind, Qualifier, Sheets, Span};
use emend_calc::eval::area::{MAX_COLUMN, MAX_ROW};
use emend_calc::parser;

use crate::analyse::{Context, Counts, Flags, add};
use crate::book::{self, Shape, Step};
use crate::compare;

/// The plan keys of a cell part 5 keeps: its value stays cached.
pub const KEPT: &[&str] = &[
    "plan.kept.unlexed",
    "plan.kept.array",
    "plan.kept.data_table",
    "plan.kept.other_workbook",
    "plan.kept.other_function",
    "plan.kept.unread_token",
    "plan.kept.deleted_sheet",
    "plan.kept.unresolved_name",
    "plan.kept.member_without_master",
];

/// The kinds of a defined name's text, in the order they are tried.
pub const NAME_KINDS: &[&str] = &[
    "refused",
    "other_workbook",
    "formula_call",
    "one_cell",
    "one_area",
    "whole_column_or_row",
    "union",
    "constant",
    "other",
];

/// The forms of a table span.
pub const TABLE_FORMS: &[&str] = &[
    "column",
    "column_range",
    "this_row",
    "headers",
    "totals",
    "data",
    "all",
    "name_alone",
    "not_read",
    "other",
];

/// Why a span cannot be followed.
pub const REASONS: &[&str] = &[
    // A reference's qualifier.
    "other_workbook",
    "sheet_range",
    "no_sheet",
    "deleted_sheet",
    "unknown_sheet",
    // A name.
    "name_unknown",
    "name_text",
    "name_relative",
    "name_unqualified",
    "name_depth",
    // A table reference.
    "table_unknown",
    "table_form",
    "table_column",
    "table_no_header",
    "table_no_totals",
    "table_this_row",
];

/// The sets and outcomes of a once-volatile cell.
const VOLATILE_OUTCOMES: &[&str] = &["agree", "differ", "unparsed", "member_out_of_grid"];

/// Every fixed key, so the totals print each one, 0 included.
pub fn keys() -> Vec<String> {
    let mut k: Vec<String> = [
        "producer.excel",
        "producer.other",
        "producer.absent",
        "name.defined",
        "name.scope.workbook",
        "name.scope.sheet",
        "name.spans.defined",
        "name.spans.table",
        "name.spans.unknown",
        "name.texts_using.1",
        "name.texts_using.2",
        "name.texts_using.3_plus",
        "name.used",
        "table.defined",
        "table.unreadable_sheets",
        "table.spans",
        "table.sheet.own",
        "table.sheet.other",
        "table.sheet.unknown",
        "graph.cells",
        "graph.cells.read",
        "graph.cells.unlexed",
        "graph.cells.member_out_of_grid",
        "graph.cells.member_without_master",
        "graph.cells.empty_text",
        "graph.edges",
        "graph.cells.with_formula_precedent",
        "graph.cells.no_formula_precedent",
        "graph.cells.in_cycle",
        "graph.cells.reads_itself",
        "graph.cycles",
        "max.graph.longest_chain",
        "graph.cells.kept",
        "graph.cells.reading_kept",
        "graph.cells.unfollowed",
        "volatile.cells",
        "volatile.not_compared.name_or_table",
        "volatile.not_compared.other",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    k.extend(NAME_KINDS.iter().map(|s| format!("name.kind.{s}")));
    k.extend(TABLE_FORMS.iter().map(|s| format!("table.form.{s}")));
    k.extend(REASONS.iter().map(|s| format!("graph.unfollowed.{s}")));
    for set in compare::SETS {
        k.extend(
            VOLATILE_OUTCOMES
                .iter()
                .map(|o| format!("volatile.{set}.{o}")),
        );
    }
    k
}

/// One rectangle of one sheet, 1-based and inclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rect {
    sheet: usize,
    r1: u32,
    c1: u32,
    r2: u32,
    c2: u32,
}

/// One table as the graph reads it.
struct TableAt {
    /// The sheet's index in the workbook's sheet list.
    sheet: usize,
    first_row: u32,
    first_col: u32,
    last_row: u32,
    last_col: u32,
    header: bool,
    totals: bool,
    /// The column names, upper-cased (ASCII), in order.
    columns: Vec<String>,
    /// Its name and display name, upper-cased (ASCII).
    names: [String; 2],
}

impl TableAt {
    fn data_rows(&self) -> Option<(u32, u32)> {
        let first = self.first_row + u32::from(self.header);
        let last = self.last_row.checked_sub(u32::from(self.totals))?;
        (first <= last).then_some((first, last))
    }
}

/// One formula cell of the graph.
struct Node {
    sheet: usize,
    at: (u32, u32),
    /// The text to read, a member's translated; else why there is none.
    text: Result<String, &'static str>,
    plan: &'static str,
    /// Whether its formula (a member: its master's) holds a name or a table
    /// reference.
    name_or_table: bool,
    /// Whether it is a shared formula's member, whose text is its master's.
    member: bool,
}

/// What the workbook holds that a span resolves against.
struct Scope<'a> {
    /// Worksheets by name in lower case, to their index in the sheet list.
    sheets: HashMap<String, usize>,
    /// Defined names by (scope, name in ASCII upper case).
    names: HashMap<(Option<usize>, String), &'a str>,
    /// Tables by name and display name in ASCII upper case.
    tables: HashMap<String, usize>,
    table_list: Vec<TableAt>,
}

/// The sheet a qualifier names, or why it is not followed.
fn qualified_sheet(text: &str, q: &Qualifier, scope: &Scope<'_>) -> Result<usize, &'static str> {
    if q.workbook.is_some() {
        return Err("other_workbook");
    }
    match q.sheets {
        Sheets::One => {}
        Sheets::Range => return Err("sheet_range"),
        Sheets::NoSheet => return Err("no_sheet"),
        Sheets::Deleted => return Err("deleted_sheet"),
        _ => return Err("no_sheet"),
    }
    let raw = text.get(q.range.clone()).ok_or("no_sheet")?;
    let name = if q.quoted && raw.len() >= 2 {
        raw[1..raw.len() - 1].replace("''", "'")
    } else {
        raw.to_string()
    };
    scope
        .sheets
        .get(&name.to_lowercase())
        .copied()
        .ok_or("unknown_sheet")
}

/// The rectangle of an A1 reference on `sheet`.
fn rect_of(reference: &refs::Reference, sheet: usize) -> Option<Rect> {
    let c = &reference.components;
    let (r1, c1, r2, c2) = match reference.form {
        Form::Cell => (
            c.get(1)?.index,
            c.first()?.index,
            c.get(1)?.index,
            c.first()?.index,
        ),
        Form::Area => (
            c.get(1)?.index,
            c.first()?.index,
            c.get(3)?.index,
            c.get(2)?.index,
        ),
        Form::Columns => (1, c.first()?.index, MAX_ROW, c.get(1)?.index),
        Form::Rows => (c.first()?.index, 1, c.get(1)?.index, MAX_COLUMN),
        _ => return None,
    };
    Some(Rect {
        sheet,
        r1: r1.min(r2),
        c1: c1.min(c2),
        r2: r1.max(r2),
        c2: c1.max(c2),
    })
}

/// A span's own text, its qualifier and `!` left out.
fn own_text<'t>(text: &'t str, span: &Span) -> &'t str {
    let start = match &span.qualifier {
        Some(q) => (q.range.end + 1).min(span.range.end),
        None => span.range.start,
    };
    text.get(start..span.range.end).unwrap_or("")
}

/// The kind of a defined name's text ([`NAME_KINDS`]).
fn name_kind(text: &str) -> &'static str {
    let Ok(spans) = refs::spans(text) else {
        return "refused";
    };
    if parser::parse(text).is_err() {
        return "refused";
    }
    if spans
        .iter()
        .any(|s| s.qualifier.as_ref().is_some_and(|q| q.workbook.is_some()))
    {
        return "other_workbook";
    }
    if spans.iter().any(|s| s.kind == Kind::Function) {
        return "formula_call";
    }
    let references: Vec<&refs::Reference> = spans
        .iter()
        .filter_map(|s| match &s.kind {
            Kind::Reference(r) => Some(r),
            _ => None,
        })
        .collect();
    let other_operand = spans
        .iter()
        .any(|s| matches!(s.kind, Kind::Name | Kind::Structured { .. }));
    // The text between the references: only commas, parentheses and space.
    let between_ok = spans.iter().all(|s| match s.kind {
        Kind::Text => text.get(s.range.clone()).is_some_and(|t| {
            t.chars()
                .all(|ch| ch == ',' || ch == '(' || ch == ')' || ch.is_whitespace())
        }),
        _ => true,
    });
    if !other_operand && references.len() == 1 && between_ok {
        let only_space = spans.iter().all(|s| match s.kind {
            Kind::Text => text
                .get(s.range.clone())
                .is_some_and(|t| t.chars().all(char::is_whitespace)),
            _ => true,
        });
        if only_space {
            return match references[0].form {
                Form::Cell => "one_cell",
                Form::Area => "one_area",
                _ => "whole_column_or_row",
            };
        }
    }
    if !other_operand && references.len() >= 2 && between_ok && commas_between(text, &spans) {
        return "union";
    }
    if references.is_empty() && !other_operand {
        return "constant";
    }
    "other"
}

/// Whether each gap between two A1 references of a name's text holds one
/// comma (a union), not space alone (an intersection).
fn commas_between(text: &str, spans: &[Span]) -> bool {
    let mut seen_reference = false;
    let mut gap = String::new();
    for span in spans {
        match span.kind {
            Kind::Reference(_) => {
                if seen_reference && gap.chars().filter(|c| *c == ',').count() != 1 {
                    return false;
                }
                seen_reference = true;
                gap.clear();
            }
            _ => gap.push_str(text.get(span.range.clone()).unwrap_or("")),
        }
    }
    true
}

/// A structured reference's form, as [`structured`] reads it.
#[derive(Debug, Default, PartialEq, Eq)]
struct Structured {
    /// The special items written, in upper case: `#ALL`, `#DATA`,
    /// `#HEADERS`, `#TOTALS`, `#THIS ROW` (`@` is `#THIS ROW`).
    items: BTreeSet<String>,
    /// The first and last column named, in upper case, when any.
    columns: Option<(String, String)>,
}

/// One bracketed item's text, its escapes (`'`) taken off; `None` when a
/// bracket is not closed.
fn bracket(bytes: &[u8], mut i: usize) -> Option<(String, usize)> {
    // bytes[i] is '['.
    i += 1;
    let mut out = Vec::new();
    while i < bytes.len() {
        match bytes[i] {
            b'\'' => {
                out.push(*bytes.get(i + 1)?);
                i += 2;
            }
            b']' => return Some((String::from_utf8(out).ok()?, i + 1)),
            b'[' => return None,
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    None
}

/// Reads a structured reference's brackets (the text from the first `[`):
/// `None` when they do not read.
fn structured(brackets: &str) -> Option<Structured> {
    let b = brackets.as_bytes();
    if b.first() != Some(&b'[') || b.last() != Some(&b']') {
        return None;
    }
    let inner = &brackets[1..brackets.len() - 1];
    let mut s = Structured::default();
    let ib = inner.as_bytes();
    if inner.trim().is_empty() {
        return Some(s);
    }
    // One item, not in brackets of its own: `#Item`, `@`, `@Col`, `Col`.
    if ib[0] != b'[' && ib[0] != b'@' {
        if inner.starts_with('#') {
            s.items.insert(inner.trim().to_ascii_uppercase());
        } else {
            let (name, end) = bracket(brackets.as_bytes(), 0)?;
            if end != b.len() {
                return None;
            }
            let up = name.to_ascii_uppercase();
            s.columns = Some((up.clone(), up));
        }
        return Some(s);
    }
    let mut i = 0;
    if ib[0] == b'@' {
        s.items.insert("#THIS ROW".to_string());
        i = 1;
        let rest = inner[1..].trim();
        if rest.is_empty() {
            return Some(s);
        }
        if !rest.starts_with('[') {
            // `@Col`: a column name with no brackets of its own.
            let (name, end) = bracket(format!("[{rest}]").as_bytes(), 0)?;
            if end != rest.len() + 2 {
                return None;
            }
            let up = name.to_ascii_uppercase();
            s.columns = Some((up.clone(), up));
            return Some(s);
        }
    }
    // A list of bracketed items, separated by `,`, two columns joined by `:`.
    let mut columns: Vec<String> = Vec::new();
    let mut range = false;
    while i < ib.len() {
        match ib[i] {
            b' ' => i += 1,
            b',' => i += 1,
            b':' => {
                range = true;
                i += 1;
            }
            b'[' => {
                let (item, end) = bracket(ib, i)?;
                let up = item.to_ascii_uppercase();
                if up.starts_with('#') {
                    s.items.insert(up.trim().to_string());
                } else {
                    columns.push(up);
                }
                i = end;
            }
            _ => return None,
        }
    }
    match (columns.len(), range) {
        (0, false) => {}
        (1, false) => s.columns = Some((columns[0].clone(), columns[0].clone())),
        (2, true) => s.columns = Some((columns[0].clone(), columns[1].clone())),
        _ => return None,
    }
    Some(s)
}

/// The form key of a read structured reference ([`TABLE_FORMS`]).
fn form_key(s: &Structured) -> &'static str {
    const ITEMS: [(&str, &str); 5] = [
        ("#THIS ROW", "this_row"),
        ("#HEADERS", "headers"),
        ("#TOTALS", "totals"),
        ("#DATA", "data"),
        ("#ALL", "all"),
    ];
    match s.items.len() {
        0 => match &s.columns {
            None => "name_alone",
            Some((a, b)) if a == b => "column",
            Some(_) => "column_range",
        },
        1 => {
            let item = s.items.iter().next().map(String::as_str).unwrap_or("");
            ITEMS
                .iter()
                .find(|(k, _)| *k == item)
                .map_or("other", |(_, v)| v)
        }
        _ => "other",
    }
}

/// The rectangle a read structured reference names in `t`, for a formula
/// at row `row`, or why it is not followed.
fn table_rect(s: &Structured, t: &TableAt, row: u32) -> Result<Rect, &'static str> {
    let (c1, c2) = match &s.columns {
        None => (t.first_col, t.last_col),
        Some((a, b)) => {
            let find = |n: &str| t.columns.iter().position(|c| c == n);
            let (Some(i), Some(j)) = (find(a), find(b)) else {
                return Err("table_column");
            };
            let (i, j) = (i.min(j) as u32, i.max(j) as u32);
            (t.first_col + i, t.first_col + j)
        }
    };
    let data = t.data_rows();
    let header_row = t.header.then_some(t.first_row);
    let totals_row = t.totals.then_some(t.last_row);
    let mut rows: Vec<(u32, u32)> = Vec::new();
    let items: Vec<&str> = s.items.iter().map(String::as_str).collect();
    if items.is_empty() {
        rows.push(data.ok_or("table_form")?);
    }
    for item in &items {
        match *item {
            "#ALL" => rows.push((t.first_row, t.last_row)),
            "#DATA" => rows.push(data.ok_or("table_form")?),
            "#HEADERS" => {
                let r = header_row.ok_or("table_no_header")?;
                rows.push((r, r));
            }
            "#TOTALS" => {
                let r = totals_row.ok_or("table_no_totals")?;
                rows.push((r, r));
            }
            "#THIS ROW" => {
                let (first, last) = data.ok_or("table_this_row")?;
                if row < first || row > last {
                    return Err("table_this_row");
                }
                rows.push((row, row));
            }
            _ => return Err("table_form"),
        }
    }
    rows.sort_unstable();
    let (mut r1, mut r2) = rows[0];
    for &(a, b) in &rows[1..] {
        if a > r2 + 1 {
            return Err("table_form");
        }
        r1 = r1.min(a);
        r2 = r2.max(b);
    }
    Ok(Rect {
        sheet: t.sheet,
        r1,
        c1,
        r2,
        c2,
    })
}

/// The table a span names: by its name, else the table holding the cell.
fn table_of(
    text: &str,
    table: Option<&std::ops::Range<usize>>,
    scope: &Scope<'_>,
    sheet: usize,
    at: (u32, u32),
) -> Option<usize> {
    match table {
        Some(r) => scope
            .tables
            .get(&text.get(r.clone())?.to_ascii_uppercase())
            .copied(),
        None => scope.table_list.iter().position(|t| {
            t.sheet == sheet
                && (t.first_row..=t.last_row).contains(&at.0)
                && (t.first_col..=t.last_col).contains(&at.1)
        }),
    }
}

/// The text of a structured reference from its first `[`.
fn brackets_of<'t>(text: &'t str, span: &Span) -> &'t str {
    let own = own_text(text, span);
    own.find('[').map_or("", |i| &own[i..])
}

/// What [`precedents`] finds: the rectangles read, and each reason a span
/// is not followed.
#[derive(Default)]
struct Found {
    rects: Vec<Rect>,
    reasons: BTreeSet<&'static str>,
}

/// The precedents of one text read at (`sheet`, `at`), into `found`.
/// `depth` counts names followed; `in_name` is true inside a name's text.
fn precedents(
    text: &str,
    scope: &Scope<'_>,
    sheet: usize,
    at: (u32, u32),
    depth: u32,
    in_name: bool,
    found: &mut Found,
) {
    let Ok(spans) = refs::spans(text) else {
        found.reasons.insert("name_text");
        return;
    };
    for span in &spans {
        match &span.kind {
            Kind::Reference(reference) => {
                let target = match &span.qualifier {
                    Some(q) => match qualified_sheet(text, q, scope) {
                        Ok(s) => s,
                        Err(why) => {
                            found.reasons.insert(why);
                            continue;
                        }
                    },
                    None if in_name => {
                        found.reasons.insert("name_unqualified");
                        continue;
                    }
                    None => sheet,
                };
                if in_name && reference.components.iter().any(|c| !c.absolute) {
                    found.reasons.insert("name_relative");
                    continue;
                }
                if let Some(rect) = rect_of(reference, target) {
                    found.rects.push(rect);
                }
            }
            Kind::Name => {
                let name = own_text(text, span).to_ascii_uppercase();
                let looked = match &span.qualifier {
                    Some(q) => match qualified_sheet(text, q, scope) {
                        Ok(s) => scope
                            .names
                            .get(&(Some(s), name.clone()))
                            .or_else(|| scope.names.get(&(None, name.clone()))),
                        Err(why) => {
                            found.reasons.insert(why);
                            continue;
                        }
                    },
                    None => scope
                        .names
                        .get(&(Some(sheet), name.clone()))
                        .or_else(|| scope.names.get(&(None, name.clone()))),
                };
                if let Some(body) = looked {
                    if depth >= 16 {
                        found.reasons.insert("name_depth");
                        continue;
                    }
                    precedents(body, scope, sheet, at, depth + 1, true, found);
                } else if let Some(&t) = scope.tables.get(&name) {
                    // A table's name alone: its data.
                    match table_rect(&Structured::default(), &scope.table_list[t], at.0) {
                        Ok(rect) => found.rects.push(rect),
                        Err(why) => {
                            found.reasons.insert(why);
                        }
                    }
                } else {
                    found.reasons.insert("name_unknown");
                }
            }
            Kind::Structured { table } => {
                let Some(t) = table_of(text, table.as_ref(), scope, sheet, at) else {
                    found.reasons.insert("table_unknown");
                    continue;
                };
                let Some(s) = structured(brackets_of(text, span)) else {
                    found.reasons.insert("table_form");
                    continue;
                };
                match table_rect(&s, &scope.table_list[t], at.0) {
                    Ok(rect) => found.rects.push(rect),
                    Err(why) => {
                        found.reasons.insert(why);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Counts the names and table spans of one formula text read at
/// (`sheet`, `at`), and records the defined names it names.
fn count_text(
    text: &str,
    scope: &Scope<'_>,
    sheet: usize,
    at: (u32, u32),
    used: &mut BTreeSet<(Option<usize>, String)>,
    counts: &mut Counts,
) {
    let Ok(spans) = refs::spans(text) else {
        return;
    };
    let mut defined = 0u64;
    for span in &spans {
        match &span.kind {
            Kind::Name => {
                let name = own_text(text, span).to_ascii_uppercase();
                // A qualifier that names no sheet of the workbook is not
                // looked up in the workbook's scope either: the graph does
                // not follow it (ruling C 1).
                let key_sheet = match &span.qualifier {
                    Some(q) => match qualified_sheet(text, q, scope) {
                        Ok(s) => Some(s),
                        Err(_) => {
                            add(counts, "name.spans.unknown", 1);
                            continue;
                        }
                    },
                    None => Some(sheet),
                };
                let found = [key_sheet, None]
                    .into_iter()
                    .find(|s| scope.names.contains_key(&(*s, name.clone())));
                if let Some(s) = found {
                    defined += 1;
                    used.insert((s, name));
                    add(counts, "name.spans.defined", 1);
                } else if let Some(&t) = scope.tables.get(&name) {
                    add(counts, "name.spans.table", 1);
                    add(counts, "table.spans", 1);
                    add(counts, "table.form.name_alone", 1);
                    let own = scope.table_list[t].sheet == sheet;
                    add(
                        counts,
                        if own {
                            "table.sheet.own"
                        } else {
                            "table.sheet.other"
                        },
                        1,
                    );
                } else {
                    add(counts, "name.spans.unknown", 1);
                }
            }
            Kind::Structured { table } => {
                add(counts, "table.spans", 1);
                let form = structured(brackets_of(text, span)).map_or("not_read", |s| form_key(&s));
                add(counts, &format!("table.form.{form}"), 1);
                let place = match table_of(text, table.as_ref(), scope, sheet, at) {
                    Some(t) if scope.table_list[t].sheet == sheet => "table.sheet.own",
                    Some(_) => "table.sheet.other",
                    None => "table.sheet.unknown",
                };
                add(counts, place, 1);
            }
            _ => {}
        }
    }
    let band = match defined {
        0 => None,
        1 => Some("name.texts_using.1"),
        2 => Some("name.texts_using.2"),
        _ => Some("name.texts_using.3_plus"),
    };
    if let Some(band) = band {
        add(counts, band, 1);
    }
}

/// What [`read`] gives: the formula cells, the defined names' texts by
/// scope and name, the tables, the worksheets by name in lower case, and
/// every sheet's name in lower case by index.
struct Graph {
    nodes: Vec<Node>,
    names: BTreeMap<(Option<usize>, String), String>,
    tables: Vec<TableAt>,
    sheets: HashMap<String, usize>,
    sheet_names: Vec<String>,
}

/// Reads the workbook's sheets, names, tables and formula cells.
fn read<R: Read + Seek + 'static>(reader: R, counts: &mut Counts) -> Result<Graph, ()> {
    let mut package = Package::open(reader).map_err(|_| ())?;
    let workbook = package.workbook().map_err(|_| ())?.clone();
    let defined: BTreeSet<String> = workbook
        .defined_names()
        .iter()
        .map(|d| d.name.to_ascii_uppercase())
        .collect();
    let mut names = BTreeMap::new();
    for d in workbook.defined_names() {
        add(counts, "name.defined", 1);
        let scope = d.sheet.map(|s| s as usize);
        add(
            counts,
            if scope.is_some() {
                "name.scope.sheet"
            } else {
                "name.scope.workbook"
            },
            1,
        );
        add(counts, &format!("name.kind.{}", name_kind(&d.text)), 1);
        names.insert((scope, d.name.to_ascii_uppercase()), d.text.clone());
    }
    let mut sheets = HashMap::new();
    let mut tables = Vec::new();
    let mut nodes = Vec::new();
    for (index, sheet) in workbook.sheets.iter().enumerate() {
        if sheet.kind != SheetKind::Worksheet {
            continue;
        }
        sheets.entry(sheet.name.to_lowercase()).or_insert(index);
        match package.tables(&sheet.part) {
            Ok(list) => {
                for t in list {
                    add(counts, "table.defined", 1);
                    tables.push(TableAt {
                        sheet: index,
                        first_row: t.area.first.row,
                        first_col: t.area.first.col,
                        last_row: t.area.last.row,
                        last_col: t.area.last.col,
                        header: t.header_row,
                        totals: t.totals_row,
                        columns: t.columns.iter().map(|c| c.to_ascii_uppercase()).collect(),
                        names: [
                            t.name.to_ascii_uppercase(),
                            t.display_name.to_ascii_uppercase(),
                        ],
                    });
                }
            }
            Err(_) => add(counts, "table.unreadable_sheets", 1),
        }
        let own_upper = sheet.name.to_ascii_uppercase();
        let ctx = Context {
            own_sheet: &own_upper,
            defined: &defined,
        };
        // Masters by `si`: text, cell, flags, whether it holds a name or a
        // table reference.
        let mut masters: HashMap<u32, (String, (u32, u32), Flags, bool)> = HashMap::new();
        let mut members: Vec<(u32, (u32, u32), &'static str, usize)> = Vec::new();
        for cell in package.cells(&sheet.part).map_err(|_| ())? {
            let cell = cell.map_err(|_| ())?;
            let Some(formula) = &cell.formula else {
                continue;
            };
            let at = (cell.reference.row, cell.reference.col);
            let cached = book::cached_key(cell.kind, cell.value.as_deref());
            match book::step(formula, &ctx) {
                Step::Text(shape, facts) => {
                    let f = facts.flags;
                    let name_or_table = f.defined_name || f.table || f.name;
                    if let FormulaKind::Shared {
                        index: si,
                        master: true,
                    } = formula.kind
                    {
                        masters.insert(si, (formula.text.clone(), at, f, name_or_table));
                    }
                    nodes.push(Node {
                        sheet: index,
                        at,
                        text: if f.unlexed {
                            Err("unlexed")
                        } else {
                            Ok(formula.text.clone())
                        },
                        plan: book::plan_key(Some(f), shape, cached),
                        name_or_table,
                        member: false,
                    });
                }
                Step::Member(si) => {
                    members.push((si, at, cached, nodes.len()));
                    nodes.push(Node {
                        sheet: index,
                        at,
                        text: Err("member_without_master"),
                        plan: book::plan_key(None, Shape::Member, cached),
                        name_or_table: false,
                        member: true,
                    });
                }
                Step::EmptyText => nodes.push(Node {
                    sheet: index,
                    at,
                    text: Err("empty_text"),
                    plan: "plan.empty_text",
                    name_or_table: false,
                    member: false,
                }),
            }
        }
        for (si, at, cached, slot) in members {
            let Some((text, from, flags, name_or_table)) = masters.get(&si) else {
                continue;
            };
            let node = &mut nodes[slot];
            node.plan = book::plan_key(Some(*flags), Shape::Member, cached);
            node.name_or_table = *name_or_table;
            node.text = if flags.unlexed {
                Err("unlexed")
            } else {
                compare::translate(
                    text,
                    i64::from(at.0) - i64::from(from.0),
                    i64::from(at.1) - i64::from(from.1),
                )
                .ok_or("member_out_of_grid")
            };
        }
    }
    Ok(Graph {
        nodes,
        names,
        tables,
        sheets,
        sheet_names: workbook
            .sheets
            .iter()
            .map(|s| s.name.to_lowercase())
            .collect(),
    })
}

/// The graph's own counts over `nodes` and the edges of each.
fn graph_counts(nodes: &[Node], edges: &[Vec<u32>], counts: &mut Counts) {
    let n = nodes.len();
    add(
        counts,
        "graph.edges",
        edges.iter().map(|e| e.len() as u64).sum(),
    );
    for e in edges {
        add(
            counts,
            if e.is_empty() {
                "graph.cells.no_formula_precedent"
            } else {
                "graph.cells.with_formula_precedent"
            },
            1,
        );
    }
    // Strongly connected components, iterative Tarjan.
    let mut index = vec![u32::MAX; n];
    let mut low = vec![0u32; n];
    let mut on_stack = vec![false; n];
    let mut stack: Vec<u32> = Vec::new();
    let mut component = vec![u32::MAX; n];
    let mut sizes: Vec<u32> = Vec::new();
    let mut next = 0u32;
    for root in 0..n {
        if index[root] != u32::MAX {
            continue;
        }
        let mut work: Vec<(u32, usize)> = vec![(root as u32, 0)];
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root as u32);
        on_stack[root] = true;
        while let Some(&mut (v, ref mut i)) = work.last_mut() {
            let v = v as usize;
            if *i < edges[v].len() {
                let w = edges[v][*i] as usize;
                *i += 1;
                if index[w] == u32::MAX {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w as u32);
                    on_stack[w] = true;
                    work.push((w as u32, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
            } else {
                work.pop();
                if let Some(&(u, _)) = work.last() {
                    let u = u as usize;
                    low[u] = low[u].min(low[v]);
                }
                if low[v] == index[v] {
                    let id = sizes.len() as u32;
                    let mut size = 0;
                    while let Some(w) = stack.pop() {
                        on_stack[w as usize] = false;
                        component[w as usize] = id;
                        size += 1;
                        if w as usize == v {
                            break;
                        }
                    }
                    sizes.push(size);
                }
            }
        }
    }
    let in_cycle: Vec<bool> = (0..n)
        .map(|v| sizes[component[v] as usize] > 1 || edges[v].contains(&(v as u32)))
        .collect();
    add(
        counts,
        "graph.cells.in_cycle",
        in_cycle.iter().filter(|c| **c).count() as u64,
    );
    // The cells that read themselves, and the cycles: components of two or
    // more cells, or of one cell that reads itself.
    let reads_itself = (0..n).filter(|v| edges[*v].contains(&(*v as u32))).count();
    add(counts, "graph.cells.reads_itself", reads_itself as u64);
    let mut cycles: BTreeSet<u32> = BTreeSet::new();
    for v in (0..n).filter(|v| in_cycle[*v]) {
        cycles.insert(component[v]);
    }
    add(counts, "graph.cycles", cycles.len() as u64);
    // The longest chain among the cells in no cycle. Tarjan gives the
    // components in reverse topological order of the precedents graph: a
    // component is completed after every component it reaches, so a cell's
    // precedents are done before it.
    let mut order: Vec<usize> = (0..n).filter(|v| !in_cycle[*v]).collect();
    order.sort_by_key(|v| component[*v]);
    let mut chain = vec![0u64; n];
    let mut longest = 0u64;
    for v in order {
        let best = edges[v]
            .iter()
            .filter(|w| !in_cycle[**w as usize])
            .map(|w| chain[*w as usize])
            .max()
            .unwrap_or(0);
        chain[v] = best + 1;
        longest = longest.max(chain[v]);
    }
    let entry = counts
        .entry("max.graph.longest_chain".to_string())
        .or_insert(0);
    *entry = (*entry).max(longest);
}

/// The `--graph` counts of one workbook. The workbook is read three times
/// from one buffer: the producer, the graph and the comparison's
/// outcomes. Any refusal of emend's reader makes it unreadable.
pub fn book(bytes: &[u8]) -> Result<Counts, ()> {
    let cursor = || std::io::Cursor::new(bytes.to_vec());
    let mut counts = Counts::new();
    add(&mut counts, compare::producer_key(cursor())?, 1);
    let Graph {
        nodes,
        names,
        tables: table_list,
        sheets,
        sheet_names,
    } = read(cursor(), &mut counts)?;
    let mut tables = HashMap::new();
    for (i, t) in table_list.iter().enumerate() {
        for name in &t.names {
            tables.entry(name.clone()).or_insert(i);
        }
    }
    let scope = Scope {
        sheets,
        names: names.iter().map(|(k, v)| (k.clone(), v.as_str())).collect(),
        tables,
        table_list,
    };
    // Each sheet's formula cells by column, then row, to their node.
    let mut by_sheet: HashMap<usize, BTreeMap<u32, BTreeMap<u32, u32>>> = HashMap::new();
    for (i, node) in nodes.iter().enumerate() {
        by_sheet
            .entry(node.sheet)
            .or_default()
            .entry(node.at.1)
            .or_default()
            .insert(node.at.0, i as u32);
    }
    let mut used = BTreeSet::new();
    let mut edges: Vec<Vec<u32>> = Vec::with_capacity(nodes.len());
    for node in &nodes {
        add(&mut counts, "graph.cells", 1);
        // Kept whether or not its text is read (ruling C 1).
        if KEPT.contains(&node.plan) {
            add(&mut counts, "graph.cells.kept", 1);
        }
        let text = match &node.text {
            Ok(text) => text,
            Err(why) => {
                add(&mut counts, &format!("graph.cells.{why}"), 1);
                edges.push(Vec::new());
                continue;
            }
        };
        add(&mut counts, "graph.cells.read", 1);
        let mut found = Found::default();
        precedents(text, &scope, node.sheet, node.at, 0, false, &mut found);
        let Found { rects, reasons } = found;
        if !reasons.is_empty() {
            add(&mut counts, "graph.cells.unfollowed", 1);
            for why in &reasons {
                add(&mut counts, &format!("graph.unfollowed.{why}"), 1);
            }
        }
        let mut targets: Vec<u32> = Vec::new();
        for rect in &rects {
            let Some(columns) = by_sheet.get(&rect.sheet) else {
                continue;
            };
            for (_, rows) in columns.range(rect.c1..=rect.c2) {
                targets.extend(rows.range(rect.r1..=rect.r2).map(|(_, v)| *v));
            }
        }
        targets.sort_unstable();
        targets.dedup();
        edges.push(targets);
    }
    // The texts' names and table spans: masters and normal formulas only.
    for node in &nodes {
        if let (Ok(text), false) = (&node.text, node.member) {
            count_text(text, &scope, node.sheet, node.at, &mut used, &mut counts);
        }
    }
    add(&mut counts, "name.used", used.len() as u64);
    let reading_kept = edges
        .iter()
        .filter(|e| e.iter().any(|w| KEPT.contains(&nodes[*w as usize].plan)))
        .count();
    add(&mut counts, "graph.cells.reading_kept", reading_kept as u64);
    graph_counts(&nodes, &edges, &mut counts);
    // The once-volatile cells.
    let outcomes = compare::outcomes(cursor())?;
    for node in nodes.iter().filter(|n| n.plan == "plan.kept.volatile") {
        add(&mut counts, "volatile.cells", 1);
        let key = (sheet_names[node.sheet].clone(), node.at);
        match outcomes.get(&key) {
            Some((set, outcome)) => {
                let o = if outcome.starts_with("agree.") {
                    "agree"
                } else {
                    outcome.as_str()
                };
                add(&mut counts, &format!("volatile.{set}.{o}"), 1);
            }
            None if node.name_or_table => {
                add(&mut counts, "volatile.not_compared.name_or_table", 1)
            }
            None => add(&mut counts, "volatile.not_compared.other", 1),
        }
    }
    Ok(counts)
}

#[cfg(test)]
pub(crate) mod tests;
