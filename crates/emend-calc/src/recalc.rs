//! Recalculation after an edit (`specs/0065-calc-recalculation.md`,
//! "Recalculation after an edit (P4)", planning's rulings M 4 to M 9 and
//! N 2): the one public call, [`recalculate`].
//!
//! The caller opens a workbook with emend, gives the cells it edits (each
//! set to a value or to a new formula, [`Edit`]) and its date or none, and
//! writes the package afterwards. [`recalculate`] reads the workbook,
//! records the edits, finds what they feed, evaluates those formulas in
//! the graph's order ([`crate::graph::run`]), records each computed value
//! beside its formula (emend's feature `cache`), and reports what it wrote
//! and what it kept ([`Report`]).
//!
//! # What an edit feeds (ruling M 5)
//!
//! The formula cells that read an edited cell, by the graph's edges
//! ([`crate::graph`]), at any distance; an edited formula itself. Since no
//! edge shows what they read, these are fed by every edit, with what they
//! feed:
//!
//! - a formula that calls `OFFSET`, `TODAY`, `NOW` (`specs/0069` ruling
//!   D 1) or `INDIRECT` (its "Lookup (P3)"), or that holds the range
//!   operator between two operands not both written references;
//! - a kept formula whose text does not parse;
//! - a kept formula calling a function that reads outside its arguments or
//!   is volatile in Excel: `RAND`, `RANDBETWEEN`, `RANDARRAY`, `CELL`,
//!   `INFO`.
//!
//! These tests read the formula's text and the text of every name it
//! reads, at any depth, each name once (ruling O 3): a formula is also fed
//! by every edit when a name it reads holds a text that does not parse or
//! calls one of the functions above, or when the walk enters a name at a
//! depth past [`names::MAX_DEPTH`] or enters more than
//! [`names::MAX_READS`] distinct names. The walk enters each name once and
//! counts distinct names along it; it does not count, as the evaluator
//! does, the texts entered with repetition (ruling Q 2). A formula the
//! evaluator refuses for its own bounds is kept when it is fed.
//!
//! An array formula or a data table whose range cannot be read (no `ref`,
//! one that does not read as a range, or one that would take the cells
//! filled in the workbook past 1048576 in all) is fed by every edit, and
//! then every formula of its sheet is stale (rulings O 4 and P 3). An array
//! formula or a data table with no text (as Excel writes a data table) is
//! fed by every edit and reported by its kind (ruling Q 1).
//!
//! A kept formula that parses gives the edges of its text, so the graph
//! tells whether an edit reaches it. Each cell an array formula or a data
//! table fills, its own but, is a node with no formula, so the formulas
//! that read it have edges to it: when the edits reach the formula that
//! fills it, those formulas are fed and stale (ruling O 4). A cell not fed
//! is never evaluated and never written (ruling M 7).
//!
//! # Evaluation (choices 2 to 4, ruling J 2)
//!
//! A formula fed is evaluated from the values of the cells it reads: an
//! edited cell's new value, a formula's computed value, any other cell's
//! value as the workbook caches it (a formula not fed, and a cell filled by
//! a formula not fed, among them, whether or not the run has reached it;
//! rulings O 5 and P 3). A computed value the format cannot carry (a text
//! holding a character XML cannot carry, a number not finite) is not
//! written: the cell is kept as [`Class::Unwritable`] and what reads it is
//! stale (ruling Q 5). A cell
//! the graph marks as on a cycle is evaluated by what it reads; those left
//! are refused as a cycle. A kept formula the edit reaches (an array
//! formula, a data table, a function outside the set, another workbook, a
//! text the parser refuses) is stale, and so is everything it feeds. A
//! cell that reads a cell refused, left on a cycle, kept or stale, or a
//! cell filled by an array formula or a data table the edits reach, by an
//! edge or not, is stale; so is a cell with an edge to one of an earlier
//! component, even
//! when an evaluation would not read it. `TODAY` takes the caller's date;
//! with none it is refused. A formula cell that `OFFSET` or `INDIRECT`
//! reaches in another component before it is computed is refused
//! (`order`), so a cycle of two cells through one of them refuses one
//! cell and leaves the other stale; a cell that reads itself that way
//! waits on itself, is left and is refused as a cycle.
//!
//! # What is written (rulings M 6, M 8, M 9 and N 2)
//!
//! - Each formula fed and computed gets its value beside its formula
//!   (`Package::set_cached_value`), its formula element byte for byte, also
//!   when the value equals the cached one ([`Report::unchanged`]). An empty
//!   result is written as the number 0, as Excel shows it. A number is
//!   written as emend writes one: the shortest text that reads back as the
//!   same double.
//! - An edit to a value is recorded with `Package::replace_formula`, an
//!   edit to a formula computed with `Package::set_formula_with_value`: a
//!   formula they write or remove drops the calculation chain and the
//!   formula rule does not set `fullCalcOnLoad`. An edited formula that is
//!   not computed is recorded with `Package::set_cell`, whose formula rule
//!   sets the flag, which this call sets anyway.
//! - A cell refused, left on a cycle, kept or stale is not written, is
//!   reported, and sets `fullCalcOnLoad` (decision 1 A,
//!   `Package::recalculate_on_open`). When every cell fed is computed the
//!   flag is left as it was, and with no formula edit among the edits the
//!   workbook part, its relationships and the content types are not
//!   touched.
//!
//! # Bounds (ruling M 7)
//!
//! Nothing recurses. When the graph's build gives up
//! ([`crate::graph::TooManyEdges`]) the call returns an error and records
//! nothing.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;
use std::io::{Read, Seek};

