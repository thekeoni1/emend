//! Tests of the evaluator (`specs/0062`, "Values and operators (P2)", and
//! ruling G): one per operator and operand-kind pair, each coercion rule,
//! each error rule and each refusal class. No corpus is read.

use std::collections::HashMap;

use super::*;
use crate::parser::{MAX_DEPTH, parse};
use crate::value::general;

/// Cells by (sheet name, row, column); the formula's own sheet is "".
#[derive(Default)]
struct Grid {
    cells: HashMap<(String, u32, u32), Value>,
    asked: Vec<Cell>,
    refuse_sheet: Option<String>,
}

impl Grid {
    fn with(mut self, sheet: &str, row: u32, column: u32, v: Value) -> Grid {
        self.cells.insert((sheet.to_string(), row, column), v);
        self
    }
}

impl Cells for Grid {
    fn value(&mut self, cell: &Cell) -> Option<Value> {
        self.asked.push(cell.clone());
        let sheet = cell
            .sheet
            .as_ref()
            .map_or(String::new(), |s| s.name.clone());
        if self.refuse_sheet.as_ref() == Some(&sheet) {
            return None;
        }
        Some(
            self.cells
                .get(&(sheet, cell.row, cell.column))
                .cloned()
                .unwrap_or(Value::Empty),
        )
    }
}

