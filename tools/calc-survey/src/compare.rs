//! The comparison (`specs/0062-calc-values-and-operators.md`, "The comparison
//! (P3)", and planning's ruling K): every formula cell the survey's plan puts
//! under `plan.part2` is evaluated by `emend_calc::eval` from its
//! precedents' cached values, and the result compared with the cell's own
//! cached value.
//!
//! The cells are chosen by the survey's own steps (`book::step` and
//! `book::plan_key`), so the count read here is the survey's `plan.part2`.
//!
//! # Precedents (ruling K 3)
//!
//! A precedent's value is its cell's cached value: a number, a text (a
//! shared string, an inline string or a formula's string), a boolean, an
//! error, or empty when the cell is absent, holds no value, or holds an
//! empty value that is not a text. A precedent on another sheet of the same
//! workbook is read; the sheet is found by its name, case ignored. The
//! caller refuses, and counts why:
//! - `other_workbook`: a reference to another workbook;
//! - `sheet_range`: a reference across a range of sheets;
//! - `no_sheet`: a qualifier that names no sheet;
//! - `unknown_sheet`: a sheet the workbook does not hold;
//! - `date`: a cell whose cached value is an ISO date (`t="d"`);
//! - `unreadable`: a cached value that does not read as its kind (a number
//!   that does not parse, a shared string index out of range, a boolean
//!   other than 0 or 1, an error text outside the fifteen).
//!
//! # The comparison (ruling K 4)
//!
//! Two numbers agree as the same double (`==`, so 0 and -0 agree), else as
//! the same 15 significant digits when each is printed to 15 (`{:.14e}`). A
//! text agrees byte for byte, a boolean and an error by value. A cached
//! value is read as for a precedent; an empty cached value is the kind
//! `empty`, a date `date`, and one that does not read `unreadable`. A
//! computed kind unlike the cached kind is a difference of kind; one of
//! them an error and the other not is a difference of error against value.
//!
//! # Printing (ruling K 5)
//!
//! Only counts under fixed keys. For a difference between two numbers it
//! counts the relative gap, `|computed - cached| / max(|computed|,
//! |cached|)`, in fixed bands, and each operator and operand kind the
//! formula holds, once per formula. Nothing of a text, a value, an address
//! or a sheet name is kept.
//!
//! Two more counts for a number difference (planning's ruling L 2), to test
//! whether a precedent's stored value, magnified by cancellation, is the
//! cause:
//! - the gap against the operands, `|computed - cached|` over the largest
//!   magnitude among the numbers the formula read through [`Cells`] and its
//!   number literals, in the same bands under `opgap.`, and
//!   `opgap.no_magnitude` when no such number is above 0;
//! - `differ.number.formula_precedent`, the differences with at least one
//!   precedent that is itself a formula cell.
//!
//! Three more (planning's ruling M), to test how the numbers were stored:
//! - for every compared number, the significant digits of the cached
//!   value's stored text ([`stored_digits`]), in bands, by outcome:
//!   `digits.cached.<same_double|digits_15|differ>.<band>`;
//! - for a number difference, the same bands for the numeric precedent
//!   whose stored text has the fewest digits and the one with the most
//!   (`digits.precedent_fewest.<band>`, `digits.precedent_most.<band>`),
//!   and `digits.precedent_none` when the formula read no numeric
//!   precedent;
//! - per workbook, one of `producer.excel`, `producer.other` and
//!   `producer.absent`: whether the package entry `docProps/app.xml` (the
//!   name Excel writes; the root relationship is not followed) holds an
//!   `Application` element whose text is `Microsoft Excel`; absent when the
//!   entry or the element is missing. The text is compared and dropped.
//!
//! # The first-set cells (`specs/0063`, "Lookup and the comparison (P4)",
//! planning's ruling L)
//!
//! Beside part 2's cells, the comparison takes the first-set formula cells
//! of P1 (`byfunction`): a cell whose functions are all in the first set,
//! at least one, holding no name and no table reference, whatever its plan
//! key. A shared formula's member takes its master's text with each
//! reference component not held by `$` moved by the member's rows and
//! columns from the master ([`translate`]); a component moved off the
//! sheet makes the member `compare.member_out_of_grid`, counted as read and
//! not evaluated. The first-set cells' keys are part 2's keys with the
//! prefix `first.`; part 2's keep theirs.
//!
//! The caller now gives each formula its own cell (row and column), each
//! sheet's cells in use (the last row and the last column of the cells the
//! sheet's part writes, whatever they hold), and whether a cell holds a
//! formula that calls `SUBTOTAL` (a member: its master's). A cell is
//! compared with its cached value; every precedent is read from its cached
//! value; no chain of formulas is evaluated (ruling L 6).
//!
//! More keys, for both sets (`<set>` is `part2` or `first`):
//! - `by.<set>.<producer>.<outcome>`, `<outcome>` one of `read`,
//!   `evaluated`, `agree.<same_double|digits_15|text|boolean|error>`,
//!   `differ`, `refused.<class>`, `unparsed` and `member_out_of_grid`;
//! - `refused_function.<NAME>` (prefixed `first.` for the first set) for a
//!   refusal that names a function, `<NAME>` printed only when it is one of
//!   the 52 listed functions of the corpus, else `other`;
//! - for the first set, `first.fn.<NAME>.<read|differ|refused>` for each
//!   listed function the cell calls.
//!
//! # Dates (`specs/0064`, ruling A 6)
//!
//! The caller gives each workbook's date system, from the workbook part's
//! `date1904`, and today's date by decision 2 A: the cached value of the
//! workbook's own `TODAY()` cells (a formula whose whole text is `TODAY()`,
//! case and spaces around it ignored; a member: its master's) when there is
//! one such cell and every one holds the same number; else none. Part 4 P1
//! does not widen the comparison, so no compared cell calls a date
//! function yet.
//!
//! # The second set (`specs/0064`, "The comparison and the size (P3)",
//! planning's ruling K 3)
//!
//! Beside part 2's cells and the first set's, the comparison takes the
//! second-set cells: a cell whose functions are all among the 52, at least
//! one of them of part 4 (`byfunction::PART_4`), holding no name and no
//! table reference, whatever its plan key; a shared formula's member as
//! for the first set. A cell is in one of the two listed sets at most. Its
//! keys are part 2's with the prefix `second.`, `by.second.<producer>.`
//! as for the others, and `second.fn.<NAME>.<read|differ|refused>` for
//! each of the 52; the summary adds `second_` lines. Every other line of
//! the output is as before.
//!
//! The criteria operands' count (ruling K 4) reads the workbook the same
//! way and is printed alone ([`criteria`], `--criteria`).
//!
//! # The third set (`specs/0065`, "Names and tables (P2)", planning's
//! ruling D 6)
//!
//! Beside the others, the comparison takes the third-set cells: a cell
//! whose formula holds a name or a table reference and whose functions, if
//! it calls any, are all among the 52, whatever its plan key; a shared
//! formula's member as for the first set. Its keys are part 2's with the
//! prefix `third.`, `by.third.<producer>.` as for the others, and
//! `third.fn.<NAME>.<read|differ|refused>` for each of the 52; the summary
//! adds `third_` lines.
//!
//! The caller gives each defined name's text and each table, through
//! emend (features `metadata` and `tables`), to every set's cells:
//! - a name asked with no sheet is the calling cell's sheet's name, else
//!   the workbook's; one asked with a sheet is that sheet's name, else the
//!   workbook's; a sheet the workbook does not hold gives nothing. Names
//!   match in any case;
//! - a table asked by name is the one whose name or display name it is,
//!   in any case; asked with no name, the table on the calling cell's
//!   sheet whose area holds the calling cell. A table on the calling
//!   cell's sheet is given with no sheet; one on another sheet by that
//!   sheet's name.
//!
//! Today is chosen from the second set's cells alone, as before.
//!
//! # Today from the saved day (planning's ruling L 1)
//!
//! When no cell's formula is `TODAY()` alone, the tool, not the evaluator,
//! takes today from the workbook's last-modified day in its document
//! properties ([`saved_day`]): that day, the day before or the day after,
//! one value for the whole workbook ([`choose_today`]). Each workbook
//! counts its source once, `second.today.<cell|saved_day|day_before|
//! day_after|none>`; no date is printed.
//!
//! # The whole workbook (`specs/0065`, planning's ruling I)
//!
//! `load` also keeps every formula cell for `--whole` ([`whole`]), which
//! evaluates each workbook in the order of `emend_calc::graph`. The keys
//! here leave out the class `cycle`, which the graph gives and `--whole`
//! alone counts ([`evaluator_classes`]), so every other output is as
//! before.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::{Read, Seek};

