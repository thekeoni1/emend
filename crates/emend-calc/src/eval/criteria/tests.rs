//! Tests of the five functions by criteria (`specs/0063`, "Aggregates
//! (P3)"): each criterion form, each comparison at, below and above its
//! value, wildcards, the shapes of the areas, and cells past those in
//! use. No corpus is read.

use super::*;
use crate::eval::tests::{Grid, NA, V, eval_in, show};

/// A1:A8 = 1, 2, "2", "apple", "Banana", TRUE, empty, "" (the empty text);
/// B1:B8 = 10, 20, 30, 40, 50, 60, 70, 80; C1:C2 = #N/A, 5.
fn grid() -> Grid {
    Grid::default()
        .with("", 1, 1, Value::Number(1.0))
        .with("", 2, 1, Value::Number(2.0))
        .with("", 3, 1, Value::Text("2".into()))
        .with("", 4, 1, Value::Text("apple".into()))
        .with("", 5, 1, Value::Text("Banana".into()))
        .with("", 6, 1, Value::Boolean(true))
        .with("", 8, 1, Value::Text(String::new()))
        .with("", 1, 2, Value::Number(10.0))
        .with("", 2, 2, Value::Number(20.0))
        .with("", 3, 2, Value::Number(30.0))
        .with("", 4, 2, Value::Number(40.0))
        .with("", 5, 2, Value::Number(50.0))
        .with("", 6, 2, Value::Number(60.0))
        .with("", 7, 2, Value::Number(70.0))
        .with("", 8, 2, Value::Number(80.0))
        .with("", 1, 3, Value::Error(ErrorValue::NA))
        .with("", 2, 3, Value::Number(5.0))
}

fn g(text: &str) -> String {
    match eval_in(&mut grid(), text) {
        Ok(v) => show(&v),
        Err(r) => panic!("{text:?}: {r:?}"),
    }
}

/// COUNTIF over A1:A8 with a criterion written as a text.
fn count(criterion: &str) -> String {
    g(&format!("COUNTIF(A1:A8,\"{criterion}\")"))
}

#[test]
fn a_number_criterion_at_below_and_above_its_value() {
    // Ruling I 2: = takes the text "2" as 2; < <= > >= take number cells
    // alone, so A3's "2" is counted by =2 and not by >=2.
    assert_eq!(g("COUNTIF(A1:A8,2)"), "2");
    assert_eq!(count("=2"), "2");
    assert_eq!(count("<2"), "1");
    assert_eq!(count("<=2"), "2");
    assert_eq!(count(">2"), "0");
    assert_eq!(count(">=2"), "1");
    assert_eq!(count(">=1"), "2");
    assert_eq!(count(">0.999"), "2");
    assert_eq!(count("<1.001"), "1");
    assert_eq!(count(">1.999"), "1");
    assert_eq!(count("<2.001"), "2");
    // <> matches every cell but the number 2, the empty cell and the text
    // "2" included (specs/0066 ruling J 7, round 2's F14t013).
    assert_eq!(count("<>2"), "7");
    assert_eq!(g("COUNTIF(A1:A8,1.5)"), "0");
    let mut text = Grid::default()
        .with("", 1, 1, Value::Text("5".into()))
        .with("", 2, 1, Value::Number(5.0));
    let mut c = |t: &str| show(&eval_in(&mut text, t).unwrap());
    assert_eq!(c("COUNTIF(A1:A2,\">0\")"), "1");
    assert_eq!(c("COUNTIF(A1:A2,\"=5\")"), "2");
    // <> counts the text "5" (specs/0066 ruling J 7).
    assert_eq!(c("COUNTIF(A1:A2,\"<>5\")"), "1");
    assert_eq!(c("SUMIF(A1:A2,\">=5\",A1:A2)"), "5");
}