use emend::DateTime;
use emend::cache::Cached as Written;
use emend::cells::{CellRef, FormulaKind, Value as EditValue};
use emend::package::Package;

use crate::eval::functions;
use crate::eval::{
    self, Cell, Cells, Class as Refused, Epoch, RowState, Sheet, names, own_text, sheet_of,
};
use crate::graph::{self, Node};
use crate::parser::{self, Binary, Expr, Formula};
use crate::value::Value;

mod book;

use book::{Book, Caller};

/// What an edited cell is set to.
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// A number.
    Number(f64),
    /// A text.
    Text(String),
    /// A boolean.
    Boolean(bool),
    /// A new normal formula, its text without a leading `=`.
    Formula(String),
}

/// One edit: a cell of a worksheet, by the sheet's name, set to a value or
/// a formula. The last edit given for a cell wins.
#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    /// The worksheet's name, case ignored.
    pub sheet: String,
    /// The cell.
    pub cell: CellRef,
    /// What it is set to.
    pub to: To,
}

/// Why a formula fed was not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// The evaluator refused it, for this class; [`Refused::Cycle`] for a
    /// cell left on a cycle.
    Refused(Refused),
    /// A formula the crate does not evaluate, for this reason (`array`,
    /// `data_table`, `other_function`, `other_workbook`, `unparsed`,
    /// `empty_text`, `member_without_master`, `member_out_of_grid`): it is
    /// stale.
    Kept(&'static str),
    /// It reads, or has an edge to, a cell refused, left on a cycle, kept,
    /// stale or not written.
    Stale,
    /// Its computed value is one the format cannot carry, which emend's
    /// `Cached::check` refuses (a text holding a character XML cannot
    /// carry, a number not finite): it is not written, and its readers are
    /// stale (ruling Q 5).
    Unwritable,
}

/// A cell, by its sheet's name as the workbook writes it.
#[derive(Clone, Debug, PartialEq)]
pub struct At {
    /// The worksheet's name.
    pub sheet: String,
    /// The cell.
    pub cell: CellRef,
}

/// Whether `fullCalcOnLoad` was set, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    /// Not set by this call: every formula fed was computed.
    Untouched,
    /// Set, since this many formulas fed were not computed.
    Set {
        /// The formulas fed and not written.
        not_computed: usize,
    },
}

/// What [`recalculate`] did.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// The formula cells fed, the edited formulas among them.
    pub fed: usize,
    /// Each formula cell written, with its value.
    pub written: Vec<(At, Written)>,
    /// How many of `written` hold the value their cell already cached.
    pub unchanged: usize,
    /// Each formula cell fed and not written, with why.
    pub kept: Vec<(At, Class)>,
    /// The flag.
    pub flag: Flag,
}

/// Why [`recalculate`] recorded nothing.
#[derive(Debug)]
pub enum Error {
    /// emend refused to read the workbook.
    Read(emend::Error),
    /// An edit names no worksheet of the workbook.
    NoSuchSheet(String),
    /// An edit names a cell of a shared, array or data table formula, which
    /// emend does not edit.
    InFormulaGroup(At),
    /// The graph's build gave up ([`graph::MAX_EDGES`]).
    TooManyEdges,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Read(e) => write!(f, "the workbook could not be read: {e}"),
            Error::NoSuchSheet(name) => write!(f, "no worksheet is named {name:?}"),
            Error::InFormulaGroup(at) => write!(
                f,
                "{}!{} is a cell of a shared, array or data table formula",
                at.sheet,
                at.cell.a1()
            ),
            Error::TooManyEdges => write!(f, "the workbook's graph has too many edges"),
        }
    }
}

impl std::error::Error for Error {}

impl From<emend::Error> for Error {
    fn from(e: emend::Error) -> Self {
        Error::Read(e)
    }
}

/// The functions whose call in a kept formula makes it fed by every edit
/// (ruling M 5).
const READS_OUTSIDE: [&str; 5] = ["RAND", "RANDBETWEEN", "RANDARRAY", "CELL", "INFO"];

