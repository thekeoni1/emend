//! Tests of `XLOOKUP` and `XMATCH` (`specs/0074`, "Logic, text, by
//! criteria, lookup and information (P2)", and ruling H): each match and
//! search mode, each choice, each shape refused, and a sorted and an
//! unsorted line under each binary mode. No corpus is read.

use crate::eval::tests::{Grid, NA, V, eval_in, show};
use crate::eval::{Class, Value};
use crate::value::ErrorValue;

/// A1:A5 = 10, 20, 20, 30, 50 and B1:B5 = "a" to "e"; C1:C5 = 50, 30, 20,
/// 20, 10; D1:D5 = "pear", "Apple", empty, #DIV/0!, "apple"; E1:E6 = 1, 3,
/// "m", "t", FALSE, TRUE, the ascending order of kinds; F1:F6 the same
/// descending; G1:I1 = 7, 8, 9; G2:I2 = "x", "y", "z"; J1:J4 = 5, 1, 4, 1.
fn grid() -> Grid {
    let t = |s: &str| Value::Text(s.into());
    let n = Value::Number;
    let mut grid = Grid::default()
        .with("", 1, 4, t("pear"))
        .with("", 2, 4, t("Apple"))
        .with("", 4, 4, Value::Error(ErrorValue::Div0))
        .with("", 5, 4, t("apple"));
    let kinds = [
        n(1.0),
        n(3.0),
        t("m"),
        t("t"),
        Value::Boolean(false),
        Value::Boolean(true),
    ];
    let columns = [
        (1, [10.0, 20.0, 20.0, 30.0, 50.0].map(n).to_vec()),
        (2, ["a", "b", "c", "d", "e"].map(t).to_vec()),
        (3, [50.0, 30.0, 20.0, 20.0, 10.0].map(n).to_vec()),
        (5, kinds.to_vec()),
        (6, kinds.into_iter().rev().collect()),
        (10, [5.0, 1.0, 4.0, 1.0].map(n).to_vec()),
    ];
    for (column, values) in columns {
        for (row, v) in (1..).zip(values) {
            grid = grid.with("", row, column, v);
        }
    }
    for (column, (a, b)) in (7..).zip([(7.0, "x"), (8.0, "y"), (9.0, "z")]) {
        grid = grid.with("", 1, column, n(a)).with("", 2, column, t(b));
    }
    grid
}

fn g(text: &str) -> String {
    match eval_in(&mut grid(), text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    }
}

/// `XMATCH` with these arguments.
fn m(arguments: &str) -> String {
    g(&format!("_xlfn.XMATCH({arguments})"))
}

fn q(text: &str) -> String {
    format!("{text:?}")
}

const REFUSED: &str = "refused lookup_not_computed";

#[test]
fn xlookup_gives_the_cell_beside_the_value_found() {
    assert_eq!(g("_xlfn.XLOOKUP(30,A1:A5,B1:B5)"), q("d"));
    assert_eq!(g("_xlfn.XLOOKUP(8,G1:I1,G2:I2)"), q("y"));
    assert_eq!(g("_xlfn.XLOOKUP(30,A:A,B:B)"), q("d"));
    // One not found: #N/A, or the fourth argument, unless written empty.
    assert_eq!(g("_xlfn.XLOOKUP(31,A1:A5,B1:B5)"), NA);
    assert_eq!(g("_xlfn.XLOOKUP(31,A1:A5,B1:B5,)"), NA);
    assert_eq!(g("_xlfn.XLOOKUP(31,A1:A5,B1:B5,\"none\")"), q("none"));
    assert_eq!(g("_xlfn.XLOOKUP(31,A1:A5,B1:B5,G1)"), "7");
    // Its error counts only then; what it holds is evaluated always.
    assert_eq!(g("_xlfn.XLOOKUP(31,A1:A5,B1:B5,1/0)"), "#DIV/0!");
    assert_eq!(g("_xlfn.XLOOKUP(30,A1:A5,B1:B5,1/0)"), q("d"));
    assert_eq!(
        g("_xlfn.XLOOKUP(30,A1:A5,B1:B5,NOPE(1))"),
        "refused function"
    );
}

