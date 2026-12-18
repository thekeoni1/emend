//! The reference cases (`specs/0068-calc-functions-third-set.md`, "The
//! reference run and the size (P3)", planning's rulings F 3 to F 5 and G;
//! `specs/0069`, "The reference run and the size (P4)", and its ruling J):
//! `--cases-write`, `--cases-plant` and `--cases-compare`.
//!
//! # The case file
//!
//! `cases/0068.txt` and `cases/0069.txt`, ASCII, every value fictional. One
//! case a line, five fields separated by tabs: an id (`[a-z0-9-]+`,
//! unique), the function it is counted under, the formula without `=`, the
//! inputs and a tag. In the formula `$1` to `$9` name the case's input
//! cells; the inputs, `-` for none or else separated by `|`, are written
//! into the case's own row from column C: a number, `TRUE` or `FALSE`, a
//! text in double quotes, an error, or nothing for an empty cell (so an
//! empty field is one empty cell). The tag is `-` or one of the named
//! choices the header line `# tags: ...` lists. A line that starts with `#`
//! is a comment. The two cases whose function is `control` are the controls
//! of recalculation.
//!
//! Two forms specs/0069 ruling J 3 added, neither in `0068.txt`, so that
//! file reads as before:
//! - inside a quoted input text, `\u{XXXX}` (one to six hex digits) is
//!   that character and `\\` a backslash, so a character outside ASCII
//!   can be written in an ASCII file;
//! - the inputs may hold one `;`: the values after it are a second row,
//!   written from column C of row r + [`SECOND_ROW`], and `@1` to `@9` in
//!   the formula name those cells as `$1` to `$9` name row r's.
//!
//! # `--cases-write <cases> <out.xlsx>`
//!
//! The workbook, built by emend's own calls ([`write()`]): one worksheet,
//! line n's case in row n (comments not counted), its id as text at A,
//! its formula at B and its inputs from C (its second row's, if any, at
//! row n + [`SECOND_ROW`]). Each case's formula cell caches
//! the text `stale`, which no case gives, and each control's the number
//! 999, where 6 is right. The workbook asks for no full calculation on
//! load.
//!
//! # `--cases-plant <cases> <copy.xlsx> <id> <out.xlsx>`
//!
//! The copy with one case's cached value changed ([`plant`]): a number n
//! becomes n + 1, any other value the number 12345. It is the control of
//! the spec: a reference value changed must be counted a difference.
//!
//! # `--cases-compare <cases> <generated.xlsx> <copy.xlsx>`
//!
//! emend-calc's side: the generated workbook, each case's formula given to
//! `emend_calc::recalc::recalculate` as an edit of its own cell to the same
//! formula, so each is evaluated, with the fixed fictional date and time
//! [`NOW`] (specs/0069 ruling J 3); the value it writes, or the class it
//! keeps the cell for. A case tagged [`NO_DATE_TAG`] takes its value from a
//! second recalculation given no date. LibreOffice's side: the copy's
//! cached value at the same cell. They are compared by
//! `harness::agreement_lo`, the rule of `docs/measurements.md`
//! ("Calculation") with LibreOffice's two-step rounding (specs/0065 ruling
//! W 4). It prints:
//!
//! - `summary` lines: the date and time given, the cases written (the
//!   file's case lines), the cases read (those whose copy cell holds a
//!   value), the copy cells still `stale`, the cases that agree, differ and
//!   are refused, and of those the untagged ones; the tagged cases that
//!   agree, and of those the ones whose tag names a cause in LibreOffice
//!   (`LO-`), which ruling J 5 makes a finding;
//! - `tagged_agree` lines: by tag, the tagged cases that agree;
//! - `control` lines: each control's copy value and whether it is 6;
//! - `function` lines: by function, read, agree, differ, refused;
//! - `agree` lines: by agreement;
//! - `differ` lines: id, function, tag, emend-calc's value and the copy's;
//! - `refused` lines: id, function, tag, the class and the copy's value.
//!
//! Every value printed is a case's, and fictional. No corpus is read.

use std::collections::{BTreeMap, HashSet};
use std::io::{Cursor, Write};

use emend::cache::Cached as Written;
use emend::cells::CellRef;
use emend::package::Package;
use emend_calc::recalc::{self, Edit, To};
use emend_calc::value::Value;