use emend::cells::{CellKind, SharedStrings};
use emend::package::{Package, SheetKind};
use emend::refs::{Axis, Kind, Sheets};
use emend_calc::eval::{self, Cell, Cells};
use emend_calc::parser::{self, Binary, Expr, Prefix};
use emend_calc::value::{ErrorValue, Value};

use crate::analyse::{Context, Counts, add};
use crate::book::{self, Step};
use crate::byfunction::{self, PRODUCERS};

mod criteria;
mod diag;
pub(crate) mod values;
pub(crate) mod whole;

/// A cell's cached value as read, or why it does not read.
pub(crate) type Cached = Result<Value, &'static str>;

/// The classes `emend_calc::eval::evaluate` gives: every class but `cycle`,
/// which the graph gives (`specs/0065` ruling I 5) and `--whole` alone
/// counts. The proof's, the comparison's and the criteria count's keys
/// stay as they were (ruling I 12).
pub(crate) fn evaluator_classes() -> impl Iterator<Item = &'static eval::Class> {
    eval::Class::ALL
        .iter()
        .filter(|c| **c != eval::Class::Cycle)
}

/// The relative gap's bands, from the smallest; each band holds gaps below
/// its bound and at or above the one before.
const GAP_BANDS: [(f64, &str); 6] = [
    (1e-15, "gap.under_1e-15"),
    (1e-12, "gap.1e-15_to_1e-12"),
    (1e-9, "gap.1e-12_to_1e-9"),
    (1e-6, "gap.1e-9_to_1e-6"),
    (1e-3, "gap.1e-6_to_1e-3"),
    (1.0, "gap.1e-3_to_1"),
];

/// The digit bands of [`digit_band`].
const DIGIT_BANDS: [&str; 4] = ["1_to_12", "13_to_15", "16", "17_or_more"];

/// The significant digits of a number's stored text (ruling M (a)): the
/// mantissa's digits, its sign, point and exponent not counted, leading
/// zeros not counted, and an integer's trailing zeros not counted. `None`
/// for a text that is not a number's. A zero has no significant digit and
/// gives 0.
fn stored_digits(text: &str) -> Option<u8> {
    let t = text.strip_prefix(['-', '+']).unwrap_or(text);
    let mantissa = match t.find(['e', 'E']) {
        Some(i) => {
            let exp = t[i + 1..].strip_prefix(['-', '+']).unwrap_or(&t[i + 1..]);
            if exp.is_empty() || !exp.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            &t[..i]
        }
        None => t,
    };
    if mantissa.is_empty()
        || !mantissa.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        || mantissa.bytes().filter(|b| *b == b'.').count() > 1
        || !mantissa.bytes().any(|b| b.is_ascii_digit())
    {
        return None;
    }
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let mut sig = digits.trim_start_matches('0');
    if !mantissa.contains('.') {
        sig = sig.trim_end_matches('0');
    }
    u8::try_from(sig.len()).ok()
}

/// The band of a digit count: 0 to 12 is `1_to_12`.
fn digit_band(n: u8) -> &'static str {
    match n {
        0..=12 => DIGIT_BANDS[0],
        13..=15 => DIGIT_BANDS[1],
        16 => DIGIT_BANDS[2],
        _ => DIGIT_BANDS[3],
    }
}

/// The producer key of a package (ruling M (c)), read from the entry
/// `docProps/app.xml` by [`application`].
pub(crate) fn producer<R: Read + Seek>(package: &mut Package<R>) -> &'static str {
    let Some(index) = package.part(b"docProps/app.xml") else {
        return "producer.absent";
    };
    let mut bytes = Vec::new();
    let Ok(mut part) = package.read_part(index) else {
        return "producer.absent";
    };
    if part.read_to_end(&mut bytes).is_err() {
        return "producer.absent";
    }
    let text = String::from_utf8_lossy(&bytes);
    match application(&text) {
        None => "producer.absent",
        Some(name) if name.trim() == "Microsoft Excel" => "producer.excel",
        Some(_) => "producer.other",
    }
}

/// The text of the first start tag whose local name is exactly
/// `Application`, with or without a namespace prefix and with or without
/// attributes (`specs/0062` ruling O 2): the text up to the next `<`.
/// An empty element gives an empty text. A closing tag, a name that only
/// ends in `Application`, and a comment or processing instruction are
/// passed over; a comment's text is skipped whole, to its `-->`
/// (`specs/0063` ruling C 1). Entities are not decoded.
fn application(xml: &str) -> Option<&str> {
    element(xml, "Application")
}

/// The text of the first element of the local name `local`, read as
/// [`application`] reads `Application`.
fn element<'a>(xml: &'a str, local: &str) -> Option<&'a str> {
    let wanted = local;
    let mut from = 0;
    while let Some(at) = xml[from..].find('<') {
        let start = from + at + 1;
        let rest = &xml[start..];
        if let Some(comment) = rest.strip_prefix("!--") {
            // A comment that does not close ends the text.
            from = start + 3 + comment.find("-->")? + 3;
            continue;
        }
        let name_len = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/')
            .unwrap_or(rest.len());
        let name = &rest[..name_len];
        let local = match name.split_once(':') {
            Some((prefix, local)) if !prefix.is_empty() && !local.contains(':') => local,
            Some(_) => "",
            None => name,
        };
        if local == wanted {
            let close = rest.find('>')?;
            if rest[..close].ends_with('/') {
                return Some("");
            }
            let text_start = start + close + 1;
            let len = xml[text_start..].find('<')?;
            return Some(&xml[text_start..text_start + len]);
        }
        from = start;
    }
    None
}

