//! Tests of the nine aggregates (`specs/0063`, "Aggregates (P3)"): each
//! function, values written against values read from an area, each
//! documented and chosen rule, and each limit at, below and above its
//! boundary (ruling H). No corpus is read.

use crate::eval::tests::{Grid, NA, V, ev, eval_in, show};
use crate::eval::{Cell, Cells, Class, RowState, Sheet, Value, evaluate};
use crate::parser::parse;
use crate::value::ErrorValue;

/// A1:A6 = 1, "x", TRUE, empty, 4, "2"; B1:B3 = 10, #N/A, 30;
/// C1:C4 = 5, 3, 5, 1; D1:D2 = 2, 3; E1:E2 = 4, 5.
fn grid() -> Grid {
    Grid::default()
        .with("", 1, 1, Value::Number(1.0))
        .with("", 2, 1, Value::Text("x".into()))
        .with("", 3, 1, Value::Boolean(true))
        .with("", 5, 1, Value::Number(4.0))
        .with("", 6, 1, Value::Text("2".into()))
        .with("", 1, 2, Value::Number(10.0))
        .with("", 2, 2, Value::Error(ErrorValue::NA))
        .with("", 3, 2, Value::Number(30.0))
        .with("", 1, 3, Value::Number(5.0))
        .with("", 2, 3, Value::Number(3.0))
        .with("", 3, 3, Value::Number(5.0))
        .with("", 4, 3, Value::Number(1.0))
        .with("", 1, 4, Value::Number(2.0))
        .with("", 2, 4, Value::Number(3.0))
        .with("", 1, 5, Value::Number(4.0))
        .with("", 2, 5, Value::Number(5.0))
}

fn g(text: &str) -> String {
    match eval_in(&mut grid(), text) {
        Ok(v) => show(&v),
        Err(r) => panic!("{text:?}: {r:?}"),
    }
}

#[test]
fn an_area_gives_only_its_numbers_and_a_written_value_is_coerced() {
    // A1:A6: 1 and 4 are numbers; "x", TRUE, empty and "2" are skipped.
    assert_eq!(g("SUM(A1:A6)"), "5");
    assert_eq!(g("SUM(A3)"), "0");
    assert_eq!(g("SUM(A6)"), "0");
    // Written as arguments: TRUE is 1, "2" is 2, "x" is #VALUE!.
    assert_eq!(ev("SUM(1,TRUE,\"2\")"), "4");
    assert_eq!(ev("SUM(1,\"x\")"), V);
    assert_eq!(ev("SUM(1,#N/A)"), NA);
    // An error in an area is the result; the first in reading order.
    assert_eq!(g("SUM(B1:B3)"), NA);
    assert_eq!(g("SUM(1/0,B1:B3)"), "#DIV/0!");
    assert_eq!(g("SUM(A1:A6,C1:C4)"), "19");
}

#[test]
fn sum_average_min_max_over_no_number() {
    assert_eq!(g("SUM(A2:A4)"), "0");
    assert_eq!(g("AVERAGE(A2:A4)"), "#DIV/0!");
    assert_eq!(g("MIN(A2:A4)"), "0");
    assert_eq!(g("MAX(A2:A4)"), "0");
    assert_eq!(g("AVERAGE(C1:C4)"), "3.5");
    assert_eq!(g("MIN(C1:C4)"), "1");
    assert_eq!(g("MAX(C1:C4,-2)"), "5");
    assert_eq!(g("MIN(C1:C4,-2)"), "-2");
    assert_eq!(ev("MAX(-1,-3)"), "-1");
    assert_eq!(ev("MIN(TRUE,2)"), "1");
}

#[test]
fn a_missing_argument_and_an_empty_value() {
    // Chosen: a missing argument is 0 to SUM, AVERAGE, MIN and MAX.
    assert_eq!(ev("SUM(1,)"), "1");
    assert_eq!(ev("AVERAGE(1,)"), "0.5");
    assert_eq!(ev("MIN(1,)"), "0");
    // Round 2 of part 6's check (specs/0066 ruling J 6): an empty value
    // given by a function is 0 (F07t005, F10t002, R14c).
    assert_eq!(g("AVERAGE(IFERROR(A4,0),4)"), "2");
    assert_eq!(g("COUNTA(IFERROR(A4,0),4)"), "2");
    assert_eq!(g("MIN(IFERROR(A4,0),4)"), "0");
    // An empty cell of an area is still skipped.
    assert_eq!(g("AVERAGE(A4:A4,4)"), "4");
}

#[test]
fn counta() {
    // A1:A6: five cells not empty.
    assert_eq!(g("COUNTA(A1:A6)"), "5");
    // An error and the empty text in an area count.
    assert_eq!(g("COUNTA(B1:B3)"), "3");
    let mut grid = Grid::default().with("", 1, 1, Value::Text(String::new()));
    assert_eq!(show(&eval_in(&mut grid, "COUNTA(A1:A3)").unwrap()), "1");
    // Written: every value, an error included; chosen: a missing one too.
    assert_eq!(ev("COUNTA(1,\"x\",#N/A)"), "3");
    assert_eq!(ev("COUNTA(1,)"), "2");
}

