//! Tests of the seven functions of lookup and reference (`specs/0063`,
//! "Lookup and the comparison (P4)"): each function, each documented and
//! chosen rule, and each limit at, below and above its boundary (ruling
//! L). No corpus is read.

use crate::eval::tests::{Grid, NA, RF, V, eval_in, show};
use crate::eval::{Class, Value};

/// A1:A5 = 10..50 ascending; B1:B5 = "a".."e"; C1:C5 = 50..10
/// descending; D1:D6 = 1, "x", 3, TRUE, empty, 6; E1:E3 = "apple",
/// "Banana", "cherry"; F1:F3 = 1, "1", 2; G1:I1 = 5, 7, 9; H2:H6 = 5, 1,
/// 4, 2, 3 (unsorted).
fn grid() -> Grid {
    let mut grid = Grid::default();
    for i in 1..=5u32 {
        let n = f64::from(i * 10);
        grid = grid
            .with("", i, 1, Value::Number(n))
            .with(
                "",
                i,
                2,
                Value::Text(char::from(b'a' + i as u8 - 1).to_string()),
            )
            .with("", i, 3, Value::Number(60.0 - n));
    }
    let t = |s: &str| Value::Text(s.into());
    grid.with("", 1, 4, Value::Number(1.0))
        .with("", 2, 4, t("x"))
        .with("", 3, 4, Value::Number(3.0))
        .with("", 4, 4, Value::Boolean(true))
        .with("", 6, 4, Value::Number(6.0))
        .with("", 1, 5, t("apple"))
        .with("", 2, 5, t("Banana"))
        .with("", 3, 5, t("cherry"))
        .with("", 1, 6, Value::Number(1.0))
        .with("", 2, 6, t("1"))
        .with("", 3, 6, Value::Number(2.0))
        .with("", 1, 7, Value::Number(5.0))
        .with("", 1, 8, Value::Number(7.0))
        .with("", 1, 9, Value::Number(9.0))
        .with("", 2, 8, Value::Number(5.0))
        .with("", 3, 8, Value::Number(1.0))
        .with("", 4, 8, Value::Number(4.0))
        .with("", 5, 8, Value::Number(2.0))
        .with("", 6, 8, Value::Number(3.0))
}

fn g(text: &str) -> String {
    match eval_in(&mut grid(), text) {
        Ok(v) => show(&v),
        Err(r) => panic!("{text:?}: {r:?}"),
    }
}

fn q(text: &str) -> String {
    format!("{text:?}")
}

fn class(grid: &mut Grid, text: &str) -> Class {
    eval_in(grid, text).unwrap_err().class
}

#[test]
fn index_picks_a_cell_a_row_or_a_column() {
    assert_eq!(g("INDEX(A1:B5,2,2)"), q("b"));
    assert_eq!(g("INDEX(A1:B5,1,1)"), "10");
    // Rows 4, 5 and 6 of five; columns 1, 2 and 3 of two.
    assert_eq!(g("INDEX(A1:B5,4,2)"), q("d"));
    assert_eq!(g("INDEX(A1:B5,5,2)"), q("e"));
    assert_eq!(g("INDEX(A1:B5,6,2)"), RF);
    assert_eq!(g("INDEX(A1:B5,5,1)"), "50");
    assert_eq!(g("INDEX(A1:B5,5,3)"), RF);
    // Row or column 0: the whole column or row.
    assert_eq!(g("SUM(INDEX(A1:B5,0,1))"), "150");
    assert_eq!(g("SUM(INDEX(A1:C5,2,0))"), "60");
    assert_eq!(g("SUM(INDEX(A1:A5,0,0))"), "150");
    // One number: a column's row, a row's column; two dimensions, #REF!
    // (specs/0066 ruling J 7, round 2's R35a).
    assert_eq!(g("INDEX(A1:A5,3)"), "30");
    assert_eq!(g("INDEX(A1:C1,3)"), "50");
    assert_eq!(g("INDEX(A1:C1,4)"), RF);
    assert_eq!(g("SUM(INDEX(A1:C5,2))"), RF);
    // Truncated; negative is #VALUE!.
    assert_eq!(g("INDEX(A1:A5,2.9)"), "20");
    assert_eq!(g("INDEX(A1:A5,-1)"), V);
    // -0.5 truncates to 0: the whole column.
    assert_eq!(g("SUM(INDEX(A1:A5,-0.5))"), "150");
    assert_eq!(g("SUM(INDEX(A1:A5,0.9))"), "150");
    // The area number: 1 alone.
    assert_eq!(g("INDEX(A1:A5,1,1,1)"), "10");
    assert_eq!(g("INDEX(A1:A5,1,1,1.9)"), "10");
    assert_eq!(g("INDEX(A1:A5,1,1,2)"), RF);
    assert_eq!(g("INDEX(A1:A5,1,1,0)"), V);
    // A value written in place of the reference; an error.
    assert_eq!(g("INDEX(5,1)"), "5");
    assert_eq!(g("INDEX(5,1,1)"), "5");
    assert_eq!(g("INDEX(5,2)"), RF);
    assert_eq!(g("INDEX(#N/A,1)"), NA);
    assert_eq!(g("INDEX(A1:A5,#DIV/0!)"), "#DIV/0!");
    // A reference: read by the range operator and by ROW.
    assert_eq!(g("SUM(INDEX(A1:A5,2):A4)"), "90");
    assert_eq!(g("ROW(INDEX(A1:A5,4))"), "4");
    assert_eq!(g("COLUMN(INDEX(A1:C1,3))"), "3");
}

#[test]
fn match_exact_and_its_wildcards() {
    assert_eq!(g("MATCH(30,A1:A5,0)"), "3");
    assert_eq!(g("MATCH(35,A1:A5,0)"), NA);
    assert_eq!(g("MATCH(\"C\",B1:B5,0)"), "3");
    assert_eq!(g("MATCH(\"b*\",E1:E3,0)"), "2");
    assert_eq!(g("MATCH(\"?pple\",E1:E3,0)"), "1");
    assert_eq!(g("MATCH(\"??pple\",E1:E3,0)"), NA);
    assert_eq!(g("MATCH(\"~*\",E1:E3,0)"), NA);
    // One kind against its own alone.
    assert_eq!(g("MATCH(1,F1:F3,0)"), "1");
    assert_eq!(g("MATCH(\"1\",F1:F3,0)"), "2");
    assert_eq!(g("MATCH(TRUE,D1:D6,0)"), "4");
    assert_eq!(g("MATCH(6,D1:D6,0)"), "6");
    // A row; two dimensions; an empty or an error value; no array.
    assert_eq!(g("MATCH(7,G1:I1,0)"), "2");
    assert_eq!(g("MATCH(10,A1:B5,0)"), NA);
    assert_eq!(g("MATCH(Z9,A1:A5,0)"), NA);
    assert_eq!(g("MATCH(#DIV/0!,A1:A5,0)"), "#DIV/0!");
    assert_eq!(g("MATCH(1,,0)"), NA);
    // The type: its sign, an error.
    assert_eq!(g("MATCH(35,A1:A5,0.5)"), "3");
    assert_eq!(g("MATCH(35,C1:C5,-0.5)"), "2");
    assert_eq!(g("MATCH(35,A1:A5,-0)"), NA);
    assert_eq!(g("MATCH(35,A1:A5,0.0001)"), "3");
    assert_eq!(g("MATCH(35,C1:C5,-0.0001)"), "2");
    assert_eq!(g("MATCH(30,A1:A5,\"x\")"), V);
}