/// The sets of cells compared, in the order they are counted and printed:
/// part 2's, the first set's, the second set's and the third set's.
pub const SETS: [&str; 4] = ["part2", "first", "second", "third"];

/// The keys every comparison prints, 0 included.
pub fn keys() -> Vec<String> {
    let mut keys: Vec<String> = [
        "workbook.read",
        "workbook.unreadable",
        "compare.read",
        "compare.unparsed",
        "compare.refused",
        "compare.evaluated",
        "agree.same_double",
        "agree.digits_15",
        "agree.text",
        "agree.boolean",
        "agree.error",
        "differ.number",
        "differ.text",
        "differ.boolean",
        "differ.error",
        "differ.kind",
        "differ.error_value",
        "gap.1_or_more",
        "gap.cached_zero",
        "gap.computed_zero",
        "gap.sign_differs",
        "cell_refused.other_workbook",
        "cell_refused.sheet_range",
        "cell_refused.no_sheet",
        "cell_refused.unknown_sheet",
        "cell_refused.date",
        "cell_refused.unreadable",
    ]
    .iter()
    .map(|k| (*k).to_string())
    .collect();
    keys.extend(GAP_BANDS.iter().map(|(_, k)| (*k).to_string()));
    keys.extend(
        GAP_BANDS
            .iter()
            .map(|(_, k)| k.replacen("gap.", "opgap.", 1)),
    );
    keys.extend(
        [
            "opgap.1_or_more",
            "opgap.no_magnitude",
            "differ.number.formula_precedent",
        ]
        .iter()
        .map(|k| (*k).to_string()),
    );
    for outcome in ["same_double", "digits_15", "differ"] {
        keys.extend(
            DIGIT_BANDS
                .iter()
                .map(|b| format!("digits.cached.{outcome}.{b}")),
        );
    }
    for which in ["precedent_fewest", "precedent_most"] {
        keys.extend(DIGIT_BANDS.iter().map(|b| format!("digits.{which}.{b}")));
    }
    keys.extend(
        [
            "digits.precedent_none",
            "producer.excel",
            "producer.other",
            "producer.absent",
        ]
        .iter()
        .map(|k| (*k).to_string()),
    );
    keys.extend(evaluator_classes().map(|c| format!("refused.{}", c.key())));
    // Part 2's keys, which each later set takes with its prefix.
    let base = keys.clone();
    // The first set: part 2's keys prefixed, and its own.
    let first: Vec<String> = keys.iter().map(|k| format!("first.{k}")).collect();
    keys.extend(first);
    keys.push("first.compare.member_out_of_grid".to_string());
    for f in byfunction::FIRST_SET {
        for what in ["read", "differ", "refused"] {
            keys.push(format!("first.fn.{f}.{what}"));
        }
    }
    // The second set (`specs/0064` P3): part 2's keys prefixed `second.`,
    // and its own by each of the 52 functions.
    let second: Vec<String> = keys
        .iter()
        .filter(|k| !k.starts_with("first."))
        .map(|k| format!("second.{k}"))
        .collect();
    keys.extend(second);
    keys.push("second.compare.member_out_of_grid".to_string());
    keys.extend(TODAY_SOURCES.iter().map(|s| format!("second.today.{s}")));
    for f in byfunction::corpus_functions() {
        for what in ["read", "differ", "refused"] {
            keys.push(format!("second.fn.{f}.{what}"));
        }
    }
    // The third set (`specs/0065` P2): part 2's keys prefixed `third.`,
    // and its own by each of the 52 functions.
    keys.extend(base.iter().map(|k| format!("third.{k}")));
    keys.push("third.compare.member_out_of_grid".to_string());
    for f in byfunction::corpus_functions() {
        for what in ["read", "differ", "refused"] {
            keys.push(format!("third.fn.{f}.{what}"));
        }
    }
    for set in SETS {
        for p in PRODUCERS {
            let mut outcomes: Vec<String> = [
                "read",
                "evaluated",
                "agree.same_double",
                "agree.digits_15",
                "agree.text",
                "agree.boolean",
                "agree.error",
                "differ",
                "unparsed",
                "member_out_of_grid",
            ]
            .iter()
            .map(|k| (*k).to_string())
            .collect();
            outcomes.extend(evaluator_classes().map(|c| format!("refused.{}", c.key())));
            keys.extend(outcomes.iter().map(|o| format!("by.{set}.{p}.{o}")));
        }
    }
    keys
}

/// A cell's cached value, as `kind` and `value` give it.
pub(crate) fn cached(kind: CellKind, value: Option<&str>, sst: &SharedStrings) -> Cached {
    let Some(v) = value else {
        return Ok(Value::Empty);
    };
    match kind {
        CellKind::SharedString => v
            .parse::<u32>()
            .ok()
            .and_then(|i| sst.get(i))
            .map(|t| Value::Text(t.to_string()))
            .ok_or("unreadable"),
        CellKind::InlineString | CellKind::FormulaString => Ok(Value::Text(v.to_string())),
        _ if v.is_empty() => Ok(Value::Empty),
        CellKind::Number => v
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map(Value::Number)
            .ok_or("unreadable"),
        CellKind::Boolean => match v {
            "1" => Ok(Value::Boolean(true)),
            "0" => Ok(Value::Boolean(false)),
            _ => Err("unreadable"),
        },
        CellKind::Error => ErrorValue::from_text(v)
            .map(Value::Error)
            .ok_or("unreadable"),
        CellKind::Date => Err("date"),
    }
}

/// A workbook's cached values: by sheet name in lower case, then by (row,
/// column), each with whether the cell holds a formula.
pub(crate) struct Book {
    sheets: HashMap<String, SheetValues>,
    /// Each sheet's last row and last column in use, by name in lower case.
    used: HashMap<String, (u32, u32)>,
    /// What each sheet's raw part says, by name in lower case (ruling M).
    raw: HashMap<String, diag::Raw>,
    /// The workbook's date system.
    epoch: eval::Epoch,
    /// Today's serial, from the workbook's own `TODAY()` cells.
    today: Option<f64>,
    /// Each worksheet's index in the workbook's sheets, by name in lower
    /// case.
    pub(crate) index: HashMap<String, usize>,
    /// The names, in lower case, of the workbook's sheets that are not
    /// worksheets.
    others: HashSet<String>,
    /// Each defined name's text by its scope (a sheet's index, `None` for
    /// the workbook) and its name in upper case.
    names: HashMap<(Option<usize>, String), String>,
    /// The workbook's tables.
    tables: Vec<TableOf>,
}

