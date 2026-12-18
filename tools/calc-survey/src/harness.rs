//! The recalculation harness (`specs/0065-calc-recalculation.md`, "The
//! harness and the second proof (P4b)", planning's rulings R 4 to R 11 and
//! S 1 to S 9): `--recalc-harness` and `--recalc-compare`.
//!
//! # The first pass, `--recalc-harness <corpus> <scratch>`
//!
//! For each corpus workbook, up to two runs, each from the unedited input
//! (ruling R 4). A cell to edit holds a number and no formula, is no cell
//! an array formula or a data table fills (ruling S 1), is on a sheet
//! whose filled ranges all read (ruling S 2), and at least one formula
//! reads it by an edge of `emend_calc::graph`. Run `a` edits the first
//! such cell by sheet order, then row, then column; run `b` the one with
//! the most formulas reading it by an edge, the first on a tie, and there
//! is no run `b` when that is run `a`'s cell. The new value is the old
//! value plus 1. Each run calls `emend_calc::recalc::recalculate`, writes
//! the package, and checks:
//!
//! - every entry but the edited sheet and the workbook part is the input's
//!   bytes, and no entry is added or removed;
//! - the edited sheet's XML events are the input's, byte for byte, but in
//!   the edited cell and the written cells: there the start tag's
//!   attributes are the input's but for `t`, which may be gained, lost or
//!   changed (ruling S 3); the formula element is byte-equal; the value
//!   element may differ, or be gained;
//! - read back, the edited cell holds the new value and each written cell
//!   the value the report gives, a number as the same double (ruling
//!   Y 3; [`read_back_agrees`]);
//! - the workbook part is the input's bytes when the report leaves the
//!   flag alone; with the flag set its events are the input's but for the
//!   `calcPr` element, which may gain `fullCalcOnLoad="1"`, or, when the
//!   input has none, be the one element added (ruling S 4).
//!
//! A check that fails is a finding, printed by id, run and check with a
//! count. The outputs go to `<scratch>/out/<id>-<run>.xlsx` and what the
//! second pass needs to `<scratch>/manifest.tsv`; both hold corpus
//! content and stay in the scratch directory (ruling S 8). Nothing printed
//! comes from them but ids, run kinds, counts, classes and booleans.
//!
//! With the runs, each workbook gets one probe that is not written: an
//! edit of the last cell of its first worksheet that gives a cell, which
//! no formula reads in a workbook of the corpus's size. Its flag set
//! counts the workbook among those where every edit sets the flag
//! (rulings O 7 and Q 1).
//!
//! # The second pass, `--recalc-compare <corpus> <scratch>`
//!
//! The driver has LibreOffice open each output and each unedited input,
//! recalculate on load, and save a copy to `<scratch>/copies/` (ruling
//! S 5). This pass reads each run's copy: it holds as many sheets as the
//! output (ruling S 6); the edited cell, at the sheet's position, holds
//! the new value; and each written cell's value is compared with
//! emend-calc's, as the comparison decides agreement (`same_double`,
//! `digits_15`, `text`, `boolean`, `error`), and after `digits_15` by
//! `digits_15_two_step`: the copy's number is the double rounded to 16
//! significant digits and then to 15, halves away from 0, as
//! LibreOffice's writer gives it (ruling W 3 and W 4; [`agreement_lo`]).
//! Every value read from a copy is compared so: the written cells, the
//! formula cells not written (`not_written.agree.<agreement>`), the
//! split's reads (`split.reads.<agreement>`) and control 3 (its cells
//! near 0 as `ieee_15` or `ieee_15_two_step`). A difference is split by the
//! input's copy: LibreOffice already differs there from the input's
//! cached value (`differ.lo_already`), or it does not (`differ.new`, a
//! finding). A copy that is missing is counted and a finding (ruling S 7).
//! The two controls (ruling R 7) are read from `<scratch>/copies/` too:
//! each must hold 6 at `B1`, where its input caches 999.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::Path;

use emend::Archive;
use emend::cache::Cached as Written;
use emend::cells::{CellKind, CellRef, FormulaKind};
use emend::package::{Package, SheetKind};
use emend_calc::graph::{self, Node};
use emend_calc::parser::{self, Formula};
use emend_calc::recalc::{self, Class, Edit, Flag, Report, To};
use emend_calc::value::ErrorValue;
use emend_calc::value::Value;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::analyse::{Counts, add};
use crate::byfunction::PRODUCERS;
use crate::compare::whole::{self, Split};
use crate::compare::{self, Cached};

/// The most cells the filled ranges of one workbook may hold together,
/// as emend-calc bounds them (rulings O 4 and P 3).
const MAX_FILLED: u64 = 1 << 20;

/// The run kinds.
pub const RUNS: [&str; 2] = ["a", "b"];

/// The checks of the first pass, each a finding when it fails.
pub const CHECKS: &[&str] = &[
    "entries", "sheet", "values", "workbook", "not_fed", "write", "error",
];

/// The checks of the second pass, each a finding when it fails.
pub const LO_CHECKS: &[&str] = &[
    "no_copy",
    "unreadable_copy",
    "sheet_count",
    "edited_value",
    "differ_new",
];

/// The parts of ruling T 3's split of a new difference that every run
/// prints, 0 included; the gap bands, functions, operator classes and
/// classes of unevaluated cells are printed as they come.
pub const SPLIT: [&str; 6] = [
    "split.reads",
    "split.own",
    "split.own.no_function",
    "split.own.other_function",
    "split.unevaluated",
    "split.copy_unloaded",
];

/// The agreements, as the comparison names them.
pub const AGREE: [&str; 6] = [
    "same_double",
    "digits_15",
    "digits_15_two_step",
    "text",
    "boolean",
    "error",
];

/// The bands of a difference's relative gap, as the second pass counts
/// them: |a - b| / max(|a|, |b|), under each bound.
pub const GAP: [(f64, &str); 6] = [
    (1e-15, "under_e15"),
    (1e-12, "e15_to_e12"),
    (1e-9, "e12_to_e9"),
    (1e-6, "e9_to_e6"),
    (1e-3, "e6_to_e3"),
    (1.0, "e3_to_1"),
];

/// The band of the relative gap between two numbers.
pub fn gap_band(a: f64, b: f64) -> &'static str {
    let gap = (a - b).abs() / a.abs().max(b.abs());
    GAP.iter()
        .find(|(bound, _)| gap < *bound)
        .map_or("one_or_more", |(_, k)| k)
}

/// Every key the first pass prints, 0 included; the classes of the kept
/// cells and the errors of the call are printed as they come.
pub fn keys() -> Vec<String> {
    let mut keys: Vec<String> = [
        "harness.workbooks",
        "harness.unreadable",
        "harness.graph.too_many_edges",
        "harness.no_cell",
        "harness.no_cell.unreadable_range_only",
        "harness.every_edit_sets_flag",
        "harness.probe.error",
    ]
    .iter()
    .map(|k| (*k).to_string())
    .collect();
    for p in PRODUCERS {
        keys.push(format!("by.{p}.workbooks"));
        keys.push(format!("by.{p}.every_edit_sets_flag"));
    }
    for r in RUNS {
        for part in [
            "runs",
            "fed",
            "written",
            "unchanged",
            "kept",
            "stale",
            "flag_set",
            "write_fails",
        ] {
            keys.push(format!("harness.{r}.{part}"));
            for p in PRODUCERS {
                keys.push(format!("by.{p}.{r}.{part}"));
            }
        }
        for check in CHECKS {
            keys.push(format!("harness.{r}.finding.{check}"));
        }
    }
    keys
}

/// Every key the second pass prints, 0 included.
pub fn compare_keys() -> Vec<String> {
    let mut keys = vec!["lo.runs".to_string(), "lo.cells".to_string()];
    for r in RUNS {
        let mut parts: Vec<String> = AGREE.iter().map(|a| format!("agree.{a}")).collect();
        parts.extend(
            ["differ.lo_already", "differ.new", "differ.unsplit"]
                .iter()
                .map(|s| (*s).to_string()),
        );
        parts.push("cells".to_string());
        parts.extend(SPLIT.iter().map(|s| (*s).to_string()));
        parts.extend(AGREE.iter().map(|a| format!("not_written.agree.{a}")));
        parts.extend(AGREE.iter().map(|a| format!("split.reads.{a}")));
        parts.push("not_written.differ".to_string());
        parts.extend(
            ["under.not_written_differ", "under.none", "under.no_graph"]
                .iter()
                .map(|s| (*s).to_string()),
        );
        parts.extend(
            whole::OPERATORS
                .iter()
                .chain(["none"].iter())
                .map(|o| format!("split.own.no_function.op.{o}")),
        );
        for part in &parts {
            keys.push(format!("lo.{r}.{part}"));
            for p in PRODUCERS {
                keys.push(format!("by.{p}.lo.{r}.{part}"));
            }
        }
        for check in LO_CHECKS {
            keys.push(format!("lo.{r}.finding.{check}"));
        }
    }
    keys
}

/// A worksheet of the workbook: its position among all the workbook's
/// sheets, its name and its part.
struct SheetAt {
    position: usize,
    name: String,
    part: Vec<u8>,
}

/// A number cell that holds no formula: its place among the worksheets
/// (an index of `sheets`), row, column and value.
#[derive(Clone, Copy)]
struct Number {
    sheet: usize,
    row: u32,
    column: u32,
    value: f64,
}

