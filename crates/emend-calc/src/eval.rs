//! The evaluator: a parsed formula and its precedents' values give the
//! formula's value (`specs/0062-calc-values-and-operators.md`, "Values and
//! operators (P2)", and planning's ruling G).
//!
//! [`evaluate`] reads a [`Formula`] that calls no function. Each cell the
//! formula reads is asked of the caller through [`Cells`]: part 2's caller
//! answers from the cached values, part 5's from the recalculation.
//!
//! # What evaluates
//!
//! - Literals: a number, a text (its quotes removed and a doubled quote
//!   made one), `TRUE` and `FALSE`, an error (a qualifier before it is
//!   ignored).
//! - A reference to one cell: the caller's value for it. A reference to
//!   another sheet or workbook is passed to the caller, who may refuse it.
//!   A reference whose sheet was deleted (`#REF!A1`) is `#REF!`.
//! - Parentheses; the prefix `+` and `-`; the percent `%`; `^`, `*`, `/`,
//!   `+`, `-`; `&`; `=`, `<>`, `<`, `<=`, `>`, `>=`. Coercion is
//!   [`crate::value`]'s.
//!
//! # Errors and order
//!
//! An operator's left operand is read and coerced first: if it is or gives
//! an error, that error is the result; else the right operand's. Division
//! by zero is `#DIV/0!`; a result that is NaN or infinite is `#NUM!`.
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each of these is a rule chosen here and named in the P2 stop report;
//! the corpus comparison of P3 tests them. [`crate::value`] lists its own.
//!
//! - `0^0` is `#NUM!`; `0` to a negative power is `#DIV/0!`; a negative
//!   number to a fractional power is `#NUM!`.
//! - The prefix `+` returns its operand unchanged, a text included, as
//!   Excel's `=+"a"` gives `a`; the prefix `-` coerces as arithmetic does.
//! - An operand's coercion error counts as its own: in `"a"+#N/A` the left
//!   operand gives `#VALUE!` first, and that is the result.
//! - A formula whose whole value is an empty cell's (`=A1`, `A1` empty)
//!   gives the number 0, as Excel shows it.
//! - A deleted sheet's reference (`#REF!A1`) is `#REF!`, the caller not
//!   asked.
//! - An error literal whose text is not one of the fifteen of
//!   [`ErrorValue`] is `#NAME?`. (The parser reads only the fifteen, so
//!   this is not expected to be reached.)
//! - A number literal too large for a double (`1E999`) is `#NUM!`.
//!
//! # Refusals
//!
//! What a later part gives meaning to is refused with a [`Refusal`]: its
//! [`Class`], a counted key, and the byte position of the token it was
//! found at. The first refusal in evaluation order is returned, with one
//! exception: a chain's range, union or intersection operator is refused
//! when the chain is reached, before any of its operands is read, so
//! `SUM(1) A1` is refused as `intersection_operator`, not `function`.
//!
//! # Limits
//!
//! [`evaluate`] does not recurse: the operands and operators waiting are on
//! stacks of its own on the heap, as the parser's are.

use std::cmp::Ordering;
use std::fmt;

use emend::refs::{Axis, Form, Qualifier, Sheets};

use crate::parser::{Binary, Expr, Formula, Prefix, Token};
use crate::value::{ErrorValue, MAX_TEXT, Value, compare};

/// The sheet a reference names, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Sheet {
    /// The external workbook's index, as the `1` of `[1]Data!A1`.
    pub workbook: Option<u32>,
    /// The sheet's name, its quotes removed and a doubled quote made one,
    /// the workbook's index not included; for a sheet range, both names
    /// and the `:` between them; empty when no sheet is named.
    pub name: String,
    /// One sheet, a sheet range, or no sheet.
    pub sheets: Sheets,
}

/// A cell a formula reads.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Cell {
    /// The sheet the reference names; `None` for the formula's own sheet.
    pub sheet: Option<Sheet>,
    /// The row, from 1.
    pub row: u32,
    /// The column, from 1 (`A`).
    pub column: u32,
}

/// The caller's cells.
pub trait Cells {
    /// The value of a cell the formula reads, or `None` to refuse it (as a
    /// cell of another workbook the caller cannot read). An empty cell is
    /// [`Value::Empty`].
    fn value(&mut self, cell: &Cell) -> Option<Value>;
}

/// Why a formula was not evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Class {
    /// A function call.
    Function,
    /// A defined name.
    Name,
    /// A structured (table) reference.
    Table,
    /// An array constant.
    Array,
    /// An area, whole columns or whole rows where one value is needed.
    Area,
    /// The range operator `:` between two operands.
    RangeOperator,
    /// The union operator `,`.
    UnionOperator,
    /// The intersection operator (whitespace between two operands).
    IntersectionOperator,
    /// The caller refused a cell.
    CellRefused,
}

impl Class {
    /// Every class, in order.
    pub const ALL: [Class; 9] = [
        Class::Function,
        Class::Name,
        Class::Table,
        Class::Array,
        Class::Area,
        Class::RangeOperator,
        Class::UnionOperator,
        Class::IntersectionOperator,
        Class::CellRefused,
    ];

