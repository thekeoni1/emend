//! The Excel check set of Milestone 11 part 6
//! (`specs/0066-excel-check-and-release-0-3-0.md`, "The set, the scripts and
//! the stage (P2)", "P2: the brief's points" and planning's rulings A to C).
//!
//! Usage: `excel-set m11 <out dir>`; the directory must not exist.
//!
//! The cases come from the list (`records/logs/m11p6-p1/list.md`): one table
//! in this tool, [`items::books`], each case a formula cell with its list
//! item, its rule in one sentence (ruling B 4) and its source. The cases of
//! an unproven function are its head case and its unit tests' cases
//! ([`mod@unit`], ruling A 1 and C 10).
//!
//! Round 2 (specs/0066 ruling G 7): each case of the ten sheets Excel
//! would not load in round 1 ([`items::PROBED`]) is in a probe workbook of
//! its own, group `probe`, with its sheet's inputs; the new probes of
//! rulings G 3 to G 6 ([`items::round_two`]) are probes too. `run` prints
//! each count.
//!
//! Each workbook ([`Book`]) is built through emend's own calls from the
//! new-workbook template; what emend has no call for is a recorded
//! substitution of text in one part ([`Subst`]), named in the manifest
//! (ruling C 4). Every case formula is written with the cached text
//! [`SENTINEL`] (ruling C 2).
//!
//! The values `emend-calc` gives come from its public call
//! ([`emend_calc::recalc::recalculate`], ruling C 1):
//! - a workbook of functions or rules: its input, opened, with each formula
//!   cell set to its own text, so that every one is fed; the call's report
//!   gives each cell's value or why it was kept, and its output is emend's
//!   output for the opener's first mode;
//! - a recalculation workbook: a first pass as above makes the input (its
//!   cached values are emend-calc's before the edit), then the case's own
//!   edits make the output.
//!
//! Writes, under the directory:
//! - `files/input/<file>` and `files/output/<file>`;
//! - `manifest.tsv`: a first line `# set m11`, which names the set for the
//!   opener, then the columns `case`, `file`, `group`, `built`, `sheet`, `cell`,
//!   `edits` (`yes` when the opener makes the file's edits, else `none`);
//! - `edits.tsv`: `file`, `sheet`, `cell`, `kind` (`n`, `s`, `b`, `f`),
//!   `value`, in the order the opener makes them;
//! - `cases.tsv`: `case`, `item`, `file`, `sheet`, `cell`, `formula`,
//!   `rule`, `source`;
//! - `results-emend.txt`: `case`, `file`, `sheet`, `cell`, `phase` (`pre`
//!   for a recalculation input's value, `post` for the value after the
//!   call), `kind` (`n`, `s`, `b`, `e`, or `-` for a cell not written),
//!   `value`, `class` (`written`, or the reason a fed cell was not written:
//!   `refused:<key>`, `kept:<reason>`, `stale`, `unwritable`; `cached` for
//!   a cell the edits did not feed), `flag`;
//! - `checklist.txt`: one line to fill per thing only the eye sees;
//! - `carried.tsv`: each unit test's case ([`unit::ROWS`]) and whether it
//!   was carried, with its case id, or why not (ruling C 10).
//!
//! Texts in the four text files are ASCII: a backslash is written `\\` and
//! each UTF-16 unit outside printable ASCII `\uXXXX` ([`escape`]).
//!
//! It prints counts only. Every value in the set is fictional.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};
use std::path::Path;

use emend::cache::Cached;
use emend::package::{CALC_CHAIN, Package, Table};
use emend::{Area, CellRef, DateTime, Error, Value};
use emend_calc::recalc::{Class, Edit, Flag, To, recalculate};

pub mod items;
pub mod unit;

#[cfg(test)]
mod tests;

/// The cached text every case formula holds in an input (ruling C 2). No
/// result may equal it.
pub const SENTINEL: &str = "not computed";

/// The date the generator gives the call as today. Every case that reads
/// the date is written so that its answer does not depend on the day
/// (specs/0064 decision 2).
pub const TODAY: DateTime = DateTime {
    year: 2026,
    month: 12,
    day: 14,
    hour: 0,
    minute: 0,
    second: 0,
    millisecond: 0,
};

/// A value written into a cell.
#[derive(Clone, Debug, PartialEq)]
pub enum V {
    N(f64),
    S(String),
    B(bool),
}