/// What the harness reads of a workbook beside the comparison's load.
struct Shape {
    sheets: Vec<SheetAt>,
    /// The number of sheets of every kind.
    sheet_count: usize,
    numbers: Vec<Number>,
    /// The worksheets (indices of `sheets`) holding a formula whose filled
    /// range cannot be read.
    unreadable: HashSet<usize>,
}

/// Reads the worksheets, their number cells and their filled ranges, as
/// emend-calc's reader bounds them.
fn shape(bytes: &[u8]) -> Result<Shape, ()> {
    let mut package = Package::open(Cursor::new(bytes.to_vec())).map_err(|_| ())?;
    let workbook = package.workbook().map_err(|_| ())?.clone();
    let mut sheets = Vec::new();
    let mut numbers = Vec::new();
    let mut filled: Vec<(usize, (u32, u32, u32, u32))> = Vec::new();
    let mut unreadable = HashSet::new();
    let mut total = 0u64;
    for (position, sheet) in workbook
        .sheets
        .iter()
        .enumerate()
        .filter(|(_, s)| s.kind == SheetKind::Worksheet)
    {
        let place = sheets.len();
        sheets.push(SheetAt {
            position,
            name: sheet.name.clone(),
            part: sheet.part.clone(),
        });
        for cell in package.cells(&sheet.part).map_err(|_| ())? {
            let cell = cell.map_err(|_| ())?;
            let (row, column) = (cell.reference.row, cell.reference.col);
            match &cell.formula {
                None if cell.kind == CellKind::Number => {
                    if let Some(value) = cell
                        .value
                        .as_deref()
                        .and_then(|v| v.parse::<f64>().ok())
                        .filter(|v| v.is_finite())
                    {
                        numbers.push(Number {
                            sheet: place,
                            row,
                            column,
                            value,
                        });
                    }
                }
                Some(f) if matches!(f.kind, FormulaKind::Array | FormulaKind::DataTable) => {
                    let range = f
                        .reference
                        .as_deref()
                        .and_then(|r| range_ref(r.as_bytes()))
                        .filter(|(r1, c1, r2, c2)| {
                            let cells = u64::from(r2 - r1 + 1) * u64::from(c2 - c1 + 1);
                            let fits = total + cells <= MAX_FILLED;
                            if fits {
                                total += cells;
                            }
                            fits
                        });
                    match range {
                        Some(range) => filled.push((place, range)),
                        None => {
                            unreadable.insert(place);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    numbers.retain(|n| {
        !filled.iter().any(|(s, (r1, c1, r2, c2))| {
            *s == n.sheet && (*r1..=*r2).contains(&n.row) && (*c1..=*c2).contains(&n.column)
        })
    });
    Ok(Shape {
        sheets,
        sheet_count: workbook.sheets.len(),
        numbers,
        unreadable,
    })
}

/// A `ref` as emend-calc's reader reads it: one cell or two, either way
/// round.
fn range_ref(r: &[u8]) -> Option<(u32, u32, u32, u32)> {
    let mut parts = r.splitn(2, |b| *b == b':');
    let a = CellRef::parse(parts.next()?)?;
    let b = match parts.next() {
        Some(p) => CellRef::parse(p)?,
        None => a,
    };
    Some((
        a.row.min(b.row),
        a.col.min(b.col),
        a.row.max(b.row),
        a.col.max(b.col),
    ))
}

/// The count of formulas reading each number cell by an edge, or `None`
/// when no graph can be built. The formula nodes come first, then the
/// number cells, in parts small enough for the graph's bound on edges.
fn readers(loaded: &compare::Loaded, numbers: &[Number], place_of: &[usize]) -> Option<Vec<u64>> {
    let formulas: Vec<Option<Formula>> = loaded
        .all
        .iter()
        .map(|c| c.text.as_ref().ok().and_then(|t| parser::parse(t).ok()))
        .collect();
    let base: Vec<Node<'_>> = loaded
        .all
        .iter()
        .zip(&formulas)
        .map(|(c, f)| Node {
            sheet: c.sheet,
            row: c.at.0,
            column: c.at.1,
            formula: f.as_ref(),
        })
        .collect();
    let mut lookups = compare::whole::lookups(&loaded.values);
    let mut counts = vec![0u64; numbers.len()];
    let mut start = 0usize;
    let mut size = numbers.len().max(1);
    while start < numbers.len() {
        let end = (start + size).min(numbers.len());
        let mut nodes = base.clone();
        nodes.extend(numbers[start..end].iter().map(|n| Node {
            sheet: place_of[n.sheet],
            row: n.row,
            column: n.column,
            formula: None,
        }));
        match graph::build(&nodes, &mut lookups) {
            Ok(g) => {
                for v in 0..base.len() {
                    for &p in g.precedents(v) {
                        let p = p as usize;
                        if p >= base.len() {
                            counts[start + p - base.len()] += 1;
                        }
                    }
                }
                start = end;
            }
            Err(graph::TooManyEdges) if size > 1 => size = size.div_ceil(2),
            Err(graph::TooManyEdges) => return None,
        }
    }
    Some(counts)
}

/// One run's edit: the worksheet (an index of the shape's sheets), the
/// cell and the new value.
struct Chosen {
    sheet: usize,
    row: u32,
    column: u32,
    old: f64,
}

/// The cells of runs `a` and `b` (ruling R 4): among the number cells
/// some formula reads by an edge, on a sheet whose filled ranges read.
fn choose(numbers: &[Number], counts: &[u64], unreadable: &HashSet<usize>) -> Vec<Chosen> {
    let mut eligible: Vec<(usize, &Number)> = numbers
        .iter()
        .enumerate()
        .filter(|(i, n)| counts[*i] > 0 && !unreadable.contains(&n.sheet))
        .collect();
    eligible.sort_by_key(|(_, n)| (n.sheet, n.row, n.column));
    let Some(&(first, a)) = eligible.first() else {
        return Vec::new();
    };
    let mut best = first;
    for &(i, _) in &eligible {
        if counts[i] > counts[best] {
            best = i;
        }
    }
    let chosen = |n: &Number| Chosen {
        sheet: n.sheet,
        row: n.row,
        column: n.column,
        old: n.value,
    };
    let mut runs = vec![chosen(a)];
    if best != first {
        runs.push(chosen(&numbers[best]));
    }
    runs
}

/// A report's kept class as a key part.
pub(crate) fn class_key(class: &Class) -> String {
    match class {
        Class::Refused(c) => format!("refused.{}", c.key()),
        Class::Kept(why) => format!("kept.{why}"),
        Class::Stale => "stale".to_string(),
        Class::Unwritable => "unwritable".to_string(),
    }
}

/// A call's error as a key part.
pub(crate) fn error_key(e: &recalc::Error) -> &'static str {
    match e {
        recalc::Error::Read(_) => "read",
        recalc::Error::NoSuchSheet(_) => "no_such_sheet",
        recalc::Error::InFormulaGroup(_) => "in_formula_group",
        recalc::Error::TooManyEdges => "too_many_edges",
    }
}

/// A value as the manifest holds it: a kind letter and its text in hex,
/// so no tab or line break of a value can break a line.
fn encode(value: &Cached) -> String {
    let (kind, text) = match value {
        Ok(Value::Number(n)) => ('n', format!("{n:?}")),
        Ok(Value::Text(t)) => ('t', t.clone()),
        Ok(Value::Boolean(b)) => ('b', if *b { "1" } else { "0" }.to_string()),
        Ok(Value::Error(e)) => ('e', e.text().to_string()),
        Ok(Value::Empty) => ('z', String::new()),
        Ok(_) => ('o', String::new()),
        Err(_) => ('u', String::new()),
    };
    let hex: String = text.bytes().map(|b| format!("{b:02x}")).collect();
    format!("{kind}{hex}")
}

/// [`encode`]'s inverse.
fn decode(field: &str) -> Cached {
    let mut chars = field.chars();
    let kind = chars.next().ok_or("unreadable")?;
    let hex = chars.as_str();
    let bytes: Option<Vec<u8>> = (0..hex.len())
        .step_by(2)
        .map(|i| {
            hex.get(i..i + 2)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        })
        .collect();
    let text = String::from_utf8(bytes.ok_or("unreadable")?).map_err(|_| "unreadable")?;
    match kind {
        'n' => text
            .parse::<f64>()
            .map(Value::Number)
            .map_err(|_| "unreadable"),
        't' => Ok(Value::Text(text)),
        'b' => Ok(Value::Boolean(text == "1")),
        'e' => ErrorValue::from_text(&text)
            .map(Value::Error)
            .ok_or("unreadable"),
        'z' => Ok(Value::Empty),
        _ => Err("unreadable"),
    }
}

/// A written value as the evaluator's.
pub(crate) fn of_written(w: &Written) -> Cached {
    match w {
        Written::Number(n) => Ok(Value::Number(*n)),
        Written::Text(t) => Ok(Value::Text(t.clone())),
        Written::Boolean(b) => Ok(Value::Boolean(*b)),
        Written::Error(e) => ErrorValue::from_text(e)
            .map(Value::Error)
            .ok_or("unreadable"),
    }
}

/// A double's 15 significant digits as LibreOffice's writer gives them
/// (ruling W 3 and W 4 of specs/0065): rounded to 16 significant digits,
/// and that decimal rounded to 15 with halves away from 0. In the form
/// `{:.14e}` gives, so that the two compare as text.
///
/// A number that is not finite has no digits and no two-step form:
/// `None` (ruling Y 1).
pub fn two_step_15(n: f64) -> Option<String> {
    if !n.is_finite() {
        return None;
    }
    let sixteen = format!("{n:.15e}");
    let (mantissa, exponent) = sixteen.split_once('e').unwrap_or((&sixteen, "0"));
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(m) => ("-", m),
        None => ("", mantissa),
    };
    let mut digits: Vec<u8> = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect();
    let mut exponent: i32 = exponent.parse().unwrap_or(0);
    let last = digits.pop().unwrap_or(0);
    if last >= 5 {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, 1);
                digits.pop();
                exponent += 1;
                break;
            }
            i -= 1;
            if digits[i] == 9 {
                digits[i] = 0;
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let text: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
    Some(format!("{sign}{}.{}e{exponent}", &text[..1], &text[1..]))
}

/// [`agreement`] for a value read from a LibreOffice copy (ruling W 4):
/// after `digits_15`, `digits_15_two_step` when the copy's number is the
/// computed double's 15 digits by [`two_step_15`].
pub fn agreement_lo(computed: &Cached, copy: &Cached) -> Option<&'static str> {
    agreement(computed, copy).or_else(|| match (computed, copy) {
        (Ok(Value::Number(c)), Ok(Value::Number(x))) => (x.is_finite()
            && two_step_15(*c) == Some(format!("{x:.14e}")))
        .then_some("digits_15_two_step"),
        _ => None,
    })
}

/// Whether a value the first pass reads back from its own output is the
/// one the report gives (ruling Y 3): emend writes a double so that it
/// reads back the same, so a number must be the same double; any other
/// value agrees as [`agreement`] has it.
pub fn read_back_agrees(written: &Cached, read: &Cached) -> bool {
    match (written, read) {
        (Ok(Value::Number(w)), Ok(Value::Number(r))) => w == r,
        _ => agreement(written, read).is_some(),
    }
}

/// Whether two values agree, as the comparison decides it: the agreement's
/// name, or `None` for a difference.
pub fn agreement(computed: &Cached, other: &Cached) -> Option<&'static str> {
    match (computed, other) {
        (Ok(Value::Number(c)), Ok(Value::Number(x))) => {
            if c == x {
                Some("same_double")
            } else if format!("{c:.14e}") == format!("{x:.14e}") {
                Some("digits_15")
            } else {
                None
            }
        }
        (Ok(Value::Text(c)), Ok(Value::Text(x))) => (c == x).then_some("text"),
        (Ok(Value::Boolean(c)), Ok(Value::Boolean(x))) => (c == x).then_some("boolean"),
        (Ok(Value::Error(c)), Ok(Value::Error(x))) => (c == x).then_some("error"),
        _ => None,
    }
}

/// Every entry of a package by name.
fn entries(bytes: &[u8]) -> Result<BTreeMap<Vec<u8>, Vec<u8>>, ()> {
    let mut archive = Archive::open(Cursor::new(bytes.to_vec())).map_err(|_| ())?;
    let names: Vec<Vec<u8>> = archive
        .entries()
        .iter()
        .map(|e| e.name().to_vec())
        .collect();
    let mut all = BTreeMap::new();
    for (i, name) in names.into_iter().enumerate() {
        let mut data = Vec::new();
        archive
            .read(i)
            .map_err(|_| ())?
            .read_to_end(&mut data)
            .map_err(|_| ())?;
        all.insert(name, data);
    }
    Ok(all)
}

/// A tag's local name and its attributes, each key and value as written.
type Tag = (Vec<u8>, Vec<(Vec<u8>, Vec<u8>)>);

/// Some cells' values, by (row, column).
type Values = HashMap<(u32, u32), Cached>;

/// One XML event: its raw bytes, and for a start or empty tag its local
/// name and attributes.
struct Raw<'a> {
    bytes: &'a [u8],
    tag: Option<Tag>,
    /// Whether it is a start tag (an element with content follows).
    start: bool,
    /// Whether it is an end tag, by its local name.
    end: Option<Vec<u8>>,
}

/// The events of an XML part with their raw bytes, or `None` when it does
/// not read.
fn events(xml: &[u8]) -> Option<Vec<Raw<'_>>> {
    let mut reader = Reader::from_reader(xml);
    let mut all = Vec::new();
    loop {
        let from = usize::try_from(reader.buffer_position()).ok()?;
        let event = reader.read_event().ok()?;
        let to = usize::try_from(reader.buffer_position()).ok()?;
        let bytes = xml.get(from..to)?;
        let attrs = |e: &BytesStart<'_>| -> Option<Tag> {
            let mut list = Vec::new();
            for a in e.attributes() {
                let a = a.ok()?;
                list.push((
                    a.key.as_ref().as_bytes().to_vec(),
                    a.value.as_bytes().to_vec(),
                ));
            }
            Some((e.local_name().as_ref().as_bytes().to_vec(), list))
        };
        let raw = match &event {
            Event::Eof => break,
            Event::Start(e) => Raw {
                bytes,
                tag: Some(attrs(e)?),
                start: true,
                end: None,
            },
            Event::Empty(e) => Raw {
                bytes,
                tag: Some(attrs(e)?),
                start: false,
                end: None,
            },
            Event::End(e) => Raw {
                bytes,
                tag: None,
                start: false,
                end: Some(e.local_name().as_ref().as_bytes().to_vec()),
            },
            _ => Raw {
                bytes,
                tag: None,
                start: false,
                end: None,
            },
        };
        all.push(raw);
    }
    Some(all)
}

