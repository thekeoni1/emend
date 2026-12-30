//! The whole workbook (`specs/0065-calc-recalculation.md`, "The graph and
//! the whole workbook (P3)", planning's ruling I 7 to I 11; `--whole`).
//!
//! Every formula cell of every worksheet, a member included (its master's
//! text moved, as [`super::translate`] moves it), is a node of
//! `emend_calc::graph`, its names and tables asked as the comparison's
//! caller asks them. The cells are evaluated in the graph's order, each
//! precedent's value taken from what was computed and a cell that holds
//! no formula from the workbook; today as the comparison chooses it
//! (`specs/0064` ruling L 1).
//!
//! # Outcomes (ruling I 8)
//!
//! Each formula cell gets one, counted by workbook id and by producer
//! (`whole.<outcome>`, `by.whole.<producer>.<outcome>`), and the outcomes
//! add up to the cells read (`whole.read`):
//! - `agree.<same_double|digits_15|text|boolean|error>` and `differ`, as
//!   the comparison decides them against the cell's cached value;
//! - `refused.<class>`, `cycle` among them for a cell left on a cycle;
//! - `kept`: a formula the evaluator is not given, its cached value
//!   standing for its value, by reason (`whole.kept.<reason>`, the first
//!   that holds of [`KEPT`]);
//! - `stale`: a formula with a precedent of an earlier component refused,
//!   stale or left on a cycle (it is not evaluated), or whose evaluation
//!   read a cell refused or stale (`whole.reads_refused`).
//!
//! The cells are tried by `emend_calc::graph::run` (planning's ruling
//! J 2): a component the graph marks as a cycle is evaluated by what its
//! cells read, a try that reads a cell of the component not yet done put
//! back; the cells left are `refused.cycle` (`whole.cycle.capped` for
//! those left at the cap of tries). Nothing is computed from a cached
//! value of a formula cell, a kept cell's aside.
//!
//! Beside its outcome: `whole.reads_kept` for a cell evaluated to a value
//! or a refusal (not one made stale) with a kept cell among its precedents
//! (planning's ruling L 7), `whole.order` for a cell refused
//! because it read a formula cell of another component not computed (one
//! `OFFSET` or `INDIRECT` reached, or one the range operator spans), and
//! `whole.cell_refused.<why>` for the comparison's other reasons.
//!
//! The components on a cycle (ruling J 4): `whole.cycle.components`, their
//! cells (`whole.cycle.cells`, and by producer) as `computed`, `other`
//! (done another way) and `left`; the tries made (`whole.cycle.tries`) and
//! the most for one component (`whole.cycle.most_tries`, whose total is
//! the most of any workbook, not a sum). A cell of a component the graph
//! does not mark that is left (one that reads itself through `OFFSET`)
//! makes its component counted as on a cycle too, so the cycle's sums
//! agree (planning's ruling L 6).
//!
//! # Findings
//!
//! - Each `differ` is one of `whole.differ.<set_agree|set_differ|set_other
//!   |no_set>` by its outcome in the comparison's sets (ruling J 4); one
//!   in no set gets `whole.differ.no_set.precedent.<outcome|none>` as a
//!   changed cell does.
//! - Each `differ` also gets `whole.differ.digits.<band|none>.<yes|no
//!   |no_digits>` (planning's ruling K 5): the band of its cached number's
//!   stored significant digits (`none` when the cached value is not a
//!   number with a stored text), and whether the computed number, rounded
//!   to that many significant digits, prints as the cached number does at
//!   those digits (`no_digits` when either is not a number or the count
//!   is 0), the comparison's diagnostic b.
//! - `whole.changed` (ruling I 9): a cell that agreed in one of the
//!   comparison's sets (from cached precedents) and differs here, with
//!   `whole.changed.fn.<NAME>` for each listed function it calls and
//!   `whole.changed.precedent.<outcome>` for the outcome of its first
//!   precedent, in node order (the order the cells were read), whose
//!   computed value is not its
//!   cached value (an outcome other than the same double, text, boolean
//!   or error), or `none`.
//! - `whole.cycle.edge.<reference|table>.<direct|name>.<NAME|none>.<place
//!   |none>` (ruling I 10): each edge between two cells left on a cycle,
//!   by its leaf, whether a name's text holds it, and the innermost listed call
//!   and the argument's place from 0.
//! - `whole.fn.<NAME>.<read|agree|differ|refused|stale>` for each of the
//!   52 a cell calls, and `whole.fn.<NAME>.excel_agree` for an agreeing
//!   cell of an Excel-written workbook (ruling I 11): the function is
//!   proven when that count is above 0.