/// A formula cell: a case.
#[derive(Clone, Debug)]
pub struct Formula {
    /// The case's id, its list item first (`F07a`, `R11b`).
    pub id: String,
    /// The list item.
    pub item: String,
    /// The text, without `=`.
    pub text: String,
    /// The rule it shows, in one sentence.
    pub rule: String,
    /// Where the case comes from: the list, or a unit test by name.
    pub source: String,
}

/// What a cell holds.
#[derive(Clone, Debug)]
pub enum Content {
    Value(V),
    Formula(Formula),
    /// A formula that is an input, not a case: a test grid's error cell
    /// carried into a probe (specs/0066 ruling G 7). It is written with
    /// the error it gives as its cached value, and is not fed.
    Input(String),
}

/// One worksheet.
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub name: String,
    /// Cells by A1 reference, in the order they are written.
    pub cells: Vec<(String, Content)>,
}

/// The groups of the set (the design note's file table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Function,
    Rule,
    /// A file Excel itself would not write (ruling A 3, B 2).
    Eye,
    /// A cycle case in a file of its own (ruling A 4): opened with alerts
    /// off (C 6).
    Cycle,
    /// A case whose question is a prompt, in a file of its own (ruling
    /// A 4): opened with alerts on (D 2).
    Prompt,
    /// A recalculation case (spec group 3).
    Recalc,
    /// A case in a probe workbook of its own (specs/0066 ruling G 7).
    Probe,
}

impl Group {
    pub fn key(self) -> &'static str {
        match self {
            Group::Function => "function",
            Group::Rule => "rule",
            Group::Eye => "eye",
            Group::Cycle => "cycle",
            Group::Prompt => "prompt",
            Group::Recalc => "recalc",
            Group::Probe => "probe",
        }
    }
}

/// Where a substitution applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Workbook,
    /// A worksheet, by its index in [`Book::sheets`].
    Sheet(usize),
    /// The first table part.
    Table1,
}

/// A recorded substitution of text in one part (ruling C 4): `from`, which
/// must occur exactly once, replaced by `to`. Applied after every call.
#[derive(Clone, Debug)]
pub struct Subst {
    pub part: Part,
    /// What it does, for the manifest's `built` column.
    pub what: &'static str,
    pub from: String,
    pub to: String,
}

/// A table: its sheet's index, its area, name and columns.
#[derive(Clone, Debug)]
pub struct TableDef {
    pub sheet: usize,
    pub area: String,
    pub name: String,
    pub columns: Vec<String>,
}

/// One workbook of the set.
#[derive(Clone, Debug)]
pub struct Book {
    pub file: String,
    pub group: Group,
    pub date1904: bool,
    pub sheets: Vec<Sheet>,
    /// Defined names: name, text, the sheet it is scoped to.
    pub names: Vec<(String, String, Option<String>)>,
    pub tables: Vec<TableDef>,
    pub merges: Vec<(usize, String)>,
    pub hidden_rows: Vec<(usize, u32)>,
    pub filter: Option<(usize, String)>,
    pub substs: Vec<Subst>,
    /// A calculation chain over these cells of the first sheet.
    pub chain: Vec<String>,
    /// A recalculation case's edits: sheet, cell, what it is set to. Empty
    /// for a workbook of functions or rules.
    pub edits: Vec<(String, String, To)>,
    /// Cells a recalculation's first pass cannot set to their own text (a
    /// shared formula's master and members): sheet and cell of an input
    /// cell set to its own value, so that they are fed.
    pub seed: Vec<(String, String, V)>,
    /// Whether the calls are given no date (TODAY() is then refused).
    pub no_today: bool,
    /// Whether a recalculation's input comes from a first pass (else the
    /// input is the book as built, its caches from [`Book::given`]).
    pub first_pass: bool,
    /// Formula cells whose input cache is this value, not the sentinel:
    /// sheet index, cell, value.
    pub given: Vec<(usize, String, V)>,
    /// Formula cells written with no cached value after the first pass
    /// (sheet index, cell).
    pub uncache: Vec<(usize, String)>,
    /// Formula cells the first pass does not set to their own text (a
    /// shared formula's master and members, which emend does not edit).
    pub no_self: Vec<(String, String)>,
    /// Cells that are listed but hold no formula in the input (an edit sets
    /// one): sheet, cell, id, rule.
    pub extra: Vec<(String, String, String, String)>,
}