/// The attributes of a tag but `t`, in order.
fn but_t(attrs: &[(Vec<u8>, Vec<u8>)]) -> Vec<&(Vec<u8>, Vec<u8>)> {
    attrs.iter().filter(|(k, _)| k.as_slice() != b"t").collect()
}

/// The cell reference of a `c` tag, by its `r`.
fn cell_of(tag: &Tag) -> Option<(u32, u32)> {
    if tag.0.as_slice() != b"c" {
        return None;
    }
    let r = tag.1.iter().find(|(k, _)| k.as_slice() == b"r")?;
    let c = CellRef::parse(&r.1)?;
    Some((c.row, c.col))
}

/// The end of the element that starts at `i`: the index of its end event.
fn element_end(ev: &[Raw<'_>], i: usize) -> Option<usize> {
    if !ev[i].start {
        return Some(i);
    }
    let mut depth = 0usize;
    for (j, e) in ev.iter().enumerate().skip(i) {
        if e.start {
            depth += 1;
        } else if e.end.is_some() {
            depth -= 1;
            if depth == 0 {
                return Some(j);
            }
        }
    }
    None
}

/// The events of a cell element that are not its value: the `v` element
/// and its text left out, its formula and anything else kept.
fn without_value<'a>(ev: &'a [Raw<'a>]) -> Vec<&'a [u8]> {
    let mut kept = Vec::new();
    let mut in_v = 0usize;
    for e in ev {
        match (&e.tag, &e.end) {
            (Some((name, _)), _) if name.as_slice() == b"v" => {
                if e.start {
                    in_v += 1;
                }
            }
            (_, Some(name)) if name.as_slice() == b"v" => in_v = in_v.saturating_sub(1),
            _ if in_v > 0 => {}
            _ => kept.push(e.bytes),
        }
    }
    kept
}

/// Whether the edited sheet differs from the input only where the design
/// changes it (rulings R 4 and S 3): `changed` are the edited cell and the
/// written cells.
fn sheet_ok(input: &[u8], output: &[u8], changed: &HashSet<(u32, u32)>) -> bool {
    let (Some(a), Some(b)) = (events(input), events(output)) else {
        return false;
    };
    let (mut i, mut j) = (0usize, 0usize);
    while i < a.len() && j < b.len() {
        let at_a = a[i].tag.as_ref().and_then(cell_of);
        let at_b = b[j].tag.as_ref().and_then(cell_of);
        match (at_a, at_b) {
            (Some(x), Some(y)) if x == y && changed.contains(&x) => {
                let (Some(ea), Some(eb)) = (element_end(&a, i), element_end(&b, j)) else {
                    return false;
                };
                let (ta, tb) = (a[i].tag.as_ref(), b[j].tag.as_ref());
                let (Some(ta), Some(tb)) = (ta, tb) else {
                    return false;
                };
                if but_t(&ta.1) != but_t(&tb.1) {
                    return false;
                }
                // The cell's children but its value, byte for byte.
                let inner_a = if ea > i { &a[i + 1..ea] } else { &a[i..i] };
                let inner_b = if eb > j { &b[j + 1..eb] } else { &b[j..j] };
                if without_value(inner_a) != without_value(inner_b) {
                    return false;
                }
                i = ea + 1;
                j = eb + 1;
            }
            _ => {
                if a[i].bytes != b[j].bytes {
                    return false;
                }
                i += 1;
                j += 1;
            }
        }
    }
    i == a.len() && j == b.len()
}

/// Whether the workbook part with the flag set differs from the input's
/// only by it (ruling S 4).
fn workbook_ok(input: &[u8], output: &[u8]) -> bool {
    let (Some(a), Some(b)) = (events(input), events(output)) else {
        return false;
    };
    let is_calc = |e: &Raw<'_>| matches!(&e.tag, Some((n, _)) if n.as_slice() == b"calcPr");
    let flag = (b"fullCalcOnLoad".to_vec(), b"1".to_vec());
    let had = a.iter().any(is_calc);
    let (mut i, mut j) = (0usize, 0usize);
    let mut differences = 0usize;
    while j < b.len() {
        if i < a.len() && a[i].bytes == b[j].bytes {
            i += 1;
            j += 1;
            continue;
        }
        differences += 1;
        if !is_calc(&b[j]) || b[j].start || differences > 1 {
            return false;
        }
        let Some((_, out)) = &b[j].tag else {
            return false;
        };
        if had {
            // The input's calcPr with the flag: its other attributes kept.
            if i >= a.len() || !is_calc(&a[i]) || a[i].start {
                return false;
            }
            let Some((_, inp)) = &a[i].tag else {
                return false;
            };
            let rest = |l: &[(Vec<u8>, Vec<u8>)]| -> Vec<(Vec<u8>, Vec<u8>)> {
                l.iter()
                    .filter(|(k, _)| k.as_slice() != b"fullCalcOnLoad")
                    .cloned()
                    .collect()
            };
            if rest(inp) != rest(out) || !out.contains(&flag) {
                return false;
            }
            i += 1;
        } else if out.as_slice() != [flag.clone()] {
            return false;
        }
        j += 1;
    }
    i == a.len()
}

/// The values of some cells of one sheet of a package, as the comparison
/// reads a cached value.
pub(crate) fn values_at(
    package: &mut Package<Cursor<Vec<u8>>>,
    part: &[u8],
    wanted: &HashSet<(u32, u32)>,
) -> Result<Values, ()> {
    let sst = package.shared_strings().map_err(|_| ())?;
    let mut found = HashMap::new();
    for cell in package.cells(part).map_err(|_| ())? {
        let cell = cell.map_err(|_| ())?;
        let at = (cell.reference.row, cell.reference.col);
        if wanted.contains(&at) {
            found.insert(at, compare::cached(cell.kind, cell.value.as_deref(), &sst));
        }
    }
    Ok(found)
}

/// One run's outcome for the manifest and the counts.
struct RunOut {
    findings: Vec<&'static str>,
    manifest: Vec<String>,
}

/// Runs one edit, writes the output, checks it, and counts it.
#[allow(clippy::too_many_arguments)]
fn run(
    id: &str,
    kind: &str,
    producer: &str,
    bytes: &[u8],
    shape: &Shape,
    chosen: &Chosen,
    scratch: &Path,
    counts: &mut Counts,
) -> RunOut {
    let mut findings = Vec::new();
    let mut manifest = Vec::new();
    let count = |counts: &mut Counts, part: &str, n: u64| {
        add(counts, &format!("harness.{kind}.{part}"), n);
        add(counts, &format!("by.{producer}.{kind}.{part}"), n);
    };
    count(counts, "runs", 1);
    let sheet = &shape.sheets[chosen.sheet];
    let new = chosen.old + 1.0;
    let edit = Edit {
        sheet: sheet.name.clone(),
        cell: CellRef {
            row: chosen.row,
            col: chosen.column,
        },
        to: To::Number(new),
    };
    let Ok(mut package) = Package::open(Cursor::new(bytes.to_vec())) else {
        findings.push("error");
        return RunOut { findings, manifest };
    };
    let report: Report = match recalc::recalculate(&mut package, &[edit], None) {
        Ok(r) => r,
        Err(e) => {
            add(
                counts,
                &format!("harness.{kind}.error.{}", error_key(&e)),
                1,
            );
            findings.push("error");
            return RunOut { findings, manifest };
        }
    };
    count(counts, "fed", report.fed as u64);
    count(counts, "written", report.written.len() as u64);
    count(counts, "unchanged", report.unchanged as u64);
    count(counts, "kept", report.kept.len() as u64);
    for (_, class) in &report.kept {
        let key = class_key(class);
        if key == "stale" {
            count(counts, "stale", 1);
        }
        add(counts, &format!("harness.{kind}.class.{key}"), 1);
    }
    if report.fed == 0 {
        findings.push("not_fed");
    }
    let flag = matches!(report.flag, Flag::Set { .. });
    if flag {
        count(counts, "flag_set", 1);
    }
    let mut output = Vec::new();
    if package.write_to(&mut output).is_err() {
        count(counts, "write_fails", 1);
        findings.push("write");
        return RunOut { findings, manifest };
    }
    // The cells each sheet changes in: by the worksheet's index in the
    // shape, the edited cell and each written cell.
    let mut changed: BTreeMap<usize, HashSet<(u32, u32)>> = BTreeMap::new();
    changed
        .entry(chosen.sheet)
        .or_default()
        .insert((chosen.row, chosen.column));
    let mut unplaced = false;
    for (at, _) in &report.written {
        match shape.sheets.iter().position(|s| s.name == at.sheet) {
            Some(i) => {
                changed
                    .entry(i)
                    .or_default()
                    .insert((at.cell.row, at.cell.col));
            }
            None => unplaced = true,
        }
    }
    if unplaced {
        findings.push("values");
    }
    let other_sheets = changed.len() - 1;
    add(
        counts,
        &format!("harness.{kind}.other_sheets_written"),
        other_sheets as u64,
    );
    // The entries: the sheets changed and the workbook part aside, the
    // input's; each sheet changed only in its cells.
    let workbook_part = Package::open(Cursor::new(bytes.to_vec()))
        .ok()
        .and_then(|mut p| p.workbook().ok().map(|w| w.part.clone()));
    match (entries(bytes), entries(&output), workbook_part) {
        (Ok(a), Ok(b), Some(wb)) => {
            let parts: HashSet<&Vec<u8>> = changed.keys().map(|i| &shape.sheets[*i].part).collect();
            let same_names = a.keys().eq(b.keys());
            let others = a
                .iter()
                .filter(|(n, _)| !parts.contains(n) && **n != wb)
                .all(|(n, d)| b.get(n) == Some(d));
            if !same_names || !others {
                findings.push("entries");
            }
            let sheets_same = changed.iter().all(|(i, cells)| {
                let part = &shape.sheets[*i].part;
                match (a.get(part), b.get(part)) {
                    (Some(x), Some(y)) => sheet_ok(x, y, cells),
                    _ => false,
                }
            });
            if !sheets_same {
                findings.push("sheet");
            }
            let wb_same = match (a.get(&wb), b.get(&wb)) {
                (Some(x), Some(y)) if !flag => x == y,
                (Some(x), Some(y)) => workbook_ok(x, y),
                _ => false,
            };
            if !wb_same {
                findings.push("workbook");
            }
        }
        _ => findings.push("entries"),
    }
    // Read back, sheet by sheet: the edited cell and each written cell;
    // the input's cached values of the written cells, for the second
    // pass's split.
    let mut back: HashMap<usize, Values> = HashMap::new();
    let mut before: HashMap<usize, Values> = HashMap::new();
    for (i, cells) in &changed {
        let part = &shape.sheets[*i].part;
        let read = |bytes: &[u8]| {
            Package::open(Cursor::new(bytes.to_vec()))
                .map_err(|_| ())
                .and_then(|mut p| values_at(&mut p, part, cells))
        };
        match (read(&output), read(bytes)) {
            (Ok(x), Ok(y)) => {
                back.insert(*i, x);
                before.insert(*i, y);
            }
            _ => {
                findings.push("values");
                return RunOut { findings, manifest };
            }
        }
    }
    let mut values_ok = back
        .get(&chosen.sheet)
        .and_then(|v| v.get(&(chosen.row, chosen.column)))
        == Some(&Ok(Value::Number(new)));
    let name = format!("{id}-{}.xlsx", kind.to_uppercase());
    manifest.push(format!(
        "run\t{id}\t{kind}\t{producer}\t{name}\t{}\t{}\t{}\t{}\t{}",
        sheet.position,
        shape.sheet_count,
        chosen.row,
        chosen.column,
        encode(&Ok(Value::Number(new)))
    ));
    for (at, value) in &report.written {
        let Some(i) = shape.sheets.iter().position(|s| s.name == at.sheet) else {
            continue;
        };
        let place = (at.cell.row, at.cell.col);
        let computed = of_written(value);
        let read = back.get(&i).and_then(|v| v.get(&place));
        if read.map(|v| read_back_agrees(&computed, v)) != Some(true) {
            values_ok = false;
        }
        let cached = before
            .get(&i)
            .and_then(|v| v.get(&place))
            .cloned()
            .unwrap_or(Ok(Value::Empty));
        manifest.push(format!(
            "cell\t{id}\t{kind}\t{}\t{}\t{}\t{}\t{}",
            shape.sheets[i].position,
            place.0,
            place.1,
            encode(&computed),
            encode(&cached)
        ));
    }
    // The formula cells fed and not written, for ruling U 7's count.
    for (at, _) in &report.kept {
        if let Some(i) = shape.sheets.iter().position(|s| s.name == at.sheet) {
            manifest.push(format!(
                "kept\t{id}\t{kind}\t{}\t{}\t{}",
                shape.sheets[i].position, at.cell.row, at.cell.col
            ));
        }
    }
    if !values_ok {
        findings.push("values");
    }
    let dir = scratch.join("out");
    if fs::create_dir_all(&dir).is_err() || fs::write(dir.join(&name), &output).is_err() {
        findings.push("write");
    }
    RunOut { findings, manifest }
}

/// The probe of one workbook: an edit of the last cell of its first
/// worksheet whose filled ranges read, not written. `Some(flag set)`, or
/// `None` when the call fails or there is no such sheet.
fn probe(bytes: &[u8], shape: &Shape) -> Option<bool> {
    let sheet = (0..shape.sheets.len()).find(|s| !shape.unreadable.contains(s))?;
    let mut package = Package::open(Cursor::new(bytes.to_vec())).ok()?;
    let edit = Edit {
        sheet: shape.sheets[sheet].name.clone(),
        cell: CellRef {
            row: 1_048_576,
            col: 16_384,
        },
        to: To::Number(1.0),
    };
    let report = recalc::recalculate(&mut package, &[edit], None).ok()?;
    Some(matches!(report.flag, Flag::Set { .. }))
}

/// The first pass over one workbook: its counts, findings by run, and the
/// manifest's lines.
pub struct BookOut {
    /// The counts.
    pub counts: Counts,
    /// Each finding: run kind and check.
    pub findings: Vec<(String, &'static str)>,
    /// The manifest's lines.
    pub manifest: Vec<String>,
}

/// The first pass over one workbook. `Err` when emend's reader refuses
/// it.
pub fn book(id: &str, bytes: &[u8], scratch: &Path) -> Result<BookOut, ()> {
    let loaded = compare::load(Cursor::new(bytes.to_vec()))?;
    let shape = shape(bytes)?;
    let mut counts = Counts::new();
    let mut findings = Vec::new();
    let mut manifest = Vec::new();
    let producer = loaded
        .producer_key
        .strip_prefix("producer.")
        .unwrap_or(loaded.producer_key);
    add(&mut counts, "harness.workbooks", 1);
    add(&mut counts, &format!("by.{producer}.workbooks"), 1);
    match probe(bytes, &shape) {
        Some(true) => {
            add(&mut counts, "harness.every_edit_sets_flag", 1);
            add(
                &mut counts,
                &format!("by.{producer}.every_edit_sets_flag"),
                1,
            );
        }
        Some(false) => {}
        None => add(&mut counts, "harness.probe.error", 1),
    }
    // Each worksheet's index among the comparison's sheets, as its graph
    // names them.
    let place_of: Vec<usize> = shape
        .sheets
        .iter()
        .map(|s| {
            loaded
                .values
                .index
                .get(&s.name.to_lowercase())
                .copied()
                .unwrap_or(usize::MAX)
        })
        .collect();
    let Some(readers) = readers(&loaded, &shape.numbers, &place_of) else {
        add(&mut counts, "harness.graph.too_many_edges", 1);
        return Ok(BookOut {
            counts,
            findings,
            manifest,
        });
    };
    let runs = choose(&shape.numbers, &readers, &shape.unreadable);
    if runs.is_empty() {
        add(&mut counts, "harness.no_cell", 1);
        let read_elsewhere = shape
            .numbers
            .iter()
            .zip(&readers)
            .any(|(n, r)| *r > 0 && shape.unreadable.contains(&n.sheet));
        if read_elsewhere {
            add(&mut counts, "harness.no_cell.unreadable_range_only", 1);
        }
    }
    for (kind, chosen) in RUNS.iter().zip(&runs) {
        let out = run(
            id,
            kind,
            producer,
            bytes,
            &shape,
            chosen,
            scratch,
            &mut counts,
        );
        for f in out.findings {
            add(&mut counts, &format!("harness.{kind}.finding.{f}"), 1);
            findings.push(((*kind).to_string(), f));
        }
        manifest.extend(out.manifest);
    }
    Ok(BookOut {
        counts,
        findings,
        manifest,
    })
}

/// Prints the first pass: per workbook the counts that are not 0, each
/// finding, then `total` for every key, then the summary. Whether it is
/// whole: every workbook read and the manifest written.
pub fn print_harness(
    books: &[(String, Result<BookOut, ()>)],
    other_files: u64,
    manifest_written: bool,
    out: &mut impl Write,
) -> bool {
    let mut totals = Counts::new();
    for k in keys() {
        totals.insert(k, 0);
    }
    let mut unreadable = 0u64;
    let mut findings = 0u64;
    for (id, result) in books {
        match result {
            Ok(b) => {
                for (k, v) in &b.counts {
                    if *v > 0 {
                        let _ = writeln!(out, "{id}\t{k}\t{v}");
                    }
                    add(&mut totals, k, *v);
                }
                for (kind, check) in &b.findings {
                    let _ = writeln!(out, "finding\t{id}\t{kind}\t{check}\t1");
                    findings += 1;
                }
            }
            Err(()) => {
                let _ = writeln!(out, "{id}\tharness.unreadable\t1");
                unreadable += 1;
            }
        }
    }
    add(&mut totals, "harness.unreadable", unreadable);
    for (k, v) in &totals {
        let _ = writeln!(out, "total\t{k}\t{v}");
    }
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let _ = writeln!(out, "summary\tfindings\t{findings}");
    let _ = writeln!(
        out,
        "summary\tmanifest_written\t{}",
        if manifest_written { "yes" } else { "no" }
    );
    let whole = unreadable == 0 && manifest_written && !books.is_empty();
    let _ = writeln!(out, "summary\twhole\t{}", if whole { "yes" } else { "no" });
    whole
}

/// One run of the manifest, with its written cells.
struct ManifestRun {
    id: String,
    kind: String,
    producer: String,
    name: String,
    position: usize,
    sheet_count: usize,
    edited: (u32, u32),
    new: Cached,
    /// Each written cell: its sheet's position, its place, the computed
    /// value and the input's cached value.
    cells: Vec<(usize, (u32, u32), Cached, Cached)>,
    /// Each formula cell fed and not written, by (position, row, column).
    kept: HashSet<(usize, u32, u32)>,
}

/// Reads the manifest the first pass wrote.
fn manifest(text: &str) -> Option<Vec<ManifestRun>> {
    let mut runs: Vec<ManifestRun> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f.as_slice() {
            [
                "run",
                id,
                kind,
                producer,
                name,
                position,
                count,
                row,
                col,
                new,
            ] => {
                runs.push(ManifestRun {
                    id: (*id).to_string(),
                    kind: (*kind).to_string(),
                    producer: (*producer).to_string(),
                    name: (*name).to_string(),
                    position: position.parse().ok()?,
                    sheet_count: count.parse().ok()?,
                    edited: (row.parse().ok()?, col.parse().ok()?),
                    new: decode(new),
                    cells: Vec::new(),
                    kept: HashSet::new(),
                });
            }
            ["kept", id, kind, position, row, col] => {
                let last = runs.last_mut()?;
                if last.id != *id || last.kind != *kind {
                    return None;
                }
                last.kept
                    .insert((position.parse().ok()?, row.parse().ok()?, col.parse().ok()?));
            }
            ["cell", id, kind, position, row, col, computed, cached] => {
                let last = runs.last_mut()?;
                if last.id != *id || last.kind != *kind {
                    return None;
                }
                last.cells.push((
                    position.parse().ok()?,
                    (row.parse().ok()?, col.parse().ok()?),
                    decode(computed),
                    decode(cached),
                ));
            }
            _ => return None,
        }
    }
    Some(runs)
}

/// Cells by their sheet's position and their place.
type Placed = HashMap<usize, HashSet<(u32, u32)>>;

/// Cells' values by (sheet position, row, column).
type PlacedValues = HashMap<(usize, u32, u32), Cached>;

/// A copy's sheet count and the values of some cells, each read from the
/// sheet at its position (ruling S 6), by (position, row, column).
fn copy_values(path: &Path, wanted: &Placed) -> Result<(usize, PlacedValues), ()> {
    let bytes = fs::read(path).map_err(|_| ())?;
    let mut package = Package::open(Cursor::new(bytes)).map_err(|_| ())?;
    let workbook = package.workbook().map_err(|_| ())?.clone();
    let count = workbook.sheets.len();
    let mut all = HashMap::new();
    for (position, cells) in wanted {
        let Some(sheet) = workbook.sheets.get(*position) else {
            continue;
        };
        for (at, v) in values_at(&mut package, &sheet.part, cells)? {
            all.insert((*position, at.0, at.1), v);
        }
    }
    Ok((count, all))
}

/// The second pass: each run's copy against emend-calc's values, split by
/// the input's copy, and the controls. Whether it is whole: the manifest
/// read and both controls passed.
pub fn compare_pass(scratch: &Path, out: &mut impl Write) -> bool {
    let mut totals = Counts::new();
    for k in compare_keys() {
        totals.insert(k, 0);
    }
    let Some(runs) = fs::read_to_string(scratch.join("manifest.tsv"))
        .ok()
        .as_deref()
        .and_then(manifest)
    else {
        let _ = writeln!(out, "summary\tmanifest_read\tno");
        let _ = writeln!(out, "summary\twhole\tno");
        return false;
    };
    let copies = scratch.join("copies");
    let mut findings = 0u64;
    let mut ids: BTreeMap<String, Counts> = BTreeMap::new();
    for r in &runs {
        let counts = ids.entry(r.id.clone()).or_default();
        let (kind, producer) = (r.kind.as_str(), r.producer.as_str());
        let count = |counts: &mut Counts, part: &str| {
            add(counts, &format!("lo.{kind}.{part}"), 1);
            add(counts, &format!("by.{producer}.lo.{kind}.{part}"), 1);
        };
        add(counts, "lo.runs", 1);
        let mut finding = |check: &str, n: u64, findings: &mut u64| {
            let _ = writeln!(out, "finding\t{}\t{kind}\t{check}\t{n}", r.id);
            *findings += 1;
        };
        let copy = copies.join(&r.name);
        if !copy.exists() {
            add(counts, &format!("lo.{kind}.finding.no_copy"), 1);
            finding("no_copy", 1, &mut findings);
            continue;
        }
        let mut wanted: Placed = HashMap::new();
        for (position, at, ..) in &r.cells {
            wanted.entry(*position).or_default().insert(*at);
        }
        wanted.entry(r.position).or_default().insert(r.edited);
        let Ok((count_out, values)) = copy_values(&copy, &wanted) else {
            add(counts, &format!("lo.{kind}.finding.unreadable_copy"), 1);
            finding("unreadable_copy", 1, &mut findings);
            continue;
        };
        if count_out != r.sheet_count {
            add(counts, &format!("lo.{kind}.finding.sheet_count"), 1);
            finding("sheet_count", 1, &mut findings);
            continue;
        }
        if values
            .get(&(r.position, r.edited.0, r.edited.1))
            .is_none_or(|v| agreement_lo(&r.new, v).is_none())
        {
            add(counts, &format!("lo.{kind}.finding.edited_value"), 1);
            finding("edited_value", 1, &mut findings);
        }
        // The input's copy, for the split.
        let input_copy = copies.join(format!("{}-input.xlsx", r.id));
        let inputs = copy_values(&input_copy, &wanted).ok().map(|(_, v)| v);
        // Ruling T 3 and T 4: the output and its copy as the comparison
        // reads them, each formula cell by its sheet's position.
        let loaded = |path: &Path| {
            compare::load(Cursor::new(fs::read(path).map_err(|_| ())?)).map(|l| {
                let at: HashMap<(usize, u32, u32), usize> = l
                    .all
                    .iter()
                    .enumerate()
                    .map(|(i, c)| ((c.sheet, c.at.0, c.at.1), i))
                    .collect();
                (l, at)
            })
        };
        let copy_loaded = loaded(&copy).ok();
        let out_loaded = loaded(&scratch.join("out").join(&r.name)).ok();
        let mut new = 0u64;
        let mut new_cells: Vec<(usize, u32, u32)> = Vec::new();
        // A difference's kinds and, for two numbers, its gap's band.
        let describe = |counts: &mut Counts, split: &str, computed: &Cached, lo: &Cached| {
            let pair = format!("{}_{}", compare::kind_of(computed), compare::kind_of(lo));
            add(counts, &format!("lo.{kind}.{split}.{pair}"), 1);
            if let (Ok(Value::Number(a)), Ok(Value::Number(b))) = (computed, lo) {
                add(
                    counts,
                    &format!("lo.{kind}.{split}.gap.{}", gap_band(*a, *b)),
                    1,
                );
            }
        };
        for (position, at, computed, cached) in &r.cells {
            let key = (*position, at.0, at.1);
            add(counts, "lo.cells", 1);
            count(counts, "cells");
            let lo = values.get(&key).cloned().unwrap_or(Ok(Value::Empty));
            match agreement_lo(computed, &lo) {
                Some(a) => count(counts, &format!("agree.{a}")),
                None => match inputs.as_ref() {
                    None => count(counts, "differ.unsplit"),
                    Some(inputs) => {
                        let lo_in = inputs.get(&key).cloned().unwrap_or(Ok(Value::Empty));
                        if agreement_lo(cached, &lo_in).is_some() {
                            count(counts, "differ.new");
                            describe(counts, "differ_new", computed, &lo);
                            split(counts, &count, copy_loaded.as_ref(), key, &lo);
                            new_cells.push(key);
                            new += 1;
                        } else {
                            count(counts, "differ.lo_already");
                            describe(counts, "differ_lo_already", computed, &lo);
                        }
                    }
                },
            }
        }
        // Ruling T 4: the formula cells the run did not write, the
        // output's value against the copy's.
        let written: HashSet<(usize, u32, u32)> = r
            .cells
            .iter()
            .map(|(position, at, ..)| (*position, at.0, at.1))
            .collect();
        let mut not_written_differ: HashSet<(usize, u32, u32)> = HashSet::new();
        if let (Some((out_l, _)), Some((copy_l, copy_at))) = (&out_loaded, &copy_loaded) {
            for c in &out_l.all {
                let key = (c.sheet, c.at.0, c.at.1);
                if written.contains(&key) {
                    continue;
                }
                let lo = copy_at
                    .get(&key)
                    .map_or(Ok(Value::Empty), |i| copy_l.all[*i].value().clone());
                match agreement_lo(c.value(), &lo) {
                    Some(a) => count(counts, &format!("not_written.agree.{a}")),
                    None => {
                        count(counts, "not_written.differ");
                        not_written_differ.insert(key);
                    }
                }
            }
        }
        // Ruling U 7: over the cells each new difference reads at any
        // depth by the graph's edges, itself included.
        if !new_cells.is_empty() {
            let fed: HashSet<(usize, u32, u32)> = written.union(&r.kept).copied().collect();
            match out_loaded
                .as_ref()
                .and_then(|(l, at)| under(l, at, &new_cells, &fed, &not_written_differ))
            {
                None => {
                    for _ in &new_cells {
                        count(counts, "under.no_graph");
                    }
                }
                Some(found) => {
                    for keys in found {
                        for k in keys {
                            count(counts, &format!("under.{k}"));
                        }
                    }
                }
            }
        }
        if new > 0 {
            add(counts, &format!("lo.{kind}.finding.differ_new"), new);
            finding("differ_new", new, &mut findings);
        }
    }
    for (id, counts) in &ids {
        for (k, v) in counts {
            if *v > 0 {
                let _ = writeln!(out, "{id}\t{k}\t{v}");
            }
            add(&mut totals, k, *v);
        }
    }
    for (k, v) in &totals {
        let _ = writeln!(out, "total\t{k}\t{v}");
    }
    // The controls (ruling R 7).
    let mut controls = true;
    for n in [1, 2] {
        let input = scratch.join("controls").join(format!("control-{n}.xlsx"));
        let copy = copies.join(format!("control-{n}.xlsx"));
        let wanted: Placed = HashMap::from([(0, HashSet::from([(1u32, 2u32)]))]);
        let cached = copy_values(&input, &wanted)
            .ok()
            .and_then(|(_, v)| v.get(&(0, 1, 2)).cloned());
        let lo = copy_values(&copy, &wanted)
            .ok()
            .and_then(|(_, v)| v.get(&(0, 1, 2)).cloned());
        let input_wrong = cached == Some(Ok(Value::Number(999.0)));
        let recalculated = lo == Some(Ok(Value::Number(6.0)));
        let _ = writeln!(
            out,
            "control\t{n}\tinput_caches_999\t{}",
            if input_wrong { "yes" } else { "no" }
        );
        let _ = writeln!(
            out,
            "control\t{n}\tcopy_holds_6\t{}",
            if recalculated { "yes" } else { "no" }
        );
        controls &= input_wrong && recalculated;
    }
    // Control 3 (ruling U 5 and U 6): a measurement; it gates nothing.
    let read = |p: &Path| fs::read(p).ok();
    let controls_dir = scratch.join("controls");
    let third = match (
        read(&controls_dir.join("control-3-out.xlsx")),
        fs::read_to_string(controls_dir.join("control-3.tsv")).ok(),
        read(&copies.join("control-3-out.xlsx")),
    ) {
        (Some(o), Some(m), Some(c)) => control_3_compare(&o, &m, &c).ok(),
        _ => None,
    };
    let _ = writeln!(
        out,
        "control\t3\tcompared\t{}",
        if third.is_some() { "yes" } else { "no" }
    );
    if let Some((counts, lines)) = third {
        for (k, v) in &counts {
            let _ = writeln!(out, "total\t{k}\t{v}");
        }
        let mut text = lines.join("\n");
        text.push('\n');
        let _ = fs::write(scratch.join("control-3-values.tsv"), text);
    }
    let _ = writeln!(out, "summary\truns\t{}", runs.len());
    let _ = writeln!(out, "summary\tfindings\t{findings}");
    let _ = writeln!(
        out,
        "summary\tcontrols\t{}",
        if controls { "yes" } else { "no" }
    );
    let _ = writeln!(
        out,
        "summary\twhole\t{}",
        if controls { "yes" } else { "no" }
    );
    controls
}

/// Ruling U 7: for each cell of `cells`, the keys of what it reads at any
/// depth by the graph's edges over `loaded`'s formula cells, itself
/// included: `fn.<name>` for each listed function a fed formula among them
/// calls, `not_written_differ` when one of them is in `differ`, `none` when
/// neither holds. `None` when no graph can be built.
fn under(
    loaded: &compare::Loaded,
    at: &HashMap<(usize, u32, u32), usize>,
    cells: &[(usize, u32, u32)],
    fed: &HashSet<(usize, u32, u32)>,
    differ: &HashSet<(usize, u32, u32)>,
) -> Option<Vec<Vec<String>>> {
    let formulas: Vec<Option<Formula>> = loaded
        .all
        .iter()
        .map(|c| c.text.as_ref().ok().and_then(|t| parser::parse(t).ok()))
        .collect();
    let nodes: Vec<Node<'_>> = loaded
        .all
        .iter()
        .zip(&formulas)
        .map(|(c, f)| Node {
            sheet: c.sheet,
            row: c.at.0,
            column: c.at.1,
            formula: f.as_ref(),
        })
        .collect();
    let mut lookups = whole::lookups(&loaded.values);
    let g = graph::build(&nodes, &mut lookups).ok()?;
    let mut out = Vec::new();
    for cell in cells {
        let mut keys: BTreeSet<String> = BTreeSet::new();
        let mut reaches_differ = false;
        if let Some(&start) = at.get(cell) {
            let mut seen: HashSet<usize> = HashSet::from([start]);
            let mut waiting = vec![start];
            while let Some(v) = waiting.pop() {
                let c = &loaded.all[v];
                let place = (c.sheet, c.at.0, c.at.1);
                if fed.contains(&place)
                    && let Some(f) = &formulas[v]
                {
                    for name in whole::calls(f).0 {
                        keys.insert(format!("fn.{}", name.to_ascii_lowercase()));
                    }
                }
                if differ.contains(&place) {
                    reaches_differ = true;
                }
                for p in g.precedents(v) {
                    let p = *p as usize;
                    if seen.insert(p) {
                        waiting.push(p);
                    }
                }
            }
        }
        if reaches_differ {
            keys.insert("not_written_differ".to_string());
        }
        if keys.is_empty() {
            keys.insert("none".to_string());
        }
        out.push(keys.into_iter().collect());
    }
    Some(out)
}

/// A copy as the comparison reads it, with its formula cells' places.
type CopyLoaded = (compare::Loaded, HashMap<(usize, u32, u32), usize>);

/// Ruling T 3: a new difference split by evaluating the cell's formula
/// from the values the copy holds, and counted by `count`.
///
/// Its limit (ruling U 2): LibreOffice's copy holds its doubles rounded to
/// 15 significant digits, so a formula that subtracts is evaluated from
/// rounded operands, and `own` is not reliable for it.
fn split(
    counts: &mut Counts,
    count: &impl Fn(&mut Counts, &str),
    copy: Option<&CopyLoaded>,
    key: (usize, u32, u32),
    lo: &Cached,
) {
    let Some((loaded, at)) = copy else {
        count(counts, "split.copy_unloaded");
        return;
    };
    let Some(cell) = at.get(&key).map(|i| &loaded.all[*i]) else {
        count(counts, "split.unevaluated");
        count(counts, "split.unevaluated.no_formula");
        return;
    };
    match whole::split(&loaded.values, cell) {
        Split::Unevaluated(why) => {
            count(counts, "split.unevaluated");
            count(counts, &format!("split.unevaluated.{why}"));
        }
        Split::Value {
            value,
            listed,
            other,
            operators,
        } => {
            let value = Ok(value);
            if let Some(a) = agreement_lo(&value, lo) {
                count(counts, "split.reads");
                count(counts, &format!("split.reads.{a}"));
                return;
            }
            count(counts, "split.own");
            if let (Ok(Value::Number(a)), Ok(Value::Number(b))) = (&value, lo) {
                count(counts, &format!("split.own.gap.{}", gap_band(*a, *b)));
            }
            for f in &listed {
                count(counts, &format!("split.own.fn.{}", f.to_ascii_lowercase()));
            }
            if other {
                count(counts, "split.own.other_function");
            }
            if listed.is_empty() && !other {
                count(counts, "split.own.no_function");
                for o in &operators {
                    count(counts, &format!("split.own.no_function.op.{o}"));
                }
                if operators.is_empty() {
                    count(counts, "split.own.no_function.op.none");
                }
            }
        }
    }
}

/// The two controls (ruling R 7): `B1` reads `A1*3` and caches 999 where
/// 6 is right; the second asks for a full calculation on load, the first
/// does not. Built by emend's own calls at this commit; nothing in them
/// comes from a real workbook.
pub fn controls() -> Result<[Vec<u8>; 2], emend::Error> {
    let sheet = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
         <sheetData><row r=\"1\"><c r=\"A1\"><v>2</v></c><c r=\"B1\"><f>A1*3</f><v>999</v></c>\
         </row></sheetData></worksheet>";
    let mut first = Vec::new();
    let mut package = Package::new()?;
    package.replace_part(
        b"xl/worksheets/sheet1.xml",
        emend::replacement_from_reader(Cursor::new(sheet)),
    );
    package.write_to(&mut first)?;
    let mut package = Package::open(Cursor::new(first.clone()))?;
    if package.workbook()?.full_calc_on_load {
        return Err(emend::Error::Package(
            "the template asks for a full calculation on load",
        ));
    }
    // The second: the same cells, `<calcPr fullCalcOnLoad="1"/>` the
    // workbook part's last child, where the schema allows it after the
    // template's `<sheets>`.
    let parts = entries(&first).map_err(|()| emend::Error::Package("the first control"))?;
    let part = package.workbook()?.part.clone();
    let text = parts
        .get(&part)
        .and_then(|b| String::from_utf8(b.clone()).ok())
        .ok_or(emend::Error::Package("the template's workbook part"))?;
    let close = "</sheets></workbook>";
    if text.contains("<calcPr") || text.matches(close).count() != 1 {
        return Err(emend::Error::Package(
            "the template's workbook part is not as the control needs",
        ));
    }
    let flagged = text.replace(close, "</sheets><calcPr fullCalcOnLoad=\"1\"/></workbook>");
    package.replace_part(&part, emend::replacement_from_reader(Cursor::new(flagged)));
    let mut second = Vec::new();
    package.write_to(&mut second)?;
    Ok([first, second])
}

/// Control 3's rate, count of periods and principal (ruling U 4); made
/// up.
pub const C3_RATE: f64 = 0.0045;
/// The count of periods.
pub const C3_PERIODS: u32 = 36;
/// The principal, which the edit raises by 1.
pub const C3_PRINCIPAL: f64 = 25000.0;

/// The first row of the schedule; one row a period.
const C3_FIRST: u32 = 6;

/// Control 3's third sheet (ruling U 4): row 1 holds 0.1, 0.2 and 0.3 at
/// A1:C1; from row 2 each row's E cell holds a sum or difference near 0,
/// and the double IEEE arithmetic gives for it, worked out here.
pub fn near_zero() -> Vec<(&'static str, f64)> {
    let (a, b, c) = (0.1f64, 0.2f64, 0.3f64);
    vec![
        ("0.1+0.2-0.3", 0.1 + 0.2 - 0.3),
        ("(0.1+0.2)-0.3", (0.1 + 0.2) - 0.3),
        ("0.1+(0.2-0.3)", 0.1 + (0.2 - 0.3)),
        ("0.3-(0.1+0.2)", 0.3 - (0.1 + 0.2)),
        ("0.3-0.1-0.2", 0.3 - 0.1 - 0.2),
        ("1-0.9-0.1", 1.0 - 0.9 - 0.1),
        ("1.1-1-0.1", 1.1 - 1.0 - 0.1),
        ("0.7+0.1-0.8", 0.7 + 0.1 - 0.8),
        ("100.1-100-0.1", 100.1 - 100.0 - 0.1),
        ("A1+B1-C1", a + b - c),
        ("(A1+B1)-C1", (a + b) - c),
        ("A1+(B1-C1)", a + (b - c)),
        ("C1-A1-B1", c - a - b),
        ("C1-(A1+B1)", c - (a + b)),
    ]
}

/// The values of one sheet's cells, by (row, column), for evaluating
/// control 3's formulas in order.
struct SheetCells(HashMap<(u32, u32), Value>);

impl emend_calc::eval::Cells for SheetCells {
    fn value(&mut self, cell: &emend_calc::eval::Cell) -> Option<Value> {
        if cell.sheet.is_some() {
            return None;
        }
        Some(
            self.0
                .get(&(cell.row, cell.column))
                .cloned()
                .unwrap_or(Value::Empty),
        )
    }
}

/// One cell of control 3: its place and a number, or a formula whose
/// cached value emend-calc gives.
enum C3 {
    Number(f64),
    Formula(String),
}

/// A sheet's XML from its cells, each formula evaluated by emend-calc in
/// the order given (each reads only cells before it) and cached as it
/// evaluates; numbers written as Rust's shortest text that reads back as
/// the same double.
fn c3_sheet(cells: &[((u32, u32), C3)]) -> Result<String, emend::Error> {
    let mut values = SheetCells(HashMap::new());
    let mut rows: BTreeMap<u32, String> = BTreeMap::new();
    for ((row, col), cell) in cells {
        let name = CellRef {
            row: *row,
            col: *col,
        }
        .a1();
        let xml = match cell {
            C3::Number(n) => {
                values.0.insert((*row, *col), Value::Number(*n));
                format!("<c r=\"{name}\"><v>{n:?}</v></c>")
            }
            C3::Formula(text) => {
                let formula = parser::parse(text)
                    .map_err(|_| emend::Error::Package("a control formula does not parse"))?;
                let Ok(Value::Number(n)) = emend_calc::eval::evaluate(&formula, &mut values) else {
                    return Err(emend::Error::Package(
                        "a control formula does not give a number",
                    ));
                };
                values.0.insert((*row, *col), Value::Number(n));
                format!("<c r=\"{name}\"><f>{text}</f><v>{n:?}</v></c>")
            }
        };
        rows.entry(*row).or_default().push_str(&xml);
    }
    let body: String = rows
        .iter()
        .map(|(r, cells)| format!("<row r=\"{r}\">{cells}</row>"))
        .collect();
    Ok(format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
         <sheetData>{body}</sheetData></worksheet>"
    ))
}

/// The double emend-calc computes for control 3's payment.
fn c3_payment() -> Result<f64, emend::Error> {
    let formula = parser::parse(&format!("PMT({C3_RATE:?},{C3_PERIODS},-{C3_PRINCIPAL:?})"))
        .map_err(|_| emend::Error::Package("the payment does not parse"))?;
    match emend_calc::eval::evaluate(&formula, &mut SheetCells(HashMap::new())) {
        Ok(Value::Number(n)) => Ok(n),
        _ => Err(emend::Error::Package("the payment is not a number")),
    }
}

/// One form of control 3's schedule: rate at B1, periods at B2,
/// principal at B3, the payment at B4 (by `PMT` when `by_function`, else
/// the number emend-calc computes for it), and from row 6 one row a
/// period: A the period, B the balance, C the interest, D the principal
/// part, E the next balance.
fn c3_schedule(by_function: bool) -> Result<String, emend::Error> {
    let mut cells = vec![
        ((1, 2), C3::Number(C3_RATE)),
        ((2, 2), C3::Number(f64::from(C3_PERIODS))),
        ((3, 2), C3::Number(C3_PRINCIPAL)),
        (
            (4, 2),
            if by_function {
                C3::Formula("PMT(B1,B2,-B3)".to_string())
            } else {
                C3::Number(c3_payment()?)
            },
        ),
    ];
    for k in 0..C3_PERIODS {
        let row = C3_FIRST + k;
        cells.push(((row, 1), C3::Number(f64::from(k + 1))));
        cells.push((
            (row, 2),
            C3::Formula(if k == 0 {
                "B3".to_string()
            } else {
                format!("E{}", row - 1)
            }),
        ));
        cells.push(((row, 3), C3::Formula(format!("B{row}*$B$1"))));
        cells.push(((row, 4), C3::Formula(format!("$B$4-C{row}"))));
        cells.push(((row, 5), C3::Formula(format!("B{row}-D{row}"))));
    }
    c3_sheet(&cells)
}

/// Control 3 (ruling U 4): Sheet1 the schedule with its payment by `PMT`,
/// Sheet2 the same with the payment a number, Sheet3 the cells near 0.
/// Built by emend's own calls; every value is made up or computed here.
pub fn control_3() -> Result<Vec<u8>, emend::Error> {
    let mut package = Package::new()?;
    let second = package.add_sheet("Sheet2")?;
    let third = package.add_sheet("Sheet3")?;
    let mut first = Vec::new();
    package.write_to(&mut first)?;
    let mut package = Package::open(Cursor::new(first))?;
    let mut near = vec![
        ((1, 1), C3::Number(0.1)),
        ((1, 2), C3::Number(0.2)),
        ((1, 3), C3::Number(0.3)),
    ];
    for (i, (text, _)) in near_zero().iter().enumerate() {
        near.push(((2 + i as u32, 5), C3::Formula((*text).to_string())));
    }
    for (part, xml) in [
        (b"xl/worksheets/sheet1.xml".to_vec(), c3_schedule(true)?),
        (second, c3_schedule(false)?),
        (third, c3_sheet(&near)?),
    ] {
        package.replace_part(&part, emend::replacement_from_reader(Cursor::new(xml)));
    }
    let mut out = Vec::new();
    package.write_to(&mut out)?;
    Ok(out)
}

/// Control 3 edited as a run edits (ruling U 5): the principal raised by
/// 1 on Sheet1 and Sheet2 in one call, no date given. The output, and its
/// manifest: a `written` line for each cell written, by its sheet's
/// position, row and column.
pub fn control_3_run(input: &[u8]) -> Result<(Vec<u8>, String), emend::Error> {
    let mut package = Package::open(Cursor::new(input.to_vec()))?;
    let edits: Vec<Edit> = ["Sheet1", "Sheet2"]
        .iter()
        .map(|sheet| Edit {
            sheet: (*sheet).to_string(),
            cell: CellRef { row: 3, col: 2 },
            to: To::Number(C3_PRINCIPAL + 1.0),
        })
        .collect();
    let report = recalc::recalculate(&mut package, &edits, None)
        .map_err(|_| emend::Error::Package("control 3's edit"))?;
    let mut manifest = String::new();
    for (at, _) in &report.written {
        let position = match at.sheet.as_str() {
            "Sheet1" => 0,
            "Sheet2" => 1,
            _ => 2,
        };
        manifest.push_str(&format!(
            "written\t{position}\t{}\t{}\n",
            at.cell.row, at.cell.col
        ));
    }
    let mut out = Vec::new();
    package.write_to(&mut out)?;
    Ok((out, manifest))
}

/// Control 3's comparison (ruling U 5 and U 6; it gates nothing): each
/// written cell of the output against LibreOffice's copy, by agreement,
/// under `control3.pmt` (Sheet1) or `control3.number` (Sheet2); each cell
/// near 0 of the copy against the double IEEE arithmetic gives, as
/// `control3.near_zero.lo.ieee_15` (the same to 15 digits), `.zero` or
/// `.other`, and emend-calc's own value against it as
/// `control3.near_zero.emend.same_double` or `.differ`. The counts, and a
/// line for each cell with its values, fictional all, for the log.
pub fn control_3_compare(
    output: &[u8],
    manifest: &str,
    copy: &[u8],
) -> Result<(Counts, Vec<String>), ()> {
    let mut written: Placed = HashMap::new();
    for line in manifest.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let ["written", position, row, col] = f.as_slice() else {
            return Err(());
        };
        written
            .entry(position.parse().map_err(|_| ())?)
            .or_default()
            .insert((row.parse().map_err(|_| ())?, col.parse().map_err(|_| ())?));
    }
    let near: Vec<(&str, f64)> = near_zero();
    let mut wanted = written.clone();
    wanted.insert(2, (0..near.len() as u32).map(|i| (2 + i, 5)).collect());
    let ours = |bytes: &[u8]| -> Result<PlacedValues, ()> {
        let mut package = Package::open(Cursor::new(bytes.to_vec())).map_err(|_| ())?;
        let workbook = package.workbook().map_err(|_| ())?.clone();
        if workbook.sheets.len() != 3 {
            return Err(());
        }
        let mut all = HashMap::new();
        for (position, cells) in &wanted {
            for (at, v) in values_at(&mut package, &workbook.sheets[*position].part, cells)? {
                all.insert((*position, at.0, at.1), v);
            }
        }
        Ok(all)
    };
    let (out, lo) = (ours(output)?, ours(copy)?);
    let mut counts = Counts::new();
    for k in AGREE {
        add(&mut counts, &format!("control3.pmt.agree.{k}"), 0);
        add(&mut counts, &format!("control3.number.agree.{k}"), 0);
    }
    for k in [
        "control3.pmt.differ",
        "control3.number.differ",
        "control3.near_zero.lo.ieee_15",
        "control3.near_zero.lo.ieee_15_two_step",
        "control3.near_zero.lo.zero",
        "control3.near_zero.lo.other",
        "control3.near_zero.emend.same_double",
        "control3.near_zero.emend.differ",
    ] {
        add(&mut counts, k, 0);
    }
    let number = |v: Option<&Cached>| match v {
        Some(Ok(Value::Number(n))) => format!("{n:?}"),
        Some(Ok(Value::Empty)) | None => "empty".to_string(),
        Some(_) => "not_a_number".to_string(),
    };
    let mut lines = Vec::new();
    let mut places: Vec<(usize, u32, u32)> = written
        .iter()
        .flat_map(|(p, cells)| cells.iter().map(move |(r, c)| (*p, *r, *c)))
        .collect();
    places.sort_unstable();
    for key in places {
        let form = if key.0 == 0 { "pmt" } else { "number" };
        let (a, b) = (out.get(&key), lo.get(&key));
        let outcome = match (a, b) {
            (Some(a), Some(b)) => agreement_lo(a, b),
            _ => None,
        };
        match outcome {
            Some(k) => add(&mut counts, &format!("control3.{form}.agree.{k}"), 1),
            None => add(&mut counts, &format!("control3.{form}.differ"), 1),
        }
        lines.push(format!(
            "control3\t{form}\t{}\temend {}\tlibreoffice {}\t{}",
            CellRef {
                row: key.1,
                col: key.2
            }
            .a1(),
            number(a),
            number(b),
            outcome.unwrap_or("differ")
        ));
    }
    for (i, (text, ieee)) in near.iter().enumerate() {
        let key = (2, 2 + i as u32, 5);
        let ieee_v: Cached = Ok(Value::Number(*ieee));
        let lo_k = match lo.get(&key) {
            Some(v) if agreement(&ieee_v, v).is_some() => "ieee_15",
            Some(v) if agreement_lo(&ieee_v, v).is_some() => "ieee_15_two_step",
            Some(Ok(Value::Number(n))) if *n == 0.0 => "zero",
            _ => "other",
        };
        add(&mut counts, &format!("control3.near_zero.lo.{lo_k}"), 1);
        let emend_k = if out.get(&key) == Some(&ieee_v) {
            "same_double"
        } else {
            "differ"
        };
        add(
            &mut counts,
            &format!("control3.near_zero.emend.{emend_k}"),
            1,
        );
        lines.push(format!(
            "control3\tnear_zero\t{text}\tieee {ieee:?}\temend {}\tlibreoffice {}\t{lo_k}",
            number(out.get(&key)),
            number(lo.get(&key))
        ));
    }
    Ok((counts, lines))
}

#[cfg(test)]
mod tests;
