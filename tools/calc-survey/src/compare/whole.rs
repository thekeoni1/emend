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
//! - `refused.<class>`, `cycle` among them for a cell on a cycle;
//! - `kept`: a formula the evaluator is not given, its cached value
//!   standing for its value, by reason (`whole.kept.<reason>`, the first
//!   that holds of [`KEPT`]);
//! - `stale`: a formula that reads, at any distance, a cell refused, on a
//!   cycle or stale; it is not evaluated.
//!
//! Beside its outcome: `whole.reads_kept` for an evaluated cell with a
//! kept cell among its precedents, `whole.order` for a cell refused
//! because it read a formula cell not computed (one `OFFSET` reached, or
//! one the range operator spans), and `whole.cell_refused.<why>` for the
//! comparison's other reasons.
//!
//! # Findings
//!
//! - `whole.changed` (ruling I 9): a cell that agreed in one of the
//!   comparison's sets (from cached precedents) and differs here, with
//!   `whole.changed.fn.<NAME>` for each listed function it calls and
//!   `whole.changed.precedent.<outcome>` for the outcome of its first
//!   precedent, in the graph's order, whose computed value is not its
//!   cached value (an outcome other than the same double, text, boolean
//!   or error), or `none`.
//! - `whole.cycle.edge.<reference|table>.<direct|name>.<NAME|none>.<place
//!   |none>` (ruling I 10): each edge between two cells on a cycle, by its
//!   leaf, whether a name's text holds it, and the innermost listed call
//!   and the argument's place from 0.
//! - `whole.fn.<NAME>.<read|agree|differ|refused|stale>` for each of the
//!   52 a cell calls, and `whole.fn.<NAME>.excel_agree` for an agreeing
//!   cell of an Excel-written workbook (ruling I 11): the function is
//!   proven when that count is above 0.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::{Read, Seek};

use emend_calc::eval::functions::FUNCTIONS;
use emend_calc::eval::{self, Cells, Class, RowState};
use emend_calc::graph::{self, Node, Through};
use emend_calc::parser::{self, Expr, Formula};
use emend_calc::value::Value;