/// The functions whose call in any formula makes it fed by every edit
/// (ruling M 5).
const RECALCULATED: [&str; 4] = ["OFFSET", "TODAY", "NOW", "INDIRECT"];

/// Reads `package`, records `edits` and the values of the formulas they
/// feed, and reports what it wrote and kept. `today` is the caller's date
/// and time: `NOW` takes it whole, to the millisecond, and `TODAY` its date
/// alone (`specs/0069` ruling D 1); with none a formula fed that calls
/// either is refused.
///
/// The edits and the values are recorded, not written: the caller writes
/// the package with `Package::write_to`, which is where emend refuses an
/// edit it cannot make (a cell inside an array formula's area, a text a
/// cell cannot hold).
///
/// # Errors
///
/// [`Error`]: nothing is recorded.
pub fn recalculate<R: Read + Seek>(
    package: &mut Package<R>,
    edits: &[Edit],
    today: Option<DateTime>,
) -> Result<Report, Error> {
    recalculate_capped(package, edits, today, book::MAX_FILLED)
}

/// [`recalculate`] with the bound on the cells filled by array formulas
/// and data tables given, for the tests at each side of it (ruling P 3).
pub(crate) fn recalculate_capped<R: Read + Seek>(
    package: &mut Package<R>,
    edits: &[Edit],
    today: Option<DateTime>,
    filled_cap: u64,
) -> Result<Report, Error> {
    let mut book = Book::read(package, filled_cap)?;
    // `NOW` is the date and time whole, to the millisecond; `TODAY` is
    // its date alone (`specs/0069` ruling D 1).
    let now = today
        .and_then(|d| d.serial(book.epoch))
        .map(|s| (s * 86_400_000.0).round() / 86_400_000.0);
    let today = now.map(f64::floor);

    // The edits, the last for a cell winning, applied to the book.
    let mut last: HashMap<(usize, u32, u32), &Edit> = HashMap::new();
    let mut order: Vec<(usize, u32, u32)> = Vec::new();
    for edit in edits {
        let sheet = *book
            .by_name
            .get(&edit.sheet.to_lowercase())
            .ok_or_else(|| Error::NoSuchSheet(edit.sheet.clone()))?;
        let key = (sheet, edit.cell.row, edit.cell.col);
        if last.insert(key, edit).is_none() {
            order.push(key);
        }
    }
    let mut slot: HashMap<(usize, u32, u32), usize> = book
        .formulas
        .iter()
        .enumerate()
        .map(|(i, f)| ((f.sheet, f.at.0, f.at.1), i))
        .collect();
    let mut edited_formula: HashSet<(usize, u32, u32)> = HashSet::new();
    for key in &order {
        let edit = last[key];
        if let Some(&i) = slot.get(key)
            && book.formulas[i].kind != FormulaKind::Normal
        {
            return Err(Error::InFormulaGroup(At {
                sheet: book.sheets[key.0].name.clone(),
                cell: edit.cell,
            }));
        }
        let cells = &mut book.sheets[key.0].cells;
        match &edit.to {
            To::Number(n) => {
                cells.insert((key.1, key.2), Ok(Value::Number(*n)));
            }
            To::Text(t) => {
                cells.insert((key.1, key.2), Ok(Value::Text(t.clone())));
            }
            To::Boolean(b) => {
                cells.insert((key.1, key.2), Ok(Value::Boolean(*b)));
            }
            To::Formula(text) => {
                edited_formula.insert(*key);
                cells.insert((key.1, key.2), Ok(Value::Empty));
                let cell = book::FormulaCell {
                    sheet: key.0,
                    at: (key.1, key.2),
                    text: Ok(text.clone()),
                    kept: None,
                    kind: FormulaKind::Normal,
                    fills: None,
                };
                match slot.get(key) {
                    Some(&i) => book.formulas[i] = cell,
                    None => {
                        slot.insert(*key, book.formulas.len());
                        book.formulas.push(cell);
                    }
                }
            }
        }
        let used = &mut book.sheets[key.0].used;
        *used = (used.0.max(key.1), used.1.max(key.2));
    }

    // Each node: the formula cells but those an edit set to a value, then
    // each cell an edit set to a value, with no formula.
    let mut nodes_at: Vec<(usize, u32, u32)> = Vec::new();
    let mut formulas: Vec<Option<Formula>> = Vec::new();
    let mut kept: Vec<Option<&'static str>> = Vec::new();
    let mut always: Vec<bool> = Vec::new();
    let mut value_node: Vec<bool> = Vec::new();
    let mut texts = NameTexts::default();
    for f in &book.formulas {
        let key = (f.sheet, f.at.0, f.at.1);
        if matches!(f.fills, Some(Err(()))) {
            book.unread_fill.insert(f.sheet);
        }
        if last
            .get(&key)
            .is_some_and(|e| !matches!(e.to, To::Formula(_)))
        {
            continue;
        }
        let (formula, why, mut fed) = classify(f);
        // Ruling O 3: M 5's tests over the text of every name it reads.
        if let Some(parsed) = &formula
            && !fed
        {
            fed = texts.feed_all(parsed, &book, f.sheet);
        }
        // Ruling O 4: an array formula or a data table whose range cannot
        // be read is fed by every edit.
        if matches!(f.fills, Some(Err(()))) {
            fed = true;
        }
        if let Some(parsed) = &formula
            && calls(parsed).iter().any(|n| bare(n) == "SUBTOTAL")
        {
            book.subtotals.insert(key);
        }
        book.holding.insert(key);
        nodes_at.push(key);
        formulas.push(formula);
        kept.push(why);
        always.push(fed);
        value_node.push(false);
    }
    for key in &order {
        if !matches!(last[key].to, To::Formula(_)) {
            nodes_at.push(*key);
            formulas.push(None);
            kept.push(None);
            always.push(false);
            value_node.push(true);
        }
    }
    // Ruling O 4: each cell an array formula or a data table fills but its
    // own is a node with no formula, so a formula that reads it has an
    // edge to it. `filled[n]` is the node of the formula that fills n.
    let mut filled: Vec<Option<usize>> = vec![None; nodes_at.len()];
    let mut taken: HashSet<(usize, u32, u32)> = nodes_at.iter().copied().collect();
    let anchors: Vec<(usize, Filled)> = nodes_at
        .iter()
        .enumerate()
        .filter_map(|(v, key)| {
            let f = &book.formulas[*slot.get(key)?];
            match f.fills {
                Some(Ok((r1, c1, r2, c2))) => Some((v, (key.0, r1, c1, r2, c2))),
                _ => None,
            }
        })
        .collect();
    for (anchor, (sheet, r1, c1, r2, c2)) in anchors {
        for row in r1..=r2 {
            for column in c1..=c2 {
                if taken.insert((sheet, row, column)) {
                    // Excel shows the formula in each (specs/0074 P2).
                    book.holding.insert((sheet, row, column));
                    nodes_at.push((sheet, row, column));
                    formulas.push(None);
                    kept.push(None);
                    always.push(false);
                    value_node.push(false);
                    filled.push(Some(anchor));
                }
            }
        }
    }
    // The sheets whose formulas are all stale when an edit is made: those
    // holding an array formula or a data table whose range cannot be read.
    let unreadable: HashSet<usize> = if order.is_empty() {
        HashSet::new()
    } else {
        book.formulas
            .iter()
            .filter(|f| matches!(f.fills, Some(Err(()))))
            .map(|f| f.sheet)
            .collect()
    };
    let nodes: Vec<Node<'_>> = nodes_at
        .iter()
        .zip(&formulas)
        .map(|(k, f)| Node {
            sheet: k.0,
            row: k.1,
            column: k.2,
            formula: f.as_ref(),
        })
        .collect();
    let graph = graph::build(&nodes, &mut Lookups { book: &book })
        .map_err(|graph::TooManyEdges| Error::TooManyEdges)?;

    // What the edits feed: the readers of each edited cell, an edited
    // formula itself, and the cells fed by every edit, with their readers.
    let mut readers: Vec<Vec<u32>> = vec![Vec::new(); nodes.len()];
    for v in 0..nodes.len() {
        for &p in graph.precedents(v) {
            readers[p as usize].push(v as u32);
        }
    }
    let node_of: HashMap<(usize, u32, u32), usize> =
        nodes_at.iter().enumerate().map(|(i, k)| (*k, i)).collect();
    let mut fed = vec![false; nodes.len()];
    let mut queue: VecDeque<usize> = VecDeque::new();
    for key in &order {
        let v = node_of[key];
        if value_node[v] {
            for &r in &readers[v] {
                queue.push_back(r as usize);
            }
        } else {
            queue.push_back(v);
        }
    }
    if !order.is_empty() {
        queue.extend((0..nodes.len()).filter(|&v| {
            always[v]
                || (formulas[v].is_some() || kept[v].is_some())
                    && unreadable.contains(&nodes_at[v].0)
        }));
    }
    // The cells each formula fills, by its node.
    let mut fills_of: HashMap<usize, Vec<usize>> = HashMap::new();
    for (n, anchor) in filled.iter().enumerate() {
        if let Some(a) = anchor {
            fills_of.entry(*a).or_default().push(n);
        }
    }
    while let Some(v) = queue.pop_front() {
        if fed[v] || value_node[v] || filled[v].is_some() {
            continue;
        }
        fed[v] = true;
        for &r in &readers[v] {
            queue.push_back(r as usize);
        }
        // What an array formula or a data table reached fills feeds its
        // readers (ruling O 4).
        for &n in fills_of.get(&v).map_or(&[][..], Vec::as_slice) {
            for &r in &readers[n] {
                queue.push_back(r as usize);
            }
        }
    }
    // A cell filled by a formula the edits reach is stale; any other reads
    // as the workbook caches it.
    let mut states = vec![State::Pending; nodes.len()];
    for (n, anchor) in filled.iter().enumerate() {
        if anchor.is_some_and(|a| fed[a]) {
            states[n] = State::Stale;
        }
    }

    // The evaluation.
    let mut run = Run {
        book: &book,
        graph: &graph,
        nodes: &nodes_at,
        formulas: &formulas,
        kept: &kept,
        fed: &fed,
        node_of: &node_of,
        filled: &filled,
        unreadable: &unreadable,
        today,
        now,
        states,
    };
    graph::run(&graph, &mut run);
    let states = run.states;

    // The writes and the report.
    let at = |key: &(usize, u32, u32)| At {
        sheet: book.sheets[key.0].name.clone(),
        cell: CellRef {
            row: key.1,
            col: key.2,
        },
    };
    let mut report = Report {
        fed: fed.iter().filter(|f| **f).count(),
        written: Vec::new(),
        unchanged: 0,
        kept: Vec::new(),
        flag: Flag::Untouched,
    };
    for key in &order {
        if let To::Formula(_) = last[key].to {
            continue;
        }
        let value = match &last[key].to {
            To::Number(n) => EditValue::Number(*n),
            To::Text(t) => EditValue::Text(t.clone()),
            To::Boolean(b) => EditValue::Boolean(*b),
            To::Formula(_) => continue,
        };
        let part = book.sheets[key.0].part.clone();
        package.replace_formula(&part, at(key).cell, value);
    }
    for (v, key) in nodes_at.iter().enumerate() {
        if !fed[v] {
            continue;
        }
        let part = book.sheets[key.0].part.clone();
        let cell = at(key).cell;
        let new = edited_formula.contains(key);
        match &states[v] {
            State::Computed(value) => {
                let written = written_of(value);
                if new {
                    let To::Formula(text) = &last[key].to else {
                        continue;
                    };
                    package.set_formula_with_value(&part, cell, text.clone(), written.clone());
                } else {
                    let cached = book.sheets[key.0].cells.get(&(key.1, key.2));
                    if cached.and_then(|c| c.as_ref().ok()).and_then(as_written)
                        == Some(written.clone())
                    {
                        report.unchanged += 1;
                    }
                    package.set_cached_value(&part, cell, written.clone());
                }
                report.written.push((at(key), written));
            }
            state => {
                let class = match state {
                    State::Refused(class) => Class::Refused(*class),
                    State::Kept(why) => Class::Kept(why),
                    State::Unwritable => Class::Unwritable,
                    _ => Class::Stale,
                };
                if new && let To::Formula(text) = &last[key].to {
                    package.set_cell(&part, cell, EditValue::Formula(text.clone()));
                }
                report.kept.push((at(key), class));
            }
        }
    }
    if !report.kept.is_empty() {
        package.recalculate_on_open();
        report.flag = Flag::Set {
            not_computed: report.kept.len(),
        };
    }
    Ok(report)
}