#[test]
fn texts_booleans_and_errors() {
    assert_eq!(count("apple"), "1");
    assert_eq!(count("APPLE"), "1");
    assert_eq!(count("=banana"), "1");
    assert_eq!(count("<>apple"), "7");
    // Ordering compares texts only, case ignored: the text "2" and the
    // empty text are texts.
    assert_eq!(count("<b"), "3");
    assert_eq!(count(">=apple"), "2");
    assert_eq!(count(">apple"), "1");
    assert_eq!(count("<apple"), "2");
    assert_eq!(count("TRUE"), "1");
    assert_eq!(g("COUNTIF(A1:A8,TRUE)"), "1");
    assert_eq!(count("<>true"), "7");
    assert_eq!(g("COUNTIF(C1:C2,\"#N/A\")"), "1");
    assert_eq!(g("COUNTIF(C1:C2,NA())"), "1");
    assert_eq!(g("COUNTIF(C1:C2,\"<>#N/A\")"), "1");
    assert_eq!(g("COUNTIF(C1:C2,\">0\")"), "1");
}

#[test]
fn wildcards() {
    assert_eq!(count("a*"), "1");
    assert_eq!(count("*a*"), "2");
    assert_eq!(count("?pple"), "1");
    assert_eq!(count("??pple"), "0");
    assert_eq!(count("b*a"), "1");
    // Every text, the empty text included.
    assert_eq!(count("*"), "4");
    assert_eq!(count("<>a*"), "7");
    let mut grid = Grid::default()
        .with("", 1, 1, Value::Text("a*b".into()))
        .with("", 2, 1, Value::Text("axb".into()))
        .with("", 3, 1, Value::Text("a?".into()));
    let mut c = |t: &str| show(&eval_in(&mut grid, t).unwrap());
    assert_eq!(c("COUNTIF(A1:A3,\"a~*b\")"), "1");
    assert_eq!(c("COUNTIF(A1:A3,\"a*b\")"), "2");
    assert_eq!(c("COUNTIF(A1:A3,\"a~?\")"), "1");
    assert_eq!(c("COUNTIF(A1:A3,\"a?\")"), "1");
    assert_eq!(c("COUNTIF(A1:A3,\"*~\")"), "0");
    assert!(wildcard(&pattern("a**b*"), "aXXbYY"));
    assert!(!wildcard(&pattern("a*b?"), "aXXb"));
    assert!(wildcard(&pattern(""), ""));
    assert!(!wildcard(&pattern(""), "a"));
}

#[test]
fn the_empty_criteria() {
    // "" matches the empty cell and the empty text; = alone the empty cell
    // only; <> alone every cell not empty, the empty text included.
    assert_eq!(g("COUNTIF(A1:A8,\"\")"), "2");
    assert_eq!(count("="), "1");
    assert_eq!(count("<>"), "7");
    // A criterion that is an empty cell is the number 0; a missing one too.
    assert_eq!(g("COUNTIF(B1:B8,A7)"), "0");
    let mut zero = Grid::default().with("", 1, 1, Value::Number(0.0));
    assert_eq!(show(&eval_in(&mut zero, "COUNTIF(A1:A3,B9)").unwrap()), "1");
    assert_eq!(show(&eval_in(&mut zero, "COUNTIF(A1:A3,)").unwrap()), "1");
}

#[test]
fn cells_past_those_in_use_are_empty_and_counted_when_they_match() {
    // A1:A20: A9:A20 are past the cells in use, and empty.
    assert_eq!(g("COUNTIF(A1:A20,\"\")"), "14");
    assert_eq!(g("COUNTIF(A1:A20,\"<>2\")"), "19");
    assert_eq!(g("COUNTIF(A:A,\"=\")"), (1_048_576 - 7).to_string());
    assert_eq!(
        g("COUNTIFS(A:A,\"\",B:B,\"\")"),
        (1_048_576 - 8).to_string()
    );
    assert_eq!(g("SUMIF(A:A,\"\",B:B)"), "150");
    // Unbounded and past the stated number: refused.
    let mut grid = Grid {
        unbounded: true,
        ..Grid::default()
    };
    assert_eq!(
        eval_in(&mut grid, "COUNTIF(A:A,1)").unwrap_err().class,
        crate::eval::Class::UnboundedArea
    );
}