#[test]
fn large_at_each_side_of_its_limits() {
    // C1:C4 = 5, 3, 5, 1: four numbers.
    assert_eq!(g("LARGE(C1:C4,0)"), "#NUM!");
    assert_eq!(g("LARGE(C1:C4,1)"), "5");
    assert_eq!(g("LARGE(C1:C4,2)"), "5");
    assert_eq!(g("LARGE(C1:C4,3)"), "3");
    assert_eq!(g("LARGE(C1:C4,4)"), "1");
    assert_eq!(g("LARGE(C1:C4,5)"), "#NUM!");
    // k rounded up from 1; below 1 #NUM! (specs/0066 ruling J 7,
    // F11t010).
    assert_eq!(g("LARGE(C1:C4,2.1)"), "3");
    assert_eq!(g("LARGE(C1:C4,0.5)"), "#NUM!");
    assert_eq!(g("LARGE(C1:C4,4.01)"), "#NUM!");
    // No number: #NUM!; k's error before the array's (F11t013); a value
    // written is a list of one.
    assert_eq!(g("LARGE(A2:A4,1)"), "#NUM!");
    assert_eq!(g("LARGE(B1:B3,\"x\")"), V);
    assert_eq!(g("LARGE(B1:B3,1)"), NA);
    assert_eq!(g("LARGE(C1:C4,\"x\")"), V);
    assert_eq!(ev("LARGE(7,1)"), "7");
    assert_eq!(ev("LARGE(\"x\",1)"), V);
}

#[test]
fn rank_ties_order_and_a_number_not_in_the_list() {
    // C1:C4 = 5, 3, 5, 1.
    assert_eq!(g("RANK(5,C1:C4)"), "1");
    assert_eq!(g("RANK(3,C1:C4)"), "3");
    assert_eq!(g("RANK(1,C1:C4)"), "4");
    assert_eq!(g("RANK(1,C1:C4,1)"), "1");
    assert_eq!(g("RANK(5,C1:C4,1)"), "3");
    assert_eq!(g("RANK(3,C1:C4,-1)"), "2");
    assert_eq!(g("RANK(4,C1:C4)"), NA);
    assert_eq!(g("RANK(\"3\",C1:C4)"), "3");
    assert_eq!(g("RANK(3,7)"), V);
    assert_eq!(g("RANK(10,B1:B3)"), NA);
    assert_eq!(g("RANK(#DIV/0!,C1:C4)"), "#DIV/0!");
}

#[test]
fn subtotal_function_numbers_at_each_side_of_the_sets() {
    // C1:C4 = 5, 3, 5, 1.
    let cases = [
        ("0", V),
        ("1", "3.5"),
        ("2", "4"),
        ("3", "4"),
        ("4", "5"),
        ("5", "1"),
        ("6", "75"),
        ("9", "14"),
        ("11", "2.75"),
        ("12", V),
        ("100", V),
        ("101", "3.5"),
        ("109", "14"),
        ("111", "2.75"),
        ("112", V),
        ("9.9", "14"),
        ("\"9\"", "14"),
    ];
    for (n, want) in cases {
        assert_eq!(g(&format!("SUBTOTAL({n},C1:C4)")), want, "{n}");
    }
    // STDEV and VAR of 5, 3, 5, 1: mean 3.5, squares 11.
    assert_eq!(g("SUBTOTAL(10,C1:C4)"), "3.66666666666667");
    assert_eq!(g("SUBTOTAL(7,C1:C4)"), "1.91485421551268");
    assert_eq!(g("SUBTOTAL(8,C1:C4)"), "1.6583123951777");
    // Fewer than two numbers for STDEV and VAR, none for STDEVP and VARP.
    assert_eq!(g("SUBTOTAL(7,C1)"), "#DIV/0!");
    assert_eq!(g("SUBTOTAL(7,C1:C2)"), "1.4142135623731");
    assert_eq!(g("SUBTOTAL(8,A2:A4)"), "#DIV/0!");
    assert_eq!(g("SUBTOTAL(8,C1)"), "0");
    assert_eq!(g("SUBTOTAL(6,A2:A4)"), "0");
    // An argument that is not an area: #VALUE!; an error in an area.
    assert_eq!(g("SUBTOTAL(9,1,2)"), V);
    assert_eq!(g("SUBTOTAL(3,C1:C4,1)"), V);
    assert_eq!(g("SUBTOTAL(9,B1:B3)"), NA);
    assert_eq!(g("SUBTOTAL(9,C1:C4,D1:D2)"), "19");
}