use std::collections::{BTreeSet, HashMap};
use std::io::{Read, Seek};

use emend_calc::eval::functions::FUNCTIONS;
use emend_calc::eval::{self, Cells, Class, RowState};
use emend_calc::graph::{self, Node, Through};
use emend_calc::parser::{self, Expr, Formula};
use emend_calc::value::Value;

use super::{
    Book, Cached, Caller, DIGIT_BANDS, Operands, SETS, choose_today, compare, digit_band, load,
    one, outcome, sheet_name,
};
use crate::analyse::{Counts, Flags, add};
use crate::book::{Shape, Step};
use crate::byfunction::PRODUCERS;

/// The reasons a formula is kept, in the order they are tried.
pub const KEPT: &[&str] = &[
    "unlexed",
    "member_without_master",
    "member_out_of_grid",
    "empty_text",
    "array",
    "data_table",
    "other_workbook",
    "unparsed",
    "other_function",
];

/// The outcomes, as the last part of a key, `refused.<class>` aside.
const OUTCOMES: &[&str] = &[
    "agree.same_double",
    "agree.digits_15",
    "agree.text",
    "agree.boolean",
    "agree.error",
    "differ",
    "kept",
    "stale",
];

/// The outcomes whose computed value is the cached value.
const SAME: &[&str] = &[
    "agree.same_double",
    "agree.text",
    "agree.boolean",
    "agree.error",
];

/// One formula cell as `load` reads it.
pub(crate) struct Cell {
    own: String,
    pub(crate) sheet: usize,
    pub(crate) at: (u32, u32),
    /// The text to read, a member's moved; else why there is none.
    pub(crate) text: Result<String, &'static str>,
    /// Why the formula is kept, when its shape or flags say so.
    kept: Option<&'static str>,
    value: Cached,
    /// The significant digits of a cached number's stored text.
    digits: Option<u8>,
}

impl Cell {
    /// A formula cell by its step; a member waits for its master
    /// ([`Cell::take_master`]).
    pub(super) fn of(
        step: &Step,
        own: &str,
        sheet: usize,
        at: (u32, u32),
        text: &str,
        value: Cached,
        digits: Option<u8>,
    ) -> Cell {
        let (text, kept) = match step {
            Step::Text(shape, facts) => (
                if facts.flags.unlexed {
                    Err("unlexed")
                } else {
                    Ok(text.to_string())
                },
                match shape {
                    Shape::Array => Some("array"),
                    Shape::DataTable => Some("data_table"),
                    _ if facts.flags.other_workbook => Some("other_workbook"),
                    _ => None,
                },
            ),
            Step::Member(_) => (Err("member_without_master"), None),
            Step::EmptyText => (Err("empty_text"), None),
        };
        Cell {
            own: own.to_string(),
            sheet,
            at,
            text,
            kept,
            value,
            digits,
        }
    }

    /// The cached value, as the workbook holds it.
    pub(crate) fn value(&self) -> &Cached {
        &self.value
    }

    /// A member's text from its master's (text, cell) and flags; with no
    /// master it stays without one.
    pub(super) fn take_master(
        &mut self,
        master: Option<(&str, (u32, u32))>,
        flags: Option<&Flags>,
    ) {
        let (Some((text, from)), Some(f)) = (master, flags) else {
            return;
        };
        if f.unlexed {
            self.text = Err("unlexed");
            return;
        }
        self.text = super::translate(
            text,
            i64::from(self.at.0) - i64::from(from.0),
            i64::from(self.at.1) - i64::from(from.1),
        )
        .ok_or("member_out_of_grid");
        if f.other_workbook {
            self.kept = Some("other_workbook");
        }
    }
}