use crate::compare::Cached;
use crate::harness;

/// The text each case's formula cell caches in the generated workbook.
pub const STALE: &str = "stale";

/// The value each control caches, wrong on purpose, and the right one.
pub const CONTROL_CACHED: f64 = 999.0;
/// The value each control must come back with.
pub const CONTROL_RIGHT: f64 = 6.0;

/// The function name the control lines carry.
pub const CONTROL: &str = "control";

/// How far below its case's row a second input row is written.
pub const SECOND_ROW: u32 = 10_000;

/// The tag whose cases are computed with no date (specs/0069 ruling J 3).
pub const NO_DATE_TAG: &str = "D11-now-no-date";

/// The start of a tag that names a cause in LibreOffice.
pub const CAUSE_PREFIX: &str = "LO-";

/// The fixed, fictional date and time emend-calc is given: NOW's, and
/// TODAY's day (specs/0069 ruling J 3).
pub const NOW: emend::DateTime = emend::DateTime {
    year: 2027,
    month: 3,
    day: 9,
    hour: 14,
    minute: 25,
    second: 36,
    millisecond: 0,
};

/// One input cell.
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    /// A number, with its text as the file writes it.
    Number(String),
    /// A boolean.
    Boolean(bool),
    /// A text.
    Text(String),
    /// An error, by its text.
    Error(String),
    /// An empty cell.
    Empty,
}

/// One case.
#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    /// Its id.
    pub id: String,
    /// The function it is counted under, or [`CONTROL`].
    pub function: String,
    /// The formula as the file writes it, `$1` to `$9` unexpanded.
    pub formula: String,
    /// The inputs, from column C.
    pub inputs: Vec<Input>,
    /// The second row's inputs, from column C of row r + [`SECOND_ROW`].
    pub second: Vec<Input>,
    /// `-` or a named choice.
    pub tag: String,
}

/// The case file read: the tags its header lists and the cases in order.
#[derive(Clone, Debug, PartialEq)]
pub struct File {
    /// The tags of the header line.
    pub tags: Vec<String>,
    /// The cases.
    pub cases: Vec<Case>,
}

/// The errors an input may be.
const ERRORS: [&str; 7] = [
    "#NULL!", "#DIV/0!", "#VALUE!", "#REF!", "#NAME?", "#NUM!", "#N/A",
];

/// A quoted input's text with `\u{XXXX}` and `\\` read.
fn unescape(inner: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('u') if chars.next() == Some('{') => {
                let mut hex = String::new();
                let mut closed = false;
                for d in chars.by_ref() {
                    if d == '}' {
                        closed = true;
                        break;
                    }
                    hex.push(d);
                }
                let ch = (closed && (1..=6).contains(&hex.len()))
                    .then(|| u32::from_str_radix(&hex, 16).ok())
                    .flatten()
                    .and_then(char::from_u32)
                    .ok_or(format!("an escape does not read: \\u{{{hex}}}"))?;
                out.push(ch);
            }
            _ => return Err(format!("a backslash that is no escape: {inner}")),
        }
    }
    Ok(out)
}

/// One row's input fields.
fn inputs_of(row: &str) -> Result<Vec<Input>, String> {
    row.split('|').map(input).collect()
}

/// One input field.
fn input(field: &str) -> Result<Input, String> {
    if field.is_empty() {
        return Ok(Input::Empty);
    }
    if field == "TRUE" || field == "FALSE" {
        return Ok(Input::Boolean(field == "TRUE"));
    }
    if let Some(inner) = field.strip_prefix('"').and_then(|f| f.strip_suffix('"'))
        && field.len() >= 2
        && !inner.contains('"')
    {
        return unescape(inner).map(Input::Text);
    }
    if ERRORS.contains(&field) {
        return Ok(Input::Error(field.to_string()));
    }
    match field.parse::<f64>() {
        Ok(n) if n.is_finite() => Ok(Input::Number(field.to_string())),
        _ => Err(format!("an input does not read: {field}")),
    }
}