#[test]
fn match_approximate_at_each_side_of_the_values() {
    for (x, want) in [
        ("9", NA),
        ("10", "1"),
        ("11", "1"),
        ("49", "4"),
        ("50", "5"),
        ("51", "5"),
        ("1E9", "5"),
    ] {
        assert_eq!(g(&format!("MATCH({x},A1:A5)")), want, "{x}");
        assert_eq!(g(&format!("MATCH({x},A1:A5,1)")), want, "{x}");
    }
    for (x, want) in [
        ("51", NA),
        ("50", "1"),
        ("49", "1"),
        ("11", "4"),
        ("10", "5"),
        ("9", "5"),
    ] {
        assert_eq!(g(&format!("MATCH({x},C1:C5,-1)")), want, "{x}");
    }
    assert_eq!(g("MATCH(\"c\",B1:B5)"), "3");
    assert_eq!(g("MATCH(\"CZ\",B1:B5)"), "3");
    assert_eq!(g("MATCH(\"a\",B1:B5)"), "1");
    assert_eq!(g("MATCH(\"0\",B1:B5)"), NA);
    // A text against numbers, a number against texts: none of its kind.
    assert_eq!(g("MATCH(\"z\",A1:A5)"), NA);
    assert_eq!(g("MATCH(99,B1:B5)"), NA);
}

#[test]
fn the_binary_search_follows_its_documented_steps() {
    // Unsorted H2:H6 = 5, 1, 4, 2, 3: the middle (4) is above 3, so high
    // goes to 2; the middle 1 (5) is above 3: none.
    assert_eq!(g("MATCH(3,H2:H6)"), NA);
    // 4 at the middle is kept, then 2, then 3: the last kept is 5.
    assert_eq!(g("MATCH(4,H2:H6)"), "5");
    // D1:D6 = 1, "x", 3, TRUE, empty, 6: the empty middle steps down past
    // TRUE to below low, so low moves past it.
    assert_eq!(g("MATCH(5,D1:D6)"), "3");
    assert_eq!(g("MATCH(6,D1:D6)"), "6");
    assert_eq!(g("MATCH(\"y\",D1:D6)"), "2");
    assert_eq!(g("MATCH(FALSE,D1:D6)"), NA);
    assert_eq!(g("MATCH(TRUE,D1:D6)"), "4");
}

#[test]
fn vlookup_and_its_column_limits() {
    assert_eq!(g("VLOOKUP(30,A1:B5,2,FALSE)"), q("c"));
    assert_eq!(g("VLOOKUP(35,A1:B5,2)"), q("c"));
    assert_eq!(g("VLOOKUP(35,A1:B5,2,TRUE)"), q("c"));
    assert_eq!(g("VLOOKUP(35,A1:B5,2,FALSE)"), NA);
    assert_eq!(g("VLOOKUP(35,A1:B5,2,0)"), NA);
    assert_eq!(g("VLOOKUP(35,A1:B5,2,)"), NA);
    assert_eq!(g("VLOOKUP(5,A1:B5,2)"), NA);
    // The column: 0, 1, 2, 3 of two; truncated; negative.
    assert_eq!(g("VLOOKUP(30,A1:B5,0)"), V);
    assert_eq!(g("VLOOKUP(30,A1:B5,1)"), "30");
    assert_eq!(g("VLOOKUP(30,A1:B5,2)"), q("c"));
    assert_eq!(g("VLOOKUP(30,A1:B5,3)"), RF);
    assert_eq!(g("VLOOKUP(30,A1:B5,2.9)"), q("c"));
    assert_eq!(g("VLOOKUP(30,A1:B5,0.9)"), V);
    assert_eq!(g("VLOOKUP(30,A1:B5,-1)"), V);
    // An empty cell found is 0; an empty or error value; wildcards.
    assert_eq!(g("VLOOKUP(30,A1:J5,10,FALSE)"), "0");
    assert_eq!(g("VLOOKUP(Z9,A1:B5,2)"), NA);
    assert_eq!(g("VLOOKUP(#N/A,A1:B5,2)"), NA);
    assert_eq!(g("VLOOKUP(\"b*\",E1:F3,2,FALSE)"), q("1"));
    assert_eq!(g("VLOOKUP(30,A1:B5,2,\"x\")"), V);
    assert_eq!(g("VLOOKUP(30,#REF!,2)"), RF);
}

#[test]
fn row_column_and_rows() {
    assert_eq!(g("ROW(C7)"), "7");
    assert_eq!(g("COLUMN(C7)"), "3");
    assert_eq!(g("ROW(B2:D9)"), "2");
    assert_eq!(g("COLUMN(B2:D9)"), "2");
    assert_eq!(g("ROW(XFD1048576)"), "1048576");
    assert_eq!(g("COLUMN(XFD1)"), "16384");
    assert_eq!(g("ROW(1)"), V);
    assert_eq!(g("ROW(#N/A)"), NA);
    assert_eq!(g("ROWS(A1:B5)"), "5");
    assert_eq!(g("ROWS(A:A)"), "1048576");
    assert_eq!(g("ROWS(1:3)"), "3");
    assert_eq!(g("ROWS(5)"), "1");
    assert_eq!(g("ROWS(#N/A)"), NA);
    assert_eq!(class(&mut grid(), "ROWS()"), Class::ArgumentCount);
    // No argument: the own cell, or refused without it.
    let mut own = grid().at(4, 6);
    assert_eq!(show(&eval_in(&mut own, "ROW()").unwrap()), "4");
    assert_eq!(show(&eval_in(&mut own, "COLUMN()").unwrap()), "6");
    assert_eq!(class(&mut grid(), "ROW()"), Class::Area);
    assert_eq!(class(&mut grid(), "1+COLUMN()"), Class::Area);
}