/// Every key `--whole` prints, 0 included.
pub fn keys() -> Vec<String> {
    let mut keys = vec![
        "whole.read".to_string(),
        "whole.reads_kept".to_string(),
        "whole.reads_refused".to_string(),
        "whole.order".to_string(),
        "whole.changed".to_string(),
        "whole.changed.precedent.none".to_string(),
        "whole.differ.no_set.precedent.none".to_string(),
        "whole.graph.edges".to_string(),
        "whole.graph.too_many_edges".to_string(),
    ];
    for part in ["set_agree", "set_differ", "set_other", "no_set"] {
        keys.push(format!("whole.differ.{part}"));
    }
    for band in DIGIT_BANDS.iter().chain(&["none"]) {
        for b in ["yes", "no", "no_digits"] {
            keys.push(format!("whole.differ.digits.{band}.{b}"));
        }
    }
    for part in [
        "components",
        "cells",
        "computed",
        "other",
        "left",
        "capped",
        "tries",
        "most_tries",
    ] {
        keys.push(format!("whole.cycle.{part}"));
    }
    for p in PRODUCERS {
        for part in ["cells", "computed", "other", "left"] {
            keys.push(format!("by.whole.{p}.cycle.{part}"));
        }
    }
    let mut outcomes: Vec<String> = OUTCOMES.iter().map(|o| (*o).to_string()).collect();
    outcomes.extend(Class::ALL.iter().map(|c| format!("refused.{}", c.key())));
    for o in &outcomes {
        keys.push(format!("whole.{o}"));
        for p in PRODUCERS {
            keys.push(format!("by.whole.{p}.{o}"));
        }
        if o != "kept" && o != "stale" {
            keys.push(format!("whole.changed.precedent.{o}"));
            keys.push(format!("whole.differ.no_set.precedent.{o}"));
        }
    }
    for p in PRODUCERS {
        keys.push(format!("by.whole.{p}.read"));
    }
    keys.extend(KEPT.iter().map(|k| format!("whole.kept.{k}")));
    for (name, ..) in FUNCTIONS {
        for part in ["read", "agree", "differ", "refused", "stale", "excel_agree"] {
            keys.push(format!("whole.fn.{name}.{part}"));
        }
        keys.push(format!("whole.changed.fn.{name}"));
    }
    keys
}