#[test]
fn xlookups_result_is_a_reference() {
    // D3 is empty: 0 as the formula's value, "" in `&`.
    assert_eq!(g("_xlfn.XLOOKUP(\"c\",B1:B5,D1:D5)+0"), "0");
    assert_eq!(g("_xlfn.XLOOKUP(\"c\",B1:B5,D1:D5)&\"\""), q(""));
    assert_eq!(g("ISBLANK(_xlfn.XLOOKUP(\"c\",B1:B5,D1:D5))"), "TRUE");
    assert_eq!(g("ROW(_xlfn.XLOOKUP(\"c\",B1:B5,D1:D5))"), "3");
    assert_eq!(
        g("SUM(_xlfn.XLOOKUP(\"b\",B1:B5,A1:A5):_xlfn.XLOOKUP(\"d\",B1:B5,A1:A5))"),
        "70"
    );
}

#[test]
fn an_exact_match_compares_values_of_one_kind() {
    assert_eq!(m("20,A1:A5"), "2");
    assert_eq!(m("20,A1:A5,0,-1"), "3");
    assert_eq!(m("25,A1:A5"), NA);
    // Case ignored, no wildcard, errors passed over.
    assert_eq!(m("\"APPLE\",D1:D5"), "2");
    assert_eq!(m("\"APPLE\",D1:D5,0,-1"), "5");
    assert_eq!(m("\"app*\",D1:D5"), NA);
    // A number text is no number, and TRUE is not 1.
    assert_eq!(m("\"20\",A1:A5"), NA);
    assert_eq!(m("TRUE,E1:E6"), "6");
    assert_eq!(m("1,E5:E6"), NA);
}

#[test]
fn the_next_smaller_and_the_next_larger() {
    // J1:J4 is 5, 1, 4, 1, in no order.
    assert_eq!(m("4,J1:J4,-1"), "3");
    assert_eq!(m("3,J1:J4,-1"), "2");
    assert_eq!(m("3,J1:J4,-1,-1"), "4");
    assert_eq!(m("0,J1:J4,-1"), NA);
    assert_eq!(m("3,J1:J4,1"), "3");
    assert_eq!(m("0,J1:J4,1"), "2");
    assert_eq!(m("0,J1:J4,1,-1"), "4");
    assert_eq!(m("6,J1:J4,1"), NA);
    // Among values of its own kind alone.
    assert_eq!(m("\"n\",E1:E6,-1"), "3");
    assert_eq!(m("\"n\",E1:E6,1"), "4");
    assert_eq!(m("\"z\",E1:E6,1"), NA);
    assert_eq!(m("0,E1:E6,-1"), NA);
}

#[test]
fn wildcards_under_mode_2_alone() {
    assert_eq!(m("\"app*\",D1:D5,2"), "2");
    assert_eq!(m("\"app*\",D1:D5,2,-1"), "5");
    assert_eq!(m("\"?ear\",D1:D5,2"), "1");
    assert_eq!(m("\"~*\",D1:D5,2"), NA);
    // A value that is no text is found as under mode 0.
    assert_eq!(m("30,A1:A5,2"), "4");
    for way in ["2", "-2"] {
        assert_eq!(m(&format!("\"a\",B1:B5,2,{way}")), V);
    }
}

#[test]
fn an_empty_value_finds_the_first_empty_cell() {
    // Omitted, or an empty cell.
    for value in ["", "K9"] {
        assert_eq!(m(&format!("{value},D1:D5")), "3");
        assert_eq!(m(&format!("{value},D1:D5,0,-1")), "3");
        assert_eq!(m(&format!("{value},A1:A5")), NA);
        assert_eq!(m(&format!("{value},A1:A5,0,-1")), NA);
        // Past the cells in use: E and F are used to row 6.
        assert_eq!(m(&format!("{value},A:A")), "6");
        assert_eq!(m(&format!("{value},E:E")), "7");
        assert_eq!(m(&format!("{value},E:E,0,-1")), "1048576");
        assert_eq!(m(&format!("{value},A1:A9,0,2")), "6");
    }
}