impl Book {
    pub fn new(file: &str, group: Group) -> Book {
        Book {
            file: file.into(),
            group,
            date1904: false,
            sheets: Vec::new(),
            names: Vec::new(),
            tables: Vec::new(),
            merges: Vec::new(),
            hidden_rows: Vec::new(),
            filter: None,
            substs: Vec::new(),
            chain: Vec::new(),
            edits: Vec::new(),
            seed: Vec::new(),
            no_today: false,
            first_pass: true,
            given: Vec::new(),
            uncache: Vec::new(),
            no_self: Vec::new(),
            extra: Vec::new(),
        }
    }

    /// The manifest's `built`: `calls`, or the substitutions' names joined
    /// by `+`.
    pub fn built(&self) -> String {
        let mut what: Vec<&str> = Vec::new();
        if self.date1904 {
            what.push("workbook:date1904");
        }
        for s in &self.substs {
            what.push(s.what);
        }
        if !self.chain.is_empty() {
            what.push("calcChain:added");
        }
        if what.is_empty() {
            "calls".into()
        } else {
            what.join("+")
        }
    }

    /// Every listed cell: sheet name, cell, id, item, text, rule, source.
    pub fn listed(&self) -> Vec<(String, String, Formula)> {
        let mut out = Vec::new();
        for sheet in &self.sheets {
            for (at, c) in &sheet.cells {
                if let Content::Formula(f) = c {
                    out.push((sheet.name.clone(), at.clone(), f.clone()));
                }
            }
        }
        for (sheet, at, id, rule) in &self.extra {
            let item = item_of(id);
            out.push((
                sheet.clone(),
                at.clone(),
                Formula {
                    id: id.clone(),
                    item,
                    text: String::new(),
                    rule: rule.clone(),
                    source: "list".into(),
                },
            ));
        }
        out
    }
}

/// The list item of a case id: its letters and digits before the case's
/// own letter or suffix (`R79c` gives `R79`, `F07t12` gives `F07`).
pub fn item_of(id: &str) -> String {
    let mut out = String::new();
    let mut chars = id.chars();
    if let Some(c) = chars.next() {
        out.push(c);
    }
    for c in chars {
        if c.is_ascii_digit() {
            out.push(c);
        } else {
            break;
        }
    }
    out
}

fn cell(text: &str) -> Result<CellRef, Error> {
    CellRef::parse(text.as_bytes()).ok_or(Error::Package("a fixed cell reference does not parse"))
}

fn area(text: &str) -> Result<Area, Error> {
    Area::parse(text.as_bytes()).ok_or(Error::Package("a fixed area does not parse"))
}

fn open(bytes: &[u8]) -> Result<Package<Cursor<Vec<u8>>>, Error> {
    Package::open(Cursor::new(bytes.to_vec()))
}

fn write(package: Package<Cursor<Vec<u8>>>) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    package.write_to(&mut out)?;
    Ok(out)
}

/// The bytes of the entry `name` of a package.
fn entry(bytes: &[u8], name: &[u8]) -> Result<Vec<u8>, Error> {
    let mut package = open(bytes)?;
    let index = package.part(name).ok_or(Error::Package("no such part"))?;
    let mut out = Vec::new();
    package
        .read_part(index)?
        .read_to_end(&mut out)
        .map_err(|_| Error::Package("a part cannot be read"))?;
    Ok(out)
}

/// The worksheet part of each sheet, by index, after the first stage.
const SHEET1: &[u8] = b"xl/worksheets/sheet1.xml";
const WORKBOOK: &[u8] = b"xl/workbook.xml";
const TABLE1: &[u8] = b"xl/tables/table1.xml";
const CHAIN: &[u8] = b"xl/calcChain.xml";

fn value(v: &V) -> Value {
    match v {
        V::N(n) => Value::Number(*n),
        V::S(s) => Value::Text(s.clone()),
        V::B(b) => Value::Boolean(*b),
    }
}

