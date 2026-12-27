//! Tests of `CONCAT` and `TEXTJOIN` (`specs/0074`, "Logic, text, by
//! criteria, lookup and information (P2)", and ruling H): each argument
//! rule, each choice and the limit at and past its boundary. No corpus is
//! read.

use crate::eval::tests::{Grid, V, eval_in, show};
use crate::eval::{Class, Value};
use crate::value::ErrorValue;

/// A1:B3 = "a", "b"; empty, 2; TRUE, ""; C1 = #DIV/0!; D1:D3 = "-", empty,
/// "+"; E1 = #N/A.
fn grid() -> Grid {
    let t = |s: &str| Value::Text(s.into());
    Grid::default()
        .with("", 1, 1, t("a"))
        .with("", 1, 2, t("b"))
        .with("", 2, 2, Value::Number(2.0))
        .with("", 3, 1, Value::Boolean(true))
        .with("", 3, 2, t(""))
        .with("", 1, 3, Value::Error(ErrorValue::Div0))
        .with("", 1, 4, t("-"))
        .with("", 3, 4, t("+"))
        .with("", 1, 5, Value::Error(ErrorValue::NA))
}

fn g(text: &str) -> String {
    match eval_in(&mut grid(), text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    }
}

fn q(text: &str) -> String {
    format!("{text:?}")
}

const D0: &str = "#DIV/0!";

#[test]
fn concat_joins_values_and_areas_row_by_row() {
    assert_eq!(g("_xlfn.CONCAT(\"x\",1.5,TRUE)"), q("x1.5TRUE"));
    assert_eq!(g("_xlfn.CONCAT(A1:B3)"), q("ab2TRUE"));
    assert_eq!(g("_xlfn.CONCAT(A:B)"), q("ab2TRUE"));
    assert_eq!(g("_xlfn.CONCAT(A2)"), q(""));
    assert_eq!(g("_xlfn.CONCAT(\"x\",,\"y\")"), q("xy"));
    // The first error in reading order.
    assert_eq!(g("_xlfn.CONCAT(A1,C1,E1)"), D0);
    assert_eq!(g("_xlfn.CONCAT(E1,C1)"), "#N/A");
    assert_eq!(g("_xlfn.CONCAT(A1:C3)"), D0);
}

#[test]
fn concat_past_the_limit_is_value() {
    assert_eq!(g("LEN(_xlfn.CONCAT(REPT(\"x\",32766),\"y\"))"), "32767");
    assert_eq!(g("_xlfn.CONCAT(REPT(\"x\",32767),\"y\")"), V);
    // Units of UTF-16, and an error after the limit is not seen.
    assert_eq!(g("_xlfn.CONCAT(REPT(\"x\",32766),\"\u{1F600}\")"), V);
    assert_eq!(g("_xlfn.CONCAT(REPT(\"x\",32767),\"y\",E1)"), V);
}

#[test]
fn an_expression_over_an_area_gives_one_cell() {
    // Ruling H 5: SUM's rule, implicit intersection.
    for (row, expected) in [(1, q("ax")), (2, q("x")), (9, V.to_string())] {
        let mut grid = grid().at(row, 8);
        for call in [
            "_xlfn.CONCAT(A1:A3&\"x\")",
            "_xlfn.TEXTJOIN(\",\",TRUE,A1:A3&\"x\")",
        ] {
            assert_eq!(show(&eval_in(&mut grid, call).unwrap()), expected, "{call}");
        }
    }
}

#[test]
fn textjoin_ignores_empty_items_or_counts_them() {
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",TRUE,A1:B3)"), q("a,b,2,TRUE"));
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",FALSE,A1:B3)"), q("a,b,,2,TRUE,"));
    // Written empty it is FALSE; read as a logical.
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",,A1:B3)"), q("a,b,,2,TRUE,"));
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",3,A1:B3)"), q("a,b,2,TRUE"));
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",\"no\",A1:B3)"), V);
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",FALSE,\"x\",,\"y\")"), q("x,,y"));
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",TRUE,\"x\",,\"y\")"), q("x,y"));
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",TRUE,A2,B3)"), q(""));
    assert_eq!(g("_xlfn.TEXTJOIN(,TRUE,A1,B1)"), q("ab"));
    assert_eq!(g("_xlfn.TEXTJOIN(0,TRUE,A1,B1)"), q("a0b"));
}

