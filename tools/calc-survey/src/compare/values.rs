//! Values from outside (`specs/0067-ironcalc-comparison.md`, "The values",
//! planning's ruling A): the `values` file, the sink that writes
//! `emend-calc`'s own values in its form under `--whole`, and the
//! `--values` mode that classes a values file's cells against the cached
//! values.
//!
//! # The values file
//!
//! First one line per worksheet, `sheet\t<ordinal>\t<hash>`: the
//! worksheet's place among the workbook's worksheets from 0, chartsheets
//! not counted (ironcalc's sheet index), and the 64-bit FNV-1a hash of its
//! name in lower case, in hexadecimal, as [`crate::cells`] hashes it. Then
//! one line per formula cell, `<ordinal>\t<row>\t<column>\t<type>\t<value>`,
//! the type `number`, `text`, `boolean`, `error`, `empty` (written by the
//! sink alone, for `Value::Empty`), `none` or `other`. A number is Rust's
//! `{}` for f64, which reads back to the same double; a text has `\`, tab,
//! CR and LF escaped as `\\`, `\t`, `\r`, `\n`; a boolean is `TRUE` or
//! `FALSE`; an error is its text. The file holds corpus content: it stays
//! in the caller's scratch directory and nothing of it is printed.
//!
//! # The sink (ruling A 3)
//!
//! With `CALC_SURVEY_VALUES` naming a directory, `--whole` writes there,
//! for each workbook it reads, `<id>.tsv`: the sheet lines and one line per
//! cell it evaluated to a value whose outcome is `agree.*` or `differ`,
//! that value. Without the variable nothing is written; `--whole`'s
//! counts and printing do not change either way.
//!
//! # `--values <corpus directory> <values directory>`
//!
//! For each workbook, the cells are `--whole`'s: the same [`super::load`]
//! and its `all`, every formula cell of every worksheet. The values file is
//! `<values directory>/<id>.tsv`. When there is none, every cell is
//! `unread`, by the reason the file `<id>.unread` holds (`refused`,
//! `panic`, `timeout`, or `crash` for a process ended by another signal or
//! status, the memory cap's among them; `missing` when there is no such
//! file or it holds another word). When the file's sheet lines are not the workbook's
//! worksheets (count and hashes, in order), or a line does not read, every
//! cell is `unread.sheets_differ` or `unread.malformed`.
//!
//! Each cell is one of (`values.<class>`, and `by.values.<producer>.<class>`):
//! - `agree.<same_double|digits_15|text|boolean|error>` or `differ`: the
//!   outcome [`super::compare`] gives the value against the cell's cached
//!   value, the rule `--whole` applies (called, not copied; its diagnostic
//!   keys are dropped). A value of type `other`, or an error text that is
//!   not one of Excel's, is `differ`.
//! - `absent`: no line for the cell, or one of type `none`.
//! - `unread.<reason>`, as above.
//!
//! The splits of `differ` (planning's ruling B 2), each as
//! `values.differ.<split>` and `by.values.<producer>.differ.<split>`:
//! `types.<cache>_<tool>`, the pair of types (number, text, boolean,
//! error, other; a cached value that does not read is other);
//! `number.<near|far>` for number against number, near when they agree to
//! a relative 1e-9; `root` or `dependent`, dependent when a formula cell
//! the cell reads directly (a precedent in `emend_calc::graph`, through a
//! reference, a name or a table) differs or is unread, and for each root
//! `root.fn.<NAME>` for each listed function its formula calls,
//! `root.fn.unlisted` when it calls any other, `root.fn.none` when it calls
//! none and `root.fn.unparsed` when it does not parse; `graph_not_built`
//! when the graph has too many edges.
//!
//! Beside the classes: `values.differ.error` for a `differ` whose value is
//! an error while the cached value is not; `values.differ.error_text` for
//! one whose error text is not Excel's; `values.differ.fn.TODAY` and
//! `values.differ.fn.NOW` for a `differ` whose own formula calls `TODAY`
//! or `NOW` (a cell that reads such a cell is not counted there; ruling
//! A 2); `values.extra` for each formula-cell line of the file no cell of
//! the set takes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};

use emend_calc::graph::{self, Node};
use emend_calc::parser::{self, Expr, Formula};
use emend_calc::value::{ErrorValue, Value};