/// Builds a book's input before any recalculation: every formula with the
/// sentinel (ruling C 2).
pub fn build(book: &Book) -> Result<Vec<u8>, Error> {
    // Stage 1: emend's calls.
    let mut first = Vec::new();
    Package::new()?.write_to(&mut first)?;
    let mut p = open(&first)?;
    let mut parts: Vec<Vec<u8>> = Vec::new();
    for (i, sheet) in book.sheets.iter().enumerate() {
        if i == 0 {
            if sheet.name != "Sheet1" {
                p.rename_sheet("Sheet1", &sheet.name)?;
            }
            parts.push(SHEET1.to_vec());
        } else {
            parts.push(p.add_sheet(&sheet.name)?);
        }
    }
    for (i, sheet) in book.sheets.iter().enumerate() {
        for (at, c) in &sheet.cells {
            match c {
                Content::Value(v) => p.set_cell(&parts[i], cell(at)?, value(v)),
                Content::Formula(f) => {
                    let cached = match book.given.iter().find(|(k, c, _)| *k == i && c == at) {
                        Some((_, _, V::N(n))) => Cached::Number(*n),
                        Some((_, _, V::S(t))) => Cached::Text(t.clone()),
                        Some((_, _, V::B(b))) => Cached::Boolean(*b),
                        None => Cached::Text(SENTINEL.into()),
                    };
                    p.set_formula_with_value(&parts[i], cell(at)?, f.text.clone(), cached)
                }
                Content::Input(text) => {
                    p.set_formula_with_value(&parts[i], cell(at)?, text.clone(), input_cache(text)?)
                }
            }
        }
    }
    for (name, text, scope) in &book.names {
        p.add_defined_name(name, text, scope.as_deref())?;
    }
    for (i, a) in &book.merges {
        p.merge_cells(&parts[*i], area(a)?)?;
    }
    for (i, row) in &book.hidden_rows {
        p.set_row_hidden(&parts[*i], *row, true)?;
    }
    if let Some((i, a)) = &book.filter {
        p.set_auto_filter(&parts[*i], Some(area(a)?))?;
    }
    let second = write(p)?;

    // Stage 2: the workbook part (the flag a name's addition sets is taken
    // off, as the recalculation tests' fixture does; the 1904 system), the
    // tables and the chain.
    let mut p = open(&second)?;
    let wb = String::from_utf8(entry(&second, WORKBOOK)?)
        .map_err(|_| Error::Package("the workbook part is not UTF-8"))?;
    let mut new_wb = wb
        .replace(" fullCalcOnLoad=\"1\"", "")
        .replace("<calcPr/>", "");
    if book.date1904 {
        new_wb = once(&new_wb, "<workbookPr", "<workbookPr date1904=\"1\"")?;
    }
    for s in book.substs.iter().filter(|s| s.part == Part::Workbook) {
        new_wb = once(&new_wb, &s.from, &s.to)?;
    }
    if new_wb != wb {
        p.replace_part(
            WORKBOOK,
            emend::replacement_from_reader(Cursor::new(new_wb)),
        );
    }
    for t in &book.tables {
        let columns: Vec<&str> = t.columns.iter().map(String::as_str).collect();
        p.add_table(
            &parts[t.sheet],
            area(&t.area)?,
            Table {
                name: &t.name,
                columns: &columns,
                style: None,
            },
        )?;
    }
    if !book.chain.is_empty() {
        let mut xml = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
             <calcChain xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">",
        );
        for (k, c) in book.chain.iter().enumerate() {
            if k == 0 {
                xml.push_str(&format!("<c r=\"{c}\" i=\"1\"/>"));
            } else {
                xml.push_str(&format!("<c r=\"{c}\"/>"));
            }
        }
        xml.push_str("</calcChain>");
        p.add_part(CHAIN, emend::replacement_from_reader(Cursor::new(xml)));
        p.add_relationship(WORKBOOK, CALC_CHAIN[0], b"calcChain.xml", false)?;
        p.add_override(
            b"/xl/calcChain.xml",
            b"application/vnd.openxmlformats-officedocument.spreadsheetml.calcChain+xml",
        );
    }
    let third = write(p)?;

    // Stage 3: the sheets' and the table's substitutions.
    let later: Vec<&Subst> = book
        .substs
        .iter()
        .filter(|s| s.part != Part::Workbook)
        .collect();
    if later.is_empty() {
        return Ok(third);
    }
    let mut changed: BTreeMap<Vec<u8>, String> = BTreeMap::new();
    for s in later {
        let name = match s.part {
            Part::Sheet(i) => parts[i].clone(),
            Part::Table1 => TABLE1.to_vec(),
            Part::Workbook => unreachable!(),
        };
        let text = match changed.remove(&name) {
            Some(t) => t,
            None => String::from_utf8(entry(&third, &name)?)
                .map_err(|_| Error::Package("a part is not UTF-8"))?,
        };
        changed.insert(name, once(&text, &s.from, &s.to)?);
    }
    let mut p = open(&third)?;
    for (name, text) in changed {
        p.replace_part(&name, emend::replacement_from_reader(Cursor::new(text)));
    }
    write(p)
}