/// A table as the workbook holds it: its sheet's name as written and in
/// lower case, its names in upper case, and what the evaluator is given.
struct TableOf {
    sheet: String,
    own: String,
    names: [String; 2],
    table: eval::Table,
}

/// One sheet's cached values by (row, column).
type SheetValues = HashMap<(u32, u32), Stored>;

/// One cell's cached value, whether it holds a formula, and the digits of a
/// number's stored text.
struct Stored {
    value: Cached,
    formula: bool,
    digits: Option<u8>,
    /// Whether the cell's formula (a member: its master's) calls `SUBTOTAL`.
    subtotal: bool,
}

/// The caller of one formula: its own sheet, why a cell was refused, the
/// largest magnitude of a number it gave, and whether a cell it gave holds
/// a formula (ruling L 2).
struct Caller<'a> {
    book: &'a Book,
    own: &'a str,
    /// The formula's own row and column.
    at: (u32, u32),
    refused: Option<&'static str>,
    magnitude: f64,
    formula_precedent: bool,
    fewest: Option<u8>,
    most: Option<u8>,
}

/// The sheet a reference names, by name in lower case, or why the caller
/// refuses it.
fn sheet_name(own: &str, sheet: Option<&eval::Sheet>) -> Result<String, &'static str> {
    match sheet {
        None => Ok(own.to_string()),
        Some(s) if s.workbook.is_some() => Err("other_workbook"),
        Some(s) if s.sheets == Sheets::Range => Err("sheet_range"),
        Some(s) if s.sheets != Sheets::One => Err("no_sheet"),
        Some(s) => Ok(s.name.to_lowercase()),
    }
}

impl Cells for Caller<'_> {
    fn own_cell(&self) -> Option<(u32, u32)> {
        Some(self.at)
    }

    fn used(&mut self, sheet: Option<&eval::Sheet>) -> Option<(u32, u32)> {
        let name = sheet_name(self.own, sheet).ok()?;
        self.book.used.get(&name).copied()
    }

    /// `None` for a sheet that is not a worksheet, as `recalc` answers.
    fn holds_sheet(&mut self, sheet: &eval::Sheet) -> Option<bool> {
        let name = sheet.name.to_lowercase();
        (!self.book.others.contains(&name)).then(|| self.book.index.contains_key(&name))
    }

    /// A hidden row is hidden by a filter when the sheet's first
    /// `autoFilter` holds a `filterColumn` and the row is inside the
    /// filter's rows below its first; any other hidden row is hidden by
    /// hand (planning's rulings N 4 and O 1).
    fn row_state(&mut self, sheet: Option<&eval::Sheet>, row: u32) -> eval::RowState {
        let Some(raw) = sheet_name(self.own, sheet)
            .ok()
            .and_then(|name| self.book.raw.get(&name))
        else {
            return eval::RowState::Shown;
        };
        if !raw.hidden.contains(&row) {
            eval::RowState::Shown
        } else if raw.filter_criterion
            && raw
                .filter_rows
                .is_some_and(|(first, last)| row > first && row <= last)
        {
            eval::RowState::Filtered
        } else {
            eval::RowState::HiddenByHand
        }
    }

    fn date_system(&self) -> eval::Epoch {
        self.book.epoch
    }

    fn today(&self) -> Option<f64> {
        self.book.today
    }

    fn name(&mut self, sheet: Option<&eval::Sheet>, name: &str) -> Option<String> {
        let scope = match sheet {
            None => self.own.to_string(),
            Some(_) => sheet_name(self.own, sheet).ok()?,
        };
        let index = *self.book.index.get(&scope)?;
        let upper = name.to_uppercase();
        self.book
            .names
            .get(&(Some(index), upper.clone()))
            .or_else(|| self.book.names.get(&(None, upper)))
            .cloned()
    }

    fn workbook_name(&mut self, name: &str) -> Option<String> {
        self.book.names.get(&(None, name.to_uppercase())).cloned()
    }

    fn table(&mut self, name: Option<&str>) -> Option<eval::Table> {
        let found = match name {
            Some(n) => {
                let upper = n.to_uppercase();
                self.book.tables.iter().find(|t| t.names.contains(&upper))
            }
            None => self.book.tables.iter().find(|t| {
                let a = &t.table;
                t.own == self.own
                    && (a.top..=a.bottom).contains(&self.at.0)
                    && (a.left..=a.right).contains(&self.at.1)
            }),
        }?;
        let mut table = found.table.clone();
        if found.own != self.own {
            table.sheet = Some(eval::Sheet::named(&found.sheet));
        }
        Some(table)
    }

    fn holds_subtotal(&mut self, cell: &Cell) -> bool {
        sheet_name(self.own, cell.sheet.as_ref())
            .ok()
            .and_then(|name| self.book.sheets.get(&name))
            .and_then(|cells| cells.get(&(cell.row, cell.column)))
            .is_some_and(|stored| stored.subtotal)
    }

    fn value(&mut self, cell: &Cell) -> Option<Value> {
        let sheet = match sheet_name(self.own, cell.sheet.as_ref()) {
            Ok(name) => name,
            Err(why) => return self.refuse(why),
        };
        let Some(cells) = self.book.sheets.get(&sheet) else {
            return self.refuse("unknown_sheet");
        };
        match cells.get(&(cell.row, cell.column)) {
            None => Some(Value::Empty),
            Some(Stored {
                value: Ok(v),
                formula,
                digits,
                ..
            }) => {
                self.formula_precedent |= *formula;
                if let Value::Number(n) = v {
                    self.magnitude = self.magnitude.max(n.abs());
                    if let Some(d) = *digits {
                        self.fewest = Some(self.fewest.map_or(d, |f| f.min(d)));
                        self.most = Some(self.most.map_or(d, |m| m.max(d)));
                    }
                }
                Some(v.clone())
            }
            Some(Stored {
                value: Err(why), ..
            }) => self.refuse(why),
        }
    }
}

impl Caller<'_> {
    fn refuse(&mut self, why: &'static str) -> Option<Value> {
        self.refused = Some(why);
        None
    }
}

/// A value's kind, as a key's part.
pub(crate) fn kind_of(v: &Cached) -> &'static str {
    match v {
        Ok(Value::Number(_)) => "number",
        Ok(Value::Text(_)) => "text",
        Ok(Value::Boolean(_)) => "boolean",
        Ok(Value::Error(_)) => "error",
        Ok(Value::Empty) => "empty",
        Ok(_) => "other",
        Err("date") => "date",
        Err(_) => "unreadable",
    }
}