#[test]
fn offset_moves_and_sizes_at_each_side_of_the_sheet() {
    assert_eq!(g("OFFSET(A1,2,1)"), q("c"));
    assert_eq!(g("OFFSET(A1,0,0)"), "10");
    assert_eq!(g("SUM(OFFSET(A1,1,0,3))"), "90");
    assert_eq!(g("SUM(OFFSET(A1,1,0,3,1))"), "90");
    assert_eq!(g("SUM(OFFSET(A1:A2,1,0))"), "50");
    assert_eq!(g("SUM(OFFSET(A1:A2,0,0,,1))"), "30");
    assert_eq!(g("ROW(OFFSET(A1,3,0))"), "4");
    // Height and width: -1, 0, 1; a negative one counts up or left.
    assert_eq!(g("SUM(OFFSET(A5,0,0,-1))"), "50");
    assert_eq!(g("OFFSET(A5,0,0,0)"), RF);
    assert_eq!(g("SUM(OFFSET(A5,0,0,1))"), "50");
    assert_eq!(g("SUM(OFFSET(A5,0,0,-3))"), "120");
    assert_eq!(g("SUM(OFFSET(A3,0,0,-3))"), "60");
    assert_eq!(g("OFFSET(A3,0,0,-4)"), RF);
    assert_eq!(g("OFFSET(A1,0,0,1,0)"), RF);
    assert_eq!(g("SUM(OFFSET(B1,0,0,1,-2))"), "10");
    assert_eq!(g("OFFSET(B1,0,0,1,-3)"), RF);
    // The sheet's edges: one inside, at, one past.
    assert_eq!(g("OFFSET(A2,-1,0)"), "10");
    assert_eq!(g("OFFSET(A1,-1,0)"), RF);
    assert_eq!(g("OFFSET(B1,0,-1)"), "10");
    assert_eq!(g("OFFSET(A1,0,-1)"), RF);
    assert_eq!(g("ROW(OFFSET(A1,1048574,0))"), "1048575");
    assert_eq!(g("ROW(OFFSET(A1,1048575,0))"), "1048576");
    assert_eq!(g("OFFSET(A1,1048576,0)"), RF);
    assert_eq!(g("COLUMN(OFFSET(A1,0,16383))"), "16384");
    assert_eq!(g("OFFSET(A1,0,16384)"), RF);
    assert_eq!(g("OFFSET(A1,0,0,1048577)"), RF);
    assert_eq!(g("OFFSET(A1,1E300,0)"), RF);
    // Truncated; not a reference; errors in order.
    assert_eq!(g("OFFSET(A1,2.9,1.9)"), q("c"));
    assert_eq!(g("OFFSET(5,1,1)"), V);
    assert_eq!(g("OFFSET(#N/A,1,1)"), NA);
    assert_eq!(g("OFFSET(A1,#N/A,0)"), NA);
    assert_eq!(g("OFFSET(A1,0,0,#DIV/0!)"), "#DIV/0!");
}

#[test]
fn the_array_places_of_the_lookup_functions() {
    for own in [None, Some((2, 12))] {
        let mut grid = Grid { own, ..grid() };
        for text in [
            "MATCH(10,A1:A5*1,0)",
            "INDEX(A1:A5+0,1)",
            "VLOOKUP(10,A1:B5&\"\",2)",
            "ROWS(A1:A3*2)",
            "INDEX(IF(TRUE,A1:A5),1)",
        ] {
            assert_eq!(class(&mut grid, text), Class::ArrayArgument, "{text}");
        }
        // References, names, literals pass; the other places take any.
        assert_eq!(class(&mut grid, "MATCH(10,Bad,0)"), Class::Name);
        assert_eq!(class(&mut grid, "INDEX(T[x],1)"), Class::Table);
        let mut v = |t: &str| show(&eval_in(&mut grid, t).unwrap());
        assert_eq!(v("MATCH(5*2,(A1:A5),0)"), "1");
        assert_eq!(v("INDEX(A1:A2:A5,1+1)"), "20");
        assert_eq!(v("VLOOKUP(30,A1:B5,1+1,FALSE)"), q("c"));
        assert_eq!(v("ROWS(2*3)"), "1");
    }
}

#[test]
fn whole_columns_are_searched_over_the_cells_in_use() {
    assert_eq!(g("MATCH(50,A:A,0)"), "5");
    assert_eq!(g("MATCH(1E9,A:A)"), "5");
    assert_eq!(g("VLOOKUP(50,A:B,2,FALSE)"), q("e"));
    assert_eq!(g("MATCH(9,1:1,0)"), "9");
    let mut unbounded = Grid {
        unbounded: true,
        ..grid()
    };
    assert_eq!(
        class(&mut unbounded, "MATCH(50,A:A,0)"),
        Class::UnboundedArea
    );
    assert_eq!(
        show(&eval_in(&mut unbounded, "MATCH(50,A1:A5,0)").unwrap()),
        "5"
    );
}

#[test]
fn index_and_offset_give_a_reference_in_an_array_place() {
    // specs/0065 ruling E 3: MATCH and SUMPRODUCT over INDEX and OFFSET.
    let mut g = grid();
    let ev = |g: &mut Grid, text: &str| {
        show(&eval_in(g, text).unwrap_or_else(|r| panic!("{text:?}: {r:?}")))
    };
    assert_eq!(ev(&mut g, "MATCH(30,INDEX(A1:C5,0,1),0)"), "3");
    assert_eq!(ev(&mut g, "MATCH(\"c\",INDEX(A1:C5,,2),0)"), "3");
    assert_eq!(ev(&mut g, "MATCH(40,OFFSET(A1,1,0,4,1),0)"), "3");
    assert_eq!(ev(&mut g, "SUMPRODUCT(INDEX(A1:C5,0,1))"), "150");
    assert_eq!(
        ev(&mut g, "SUMPRODUCT(OFFSET(A1,0,2,5,1),INDEX(A1:A5,0))"),
        "3500"
    );
    assert_eq!(ev(&mut g, "SUMPRODUCT((INDEX(A1:A5,0)))"), "150");
    // INDEX within INDEX, and a range operator to an INDEX.
    assert_eq!(ev(&mut g, "MATCH(20,INDEX(INDEX(A1:C5,0,1),0),0)"), "2");
    assert_eq!(ev(&mut g, "SUMPRODUCT(A1:INDEX(A1:A5,3))"), "60");
    // A first argument that is not admitted: a literal, an operator over an
    // area, another function's call, or a missing argument.
    for text in [
        "MATCH(3,INDEX(3,1),0)",
        "MATCH(3,INDEX((\"x\"),1),0)",
        "MATCH(20,INDEX(A1:A5*2,0),0)",
        "SUMPRODUCT(OFFSET(INDEX(A1:A5*1,1),0,0))",
        "SUMPRODUCT(INDEX(SUM(A1:A5),1))",
        "SUMPRODUCT(INDEX(,1))",
        "SUMPRODUCT(ROW(A1:A3))",
    ] {
        let r = eval_in(&mut g, text).unwrap_err();
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
    }
}