use super::{Book, Cached, Operands, compare, load, outcome};
use crate::analyse::{Counts, add};

/// The reasons a workbook's cells are unread.
pub const UNREAD: &[&str] = &[
    "refused",
    "panic",
    "timeout",
    "crash",
    "missing",
    "sheets_differ",
    "malformed",
];

/// The agreeing outcomes, as the last part of a key.
pub const AGREE: &[&str] = &[
    "agree.same_double",
    "agree.digits_15",
    "agree.text",
    "agree.boolean",
    "agree.error",
];

/// Every key the mode knows, so the totals print each one, 0 included.
pub fn keys() -> Vec<String> {
    let mut classes: Vec<String> = AGREE.iter().map(|s| (*s).to_string()).collect();
    classes.push("differ".to_string());
    classes.push("absent".to_string());
    classes.extend(UNREAD.iter().map(|r| format!("unread.{r}")));
    let mut keys = vec![
        "values.read".to_string(),
        "values.differ.error".to_string(),
        "values.differ.error_text".to_string(),
        "values.differ.fn.TODAY".to_string(),
        "values.differ.fn.NOW".to_string(),
        "values.extra".to_string(),
    ];
    for c in &classes {
        keys.push(format!("values.{c}"));
    }
    for p in crate::byfunction::PRODUCERS {
        keys.push(format!("by.values.{p}.read"));
        for c in &classes {
            keys.push(format!("by.values.{p}.{c}"));
        }
    }
    let splits = split_keys();
    for k in &splits {
        keys.push(format!("values.differ.{k}"));
    }
    for p in crate::byfunction::PRODUCERS {
        for k in &splits {
            keys.push(format!("by.values.{p}.differ.{k}"));
        }
    }
    keys
}

/// The types a split by the pair of types names.
pub const TYPES: &[&str] = &["number", "text", "boolean", "error", "other"];

/// The fixed split keys of `differ` (ruling B 2), after `differ.`; the
/// root's function keys for the listed functions come when counted.
pub fn split_keys() -> Vec<String> {
    let mut keys = Vec::new();
    for a in TYPES {
        for b in TYPES {
            keys.push(format!("types.{a}_{b}"));
        }
    }
    for k in [
        "number.near",
        "number.far",
        "root",
        "dependent",
        "graph_not_built",
        "root.fn.unlisted",
        "root.fn.none",
        "root.fn.unparsed",
    ] {
        keys.push(k.to_string());
    }
    keys
}

thread_local! {
    /// The sink's directory, read once, and the workbook being read.
    static SINK: RefCell<(Option<Option<PathBuf>>, String)> = const { RefCell::new((None, String::new())) };
}

/// Starts the workbook `id` for the sink.
pub fn begin(id: &str) {
    SINK.with(|s| {
        let mut s = s.borrow_mut();
        if s.0.is_none() {
            s.0 = Some(std::env::var_os("CALC_SURVEY_VALUES").map(PathBuf::from));
        }
        s.1 = id.to_string();
    });
}

/// Writes one workbook's values, when the sink is on: each `(cell, value)`
/// of `computed`.
pub(super) fn write(book: &Book, computed: &[(usize, (u32, u32), &Value)]) {
    let target = SINK.with(|s| {
        let s = s.borrow();
        match &s.0 {
            Some(Some(dir)) if !s.1.is_empty() => Some(dir.join(format!("{}.tsv", s.1))),
            _ => None,
        }
    });
    let Some(target) = target else {
        return;
    };
    let sheets = worksheets(book);
    let ordinal: HashMap<usize, usize> = sheets
        .iter()
        .enumerate()
        .map(|(o, (index, _))| (*index, o))
        .collect();
    let mut text = String::new();
    for (o, (_, own)) in sheets.iter().enumerate() {
        let _ = writeln!(text, "sheet\t{o}\t{:016x}", hash(own));
    }
    for (sheet, at, value) in computed {
        let Some(o) = ordinal.get(sheet) else {
            continue;
        };
        let (kind, v) = parts(value);
        let _ = writeln!(text, "{o}\t{}\t{}\t{kind}\t{v}", at.0, at.1);
    }
    let _ = std::fs::write(target, text);
}

/// The workbook's worksheets in order: each one's index in the workbook's
/// sheets and its name in lower case.
fn worksheets(book: &Book) -> Vec<(usize, String)> {
    let mut sheets: Vec<(usize, String)> = book
        .index
        .iter()
        .map(|(own, index)| (*index, own.clone()))
        .collect();
    sheets.sort();
    sheets
}