/// The listed functions a formula calls, and whether it calls any other
/// (qualified, or not in the crate's list).
pub(crate) fn calls(formula: &Formula) -> (BTreeSet<&'static str>, bool) {
    let mut listed = BTreeSet::new();
    let mut other = false;
    let mut waiting = vec![&formula.expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Call {
                name,
                qualifier,
                arguments,
                ..
            } => {
                let upper = name.text.to_ascii_uppercase();
                match FUNCTIONS.iter().find(|(n, ..)| *n == upper) {
                    Some((n, ..)) if qualifier.is_none() => {
                        listed.insert(*n);
                    }
                    _ => other = true,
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
    (listed, other)
}

/// The operator classes of [`operators`], in order.
pub(crate) const OPERATORS: [&str; 9] = [
    "add_subtract",
    "multiply_divide",
    "power",
    "concatenate",
    "compare",
    "reference",
    "prefix",
    "percent",
    "other",
];

/// The classes of the operators a formula holds, calls' arguments
/// included (ruling T 7 of specs/0065).
pub(crate) fn operators(formula: &Formula) -> BTreeSet<&'static str> {
    use emend_calc::parser::Binary;
    let mut found = BTreeSet::new();
    let mut waiting = vec![&formula.expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Call { arguments, .. } => {
                waiting.extend(arguments.iter().filter_map(|a| a.value.as_ref()));
            }
            Expr::Group { inner, .. } => waiting.push(inner),
            Expr::Prefix { operand, .. } => {
                found.insert("prefix");
                waiting.push(operand);
            }
            Expr::Percent { operand, .. } => {
                found.insert("percent");
                waiting.push(operand);
            }
            Expr::Chain { first, steps } => {
                waiting.push(first);
                for step in steps {
                    found.insert(match step.kind {
                        Binary::Add | Binary::Subtract => "add_subtract",
                        Binary::Multiply | Binary::Divide => "multiply_divide",
                        Binary::Power => "power",
                        Binary::Concatenate => "concatenate",
                        Binary::Range | Binary::Intersection | Binary::Union => "reference",
                        Binary::Equal
                        | Binary::NotEqual
                        | Binary::Less
                        | Binary::LessOrEqual
                        | Binary::Greater
                        | Binary::GreaterOrEqual => "compare",
                        _ => "other",
                    });
                    waiting.push(&step.right);
                }
            }
            _ => {}
        }
    }
    found
}

/// One formula cell evaluated from its own book's cached values, as the
/// comparison evaluates it (ruling T 3 of specs/0065).
pub(crate) enum Split {
    /// The value, the listed functions the formula calls, whether it
    /// calls any other, and its operator classes.
    Value {
        value: Value,
        listed: BTreeSet<&'static str>,
        other: bool,
        operators: BTreeSet<&'static str>,
    },
    /// Not evaluated: why, as a key part (a kept reason, `unparsed`, or
    /// `refused.<class>`).
    Unevaluated(String),
}

/// Evaluates `cell` from `book`'s cached values ([`Split`]).
pub(crate) fn split(book: &Book, cell: &Cell) -> Split {
    if let Some(kept) = cell.kept {
        return Split::Unevaluated(kept.to_string());
    }
    let text = match &cell.text {
        Ok(text) => text,
        Err(why) => return Split::Unevaluated((*why).to_string()),
    };
    let Ok(formula) = parser::parse(text) else {
        return Split::Unevaluated("unparsed".to_string());
    };
    let mut c = caller(book, &cell.own, cell.at);
    match eval::evaluate(&formula, &mut c) {
        Err(refusal) => Split::Unevaluated(format!("refused.{}", refusal.class.key())),
        Ok(value) => {
            let (listed, other) = calls(&formula);
            Split::Value {
                value,
                listed,
                other,
                operators: operators(&formula),
            }
        }
    }
}

/// The caller of one cell, as the comparison builds it.
fn caller<'a>(book: &'a Book, own: &'a str, at: (u32, u32)) -> Caller<'a> {
    Caller {
        book,
        own,
        at,
        refused: None,
        magnitude: 0.0,
        formula_precedent: false,
        fewest: None,
        most: None,
    }
}

/// The comparison caller's lookups for `book`, as `--whole` builds them;
/// the recalculation harness asks them too.
pub(crate) fn lookups(book: &Book) -> Lookups<'_> {
    Lookups {
        book,
        own: book
            .index
            .iter()
            .map(|(name, i)| (*i, name.clone()))
            .collect(),
    }
}

/// The comparison caller's lookups, by the calling cell, for the graph.
pub(crate) struct Lookups<'a> {
    book: &'a Book,
    /// Each worksheet's name in lower case, by its index.
    own: HashMap<usize, String>,
}

impl graph::Book for Lookups<'_> {
    fn sheet(&mut self, calling: usize, sheet: Option<&eval::Sheet>) -> Option<usize> {
        let own = self.own.get(&calling)?;
        let name = sheet_name(own, sheet).ok()?;
        self.book.index.get(&name).copied()
    }

    fn name(&mut self, calling: usize, sheet: Option<&eval::Sheet>, name: &str) -> Option<String> {
        let own = self.own.get(&calling)?;
        caller(self.book, own, (1, 1)).name(sheet, name)
    }

    fn workbook_name(&mut self, name: &str) -> Option<String> {
        self.book.names.get(&(None, name.to_uppercase())).cloned()
    }

    fn table(&mut self, calling: (usize, u32, u32), name: Option<&str>) -> Option<eval::Table> {
        let own = self.own.get(&calling.0)?;
        caller(self.book, own, (calling.1, calling.2)).table(name)
    }
}

/// What a node has become.
enum State {
    Pending,
    Kept,
    Computed(Value),
    Refused,
    Stale,
}