#[test]
fn sumif_and_averageif() {
    assert_eq!(g("SUMIF(A1:A8,2,B1:B8)"), "50");
    // Ruling I 2: the text "2" is not counted by ">1".
    assert_eq!(g("SUMIF(A1:A8,\">1\",B1:B8)"), "20");
    assert_eq!(g("SUMIF(B1:B8,\">40\")"), "260");
    assert_eq!(g("SUMIF(B1:B8,\">=40\")"), "300");
    assert_eq!(g("SUMIF(B1:B8,\"<40\")"), "60");
    // The sum area's top left and the criteria area's shape.
    assert_eq!(g("SUMIF(A1:A8,2,B1)"), "50");
    assert_eq!(g("SUMIF(A1:A8,2,B1:B2)"), "50");
    assert_eq!(g("AVERAGEIF(A1:A8,2,B1:B8)"), "25");
    assert_eq!(g("AVERAGEIF(A1:A8,\"zz\",B1:B8)"), "#DIV/0!");
    assert_eq!(g("AVERAGEIF(B1:B8,\">50\")"), "70");
    // An error in a summed cell is the result; in an unsummed one not.
    assert_eq!(g("SUMIF(B1:B2,10,C1:C2)"), NA);
    assert_eq!(g("SUMIF(B1:B2,20,C1:C2)"), "5");
    // A criteria area that is not an area.
    assert_eq!(g("SUMIF(1,1)"), V);
    assert_eq!(g("SUMIF(A1:A8,1,5)"), V);
    assert_eq!(g("COUNTIF(\"a\",\"a\")"), V);
}

#[test]
fn sumifs_and_countifs_pairs_and_shapes() {
    assert_eq!(g("SUMIFS(B1:B8,A1:A8,2)"), "50");
    assert_eq!(g("SUMIFS(B1:B8,A1:A8,2,B1:B8,\">20\")"), "30");
    assert_eq!(g("SUMIFS(B1:B8,A1:A8,\"<>\",B1:B8,\"<=40\")"), "100");
    assert_eq!(g("COUNTIFS(A1:A8,2,B1:B8,\"<30\")"), "1");
    assert_eq!(g("COUNTIFS(A1:A8,\"*\")"), "4");
    // Areas of unequal shape: #VALUE!.
    assert_eq!(g("SUMIFS(B1:B8,A1:A7,2)"), V);
    assert_eq!(g("COUNTIFS(A1:A8,2,B1:B7,1)"), V);
    assert_eq!(g("SUMIFS(B1:B7,A1:A7,2,A1:A8,1)"), V);
}

#[test]
fn a_criterion_takes_one_value_by_implicit_intersection() {
    let mut grid = grid().at(2, 9);
    assert_eq!(
        show(&eval_in(&mut grid, "COUNTIF(B1:B8,B1:B8)").unwrap()),
        "1"
    );
    assert_eq!(
        eval_in(
            &mut crate::eval::tests::Grid::default(),
            "COUNTIF(B1:B8,B1:B8)"
        )
        .unwrap_err()
        .class,
        crate::eval::Class::Area
    );
}

/// Ruling L 3: A1:A3 = 43845 (2020-01-15 in the 1900 system), 43846, and
/// the text "15 Jan 2020"; B1 = the text "1/2/2020".
fn dated() -> Grid {
    Grid::default()
        .with("", 1, 1, Value::Number(43845.0))
        .with("", 2, 1, Value::Number(43846.0))
        .with("", 3, 1, Value::Text("15 Jan 2020".into()))
        .with("", 1, 2, Value::Text("1/2/2020".into()))
}