/// A sheet name's hash, as [`crate::cells`] gives it.
fn hash(name: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in name.to_lowercase().as_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// A value's type and text in a values file.
fn parts(value: &Value) -> (&'static str, String) {
    match value {
        Value::Number(n) => ("number", format!("{n}")),
        Value::Text(t) => ("text", escape(t)),
        Value::Boolean(b) => ("boolean", if *b { "TRUE" } else { "FALSE" }.to_string()),
        Value::Error(e) => ("error", e.text().to_string()),
        Value::Empty => ("empty", String::new()),
        // A kind a later emend-calc adds; control 1 would show it.
        _ => ("other", String::new()),
    }
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}

fn unescape(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        out.push(match chars.next()? {
            '\\' => '\\',
            't' => '\t',
            'r' => '\r',
            'n' => '\n',
            _ => return None,
        });
    }
    Some(out)
}

/// A line's value: one to compare, none (`absent`), or one that is
/// `differ` by its type.
enum Line {
    Value(Value),
    None,
    /// `other`, or an error text that is not Excel's (`true`).
    Differ(bool),
}

fn read_value(kind: &str, text: &str) -> Option<Line> {
    Some(match kind {
        "number" => {
            let n: f64 = text.parse().ok()?;
            if !n.is_finite() {
                return None;
            }
            Line::Value(Value::Number(n))
        }
        "text" => Line::Value(Value::Text(unescape(text)?)),
        "boolean" => Line::Value(Value::Boolean(match text {
            "TRUE" => true,
            "FALSE" => false,
            _ => return None,
        })),
        "error" => match ErrorValue::from_text(text) {
            Some(e) => Line::Value(Value::Error(e)),
            None => Line::Differ(true),
        },
        "empty" => Line::Value(Value::Empty),
        "none" => Line::None,
        "other" => Line::Differ(false),
        _ => return None,
    })
}

/// A values file: its sheet hashes in order and its cells' (type, text)
/// by (ordinal, row, column).
type Parsed = (Vec<u64>, HashMap<(usize, u32, u32), (String, String)>);

fn parse_file(text: &str) -> Option<Parsed> {
    let mut sheets = Vec::new();
    let mut cells = HashMap::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f.as_slice() {
            ["sheet", o, h] => {
                if o.parse::<usize>().ok()? != sheets.len() {
                    return None;
                }
                sheets.push(u64::from_str_radix(h, 16).ok()?);
            }
            [o, r, c, kind, v] => {
                let key = (o.parse().ok()?, r.parse().ok()?, c.parse().ok()?);
                if cells
                    .insert(key, ((*kind).to_string(), (*v).to_string()))
                    .is_some()
                {
                    return None;
                }
            }
            _ => return None,
        }
    }
    Some((sheets, cells))
}

/// Whether a formula's own text calls `name`, at any depth.
fn calls_named(formula: &Formula, name: &str) -> bool {
    let mut waiting = vec![&formula.expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Call {
                name: n, arguments, ..
            } => {
                if n.text.eq_ignore_ascii_case(name) {
                    return true;
                }
                waiting.extend(arguments.iter().filter_map(|a| a.value.as_ref()));
            }
            Expr::Group { inner, .. } => waiting.push(inner),
            Expr::Prefix { operand, .. } | Expr::Percent { operand, .. } => waiting.push(operand),
            Expr::Chain { first, steps } => {
                waiting.push(first);
                waiting.extend(steps.iter().map(|s| &s.right));
            }
            _ => {}
        }
    }
    false
}

/// The outcome [`compare`] gives `value` against `cached`: an `agree.*`
/// key or `differ`.
fn decide(value: &Value, cached: &Cached, dummy: &Formula) -> String {
    let mut local = Counts::new();
    let operands = Operands {
        magnitude: 0.0,
        formula_precedent: false,
        fewest: None,
        most: None,
        cached_digits: None,
    };
    compare(value, cached, dummy, &operands, &mut local);
    outcome(&local)
}