/// The caller of one cell under `--whole`: a formula cell's value is what
/// was computed (a kept cell's, its cached value); any other from the
/// comparison's caller.
struct Whole<'a> {
    inner: Caller<'a>,
    at: &'a HashMap<(String, u32, u32), usize>,
    states: &'a [State],
    graph: &'a graph::Graph,
    /// The node evaluated.
    node: usize,
    /// The first formula cell of the node's component read before it was
    /// done (planning's ruling J 2).
    waits: Option<u32>,
    /// Whether a cell refused or stale was read (ruling J 4).
    read_refused: bool,
}

impl Cells for Whole<'_> {
    fn value(&mut self, cell: &eval::Cell) -> Option<Value> {
        let Ok(name) = sheet_name(self.inner.own, cell.sheet.as_ref()) else {
            return self.inner.value(cell);
        };
        match self.at.get(&(name, cell.row, cell.column)) {
            Some(&i) => match &self.states[i] {
                State::Kept => self.inner.value(cell),
                State::Computed(v) => Some(v.clone()),
                State::Pending if self.graph.component(i) == self.graph.component(self.node) => {
                    self.waits.get_or_insert(i as u32);
                    None
                }
                State::Pending => self.inner.refuse("order"),
                State::Refused | State::Stale => {
                    self.read_refused = true;
                    None
                }
            },
            None => self.inner.value(cell),
        }
    }

    fn own_cell(&self) -> Option<(u32, u32)> {
        self.inner.own_cell()
    }

    fn used(&mut self, sheet: Option<&eval::Sheet>) -> Option<(u32, u32)> {
        self.inner.used(sheet)
    }

    fn holds_subtotal(&mut self, cell: &eval::Cell) -> bool {
        self.inner.holds_subtotal(cell)
    }

    fn holds_sheet(&mut self, sheet: &eval::Sheet) -> Option<bool> {
        self.inner.holds_sheet(sheet)
    }

    fn row_state(&mut self, sheet: Option<&eval::Sheet>, row: u32) -> RowState {
        self.inner.row_state(sheet, row)
    }

    fn date_system(&self) -> eval::Epoch {
        self.inner.date_system()
    }

    fn today(&self) -> Option<f64> {
        self.inner.today()
    }

    fn now(&self) -> Option<f64> {
        self.inner.now()
    }

    fn name(&mut self, sheet: Option<&eval::Sheet>, name: &str) -> Option<String> {
        self.inner.name(sheet, name)
    }

    fn workbook_name(&mut self, name: &str) -> Option<String> {
        self.inner.workbook_name(name)
    }

    fn table(&mut self, name: Option<&str>) -> Option<eval::Table> {
        self.inner.table(name)
    }
}