/// Reads the case file.
///
/// # Errors
///
/// A line that does not read, an id that is not unique, a tag the header
/// does not list, or no header.
pub fn parse(text: &str) -> Result<File, String> {
    let mut tags = None;
    let mut cases = Vec::new();
    let mut ids = HashSet::new();
    for (n, line) in text.lines().enumerate() {
        let n = n + 1;
        if let Some(rest) = line.strip_prefix("# tags: ") {
            tags = Some(rest.split(' ').map(str::to_string).collect::<Vec<_>>());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let [id, function, formula, inputs, tag] = fields[..] else {
            return Err(format!("line {n}: not five fields"));
        };
        let id_ok = !id.is_empty()
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !id_ok || !ids.insert(id.to_string()) {
            return Err(format!(
                "line {n}: an id that is not unique or not [a-z0-9-]+"
            ));
        }
        if formula.is_empty() || formula.starts_with('=') {
            return Err(format!("line {n}: a formula"));
        }
        let (inputs, second) = if inputs == "-" {
            (Vec::new(), Vec::new())
        } else {
            let (first, second) = match inputs.split_once(';') {
                Some((a, b)) => (a, Some(b)),
                None => (inputs, None),
            };
            let first = inputs_of(first).map_err(|e| format!("line {n}: {e}"))?;
            let second = match second {
                Some(b) => inputs_of(b).map_err(|e| format!("line {n}: {e}"))?,
                None => Vec::new(),
            };
            (first, second)
        };
        if inputs.len() > 9 || second.len() > 9 {
            return Err(format!("line {n}: more than nine inputs in a row"));
        }
        // Each placeholder names an input the line gives.
        for k in 1..=9u8 {
            if formula.contains(&format!("${k}")) && usize::from(k) > inputs.len() {
                return Err(format!("line {n}: ${k} names no input"));
            }
            if formula.contains(&format!("@{k}")) && usize::from(k) > second.len() {
                return Err(format!("line {n}: @{k} names no input"));
            }
        }
        let listed = tags
            .as_ref()
            .ok_or(format!("line {n}: a case before the tags"))?;
        if tag != "-" && !listed.iter().any(|t| t == tag) {
            return Err(format!("line {n}: a tag the header does not list"));
        }
        cases.push(Case {
            id: id.to_string(),
            function: function.to_string(),
            formula: formula.to_string(),
            inputs,
            second,
            tag: tag.to_string(),
        });
    }
    if cases.len() >= SECOND_ROW as usize {
        return Err(format!("{SECOND_ROW} cases or more"));
    }
    Ok(File {
        tags: tags.ok_or("no tags line")?,
        cases,
    })
}

/// A column's letters, from 1.
fn letters(mut col: u32) -> String {
    let mut out = Vec::new();
    while col > 0 {
        col -= 1;
        out.push(b'A' + (col % 26) as u8);
        col /= 26;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// The column of input k (from 1): C for the first.
fn input_col(k: u32) -> u32 {
    2 + k
}

/// The formula with `$1` to `$9` made the cells of row `row`, and `@1` to
/// `@9` those of row `row` + [`SECOND_ROW`].
pub fn expand(formula: &str, row: u32) -> String {
    let mut out = String::new();
    let mut chars = formula.chars().peekable();
    while let Some(c) = chars.next() {
        if (c == '$' || c == '@')
            && let Some(d) = chars
                .peek()
                .and_then(|d| d.to_digit(10))
                .filter(|d| *d >= 1)
        {
            chars.next();
            let r = if c == '@' { row + SECOND_ROW } else { row };
            out.push_str(&format!("{}{r}", letters(input_col(d))));
            continue;
        }
        out.push(c);
    }
    out
}

/// A text escaped for XML.
fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The row of the case at `index` (from 0).
fn row_of(index: usize) -> u32 {
    u32::try_from(index + 1).unwrap_or(u32::MAX)
}

/// The cells of one row's inputs, from column C of row `r`.
fn input_cells(rows: &mut String, inputs: &[Input], r: u32) {
    for (k, value) in inputs.iter().enumerate() {
        let at = format!("{}{r}", letters(input_col(k as u32 + 1)));
        match value {
            Input::Empty => {}
            Input::Number(n) => rows.push_str(&format!("<c r=\"{at}\"><v>{n}</v></c>")),
            Input::Boolean(b) => rows.push_str(&format!(
                "<c r=\"{at}\" t=\"b\"><v>{}</v></c>",
                u8::from(*b)
            )),
            Input::Text(t) => rows.push_str(&format!(
                "<c r=\"{at}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                xml(t)
            )),
            Input::Error(e) => {
                rows.push_str(&format!("<c r=\"{at}\" t=\"e\"><v>{}</v></c>", xml(e)));
            }
        }
    }
}

/// The generated workbook.
///
/// # Errors
///
/// emend's, from its template and its write.
pub fn write(file: &File) -> Result<Vec<u8>, emend::Error> {
    let mut rows = String::new();
    // The second rows, after every case's row, in order.
    let mut seconds = String::new();
    for (i, case) in file.cases.iter().enumerate() {
        let r = row_of(i);
        rows.push_str(&format!(
            "<row r=\"{r}\"><c r=\"A{r}\" t=\"inlineStr\"><is><t>{}</t></is></c>",
            xml(&case.id)
        ));
        let f = xml(&expand(&case.formula, r));
        if case.function == CONTROL {
            rows.push_str(&format!(
                "<c r=\"B{r}\"><f>{f}</f><v>{CONTROL_CACHED}</v></c>"
            ));
        } else {
            rows.push_str(&format!(
                "<c r=\"B{r}\" t=\"str\"><f>{f}</f><v>{STALE}</v></c>"
            ));
        }
        input_cells(&mut rows, &case.inputs, r);
        rows.push_str("</row>");
        if !case.second.is_empty() {
            let r2 = r + SECOND_ROW;
            seconds.push_str(&format!("<row r=\"{r2}\">"));
            input_cells(&mut seconds, &case.second, r2);
            seconds.push_str("</row>");
        }
    }
    rows.push_str(&seconds);
    let sheet = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
         <sheetData>{rows}</sheetData></worksheet>"
    );
    let mut package = Package::new()?;
    if package.workbook()?.full_calc_on_load {
        return Err(emend::Error::Package(
            "the template asks for a full calculation on load",
        ));
    }
    package.replace_part(
        b"xl/worksheets/sheet1.xml",
        emend::replacement_from_reader(Cursor::new(sheet)),
    );
    let mut out = Vec::new();
    package.write_to(&mut out)?;
    Ok(out)
}

/// The first worksheet's part and name.
fn first_sheet(package: &mut Package<Cursor<Vec<u8>>>) -> Result<(Vec<u8>, String), ()> {
    let workbook = package.workbook().map_err(|_| ())?;
    let sheet = workbook.sheets.first().ok_or(())?;
    Ok((sheet.part.clone(), sheet.name.clone()))
}

/// The cached value of column B of each case's row in `bytes`, by row.
fn copy_values(bytes: &[u8], rows: u32) -> Result<BTreeMap<u32, Cached>, ()> {
    let mut package = Package::open(Cursor::new(bytes.to_vec())).map_err(|_| ())?;
    let (part, _) = first_sheet(&mut package)?;
    let wanted: HashSet<(u32, u32)> = (1..=rows).map(|r| (r, 2)).collect();
    Ok(harness::values_at(&mut package, &part, &wanted)?
        .into_iter()
        .map(|((r, _), v)| (r, v))
        .collect())
}

/// The copy with the case `id`'s cached value changed.
///
/// # Errors
///
/// No such case, a copy that does not read, or emend's write.
pub fn plant(file: &File, copy: &[u8], id: &str) -> Result<Vec<u8>, String> {
    let index = file
        .cases
        .iter()
        .position(|c| c.id == id)
        .ok_or("no such case")?;
    let row = row_of(index);
    let values = copy_values(copy, row).map_err(|()| "the copy does not read")?;
    let new = match values.get(&row) {
        Some(Ok(Value::Number(n))) => Written::Number(n + 1.0),
        _ => Written::Number(12345.0),
    };
    let mut package =
        Package::open(Cursor::new(copy.to_vec())).map_err(|_| "the copy does not read")?;
    let (part, _) = first_sheet(&mut package).map_err(|()| "the copy has no worksheet")?;
    let formula = expand(&file.cases[index].formula, row);
    package.set_formula_with_value(&part, CellRef { row, col: 2 }, formula, new);
    let mut out = Vec::new();
    package
        .write_to(&mut out)
        .map_err(|e| format!("the planted copy's write: {e}"))?;
    Ok(out)
}

/// emend-calc's side: each case's value, or the class its cell was kept
/// for, by row. The cases tagged [`NO_DATE_TAG`] are taken from a second
/// recalculation given no date; every other case from the first, given
/// [`NOW`].
fn computed(
    file: &File,
    generated: &[u8],
) -> Result<BTreeMap<u32, Result<Cached, String>>, String> {
    let mut out = recalculated(file, generated, Some(NOW))?;
    let no_date: Vec<u32> = file
        .cases
        .iter()
        .enumerate()
        .filter(|(_, c)| c.tag == NO_DATE_TAG)
        .map(|(i, _)| row_of(i))
        .collect();
    if !no_date.is_empty() {
        let mut without = recalculated(file, generated, None)?;
        for row in no_date {
            match without.remove(&row) {
                Some(v) => out.insert(row, v),
                None => out.remove(&row),
            };
        }
    }
    Ok(out)
}

/// One recalculation of every case, given `now` or no date.
fn recalculated(
    file: &File,
    generated: &[u8],
    now: Option<emend::DateTime>,
) -> Result<BTreeMap<u32, Result<Cached, String>>, String> {
    let mut package =
        Package::open(Cursor::new(generated.to_vec())).map_err(|_| "the generated workbook")?;
    let (_, sheet) = first_sheet(&mut package).map_err(|()| "no worksheet")?;
    let edits: Vec<Edit> = file
        .cases
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let row = row_of(i);
            Edit {
                sheet: sheet.clone(),
                cell: CellRef { row, col: 2 },
                to: To::Formula(expand(&c.formula, row)),
            }
        })
        .collect();
    let report = recalc::recalculate(&mut package, &edits, now)
        .map_err(|e| format!("recalculate: {}", harness::error_key(&e)))?;
    let mut out = BTreeMap::new();
    for (at, w) in &report.written {
        out.insert(at.cell.row, Ok(harness::of_written(w)));
    }
    for (at, class) in &report.kept {
        out.insert(at.cell.row, Err(harness::class_key(class)));
    }
    Ok(out)
}