#[test]
fn sumproduct_shapes_texts_and_errors() {
    // D1:D2 = 2, 3; E1:E2 = 4, 5.
    assert_eq!(g("SUMPRODUCT(D1:D2,E1:E2)"), "23");
    assert_eq!(g("SUMPRODUCT(D1:D2)"), "5");
    assert_eq!(g("SUMPRODUCT(D1:D2,E1:E3)"), V);
    assert_eq!(g("SUMPRODUCT(D1:E1,D1:D2)"), V);
    assert_eq!(g("SUMPRODUCT(D1:E2,D1:E2)"), "54");
    // Texts and booleans count as 0, in an area and written.
    assert_eq!(g("SUMPRODUCT(A1:A3,C1:C3)"), "5");
    assert_eq!(ev("SUMPRODUCT(\"3\")"), "0");
    assert_eq!(ev("SUMPRODUCT(TRUE)"), "0");
    assert_eq!(ev("SUMPRODUCT(4)"), "4");
    assert_eq!(g("SUMPRODUCT(B1:B3,C1:C3)"), NA);
    assert_eq!(ev("SUMPRODUCT(4,)"), V);
    // Past the cells in use every product is 0.
    assert_eq!(g("SUMPRODUCT(D1:D9,E1:E9)"), "23");
}

#[test]
fn every_argument_count_at_each_side_of_its_limits() {
    for (name, _, fewest, most) in crate::eval::functions::FUNCTIONS {
        let call = |n: usize| format!("{name}({})", vec!["1"; n].join(","));
        let counted = |n: usize| {
            let refused = eval_in(&mut Grid::default(), &call(n))
                .err()
                .is_some_and(|r| r.class == Class::ArgumentCount);
            // SUMIFS, AVERAGEIFS, MAXIFS and MINIFS take an odd count,
            // COUNTIFS and IFS an even one.
            let parity = match name {
                "SUMIFS" | "AVERAGEIFS" | "_XLFN.MAXIFS" | "_XLFN.MINIFS" => !n.is_multiple_of(2),
                "COUNTIFS" | "_XLFN.IFS" => n.is_multiple_of(2),
                _ => true,
            };
            assert_eq!(
                refused,
                n < fewest || n > most || !parity,
                "{name} with {n}"
            );
        };
        if fewest > 0 {
            counted(fewest - 1);
        }
        counted(fewest);
        counted(fewest + 1);
        if most > 0 {
            counted(most - 1);
        }
        counted(most);
        counted(most + 1);
    }
}

#[test]
fn a_whole_column_is_read_over_its_cells_in_use() {
    // The grid gives its cells in use: A:A is six rows.
    assert_eq!(g("SUM(A:A)"), "5");
    assert_eq!(g("COUNTA(C:C)"), "4");
    assert_eq!(g("SUM(1:1)"), "22");
    assert_eq!(g("SUMPRODUCT(D:D,E:E)"), "23");
}

#[test]
fn an_unbounded_area_at_each_side_of_the_stated_number() {
    // The caller gives no cells in use: up to 100000 cells are read.
    let run = |text: &str| {
        let mut grid = Grid {
            unbounded: true,
            ..Grid::default()
        };
        eval_in(&mut grid, text)
    };
    assert_eq!(show(&run("SUM(A1:A99999)").unwrap()), "0");
    assert_eq!(show(&run("SUM(A1:A100000)").unwrap()), "0");
    assert_eq!(show(&run("SUM(A1:B50000)").unwrap()), "0");
    let r = run("1+SUM(A1:A100001)").unwrap_err();
    assert_eq!((r.class, r.at, r.function), (Class::UnboundedArea, 6, None));
    assert_eq!(run("SUM(A:A)").unwrap_err().class, Class::UnboundedArea);
    // AND too: rows 1 to 6 are 98304 cells, rows 1 to 7 are 114688.
    assert_eq!(show(&run("AND(TRUE,1:6)").unwrap()), "TRUE");
    assert_eq!(
        run("AND(TRUE,1:7)").unwrap_err().class,
        Class::UnboundedArea
    );
}