/// `--whole`'s counts of one workbook. Any refusal of emend's reader makes
/// the whole workbook unreadable.
pub fn book<R: Read + Seek + 'static>(reader: R) -> Result<Counts, ()> {
    let mut loaded = load(reader)?;
    let mut counts = Counts::new();
    let producer_key = loaded.producer_key;
    add(&mut counts, producer_key, 1);
    let producer = producer_key
        .strip_prefix("producer.")
        .unwrap_or(producer_key);
    choose_today(&mut loaded);
    // Each cell's outcome in the comparison's sets.
    let mut sets_of: HashMap<(String, (u32, u32)), InSet> = HashMap::new();
    let sets = [&loaded.part2, &loaded.first, &loaded.second, &loaded.third];
    for (set, cells) in SETS.iter().zip(sets) {
        for c in cells {
            let mut local = Counts::new();
            let mut diag = Counts::new();
            one(c, *set != "part2", &loaded.values, &mut local, &mut diag);
            let o = outcome(&local);
            let in_set = if o.starts_with("agree.") {
                InSet::Agree
            } else if o == "differ" {
                InSet::Differ
            } else {
                InSet::Other
            };
            sets_of.entry((c.own.clone(), c.at)).or_insert(in_set);
        }
    }
    let values = &loaded.values;
    let cells = &loaded.all;
    // Each cell's formula, or why it is kept, and the functions it calls.
    let mut formulas: Vec<Option<Formula>> = Vec::with_capacity(cells.len());
    let mut kept: Vec<Option<&'static str>> = Vec::with_capacity(cells.len());
    let mut functions_of: Vec<BTreeSet<&'static str>> = Vec::with_capacity(cells.len());
    for c in cells {
        let (formula, why, listed) = match (&c.text, c.kept) {
            (Err(why), _) => (None, Some(*why), BTreeSet::new()),
            (Ok(text), k) => match parser::parse(text) {
                Err(_) => (None, Some(k.unwrap_or("unparsed")), BTreeSet::new()),
                Ok(f) => {
                    let (listed, other) = calls(&f);
                    match (k, other) {
                        (Some(k), _) => (None, Some(k), listed),
                        (None, true) => (None, Some("other_function"), listed),
                        (None, false) => (Some(f), None, listed),
                    }
                }
            },
        };
        formulas.push(formula);
        kept.push(why);
        functions_of.push(listed);
    }
    let nodes: Vec<Node<'_>> = cells
        .iter()
        .zip(&formulas)
        .map(|(c, f)| Node {
            sheet: c.sheet,
            row: c.at.0,
            column: c.at.1,
            formula: f.as_ref(),
        })
        .collect();
    let mut lookups = Lookups {
        book: values,
        own: values
            .index
            .iter()
            .map(|(name, i)| (*i, name.clone()))
            .collect(),
    };
    let read = |counts: &mut Counts, outcome: &str| {
        add(counts, "whole.read", 1);
        add(counts, &format!("whole.{outcome}"), 1);
        add(counts, &format!("by.whole.{producer}.read"), 1);
        add(counts, &format!("by.whole.{producer}.{outcome}"), 1);
    };
    let graph = match graph::build(&nodes, &mut lookups) {
        Ok(g) => g,
        Err(graph::TooManyEdges) => {
            add(&mut counts, "whole.graph.too_many_edges", 1);
            for _ in cells {
                read(&mut counts, "not_built");
            }
            return Ok(counts);
        }
    };
    add(&mut counts, "whole.graph.edges", graph.edge_count() as u64);
    let at: HashMap<(String, u32, u32), usize> = cells
        .iter()
        .enumerate()
        .map(|(i, c)| ((c.own.clone(), c.at.0, c.at.1), i))
        .collect();
    let mut run = Run {
        cells,
        formulas: &formulas,
        kept: &kept,
        functions_of: &functions_of,
        values,
        at: &at,
        graph: &graph,
        producer,
        sets: &sets_of,
        states: (0..cells.len()).map(|_| State::Pending).collect(),
        outcomes: vec![String::new(); cells.len()],
        counts: &mut counts,
    };
    graph::run(&graph, &mut run);
    // The values sink (`specs/0067` ruling A 3): each cell computed whose
    // outcome is agree or differ, with that value.
    let computed: Vec<(usize, (u32, u32), &Value)> = run
        .states
        .iter()
        .zip(&run.outcomes)
        .zip(cells)
        .filter_map(|((state, out), c)| match state {
            State::Computed(v) if out.starts_with("agree.") || out == "differ" => {
                Some((c.sheet, c.at, v))
            }
            _ => None,
        })
        .collect();
    super::values::write(values, &computed);
    Ok(counts)
}

/// A cell's outcome in the comparison's sets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum InSet {
    Agree,
    Differ,
    Other,
}

/// `--whole`'s side of [`graph::run`] for one workbook.
struct Run<'a> {
    cells: &'a [Cell],
    formulas: &'a [Option<Formula>],
    kept: &'a [Option<&'static str>],
    functions_of: &'a [BTreeSet<&'static str>],
    values: &'a Book,
    at: &'a HashMap<(String, u32, u32), usize>,
    graph: &'a graph::Graph,
    producer: &'a str,
    sets: &'a HashMap<(String, (u32, u32)), InSet>,
    states: Vec<State>,
    outcomes: Vec<String>,
    counts: &'a mut Counts,
}