fn show(v: &Value) -> String {
    match v {
        Value::Number(n) => general(*n),
        Value::Text(t) => format!("{t:?}"),
        Value::Boolean(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
        Value::Error(e) => e.text().to_string(),
        Value::Empty => "empty".to_string(),
    }
}

fn eval_in(grid: &mut Grid, text: &str) -> Result<Value, Refusal> {
    let f = parse(text).unwrap_or_else(|r| panic!("{text:?} refused by the parser: {r:?}"));
    evaluate(&f, grid)
}

fn ev(text: &str) -> String {
    show(&eval_in(&mut Grid::default(), text).unwrap_or_else(|r| panic!("{text:?}: {r:?}")))
}

fn refused(text: &str) -> Refusal {
    match eval_in(&mut Grid::default(), text) {
        Ok(v) => panic!("{text:?} evaluated to {}", show(&v)),
        Err(r) => r,
    }
}

/// The operand kinds: A1 on the left, B1 on the right. The error kind is
/// `#N/A` on the left and `#REF!` on the right, so the order shows.
const KINDS: [&str; 6] = [
    "number",
    "numeric_text",
    "other_text",
    "boolean",
    "empty",
    "error",
];

fn kind_value(kind: &str, left: bool) -> Value {
    match kind {
        "number" => Value::Number(6.0),
        "numeric_text" => Value::Text("3".into()),
        "other_text" => Value::Text("x".into()),
        "boolean" => Value::Boolean(true),
        "empty" => Value::Empty,
        _ => Value::Error(if left {
            ErrorValue::NA
        } else {
            ErrorValue::Ref
        }),
    }
}

/// Every pair of kinds through one operator, against a 6 by 6 table of
/// expected results, rows the left kind and columns the right.
fn table(op: &str, expected: [[&str; 6]; 6]) {
    for (i, l) in KINDS.iter().enumerate() {
        for (j, r) in KINDS.iter().enumerate() {
            let mut grid = Grid::default().with("", 1, 1, kind_value(l, true)).with(
                "",
                1,
                2,
                kind_value(r, false),
            );
            let text = format!("A1{op}B1");
            let got = show(&eval_in(&mut grid, &text).unwrap());
            assert_eq!(got, expected[i][j], "{l} {op} {r}");
        }
    }
}

const V: &str = "#VALUE!";
const NA: &str = "#N/A";
const RF: &str = "#REF!";

#[test]
fn add_for_every_pair_of_kinds() {
    table(
        "+",
        [
            ["12", "9", V, "7", "6", RF],
            ["9", "6", V, "4", "3", RF],
            [V, V, V, V, V, V],
            ["7", "4", V, "2", "1", RF],
            ["6", "3", V, "1", "0", RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn subtract_for_every_pair_of_kinds() {
    table(
        "-",
        [
            ["0", "3", V, "5", "6", RF],
            ["-3", "0", V, "2", "3", RF],
            [V, V, V, V, V, V],
            ["-5", "-2", V, "0", "1", RF],
            ["-6", "-3", V, "-1", "0", RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn multiply_for_every_pair_of_kinds() {
    table(
        "*",
        [
            ["36", "18", V, "6", "0", RF],
            ["18", "9", V, "3", "0", RF],
            [V, V, V, V, V, V],
            ["6", "3", V, "1", "0", RF],
            ["0", "0", V, "0", "0", RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn divide_for_every_pair_of_kinds() {
    const D: &str = "#DIV/0!";
    table(
        "/",
        [
            ["1", "2", V, "6", D, RF],
            ["0.5", "1", V, "3", D, RF],
            [V, V, V, V, V, V],
            ["0.166666666666667", "0.333333333333333", V, "1", D, RF],
            ["0", "0", V, "0", D, RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn power_for_every_pair_of_kinds() {
    const N: &str = "#NUM!";
    table(
        "^",
        [
            ["46656", "216", V, "6", "1", RF],
            ["729", "27", V, "3", "1", RF],
            [V, V, V, V, V, V],
            ["1", "1", V, "1", "1", RF],
            ["0", "0", V, "0", N, RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn concatenate_for_every_pair_of_kinds() {
    table(
        "&",
        [
            ["\"66\"", "\"63\"", "\"6x\"", "\"6TRUE\"", "\"6\"", RF],
            ["\"36\"", "\"33\"", "\"3x\"", "\"3TRUE\"", "\"3\"", RF],
            ["\"x6\"", "\"x3\"", "\"xx\"", "\"xTRUE\"", "\"x\"", RF],
            [
                "\"TRUE6\"",
                "\"TRUE3\"",
                "\"TRUEx\"",
                "\"TRUETRUE\"",
                "\"TRUE\"",
                RF,
            ],
            ["\"6\"", "\"3\"", "\"x\"", "\"TRUE\"", "\"\"", RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

const T: &str = "TRUE";
const F: &str = "FALSE";

#[test]
fn less_for_every_pair_of_kinds() {
    // Numbers before texts before booleans; no text is read as a number.
    table(
        "<",
        [
            [F, T, T, T, F, RF],
            [F, F, T, T, F, RF],
            [F, F, F, T, F, RF],
            [F, F, F, F, F, RF],
            [T, T, T, T, F, RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn equal_for_every_pair_of_kinds() {
    table(
        "=",
        [
            [T, F, F, F, F, RF],
            [F, T, F, F, F, RF],
            [F, F, T, F, F, RF],
            [F, F, F, T, F, RF],
            [F, F, F, F, T, RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn the_other_comparisons_for_every_pair_of_kinds() {
    // From `<` and `=`: each of the four others is a combination of them.
    for (i, l) in KINDS.iter().enumerate() {
        for (j, r) in KINDS.iter().enumerate() {
            let grid = || {
                Grid::default().with("", 1, 1, kind_value(l, true)).with(
                    "",
                    1,
                    2,
                    kind_value(r, false),
                )
            };
            let get = |op: &str| show(&eval_in(&mut grid(), &format!("A1{op}B1")).unwrap());
            let (lt, eq) = (get("<"), get("="));
            if i == 5 || j == 5 {
                for op in ["<>", "<=", ">", ">="] {
                    assert_eq!(get(op), lt, "{l} {op} {r}");
                }
                continue;
            }
            let b = |x: bool| if x { T } else { F }.to_string();
            let (lt, eq) = (lt == T, eq == T);
            assert_eq!(get("<>"), b(!eq), "{l} <> {r}");
            assert_eq!(get("<="), b(lt || eq), "{l} <= {r}");
            assert_eq!(get(">"), b(!lt && !eq), "{l} > {r}");
            assert_eq!(get(">="), b(!lt), "{l} >= {r}");
        }
    }
}

#[test]
fn prefix_and_percent_for_every_kind() {
    let expected: [(&str, &str, &str, &str); 6] = [
        // kind: -A1, +A1, A1%
        ("number", "-6", "6", "0.06"),
        ("numeric_text", "-3", "\"3\"", "0.03"),
        ("other_text", V, "\"x\"", V),
        ("boolean", "-1", "TRUE", "0.01"),
        ("empty", "0", "0", "0"),
        ("error", NA, NA, NA),
    ];
    for (kind, minus, plus, percent) in expected {
        for (text, want) in [("-A1", minus), ("+A1", plus), ("A1%", percent)] {
            let mut grid = Grid::default().with("", 1, 1, kind_value(kind, true));
            assert_eq!(
                show(&eval_in(&mut grid, text).unwrap()),
                want,
                "{text} {kind}"
            );
        }
    }
}

#[test]
fn literals() {
    assert_eq!(ev("1.5"), "1.5");
    assert_eq!(ev("1E3"), "1000");
    assert_eq!(ev("\"a\"\"b\""), "\"a\\\"b\"");
    assert_eq!(ev("\"\""), "\"\"");
    assert_eq!(ev("true"), "TRUE");
    assert_eq!(ev("FALSE"), "FALSE");
    for e in ErrorValue::ALL {
        assert_eq!(ev(e.text()), e.text());
        assert_eq!(ev(&e.text().to_lowercase()), e.text());
    }
    assert_eq!(ev("Data!#N/A"), "#N/A");
    assert_eq!(ev("'My data'!#div/0!"), "#DIV/0!");
}

#[test]
fn precedence_and_order() {
    assert_eq!(ev("1+2*3"), "7");
    assert_eq!(ev("(1+2)*3"), "9");
    assert_eq!(ev("-2^2"), "4");
    assert_eq!(ev("2^3^2"), "64");
    assert_eq!(ev("10-2-3"), "5");
    assert_eq!(ev("8/2/2"), "2");
    assert_eq!(ev("200%%"), "0.02");
    assert_eq!(ev("--1"), "1");
    assert_eq!(ev("-+-1"), "1");
    assert_eq!(ev("1&2+3"), "\"15\"");
    assert_eq!(ev("1+1=2"), "TRUE");
    assert_eq!(ev("\"b\">\"A\""), "TRUE");
    assert_eq!(ev("1<2=TRUE"), "TRUE");
}

#[test]
fn coercion_of_text_in_arithmetic() {
    assert_eq!(ev("\"1.5\"*2"), "3");
    assert_eq!(ev("\" 2 \"+1"), "3");
    assert_eq!(ev("\"50%\"*2"), "1");
    assert_eq!(ev("\"1E2\"+0"), "100");
    assert_eq!(ev("\"1,000\"+0"), V);
    assert_eq!(ev("\"\"+0"), V);
    assert_eq!(ev("-\"2\""), "-2");
    assert_eq!(ev("+\"a\""), "\"a\"");
    assert_eq!(ev("\"25\"%"), "0.25");
}

#[test]
fn coercion_of_booleans_and_empty() {
    assert_eq!(ev("TRUE+TRUE"), "2");
    assert_eq!(ev("FALSE*5"), "0");
    assert_eq!(ev("TRUE&\"\""), "\"TRUE\"");
    assert_eq!(ev("TRUE=1"), "FALSE");
    assert_eq!(ev("\"1\"=1"), "FALSE");
    // A formula whose value is an empty cell's shows 0.
    assert_eq!(ev("A1"), "0");
    assert_eq!(ev("A1&\"\""), "\"\"");
    assert_eq!(ev("A1=0"), "TRUE");
    assert_eq!(ev("A1=\"\""), "TRUE");
    assert_eq!(ev("A1=FALSE"), "TRUE");
}

#[test]
fn concatenation_prints_numbers_in_general_format() {
    assert_eq!(ev("1/3&\"\""), "\"0.333333333333333\"");
    assert_eq!(ev("0.1+0.2&\"\""), "\"0.3\"");
    assert_eq!(ev("1E15&\"\""), "\"1E+15\"");
    assert_eq!(ev("123456789012345&\"\""), "\"123456789012345\"");
    assert_eq!(ev("-0.000001&\"\""), "\"-0.000001\"");
    assert_eq!(ev("1.5E-10&\"\""), "\"1.5E-10\"");
}

#[test]
fn errors_pass_through_the_left_first() {
    assert_eq!(ev("#N/A+#REF!"), NA);
    assert_eq!(ev("1+#REF!"), RF);
    assert_eq!(ev("#N/A&#REF!"), NA);
    assert_eq!(ev("#N/A=#REF!"), NA);
    assert_eq!(ev("\"x\"+#N/A"), V);
    assert_eq!(ev("#N/A+\"x\""), NA);
    assert_eq!(ev("1/0+#N/A"), "#DIV/0!");
    assert_eq!(ev("-#NUM!"), "#NUM!");
    assert_eq!(ev("#NULL!%"), "#NULL!");
    assert_eq!(ev("(#SPILL!)"), "#SPILL!");
}

#[test]
fn arithmetic_errors() {
    assert_eq!(ev("1/0"), "#DIV/0!");
    assert_eq!(ev("0/0"), "#DIV/0!");
    assert_eq!(ev("1E308*10"), "#NUM!");
    assert_eq!(ev("-1E308-1E308"), "#NUM!");
    assert_eq!(ev("10^400"), "#NUM!");
    assert_eq!(ev("0^0"), "#NUM!");
    assert_eq!(ev("0^-1"), "#DIV/0!");
    assert_eq!(ev("(-8)^(1/3)"), "#NUM!");
    assert_eq!(ev("(-8)^3"), "-512");
    assert_eq!(ev("1E999"), "#NUM!");
}

#[test]
fn a_concatenation_longer_than_a_cell_holds_is_value() {
    let mut grid = Grid::default().with("", 1, 1, Value::Text("a".repeat(MAX_TEXT)));
    assert_eq!(
        show(&eval_in(&mut grid, "A1&\"\"").unwrap()),
        format!("{:?}", "a".repeat(MAX_TEXT))
    );
    assert_eq!(show(&eval_in(&mut grid, "A1&\"b\"").unwrap()), V);
}

#[test]
fn a_reference_asks_the_caller_for_its_cell() {
    let mut grid = Grid::default()
        .with("", 3, 2, Value::Number(5.0))
        .with("Data", 1, 1, Value::Number(7.0))
        .with("It's", 2, 1, Value::Number(11.0))
        .with("Jan:Mar", 1, 1, Value::Number(13.0));
    assert_eq!(show(&eval_in(&mut grid, "$B$3*2").unwrap()), "10");
    assert_eq!(
        grid.asked.last().unwrap(),
        &Cell {
            sheet: None,
            row: 3,
            column: 2
        }
    );
    assert_eq!(show(&eval_in(&mut grid, "data!A1").unwrap()), "0");
    assert_eq!(show(&eval_in(&mut grid, "Data!A1").unwrap()), "7");
    let sheet = grid.asked.last().unwrap().sheet.clone().unwrap();
    assert_eq!(
        (sheet.workbook, sheet.name.as_str(), sheet.sheets),
        (None, "Data", Sheets::One)
    );
    assert_eq!(show(&eval_in(&mut grid, "'It''s'!A2").unwrap()), "11");
    assert_eq!(show(&eval_in(&mut grid, "Jan:Mar!A1").unwrap()), "13");
    assert_eq!(
        grid.asked.last().unwrap().sheet.as_ref().unwrap().sheets,
        Sheets::Range
    );
    eval_in(&mut grid, "[1]Data!A1").unwrap();
    let sheet = grid.asked.last().unwrap().sheet.clone().unwrap();
    assert_eq!((sheet.workbook, sheet.name.as_str()), (Some(1), "Data"));
    eval_in(&mut grid, "'[2]My data'!C4").unwrap();
    let cell = grid.asked.last().unwrap().clone();
    let sheet = cell.sheet.unwrap();
    assert_eq!(
        (sheet.workbook, sheet.name.as_str(), cell.row, cell.column),
        (Some(2), "My data", 4, 3)
    );
}

#[test]
fn a_deleted_sheets_reference_is_ref_and_the_caller_is_not_asked() {
    let mut grid = Grid::default();
    assert_eq!(show(&eval_in(&mut grid, "#REF!A1+1").unwrap()), RF);
    assert!(grid.asked.is_empty());
}

#[test]
fn each_refusal_class() {
    let cases: &[(&str, Class, usize)] = &[
        ("1+SUM(1)", Class::Function, 2),
        ("1+Rate", Class::Name, 2),
        ("Table1[Amount]*2", Class::Table, 0),
        ("{1,2}", Class::Array, 0),
        ("A1:B2", Class::Area, 0),
        ("1+A:A", Class::Area, 2),
        ("2:2", Class::Area, 0),
        ("(A1):(B1)", Class::RangeOperator, 4),
        ("(A1,B1)", Class::UnionOperator, 3),
        ("A1 B1", Class::IntersectionOperator, 2),
    ];
    for (text, class, at) in cases {
        assert_eq!(
            refused(text),
            Refusal {
                class: *class,
                at: *at
            },
            "{text:?}"
        );
    }
    let mut grid = Grid {
        refuse_sheet: Some("Other".into()),
        ..Grid::default()
    };
    assert_eq!(
        eval_in(&mut grid, "1+Other!A1"),
        Err(Refusal {
            class: Class::CellRefused,
            at: 2
        })
    );
    let mut keys: Vec<&str> = Class::ALL.iter().map(|c| c.key()).collect();
    assert_eq!(keys.len(), 9);
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 9);
    assert_eq!(
        refused("SUM(1)").to_string(),
        "a formula was not evaluated (function) at byte 0"
    );
}

#[test]
fn the_first_refusal_in_evaluation_order_is_returned() {
    assert_eq!(refused("Rate+SUM(1)").class, Class::Name);
    assert_eq!(refused("1/0+SUM(1)").class, Class::Function);
}

#[test]
fn a_chains_range_union_or_intersection_is_refused_before_its_operands() {
    // specs/0062 ruling J 2: the operator is refused when the chain is
    // reached, before the function or name before it is read.
    assert_eq!(
        refused("SUM(1) A1"),
        Refusal {
            class: Class::IntersectionOperator,
            at: 6
        }
    );
    assert_eq!(refused("(Rate,A1)").class, Class::UnionOperator);
    assert_eq!(refused("(SUM(1):A1)").class, Class::RangeOperator);
}

#[test]
fn evaluation_needs_a_small_stack() {
    // As the parser's test: 64 KiB, the evaluator does not recurse.
    let run = || {
        let deep = format!("{}1{}", "(".repeat(MAX_DEPTH), ")".repeat(MAX_DEPTH));
        assert_eq!(ev(&deep), "1");
        let deep = format!("{}1{}", "-(".repeat(MAX_DEPTH), ")".repeat(MAX_DEPTH));
        assert_eq!(ev(&deep), "1");
        let chain = vec!["1"; 20_000].join("+");
        assert_eq!(ev(&chain), "20000");
        let mut grid = Grid::default().with("", 1, 1, Value::Number(2.0));
        let chain = vec!["-A1%"; 2000].join("^");
        eval_in(&mut grid, &chain).unwrap();
    };
    std::thread::Builder::new()
        .stack_size(64 * 1024)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}