/// Each operator and operand kind a formula holds, once each, as keys.
fn holds(formula: &parser::Formula) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = Vec::new();
    let mut put = |k: &'static str| {
        if !found.contains(&k) {
            found.push(k);
        }
    };
    let mut stack = vec![&formula.expr];
    while let Some(expr) = stack.pop() {
        match expr {
            Expr::Number(_) => put("number"),
            Expr::Text(_) => put("text"),
            Expr::Boolean(_) => put("boolean"),
            Expr::Error { .. } => put("error"),
            Expr::Reference { qualifier, .. } => put(if qualifier.is_some() {
                "reference_qualified"
            } else {
                "reference"
            }),
            Expr::Group { inner, .. } => {
                put("group");
                stack.push(inner);
            }
            Expr::Prefix { ops, operand } => {
                for (_, op) in ops {
                    put(match op {
                        Prefix::Minus => "prefix_minus",
                        _ => "prefix_plus",
                    });
                }
                stack.push(operand);
            }
            Expr::Percent { operand, .. } => {
                put("percent");
                stack.push(operand);
            }
            Expr::Chain { first, steps } => {
                stack.push(first);
                for step in steps {
                    put(match step.kind {
                        Binary::Add => "add",
                        Binary::Subtract => "subtract",
                        Binary::Multiply => "multiply",
                        Binary::Divide => "divide",
                        Binary::Power => "power",
                        Binary::Concatenate => "concatenate",
                        Binary::Equal
                        | Binary::NotEqual
                        | Binary::Less
                        | Binary::LessOrEqual
                        | Binary::Greater
                        | Binary::GreaterOrEqual => "comparison",
                        _ => "other_operator",
                    });
                    stack.push(&step.right);
                }
            }
            _ => put("other"),
        }
    }
    found
}

/// The band key of a relative gap.
fn gap_band(gap: f64) -> &'static str {
    GAP_BANDS
        .iter()
        .find(|(bound, _)| gap < *bound)
        .map_or("gap.1_or_more", |(_, k)| k)
}

/// The largest magnitude among a formula's number literals, 0 when it has
/// none.
fn literal_magnitude(formula: &parser::Formula) -> f64 {
    let mut largest = 0.0f64;
    let mut stack = vec![&formula.expr];
    while let Some(expr) = stack.pop() {
        match expr {
            Expr::Number(t) => {
                if let Ok(n) = t.text.parse::<f64>()
                    && n.is_finite()
                {
                    largest = largest.max(n.abs());
                }
            }
            Expr::Group { inner, .. } => stack.push(inner),
            Expr::Prefix { operand, .. } | Expr::Percent { operand, .. } => stack.push(operand),
            Expr::Chain { first, steps } => {
                stack.push(first);
                stack.extend(steps.iter().map(|s| &s.right));
            }
            _ => {}
        }
    }
    largest
}

/// What the caller saw of a formula's operands (ruling L 2): the largest
/// magnitude of a number read through [`Cells`], and whether a precedent
/// holds a formula.
struct Operands {
    magnitude: f64,
    formula_precedent: bool,
    fewest: Option<u8>,
    most: Option<u8>,
    cached_digits: Option<u8>,
}

/// Compares a computed value with the cached one, and counts it.
fn compare(
    computed: &Value,
    cached: &Cached,
    formula: &parser::Formula,
    operands: &Operands,
    counts: &mut Counts,
) {
    match (computed, cached) {
        (Value::Number(c), Ok(Value::Number(x))) => {
            let outcome = if c == x {
                "same_double"
            } else if format!("{c:.14e}") == format!("{x:.14e}") {
                "digits_15"
            } else {
                "differ"
            };
            if let Some(d) = operands.cached_digits {
                add(
                    counts,
                    &format!("digits.cached.{outcome}.{}", digit_band(d)),
                    1,
                );
            }
            if c == x {
                add(counts, "agree.same_double", 1);
            } else if outcome == "digits_15" {
                add(counts, "agree.digits_15", 1);
            } else {
                add(counts, "differ.number", 1);
                match (operands.fewest, operands.most) {
                    (Some(f), Some(m)) => {
                        add(
                            counts,
                            &format!("digits.precedent_fewest.{}", digit_band(f)),
                            1,
                        );
                        add(
                            counts,
                            &format!("digits.precedent_most.{}", digit_band(m)),
                            1,
                        );
                    }
                    _ => add(counts, "digits.precedent_none", 1),
                }
                let gap = (c - x).abs() / c.abs().max(x.abs());
                add(counts, gap_band(gap), 1);
                if *x == 0.0 {
                    add(counts, "gap.cached_zero", 1);
                }
                if *c == 0.0 {
                    add(counts, "gap.computed_zero", 1);
                }
                if c.signum() != x.signum() && *c != 0.0 && *x != 0.0 {
                    add(counts, "gap.sign_differs", 1);
                }
                for k in holds(formula) {
                    add(counts, &format!("differ.number.holds.{k}"), 1);
                }
                let magnitude = operands.magnitude.max(literal_magnitude(formula));
                if magnitude > 0.0 {
                    let opgap = (c - x).abs() / magnitude;
                    add(counts, &gap_band(opgap).replacen("gap.", "opgap.", 1), 1);
                } else {
                    add(counts, "opgap.no_magnitude", 1);
                }
                if operands.formula_precedent {
                    add(counts, "differ.number.formula_precedent", 1);
                }
            }
        }
        (Value::Text(c), Ok(Value::Text(x))) => {
            add(counts, if c == x { "agree.text" } else { "differ.text" }, 1);
        }
        (Value::Boolean(c), Ok(Value::Boolean(x))) => add(
            counts,
            if c == x {
                "agree.boolean"
            } else {
                "differ.boolean"
            },
            1,
        ),
        (Value::Error(c), Ok(Value::Error(x))) => {
            add(
                counts,
                if c == x {
                    "agree.error"
                } else {
                    "differ.error"
                },
                1,
            );
            if c != x {
                add(counts, &format!("differ.error.{}_{}", key(*c), key(*x)), 1);
            }
        }
        _ => {
            let (ck, xk) = (kind_of(&Ok(computed.clone())), kind_of(cached));
            let class = if (ck == "error") != (xk == "error") {
                "differ.error_value"
            } else {
                "differ.kind"
            };
            add(counts, class, 1);
            add(counts, &format!("{class}.{ck}_{xk}"), 1);
        }
    }
}

/// An error value's key part: its text in lower case, letters alone.
fn key(e: ErrorValue) -> String {
    e.text()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase()
}

/// A shared formula's master: its text, its row and column, what it holds
/// for the sets, whether it calls `SUBTOTAL`, and whether it calls a
/// function by criteria.
type Master = (String, (u32, u32), byfunction::Holds, bool, bool);

/// A shared formula's member: its master's `si`, its row and column, its
/// cached value and the cached number's stored digits.
type Member = (u32, (u32, u32), Cached, Option<u8>);