impl Run<'_> {
    /// Counts a cell of a component on a cycle that was done: computed, or
    /// done another way (kept, refused, stale).
    fn done_on_cycle(&mut self, v: usize, state: &State) {
        if !self.graph.on_cycle(v) {
            return;
        }
        let part = if matches!(state, State::Computed(_)) {
            "computed"
        } else {
            "other"
        };
        add(self.counts, &format!("whole.cycle.{part}"), 1);
        let producer = self.producer;
        add(self.counts, &format!("by.whole.{producer}.cycle.{part}"), 1);
    }

    /// The outcome of the first precedent done whose computed value is
    /// not its cached value (kept aside), or `none`.
    fn first_precedent(&self, v: usize) -> &str {
        self.graph
            .precedents(v)
            .iter()
            .map(|&p| self.outcomes[p as usize].as_str())
            .find(|o| !o.is_empty() && *o != "kept" && !SAME.contains(o))
            .unwrap_or("none")
    }

    /// Counts a node's outcome and sets its state.
    fn record(&mut self, v: usize, state: State, out: String) {
        let counts = &mut *self.counts;
        let producer = self.producer;
        crate::cells::cell(
            "whole",
            "whole",
            &self.cells[v].own,
            self.cells[v].at,
            &out,
            self.functions_of[v].iter().copied(),
        );
        add(counts, "whole.read", 1);
        add(counts, &format!("whole.{out}"), 1);
        add(counts, &format!("by.whole.{producer}.read"), 1);
        add(counts, &format!("by.whole.{producer}.{out}"), 1);
        for f in &self.functions_of[v] {
            add(counts, &format!("whole.fn.{f}.read"), 1);
            let part = match out.as_str() {
                o if o.starts_with("agree.") => "agree",
                "differ" => "differ",
                o if o.starts_with("refused.") => "refused",
                "stale" => "stale",
                _ => "",
            };
            if !part.is_empty() {
                add(counts, &format!("whole.fn.{f}.{part}"), 1);
            }
            if part == "agree" && producer == "excel" {
                add(counts, &format!("whole.fn.{f}.excel_agree"), 1);
            }
        }
        if out == "differ" {
            let c = &self.cells[v];
            let first = self.first_precedent(v).to_string();
            let counts = &mut *self.counts;
            add(counts, &differ_digits(&state, c), 1);
            match self.sets.get(&(c.own.clone(), c.at)) {
                Some(InSet::Agree) => {
                    add(counts, "whole.differ.set_agree", 1);
                    add(counts, "whole.changed", 1);
                    for f in &self.functions_of[v] {
                        add(counts, &format!("whole.changed.fn.{f}"), 1);
                    }
                    add(counts, &format!("whole.changed.precedent.{first}"), 1);
                }
                Some(InSet::Differ) => add(counts, "whole.differ.set_differ", 1),
                Some(InSet::Other) => add(counts, "whole.differ.set_other", 1),
                None => {
                    add(counts, "whole.differ.no_set", 1);
                    add(counts, &format!("whole.differ.no_set.precedent.{first}"), 1);
                }
            }
        }
        self.states[v] = state;
        self.outcomes[v] = out;
    }
}

/// The key of a differ cell's digits (ruling K 5), as the comparison's
/// diagnostic b decides it.
fn differ_digits(state: &State, c: &Cell) -> String {
    let band = c.digits.map_or("none", digit_band);
    let b = match (state, &c.value, c.digits) {
        (State::Computed(Value::Number(cv)), Ok(Value::Number(x)), Some(n)) if n > 0 => {
            let p = usize::from(n - 1);
            if format!("{cv:.p$e}") == format!("{x:.p$e}") {
                "yes"
            } else {
                "no"
            }
        }
        _ => "no_digits",
    };
    format!("whole.differ.digits.{band}.{b}")
}

