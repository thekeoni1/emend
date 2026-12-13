//! The criteria operands (`specs/0064`, planning's rulings G 5 and K 4):
//! for every formula cell of the corpus that calls a function by criteria
//! (`SUMIF`, `SUMIFS`, `COUNTIF`, `COUNTIFS`, `AVERAGEIF`; a shared
//! formula's member: its master's text moved to its place), each criterion
//! argument is evaluated from its precedents' cached values, as the
//! comparison evaluates a cell, and its value counted by kind. A text has
//! its operator (`<=`, `>=`, `<>`, `<`, `>`, `=`) taken off and what is
//! left is read as the evaluator reads a criterion's operand and as a date
//! text reader would:
//!
//! - `text.empty`: nothing is left;
//! - `text.number`: it reads as a number ([`text_to_number`]);
//! - `text.serial`: else it reads as a date ([`dates::text_to_date`] in
//!   the workbook's date system gives a serial);
//! - `text.not_read`: else the date reader refuses it as a text Excel may
//!   read as a date (`date_text_not_read`);
//! - `text.no_today`: else it is a day and a month name with no year and
//!   the workbook has no today (`today_not_given`; `specs/0065` ruling F,
//!   whose forms take today's year from the comparison's today);
//! - `text.no_date`: else.
//!
//! An operand that is not a text is `number`, `boolean`, `error` or
//! `empty` (a reference to an empty cell is the number 0 here, as the
//! evaluator gives a formula's value and as a criterion reads it); one the
//! evaluator refuses is `refused.<class>`, a cell whose text does not parse
//! `unparsed`, a member moved off the sheet `member_out_of_grid`, and an
//! argument left out `missing`.
//!
//! Keys of one workbook: `producer.<excel|other|absent>` once,
//! `criteria.cells.<producer>` per cell, and
//! `criteria.operand.<producer>.<kind>` per criterion argument. Counts
//! alone: nothing of an operand, a text, a value or an address is kept.

use emend_calc::eval::{self, dates};
use emend_calc::parser::{self, Expr};
use emend_calc::value::{Value, text_to_number};

use super::{Book, Caller, Candidate};
use crate::analyse::{Counts, add};
use crate::byfunction::PRODUCERS;

/// The functions by criteria.
const FUNCTIONS: [&str; 5] = ["SUMIF", "SUMIFS", "COUNTIF", "COUNTIFS", "AVERAGEIF"];

/// The kinds an operand is counted under, beside `refused.<class>`.
pub(crate) const KINDS: [&str; 13] = [
    "text.empty",
    "text.number",
    "text.serial",
    "text.not_read",
    "text.no_today",
    "text.no_date",
    "number",
    "boolean",
    "error",
    "empty",
    "unparsed",
    "member_out_of_grid",
    "missing",
];

/// Whether a text's survey counts show a call of a function by criteria.
pub(super) fn calls(counts: &Counts) -> bool {
    FUNCTIONS
        .iter()
        .any(|f| counts.get(&format!("function.{f}")).copied().unwrap_or(0) > 0)
}

/// The keys every printout holds, 0 included.
pub fn keys() -> Vec<String> {
    let mut keys = Vec::new();
    for p in PRODUCERS {
        keys.push(format!("producer.{p}"));
        keys.push(format!("criteria.cells.{p}"));
        keys.extend(KINDS.iter().map(|k| format!("criteria.operand.{p}.{k}")));
        keys.extend(
            eval::Class::ALL
                .iter()
                .map(|c| format!("criteria.operand.{p}.refused.{}", c.key())),
        );
    }
    keys
}

/// Whether an argument of a call of `name` (in upper case) is a criterion:
/// the second of `SUMIF`, `COUNTIF` and `AVERAGEIF`; the second, fourth
/// and so on of `COUNTIFS`; the third, fifth and so on of `SUMIFS`.
fn is_criterion(name: &str, index: usize) -> bool {
    match name {
        "SUMIF" | "COUNTIF" | "AVERAGEIF" => index == 1,
        "COUNTIFS" => !index.is_multiple_of(2),
        "SUMIFS" => index >= 2 && index.is_multiple_of(2),
        _ => false,
    }
}

/// A criterion text with its operator taken off.
fn operand(text: &str) -> &str {
    for op in ["<=", ">=", "<>", "<", ">", "="] {
        if let Some(rest) = text.strip_prefix(op) {
            return rest;
        }
    }
    text
}

/// The kind of a criterion text's operand.
fn text_kind(text: &str, epoch: eval::Epoch, today: Option<f64>) -> &'static str {
    let rest = operand(text);
    if rest.is_empty() {
        return "text.empty";
    }
    if text_to_number(rest).is_some() {
        return "text.number";
    }
    match dates::text_to_date(rest, epoch, today) {
        dates::DateText::Serial(_) => "text.serial",
        dates::DateText::NotRead => "text.not_read",
        dates::DateText::TodayNotGiven => "text.no_today",
        _ => "text.no_date",
    }
}