/// One formula cell to compare: its own sheet in lower case, its text
/// (`None` for a member moved off the sheet), its own row and column, its
/// cached value and the cached number's stored digits, and the listed
/// functions it calls.
#[derive(Clone)]
struct Candidate {
    own: String,
    text: Option<String>,
    at: (u32, u32),
    value: Cached,
    digits: Option<u8>,
    functions: BTreeSet<String>,
    /// Whether the cell reader reads the formula as an array formula.
    array: bool,
}

/// Evaluates one formula cell against the book's cached values and counts
/// the outcome under part 2's keys, its diagnosis under `diag`'s (ruling
/// M), and the name of the function a refusal names. `listed` is true for
/// a first-set or second-set cell, which the diagnosis reads by its
/// functions.
fn one(
    c: &Candidate,
    listed: bool,
    values: &Book,
    counts: &mut Counts,
    diag: &mut Counts,
) -> Option<String> {
    add(counts, "compare.read", 1);
    let Some(text) = &c.text else {
        add(counts, "compare.member_out_of_grid", 1);
        return None;
    };
    let Ok(formula) = parser::parse(text) else {
        add(counts, "compare.unparsed", 1);
        return None;
    };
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
    match eval::evaluate(&formula, &mut caller) {
        Err(refusal) => {
            add(counts, "compare.refused", 1);
            add(counts, &format!("refused.{}", refusal.class.key()), 1);
            if let Some(why) = caller.refused {
                add(counts, &format!("cell_refused.{why}"), 1);
            }
            refusal.function
        }
        Ok(value) => {
            add(counts, "compare.evaluated", 1);
            let operands = Operands {
                magnitude: caller.magnitude,
                formula_precedent: caller.formula_precedent,
                fewest: caller.fewest,
                most: caller.most,
                cached_digits: c.digits,
            };
            compare(&value, &c.value, &formula, &operands, counts);
            diag::cell(c, text, &value, values, listed, diag);
            None
        }
    }
}

/// The outcome of one cell's counts, as a `by.` key's last part.
fn outcome(local: &Counts) -> String {
    let has = |k: &str| local.get(k).copied().unwrap_or(0) > 0;
    if has("compare.member_out_of_grid") {
        return "member_out_of_grid".to_string();
    }
    if has("compare.unparsed") {
        return "unparsed".to_string();
    }
    if let Some(k) = local.keys().find(|k| k.starts_with("refused.")) {
        return k.clone();
    }
    if let Some(k) = local.keys().find(|k| k.starts_with("agree.")) {
        return k.clone();
    }
    "differ".to_string()
}

/// Compares one cell of a set (one of [`SETS`]) and counts it: its keys
/// (prefixed for the first and second sets), its outcome by producer, the
/// function a refusal names, and for the first and second sets its outcome
/// by each listed function it calls.
fn count_one(c: &Candidate, set: &str, producer: &str, values: &Book, counts: &mut Counts) {
    let listed = set != "part2";
    let prefix = if listed {
        format!("{set}.")
    } else {
        String::new()
    };
    let mut local = Counts::new();
    let mut diag = Counts::new();
    let function = one(c, listed, values, &mut local, &mut diag);
    for (k, n) in &local {
        add(counts, &format!("{prefix}{k}"), *n);
    }
    for (k, n) in &diag {
        add(counts, &format!("diag.{set}.{k}"), *n);
    }
    let outcome = outcome(&local);
    crate::cells::cell(
        "compare",
        set,
        &c.own,
        c.at,
        &outcome,
        c.functions.iter().map(String::as_str),
    );
    add(counts, &format!("by.{set}.{producer}.read"), 1);
    if outcome.starts_with("agree.") || outcome == "differ" {
        add(counts, &format!("by.{set}.{producer}.evaluated"), 1);
    }
    add(counts, &format!("by.{set}.{producer}.{outcome}"), 1);
    if let Some(name) = function {
        let name = if byfunction::corpus_functions().any(|f| f == name) {
            name
        } else {
            "other".to_string()
        };
        add(counts, &format!("{prefix}refused_function.{name}"), 1);
    }
    if listed {
        for f in &c.functions {
            add(counts, &format!("{set}.fn.{f}.read"), 1);
            if outcome == "differ" {
                add(counts, &format!("{set}.fn.{f}.differ"), 1);
            } else if outcome.starts_with("refused.") {
                add(counts, &format!("{set}.fn.{f}.refused"), 1);
            }
        }
    }
}

/// A shared formula's text moved by `rows` and `columns`, as a member
/// placed that far from its master reads it: each reference component not
/// held by `$` moves; `None` when one leaves the sheet or the text does
/// not split.
pub(crate) fn translate(text: &str, rows: i64, columns: i64) -> Option<String> {
    let spans = emend::refs::spans(text).ok()?;
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for span in &spans {
        let Kind::Reference(reference) = &span.kind else {
            continue;
        };
        for component in &reference.components {
            let row = component.axis == Axis::Row;
            let (by, max) = if row {
                (rows, eval::area::MAX_ROW)
            } else {
                (columns, eval::area::MAX_COLUMN)
            };
            if component.absolute || by == 0 {
                continue;
            }
            let moved = i64::from(component.index) + by;
            if moved < 1 || moved > i64::from(max) {
                return None;
            }
            out.push_str(&text[last..component.range.start]);
            if row {
                out.push_str(&moved.to_string());
            } else {
                out.push_str(&letters(moved));
            }
            last = component.range.end;
        }
    }
    out.push_str(&text[last..]);
    Some(out)
}

/// Whether a formula's whole text is `TODAY()`, case and spaces around it
/// ignored.
fn is_today(text: &str) -> bool {
    text.trim().eq_ignore_ascii_case("TODAY()")
}

/// Today's serial from the cached values of a workbook's `TODAY()` cells:
/// the number they all hold, when there is at least one; else none.
fn today_of(todays: &[Cached]) -> Option<f64> {
    match todays.split_first() {
        Some((Ok(Value::Number(n)), rest)) if rest.iter().all(|v| *v == Ok(Value::Number(*n))) => {
            Some(*n)
        }
        _ => None,
    }
}