/// A range an array formula or a data table fills: its sheet, first row,
/// first column, last row and last column.
type Filled = (usize, u32, u32, u32, u32);

/// The texts of the defined names, each parsed once, and the walk of
/// ruling O 3 over them.
#[derive(Default)]
struct NameTexts {
    /// Each text's place in `parsed` and `feeds`.
    index: HashMap<String, usize>,
    /// Each text parsed, or none when it does not parse.
    parsed: Vec<Option<Formula>>,
    /// Whether each text, by itself, makes a formula that reads it fed by
    /// every edit.
    feeds: Vec<bool>,
}

impl NameTexts {
    /// Whether a formula is fed by every edit for what the names it reads
    /// hold, at any depth, each name once (ruling O 3): a name's text that
    /// calls a function of [`RECALCULATED`], holds the range operator
    /// between operands not both written references, does not parse, or
    /// calls a function of [`READS_OUTSIDE`]; or a walk that enters a name
    /// at a depth past [`names::MAX_DEPTH`] or enters more than
    /// [`names::MAX_READS`] distinct names. The walk enters each name
    /// once, so its depth is the depth at which a name is first met and its
    /// count is of distinct names, not the evaluator's count of texts
    /// entered with repetition (ruling Q 2). A name the workbook does not
    /// define is not followed. With a stack of its own, not recursion.
    fn feed_all(&mut self, formula: &Formula, book: &Book, own: usize) -> bool {
        let mut entered: HashSet<(Option<String>, String)> = HashSet::new();
        let mut waiting: Vec<(Option<usize>, usize)> = vec![(None, 0)];
        while let Some((source, depth)) = waiting.pop() {
            let found = match source {
                None => names_read(&formula.expr),
                Some(i) => match &self.parsed[i] {
                    Some(f) => names_read(&f.expr),
                    None => return true,
                },
            };
            for (sheet, written) in found {
                let key = (
                    sheet.as_ref().map(|s| s.name.to_lowercase()),
                    written.to_uppercase(),
                );
                if !entered.insert(key) {
                    continue;
                }
                if depth + 1 > names::MAX_DEPTH || entered.len() > names::MAX_READS {
                    return true;
                }
                let Some(text) = book.name(own, sheet.as_ref(), &written) else {
                    continue;
                };
                let i = self.slot(&text);
                if self.feeds[i] {
                    return true;
                }
                waiting.push((Some(i), depth + 1));
            }
        }
        false
    }