/// `--values`'s counts of one workbook. Any refusal of emend's reader makes
/// the whole workbook unreadable, as under `--whole`.
pub fn book<R: Read + Seek + 'static>(reader: R, dir: &Path, id: &str) -> Result<Counts, ()> {
    let loaded = load(reader)?;
    let dummy = parser::parse("0").map_err(|_| ())?;
    let mut counts = Counts::new();
    let producer_key = loaded.producer_key;
    add(&mut counts, producer_key, 1);
    let producer = producer_key
        .strip_prefix("producer.")
        .unwrap_or(producer_key);
    let sheets = worksheets(&loaded.values);
    let ordinal: HashMap<usize, usize> = sheets
        .iter()
        .enumerate()
        .map(|(o, (index, _))| (*index, o))
        .collect();
    let class = |counts: &mut Counts, c: &str| {
        add(counts, "values.read", 1);
        add(counts, &format!("values.{c}"), 1);
        add(counts, &format!("by.values.{producer}.read"), 1);
        add(counts, &format!("by.values.{producer}.{c}"), 1);
    };
    let unread = |counts: &mut Counts, why: &str| {
        for _ in &loaded.all {
            class(counts, &format!("unread.{why}"));
        }
    };
    let Ok(text) = std::fs::read_to_string(dir.join(format!("{id}.tsv"))) else {
        let why = std::fs::read_to_string(dir.join(format!("{id}.unread")))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| ["refused", "panic", "timeout", "crash"].contains(&s.as_str()))
            .unwrap_or_else(|| "missing".to_string());
        unread(&mut counts, &why);
        return Ok(counts);
    };
    let Some((hashes, mut cells)) = parse_file(&text) else {
        unread(&mut counts, "malformed");
        return Ok(counts);
    };
    if cells
        .values()
        .any(|(kind, v)| read_value(kind, v).is_none())
    {
        unread(&mut counts, "malformed");
        return Ok(counts);
    }
    let ours: Vec<u64> = sheets.iter().map(|(_, own)| hash(own)).collect();
    if hashes != ours {
        unread(&mut counts, "sheets_differ");
        return Ok(counts);
    }
    // Each cell's outcome, and for a `differ` its split (ruling B 2).
    let mut outcomes: Vec<String> = Vec::with_capacity(loaded.all.len());
    let mut differs: Vec<usize> = Vec::new();
    for (i, c) in loaded.all.iter().enumerate() {
        let key = ordinal.get(&c.sheet).map(|o| (*o, c.at.0, c.at.1));
        let line = key.and_then(|k| cells.remove(&k));
        let Some((kind, v)) = line else {
            class(&mut counts, "absent");
            outcomes.push("absent".to_string());
            continue;
        };
        // Every line read before any cell was counted.
        let Some(read) = read_value(&kind, &v) else {
            return Err(());
        };
        let (out, tool, near) = match read {
            Line::None => {
                class(&mut counts, "absent");
                outcomes.push("absent".to_string());
                continue;
            }
            Line::Value(value) => {
                let out = decide(&value, c.value(), &dummy);
                let near = match (&value, c.value()) {
                    (Value::Number(a), Ok(Value::Number(b))) => {
                        Some(if (a - b).abs() <= NEAR * a.abs().max(b.abs()) {
                            "near"
                        } else {
                            "far"
                        })
                    }
                    _ => None,
                };
                (out, kind_of_value(&value), near)
            }
            Line::Differ(error_text) => {
                if error_text {
                    add(&mut counts, "values.differ.error_text", 1);
                }
                (
                    "differ".to_string(),
                    if error_text { "error" } else { "other" },
                    None,
                )
            }
        };
        class(&mut counts, &out);
        if out == "differ" {
            let cache = kind_of_cached(c.value());
            if tool == "error" && cache != "error" {
                add(&mut counts, "values.differ.error", 1);
            }
            split(&mut counts, producer, &format!("types.{cache}_{tool}"));
            if let Some(n) = near {
                split(&mut counts, producer, &format!("number.{n}"));
            }
            if let Ok(text) = &c.text
                && let Ok(f) = parser::parse(text)
            {
                for name in ["TODAY", "NOW"] {
                    if calls_named(&f, name) {
                        add(&mut counts, &format!("values.differ.fn.{name}"), 1);
                    }
                }
            }
            differs.push(i);
        }
        outcomes.push(out);
    }
    if !differs.is_empty() {
        roots(&loaded, &outcomes, &differs, producer, &mut counts);
    }
    add(&mut counts, "values.extra", cells.len() as u64);
    Ok(counts)
}