    /// The class's fixed key, lower case with `_`, as a count prints it.
    pub fn key(self) -> &'static str {
        match self {
            Class::Function => "function",
            Class::Name => "name",
            Class::Table => "table",
            Class::Array => "array",
            Class::Area => "area",
            Class::RangeOperator => "range_operator",
            Class::UnionOperator => "union_operator",
            Class::IntersectionOperator => "intersection_operator",
            Class::CellRefused => "cell_refused",
        }
    }
}

/// A formula [`evaluate`] refused: why, and where.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Refusal {
    /// Why.
    pub class: Class,
    /// The byte offset in the formula's text of the token it was found at.
    pub at: usize,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a formula was not evaluated ({}) at byte {}",
            self.class.key(),
            self.at
        )
    }
}

impl std::error::Error for Refusal {}

/// What waits to be done.
enum Task<'a> {
    /// Evaluate an expression and push its value.
    Eval(&'a Expr),
    /// Apply prefix operators, the last written first, to the top value.
    Prefix(&'a [(Token, Prefix)]),
    /// Divide the top value by 100 this many times.
    Percent(usize),
    /// Apply a binary operator to the two top values.
    Binary(Binary),
}

/// A formula's value, its cells read through `cells`.
///
/// # Errors
///
/// A [`Refusal`] for what this part does not evaluate, or a cell the
/// caller refused.
pub fn evaluate<C: Cells + ?Sized>(formula: &Formula, cells: &mut C) -> Result<Value, Refusal> {
    let mut tasks = vec![Task::Eval(&formula.expr)];
    let mut values: Vec<Value> = Vec::new();
    while let Some(task) = tasks.pop() {
        match task {
            Task::Eval(expr) => eval_one(expr, cells, &mut tasks, &mut values)?,
            Task::Prefix(ops) => {
                let mut v = values.pop().unwrap_or(Value::Empty);
                for (_, op) in ops.iter().rev() {
                    v = prefix(*op, v);
                }
                values.push(v);
            }
            Task::Percent(n) => {
                let v = values.pop().unwrap_or(Value::Empty);
                let mut out = v.to_number().map_or_else(Value::Error, Value::number);
                for _ in 0..n {
                    out = match out {
                        Value::Number(x) => Value::number(x / 100.0),
                        other => other,
                    };
                }
                values.push(out);
            }
            Task::Binary(kind) => {
                let right = values.pop().unwrap_or(Value::Empty);
                let left = values.pop().unwrap_or(Value::Empty);
                values.push(binary(kind, &left, &right));
            }
        }
    }
    Ok(match values.pop().unwrap_or(Value::Empty) {
        Value::Empty => Value::Number(0.0),
        v => v,
    })
}

fn refuse(class: Class, at: usize) -> Refusal {
    Refusal { class, at }
}

/// One expression: a leaf's value is pushed; an operator's work is pushed
/// on the task stack.
fn eval_one<'a, C: Cells + ?Sized>(
    expr: &'a Expr,
    cells: &mut C,
    tasks: &mut Vec<Task<'a>>,
    values: &mut Vec<Value>,
) -> Result<(), Refusal> {
    match expr {
        Expr::Number(t) => values.push(
            t.text
                .parse::<f64>()
                .map_or(Value::Error(ErrorValue::Num), Value::number),
        ),
        Expr::Text(t) => values.push(Value::Text(unquote_text(&t.text))),
        Expr::Boolean(t) => values.push(Value::Boolean(t.text.eq_ignore_ascii_case("TRUE"))),
        Expr::Error { token, qualifier } => {
            let own = own_text(token, qualifier.as_ref());
            values.push(Value::Error(
                ErrorValue::from_text(own).unwrap_or(ErrorValue::Name),
            ));
        }
        Expr::Reference {
            token,
            reference,
            qualifier,
        } => {
            if reference.form != Form::Cell {
                return Err(refuse(Class::Area, token.at));
            }
            if qualifier
                .as_ref()
                .is_some_and(|q| q.sheets == Sheets::Deleted)
            {
                values.push(Value::Error(ErrorValue::Ref));
                return Ok(());
            }
            let index = |axis| {
                reference
                    .components
                    .iter()
                    .find(|c| c.axis == axis)
                    .map_or(0, |c| c.index)
            };
            let cell = Cell {
                sheet: qualifier.as_ref().map(|q| sheet_of(token, q)),
                row: index(Axis::Row),
                column: index(Axis::Column),
            };
            match cells.value(&cell) {
                Some(Value::Number(n)) => values.push(Value::number(n)),
                Some(v) => values.push(v),
                None => return Err(refuse(Class::CellRefused, token.at)),
            }
        }
        Expr::Structured { token, .. } => return Err(refuse(Class::Table, token.at)),
        Expr::Name { token, .. } => return Err(refuse(Class::Name, token.at)),
        Expr::Call { name, .. } => return Err(refuse(Class::Function, name.at)),
        Expr::Array(array) => return Err(refuse(Class::Array, array.open.at)),
        Expr::Group { inner, .. } => tasks.push(Task::Eval(inner)),
        Expr::Prefix { ops, operand } => {
            tasks.push(Task::Prefix(ops));
            tasks.push(Task::Eval(operand));
        }
        Expr::Percent { operand, ops } => {
            tasks.push(Task::Percent(ops.len()));
            tasks.push(Task::Eval(operand));
        }
        Expr::Chain { first, steps } => {
            for step in steps {
                let class = match step.kind {
                    Binary::Range => Some(Class::RangeOperator),
                    Binary::Union => Some(Class::UnionOperator),
                    Binary::Intersection => Some(Class::IntersectionOperator),
                    _ => None,
                };
                if let Some(class) = class {
                    return Err(refuse(class, step.op.at));
                }
            }
            for step in steps.iter().rev() {
                tasks.push(Task::Binary(step.kind));
                tasks.push(Task::Eval(&step.right));
            }
            tasks.push(Task::Eval(first));
        }
    }
    Ok(())
}