#[test]
fn an_argument_read_as_an_array_is_a_reference_or_a_literal() {
    // Ruling I 1: refused when the call is reached, the own cell known or
    // not, with the function's name kept.
    let refused = [
        ("SUMPRODUCT((D1:D2>0)*E1:E2)", "SUMPRODUCT"),
        ("SUMPRODUCT(--(D1:D2>0),E1:E2)", "SUMPRODUCT"),
        ("SUMPRODUCT(D1:D2,E1:E2*2)", "SUMPRODUCT"),
        ("SUMPRODUCT(D1:D2,IF(TRUE,E1:E2))", "SUMPRODUCT"),
        ("1+LARGE(C1:C4*2,1)", "LARGE"),
        ("LARGE(-C1:C4,1)", "LARGE"),
        ("LARGE(IF(TRUE,C1:C4),1)", "LARGE"),
    ];
    for own in [None, Some((2, 9))] {
        for (text, name) in refused {
            let mut grid = Grid { own, ..grid() };
            let r = eval_in(&mut grid, text).unwrap_err();
            assert_eq!(r.class, Class::ArrayArgument, "{text:?} {own:?}");
            assert_eq!(r.function.as_deref(), Some(name), "{text:?}");
        }
        // References, the range operator, literals and parentheses.
        let mut grid = Grid { own, ..grid() };
        let mut v = |t: &str| show(&eval_in(&mut grid, t).unwrap());
        assert_eq!(v("SUMPRODUCT((D1:D2),((E1:E2)))"), "23");
        assert_eq!(v("SUMPRODUCT(D1:D1:D2,E1:E2)"), "23");
        assert_eq!(v("SUMPRODUCT(4)"), "4");
        assert_eq!(v("LARGE((C1:C4),1)"), "5");
        assert_eq!(v("LARGE(C1,1)"), "5");
        assert_eq!(v("LARGE(\"x\",1)"), V);
        // LARGE's k is one value, not an array: any expression.
        assert_eq!(v("LARGE(C1:C4,1+1)"), "5");
        // Ruling K 2: no reference, name, table reference or call anywhere.
        assert_eq!(v("SUMPRODUCT(-1)"), "-1");
        assert_eq!(v("SUMPRODUCT(2*3,4)"), "24");
        assert_eq!(v("SUMPRODUCT((1+2)%)"), "0.03");
        assert_eq!(v("LARGE(2*3,1)"), "6");
        assert_eq!(v("LARGE(-1,1)"), "-1");
        // A name, a table reference and an array constant pass the check
        // and are refused as their own class when reached.
        for (text, class) in [
            ("SUMPRODUCT(Bad)", Class::Name),
            ("SUMPRODUCT((Bad),E1:E2)", Class::Name),
            ("SUMPRODUCT(D1:D2,Bad:E2)", Class::Name),
            ("LARGE(T[x],1)", Class::Table),
            ("SUMPRODUCT({1,2},{3,4})", Class::Array),
            ("SUMPRODUCT(-{1,2})", Class::Array),
            // A name, a table reference or a call inside arithmetic: still
            // array_argument.
            ("SUMPRODUCT(Rate*2)", Class::ArrayArgument),
            ("LARGE(T[x]+0,1)", Class::ArrayArgument),
            ("SUMPRODUCT(ABS(-1))", Class::ArrayArgument),
            ("SUMPRODUCT(-D1)", Class::ArrayArgument),
            ("LARGE(-(C1),1)", Class::ArrayArgument),
        ] {
            let r = eval_in(&mut grid, text).unwrap_err();
            assert_eq!(r.class, class, "{text:?} {own:?}");
        }
    }
    assert_eq!(Class::ArrayArgument.key(), "array_argument");
}

#[test]
fn subtotal_skips_the_cells_the_caller_says_hold_one() {
    // A1:A4 = 1, 2, 3, 4; A3 holds a SUBTOTAL when the caller says so.
    let base = || {
        (1..=4u32).fold(Grid::default(), |g, i| {
            g.with("", i, 1, Value::Number(f64::from(i)))
        })
    };
    let mut said = Grid {
        subtotals: vec![(String::new(), 3, 1)],
        ..base()
    };
    let v = |grid: &mut Grid, t: &str| show(&eval_in(grid, t).unwrap());
    assert_eq!(v(&mut said, "SUBTOTAL(9,A1:A4)"), "7");
    assert_eq!(v(&mut said, "SUBTOTAL(109,A1:A4)"), "7");
    assert_eq!(v(&mut said, "SUBTOTAL(3,A1:A4)"), "3");
    assert_eq!(v(&mut said, "SUBTOTAL(2,A1:A4)"), "3");
    assert_eq!(v(&mut said, "SUM(A1:A4)"), "10");
    // The default: read as any other cell (the stated limit).
    let mut default = base();
    assert_eq!(v(&mut default, "SUBTOTAL(9,A1:A4)"), "10");
    assert_eq!(v(&mut default, "SUBTOTAL(3,A1:A4)"), "4");
}

#[test]
fn subtotals_cells_answer_for_a_sheet_as_the_callers() {
    let mut grid = grid();
    grid.sheets = Some(vec!["Data".into()]);
    let mut cells = super::SkipSubtotals(&mut grid, true);
    assert_eq!(cells.holds_sheet(&Sheet::named("Data")), Some(true));
    assert_eq!(cells.holds_sheet(&Sheet::named("Gone")), Some(false));
}