#[test]
fn an_area_of_delimiters_is_used_in_turn() {
    // D1:D3 is "-", "", "+".
    let call = |ignore: &str, items: &str| g(&format!("_xlfn.TEXTJOIN(D1:D3,{ignore},{items})"));
    assert_eq!(call("TRUE", "1,2,3,4,5,6"), q("1-23+4-56"));
    // Not spent on an item that is skipped; spent on an empty one counted.
    assert_eq!(call("TRUE", "1,A2,2,3,4"), q("1-23+4"));
    assert_eq!(call("FALSE", "1,A2,2,3,4"), q("1-2+3-4"));
    // Across and down: row by row.
    assert_eq!(g("_xlfn.TEXTJOIN(A1:B2,TRUE,1,2,3,4,5,6)"), q("1a2b3425a6"));
    // The empty cells past those in use are delimiters of the cycle.
    assert_eq!(
        g("_xlfn.TEXTJOIN(D1:D5,TRUE,1,2,3,4,5,6,7)"),
        q("1-23+456-7")
    );
}

#[test]
fn textjoins_errors() {
    assert_eq!(g("_xlfn.TEXTJOIN(C1,E1,A1)"), "#N/A");
    assert_eq!(g("_xlfn.TEXTJOIN(1/0,E1,A1)"), D0);
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",TRUE,A1,C1,E1)"), D0);
    // An error among the delimiters counts when it is reached.
    assert_eq!(g("_xlfn.TEXTJOIN(D1:E1,TRUE,1,2)"), q("1-2"));
    assert_eq!(g("_xlfn.TEXTJOIN(D1:E1,TRUE,1,2,3)"), "#N/A");
}

#[test]
fn empty_cells_past_those_in_use_are_counted_not_read() {
    // Ten rows of A, three in use: "a", "", TRUE, and seven more.
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",FALSE,A1:A10)"), q("a,,TRUE,,,,,,,"));
    // Two columns past the last in use (E), on each of the three rows.
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",FALSE,D2:G3)"), q(",,,,+,,,"));
    // A whole column passes the limit, and at once.
    let mut grid = grid();
    let v = eval_in(&mut grid, "_xlfn.TEXTJOIN(\",\",FALSE,A:A)").unwrap();
    assert_eq!(show(&v), V);
    assert!(grid.asked.len() <= 3, "{}", grid.asked.len());
    // With no delimiter it adds nothing.
    assert_eq!(g("_xlfn.TEXTJOIN(\"\",FALSE,A:A)"), q("aTRUE"));
    assert_eq!(g("LEN(_xlfn.TEXTJOIN(\",\",FALSE,H1:H32768))"), "32767");
    assert_eq!(g("_xlfn.TEXTJOIN(\",\",FALSE,H1:H32769)"), V);
}

#[test]
fn the_argument_counts_and_a_refused_cell() {
    for text in [
        "_xlfn.CONCAT()",
        "_xlfn.TEXTJOIN(\",\",TRUE)",
        "_xlfn.TEXTJOIN()",
    ] {
        assert_eq!(g(text), "refused argument_count", "{text}");
    }
    let mut grid = Grid {
        refuse_sheet: Some("S".into()),
        ..Grid::default()
    };
    for text in ["_xlfn.CONCAT(S!A1:A2)", "_xlfn.TEXTJOIN(S!A1:A2,TRUE,1,2)"] {
        assert_eq!(
            eval_in(&mut grid, text).unwrap_err().class,
            Class::CellRefused,
            "{text}"
        );
    }
}