#[test]
fn a_later_argument_of_index_or_offset_in_an_array_place_is_one_cell() {
    // specs/0065 ruling H 2: in an array place, an argument of INDEX or
    // OFFSET after the first that gives an area of more than one cell is
    // refused; one cell and a value are read as before.
    let mut g = grid().at(2, 10);
    let ev = |g: &mut Grid, text: &str| {
        show(&eval_in(g, text).unwrap_or_else(|r| panic!("{text:?}: {r:?}")))
    };
    assert_eq!(ev(&mut g, "SUMPRODUCT(INDEX(A1:A5,G1))"), "50");
    assert_eq!(ev(&mut g, "SUMPRODUCT(INDEX(A1:A5,H3:H3))"), "10");
    assert_eq!(ev(&mut g, "MATCH(30,OFFSET(A1,0,0,G1,1),0)"), "3");
    assert_eq!(ev(&mut g, "SUMPRODUCT(INDEX(A1:C5,0,1+0))"), "150");
    // Outside an array place: read as before, one cell by implicit
    // intersection at the calling cell's row (H2 holds 5).
    assert_eq!(ev(&mut g, "INDEX(A1:A5,H1:H6)"), "50");
    for (text, function) in [
        ("SUMPRODUCT(INDEX(A1:A5,H2:H3))", "INDEX"),
        ("MATCH(20,INDEX(A1:C5,0,G1:H1),0)", "INDEX"),
        ("MATCH(20,OFFSET(A1,H2:H3,0),0)", "OFFSET"),
        ("SUMPRODUCT(OFFSET(A1,0,0,1,G1:G2))", "OFFSET"),
        // Within INDEX's first argument, itself an array place.
        ("MATCH(20,INDEX(INDEX(A1:C5,0,1),H2:H3),0)", "INDEX"),
        ("INDEX(INDEX(A1:A5,H2:H3),1)", "INDEX"),
        // Through a range operator to an INDEX.
        ("SUMPRODUCT(A1:INDEX(A1:A5,H2:H3))", "INDEX"),
    ] {
        let r = eval_in(&mut g, text).unwrap_err();
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
        assert_eq!(r.function.as_deref(), Some(function), "{text}");
    }
}

// specs/0069 P3: HLOOKUP, LOOKUP, COLUMNS, ADDRESS and HYPERLINK, and
// planning's ruling G 1.

/// The grid with K1:O1 = 10..50 and K2:O2 = "a".."e": A1:B5 across.
fn across() -> Grid {
    let mut grid = grid();
    for i in 1..=5u32 {
        grid = grid
            .with("", 1, 10 + i, Value::Number(f64::from(i * 10)))
            .with(
                "",
                2,
                10 + i,
                Value::Text(char::from(b'a' + i as u8 - 1).to_string()),
            );
    }
    grid
}

fn h(text: &str) -> String {
    match eval_in(&mut across(), text) {
        Ok(v) => show(&v),
        Err(r) => panic!("{text:?}: {r:?}"),
    }
}

#[test]
fn hlookup_is_vlookup_across() {
    // The same lookups on A1:B5 and on K1:O2, its transpose.
    for (v, h_text) in [
        ("VLOOKUP(30,A1:B5,2,FALSE)", "HLOOKUP(30,K1:O2,2,FALSE)"),
        ("VLOOKUP(35,A1:B5,2)", "HLOOKUP(35,K1:O2,2)"),
        ("VLOOKUP(35,A1:B5,2,FALSE)", "HLOOKUP(35,K1:O2,2,FALSE)"),
        ("VLOOKUP(35,A1:B5,2,)", "HLOOKUP(35,K1:O2,2,)"),
        ("VLOOKUP(5,A1:B5,2)", "HLOOKUP(5,K1:O2,2)"),
        ("VLOOKUP(99,A1:B5,1)", "HLOOKUP(99,K1:O2,1)"),
    ] {
        assert_eq!(h(v), h(h_text), "{h_text}");
    }
    assert_eq!(h("HLOOKUP(35,K1:O2,2)"), q("c"));
    // The row: 0, 1, 2, 3 of two; truncated; negative; both ends.
    assert_eq!(h("HLOOKUP(30,K1:O2,0)"), V);
    assert_eq!(h("HLOOKUP(30,K1:O2,1)"), "30");
    assert_eq!(h("HLOOKUP(30,K1:O2,2.9)"), q("c"));
    assert_eq!(h("HLOOKUP(30,K1:O2,3)"), RF);
    assert_eq!(h("HLOOKUP(30,K1:O2,-1)"), V);
    assert_eq!(h("HLOOKUP(30,K1:O2,1E308)"), RF);
    assert_eq!(h("HLOOKUP(30,K1:O2,-1E308)"), V);
    // An empty cell found is 0; an empty or error value.
    assert_eq!(h("HLOOKUP(30,K1:O3,3,FALSE)"), "0");
    assert_eq!(h("HLOOKUP(Z9,K1:O2,2)"), NA);
    assert_eq!(h("HLOOKUP(#N/A,K1:O2,2)"), NA);
    assert_eq!(h("HLOOKUP(30,K1:O2,2,\"x\")"), V);
}

#[test]
fn lookup_in_its_vector_form() {
    assert_eq!(g("LOOKUP(35,A1:A5,B1:B5)"), q("c"));
    assert_eq!(g("LOOKUP(50,A1:A5,B1:B5)"), q("e"));
    assert_eq!(g("LOOKUP(99,A1:A5,B1:B5)"), q("e"));
    assert_eq!(g("LOOKUP(\"bb\",B1:B5,A1:A5)"), "20");
    // Below the first, or of no kind present: #N/A.
    assert_eq!(g("LOOKUP(5,A1:A5,B1:B5)"), NA);
    assert_eq!(g("LOOKUP(\"x\",A1:A5,B1:B5)"), NA);
    // Vectors of another direction: read each along its own.
    assert_eq!(g("LOOKUP(7,G1:I1,A1:A3)"), "20");
    assert_eq!(g("LOOKUP(30,A1:A5,G1:I1)"), "9");
    // A result vector of one cell goes the lookup vector's way.
    assert_eq!(g("LOOKUP(30,A1:A5,B1)"), q("c"));
    assert_eq!(g("LOOKUP(7,G1:I1,A1)"), q("a"));
    // Past the result's end, the cell at that place; past the sheet,
    // #REF!; a value too short, #N/A.
    assert_eq!(g("LOOKUP(50,A1:A5,B1:B3)"), q("e"));
    assert_eq!(g("LOOKUP(50,A1:A5,B1048575:B1048576)"), RF);
    assert_eq!(g("LOOKUP(10,A1:A5,7)"), "7");
    assert_eq!(g("LOOKUP(20,A1:A5,7)"), NA);
    // A result of more rows and columns: its first column; wider, its
    // first row.
    assert_eq!(g("LOOKUP(30,A1:A5,B1:C5)"), q("c"));
    assert_eq!(g("LOOKUP(20,A1:A5,G1:I2)"), "7");
    // A lookup vector of more rows and columns is #N/A.
    assert_eq!(g("LOOKUP(10,A1:B5,C1:C5)"), NA);
    // An empty cell found is 0; an empty or error value.
    assert_eq!(g("LOOKUP(30,A1:A5,J1:J5)"), "0");
    assert_eq!(g("LOOKUP(Z9,A1:A5,B1:B5)"), NA);
    assert_eq!(g("LOOKUP(1/0,A1:A5,B1:B5)"), "#DIV/0!");
    assert_eq!(g("LOOKUP(30,#REF!,B1:B5)"), RF);
    assert_eq!(g("LOOKUP(30,A1:A5,#N/A)"), NA);
}