#[test]
fn subtotal_skips_filtered_rows_and_with_101_to_111_rows_hidden_by_hand() {
    // A1:A4 = 1, 2, 3, 4; one row in a state at a time (ruling N 4).
    let with = |row: u32, state: RowState| Grid {
        rows: vec![(String::new(), row, state)],
        ..(1..=4u32).fold(Grid::default(), |g, i| {
            g.with("", i, 1, Value::Number(f64::from(i)))
        })
    };
    let v = |grid: &mut Grid, t: &str| show(&eval_in(grid, t).unwrap());
    // (row, state, SUBTOTAL 9, SUBTOTAL 109, SUBTOTAL 3, SUBTOTAL 103)
    let cases = [
        (1, RowState::Shown, "10", "10", "4", "4"),
        (1, RowState::Filtered, "9", "9", "3", "3"),
        (1, RowState::HiddenByHand, "10", "9", "4", "3"),
        (4, RowState::Shown, "10", "10", "4", "4"),
        (4, RowState::Filtered, "6", "6", "3", "3"),
        (4, RowState::HiddenByHand, "10", "6", "4", "3"),
        // Rows just outside the area change nothing.
        (5, RowState::Filtered, "10", "10", "4", "4"),
        (5, RowState::HiddenByHand, "10", "10", "4", "4"),
    ];
    for (row, state, s9, s109, s3, s103) in cases {
        let mut g = with(row, state);
        assert_eq!(v(&mut g, "SUBTOTAL(9,A1:A4)"), s9, "{row} {state:?} 9");
        assert_eq!(
            v(&mut g, "SUBTOTAL(109,A1:A4)"),
            s109,
            "{row} {state:?} 109"
        );
        assert_eq!(v(&mut g, "SUBTOTAL(3,A1:A4)"), s3, "{row} {state:?} 3");
        assert_eq!(
            v(&mut g, "SUBTOTAL(103,A1:A4)"),
            s103,
            "{row} {state:?} 103"
        );
        // Other aggregates read every row.
        assert_eq!(v(&mut g, "SUM(A1:A4)"), "10");
    }
    // A filtered row on another sheet is that sheet's alone.
    let mut g = Grid {
        rows: vec![("Data".to_string(), 1, RowState::Filtered)],
        ..with(2, RowState::Shown)
    };
    assert_eq!(v(&mut g, "SUBTOTAL(9,A1:A4)"), "10");
}

#[test]
fn product_stdev_stdevp_var_varp_take_numbers_as_sum_does() {
    assert_eq!(g("PRODUCT(C1:C4)"), "75");
    // A1:A6: 1 and 4 alone are numbers.
    assert_eq!(g("PRODUCT(A1:A6)"), "4");
    assert_eq!(g("PRODUCT(A2:A4)"), "0");
    assert_eq!(ev("PRODUCT(2,TRUE,\"3\")"), "6");
    assert_eq!(ev("PRODUCT(2,\"x\")"), V);
    assert_eq!(g("PRODUCT(B1:B3)"), NA);
    // A missing argument is passed over (specs/0071 ruling G 3); an empty
    // value a function gives is 0.
    assert_eq!(ev("PRODUCT(2,,3)"), "6");
    assert_eq!(ev("PRODUCT(2,)"), "2");
    assert_eq!(ev("PRODUCT(,)"), "0");
    assert_eq!(g("PRODUCT(IFERROR(A4,0),4)"), "0");
    assert_eq!(ev("STDEV(2,4,6)"), "2");
    assert_eq!(ev("VAR(2,4,6)"), "4");
    assert_eq!(ev("STDEVP(1,3)"), "1");
    assert_eq!(ev("VARP(1,2,3,4)"), "1.25");
    assert_eq!(ev("VAR(TRUE,\"3\")"), "2");
    // STDEV and VAR need two numbers, STDEVP and VARP one.
    assert_eq!(ev("STDEV(1)"), "#DIV/0!");
    assert_eq!(ev("VAR(1)"), "#DIV/0!");
    assert_eq!(ev("STDEVP(1)"), "0");
    assert_eq!(g("VARP(A2:A4)"), "#DIV/0!");
    assert_eq!(g("STDEVP(A2:A4)"), "#DIV/0!");
    assert_eq!(g("STDEV(B1:B3)"), NA);
    assert_eq!(g("VAR(C1:C4,1/0)"), "#DIV/0!");
}

#[test]
fn count_takes_numbers_and_never_an_error() {
    assert_eq!(g("COUNT(A1:A6)"), "2");
    assert_eq!(g("COUNT(A:A)"), "2");
    // An error cell does not count and is not the result.
    assert_eq!(g("COUNT(B1:B3)"), "2");
    // Written: a number, a boolean and a text that reads as a number or a
    // date count; another text and an error do not.
    assert_eq!(ev("COUNT(1,TRUE,\"2\",\"x\",#N/A)"), "3");
    assert_eq!(ev("COUNT(\"2020-01-15\")"), "1");
    assert_eq!(ev("COUNT(1/0)"), "0");
    // Chosen: a missing argument and a function's empty value count.
    assert_eq!(ev("COUNT(1,)"), "2");
    assert_eq!(g("COUNT(IFERROR(A4,0))"), "1");
    assert_eq!(
        eval_in(&mut grid(), "COUNT(\"1/2/2020\")")
            .unwrap_err()
            .class,
        Class::DateTextNotRead
    );
}