/// The cached value of an input formula: the error it gives with no cell
/// read.
pub fn input_cache(text: &str) -> Result<Cached, Error> {
    let parsed = emend_calc::parser::parse(text)
        .map_err(|_| Error::Package("an input formula does not parse"))?;
    match emend_calc::eval::evaluate(&parsed, &mut NoCells) {
        Ok(emend_calc::value::Value::Error(e)) => Ok(Cached::Error(e.to_string())),
        _ => Err(Error::Package("an input formula gives no error")),
    }
}

/// No cells: an input formula reads none.
struct NoCells;

impl emend_calc::eval::Cells for NoCells {
    fn value(&mut self, _: &emend_calc::eval::Cell) -> Option<emend_calc::value::Value> {
        None
    }
}

/// `from`, which must occur exactly once in `text`, replaced by `to`.
fn once(text: &str, from: &str, to: &str) -> Result<String, Error> {
    if text.matches(from).count() != 1 {
        return Err(Error::Package(
            "a substitution's text does not occur exactly once",
        ));
    }
    Ok(text.replacen(from, to, 1))
}

/// One listed cell's outcome in one phase.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// `n`, `s`, `b`, `e`, or `-`.
    pub kind: &'static str,
    pub value: String,
    pub class: String,
}

fn of_cached(c: &Cached) -> (&'static str, String) {
    match c {
        Cached::Number(n) => ("n", number(*n)),
        Cached::Text(t) => ("s", t.clone()),
        Cached::Boolean(b) => ("b", if *b { "TRUE" } else { "FALSE" }.into()),
        Cached::Error(e) => ("e", e.clone()),
    }
}

/// A number as Rust's shortest text that reads back as the same double.
pub fn number(n: f64) -> String {
    format!("{n:?}")
}

fn class_key(c: &Class) -> String {
    match c {
        Class::Refused(r) => format!("refused:{}", r.key()),
        Class::Kept(why) => format!("kept:{why}"),
        Class::Stale => "stale".into(),
        Class::Unwritable => "unwritable".into(),
    }
}

/// One run of the public call: each listed cell's outcome, the flag, and
/// the output.
struct Run {
    outcomes: BTreeMap<(String, String), Outcome>,
    flag: String,
    output: Vec<u8>,
}

fn call(input: &[u8], edits: &[Edit], today: Option<DateTime>) -> Result<Run, Error> {
    let mut p = open(input)?;
    let report = recalculate(&mut p, edits, today)
        .map_err(|_| Error::Package("the recalculation refused the edits"))?;
    let mut outcomes = BTreeMap::new();
    for (at, w) in &report.written {
        let (kind, value) = of_cached(w);
        outcomes.insert(
            (at.sheet.to_lowercase(), at.cell.a1()),
            Outcome {
                kind,
                value,
                class: "written".into(),
            },
        );
    }
    for (at, c) in &report.kept {
        outcomes.insert(
            (at.sheet.to_lowercase(), at.cell.a1()),
            Outcome {
                kind: "-",
                value: String::new(),
                class: class_key(c),
            },
        );
    }
    let flag = match report.flag {
        Flag::Untouched => "untouched".into(),
        Flag::Set { not_computed } => format!("set:{not_computed}"),
    };
    Ok(Run {
        outcomes,
        flag,
        output: write(p)?,
    })
}

/// Each formula cell set to its own text, and the seed cells to their own
/// values.
fn self_edits(book: &Book) -> Result<Vec<Edit>, Error> {
    let seeded: BTreeSet<(String, String)> = book
        .seed
        .iter()
        .map(|(s, c, _)| (s.clone(), c.clone()))
        .collect();
    let mut edits = Vec::new();
    for sheet in &book.sheets {
        for (at, c) in &sheet.cells {
            if let Content::Formula(f) = c {
                if seeded.contains(&(sheet.name.clone(), at.clone()))
                    || book.no_self.contains(&(sheet.name.clone(), at.clone()))
                {
                    continue;
                }
                edits.push(Edit {
                    sheet: sheet.name.clone(),
                    cell: cell(at)?,
                    to: To::Formula(f.text.clone()),
                });
            }
        }
    }
    for (sheet, at, v) in &book.seed {
        edits.push(Edit {
            sheet: sheet.clone(),
            cell: cell(at)?,
            to: match v {
                V::N(n) => To::Number(*n),
                V::S(s) => To::Text(s.clone()),
                V::B(b) => To::Boolean(*b),
            },
        });
    }
    Ok(edits)
}