#[test]
fn lookup_in_its_array_form() {
    // Taller than wide: the first column searched, the last read.
    assert_eq!(g("LOOKUP(35,A1:B5)"), q("c"));
    assert_eq!(g("LOOKUP(5,A1:B5)"), NA);
    // Wider than tall: the first row searched, the last read.
    assert_eq!(g("LOOKUP(8,G1:I2)"), "5");
    assert_eq!(g("LOOKUP(9,G1:I2)"), "0");
    // Square: the first column.
    assert_eq!(g("LOOKUP(20,A1:B2)"), q("b"));
    // One cell, and a value.
    assert_eq!(g("LOOKUP(10,A1)"), "10");
    assert_eq!(g("LOOKUP(10,7)"), "7");
    assert_eq!(g("LOOKUP(1,7)"), NA);
    assert_eq!(g("LOOKUP(\"c\",B:B)"), q("c"));
}

#[test]
fn columns_is_rows_across() {
    assert_eq!(g("COLUMNS(A1:C5)"), "3");
    assert_eq!(g("COLUMNS(1:1)"), "16384");
    assert_eq!(g("COLUMNS(A:A)"), "1");
    assert_eq!(g("COLUMNS(5)"), "1");
    assert_eq!(g("COLUMNS(#N/A)"), NA);
    assert_eq!(class(&mut grid(), "COLUMNS()"), Class::ArgumentCount);
}

#[test]
fn the_array_places_of_the_p3_functions() {
    for text in [
        "HLOOKUP(5,G1:I2*1,2)",
        "LOOKUP(10,A1:A5+0,B1:B5)",
        "LOOKUP(10,A1:A5,B1:B5&\"\")",
        "LOOKUP(10,A1:B5*1)",
        "COLUMNS(A1:B2*1)",
    ] {
        assert_eq!(class(&mut grid(), text), Class::ArrayArgument, "{text}");
    }
    assert_eq!(g("HLOOKUP(5,G1:I2,1+1)"), "0");
    assert_eq!(g("LOOKUP(5*6,A1:A5,B1:B5)"), q("c"));
}

#[test]
fn address_gives_each_kind_in_each_style() {
    for (args, text) in [
        ("2,3", "$C$2"),
        ("2,3,1", "$C$2"),
        ("2,3,2", "C$2"),
        ("2,3,3", "$C2"),
        ("2,3,4", "C2"),
        ("2,3,1,FALSE", "R2C3"),
        ("2,3,2,FALSE", "R2C[3]"),
        ("2,3,3,FALSE", "R[2]C3"),
        ("2,3,4,FALSE", "R[2]C[3]"),
        ("2,3,1,TRUE", "$C$2"),
        ("2.9,3.9", "$C$2"),
        ("1,27", "$AA$1"),
        ("1048576,16384", "$XFD$1048576"),
        // abs_num written empty is 1; a1 written empty is FALSE.
        ("2,3,,TRUE", "$C$2"),
        ("2,3,,", "R2C3"),
    ] {
        assert_eq!(g(&format!("ADDRESS({args})")), q(text), "{args}");
    }
    for args in [
        "0,1",
        "1048577,1",
        "1,0",
        "1,16385",
        "1,1,0",
        "1,1,5",
        "1E308,1",
        "-1E308,1",
        "1,1E308",
        "1,-1E308",
        "1,1,1E308",
        "1,1,-1E308",
        "\"x\",1",
    ] {
        assert_eq!(g(&format!("ADDRESS({args})")), V, "{args}");
    }
    assert_eq!(g("ADDRESS(#N/A,1/0)"), NA);
    assert_eq!(g("ADDRESS(1,1,1,\"x\")"), V);
    assert_eq!(g("ADDRESS(1,1,1,TRUE,#N/A)"), NA);
    assert_eq!(class(&mut grid(), "ADDRESS(1)"), Class::ArgumentCount);
}

#[test]
fn address_quotes_a_sheet_name_as_the_repairer_does_but_for_a_full_stop() {
    for (sheet, text) in [
        ("Sheet1", "Sheet1!$C$2"),
        ("Data_2", "Data_2!$C$2"),
        ("My Sheet", "'My Sheet'!$C$2"),
        ("O'Brien", "'O''Brien'!$C$2"),
        // Bare, where the repairer quotes it (specs/0071 ruling K 9).
        ("a.b", "a.b!$C$2"),
        ("a.", "a.!$C$2"),
        // But a full stop first (ruling O 6).
        (".a", "'.a'!$C$2"),
        (".", "'.'!$C$2"),
        ("[Book1].a", "[Book1].a!$C$2"),
        ("A1.b", "A1.b!$C$2"),
        ("1.5", "'1.5'!$C$2"),
        ("a.b c", "'a.b c'!$C$2"),
        ("[Book1]a.b", "[Book1]a.b!$C$2"),
        ("A1", "'A1'!$C$2"),
        ("XFD9", "'XFD9'!$C$2"),
        ("R2C3", "'R2C3'!$C$2"),
        ("rc", "'rc'!$C$2"),
        ("TRUE", "'TRUE'!$C$2"),
        ("false", "'false'!$C$2"),
        ("1abc", "'1abc'!$C$2"),
        ("a-b", "'a-b'!$C$2"),
        ("", "!$C$2"),
        ("[Book1]Sheet1", "[Book1]Sheet1!$C$2"),
        ("[Book1]My Sheet", "'[Book1]My Sheet'!$C$2"),
    ] {
        assert_eq!(
            g(&format!(
                "ADDRESS(2,3,1,TRUE,\"{}\")",
                sheet.replace('"', "\"\"")
            )),
            q(text),
            "{sheet}"
        );
    }
    // The R1C1 style with a sheet, Microsoft's example.
    assert_eq!(
        g("ADDRESS(2,3,1,FALSE,\"[Book1]Sheet1\")"),
        q("[Book1]Sheet1!R2C3")
    );
    // A sheet value that is not a text takes its text.
    assert_eq!(g("ADDRESS(2,3,1,TRUE,5)"), q("'5'!$C$2"));
    assert_eq!(g("ADDRESS(2,3,1,TRUE,A2)"), q("'20'!$C$2"));
}

#[test]
fn hyperlink_gives_its_friendly_name_or_its_link() {
    assert_eq!(
        g("HYPERLINK(\"http://example.com\")"),
        q("http://example.com")
    );
    assert_eq!(g("HYPERLINK(\"http://example.com\",\"go\")"), q("go"));
    assert_eq!(g("HYPERLINK(\"u\",5)"), "5");
    assert_eq!(g("HYPERLINK(\"u\",A2)"), "20");
    assert_eq!(g("HYPERLINK(7)"), "7");
    assert_eq!(g("HYPERLINK(\"u\",)"), "0");
    assert_eq!(g("HYPERLINK(\"u\",Z9)"), "0");
    assert_eq!(g("HYPERLINK(#N/A,\"go\")"), NA);
    assert_eq!(g("HYPERLINK(\"u\",1/0)"), "#DIV/0!");
    assert_eq!(class(&mut grid(), "HYPERLINK()"), Class::ArgumentCount);
}

// INDIRECT (specs/0069 "Lookup (P3)", rulings G 2 to G 4).