/// A column's letters, `A` for 1.
fn letters(mut n: i64) -> String {
    let mut out = Vec::new();
    while n > 0 {
        let rem = (n - 1) % 26;
        // 0 to 25.
        out.push(b'A' + rem as u8);
        n = (n - 1) / 26;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// The criteria count's fixed keys ([`criteria::keys`]).
pub fn criteria_keys() -> Vec<String> {
    criteria::keys()
}

/// The workbook's last-modified day as a serial of its date system
/// (planning's ruling L 1): the text of the first `modified` element of the
/// package entry `docProps/core.xml` (the name Excel writes; the root
/// relationship is not followed), its first ten characters read as a
/// year, month and day. `None` when the entry, the element or the day is
/// missing or does not read.
fn saved_day<R: Read + Seek>(package: &mut Package<R>, epoch: eval::Epoch) -> Option<f64> {
    let index = package.part(b"docProps/core.xml")?;
    let mut bytes = Vec::new();
    package
        .read_part(index)
        .ok()?
        .read_to_end(&mut bytes)
        .ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let day = element(&text, "modified")?.trim().get(..10)?;
    let b = day.as_bytes();
    if b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    match eval::dates::text_to_date(day, epoch, None) {
        eval::dates::DateText::Serial(n) => Some(n),
        _ => None,
    }
}

/// Where a workbook's today came from (ruling L 1), as a key's last part.
pub const TODAY_SOURCES: [&str; 5] = ["cell", "saved_day", "day_before", "day_after", "none"];

/// A workbook as the comparison reads it: its cached values, the cells of
/// each set, the cells that call a function by criteria, and its producer's
/// key.
pub(crate) struct Loaded {
    /// Whether a cell's formula is `TODAY()` alone.
    today_cells: bool,
    /// The last-modified day, from the document properties.
    saved: Option<f64>,
    pub(crate) values: Book,
    part2: Vec<Candidate>,
    first: Vec<Candidate>,
    second: Vec<Candidate>,
    third: Vec<Candidate>,
    criteria: Vec<Candidate>,
    pub(crate) producer_key: &'static str,
    /// Every formula cell, for `--whole` ([`whole`]).
    pub(crate) all: Vec<whole::Cell>,
}

/// The comparison's counts of one workbook. Any refusal of emend's reader
/// makes the whole workbook unreadable; nothing of the refusal is kept.
pub fn book<R: Read + Seek + 'static>(reader: R) -> Result<Counts, ()> {
    let mut loaded = load(reader)?;
    let mut counts = Counts::new();
    let producer_key = loaded.producer_key;
    add(&mut counts, producer_key, 1);
    let producer = producer_key
        .strip_prefix("producer.")
        .unwrap_or(producer_key);
    let source = choose_today(&mut loaded);
    add(&mut counts, &format!("second.today.{source}"), 1);
    let sets = [&loaded.part2, &loaded.first, &loaded.second, &loaded.third];
    for (set, cells) in SETS.iter().zip(sets) {
        for c in cells {
            count_one(c, set, producer, &loaded.values, &mut counts);
        }
    }
    Ok(counts)
}

/// Chooses the workbook's today (ruling L 1) and gives its source. A cell
/// whose formula is `TODAY()` alone gives it as before (`cell`, or `none`
/// when such cells disagree). Else the last-modified day, the day before
/// and the day after are tried in that order: the first under which every
/// second-set cell that calls `TODAY` and is evaluated agrees is taken (a
/// refused cell is not asked, ruling O 3 of specs/0064); when none is, the
/// saved day itself, and the cells' differences stay differences. No saved
/// day: `none`, and `TODAY` stays refused.
fn choose_today(loaded: &mut Loaded) -> &'static str {
    if loaded.today_cells {
        return if loaded.values.today.is_some() {
            "cell"
        } else {
            "none"
        };
    }
    let Some(saved) = loaded.saved else {
        return "none";
    };
    let calls: Vec<&Candidate> = loaded
        .second
        .iter()
        .filter(|c| c.functions.contains("TODAY"))
        .collect();
    for (day, source) in [
        (saved, "saved_day"),
        (saved - 1.0, "day_before"),
        (saved + 1.0, "day_after"),
    ] {
        loaded.values.today = Some(day);
        // Ruling O 3 of specs/0064: the evaluated cells alone are asked;
        // a cell refused, unparsed or off the grid neither passes nor
        // fails a candidate.
        let all_agree = calls.iter().all(|c| {
            let mut local = Counts::new();
            let mut diag = Counts::new();
            one(c, true, &loaded.values, &mut local, &mut diag);
            outcome(&local) != "differ"
        });
        if all_agree {
            return source;
        }
    }
    loaded.values.today = Some(saved);
    "saved_day"
}

/// The producer key of one workbook (`producer.<excel|other|absent>`),
/// for `--graph`.
pub(crate) fn producer_key<R: Read + Seek + 'static>(reader: R) -> Result<&'static str, ()> {
    let mut package = Package::open(reader).map_err(|_| ())?;
    Ok(producer(&mut package))
}

/// Each compared cell's set and outcome (as [`outcome`] gives it), by its
/// sheet's name in lower case and its (row, column), with today chosen as
/// [`book()`] chooses it; for `--graph`'s once-volatile cells
/// (`specs/0065`, "The survey for part 5 (P1)").
pub(crate) type Outcomes = HashMap<(String, (u32, u32)), (&'static str, String)>;

/// The outcomes of one workbook ([`Outcomes`]).
pub(crate) fn outcomes<R: Read + Seek + 'static>(reader: R) -> Result<Outcomes, ()> {
    let mut loaded = load(reader)?;
    choose_today(&mut loaded);
    let mut out = Outcomes::new();
    let sets = [&loaded.part2, &loaded.first, &loaded.second, &loaded.third];
    for (set, cells) in SETS.iter().zip(sets) {
        for c in cells {
            let mut local = Counts::new();
            let mut diag = Counts::new();
            one(c, *set != "part2", &loaded.values, &mut local, &mut diag);
            out.insert((c.own.clone(), c.at), (*set, outcome(&local)));
        }
    }
    Ok(out)
}

/// The criteria operands' counts of one workbook ([`criteria`]). Any
/// refusal of emend's reader makes the whole workbook unreadable.
pub fn criteria_book<R: Read + Seek + 'static>(reader: R) -> Result<Counts, ()> {
    let loaded = load(reader)?;
    let mut counts = Counts::new();
    let producer_key = loaded.producer_key;
    add(&mut counts, producer_key, 1);
    let producer = producer_key
        .strip_prefix("producer.")
        .unwrap_or(producer_key);
    for c in &loaded.criteria {
        criteria::cell(c, producer, &loaded.values, &mut counts);
    }
    Ok(counts)
}

