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
//!   names from it, itself counted, is longer, or when it reaches itself.
//!   A name whose text names a refused name is not refused for it until
//!   that name is reached.
//! - At most [`MAX_NAMES`] names are asked for one formula; past that each
//!   is refused.
//!
//! [`Class::Name`]: super::Class::Name

use emend::refs::Sheets;

use super::{Cells, Sheet, own_text, sheet_of};
use crate::parser::{self, Expr, Formula};

/// The most names a chain from one name holds, itself counted.
pub const MAX_DEPTH: usize = 16;

/// The most names asked of the caller for one formula.
pub const MAX_NAMES: usize = 4096;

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
        let mut queue = names_in(&formula.expr);
        let mut head = 0;
        while let Some((sheet, written)) = queue.get(head).cloned() {
            head += 1;
            let k = key(sheet.as_ref(), &written);
            if entries.iter().any(|(e, _)| *e == k) {
                continue;
            }
            if entries.len() >= MAX_NAMES {
                entries.push((k, State::Refused));
                continue;
            }
            let state = match cells.name(sheet.as_ref(), &written) {
                None => State::Missing,
                Some(text) => match parser::parse(&text) {
                    Err(_) => State::Refused,
                    Ok(formula) => {
                        queue.extend(names_in(&formula.expr));
                        State::Body {
                            relative: relative(&formula.expr),
                            formula: Box::new(formula),
                        }
                    }
                },
            };
            entries.push((k, state));
        }
        let mut names = Names { entries };
        names.bound();
        names
    }

    /// Refuses each name that reaches itself or heads a chain longer than
    /// [`MAX_DEPTH`]. Read with a stack of its own, not recursion.
    fn bound(&mut self) {
        let n = self.entries.len();
        let children: Vec<Vec<usize>> = self
            .entries
            .iter()
            .map(|(_, state)| match state {
                State::Body { formula, .. } => names_in(&formula.expr)
                    .iter()
                    .filter_map(|(s, w)| self.index(s.as_ref(), w))
                    .collect(),
                _ => Vec::new(),
            })
            .collect();
        // 0 not seen, 1 on the stack, 2 done.
        let mut seen = vec![0u8; n];
        let mut cycle = vec![false; n];
        let mut height = vec![0usize; n];
        for start in 0..n {
            if seen[start] != 0 {
                continue;
            }
            seen[start] = 1;
            let mut stack: Vec<(usize, usize)> = vec![(start, 0)];
            while let Some(top) = stack.last_mut() {
                let (v, next) = *top;
                if let Some(&w) = children[v].get(next) {
                    top.1 += 1;
                    match seen[w] {
                        0 => {
                            seen[w] = 1;
                            stack.push((w, 0));
                        }
                        1 => {
                            // Each name on the stack from w on reaches
                            // itself.
                            if let Some(from) = stack.iter().position(|(u, _)| *u == w) {
                                for (u, _) in &stack[from..] {
                                    cycle[*u] = true;
                                }
                            }
                        }
                        _ => {}
                    }
                    continue;
                }
                stack.pop();
                seen[v] = 2;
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
        }
        for (v, (_, state)) in self.entries.iter_mut().enumerate() {
            if cycle[v] || height[v] > MAX_DEPTH {
                *state = State::Refused;
            }
        }
    }

    fn index(&self, sheet: Option<&Sheet>, name: &str) -> Option<usize> {
        let k = key(sheet, name);
        self.entries.iter().position(|(e, _)| *e == k)
    }

    /// What a name gives; `None` for a name not asked (not expected).
    pub(crate) fn get(&self, sheet: Option<&Sheet>, name: &str) -> Option<&State> {
        self.index(sheet, name).map(|i| &self.entries[i].1)
    }
}

#[cfg(test)]
mod tests;