#[test]
fn a_criterion_date_text_is_a_number_criterion_or_refused() {
    let d = |text: &str| show(&eval_in(&mut dated(), text).expect(text));
    // A date read: a number criterion, without and with an operator. The
    // text cell "15 Jan 2020" reads as that date, so = takes it (specs/0066
    // ruling J 8, round 2's F14t045, F14t046, F14t050); the order
    // operators and <> do not read it.
    assert_eq!(d("COUNTIF(A1:A3,\"2020-01-15\")"), "2");
    assert_eq!(d("COUNTIF(A1:A3,\"15 Jan 2020\")"), "2");
    assert_eq!(d("COUNTIF(A1:A3,\">=2020-01-15\")"), "2");
    assert_eq!(d("COUNTIF(A1:A3,\"<2020-01-16\")"), "1");
    assert_eq!(d("COUNTIF(A1:A3,\"<>2020-01-15\")"), "2");
    assert_eq!(d("SUMIFS(A1:A3,A1:A3,\">January 15, 2020\")"), "43846");
    // A number still reads first; a text that is no date stays a text.
    assert_eq!(d("COUNTIF(A1:A3,\"43845\")"), "2");
    assert_eq!(d("COUNTIF(A1:A3,43846)"), "1");
    assert_eq!(d("COUNTIF(A1:A3,\"*Jan*\")"), "1");
    assert_eq!(d("COUNTIF(A1:A3,\"<=apple\")"), "1");
    // A date text not read: refused at the function's name, without and
    // with an operator, written or from a cell.
    for (text, at) in [
        ("COUNTIF(A1:A3,\"1/2/2020\")", 0),
        ("1+COUNTIF(A1:A3,\"<>1/2/2020\")", 2),
        ("SUMIF(A1:A3,B1)", 0),
        ("COUNTIFS(A1:A3,1,A1:A3,\">=1/2/2020\")", 0),
        // A wildcard text with a digit and a month's name may be a date.
        ("COUNTIF(A1:A3,\"15 Jan*\")", 0),
        // A text cell = would read as a date that the reader does not.
        ("COUNTIF(B1:B1,43832)", 0),
    ] {
        let r = eval_in(&mut dated(), text).unwrap_err();
        assert_eq!(
            (r.class, r.at),
            (crate::eval::Class::DateTextNotRead, at),
            "{text}"
        );
    }
    // In the 1904 system the same text is that system's serial, 42383,
    // below both numbers; the text cell reads as it too.
    let mut grid = dated();
    grid.epoch = Some(Epoch::Y1904);
    assert_eq!(
        show(&eval_in(&mut grid, "COUNTIF(A1:A3,\"2020-01-15\")").unwrap()),
        "1"
    );
    assert_eq!(
        show(&eval_in(&mut grid, "COUNTIF(A1:A3,\">2020-01-15\")").unwrap()),
        "2"
    );
    assert_eq!(
        show(&eval_in(&mut grid, "COUNTIF(A1:A3,42383)").unwrap()),
        "1"
    );
}

/// Round 2 of part 6's check (specs/0066 ruling J 7, R28b): a sum area
/// that would leave the sheet is cut at its edge.
#[test]
fn a_sum_area_past_the_sheets_edge_is_cut() {
    let grid = || {
        Grid::default()
            .with("", 1, 1, Value::Number(1.0))
            .with("", 2, 1, Value::Number(2.0))
    };
    let g = |grid: &mut Grid, text: &str| show(&eval_in(grid, text).expect(text));
    assert_eq!(g(&mut grid(), "SUMIF(A1:A2,\">0\",B1048576)"), "0");
    let mut with = grid().with("", 1_048_576, 2, Value::Number(5.0));
    assert_eq!(g(&mut with, "SUMIF(A1:A2,\">0\",B1048576)"), "5");
    assert_eq!(g(&mut with, "AVERAGEIF(A1:A2,\">0\",B1048576)"), "5");
    assert_eq!(g(&mut grid(), "SUMIF(A1:A2,\">0\",B1:B2)"), "0");
    // A <> criterion never reads a text cell as a date.
    let mut dated = Grid::default().with("", 1, 1, Value::Text("1/2/2020".into()));
    assert_eq!(g(&mut dated, "COUNTIF(A1:A1,\"<>43832\")"), "1");
}

