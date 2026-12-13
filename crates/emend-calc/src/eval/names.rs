//! Defined names (`specs/0065-calc-recalculation.md`, "Names and tables
//! (P2)", and planning's ruling D 3).
//!
//! Before a formula is evaluated, each name it reaches is asked of the
//! caller once ([`Cells::name`]), each name its text names in turn, and
//! each text is parsed. The evaluator then reads a name's parsed text at
//! the calling cell as if it were written there ([`super`]).
//!
//! # Rules
//!
//! - The caller applies the scope rule (the sheet's name before the
//!   workbook's) and gives the name's text as the workbook stores it, with
//!   no leading `=`, or nothing. A name the caller does not give is
//!   `#NAME?`, unless it is a table's name alone, which gives the table's
//!   data ([`super::table`]).
//! - A name is asked with the sheet its qualifier names, or with none for
//!   the calling cell's sheet. A qualifier of another workbook, of a range
//!   of sheets or of no sheet is refused as [`Class::Name`]; a deleted
//!   sheet's (`#REF!Name`) is `#REF!`.
//! - A text the parser refuses is refused as [`Class::Name`] when the name
//!   is reached.
//! - Names nest to [`MAX_DEPTH`] deep: a name is refused when a chain of
//!   names from it, itself counted, is longer, or when it reaches itself:
//!   when it is on a cycle of names, however the cycle is first met
//!   (ruling E 4).
//!   A name whose text names a refused name is not refused for it until
//!   that name is reached.
//! - At most [`MAX_NAMES`] names are asked for one formula; past that each
//!   is refused. At most [`MAX_READS`] name texts are entered while one
//!   formula is evaluated; past that the formula is refused as
//!   [`Class::Name`] at the token that reached the name (planning's ruling
//!   E 2).
//! - A name in a place Excel reads as an array is admitted when its text is
//!   itself admitted there: a reference form, or a text that holds no
//!   reference, the names in it tested the same way; a name the caller
//!   does not give is admitted (ruling E 1). Each name's two answers are
//!   found once, here (`Names::form`).
//! - A name is found by its key in a map, and the names of one text are
//!   asked once each, so resolving is linear in the names reached, not
//!   quadratic (planning's ruling H 3).
//!
//! [`Class::Name`]: super::Class::Name

use std::collections::{HashMap, HashSet};

use emend::refs::Sheets;

use super::{Cells, Sheet, own_text, sheet_of};
use crate::parser::{self, Expr, Formula};

/// The most names a chain from one name holds, itself counted.
pub const MAX_DEPTH: usize = 16;

/// The most names asked of the caller for one formula.
pub const MAX_NAMES: usize = 4096;

/// The most name texts entered while one formula is evaluated (planning's
/// ruling E 2): a name met k times in each of 16 nested texts is otherwise
/// read k^16 times.
pub const MAX_READS: usize = 4096;

/// A name's key: its sheet (workbook index and name in lower case) and its
/// name in upper case.
type Key = (Option<(Option<u32>, String)>, String);

/// What a name gives.
pub(crate) enum State {
    /// The caller gave nothing.
    Missing,
    /// Refused when reached.
    Refused,
    /// Its parsed text, and whether a reference in it has a component not
    /// held by `$`.
    Body {
        formula: Box<Formula>,
        relative: bool,
    },
}

/// The names a formula reaches, each asked once.
pub(crate) struct Names {
    entries: Vec<(Key, State)>,
    /// Each entry's place in `entries`, by its key (ruling H 3).
    by_key: HashMap<Key, usize>,
    /// Each entry's form in a place Excel reads as an array: (admitted
    /// there, holds no reference).
    forms: Vec<(bool, bool)>,
}

fn key(sheet: Option<&Sheet>, name: &str) -> Key {
    (
        sheet.map(|s| (s.workbook, s.name.to_lowercase())),
        name.to_uppercase(),
    )
}

/// Whether a name's qualifier is one the caller is asked about: none, or
/// one sheet of the formula's own workbook.
pub(crate) fn asked(sheet: Option<&Sheet>) -> bool {
    sheet.is_none_or(|s| s.workbook.is_none() && s.sheets == Sheets::One)
}