#[test]
fn a_binary_search_of_a_sorted_line() {
    // A ascends under 2, C descends under -2; of equal values, the last.
    for (area, way, equal, below, above) in [
        ("A1:A5", "2", "3", "3", "4"),
        ("C1:C5", "-2", "4", "3", "2"),
    ] {
        let at = |v: &str, how: &str| m(&format!("{v},{area},{how},{way}"));
        assert_eq!(at("20", "0"), equal, "{area}");
        assert_eq!(at("20", "-1"), equal, "{area}");
        assert_eq!(at("20", "1"), equal, "{area}");
        assert_eq!(at("25", "0"), NA, "{area}");
        assert_eq!(at("25", "-1"), below, "{area}");
        assert_eq!(at("25", "1"), above, "{area}");
        // Past each end.
        assert_eq!(at("5", "-1"), NA, "{area}");
        assert_eq!(at("60", "1"), NA, "{area}");
    }
    assert_eq!(m("5,A1:A5,1,2"), "1");
    assert_eq!(m("60,A1:A5,-1,2"), "5");
    assert_eq!(m("5,C1:C5,1,-2"), "5");
    assert_eq!(m("60,C1:C5,-1,-2"), "1");
    assert_eq!(g("_xlfn.XLOOKUP(30,A1:A5,B1:B5,,0,2)"), q("d"));
}

#[test]
fn a_sorted_line_may_hold_every_kind() {
    // Each value of E and F is found, and a neighbour is of its own kind.
    for (value, up, down) in [
        ("1", "1", "6"),
        ("3", "2", "5"),
        ("\"m\"", "3", "4"),
        ("\"T\"", "4", "3"),
        ("FALSE", "5", "2"),
        ("TRUE", "6", "1"),
    ] {
        assert_eq!(m(&format!("{value},E1:E6,0,2")), up, "{value}");
        assert_eq!(m(&format!("{value},F1:F6,0,-2")), down, "{value}");
    }
    for (value, how, up, down) in [
        ("2", "-1", "1", "6"),
        ("2", "1", "2", "5"),
        ("9", "-1", "2", "5"),
        ("9", "1", NA, NA),
        ("0", "-1", NA, NA),
        ("0", "1", "1", "6"),
        ("\"n\"", "-1", "3", "4"),
        ("\"n\"", "1", "4", "3"),
        ("\"a\"", "-1", NA, NA),
        ("\"a\"", "1", "3", "4"),
        ("\"z\"", "-1", "4", "3"),
        ("\"z\"", "1", NA, NA),
    ] {
        assert_eq!(m(&format!("{value},E1:E6,{how},2")), up, "{value} {how}");
        assert_eq!(m(&format!("{value},F1:F6,{how},-2")), down, "{value} {how}");
    }
}

#[test]
fn a_binary_search_of_an_unsorted_line_is_refused() {
    // Ruling H 3: out of order, the other order, an error cell, and an
    // empty cell before a value; MATCH's own answers do not change.
    for (area, way) in [
        ("J1:J4", "2"),
        ("J1:J4", "-2"),
        ("C1:C5", "2"),
        ("A1:A5", "-2"),
        ("E1:E6", "-2"),
        ("F1:F6", "2"),
        ("D4:D5", "2"),
        ("D4:D5", "-2"),
        ("D2:D3", "2"),
        ("D3:D5", "2"),
    ] {
        let read = m(&format!("20,{area},0,{way}"));
        // D2:D3 is a text and then an empty cell: sorted.
        let expected = if area == "D2:D3" { NA } else { REFUSED };
        assert_eq!(read, expected, "{area} {way}");
        assert_eq!(
            g(&format!("_xlfn.XLOOKUP(20,{area},{area},\"none\",0,{way})")),
            if area == "D2:D3" {
                q("none")
            } else {
                REFUSED.into()
            },
            "{area} {way}"
        );
    }
    // An empty cell between two values in order.
    let mut gap =
        Grid::default()
            .with("", 1, 1, Value::Number(1.0))
            .with("", 3, 1, Value::Number(3.0));
    for (area, sorted) in [("A1:A3", false), ("A1:A2", true), ("A3:A9", true)] {
        let read = eval_in(&mut gap, &format!("_xlfn.XMATCH(3,{area},-1,2)"));
        assert_eq!(read.is_ok(), sorted, "{area}");
    }
    assert_eq!(g("MATCH(20,J1:J4,1)"), "4");
}