#[test]
fn countblank_counts_empty_cells_and_the_empty_text() {
    let mut grid = grid().with("", 7, 1, Value::Text(String::new()));
    let mut c = |text: &str| show(&eval_in(&mut grid, text).unwrap());
    // A4 is empty and A7 holds the empty text.
    assert_eq!(c("COUNTBLANK(A1:A7)"), "2");
    // Cells past those in use are empty: A8:A10.
    assert_eq!(c("COUNTBLANK(A1:A10)"), "5");
    // A1, A2, A3, A5 and A6 are not blank.
    assert_eq!(c("COUNTBLANK(A:A)"), "1048571");
    // An error cell is not blank and not the result.
    assert_eq!(c("COUNTBLANK(B1:B3)"), "0");
    assert_eq!(c("COUNTBLANK(B4)"), "1");
    // An argument that is not an area.
    assert_eq!(c("COUNTBLANK(1)"), V);
    assert_eq!(c("COUNTBLANK(IFERROR(A4,0))"), V);
}

#[test]
fn averagea_maxa_mina_take_texts_and_booleans_from_an_area() {
    // A1:A6 = 1, "x" (0), TRUE (1), empty (skipped), 4, "2" (0).
    assert_eq!(g("AVERAGEA(A1:A6)"), "1.2");
    assert_eq!(g("MAXA(A1:A6)"), "4");
    assert_eq!(g("MINA(A1:A6)"), "0");
    assert_eq!(g("MINA(A3:A4)"), "1");
    assert_eq!(g("MAXA(A2)"), "0");
    // Nothing taken.
    assert_eq!(g("MAXA(A4)"), "0");
    assert_eq!(g("MINA(A4)"), "0");
    assert_eq!(g("AVERAGEA(A4)"), "#DIV/0!");
    // An error in an area is the result.
    assert_eq!(g("AVERAGEA(B1:B3)"), NA);
    assert_eq!(g("MAXA(B1:B3)"), NA);
    // Written as arguments: read as SUM reads them.
    assert_eq!(ev("AVERAGEA(1,TRUE,\"4\")"), "2");
    assert_eq!(ev("MAXA(\"x\")"), V);
    assert_eq!(ev("MINA(5,#N/A)"), NA);
    // Chosen: a missing argument is 0.
    assert_eq!(ev("AVERAGEA(1,)"), "0.5");
    assert_eq!(ev("MAXA(-1,)"), "0");
}

#[test]
fn small_reads_as_large_does_but_drops_the_fraction_of_k() {
    // C1:C4 = 5, 3, 5, 1.
    assert_eq!(g("SMALL(C1:C4,1)"), "1");
    assert_eq!(g("SMALL(C1:C4,2)"), "3");
    assert_eq!(g("SMALL(C1:C4,3)"), "5");
    assert_eq!(g("SMALL(C1:C4,4)"), "5");
    assert_eq!(g("SMALL(C1:C4,5)"), "#NUM!");
    assert_eq!(g("SMALL(C1:C4,0.5)"), "#NUM!");
    // k from 1 loses its fraction (specs/0071 ruling G 2), where LARGE's is
    // rounded up.
    assert_eq!(g("SMALL(C1:C4,1.2)"), "1");
    assert_eq!(g("SMALL(C1:C4,1.9)"), "1");
    assert_eq!(g("SMALL(C1:C4,2.5)"), "3");
    assert_eq!(g("SMALL(C1:C4,0.9)"), "#NUM!");
    // Above the count before the fraction goes (ruling K 2).
    assert_eq!(g("SMALL(C1:C4,3.9)"), "5");
    assert_eq!(g("SMALL(C1:C4,4.5)"), "#NUM!");
    assert_eq!(g("LARGE(C1:C4,2.1)"), "3");
    assert_eq!(g("LARGE(C1:C4,3.5)"), "1");
    assert_eq!(g("LARGE(C1:C4,4.01)"), "#NUM!");
    assert_eq!(g("SMALL(A1:A6,1)"), "1");
    assert_eq!(ev("SMALL(4,1)"), "4");
    // k's error before the array's.
    assert_eq!(g("SMALL(B1:B3,1)"), NA);
    assert_eq!(g("SMALL(B1:B3,1/0)"), "#DIV/0!");
    // LARGE is unchanged by the shared reader.
    assert_eq!(g("LARGE(C1:C4,2)"), "5");
    assert_eq!(g("LARGE(C1:C4,4)"), "1");
    let r = eval_in(&mut grid(), "SMALL(C1:C4*2,1)").unwrap_err();
    assert_eq!(r.class, Class::ArrayArgument);
    assert_eq!(r.function.as_deref(), Some("SMALL"));
}

#[test]
fn stdevp_varp_and_mina_return_errors() {
    // specs/0068 ruling C 3. B1:B3 = 10, #N/A, 30.
    assert_eq!(g("STDEVP(B1:B3)"), NA);
    assert_eq!(g("VARP(B1:B3)"), NA);
    assert_eq!(ev("STDEVP(1,#DIV/0!)"), "#DIV/0!");
    assert_eq!(ev("VARP(#N/A,1)"), NA);
    assert_eq!(g("MINA(B1:B3)"), NA);
    assert_eq!(g("MINA(A1:A6,B1:B3)"), NA);
}