    /// The place of a name's text, parsed and judged the first time.
    fn slot(&mut self, text: &str) -> usize {
        if let Some(&i) = self.index.get(text) {
            return i;
        }
        let parsed = parser::parse(text).ok();
        let feeds = parsed.as_ref().is_none_or(|f| {
            calls(f)
                .iter()
                .any(|n| RECALCULATED.contains(&bare(n)) || READS_OUTSIDE.contains(&bare(n)))
                || spans_by_range(f)
        });
        let i = self.parsed.len();
        self.parsed.push(parsed);
        self.feeds.push(feeds);
        self.index.insert(text.to_string(), i);
        i
    }
}

/// The names an expression reads, each as (its sheet, its text as
/// written), those the evaluator does not ask its caller for left out, as
/// the evaluator finds them.
fn names_read(expr: &Expr) -> Vec<(Option<Sheet>, String)> {
    let mut found = Vec::new();
    let mut waiting = vec![expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Name { token, qualifier } => {
                let sheet = qualifier.as_ref().map(|q| sheet_of(token, q));
                if names::asked(sheet.as_ref()) {
                    found.push((sheet, own_text(token, qualifier.as_ref()).to_string()));
                }
            }
            Expr::Group { inner, .. } => waiting.push(inner),
            Expr::Prefix { operand, .. } | Expr::Percent { operand, .. } => waiting.push(operand),
            Expr::Chain { first, steps } => {
                waiting.push(first);
                waiting.extend(steps.iter().map(|s| &s.right));
            }
            Expr::Call { arguments, .. } => {
                waiting.extend(arguments.iter().filter_map(|a| a.value.as_ref()));
            }
            _ => {}
        }
    }
    found
}