#[test]
fn modes_not_listed_and_modes_written_empty() {
    for how in ["3", "-2", "\"x\""] {
        assert_eq!(m(&format!("20,A1:A5,{how}")), V, "{how}");
    }
    for way in ["0", "3", "-3", "\"x\""] {
        assert_eq!(m(&format!("20,A1:A5,0,{way}")), V, "{way}");
    }
    // Truncated toward 0; written empty, the default.
    assert_eq!(m("25,A1:A5,-1.9"), "2");
    assert_eq!(m("20,A1:A5,0,-1.9"), "3");
    assert_eq!(m("20,A1:A5,,"), "2");
    assert_eq!(g("_xlfn.XLOOKUP(20,A1:A5,B1:B5,,,)"), q("b"));
}

#[test]
fn the_shapes_not_computed() {
    for text in [
        // The value, the lookup area, the return area.
        "_xlfn.XLOOKUP(A1:A2,A1:A5,B1:B5)",
        "_xlfn.XMATCH(A1:A2,A1:A5)",
        "_xlfn.XLOOKUP(20,A1:B5,A1:B5)",
        "_xlfn.XMATCH(20,A1:B5)",
        "_xlfn.XLOOKUP(20,A1:A5,B1:B4)",
        "_xlfn.XLOOKUP(20,A1:A5,A1:B5)",
        "_xlfn.XLOOKUP(8,G1:I1,A1:A3)",
    ] {
        assert_eq!(g(text), REFUSED, "{text}");
    }
    let refusal = eval_in(&mut grid(), "1+_xlfn.XMATCH(20,A1:B5)").unwrap_err();
    assert_eq!((refusal.class, refusal.at), (Class::LookupNotComputed, 2));
}

#[test]
fn an_arguments_error_is_the_result() {
    assert_eq!(m("1/0,A1:A5"), "#DIV/0!");
    assert_eq!(m("D4,A1:A5"), "#DIV/0!");
    assert_eq!(m("20,A1:A5,1/0"), "#DIV/0!");
    assert_eq!(m("20,A1:A5,0,NA()"), NA);
    assert_eq!(m("1/0,A1:A5,NA()"), "#DIV/0!");
    // An error before the refusal of a shape.
    assert_eq!(m("20,A1:B5,NA()"), NA);
}

#[test]
fn the_argument_counts() {
    for text in [
        "_xlfn.XLOOKUP(1,A1:A5)",
        "_xlfn.XLOOKUP(1,A1:A5,B1:B5,1,0,1,1)",
        "_xlfn.XMATCH(1)",
        "_xlfn.XMATCH(1,A1:A5,0,1,1)",
    ] {
        assert_eq!(g(text), "refused argument_count", "{text}");
    }
}

#[test]
fn p2_an_expression_over_an_area_is_refused_as_an_array_argument() {
    // specs/0074 ruling K 2, P2's: the array places of the two.
    for text in [
        "_xlfn.XLOOKUP(20,A1:A5+0,B1:B5)",
        "_xlfn.XLOOKUP(20,A1:A5,A1:A5+0)",
        "_xlfn.XMATCH(20,A1:A5+0)",
    ] {
        assert_eq!(g(text), "refused array_argument", "{text}");
    }
}

#[test]
fn p2_one_value_is_a_line_of_one() {
    // specs/0074 ruling K 2, P2's.
    assert_eq!(m("3,3"), "1");
    assert_eq!(m("3,4"), NA);
}

#[test]
fn p2_xlookup_over_areas_of_another_sheet() {
    // specs/0074 ruling K 2, P2's: this sheet's own cells differ.
    let mut grid = grid()
        .with("Data", 1, 1, Value::Number(7.0))
        .with("Data", 2, 1, Value::Number(20.0))
        .with("Data", 1, 2, Value::Text("p".into()))
        .with("Data", 2, 2, Value::Text("q".into()));
    for (text, expected) in [
        ("_xlfn.XLOOKUP(20,Data!A1:A2,Data!B1:B2)", q("q")),
        ("_xlfn.XLOOKUP(20,Data!A1:A2,B1:B2)", q("b")),
        ("_xlfn.XLOOKUP(20,A1:A2,Data!B1:B2)", q("q")),
        ("_xlfn.XLOOKUP(10,Data!A1:A2,Data!B1:B2)", NA.to_string()),
        ("_xlfn.XMATCH(7,Data!A1:A2)", "1".to_string()),
    ] {
        assert_eq!(show(&eval_in(&mut grid, text).unwrap()), expected, "{text}");
    }
}