/// A value as the output prints it: fictional, so whole.
pub fn show(v: &Cached) -> String {
    match v {
        Ok(Value::Number(n)) => format!("{n:?}"),
        Ok(Value::Text(t)) => format!("{:?}", t),
        Ok(Value::Boolean(b)) => if *b { "TRUE" } else { "FALSE" }.to_string(),
        Ok(Value::Error(e)) => e.text().to_string(),
        Ok(Value::Empty) => "(empty)".to_string(),
        Ok(_) => "(other)".to_string(),
        Err(why) => format!("(unreadable: {why})"),
    }
}

/// The counts of one function: read, agree, differ, refused.
#[derive(Default)]
struct Tally {
    read: u64,
    agree: u64,
    differ: u64,
    refused: u64,
}

/// The comparison; whether it is whole: every case read, none stale, both
/// controls right, and every case given a value or a class by emend-calc.
///
/// # Errors
///
/// A workbook that does not read or a refused call: printed by the caller.
pub fn compare(
    file: &File,
    generated: &[u8],
    copy: &[u8],
    out: &mut impl Write,
) -> Result<bool, String> {
    let rows = row_of(file.cases.len().saturating_sub(1));
    let theirs = copy_values(copy, rows).map_err(|()| "the copy does not read")?;
    let ours = computed(file, generated)?;
    let mut by_function: BTreeMap<&str, Tally> = BTreeMap::new();
    let mut agree: BTreeMap<&str, u64> = BTreeMap::new();
    let mut tagged_agree: BTreeMap<&str, u64> = BTreeMap::new();
    let mut lines = Vec::new();
    let (mut read, mut stale, mut missing) = (0u64, 0u64, 0u64);
    let (mut agreed, mut differ, mut refused) = (0u64, 0u64, 0u64);
    let (mut untagged_differ, mut untagged_refused) = (0u64, 0u64);
    let mut controls_right = 0u64;
    for (i, case) in file.cases.iter().enumerate() {
        let row = row_of(i);
        let lo = match theirs.get(&row) {
            Some(Ok(Value::Empty)) | None => {
                missing += 1;
                continue;
            }
            Some(v) => v,
        };
        read += 1;
        if matches!(lo, Ok(Value::Text(t)) if t == STALE) {
            stale += 1;
        }
        if case.function == CONTROL {
            let right = matches!(lo, Ok(Value::Number(n)) if *n == CONTROL_RIGHT);
            controls_right += u64::from(right);
            lines.push(format!(
                "control\t{}\t{}\t{}",
                case.id,
                show(lo),
                if right { "yes" } else { "no" }
            ));
            continue;
        }
        let tally = by_function.entry(case.function.as_str()).or_default();
        tally.read += 1;
        match ours.get(&row) {
            Some(Ok(value)) => match harness::agreement_lo(value, lo) {
                Some(kind) => {
                    tally.agree += 1;
                    agreed += 1;
                    *agree.entry(kind).or_default() += 1;
                    if case.tag != "-" {
                        *tagged_agree.entry(case.tag.as_str()).or_default() += 1;
                    }
                }
                None => {
                    tally.differ += 1;
                    differ += 1;
                    untagged_differ += u64::from(case.tag == "-");
                    lines.push(format!(
                        "differ\t{}\t{}\t{}\t{}\t{}",
                        case.id,
                        case.function,
                        case.tag,
                        show(value),
                        show(lo)
                    ));
                }
            },
            Some(Err(class)) => {
                tally.refused += 1;
                refused += 1;
                untagged_refused += u64::from(case.tag == "-");
                lines.push(format!(
                    "refused\t{}\t{}\t{}\t{}\t{}",
                    case.id,
                    case.function,
                    case.tag,
                    class,
                    show(lo)
                ));
            }
            None => {
                tally.refused += 1;
                refused += 1;
                untagged_refused += u64::from(case.tag == "-");
                lines.push(format!(
                    "refused\t{}\t{}\t{}\tnot_reported\t{}",
                    case.id,
                    case.function,
                    case.tag,
                    show(lo)
                ));
            }
        }
    }
    let written = file.cases.len();
    let controls = file.cases.iter().filter(|c| c.function == CONTROL).count() as u64;
    let w = |out: &mut dyn Write, l: String| writeln!(out, "{l}").map_err(|_| "write".to_string());
    let n = NOW;
    w(
        out,
        format!(
            "summary\tdate\t{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}",
            n.year, n.month, n.day, n.hour, n.minute, n.second, n.millisecond
        ),
    )?;
    w(out, format!("summary\tcases_written\t{written}"))?;
    w(out, format!("summary\tcases_read\t{read}"))?;
    w(out, format!("summary\tcases_missing\t{missing}"))?;
    w(out, format!("summary\tstale\t{stale}"))?;
    w(out, format!("summary\tcontrols\t{controls}"))?;
    w(out, format!("summary\tcontrols_right\t{controls_right}"))?;
    w(out, format!("summary\tagree\t{agreed}"))?;
    w(out, format!("summary\tdiffer\t{differ}"))?;
    w(out, format!("summary\trefused\t{refused}"))?;
    w(out, format!("summary\tuntagged_differ\t{untagged_differ}"))?;
    w(
        out,
        format!("summary\tuntagged_refused\t{untagged_refused}"),
    )?;
    let tagged: u64 = tagged_agree.values().sum();
    let cause: u64 = tagged_agree
        .iter()
        .filter(|(t, _)| t.starts_with(CAUSE_PREFIX))
        .map(|(_, n)| n)
        .sum();
    w(out, format!("summary\ttagged_agree\t{tagged}"))?;
    w(out, format!("summary\tcause_tagged_agree\t{cause}"))?;
    for (f, t) in &by_function {
        w(
            out,
            format!(
                "function\t{f}\t{}\t{}\t{}\t{}",
                t.read, t.agree, t.differ, t.refused
            ),
        )?;
    }
    for (k, n) in &agree {
        w(out, format!("agree\t{k}\t{n}"))?;
    }
    for (t, n) in &tagged_agree {
        w(out, format!("tagged_agree\t{t}\t{n}"))?;
    }
    for l in lines {
        w(out, l)?;
    }
    Ok(missing == 0 && stale == 0 && controls_right == controls && read == written as u64)
}

#[cfg(test)]
mod tests;
