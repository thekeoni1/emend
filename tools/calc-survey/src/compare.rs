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

use std::collections::HashMap;
use std::io::{Read, Seek};

use emend::cells::{CellKind, SharedStrings};
use emend::package::{Package, SheetKind};
use emend::refs::Sheets;
use emend_calc::eval::{self, Cell, Cells};
use emend_calc::parser::{self, Binary, Expr, Prefix};
use emend_calc::value::{ErrorValue, Value};

use crate::analyse::{Context, Counts, add};
use crate::book::{self, Step};

/// A cell's cached value as read, or why it does not read.
type Cached = Result<Value, &'static str>;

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
    keys.extend(
        eval::Class::ALL
            .iter()
            .map(|c| format!("refused.{}", c.key())),
    );
    keys
}

/// A cell's cached value, as `kind` and `value` give it.
fn cached(kind: CellKind, value: Option<&str>, sst: &SharedStrings) -> Cached {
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
struct Book {
    sheets: HashMap<String, SheetValues>,
}

/// One sheet's cached values by (row, column), each with whether the cell
/// holds a formula.
type SheetValues = HashMap<(u32, u32), (Cached, bool)>;

/// The caller of one formula: its own sheet, why a cell was refused, the
/// largest magnitude of a number it gave, and whether a cell it gave holds
/// a formula (ruling L 2).
struct Caller<'a> {
    book: &'a Book,
    own: &'a str,
    refused: Option<&'static str>,
    magnitude: f64,
    formula_precedent: bool,
}

impl Cells for Caller<'_> {
    fn value(&mut self, cell: &Cell) -> Option<Value> {
        let sheet = match &cell.sheet {
            None => self.own.to_string(),
            Some(s) if s.workbook.is_some() => return self.refuse("other_workbook"),
            Some(s) if s.sheets == Sheets::Range => return self.refuse("sheet_range"),
            Some(s) if s.sheets != Sheets::One => return self.refuse("no_sheet"),
            Some(s) => s.name.to_lowercase(),
        };
        let Some(cells) = self.book.sheets.get(&sheet) else {
            return self.refuse("unknown_sheet");
        };
        match cells.get(&(cell.row, cell.column)) {
            None => Some(Value::Empty),
            Some((Ok(v), is_formula)) => {
                self.formula_precedent |= *is_formula;
                if let Value::Number(n) = v {
                    self.magnitude = self.magnitude.max(n.abs());
                }
                Some(v.clone())
            }
            Some((Err(why), _)) => self.refuse(why),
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
fn kind_of(v: &Cached) -> &'static str {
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
            if c == x {
                add(counts, "agree.same_double", 1);
            } else if format!("{c:.14e}") == format!("{x:.14e}") {
                add(counts, "agree.digits_15", 1);
            } else {
                add(counts, "differ.number", 1);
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

/// Evaluates one formula text against the book's cached values and counts
/// the outcome.
fn one(text: &str, own: &str, cached_value: &Cached, values: &Book, counts: &mut Counts) {
    add(counts, "compare.read", 1);
    let Ok(formula) = parser::parse(text) else {
        add(counts, "compare.unparsed", 1);
        return;
    };
    let mut caller = Caller {
        book: values,
        own,
        refused: None,
        magnitude: 0.0,
        formula_precedent: false,
    };
    match eval::evaluate(&formula, &mut caller) {
        Err(refusal) => {
            add(counts, "compare.refused", 1);
            add(counts, &format!("refused.{}", refusal.class.key()), 1);
            if let Some(why) = caller.refused {
                add(counts, &format!("cell_refused.{why}"), 1);
            }
        }
        Ok(value) => {
            add(counts, "compare.evaluated", 1);
            let operands = Operands {
                magnitude: caller.magnitude,
                formula_precedent: caller.formula_precedent,
            };
            compare(&value, cached_value, &formula, &operands, counts);
        }
    }
}

/// The comparison's counts of one workbook. Any refusal of emend's reader
/// makes the whole workbook unreadable; nothing of the refusal is kept.
pub fn book<R: Read + Seek + 'static>(reader: R) -> Result<Counts, ()> {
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
    };
    // The plan.part2 formulas: (own sheet in lower case, text, cached).
    let mut part2: Vec<(String, String, Cached)> = Vec::new();
    for sheet in workbook
        .sheets
        .iter()
        .filter(|s| s.kind == SheetKind::Worksheet)
    {
        let own_upper = sheet.name.to_ascii_uppercase();
        let own = sheet.name.to_lowercase();
        let ctx = Context {
            own_sheet: &own_upper,
            defined: &defined,
        };
        let mut cells_of = HashMap::new();
        let cells = package.cells(&sheet.part).map_err(|_| ())?;
        for cell in cells {
            let cell = cell.map_err(|_| ())?;
            let value = cached(cell.kind, cell.value.as_deref(), &sst);
            if let Some(formula) = &cell.formula
                && let Step::Text(shape, facts) = book::step(formula, &ctx)
            {
                let key = book::cached_key(cell.kind, cell.value.as_deref());
                if book::plan_key(Some(facts.flags), shape, key) == "plan.part2" {
                    part2.push((own.clone(), formula.text.clone(), value.clone()));
                }
            }
            cells_of.insert(
                (cell.reference.row, cell.reference.col),
                (value, cell.formula.is_some()),
            );
        }
        values.sheets.entry(own).or_insert(cells_of);
    }
    let mut counts = Counts::new();
    for (own, text, value) in &part2 {
        one(text, own, value, &values, &mut counts);
    }
    Ok(counts)
}

#[cfg(test)]
mod tests;