/// The grid with J1 = "A3", Data!A3 = 33 and Sheet2!B3 = 7, 'My
/// Sheet'!B3 = 8; names RATE (Data!$A$3), FIVE (5), OFF (an OFFSET), LOOP
/// (calls INDIRECT), INNER (Data!$A$3 through RATE); table T on A1:B5,
/// its header row 1.
fn named() -> Grid {
    let mut grid = grid()
        .with("", 1, 10, Value::Text("A3".into()))
        .with("Data", 3, 1, Value::Number(33.0))
        .with("Sheet2", 3, 2, Value::Number(7.0))
        .with("My Sheet", 3, 2, Value::Number(8.0));
    for (name, text) in [
        ("RATE", "Data!$A$3"),
        ("FIVE", "5"),
        ("OFF", "OFFSET(Data!$A$1,2,0)"),
        ("LOOP", "INDIRECT(\"Data!A1\")"),
        ("INNER", "RATE"),
    ] {
        grid.names
            .insert((String::new(), name.to_string()), text.to_string());
    }
    grid.tables.insert(
        "T".to_string(),
        crate::eval::Table::new(
            None,
            (1, 1),
            (5, 2),
            true,
            false,
            vec!["N".to_string(), "L".to_string()],
        ),
    );
    grid
}

fn n(text: &str) -> String {
    match eval_in(&mut named(), text) {
        Ok(v) => show(&v),
        Err(r) => panic!("{text:?}: {r:?}"),
    }
}

#[test]
fn indirect_reads_each_reference_form() {
    assert_eq!(n("INDIRECT(\"A2\")"), "20");
    assert_eq!(n("INDIRECT(\"$A$2\")"), "20");
    assert_eq!(n("INDIRECT(\"a2\")"), "20");
    assert_eq!(n("INDIRECT(J1)"), "30");
    assert_eq!(n("INDIRECT(\"A\"&3)"), "30");
    assert_eq!(n("INDIRECT(ADDRESS(3,1))"), "30");
    assert_eq!(n("SUM(INDIRECT(\"A1:A5\"))"), "150");
    assert_eq!(n("SUM(INDIRECT(\"A:A\"))"), "150");
    assert_eq!(n("SUM(INDIRECT(\"2:2\"))=SUM(2:2)"), "TRUE");
    assert_eq!(n("SUM(INDIRECT(\"(A1:A2):A3\"))"), "60");
    assert_eq!(n("INDIRECT(\"Sheet2!B3\")"), "7");
    assert_eq!(n("INDIRECT(\"'My Sheet'!B3\")"), "8");
    // Names: a reference, one through another, an OFFSET.
    assert_eq!(n("INDIRECT(\"RATE\")"), "33");
    assert_eq!(n("INDIRECT(\"rate\")"), "33");
    assert_eq!(n("INDIRECT(\"INNER\")"), "33");
    assert_eq!(n("INDIRECT(\"OFF\")"), "33");
    // A table's name alone gives its data, as written; a structured
    // reference is read as written.
    assert_eq!(n("ROWS(INDIRECT(\"T\"))"), "4");
    assert_eq!(n("SUM(INDIRECT(\"T[N]\"))"), "140");
    assert_eq!(n("INDEX(INDIRECT(\"T\"),1,1)"), "20");
    assert_eq!(n("INDEX(INDIRECT(\"T\"),1,1)"), n("INDEX(T,1,1)"));
    // As an area inside another call, in the array places too.
    assert_eq!(n("INDEX(INDIRECT(\"A1:A5\"),2)"), "20");
    assert_eq!(n("ROWS(INDIRECT(\"A1:A3\"))"), "3");
    assert_eq!(n("MATCH(30,INDIRECT(\"A1:A5\"),0)"), "3");
    assert_eq!(n("VLOOKUP(30,INDIRECT(\"A1:B5\"),2)"), q("c"));
    // As a value: one cell, or implicit intersection.
    let mut own = Grid {
        own: Some((2, 12)),
        ..named()
    };
    assert_eq!(
        show(&eval_in(&mut own, "INDIRECT(\"A1:A5\")").unwrap()),
        "20"
    );
    assert_eq!(class(&mut named(), "INDIRECT(\"A1:A5\")"), Class::Area);
}

#[test]
fn indirect_gives_ref_where_excel_does_for_every_workbook() {
    for text in [
        "INDIRECT(\"\")",
        "INDIRECT(\"1+1\")",
        "INDIRECT(\"SUM(A1)\")",
        "INDIRECT(\"=A1\")",
        "INDIRECT(\"5\")",
        "INDIRECT(\"\"\"A1\"\"\")",
        "INDIRECT(\"A1+\")",
        "INDIRECT(\"FIVE\")",
        "INDIRECT(\"NOPE\")",
        "INDIRECT(\"R1C1\")",
        "INDIRECT(\"Sheet1:Sheet3!A1\")",
        "INDIRECT(\"#REF!A1\")",
        "INDIRECT(5)",
        "INDIRECT(TRUE)",
        "INDIRECT(Z9)",
    ] {
        assert_eq!(n(text), RF, "{text}");
    }
    assert_eq!(n("INDIRECT(#N/A)"), NA);
    assert_eq!(n("INDIRECT(#N/A,1/0)"), NA);
    assert_eq!(n("INDIRECT(\"A1\",1/0)"), "#DIV/0!");
    assert_eq!(n("INDIRECT(\"A1\",TRUE)"), "10");
    assert_eq!(n("INDIRECT(\"A1\",1)"), "10");
    // a1 as a number at both ends, a text, a cell.
    assert_eq!(n("INDIRECT(\"A1\",1E308)"), "10");
    assert_eq!(n("INDIRECT(\"A1\",-1E308)"), "10");
    assert_eq!(n("INDIRECT(\"A1\",\"x\")"), V);
    assert_eq!(n("INDIRECT(\"A1\",\"TRUE\")"), "10");
    assert_eq!(n("INDIRECT(\"A1\",D4)"), "10");
}

#[test]
fn indirect_refuses_where_the_answer_depends_on_what_is_not_read() {
    // A name that calls INDIRECT, a refused name, a table not given.
    assert_eq!(class(&mut named(), "INDIRECT(\"LOOP\")"), Class::Name);
    assert_eq!(class(&mut named(), "INDIRECT(\"Bad\")"), Class::Name);
    assert_eq!(class(&mut named(), "INDIRECT(\"U[x]\")"), Class::Table);
    // The intersection, as a written one is.
    assert_eq!(
        class(&mut named(), "SUM(INDIRECT(\"A1:A3 A2:A4\"))"),
        Class::IntersectionOperator
    );
    // A sheet the caller refuses, when it does not say which it holds, takes
    // a written reference's path (ruling G 3); another workbook is #REF! from
    // specs/0076 ruling N 3.
    for sheet in ["Sheet9", "Gone"] {
        let mut refusing = Grid {
            refuse_sheet: Some(sheet.to_string()),
            ..named()
        };
        let written = class(&mut refusing, &format!("[1]{sheet}!A1"));
        assert_eq!(written, Class::CellRefused);
        assert_eq!(
            class(&mut refusing, &format!("INDIRECT(\"{sheet}!A1\")")),
            Class::CellRefused
        );
    }
    // A refusal inside the text is given at INDIRECT's name.
    let r = eval_in(&mut named(), "1+INDIRECT(\"Bad\")").unwrap_err();
    assert_eq!(r.at, 2);
}