/// Reads one workbook for the comparison and the criteria count.
pub(crate) fn load<R: Read + Seek + 'static>(reader: R) -> Result<Loaded, ()> {
    let mut package = Package::open(reader).map_err(|_| ())?;
    let workbook = package.workbook().map_err(|_| ())?.clone();
    let sst = package.shared_strings().map_err(|_| ())?;
    let defined: std::collections::BTreeSet<String> = workbook
        .defined_names()
        .iter()
        .map(|d| d.name.to_ascii_uppercase())
        .collect();
    let mut values = Book {
        sheets: HashMap::new(),
        used: HashMap::new(),
        raw: HashMap::new(),
        epoch: if workbook.date1904 {
            eval::Epoch::Y1904
        } else {
            eval::Epoch::Y1900
        },
        today: None,
        index: HashMap::new(),
        others: workbook
            .sheets
            .iter()
            .filter(|s| s.kind != SheetKind::Worksheet)
            .map(|s| s.name.to_lowercase())
            .collect(),
        names: workbook
            .defined_names()
            .iter()
            .map(|d| {
                (
                    (d.sheet.map(|s| s as usize), d.name.to_uppercase()),
                    d.text.clone(),
                )
            })
            .collect(),
        tables: Vec::new(),
    };
    // The cached values of the workbook's own `TODAY()` cells.
    let mut todays: Vec<Cached> = Vec::new();
    let mut part2: Vec<Candidate> = Vec::new();
    let mut first: Vec<Candidate> = Vec::new();
    let mut second: Vec<Candidate> = Vec::new();
    let mut third: Vec<Candidate> = Vec::new();
    let mut by_criteria: Vec<Candidate> = Vec::new();
    let mut all: Vec<whole::Cell> = Vec::new();
    for (index, sheet) in workbook
        .sheets
        .iter()
        .enumerate()
        .filter(|(_, s)| s.kind == SheetKind::Worksheet)
    {
        let own_upper = sheet.name.to_ascii_uppercase();
        let own = sheet.name.to_lowercase();
        values.index.entry(own.clone()).or_insert(index);
        // A sheet whose tables do not read gives none.
        for t in package.tables(&sheet.part).unwrap_or_default() {
            values.tables.push(TableOf {
                sheet: sheet.name.clone(),
                own: own.clone(),
                names: [t.name.to_uppercase(), t.display_name.to_uppercase()],
                table: eval::Table::new(
                    None,
                    (t.area.first.row, t.area.first.col),
                    (t.area.last.row, t.area.last.col),
                    t.header_row,
                    t.totals_row,
                    t.columns.clone(),
                ),
            });
        }
        let ctx = Context {
            own_sheet: &own_upper,
            defined: &defined,
        };
        let mut cells_of: SheetValues = HashMap::new();
        // Masters by `si`.
        let mut masters: HashMap<u32, Master> = HashMap::new();
        // Members: `si`, row and column, cached value, digits.
        let mut members: Vec<Member> = Vec::new();
        // For `--whole`: each master's flags by `si`, and each member's
        // `si` and place in `all`.
        let mut master_flags: HashMap<u32, crate::analyse::Flags> = HashMap::new();
        let mut member_slots: Vec<(u32, usize)> = Vec::new();
        let cells = package.cells(&sheet.part).map_err(|_| ())?;
        for cell in cells {
            let cell = cell.map_err(|_| ())?;
            let at = (cell.reference.row, cell.reference.col);
            let value = cached(cell.kind, cell.value.as_deref(), &sst);
            let digits = match (&value, cell.kind) {
                (Ok(Value::Number(_)), CellKind::Number) => {
                    cell.value.as_deref().and_then(stored_digits)
                }
                _ => None,
            };
            let mut subtotal = false;
            if let Some(formula) = &cell.formula {
                let step = book::step(formula, &ctx);
                all.push(whole::Cell::of(
                    &step,
                    &own,
                    index,
                    at,
                    &formula.text,
                    value.clone(),
                    digits,
                ));
                match step {
                    Step::Text(shape, facts) => {
                        if is_today(&formula.text) {
                            todays.push(value.clone());
                        }
                        subtotal = facts.counts.get("function.SUBTOTAL").copied().unwrap_or(0) > 0;
                        let h = byfunction::holds(&facts.counts, &facts.flags);
                        let key = book::cached_key(cell.kind, cell.value.as_deref());
                        let candidate = || Candidate {
                            own: own.clone(),
                            text: Some(formula.text.clone()),
                            at,
                            value: value.clone(),
                            digits,
                            functions: h.functions.clone(),
                            array: formula.kind == emend::cells::FormulaKind::Array,
                        };
                        if book::plan_key(Some(facts.flags), shape, key) == "plan.part2" {
                            part2.push(candidate());
                        }
                        if h.first_set {
                            first.push(candidate());
                        }
                        if h.second_set {
                            second.push(candidate());
                        }
                        if h.third_set {
                            third.push(candidate());
                        }
                        let calls_criteria = criteria::calls(&facts.counts);
                        if calls_criteria {
                            by_criteria.push(candidate());
                        }
                        if let emend::cells::FormulaKind::Shared {
                            index,
                            master: true,
                        } = formula.kind
                        {
                            master_flags.insert(index, facts.flags);
                            masters.insert(
                                index,
                                (formula.text.clone(), at, h, subtotal, calls_criteria),
                            );
                        }
                    }
                    Step::Member(index) => {
                        member_slots.push((index, all.len() - 1));
                        members.push((index, at, value.clone(), digits));
                    }
                    Step::EmptyText => {}
                }
            }
            cells_of.insert(
                at,
                Stored {
                    value,
                    formula: cell.formula.is_some(),
                    digits,
                    subtotal,
                },
            );
        }
        for (index, slot) in member_slots {
            let master = masters
                .get(&index)
                .map(|(text, from, ..)| (text.as_str(), *from));
            all[slot].take_master(master, master_flags.get(&index));
        }
        for (index, at, value, digits) in members {
            let Some((text, from, h, subtotal, calls_criteria)) = masters.get(&index) else {
                continue;
            };
            if is_today(text) {
                todays.push(value.clone());
            }
            if let Some(stored) = cells_of.get_mut(&at) {
                stored.subtotal = *subtotal;
            }
            if h.first_set || h.second_set || h.third_set || *calls_criteria {
                let member = Candidate {
                    own: own.clone(),
                    text: translate(
                        text,
                        i64::from(at.0) - i64::from(from.0),
                        i64::from(at.1) - i64::from(from.1),
                    ),
                    at,
                    value,
                    digits,
                    functions: h.functions.clone(),
                    array: false,
                };
                if *calls_criteria {
                    by_criteria.push(member.clone());
                }
                if h.first_set {
                    first.push(member);
                } else if h.second_set {
                    second.push(member);
                } else if h.third_set {
                    third.push(member);
                }
            }
        }
        let used = cells_of.keys().fold((0, 0), |(r, c), (row, column)| {
            (r.max(*row), c.max(*column))
        });
        values.used.entry(own.clone()).or_insert(used);
        // The raw part, read again for the diagnosis (ruling M) and for the
        // caller's row states and merged ranges (rulings O 1 and O 2); a
        // part that does not read leaves the sheet's answers `unknown`,
        // its rows shown and no range merged.
        if let Some(index) = package.part(&sheet.part) {
            let mut bytes = Vec::new();
            if let Ok(mut part) = package.read_part(index)
                && part.read_to_end(&mut bytes).is_ok()
            {
                values
                    .raw
                    .entry(own.clone())
                    .or_insert_with(|| diag::raw(&bytes));
            }
        }
        values.sheets.entry(own).or_insert(cells_of);
    }
    values.today = today_of(&todays);
    let saved = saved_day(&mut package, values.epoch);
    Ok(Loaded {
        today_cells: !todays.is_empty(),
        saved,
        values,
        part2,
        first,
        second,
        third,
        criteria: by_criteria,
        producer_key: producer(&mut package),
        all,
    })
}

#[cfg(test)]
pub(crate) mod tests;