impl graph::Evaluate for Run<'_> {
    fn attempt(&mut self, v: usize) -> graph::Attempt {
        let graph = self.graph;
        let own = graph.component(v);
        if let Some(why) = self.kept[v] {
            add(self.counts, &format!("whole.kept.{why}"), 1);
            self.done_on_cycle(v, &State::Kept);
            self.record(v, State::Kept, "kept".to_string());
            return graph::Attempt::Done;
        }
        // A precedent of an earlier component refused, stale or on a cycle
        // makes the cell stale (rule 6).
        if graph.precedents(v).iter().any(|&p| {
            graph.component(p as usize) != own
                && matches!(
                    self.states[p as usize],
                    State::Refused | State::Stale | State::Pending
                )
        }) {
            self.done_on_cycle(v, &State::Stale);
            self.record(v, State::Stale, "stale".to_string());
            return graph::Attempt::Done;
        }
        let c = &self.cells[v];
        let formula = self.formulas[v]
            .as_ref()
            .expect("a formula not kept is parsed");
        let mut whole = Whole {
            inner: caller(self.values, &c.own, c.at),
            at: self.at,
            states: &self.states,
            graph,
            node: v,
            waits: None,
            read_refused: false,
        };
        let result = eval::evaluate(formula, &mut whole);
        if let Some(p) = whole.waits {
            return graph::Attempt::Waits(p);
        }
        let read_refused = whole.read_refused;
        let inner = whole.inner;
        // A cell made stale is not counted as reading a kept cell (ruling
        // L 7).
        if !read_refused
            && graph
                .precedents(v)
                .iter()
                .any(|&p| matches!(self.states[p as usize], State::Kept))
        {
            add(self.counts, "whole.reads_kept", 1);
        }
        let (state, out) = match result {
            _ if read_refused => {
                add(self.counts, "whole.reads_refused", 1);
                (State::Stale, "stale".to_string())
            }
            Err(refusal) => {
                match inner.refused {
                    Some("order") => add(self.counts, "whole.order", 1),
                    Some(why) => add(self.counts, &format!("whole.cell_refused.{why}"), 1),
                    None => {}
                }
                (State::Refused, format!("refused.{}", refusal.class.key()))
            }
            Ok(value) => {
                let operands = Operands {
                    magnitude: inner.magnitude,
                    formula_precedent: inner.formula_precedent,
                    fewest: inner.fewest,
                    most: inner.most,
                    cached_digits: None,
                };
                let mut local = Counts::new();
                compare(&value, &c.value, formula, &operands, &mut local);
                (State::Computed(value), outcome(&local))
            }
        };
        self.done_on_cycle(v, &state);
        self.record(v, state, out);
        graph::Attempt::Done
    }

    fn left(&mut self, v: usize, capped: bool) {
        add(self.counts, "whole.cycle.left", 1);
        if capped {
            add(self.counts, "whole.cycle.capped", 1);
        }
        let producer = self.producer;
        add(self.counts, &format!("by.whole.{producer}.cycle.left"), 1);
        self.record(v, State::Refused, format!("refused.{}", Class::Cycle.key()));
    }

    fn component(&mut self, component: &graph::Component) {
        // A component the graph does not mark, with a cell left, is on a
        // cycle by what it read (ruling L 6).
        if !component.cycle && component.left == 0 {
            return;
        }
        let producer = self.producer;
        let counts = &mut *self.counts;
        add(counts, "whole.cycle.components", 1);
        add(counts, "whole.cycle.cells", component.cells as u64);
        add(
            counts,
            &format!("by.whole.{producer}.cycle.cells"),
            component.cells as u64,
        );
        add(counts, "whole.cycle.tries", component.tries as u64);
        let most = counts
            .entry("whole.cycle.most_tries".to_string())
            .or_insert(0);
        *most = (*most).max(component.tries as u64);
        // The edges between two cells left on the cycle, by form (ruling
        // I 10).
        let graph = self.graph;
        for &v in graph.members(component.index) {
            let v = v as usize;
            if self.outcomes[v] != format!("refused.{}", Class::Cycle.key()) {
                continue;
            }
            for (&p, via) in graph.precedents(v).iter().zip(graph.vias(v)) {
                if self.outcomes[p as usize] != format!("refused.{}", Class::Cycle.key()) {
                    continue;
                }
                let leaf = match via.through {
                    Through::Reference => "reference",
                    Through::Table => "table",
                };
                let held = if via.in_name { "name" } else { "direct" };
                let (function, place) = match via.call {
                    Some((name, i)) => (name.to_string(), i.to_string()),
                    None => ("none".to_string(), "none".to_string()),
                };
                add(
                    counts,
                    &format!("whole.cycle.edge.{leaf}.{held}.{function}.{place}"),
                    1,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests;