/// A generated workbook: its input, its output and each listed cell's
/// outcomes.
pub struct Made {
    pub input: Vec<u8>,
    pub output: Vec<u8>,
    /// (sheet, cell) to (pre, post).
    pub outcomes: BTreeMap<(String, String), (Option<Outcome>, Outcome)>,
    pub flag: String,
}

/// Makes one book: input, output and outcomes.
pub fn make(book: &Book) -> Result<Made, Error> {
    let built = build(book)?;
    let today = if book.no_today { None } else { Some(TODAY) };
    let listed = book.listed();
    if book.edits.is_empty() {
        let run = call(&built, &self_edits(book)?, today)?;
        let mut outcomes = BTreeMap::new();
        for (sheet, at, _) in &listed {
            let key = (sheet.to_lowercase(), at.clone());
            let o = run
                .outcomes
                .get(&key)
                .cloned()
                .ok_or(Error::Package("a listed cell was not fed"))?;
            outcomes.insert((sheet.clone(), at.clone()), (None, o));
        }
        return Ok(Made {
            input: built,
            output: run.output,
            outcomes,
            flag: run.flag,
        });
    }
    // A recalculation: the first pass makes the input, or the caches are
    // given.
    let mut pre_of: BTreeMap<(String, String), Outcome> = BTreeMap::new();
    let mut input = if book.first_pass {
        let first = call(&built, &self_edits(book)?, today)?;
        pre_of = first.outcomes;
        first.output
    } else {
        for (i, at, v) in &book.given {
            let (kind, value) = match v {
                V::N(n) => ("n", number(*n)),
                V::S(t) => ("s", t.clone()),
                V::B(b) => ("b", if *b { "TRUE" } else { "FALSE" }.into()),
            };
            pre_of.insert(
                (book.sheets[*i].name.to_lowercase(), at.clone()),
                Outcome {
                    kind,
                    value,
                    class: "given".into(),
                },
            );
        }
        built
    };
    if !book.uncache.is_empty() {
        let mut p = open(&input)?;
        for (i, at) in &book.uncache {
            let text = book.sheets[*i]
                .cells
                .iter()
                .find_map(|(a, c)| match c {
                    Content::Formula(f) if a == at => Some(f.text.clone()),
                    _ => None,
                })
                .ok_or(Error::Package("an uncached cell holds no formula"))?;
            let part = if *i == 0 {
                SHEET1.to_vec()
            } else {
                return Err(Error::Package("uncache is on the first sheet alone"));
            };
            p.set_cell(&part, cell(at)?, Value::Formula(text));
            pre_of.insert(
                (book.sheets[*i].name.to_lowercase(), at.clone()),
                Outcome {
                    kind: "-",
                    value: String::new(),
                    class: "uncached".into(),
                },
            );
        }
        input = write(p)?;
    }
    let edits: Vec<Edit> = book
        .edits
        .iter()
        .map(|(s, c, to)| {
            Ok(Edit {
                sheet: s.clone(),
                cell: cell(c)?,
                to: to.clone(),
            })
        })
        .collect::<Result<_, Error>>()?;
    let second = call(&input, &edits, today)?;
    let mut outcomes = BTreeMap::new();
    for (sheet, at, _) in &listed {
        let key = (sheet.to_lowercase(), at.clone());
        let pre = pre_of.get(&key).cloned();
        let edited = book
            .edits
            .iter()
            .rev()
            .find(|(s, c, _)| s.to_lowercase() == key.0 && *c == key.1);
        let post = match (second.outcomes.get(&key), edited) {
            (Some(o), _) => o.clone(),
            // An edit set the cell to a value.
            (None, Some((_, _, to))) => {
                let (kind, value) = match to {
                    To::Number(n) => ("n", number(*n)),
                    To::Text(t) => ("s", t.clone()),
                    To::Boolean(b) => ("b", if *b { "TRUE" } else { "FALSE" }.into()),
                    To::Formula(_) => return Err(Error::Package("an edited formula was not fed")),
                };
                Outcome {
                    kind,
                    value,
                    class: "edited".into(),
                }
            }
            (None, None) => match &pre {
                // Not fed by the edits: the cell keeps the input's value.
                Some(o) if o.kind != "-" => Outcome {
                    kind: o.kind,
                    value: o.value.clone(),
                    class: "cached".into(),
                },
                Some(o) => o.clone(),
                None => Outcome {
                    kind: "-",
                    value: String::new(),
                    class: "cached".into(),
                },
            },
        };
        outcomes.insert((sheet.clone(), at.clone()), (pre, post));
    }
    Ok(Made {
        input,
        output: second.output,
        outcomes,
        flag: second.flag,
    })
}