/// A text literal's value: the quotes removed, a doubled quote made one.
fn unquote_text(text: &str) -> String {
    let inner = text
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(text);
    inner.replace("\"\"", "\"")
}

/// A token's own text, after its qualifier and `!`.
fn own_text<'t>(token: &'t Token, qualifier: Option<&Qualifier>) -> &'t str {
    match qualifier {
        Some(q) => {
            let after = q.range.end.saturating_sub(token.at) + 1;
            token.text.get(after..).unwrap_or(&token.text)
        }
        None => &token.text,
    }
}

/// The sheet a qualifier names, read from the token's text.
fn sheet_of(token: &Token, q: &Qualifier) -> Sheet {
    let start = q.range.start.saturating_sub(token.at);
    let end = q.range.end.saturating_sub(token.at);
    let mut text = token.text.get(start..end).unwrap_or("");
    if q.quoted {
        text = text
            .strip_prefix('\'')
            .and_then(|t| t.strip_suffix('\''))
            .unwrap_or(text);
    }
    if q.workbook.is_some()
        && text.starts_with('[')
        && let Some(close) = text.find(']')
    {
        text = &text[close + 1..];
    }
    let name = if q.quoted {
        text.replace("''", "'")
    } else {
        text.to_string()
    };
    Sheet {
        workbook: q.workbook,
        name,
        sheets: q.sheets,
    }
}

/// A prefix operator on a value.
fn prefix(op: Prefix, v: Value) -> Value {
    match op {
        Prefix::Plus => v,
        Prefix::Minus => v
            .to_number()
            .map_or_else(Value::Error, |n| Value::number(-n)),
    }
}

/// A binary operator on two values (the range, union and intersection
/// operators are refused before they are reached).
fn binary(kind: Binary, left: &Value, right: &Value) -> Value {
    match kind {
        Binary::Concatenate => match (left.to_text(), right.to_text()) {
            (Err(e), _) | (_, Err(e)) => Value::Error(e),
            (Ok(mut l), Ok(r)) => {
                l.push_str(&r);
                if l.encode_utf16().count() > MAX_TEXT {
                    Value::Error(ErrorValue::Value)
                } else {
                    Value::Text(l)
                }
            }
        },
        Binary::Equal
        | Binary::NotEqual
        | Binary::Less
        | Binary::LessOrEqual
        | Binary::Greater
        | Binary::GreaterOrEqual => match compare(left, right) {
            Err(e) => Value::Error(e),
            Ok(o) => Value::Boolean(match kind {
                Binary::Equal => o == Ordering::Equal,
                Binary::NotEqual => o != Ordering::Equal,
                Binary::Less => o == Ordering::Less,
                Binary::LessOrEqual => o != Ordering::Greater,
                Binary::Greater => o == Ordering::Greater,
                _ => o != Ordering::Less,
            }),
        },
        _ => {
            let l = match left.to_number() {
                Ok(n) => n,
                Err(e) => return Value::Error(e),
            };
            let r = match right.to_number() {
                Ok(n) => n,
                Err(e) => return Value::Error(e),
            };
            arithmetic(kind, l, r)
        }
    }
}

/// `+ - * / ^` on two numbers.
fn arithmetic(kind: Binary, l: f64, r: f64) -> Value {
    match kind {
        Binary::Add => Value::number(l + r),
        Binary::Subtract => Value::number(l - r),
        Binary::Multiply => Value::number(l * r),
        Binary::Divide => {
            if r == 0.0 {
                Value::Error(ErrorValue::Div0)
            } else {
                Value::number(l / r)
            }
        }
        Binary::Power => {
            if l == 0.0 && r == 0.0 {
                Value::Error(ErrorValue::Num)
            } else if l == 0.0 && r < 0.0 {
                Value::Error(ErrorValue::Div0)
            } else {
                Value::number(l.powf(r))
            }
        }
        _ => Value::Error(ErrorValue::Value),
    }
}

#[cfg(test)]
mod tests;