/// The relative gap within which two numbers are `near` (ruling B 2 b).
const NEAR: f64 = 1e-9;

/// The pair-of-types part of a value: number, text, boolean, error or
/// other.
fn kind_of_value(value: &Value) -> &'static str {
    match value {
        Value::Number(_) => "number",
        Value::Text(_) => "text",
        Value::Boolean(_) => "boolean",
        Value::Error(_) => "error",
        _ => "other",
    }
}

/// The same for a cached value; one that does not read is `other`.
fn kind_of_cached(cached: &Cached) -> &'static str {
    match cached {
        Ok(v) => kind_of_value(v),
        Err(_) => "other",
    }
}

/// Adds a split's key, `values.differ.<key>` and by producer.
fn split(counts: &mut Counts, producer: &str, key: &str) {
    add(counts, &format!("values.differ.{key}"), 1);
    add(counts, &format!("by.values.{producer}.differ.{key}"), 1);
}

/// Root and dependent (ruling B 2 c): a differing cell is dependent when a
/// formula cell it reads directly (a precedent of `emend_calc::graph`,
/// through a reference, a name or a table) differs or is unread, and root
/// otherwise; each root by the listed functions its formula calls,
/// `unlisted` for any other name, `none` for no call. Every formula that
/// parses is a node, kept or not; one that does not parse has no
/// precedent. When the graph is not built (too many edges) every differing
/// cell counts `differ.graph_not_built`.
fn roots(
    loaded: &super::Loaded,
    outcomes: &[String],
    differs: &[usize],
    producer: &str,
    counts: &mut Counts,
) {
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
    let mut lookups = super::whole::lookups(&loaded.values);
    let Ok(graph) = graph::build(&nodes, &mut lookups) else {
        for _ in differs {
            split(counts, producer, "graph_not_built");
        }
        return;
    };
    for v in differs {
        let dependent = graph.precedents(*v).iter().any(|&p| {
            let p = p as usize;
            p != *v && (outcomes[p] == "differ" || outcomes[p].starts_with("unread."))
        });
        if dependent {
            split(counts, producer, "dependent");
            continue;
        }
        split(counts, producer, "root");
        match &formulas[*v] {
            None => split(counts, producer, "root.fn.unparsed"),
            Some(f) => {
                let (listed, other) = super::whole::calls(f);
                for name in &listed {
                    split(counts, producer, &format!("root.fn.{name}"));
                }
                if other {
                    split(counts, producer, "root.fn.unlisted");
                }
                if listed.is_empty() && !other {
                    split(counts, producer, "root.fn.none");
                }
            }
        }
    }
}