/// The names an expression names, each as (its sheet, its text as
/// written), those not asked of the caller left out. Read with a stack of
/// its own, not recursion.
fn names_in(expr: &Expr) -> Vec<(Option<Sheet>, String)> {
    let mut found = Vec::new();
    let mut waiting = vec![expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Name { token, qualifier } => {
                let sheet = qualifier.as_ref().map(|q| sheet_of(token, q));
                if asked(sheet.as_ref()) {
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

/// The names of [`names_in`], each once, by its key (ruling H 3).
fn distinct_names_in(expr: &Expr) -> Vec<(Option<Sheet>, String)> {
    let mut seen = HashSet::new();
    names_in(expr)
        .into_iter()
        .filter(|(sheet, written)| seen.insert(key(sheet.as_ref(), written)))
        .collect()
}

/// Whether a reference in an expression has a component not held by `$`.
fn relative(expr: &Expr) -> bool {
    let mut waiting = vec![expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Reference { reference, .. } => {
                if reference.components.iter().any(|c| !c.absolute) {
                    return true;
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
    false
}

impl Names {
    /// Asks the caller for each name a formula reaches, parses each text,
    /// and refuses the names past the depth or that reach themselves.
    pub(crate) fn resolve<C: Cells + ?Sized>(formula: &Formula, cells: &mut C) -> Names {
        let mut entries: Vec<(Key, State)> = Vec::new();
        let mut by_key: HashMap<Key, usize> = HashMap::new();
        let mut queue = distinct_names_in(&formula.expr);
        let mut head = 0;
        while let Some((sheet, written)) = queue.get(head).cloned() {
            head += 1;
            let k = key(sheet.as_ref(), &written);
            if by_key.contains_key(&k) {
                continue;
            }
            by_key.insert(k.clone(), entries.len());
            if entries.len() >= MAX_NAMES {
                entries.push((k, State::Refused));
                continue;
            }
            let state = match cells.name(sheet.as_ref(), &written) {
                None => State::Missing,
                Some(text) => match parser::parse(&text) {
                    Err(_) => State::Refused,
                    Ok(formula) => {
                        queue.extend(distinct_names_in(&formula.expr));
                        State::Body {
                            relative: relative(&formula.expr),
                            formula: Box::new(formula),
                        }
                    }
                },
            };
            entries.push((k, state));
        }
        let mut names = Names {
            entries,
            by_key,
            forms: Vec::new(),
        };
        names.bound();
        names
    }

    /// Refuses each name on a cycle of names or heading a chain longer than
    /// [`MAX_DEPTH`], then finds each name's form in an array place. The
    /// cycles are the strongly connected components (Tarjan's method), read
    /// with a stack of its own, not recursion; a component is found after
    /// every component it reaches, so heights and forms are found in that
    /// order.
    fn bound(&mut self) {
        let n = self.entries.len();
        let children: Vec<Vec<usize>> = self
            .entries
            .iter()
            .map(|(_, state)| match state {
                State::Body { formula, .. } => distinct_names_in(&formula.expr)
                    .iter()
                    .filter_map(|(s, w)| self.index(s.as_ref(), w))
                    .collect(),
                _ => Vec::new(),
            })
            .collect();
        let mut order: Vec<usize> = Vec::with_capacity(n);
        let mut cycle = vec![false; n];
        let mut index: Vec<Option<usize>> = vec![None; n];
        let mut low = vec![0usize; n];
        let mut on = vec![false; n];
        let mut held: Vec<usize> = Vec::new();
        let mut counter = 0;
        for start in 0..n {
            if index[start].is_some() {
                continue;
            }
            index[start] = Some(counter);
            low[start] = counter;
            counter += 1;
            held.push(start);
            on[start] = true;
            let mut stack: Vec<(usize, usize)> = vec![(start, 0)];
            while let Some(top) = stack.last_mut() {
                let (v, next) = *top;
                if let Some(&w) = children[v].get(next) {
                    top.1 += 1;
                    match index[w] {
                        None => {
                            index[w] = Some(counter);
                            low[w] = counter;
                            counter += 1;
                            held.push(w);
                            on[w] = true;
                            stack.push((w, 0));
                        }
                        Some(i) if on[w] => low[v] = low[v].min(i),
                        Some(_) => {}
                    }
                    continue;
                }
                stack.pop();
                if let Some(&(u, _)) = stack.last() {
                    low[u] = low[u].min(low[v]);
                }
                if Some(low[v]) == index[v] {
                    let mut component = Vec::new();
                    while let Some(w) = held.pop() {
                        on[w] = false;
                        component.push(w);
                        if w == v {
                            break;
                        }
                    }
                    let on_cycle = component.len() > 1 || children[v].contains(&v);
                    for &w in &component {
                        cycle[w] = on_cycle;
                        order.push(w);
                    }
                }
            }
        }
        // Heights, each name after the names it reaches.
        let mut height = vec![0usize; n];
        for &v in &order {
            if cycle[v] {
                continue;
            }
            let below = children[v]
                .iter()
                .filter(|&&w| !cycle[w] && height[w] <= MAX_DEPTH)
                .map(|&w| height[w])
                .max()
                .unwrap_or(0);
            height[v] = match self.entries[v].1 {
                State::Body { .. } => below + 1,
                _ => 0,
            };
        }
        for (v, (_, state)) in self.entries.iter_mut().enumerate() {
            if cycle[v] || height[v] > MAX_DEPTH {
                *state = State::Refused;
            }
        }
        // Forms, in the same order: a name the caller does not give is
        // admitted (#NAME? or a table's data) and may give an area; a
        // refused name is refused when reached.
        let mut forms: Vec<(bool, bool)> = self
            .entries
            .iter()
            .map(|(_, state)| match state {
                State::Missing => (true, false),
                _ => (true, true),
            })
            .collect();
        for &v in &order {
            if let State::Body { formula, .. } = &self.entries[v].1 {
                let lookup = |s: Option<&Sheet>, w: &str| {
                    self.index(s, w).map_or((true, true), |i| forms[i])
                };
                let form = (
                    super::read_as_array(&formula.expr, &lookup),
                    super::holds_no_reference(&formula.expr, &lookup),
                );
                forms[v] = form;
            }
        }
        self.forms = forms;
    }

    fn index(&self, sheet: Option<&Sheet>, name: &str) -> Option<usize> {
        self.by_key.get(&key(sheet, name)).copied()
    }

    /// A name's form in a place Excel reads as an array: (admitted there,
    /// holds no reference); a name not asked is refused when reached, and
    /// passes here.
    pub(crate) fn form(&self, sheet: Option<&Sheet>, name: &str) -> (bool, bool) {
        self.index(sheet, name)
            .map_or((true, true), |i| self.forms[i])
    }

    /// What a name gives; `None` for a name not asked (not expected).
    pub(crate) fn get(&self, sheet: Option<&Sheet>, name: &str) -> Option<&State> {
        self.index(sheet, name).map(|i| &self.entries[i].1)
    }
}

#[cfg(test)]
mod tests;
