//! Tests of `MEDIAN`, `MODE`, `PERCENTILE` and `QUARTILE` (`specs/0068`,
//! "Logic, information, counting and statistics (P1)", and ruling A): each
//! function, its readers, each error and each rule the module documents as
//! chosen. No corpus is read.

use crate::eval::tests::{Grid, NA, V, ev, eval_in, refused, show};
use crate::eval::{Class, Value};
use crate::value::ErrorValue;

const NUM: &str = "#NUM!";
const DIV0: &str = "#DIV/0!";

/// A1:A6 = 3, 1, "x", TRUE, empty, 2; B1:B4 = 1, 2, 2, 1; C1:C3 = 7, #N/A,
/// 7; D1:D4 = 1, 2, 3, 4; E1:E3 = -0, 0, 5.
fn grid() -> Grid {
    let mut grid = Grid::default()
        .with("", 1, 1, Value::Number(3.0))
        .with("", 2, 1, Value::Number(1.0))
        .with("", 3, 1, Value::Text("x".into()))
        .with("", 4, 1, Value::Boolean(true))
        .with("", 6, 1, Value::Number(2.0))
        .with("", 1, 3, Value::Number(7.0))
        .with("", 2, 3, Value::Error(ErrorValue::NA))
        .with("", 3, 3, Value::Number(7.0))
        .with("", 1, 5, Value::Number(-0.0))
        .with("", 2, 5, Value::Number(0.0))
        .with("", 3, 5, Value::Number(5.0));
    for (row, b) in [1.0, 2.0, 2.0, 1.0].into_iter().enumerate() {
        let row = row as u32 + 1;
        grid =
            grid.with("", row, 2, Value::Number(b))
                .with("", row, 4, Value::Number(f64::from(row)));
    }
    grid
}

fn g(text: &str) -> String {
    match eval_in(&mut grid(), text) {
        Ok(v) => show(&v),
        Err(r) => panic!("{text:?}: {r:?}"),
    }
}

#[test]
fn median_takes_numbers_as_sum_does() {
    // A1:A6: 3, 1 and 2 are numbers.
    assert_eq!(g("MEDIAN(A1:A6)"), "2");
    assert_eq!(g("MEDIAN(D1:D4)"), "2.5");
    assert_eq!(g("MEDIAN(A3:A5)"), NUM);
    assert_eq!(g("MEDIAN(C1:C3)"), NA);
    // Written: 1, TRUE (1), "3"; a missing argument is 0 (chosen).
    assert_eq!(ev("MEDIAN(1,TRUE,\"3\",)"), "1");
    assert_eq!(ev("MEDIAN(\"x\")"), V);
}

#[test]
fn mode_gives_the_first_most_frequent() {
    // 1 and 2 are each taken twice; 1 is read first.
    assert_eq!(g("MODE(B1:B4)"), "1");
    assert_eq!(ev("MODE(2,1,1,2)"), "2");
    assert_eq!(ev("MODE(3,1,1,2,2,2)"), "2");
    // None repeats, or no number.
    assert_eq!(g("MODE(D1:D4)"), NA);
    assert_eq!(g("MODE(A3:A5)"), NA);
    // An error is the result.
    assert_eq!(g("MODE(C1:C3)"), NA);
    assert_eq!(g("MODE(B1:B4,1/0)"), DIV0);
    // Chosen: compared exactly; -0 and 0 are one number.
    assert_eq!(g("MODE(E1:E3)"), "0");
    assert_eq!(ev("MODE(0.1+0.2,0.3,0.3)"), "0.3");
    assert_eq!(ev("MODE(1,TRUE)"), "1");
}

#[test]
fn mode_refuses_a_missing_argument_where_median_takes_0() {
    // specs/0071 ruling K 1.
    assert_eq!(ev("MODE(0,,1)"), V);
    assert_eq!(ev("MODE(1,,1)"), V);
    assert_eq!(ev("MODE(1,1,)"), V);
    // The first in reading order: an error before it, then one after it.
    assert_eq!(ev("MODE(1/0,)"), DIV0);
    assert_eq!(ev("MODE(,1/0)"), V);
    assert_eq!(ev("MEDIAN(2,,4)"), "2");
    // An empty value a function gives is still 0 (A5 is empty).
    assert_eq!(g("MODE(IFERROR(A5,1),0)"), "0");
}