/// A value written and read back, for the unit tests.
#[cfg(test)]
fn round_trip(value: &Value) -> Option<Value> {
    let (kind, text) = parts(value);
    match read_value(kind, &text)? {
        Line::Value(v) => Some(v),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_read_back_as_written() {
        for v in [
            Value::Number(0.1),
            Value::Number(-0.0),
            Value::Number(1e300),
            Value::Number(1.0 / 3.0),
            Value::Number(123_456_789.123_456_78),
            Value::Text("a\tb\\c\nd\re".to_string()),
            Value::Text(String::new()),
            Value::Boolean(true),
            Value::Boolean(false),
            Value::Error(ErrorValue::Div0),
            Value::Error(ErrorValue::NA),
            Value::Empty,
        ] {
            let back = round_trip(&v);
            match (&v, &back) {
                (Value::Number(a), Some(Value::Number(b))) => assert_eq!(a.to_bits(), b.to_bits()),
                _ => assert_eq!(Some(v.clone()), back),
            }
        }
    }

    #[test]
    fn other_error_texts_differ_and_bad_lines_refuse() {
        assert!(matches!(
            read_value("error", "#ERROR!"),
            Some(Line::Differ(true))
        ));
        assert!(matches!(read_value("other", ""), Some(Line::Differ(false))));
        assert!(matches!(read_value("none", ""), Some(Line::None)));
        assert!(read_value("number", "x").is_none());
        assert!(read_value("number", "inf").is_none());
        assert!(read_value("text", "a\\q").is_none());
        assert!(read_value("kind", "").is_none());
        assert!(parse_file("sheet\t1\t00").is_none());
        assert!(parse_file("0\t1\t1\tnumber\t1\n0\t1\t1\tnumber\t2").is_none());
        assert!(parse_file("0\t1\t1\tnumber").is_none());
        let (s, c) = parse_file("sheet\t0\tff\n0\t2\t3\tnumber\t6").unwrap();
        assert_eq!(s, vec![255]);
        assert_eq!(c.get(&(0, 2, 3)).map(|x| x.1.as_str()), Some("6"));
    }

    #[test]
    fn the_rule_is_compare_s() {
        let dummy = parser::parse("0").unwrap();
        let d = |a: Value, b: Cached| decide(&a, &b, &dummy);
        assert_eq!(
            d(Value::Number(6.0), Ok(Value::Number(6.0))),
            "agree.same_double"
        );
        assert_eq!(d(Value::Number(6.0), Ok(Value::Number(999.0))), "differ");
        assert_eq!(
            d(Value::Number(0.1 + 0.2), Ok(Value::Number(0.3))),
            "agree.digits_15"
        );
        assert_eq!(
            d(Value::Text("a".into()), Ok(Value::Text("a".into()))),
            "agree.text"
        );
        assert_eq!(
            d(
                Value::Error(ErrorValue::NA),
                Ok(Value::Error(ErrorValue::NA))
            ),
            "agree.error"
        );
        assert_eq!(
            d(Value::Error(ErrorValue::NA), Ok(Value::Number(1.0))),
            "differ"
        );
    }

    #[test]
    fn calls_are_found_at_any_depth() {
        let f = parser::parse("1+IF(A1,NOW(),2)").unwrap();
        assert!(calls_named(&f, "NOW"));
        assert!(!calls_named(&f, "TODAY"));
        let g = parser::parse("today()-1").unwrap();
        assert!(calls_named(&g, "TODAY"));
    }

    #[test]
    fn the_splits_of_differ_by_types_gap_and_root() {
        // Home: A1 1; B1 =A1*2 (2); C1 =B1+1 (3); D1 =SUM(A1) (1);
        // E1 =A1/3 cached to 12 digits. The values give B1 5 (a root),
        // C1 6 (reads B1: dependent), D1 1 (agrees), E1 to 16 digits
        // (near) and F1 =UPPER("a") a number against the cached text.
        let home = r#"<c r="A1"><v>1</v></c><c r="B1"><f>A1*2</f><v>2</v></c><c r="C1"><f>B1+1</f><v>3</v></c><c r="D1"><f>SUM(A1)</f><v>1</v></c><c r="E1"><f>A1/3</f><v>0.333333333333</v></c><c r="F1" t="str"><f>UPPER("a")</f><v>A</v></c>"#;
        let dir = std::env::temp_dir().join(format!("calc-survey-values-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = format!(
            "sheet\t0\t{:016x}\nsheet\t1\t{:016x}\n0\t1\t2\tnumber\t5\n0\t1\t3\tnumber\t6\n0\t1\t4\tnumber\t1\n0\t1\t5\tnumber\t{}\n0\t1\t6\tnumber\t7\n",
            hash("Home"),
            hash("Data"),
            1.0_f64 / 3.0
        );
        std::fs::write(dir.join("000000000001.tsv"), file).unwrap();
        let book = super::super::tests::book_with_app(home, "", None);
        let c = super::book(book, &dir, "000000000001").unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let n = |k: &str| c.get(k).copied().unwrap_or(0);
        assert_eq!(n("values.read"), 5);
        assert_eq!(n("values.agree.same_double"), 1);
        assert_eq!(n("values.differ"), 4);
        assert_eq!(n("values.differ.types.number_number"), 3);
        assert_eq!(n("values.differ.types.text_number"), 1);
        assert_eq!(n("values.differ.number.far"), 2);
        assert_eq!(n("values.differ.number.near"), 1);
        assert_eq!(n("values.differ.root"), 3);
        assert_eq!(n("values.differ.dependent"), 1);
        assert_eq!(n("values.differ.root.fn.none"), 2);
        assert_eq!(n("values.differ.root.fn.UPPER"), 1);
        assert_eq!(n("by.values.absent.differ.dependent"), 1);
    }

    #[test]
    fn hashes_are_the_cell_sink_s() {
        assert_eq!(hash("Costs"), hash("COSTS"));
        assert_eq!(hash(""), 0xcbf2_9ce4_8422_2325);
    }
}