#[test]
fn subtotal_2_and_102_skip_an_error_cell_as_count_does() {
    // specs/0068 ruling H 5: COUNT's rule for a reference.
    let mut grid = Grid::default()
        .with("", 1, 1, Value::Number(1.0))
        .with("", 2, 1, Value::Error(ErrorValue::NA))
        .with("", 3, 1, Value::Text("x".into()))
        .with("", 4, 1, Value::Number(2.0))
        .with("", 5, 1, Value::Boolean(true));
    let mut run = |text: &str| show(&eval_in(&mut grid, text).unwrap());
    assert_eq!(run("SUBTOTAL(2,A1:A5)"), "2");
    assert_eq!(run("SUBTOTAL(102,A1:A5)"), "2");
    assert_eq!(run("COUNT(A1:A5)"), "2");
    // 3 and 103 count every cell that is not empty, the error among them.
    assert_eq!(run("SUBTOTAL(3,A1:A5)"), "5");
    assert_eq!(run("SUBTOTAL(103,A1:A5)"), "5");
    // The other function numbers still return the error.
    assert_eq!(run("SUBTOTAL(9,A1:A5)"), NA);
    assert_eq!(run("SUBTOTAL(2,A1:A5,A6)"), "2");
    assert_eq!(run("SUBTOTAL(2,1)"), V);
}

#[test]
fn subtotal_2_and_102_part_over_a_row_hidden_by_hand_and_skip_a_nested_one() {
    // specs/0068 ruling J 1. A1:A4 = 1, 2, 3, 4.
    let base = || {
        (1..=4u32).fold(Grid::default(), |g, i| {
            g.with("", i, 1, Value::Number(f64::from(i)))
        })
    };
    let v = |grid: &mut Grid, t: &str| show(&eval_in(grid, t).unwrap());
    // Row 2 hidden by hand: 2 reads it, 102 skips it.
    let mut hidden = Grid {
        rows: vec![(String::new(), 2, RowState::HiddenByHand)],
        ..base()
    };
    assert_eq!(v(&mut hidden, "SUBTOTAL(2,A1:A4)"), "4");
    assert_eq!(v(&mut hidden, "SUBTOTAL(102,A1:A4)"), "3");
    // Row 2 filtered: both skip it.
    let mut filtered = Grid {
        rows: vec![(String::new(), 2, RowState::Filtered)],
        ..base()
    };
    assert_eq!(v(&mut filtered, "SUBTOTAL(2,A1:A4)"), "3");
    assert_eq!(v(&mut filtered, "SUBTOTAL(102,A1:A4)"), "3");
    // A3 holds a SUBTOTAL, as the caller says: both skip it, and 102
    // also skips row 2 hidden by hand.
    let mut nested = Grid {
        subtotals: vec![(String::new(), 3, 1)],
        ..base()
    };
    assert_eq!(v(&mut nested, "SUBTOTAL(2,A1:A4)"), "3");
    assert_eq!(v(&mut nested, "SUBTOTAL(102,A1:A4)"), "3");
    assert_eq!(v(&mut nested, "COUNT(A1:A4)"), "4");
    let mut both = Grid {
        subtotals: vec![(String::new(), 3, 1)],
        rows: vec![(String::new(), 2, RowState::HiddenByHand)],
        ..base()
    };
    assert_eq!(v(&mut both, "SUBTOTAL(2,A1:A4)"), "3");
    assert_eq!(v(&mut both, "SUBTOTAL(102,A1:A4)"), "2");
}

#[test]
fn rank_avg_is_the_mean_of_the_ranks_of_equal_numbers() {
    // specs/0074 P3. C1:C4 = 5, 3, 5, 1.
    for (arguments, expected) in [
        ("5,C1:C4", "1.5"),
        ("3,C1:C4", "3"),
        ("1,C1:C4", "4"),
        ("5,C1:C4,1", "3.5"),
        ("1,C1:C4,1", "1"),
        ("3,C1:C4,-1", "2"),
        ("5,C1:C4,", "1.5"),
        ("\"5\",C1:C4", "1.5"),
        // RANK's errors.
        ("4,C1:C4", NA),
        ("5,5", V),
        ("10,B1:B3", NA),
        ("#DIV/0!,C1:C4", "#DIV/0!"),
        ("5,C1:C4,\"x\"", V),
    ] {
        assert_eq!(
            g(&format!("_xlfn.RANK.AVG({arguments})")),
            expected,
            "{arguments}"
        );
    }
    let mut three = Grid::default();
    for row in 1..=3 {
        three = three.with("", row, 1, Value::Number(2.0));
    }
    let v = eval_in(&mut three, "_xlfn.RANK.AVG(2,A1:A3)").unwrap();
    assert_eq!(show(&v), "2");
}

/// A formula's value over A1, A2 and on, as a double.
fn of_column(numbers: &[f64], text: &str) -> f64 {
    let mut grid = Grid::default();
    for (row, &n) in (1..).zip(numbers) {
        grid = grid.with("", row, 1, Value::Number(n));
    }
    match eval_in(&mut grid, text) {
        Ok(Value::Number(n)) => n,
        other => panic!("{text}: {other:?}"),
    }
}