#[test]
fn percentile_interpolates_as_excels_inclusive_form() {
    assert_eq!(g("PERCENTILE(D1:D4,0)"), "1");
    assert_eq!(g("PERCENTILE(D1:D4,1)"), "4");
    assert_eq!(g("PERCENTILE(D1:D4,0.5)"), "2.5");
    assert_eq!(g("PERCENTILE(D1:D4,0.25)"), "1.75");
    assert_eq!(g("PERCENTILE(A1:A6,0.5)"), "2");
    assert_eq!(ev("PERCENTILE(7,0.3)"), "7");
    // k outside 0 to 1, or no number.
    assert_eq!(g("PERCENTILE(D1:D4,-0.1)"), NUM);
    assert_eq!(g("PERCENTILE(D1:D4,1.1)"), NUM);
    assert_eq!(g("PERCENTILE(A3:A5,0.5)"), NUM);
    // Chosen: k's error first, then the array's, then k's range.
    assert_eq!(g("PERCENTILE(C1:C3,1/0)"), DIV0);
    assert_eq!(g("PERCENTILE(C1:C3,0.5)"), NA);
    assert_eq!(g("PERCENTILE(C1:C3,2)"), NA);
    assert_eq!(ev("PERCENTILE(1,\"x\")"), V);
}

#[test]
fn quartile_truncates_its_quart() {
    assert_eq!(g("QUARTILE(D1:D4,0)"), "1");
    assert_eq!(g("QUARTILE(D1:D4,1)"), "1.75");
    assert_eq!(g("QUARTILE(D1:D4,2)"), "2.5");
    assert_eq!(g("QUARTILE(D1:D4,3)"), "3.25");
    assert_eq!(g("QUARTILE(D1:D4,4)"), "4");
    assert_eq!(g("QUARTILE(D1:D4,1.9)"), "1.75");
    assert_eq!(g("QUARTILE(D1:D4,4.5)"), "4");
    assert_eq!(g("QUARTILE(D1:D4,-0.5)"), "1");
    assert_eq!(g("QUARTILE(D1:D4,-1)"), NUM);
    assert_eq!(g("QUARTILE(D1:D4,5)"), NUM);
    assert_eq!(g("QUARTILE(C1:C3,1)"), NA);
    assert_eq!(g("QUARTILE(C1:C3,1/0)"), DIV0);
}

#[test]
fn percentile_and_quartile_take_their_array_as_an_array() {
    for (text, name) in [
        ("PERCENTILE(D1:D4*1,0.5)", "PERCENTILE"),
        ("QUARTILE(ABS(D1:D4),1)", "QUARTILE"),
    ] {
        let r = refused(text);
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
        assert_eq!(r.function.as_deref(), Some(name));
    }
}

#[test]
fn mode_finds_a_repeat_only_when_numbers_that_print_alike_are_equal() {
    // specs/0068 ruling J 1: 0.1+0.2 and 0.3 print alike and are two
    // doubles. Compared exactly (the chosen rule), 1 is taken three times
    // and each of the others twice, so 1 is the mode; compared as equal,
    // the four would be one number taken four times. No tie either way.
    assert_eq!(ev("MODE(0.1+0.2,0.1+0.2,0.3,0.3,1,1,1)"), "1");
    // Read from cells the same.
    let mut grid = Grid::default()
        .with("", 1, 1, Value::Number(0.1 + 0.2))
        .with("", 2, 1, Value::Number(0.1 + 0.2))
        .with("", 3, 1, Value::Number(0.3))
        .with("", 4, 1, Value::Number(0.3))
        .with("", 5, 1, Value::Number(1.0))
        .with("", 6, 1, Value::Number(1.0))
        .with("", 7, 1, Value::Number(1.0));
    assert_eq!(show(&eval_in(&mut grid, "MODE(A1:A7)").unwrap()), "1");
}