#[test]
fn averageifs_reads_as_sumifs_and_averages() {
    // A2 = 2 and A3 = "2" match 2: B2 and B3.
    assert_eq!(g("AVERAGEIFS(B1:B8,A1:A8,2)"), "25");
    assert_eq!(g("AVERAGEIFS(B1:B8,A1:A8,2,B1:B8,\">20\")"), "30");
    // "" matches A7 (empty) and A8 (the empty text).
    assert_eq!(g("AVERAGEIFS(B1:B8,A1:A8,\"\")"), "75");
    // Only numbers are averaged.
    assert_eq!(g("AVERAGEIFS(A1:A8,B1:B8,\">0\")"), "1.5");
    assert_eq!(g("AVERAGEIFS(A4:A5,B4:B5,\">0\")"), "#DIV/0!");
    // An error in a cell averaged is the result.
    assert_eq!(g("AVERAGEIFS(C1:C2,B1:B2,\">0\")"), NA);
    // Areas of unequal shape, and an average area that is not an area.
    assert_eq!(g("AVERAGEIFS(B1:B8,A1:A7,2)"), V);
    assert_eq!(g("AVERAGEIFS(B1:B7,A1:A7,2,A1:A8,1)"), V);
    assert_eq!(g("AVERAGEIFS(1,A1:A8,2)"), V);
    // Ruling A 2: no rule of its own for an empty criteria cell, so 0
    // does not match A7.
    assert_eq!(g("AVERAGEIFS(B1:B8,A1:A8,0)"), "#DIV/0!");
}

#[test]
fn maxifs_and_minifs_over_the_numbers_matched() {
    // specs/0074 P2. B1:B8 is 10 to 80; A4 "apple", A5 "Banana".
    assert_eq!(g("_xlfn.MAXIFS(B1:B8,B1:B8,\"<45\")"), "40");
    assert_eq!(g("_xlfn.MINIFS(B1:B8,B1:B8,\">45\")"), "50");
    assert_eq!(g("_xlfn.MAXIFS(B1:B8,A1:A8,\"*a*\",B1:B8,\"<50\")"), "40");
    assert_eq!(g("_xlfn.MINIFS(B:B,A:A,2)"), "20");
    // Below 0, where a start at 0 would show.
    let mut below =
        Grid::default()
            .with("", 1, 1, Value::Number(-5.0))
            .with("", 2, 1, Value::Number(-3.0));
    for (f, expected) in [("MAXIFS", "-3"), ("MINIFS", "-5")] {
        let v = eval_in(&mut below, &format!("_xlfn.{f}(A1:A2,A1:A2,\"<0\")"));
        assert_eq!(show(&v.unwrap()), expected);
    }
}

#[test]
fn maxifs_and_minifs_with_no_number_an_error_and_other_shapes() {
    for f in ["MAXIFS", "MINIFS"] {
        let call = |arguments: &str| g(&format!("_xlfn.{f}({arguments})"));
        assert_eq!(call("B1:B8,B1:B8,\">99\""), "0", "{f}: none matched");
        // A4:A8 matched is texts, a boolean and an empty cell: no number.
        assert_eq!(call("A4:A8,B4:B8,\">0\""), "0", "{f}: no number");
        assert_eq!(call("C1:C2,B1:B2,\">0\""), NA, "{f}: an error matched");
        assert_eq!(call("C1:C2,B1:B2,20"), "5", "{f}: an error not matched");
        assert_eq!(call("B1:B8,A1:A7,1"), V, "{f}: unequal shapes");
        assert_eq!(call("5,A1:A8,1"), V, "{f}: no area");
        // An empty criterion is 0.
        assert_eq!(call("B1:B8,A1:A8,A7"), "0", "{f}");
    }
}