/// The cells of [`named`] and the formula in M2, or in another cell.
fn from(own: (u32, u32), text: &str) -> String {
    let mut grid = Grid {
        own: Some(own),
        sheets: Some(vec![
            "Sheet2".into(),
            "My Sheet".into(),
            "Data".into(),
            "Old.xls".into(),
        ]),
        ..named().with("Old.xls", 1, 1, Value::Number(5.0))
    };
    match eval_in(&mut grid, text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {} at {}", r.class.key(), r.at),
    }
}

#[test]
fn indirect_in_the_r1c1_style_reads_each_form() {
    // specs/0076, "The limits (P4)". A1:A5 are 10 to 50; from M2.
    for (text, want) in [
        ("INDIRECT(\"R2C1\",FALSE)", "20"),
        ("INDIRECT(\"r2c1\",FALSE)", "20"),
        ("INDIRECT(\" R2C1 \",FALSE)", "20"),
        ("INDIRECT(\"RC1\",FALSE)", "20"),
        ("INDIRECT(\"R[1]C1\",FALSE)", "30"),
        ("INDIRECT(\"R[-1]C[-12]\",FALSE)", "10"),
        ("INDIRECT(\"R3C[-12]\",FALSE)", "30"),
        ("SUM(INDIRECT(\"R1C1:R3C1\",FALSE))", "60"),
        ("SUM(INDIRECT(\"R3C1:R1C1\",FALSE))", "60"),
        ("SUM(INDIRECT(\"C1\",FALSE))", "150"),
        ("SUM(INDIRECT(\"C[-12]\",FALSE))", "150"),
        ("ROWS(INDIRECT(\"C1\",FALSE))", "1048576"),
        ("COLUMN(INDIRECT(\"C\",FALSE))", "13"),
        ("COLUMNS(INDIRECT(\"R3\",FALSE))", "16384"),
        ("ROW(INDIRECT(\"R\",FALSE))", "2"),
        ("ROW(INDIRECT(\"R[3]\",FALSE))", "5"),
        ("ROWS(INDIRECT(\"R2:R4\",FALSE))", "3"),
        ("COLUMNS(INDIRECT(\"C2:C5\",FALSE))", "4"),
        // A whole column gives the cell of the formula's row, as Excel gave
        // for the empty column of indirect-11.
        ("INDIRECT(\"C1\",FALSE)", "20"),
        ("INDIRECT(\"C281\",FALSE)", "0"),
        // Two forms of two kinds: the area that holds both (ruling Q 6).
        ("COLUMNS(INDIRECT(\"R1C4:C5\",FALSE))", "2"),
        ("ROWS(INDIRECT(\"R1C4:C5\",FALSE))", "1048576"),
        ("ROWS(INDIRECT(\"R1C4:R3\",FALSE))", "3"),
        ("COLUMNS(INDIRECT(\"R1C4:R3\",FALSE))", "16384"),
        ("ROWS(INDIRECT(\"R2:C3\",FALSE))", "1048576"),
        ("ROWS(D1:E:E)", "1048576"),
        // A sheet before it.
        ("INDIRECT(\"Sheet2!R3C2\",FALSE)", "7"),
        ("INDIRECT(\"Sheet2!R[1]C2\",FALSE)", "7"),
        ("INDIRECT(\"'My Sheet'!R3C2\",FALSE)", "8"),
        ("SUM(INDIRECT(\"Sheet2!R1C1:R3C2\",FALSE))", "7"),
        ("INDIRECT(\"Gone!R1C1\",FALSE)", RF),
        ("INDIRECT(\"[1]Sheet2!R3C2\",FALSE)", RF),
        // A name and a table, as the page says.
        ("INDIRECT(\"RATE\",FALSE)", "33"),
        ("SUM(INDIRECT(\"T[N]\",FALSE))", "140"),
        // ADDRESS writes what it reads.
        ("INDIRECT(ADDRESS(3,1,1,FALSE),FALSE)", "30"),
    ] {
        assert_eq!(from((2, 13), text), want, "{text}");
    }
    // The same text from another cell.
    assert_eq!(from((3, 2), "INDIRECT(\"RC[-1]\",FALSE)"), "30");
    assert_eq!(from((4, 2), "INDIRECT(\"RC[-1]\",FALSE)"), "40");
}

#[test]
fn indirect_in_the_r1c1_style_gives_ref_for_any_other_text() {
    for text in [
        "A1",
        "$A$1",
        "A1:B2",
        "1:2",
        "A:A",
        "",
        "5",
        "R0C1",
        "R1C0",
        "R1048577C1",
        "R1C16385",
        "R[-2]C1",
        "RC[-13]",
        "R[1048575]C1",
        "RC[16372]",
        "C[-13]",
        "R[-2]",
        "R[]C1",
        "R[1.5]C1",
        "R[1.5]",
        "C[x]",
        "R1C1:RC[]",
        "R[2+0]",
        "R-1C1",
        "R 1C1",
        "(R1C1)",
        "=R1C1",
        "R1C1,R2C1",
        "(R1C1,R2C1)",
        "R1C1:R2C1:R3C1",
        "R1C1:",
        "R1C1:A2",
        "Sheet2:Sheet3!R1C1",
        "FIVE",
        "R99999999999999999999C1",
        "R[99999999999999999999]C1",
        "R[-99999999999999999999]C1",
    ] {
        let call = format!("SUM(INDIRECT(\"{text}\",FALSE))");
        assert_eq!(from((2, 13), &call), RF, "{text}");
    }
    // The last row and column, by number and by step.
    for text in ["R1048576C1", "R1C16384", "R[1048574]C1", "RC[16371]"] {
        let call = format!("ROWS(INDIRECT(\"{text}\",FALSE))");
        assert_eq!(from((2, 13), &call), "1", "{text}");
    }
}

#[test]
fn indirects_second_argument_says_the_style() {
    // An empty cell is FALSE, as Excel gave (indirect-14); D5 and Z9.
    for style in ["FALSE", "0", "\"FALSE\"", "Z9", "", "1=2"] {
        let r1c1 = format!("INDIRECT(\"R2C1\",{style})");
        assert_eq!(from((2, 13), &r1c1), "20", "{r1c1}");
        let a1 = format!("INDIRECT(\"A2\",{style})");
        assert_eq!(from((2, 13), &a1), RF, "{a1}");
    }
    assert_eq!(from((2, 13), "INDIRECT(\"R2C1\",TRUE)"), RF);
    assert_eq!(from((2, 13), "INDIRECT(\"R2C1\",\"x\")"), V);
    assert_eq!(from((2, 13), "INDIRECT(\"R2C1\",1/0)"), "#DIV/0!");
    assert_eq!(from((2, 13), "INDIRECT(#N/A,FALSE)"), NA);
    assert_eq!(from((2, 13), "INDIRECT(5,FALSE)"), RF);
    // With no own cell a form that counts from it is refused, as ROW() is.
    for text in ["RC1", "R[1]C1", "R1C", "C", "R1C1:R"] {
        let call = format!("INDIRECT(\"{text}\",FALSE)");
        assert_eq!(class(&mut named(), &call), Class::Area, "{text}");
    }
    assert_eq!(n("INDIRECT(\"R2C1\",FALSE)"), "20");
}