use super::{
    Book, Cached, Caller, Operands, SETS, choose_today, compare, load, one, outcome, sheet_name,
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
    sheet: usize,
    at: (u32, u32),
    /// The text to read, a member's moved; else why there is none.
    text: Result<String, &'static str>,
    /// Why the formula is kept, when its shape or flags say so.
    kept: Option<&'static str>,
    value: Cached,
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
        }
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
        "whole.order".to_string(),
        "whole.changed".to_string(),
        "whole.changed.precedent.none".to_string(),
        "whole.graph.edges".to_string(),
        "whole.graph.too_many_edges".to_string(),
    ];
    let mut outcomes: Vec<String> = OUTCOMES.iter().map(|o| (*o).to_string()).collect();
    outcomes.extend(Class::ALL.iter().map(|c| format!("refused.{}", c.key())));
    for o in &outcomes {
        keys.push(format!("whole.{o}"));
        for p in PRODUCERS {
            keys.push(format!("by.whole.{p}.{o}"));
        }
        if o != "kept" && o != "stale" {
            keys.push(format!("whole.changed.precedent.{o}"));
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
/// (qualified, or not among the 52).
fn calls(formula: &Formula) -> (BTreeSet<&'static str>, bool) {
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

/// The comparison caller's lookups, by the calling cell, for the graph.
struct Lookups<'a> {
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
                _ => self.inner.refuse("order"),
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

    fn row_state(&mut self, sheet: Option<&eval::Sheet>, row: u32) -> RowState {
        self.inner.row_state(sheet, row)
    }

    fn is_merged(
        &mut self,
        sheet: Option<&eval::Sheet>,
        top: u32,
        left: u32,
        bottom: u32,
        right: u32,
    ) -> bool {
        self.inner.is_merged(sheet, top, left, bottom, right)
    }

    fn date_system(&self) -> eval::Epoch {
        self.inner.date_system()
    }

    fn today(&self) -> Option<f64> {
        self.inner.today()
    }

    fn name(&mut self, sheet: Option<&eval::Sheet>, name: &str) -> Option<String> {
        self.inner.name(sheet, name)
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
    // The cells that agreed in one of the comparison's sets.
    let mut agreed: HashSet<(String, (u32, u32))> = HashSet::new();
    let sets = [&loaded.part2, &loaded.first, &loaded.second, &loaded.third];
    for (set, cells) in SETS.iter().zip(sets) {
        for c in cells {
            let mut local = Counts::new();
            let mut diag = Counts::new();
            one(c, *set != "part2", &loaded.values, &mut local, &mut diag);
            if outcome(&local).starts_with("agree.") {
                agreed.insert((c.own.clone(), c.at));
            }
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
    let mut states: Vec<State> = (0..cells.len()).map(|_| State::Pending).collect();
    let mut outcomes: Vec<String> = vec![String::new(); cells.len()];
    for &v in graph.order() {
        let v = v as usize;
        let c = &cells[v];
        let precedents = graph.precedents(v);
        let (state, out) = if let Some(why) = kept[v] {
            add(&mut counts, &format!("whole.kept.{why}"), 1);
            (State::Kept, "kept".to_string())
        } else if graph.on_cycle(v) {
            (State::Refused, format!("refused.{}", Class::Cycle.key()))
        } else if precedents.iter().any(|&p| {
            matches!(
                states[p as usize],
                State::Refused | State::Stale | State::Pending
            )
        }) {
            (State::Stale, "stale".to_string())
        } else {
            let formula = formulas[v].as_ref().expect("a formula not kept is parsed");
            if precedents
                .iter()
                .any(|&p| matches!(states[p as usize], State::Kept))
            {
                add(&mut counts, "whole.reads_kept", 1);
            }
            let mut whole = Whole {
                inner: caller(values, &c.own, c.at),
                at: &at,
                states: &states,
            };
            match eval::evaluate(formula, &mut whole) {
                Err(refusal) => {
                    match whole.inner.refused {
                        Some("order") => add(&mut counts, "whole.order", 1),
                        Some(why) => add(&mut counts, &format!("whole.cell_refused.{why}"), 1),
                        None => {}
                    }
                    (State::Refused, format!("refused.{}", refusal.class.key()))
                }
                Ok(value) => {
                    let inner = &whole.inner;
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
            }
        };
        read(&mut counts, &out);
        for f in &functions_of[v] {
            add(&mut counts, &format!("whole.fn.{f}.read"), 1);
            let part = match out.as_str() {
                o if o.starts_with("agree.") => "agree",
                "differ" => "differ",
                o if o.starts_with("refused.") => "refused",
                "stale" => "stale",
                _ => "",
            };
            if !part.is_empty() {
                add(&mut counts, &format!("whole.fn.{f}.{part}"), 1);
            }
            if part == "agree" && producer == "excel" {
                add(&mut counts, &format!("whole.fn.{f}.excel_agree"), 1);
            }
        }
        if out == "differ" && agreed.contains(&(c.own.clone(), c.at)) {
            add(&mut counts, "whole.changed", 1);
            for f in &functions_of[v] {
                add(&mut counts, &format!("whole.changed.fn.{f}"), 1);
            }
            let first = precedents
                .iter()
                .map(|&p| outcomes[p as usize].as_str())
                .find(|o| *o != "kept" && !SAME.contains(o))
                .unwrap_or("none");
            add(&mut counts, &format!("whole.changed.precedent.{first}"), 1);
        }
        if graph.on_cycle(v) {
            for (&p, via) in precedents.iter().zip(graph.vias(v)) {
                if !graph.on_cycle(p as usize) {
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
                    &mut counts,
                    &format!("whole.cycle.edge.{leaf}.{held}.{function}.{place}"),
                    1,
                );
            }
        }
        states[v] = state;
        outcomes[v] = out;
    }
    Ok(counts)
}

#[cfg(test)]
mod tests;