/// A formula cell's parsed formula (for its edges, kept or not), why it is
/// kept, and whether every edit feeds it (ruling M 5).
fn classify(f: &book::FormulaCell) -> (Option<Formula>, Option<&'static str>, bool) {
    let text = match &f.text {
        Ok(text) => text,
        // Ruling Q 1: the kind (array, data table) is reported before why
        // there is no text to read.
        Err(why) => return (None, Some(f.kept.unwrap_or(why)), true),
    };
    let Ok(formula) = parser::parse(text) else {
        return (None, Some(f.kept.unwrap_or("unparsed")), true);
    };
    let names = calls(&formula);
    let why = f.kept.or_else(|| {
        if other_workbook(&formula) {
            Some("other_workbook")
        } else if names.iter().any(|n| !functions::known(n)) {
            Some("other_function")
        } else {
            None
        }
    });
    let fed = names.iter().any(|n| RECALCULATED.contains(&bare(n)))
        || spans_by_range(&formula)
        || (why.is_some() && names.iter().any(|n| READS_OUTSIDE.contains(&bare(n))));
    (Some(formula), why, fed)
}

/// A function's name in upper case without the `_XLFN.` and `_XLWS.`
/// prefixes, as [`RECALCULATED`] and [`READS_OUTSIDE`] write theirs and as
/// the cells an outer `SUBTOTAL` skips are marked (`specs/0074` ruling D 1).
/// Whether a function is in the set is asked of the whole name (its ruling
/// A 6).
fn bare(upper: &str) -> &str {
    upper
        .strip_prefix("_XLFN.")
        .unwrap_or(upper)
        .trim_start_matches("_XLWS.")
}