#[test]
fn indirect_to_references_joined_by_a_comma_is_ref() {
    // specs/0076 ruling Q 1; indirect-13 is Excel's.
    for text in ["A1,A2", "(A1,A2)", "A1:A2,B1", "A1,NOPE", "A1,5", "RATE,A1"] {
        assert_eq!(n(&format!("SUM(INDIRECT(\"{text}\"))")), RF, "{text}");
    }
    assert_eq!(n("ISREF(INDIRECT(\"A1,A2\"))"), "FALSE");
    // A name that is two areas stays as a written one is.
    let mut two = named().name("", "TWO", "Data!$A$1,Data!$A$3");
    assert_eq!(
        class(&mut two, "SUM(INDIRECT(\"TWO\"))"),
        Class::UnionOperator
    );
}

#[test]
fn indirect_to_a_file_name_is_refused_when_the_sheets_are_not_known() {
    // specs/0076 rulings Q 7 and S 1: this caller does not say what sheets
    // the workbook holds.
    let mut grid = named();
    assert_eq!(grid.sheets, None);
    for text in ["A1", "RATE"] {
        let call = format!("INDIRECT(\"Book1.xlsx!{text}\")");
        assert_eq!(class(&mut grid, &call), Class::CellRefused, "{call}");
    }
}

#[test]
fn indirect_to_a_workbook_by_its_file_name_is_refused() {
    // specs/0076 rulings O 4 and Q 7: it may be the formula's own.
    let refusing = || Grid {
        own: Some((2, 13)),
        refuse_sheet: Some("[Book1.xlsx]Data".into()),
        sheets: Some(vec!["Data".into(), "Old.xls".into()]),
        ..named()
    };
    for text in [
        "INDIRECT(\"[Book1.xlsx]Data!A1\")",
        "INDIRECT(\" [Book1.xlsx]Data!A1\")",
        "INDIRECT(\"'[Book1.xlsx]Data'!A1\")",
        "INDIRECT(\"[Book1.xlsx]Data!R1C1\",FALSE)",
        "SUM(INDIRECT(\"[Book1.xlsx]Data!A1:A3\"))",
        // No cell is read, and it is refused all the same.
        "ROWS(INDIRECT(\"[Book1.xlsx]Data!A1:A3\"))",
        "ROWS(INDIRECT(\"'[Book1.xlsx]Data'!A1:A3\"))",
        "ROWS(INDIRECT(\"[Book1.xlsx]Data!R1:R3\",FALSE))",
        "INDIRECT(\"[Book1.xlsx]Data!RATE\")",
        "INDIRECT(\"'[Book1.xlsx]Data'!RATE\")",
        "INDIRECT(\"Book1.xlsx!RATE\")",
        "INDIRECT(\"'Book 1.XLSM'!RATE\")",
        "INDIRECT(\"Book1.xlsx!A1\")",
        "INDIRECT(\"Book1.xlsx!R1C1\",FALSE)",
        "INDIRECT(\"Book1.xlsx!RATE\",FALSE)",
    ] {
        assert_eq!(class(&mut refusing(), text), Class::CellRefused, "{text}");
    }
    // By its number, with no sheet, and with a name of no file's.
    for text in [
        "[1]Data!A1",
        "[Book1.xlsx]!A1",
        "[]Data!A1",
        "Book1.txt!A1",
        "xls!A1",
    ] {
        let call = format!("INDIRECT(\"{text}\")");
        assert_eq!(
            show(&eval_in(&mut refusing(), &call).unwrap()),
            RF,
            "{text}"
        );
    }
    // A sheet the workbook holds, whatever its name.
    assert_eq!(from((2, 13), "INDIRECT(\"Old.xls!A1\")"), "5");
    assert_eq!(from((2, 13), "INDIRECT(\"Old.xls!R1C1\",FALSE)"), "5");
}

#[test]
fn indirect_to_a_sheet_not_held_or_another_workbook_is_ref() {
    // specs/0076 ruling N 3, as Excel gave (indirect-9 and indirect-10).
    let holding = || Grid {
        sheets: Some(vec!["Sheet2".into(), "My Sheet".into()]),
        ..named()
            .name("", "FAR", "Gone!$A$1")
            .name("", "AWAY", "[1]Sheet2!$A$1")
            .name("", "WIDE", "Sheet2:Sheet3!$A$1")
    };
    let g = |text: &str| match eval_in(&mut holding(), text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    };
    for (text, want) in [
        ("INDIRECT(\"Gone!A1\")", RF),
        ("INDIRECT(\"'Not There'!A1:B2\")", RF),
        ("INDIRECT(\"[1]Sheet2!B3\")", RF),
        ("INDIRECT(\"[1]Gone!B3\")", RF),
        ("INDIRECT(\"FAR\")", RF),
        ("INDIRECT(\"AWAY\")", RF),
        // No cell is read, and it is an error all the same.
        ("ROWS(INDIRECT(\"Gone!A1:A3\"))", RF),
        ("ROWS(INDIRECT(\"[1]Sheet2!A1:A3\"))", RF),
        ("IFERROR(INDIRECT(\"Gone!A1\"),\"none\")", "\"none\""),
        // Held, and the formula's own sheet.
        ("INDIRECT(\"Sheet2!B3\")", "7"),
        ("INDIRECT(\"'My Sheet'!B3\")", "8"),
        ("INDIRECT(\"A2\")", "20"),
        ("ROWS(INDIRECT(\"Sheet2!A1:A3\"))", "3"),
    ] {
        assert_eq!(g(text), want, "{text}");
    }
    // Another workbook is told without the caller's sheets.
    assert_eq!(n("INDIRECT(\"[1]Sheet2!B3\")"), RF);
    // A range of sheets through a name: the caller is not asked.
    let mut grid = holding();
    assert!(eval_in(&mut grid, "ROWS(INDIRECT(\"WIDE\"))").is_ok());
    // A workbook by its file name may be the formula's own: refused as read.
    let mut own = Grid {
        refuse_sheet: Some("[Book1.xlsx]My Data".into()),
        ..holding()
    };
    let text = "INDIRECT(\"'[Book1.xlsx]My Data'!A1\")";
    assert_eq!(class(&mut own, text), Class::CellRefused);
    // The same written in a formula stays refused when a cell is read.
    let mut refusing = Grid {
        refuse_sheet: Some("Gone".into()),
        ..holding()
    };
    assert_eq!(class(&mut refusing, "Gone!A1"), Class::CellRefused);
    assert_eq!(class(&mut refusing, "FAR"), Class::CellRefused);
}
