//! Tests of `PMT` and `SLOPE` (`specs/0064`, "Text and the rest (P2)", and
//! planning's ruling F 8). No corpus is read.

use crate::eval::Class;
use crate::eval::tests::{Grid, NA, V, eval_in, refused, show};
use crate::value::{ErrorValue, Value};

const NUM: &str = "#NUM!";
const DIV0: &str = "#DIV/0!";

/// A1:A3 1, 2, 3; B1:B3 2, 4, 6; C1:C3 5, 5, 5; A5 "x", B5 #DIV/0!; D1 to
/// F1 2, 4, 6 (a row); G1:G4 1, "x", 2, TRUE; H1:H4 2, 3, 4, 5; A7 empty.
fn n(text: &str) -> String {
    let mut grid = Grid::default();
    for (row, (a, b)) in [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)].into_iter().enumerate() {
        let row = row as u32 + 1;
        grid = grid
            .with("", row, 1, Value::Number(a))
            .with("", row, 2, Value::Number(b))
            .with("", row, 3, Value::Number(5.0))
            .with("", 1, row + 3, Value::Number(b));
    }
    grid = grid
        .with("", 5, 1, Value::Text("x".into()))
        .with("", 5, 2, Value::Error(ErrorValue::Div0))
        .with("", 1, 7, Value::Number(1.0))
        .with("", 2, 7, Value::Text("x".into()))
        .with("", 3, 7, Value::Number(2.0))
        .with("", 4, 7, Value::Boolean(true));
    for row in 1..=4 {
        grid = grid.with("", row, 8, Value::Number(f64::from(row) + 1.0));
    }
    match eval_in(&mut grid, text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    }
}

#[test]
fn pmt_pays_present_down_to_future() {
    assert_eq!(n("PMT(0.1,3,100)"), "-40.2114803625377");
    assert_eq!(n("PMT(0.1,3,100,0,1)"), "-36.5558912386707");
    // A type other than 0 is 1 (choice 2).
    assert_eq!(n("PMT(0.1,3,100,,2)"), "-36.5558912386707");
    assert_eq!(n("PMT(0.1,3,100,A7,A7)"), "-40.2114803625377");
    // A rate of 0 has its own formula.
    assert_eq!(n("PMT(0,4,100)"), "-25");
    assert_eq!(n("PMT(0,4,100,20)"), "-30");
    assert_eq!(n("PMT(0,4,100,20,1)"), "-30");
    // No periods (choice 1).
    assert_eq!(n("PMT(0.1,0,100)"), NUM);
    assert_eq!(n("PMT(0,0,100)"), NUM);
    assert_eq!(n("PMT(1E300,2,1E300)"), NUM);
}

#[test]
fn pmt_reads_its_arguments_as_arithmetic_does() {
    assert_eq!(n("PMT(\"0\",\"4\",100)"), "-25");
    assert_eq!(n("PMT(0,TRUE,100)"), "-100");
    assert_eq!(n("PMT(A5,1,1)"), V);
    assert_eq!(n("PMT(NA(),B5,1)"), NA);
    assert_eq!(n("PMT(0,B5,NA())"), DIV0);
    assert_eq!(n("PMT(0,1,\"1/2/2020\")"), "refused date_text_not_read");
}

#[test]
fn slope_reads_pairs() {
    assert_eq!(n("SLOPE(A1:A3,B1:B3)"), "0.5");
    assert_eq!(n("SLOPE(B1:B3,A1:A3)"), "2");
    // A pair with a text, a boolean or an empty cell is skipped.
    assert_eq!(n("SLOPE(G1:G4,H1:H4)"), "0.5");
    assert_eq!(n("SLOPE(A1:A4,B1:B4)"), "0.5");
    assert_eq!(n("SLOPE(A2:A4,B1:B3)"), "0.5");
    // Different numbers of cells.
    assert_eq!(n("SLOPE(A1:A3,B1:B4)"), NA);
    // No variance, and no pair.
    assert_eq!(n("SLOPE(A1:A3,C1:C3)"), DIV0);
    assert_eq!(n("SLOPE(A7:A9,B1:B3)"), DIV0);
    assert_eq!(n("SLOPE(1,2)"), DIV0);
    // An error by place, ys first.
    assert_eq!(n("SLOPE(A4:A5,B4:B5)"), DIV0);
    assert_eq!(n("SLOPE(B4:B5,A4:A5)"), DIV0);
    // Shapes that differ with as many cells pair by place (choice 3).
    assert_eq!(n("SLOPE(A1:A3,D1:F1)"), "0.5");
}

#[test]
fn slope_takes_both_arguments_as_arrays() {
    for text in ["SLOPE(A1:A3*2,B1:B3)", "SLOPE(A1:A3,ABS(B1:B3))"] {
        let r = refused(text);
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
        assert_eq!(r.function.as_deref(), Some("SLOPE"));
    }
    assert_eq!(n("SLOPE((A1:A3),B1:B3)"), "0.5");
}