/// The names of the functions a formula calls, in upper case, each whole, a
/// prefix included; a qualified call's name as written.
fn calls(formula: &Formula) -> Vec<String> {
    let mut out = Vec::new();
    let mut waiting = vec![&formula.expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Call {
                name, arguments, ..
            } => {
                out.push(name.text.to_ascii_uppercase());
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
    out
}

/// Whether a formula names another workbook.
fn other_workbook(formula: &Formula) -> bool {
    let mut waiting = vec![&formula.expr];
    while let Some(e) = waiting.pop() {
        let qualifier = match e {
            Expr::Error { qualifier, .. }
            | Expr::Reference { qualifier, .. }
            | Expr::Structured { qualifier, .. }
            | Expr::Name { qualifier, .. } => qualifier.as_ref(),
            Expr::Call {
                qualifier,
                arguments,
                ..
            } => {
                waiting.extend(arguments.iter().filter_map(|a| a.value.as_ref()));
                qualifier.as_ref()
            }
            Expr::Group { inner, .. } => {
                waiting.push(inner);
                None
            }
            Expr::Prefix { operand, .. } | Expr::Percent { operand, .. } => {
                waiting.push(operand);
                None
            }
            Expr::Chain { first, steps } => {
                waiting.push(first);
                waiting.extend(steps.iter().map(|s| &s.right));
                None
            }
            _ => None,
        };
        if qualifier.is_some_and(|q| q.workbook.is_some()) {
            return true;
        }
    }
    false
}

/// Whether a formula holds the range operator between two operands not
/// both written references.
fn spans_by_range(formula: &Formula) -> bool {
    let mut waiting = vec![&formula.expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Call { arguments, .. } => {
                waiting.extend(arguments.iter().filter_map(|a| a.value.as_ref()));
            }
            Expr::Group { inner, .. } => waiting.push(inner),
            Expr::Prefix { operand, .. } | Expr::Percent { operand, .. } => waiting.push(operand),
            Expr::Chain { first, steps } => {
                let mut left: &Expr = first;
                for step in steps {
                    if step.kind == Binary::Range
                        && !(matches!(left, Expr::Reference { .. })
                            && matches!(step.right, Expr::Reference { .. }))
                    {
                        return true;
                    }
                    left = &step.right;
                }
                waiting.push(first);
                waiting.extend(steps.iter().map(|s| &s.right));
            }
            _ => {}
        }
    }
    false
}

/// A computed value as emend writes it: an empty result as the number 0.
fn written_of(value: &Value) -> Written {
    match value {
        Value::Number(n) => Written::Number(*n),
        Value::Text(t) => Written::Text(t.clone()),
        Value::Boolean(b) => Written::Boolean(*b),
        Value::Error(e) => Written::Error(e.text().to_string()),
        Value::Empty => Written::Number(0.0),
    }
}

/// A cached value as emend would write it; none for an empty cell.
fn as_written(value: &Value) -> Option<Written> {
    match value {
        Value::Empty => None,
        v => Some(written_of(v)),
    }
}

/// What a node has become.
#[derive(Clone, Debug)]
enum State {
    Pending,
    /// Not fed, or an edited value: its value is the book's.
    AsRead,
    Computed(Value),
    Refused(Refused),
    Kept(&'static str),
    Stale,
    /// Computed, to a value the format cannot carry (ruling Q 5).
    Unwritable,
}

/// The graph's lookups, from the book.
struct Lookups<'a> {
    book: &'a Book,
}

impl graph::Book for Lookups<'_> {
    fn sheet(&mut self, calling: usize, sheet: Option<&Sheet>) -> Option<usize> {
        self.book.sheet_of(calling, sheet).ok()
    }

    fn name(&mut self, calling: usize, sheet: Option<&Sheet>, name: &str) -> Option<String> {
        self.book.name(calling, sheet, name)
    }

    fn workbook_name(&mut self, name: &str) -> Option<String> {
        self.book.workbook_name(name)
    }

    fn table(&mut self, calling: (usize, u32, u32), name: Option<&str>) -> Option<eval::Table> {
        self.book.table(calling.0, (calling.1, calling.2), name)
    }
}

/// The evaluation of the cells fed, through [`graph::run`].
struct Run<'a> {
    book: &'a Book,
    graph: &'a graph::Graph,
    nodes: &'a [(usize, u32, u32)],
    formulas: &'a [Option<Formula>],
    kept: &'a [Option<&'static str>],
    fed: &'a [bool],
    node_of: &'a HashMap<(usize, u32, u32), usize>,
    /// The node of the formula that fills each node, for a cell an array
    /// formula or a data table fills.
    filled: &'a [Option<usize>],
    /// The sheets whose formulas are stale (ruling O 4).
    unreadable: &'a HashSet<usize>,
    today: Option<f64>,
    now: Option<f64>,
    states: Vec<State>,
}