/// A text in ASCII: `\\` for a backslash, `\uXXXX` for each UTF-16 unit
/// outside printable ASCII (a tab, a line feed and a carriage return
/// included).
pub fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c == '\\' {
            out.push_str("\\\\");
        } else if (' '..='~').contains(&c) {
            out.push(c);
        } else {
            let mut units = [0u16; 2];
            for u in c.encode_utf16(&mut units) {
                out.push_str(&format!("\\u{u:04X}"));
            }
        }
    }
    out
}

fn to_kind(to: &To) -> (&'static str, String) {
    let (kind, value) = match to {
        To::Number(n) => ("n", number(*n)),
        To::Text(t) => ("s", escape(t)),
        To::Boolean(b) => ("b", if *b { "TRUE" } else { "FALSE" }.into()),
        To::Formula(f) => ("f", escape(&format!("={f}"))),
    };
    // A quote has a meaning to the reader of the tables on the Excel
    // machine: in the edits file it is written by its escape (D 4).
    (kind, value.replace('"', "\\u0022"))
}

/// The text files of the set, from the books and what was made of them.
pub struct Texts {
    pub manifest: String,
    pub edits: String,
    pub cases: String,
    pub results: String,
    pub checklist: String,
}

pub fn texts(books: &[Book], made: &[Made]) -> Result<Texts, Error> {
    let mut manifest = String::from("# set m11\ncase\tfile\tgroup\tbuilt\tsheet\tcell\tedits\n");
    let mut edits = String::from("file\tsheet\tcell\tkind\tvalue\n");
    let mut cases = String::from("case\titem\tfile\tsheet\tcell\tformula\trule\tsource\n");
    let mut results = String::from("case\tfile\tsheet\tcell\tphase\tkind\tvalue\tclass\tflag\n");
    let mut checklist = String::new();
    let mut ids = BTreeSet::new();
    for (book, m) in books.iter().zip(made) {
        let with_edits = if book.edits.is_empty() { "none" } else { "yes" };
        let built = book.built();
        for (sheet, at, f) in book.listed() {
            if !ids.insert(f.id.clone()) {
                eprintln!("used twice: {} ({})", f.id, book.file);
                return Err(Error::Package("a case id is used twice"));
            }
            manifest.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                f.id,
                book.file,
                book.group.key(),
                built,
                escape(&sheet),
                at,
                with_edits
            ));
            let shown = if f.text.is_empty() {
                String::new()
            } else {
                format!("={}", f.text)
            };
            cases.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                f.id,
                f.item,
                book.file,
                escape(&sheet),
                at,
                escape(&shown),
                escape(&f.rule),
                escape(&f.source)
            ));
            let (pre, post) = &m.outcomes[&(sheet.clone(), at.clone())];
            for (phase, o) in pre.iter().map(|o| ("pre", o)).chain([("post", post)]) {
                if o.kind == "s" && o.value == SENTINEL {
                    return Err(Error::Package("a result equals the sentinel"));
                }
                results.push_str(&format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                    f.id,
                    book.file,
                    escape(&sheet),
                    at,
                    phase,
                    o.kind,
                    escape(&o.value),
                    o.class,
                    m.flag
                ));
            }
        }
        for (sheet, at, to) in &book.edits {
            let (kind, value) = to_kind(to);
            edits.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\n",
                book.file,
                escape(sheet),
                at,
                kind,
                value
            ));
        }
        match book.group {
            Group::Eye => checklist.push_str(&format!(
                "{}: read mode and excel mode: did Excel open it, with a repair prompt or a message (quote it), and what did it show in the listed cells? ____\n",
                book.file
            )),
            Group::Cycle => checklist.push_str(&format!(
                "{}: alerts off: did a circular reference warning still show, in which mode, and what did it say? ____\n",
                book.file
            )),
            Group::Prompt => checklist.push_str(&format!(
                "{}: alerts on: did Excel show a repair prompt or a message on open or after the edit, in which mode, and what did it say? ____\n",
                book.file
            )),
            _ => {}
        }
    }
    checklist.push_str(
        "machine: machine-read11.txt and machine-excel11.txt were written and each says Iteration False ____\n\
         every file: any repair prompt on a file outside the eye, cycle and prompt groups (name the file and the mode) ____\n\
         read11: did any output calculate on open although calculation was manual (name it) ____\n",
    );
    Ok(Texts {
        manifest,
        edits,
        cases,
        results,
        checklist,
    })
}