/// Each criterion argument of a formula: its text's byte range, or `None`
/// for an argument left out.
fn criteria(formula: &parser::Formula, text: &str) -> Vec<Option<(usize, usize)>> {
    let mut found = Vec::new();
    let mut stack = vec![&formula.expr];
    while let Some(expr) = stack.pop() {
        match expr {
            Expr::Call {
                name,
                qualifier,
                open,
                arguments,
                close,
            } => {
                let upper = name.text.to_ascii_uppercase();
                let mut start = open.at + open.text.len();
                for (i, argument) in arguments.iter().enumerate() {
                    let end = argument.comma.as_ref().map_or(close.at, |c| c.at);
                    if qualifier.is_none() && is_criterion(&upper, i) {
                        found.push(
                            argument
                                .value
                                .as_ref()
                                .map(|_| (start, end.min(text.len()))),
                        );
                    }
                    if let Some(value) = &argument.value {
                        stack.push(value);
                    }
                    start = end + 1;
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
    found
}

/// Counts one cell's criterion arguments.
pub(super) fn cell(c: &Candidate, producer: &str, values: &Book, counts: &mut Counts) {
    add(counts, &format!("criteria.cells.{producer}"), 1);
    let mut put = |kind: &str| add(counts, &format!("criteria.operand.{producer}.{kind}"), 1);
    let Some(text) = &c.text else {
        put("member_out_of_grid");
        return;
    };
    let Ok(formula) = parser::parse(text) else {
        put("unparsed");
        return;
    };
    for range in criteria(&formula, text) {
        let Some((start, end)) = range else {
            put("missing");
            continue;
        };
        let Some(Ok(argument)) = text.get(start..end).map(parser::parse) else {
            put("unparsed");
            continue;
        };
        let mut caller = Caller {
            book: values,
            own: &c.own,
            at: c.at,
            refused: None,
            magnitude: 0.0,
            formula_precedent: false,
            fewest: None,
            most: None,
        };
        let kind = match eval::evaluate(&argument, &mut caller) {
            Err(refusal) => format!("refused.{}", refusal.class.key()),
            Ok(Value::Text(t)) => text_kind(&t, values.epoch, values.today).to_string(),
            Ok(Value::Number(_)) => "number".to_string(),
            Ok(Value::Boolean(_)) => "boolean".to_string(),
            Ok(Value::Error(_)) => "error".to_string(),
            Ok(_) => "empty".to_string(),
        };
        put(&kind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_operator_is_taken_off_and_the_rest_read_by_kind() {
        let e = eval::Epoch::Y1900;
        assert_eq!(text_kind("", e, None), "text.empty");
        assert_eq!(text_kind("<>", e, None), "text.empty");
        assert_eq!(text_kind(">=5", e, None), "text.number");
        assert_eq!(text_kind("1.5", e, None), "text.number");
        assert_eq!(text_kind("<2020-01-15", e, None), "text.serial");
        assert_eq!(text_kind("15 Jan 2020", e, None), "text.serial");
        assert_eq!(text_kind("=1/2/2020", e, None), "text.not_read");
        assert_eq!(text_kind("ab*", e, None), "text.no_date");
        assert_eq!(text_kind("<>x", e, None), "text.no_date");
        // A day and a month name: today's year, or no today.
        assert_eq!(text_kind("<=1Jan", e, None), "text.no_today");
        assert_eq!(text_kind("<=1Jan", e, Some(43845.0)), "text.serial");
        assert_eq!(text_kind("Feb 30", e, Some(43845.0)), "text.not_read");
    }

    #[test]
    fn the_criterion_arguments_of_each_function() {
        let spans = |t: &str| {
            let f = parser::parse(t).expect("parse");
            let mut s: Vec<String> = criteria(&f, t)
                .into_iter()
                .map(|r| r.map_or("-".to_string(), |(a, b)| t[a..b].to_string()))
                .collect();
            s.sort();
            s
        };
        assert_eq!(spans("SUMIF(A:A,\">1\",B:B)"), ["\">1\""]);
        assert_eq!(spans("COUNTIF(A:A, C1)"), [" C1"]);
        assert_eq!(spans("AVERAGEIF(A:A,)"), ["-"]);
        assert_eq!(spans("COUNTIFS(A:A,1,B:B,\"x\")"), ["\"x\"", "1"]);
        assert_eq!(spans("SUMIFS(C:C,A:A,\"<\"&D1,B:B,2)"), ["\"<\"&D1", "2"]);
        assert_eq!(
            spans("1+SUM(COUNTIF(A1:A2,IF(B1,\"a\",\"b\")))"),
            ["IF(B1,\"a\",\"b\")"]
        );
        assert_eq!(spans("SUM(A1,\"x\")"), Vec::<String>::new());
    }
}