impl graph::Evaluate for Run<'_> {
    fn attempt(&mut self, v: usize) -> graph::Attempt {
        if self.filled[v].is_some() {
            // Stale or as read, set before the run.
            if matches!(self.states[v], State::Pending) {
                self.states[v] = State::AsRead;
            }
            return graph::Attempt::Done;
        }
        if !self.fed[v] {
            self.states[v] = State::AsRead;
            return graph::Attempt::Done;
        }
        if let Some(why) = self.kept[v] {
            self.states[v] = State::Kept(why);
            return graph::Attempt::Done;
        }
        let own = self.graph.component(v);
        if self.unreadable.contains(&self.nodes[v].0)
            || self.graph.precedents(v).iter().any(|&p| {
                let p = p as usize;
                self.graph.component(p) != own
                    && match self.states[p] {
                        State::Refused(_) | State::Kept(_) | State::Stale | State::Unwritable => {
                            true
                        }
                        State::Pending => self.fed[p],
                        _ => false,
                    }
            })
        {
            self.states[v] = State::Stale;
            return graph::Attempt::Done;
        }
        let (sheet, row, column) = self.nodes[v];
        let Some(formula) = self.formulas[v].as_ref() else {
            self.states[v] = State::Kept("unparsed");
            return graph::Attempt::Done;
        };
        let mut cells = Evaluated {
            inner: Caller {
                book: self.book,
                own: sheet,
                at: (row, column),
                today: self.today,
                now: self.now,
                refused: None,
            },
            run: &*self,
            node: v,
            waits: None,
            read_refused: false,
        };
        let result = eval::evaluate(formula, &mut cells);
        if let Some(p) = cells.waits {
            return graph::Attempt::Waits(p);
        }
        let read_refused = cells.read_refused;
        self.states[v] = match result {
            _ if read_refused => State::Stale,
            Err(refusal) => State::Refused(refusal.class),
            // Ruling Q 5: a value the format cannot carry is not written.
            Ok(value) if written_of(&value).check().is_err() => State::Unwritable,
            Ok(value) => State::Computed(value),
        };
        graph::Attempt::Done
    }

    fn left(&mut self, v: usize, _capped: bool) {
        self.states[v] = State::Refused(Refused::Cycle);
    }
}

/// The evaluator's cells for one node: a formula cell's value is what was
/// computed, any other the book's.
struct Evaluated<'a, 'r> {
    inner: Caller<'a>,
    run: &'r Run<'a>,
    node: usize,
    /// The first cell of the node's component read before it was done.
    waits: Option<u32>,
    /// Whether a cell refused, kept or stale was read.
    read_refused: bool,
}

impl Cells for Evaluated<'_, '_> {
    fn value(&mut self, cell: &Cell) -> Option<Value> {
        let Ok(sheet) = self
            .inner
            .book
            .sheet_of(self.inner.own, cell.sheet.as_ref())
        else {
            return self.inner.value(cell);
        };
        let Some(&i) = self.run.node_of.get(&(sheet, cell.row, cell.column)) else {
            return self.inner.value(cell);
        };
        let graph = self.run.graph;
        match &self.run.states[i] {
            State::AsRead => self.inner.value(cell),
            // Rulings O 5 and P 3: a formula cell not fed, and a cell filled
            // by a formula the edits do not reach, read as cached, whether
            // or not the run has reached them.
            State::Pending if !self.run.fed[i] => self.inner.value(cell),
            State::Computed(v) => Some(v.clone()),
            State::Pending if graph.component(i) == graph.component(self.node) => {
                self.waits.get_or_insert(i as u32);
                None
            }
            State::Pending => self.inner.refuse("order"),
            State::Refused(_) | State::Kept(_) | State::Stale | State::Unwritable => {
                self.read_refused = true;
                None
            }
        }
    }

    fn own_cell(&self) -> Option<(u32, u32)> {
        self.inner.own_cell()
    }

    fn used(&mut self, sheet: Option<&Sheet>) -> Option<(u32, u32)> {
        self.inner.used(sheet)
    }

    fn holds_subtotal(&mut self, cell: &Cell) -> bool {
        self.inner.holds_subtotal(cell)
    }

    fn holds_formula(&mut self, cell: &Cell) -> Option<bool> {
        self.inner.holds_formula(cell)
    }

    fn holds_sheet(&mut self, sheet: &Sheet) -> Option<bool> {
        self.inner.holds_sheet(sheet)
    }

    fn row_state(&mut self, sheet: Option<&Sheet>, row: u32) -> RowState {
        self.inner.row_state(sheet, row)
    }

    fn date_system(&self) -> Epoch {
        self.inner.date_system()
    }

    fn today(&self) -> Option<f64> {
        self.inner.today()
    }

    fn now(&self) -> Option<f64> {
        self.inner.now()
    }

    fn name(&mut self, sheet: Option<&Sheet>, name: &str) -> Option<String> {
        self.inner.name(sheet, name)
    }

    fn workbook_name(&mut self, name: &str) -> Option<String> {
        self.inner.workbook_name(name)
    }

    fn table(&mut self, name: Option<&str>) -> Option<eval::Table> {
        self.inner.table(name)
    }
}

#[cfg(test)]
mod tests;