#[test]
fn a_spread_of_numbers_far_from_0_keeps_its_digits() {
    // specs/0075 ruling K 1: the exact values of these doubles, rounded once,
    // by Python's whole numbers. 0.4.0 lost digits from the 10th on.
    let cases: [([f64; 3], [f64; 4]); 2] = [
        (
            [1000000.1, 1000000.2, 1000000.4],
            [
                0.023_333_333_341_870_457,
                0.015_555_555_561_246_971,
                0.152_752_523_193_138_95,
                0.124_721_912_915_281_13,
            ],
        ),
        (
            [100000000.1, 100000000.2, 100000000.4],
            [
                0.023_333_335_022_131_64,
                0.015_555_556_681_421_093,
                0.152_752_528_693_084_62,
                0.124_721_917_405_967_96,
            ],
        ),
    ];
    for (numbers, wanted) in cases {
        for (names, want) in [
            (["VAR(", "SUBTOTAL(10,", "SUBTOTAL(110,"], wanted[0]),
            (["VARP(", "SUBTOTAL(11,", "SUBTOTAL(111,"], wanted[1]),
            (["STDEV(", "SUBTOTAL(7,", "SUBTOTAL(107,"], wanted[2]),
            (["STDEVP(", "SUBTOTAL(8,", "SUBTOTAL(108,"], wanted[3]),
        ] {
            for name in names {
                let text = format!("{name}A1:A3)");
                assert_eq!(of_column(&numbers, &text), want, "{text} {numbers:?}");
            }
        }
    }
}

#[test]
fn a_deviation_ends_where_its_variance_does() {
    // specs/0075 ruling L 6: as 0.4.0, though the deviation could be held.
    for f in ["STDEV", "STDEVP", "VAR", "VARP"] {
        assert_eq!(ev(&format!("{f}(1E200,-1E200)")), "#NUM!", "{f}");
        assert_eq!(ev(&format!("{f}(1E-200,3E-200)")), "0", "{f}");
        // Further apart than the largest double.
        assert_eq!(ev(&format!("{f}(1.7E308,-1.7E308)")), "#NUM!", "{f}");
    }
    assert_eq!(
        of_column(&[1e150, -1e150], "STDEV(A1:A2)"),
        1.414213562373095e150
    );
    assert_eq!(of_column(&[1e150, -1e150], "STDEVP(A1:A2)"), 1e150);
    assert_eq!(
        of_column(&[1e-150, 3e-150], "STDEV(A1:A2)"),
        1.4142135623730952e-150
    );
    assert_eq!(
        of_column(&[1e-150, 3e-150], "STDEVP(A1:A2)"),
        1.0000000000000001e-150
    );
}

/// Column A holds its row's number in every row.
struct EveryRow;

impl Cells for EveryRow {
    fn value(&mut self, cell: &Cell) -> Option<Value> {
        Some(Value::Number(f64::from(cell.row)))
    }

    fn used(&mut self, _: Option<&Sheet>) -> Option<(u32, u32)> {
        Some((1_048_576, 1))
    }
}

#[test]
fn a_spread_over_a_column_of_every_row() {
    // The largest list one column gives. Of 1 to n the variance over n is
    // (n^2 - 1) / 12, over n - 1 it is n (n + 1) / 12.
    for (text, want) in [
        ("VARP(A:A)", 91_625_968_981.25),
        ("VAR(A:A)", 1_048_576.0 * 1_048_577.0 / 12.0),
    ] {
        let formula = parse(text).expect(text);
        let got = evaluate(&formula, &mut EveryRow);
        assert_eq!(got, Ok(Value::Number(want)), "{text}");
    }
}

#[test]
fn stdeva_and_its_three_take_values_as_averagea() {
    // A1:A6 = 1, "x" (0), TRUE (1), empty (skipped), 4, "2" (0).
    for (f, want, of_three) in [
        ("STDEVA", "1.6431676725155", "1.73205080756888"),
        ("STDEVPA", "1.46969384566991", "1.4142135623731"),
        ("VARA", "2.7", "3"),
        ("VARPA", "2.16", "2"),
    ] {
        assert_eq!(g(&format!("{f}(A1:A6)")), want, "{f}");
        assert_eq!(ev(&format!("{f}(1,TRUE,\"4\")")), of_three, "{f}");
        assert_eq!(g(&format!("{f}(B1:B3)")), NA, "{f}");
        assert_eq!(ev(&format!("{f}(\"x\",1/0)")), V, "{f}");
        assert_eq!(g(&format!("{f}(A4)")), "#DIV/0!", "{f}");
        let one = if f.contains('P') { "0" } else { "#DIV/0!" };
        assert_eq!(ev(&format!("{f}(5)")), one, "{f}");
    }
    assert_eq!(ev("VARPA(2,)"), "1");
    assert_eq!(ev("VARPA(1.7E308,-1.7E308)"), "#NUM!");
}