/// The unit tests' cases and what became of each (ruling C 10).
pub fn carried() -> String {
    let (_, in1900) = items::unit_sheets(false);
    let (_, in1904) = items::unit_sheets(true);
    let mut out = String::from("function\tfixture\tfile\ttest\tformula\toutcome\n");
    for (k, u) in unit::ROWS.iter().enumerate() {
        let outcome = if in1900[k].is_empty() {
            &in1904[k]
        } else {
            &in1900[k]
        };
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            u.function,
            u.fixture,
            u.file,
            u.test,
            escape(&format!("={}", u.formula)),
            outcome
        ));
    }
    out
}

/// Generates the whole set under `out`.
pub fn run(out: &Path) -> Result<String, String> {
    if out.exists() {
        return Err("the out directory already exists".into());
    }
    let books = items::books();
    let mut made = Vec::new();
    for b in &books {
        made.push(make(b).map_err(|e| format!("{}: {e}", b.file))?);
    }
    let t = texts(&books, &made).map_err(|e| e.to_string())?;
    let io = |e: std::io::Error| format!("a file cannot be written: {e}");
    for sub in ["files/input", "files/output"] {
        std::fs::create_dir_all(out.join(sub)).map_err(io)?;
    }
    for (b, m) in books.iter().zip(&made) {
        std::fs::write(out.join("files/input").join(&b.file), &m.input).map_err(io)?;
        std::fs::write(out.join("files/output").join(&b.file), &m.output).map_err(io)?;
    }
    for (name, text) in [
        ("manifest.tsv", &t.manifest),
        ("edits.tsv", &t.edits),
        ("cases.tsv", &t.cases),
        ("results-emend.txt", &t.results),
        ("checklist.txt", &t.checklist),
        ("carried.tsv", &carried()),
    ] {
        std::fs::write(out.join(name), text).map_err(io)?;
    }
    let cases = t.manifest.lines().count() - 2;
    let mut by_group: BTreeMap<&str, usize> = BTreeMap::new();
    for b in &books {
        *by_group.entry(b.group.key()).or_default() += 1;
    }
    let groups: Vec<String> = by_group.iter().map(|(k, v)| format!("{k} {v}")).collect();
    let mut cases_by: BTreeMap<&str, usize> = BTreeMap::new();
    for b in &books {
        *cases_by.entry(b.group.key()).or_default() += b.listed().len();
    }
    let case_groups: Vec<String> = cases_by.iter().map(|(k, v)| format!("{k} {v}")).collect();
    let mut out = format!(
        "m11 set: {} workbooks ({}), {} cases ({}), {} edits\n",
        books.len(),
        groups.join(", "),
        cases,
        case_groups.join(", "),
        t.edits.lines().count() - 1
    );
    // The probes of specs/0066 ruling G 7, each count printed.
    let mut split = 0;
    for (file, sheet) in items::probed_sheets() {
        let n = sheet
            .cells
            .iter()
            .filter(|(_, c)| matches!(c, Content::Formula(_)))
            .count();
        split += n;
        out.push_str(&format!("probe split: {file} | {} | {n}\n", sheet.name));
    }
    out.push_str(&format!("probe split: total {split}\n"));
    let new: Vec<Book> = items::round_two();
    let mut fresh = 0;
    for b in &new {
        fresh += b.listed().len();
        out.push_str(&format!("new probe: {} | {}\n", b.file, b.listed().len()));
    }
    out.push_str(&format!(
        "new probe: total {fresh} in {} workbooks\n",
        new.len()
    ));
    let carried: Vec<usize> = books
        .iter()
        .map(|b| {
            b.sheets
                .iter()
                .flat_map(|s| &s.cells)
                .filter(|(_, c)| matches!(c, Content::Input(_)))
                .count()
        })
        .filter(|&n| n > 0)
        .collect();
    out.push_str(&format!(
        "input formulas carried: {} in {} probes\n",
        carried.iter().sum::<usize>(),
        carried.len()
    ));
    out.push_str(&format!(
        "cases: {cases} = {} of the earlier set + {fresh} new",
        cases - fresh
    ));
    Ok(out)
}
