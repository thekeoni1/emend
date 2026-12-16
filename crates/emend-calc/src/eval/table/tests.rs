//! Tests of table references (`specs/0065` ruling D 4). No corpus is read.

use super::*;
use crate::eval::tests::{Grid, eval_in, show};
use crate::eval::{Class, Sheet};
use crate::value::Value;

fn spec(part: Part, columns: Option<(&str, &str)>) -> Spec {
    Spec {
        part,
        columns: columns.map(|(a, b)| (a.to_string(), b.to_string())),
    }
}

#[test]
fn each_form_is_read() {
    let col = |c| Some((c, c));
    let cases: &[(&str, Option<&str>, Spec)] = &[
        ("Sales[]", Some("Sales"), spec(Part::Data, None)),
        ("Sales[#Data]", Some("Sales"), spec(Part::Data, None)),
        ("Sales[#headers]", Some("Sales"), spec(Part::Headers, None)),
        ("Sales[#Totals]", Some("Sales"), spec(Part::Totals, None)),
        ("Sales[#All]", Some("Sales"), spec(Part::All, None)),
        ("Sales[#This Row]", Some("Sales"), spec(Part::ThisRow, None)),
        ("Sales[@]", Some("Sales"), spec(Part::Short, None)),
        ("Sales[Qty]", Some("Sales"), spec(Part::Data, col("Qty"))),
        ("Sales[[Qty]]", Some("Sales"), spec(Part::Data, col("Qty"))),
        (
            "Sales[[Qty]:[Price]]",
            Some("Sales"),
            spec(Part::Data, Some(("Qty", "Price"))),
        ),
        (
            "Sales[[#Totals],[Qty]]",
            Some("Sales"),
            spec(Part::Totals, col("Qty")),
        ),
        (
            "Sales[[#Headers], [Qty]:[Price]]",
            Some("Sales"),
            spec(Part::Headers, Some(("Qty", "Price"))),
        ),
        (
            "Sales[[#This Row],[Qty]]",
            Some("Sales"),
            spec(Part::ThisRow, col("Qty")),
        ),
        ("[@Qty]", None, spec(Part::Short, col("Qty"))),
        (
            "[@[Unit Price]]",
            None,
            spec(Part::Short, col("Unit Price")),
        ),
        (
            "[@[Qty]:[Price]]",
            None,
            spec(Part::Short, Some(("Qty", "Price"))),
        ),
        (
            "Sales[[#All],[Qty]]",
            Some("Sales"),
            spec(Part::All, col("Qty")),
        ),
        (
            "Sales[[#Data],[Qty]]",
            Some("Sales"),
            spec(Part::Data, col("Qty")),
        ),
        // Escapes.
        (
            "Sales[A'[1']]",
            Some("Sales"),
            spec(Part::Data, col("A[1]")),
        ),
        ("Sales[['#No]]", Some("Sales"), spec(Part::Data, col("#No"))),
    ];
    for (text, name, want) in cases {
        let (got_name, got) = split(text).unwrap_or_else(|| panic!("{text:?} not read"));
        assert_eq!(got_name, *name, "{text:?}");
        assert_eq!(&got, want, "{text:?}");
    }
}

#[test]
fn the_forms_not_listed_are_not_read() {
    for text in [
        "Sales[[#Headers],[#Data]]",
        "Sales[[#Data],[#Totals]]",
        "Sales[#Nope]",
        "Sales[[Qty],[Price]]",
        "Sales[[Qty]:[#Totals]]",
        "Sales[[Qty]",
        "Sales",
        "Sales[@[#Totals]]",
    ] {
        assert_eq!(split(text), None, "{text:?}");
    }
}

/// Sales: A1:B4 on the calling cell's sheet, a header row and a totals
/// row, columns Qty and Price.
fn sales() -> Table {
    Table::new(
        None,
        (1, 1),
        (4, 2),
        true,
        true,
        vec!["Qty".to_string(), "Price".to_string()],
    )
}

fn cells(t: &Table, s: &Spec, own: Option<(u32, u32)>) -> Option<(u32, u32, u32, u32)> {
    match area(t, s, own) {
        Got::Area(a) => {
            let (_, top, left, bottom, right) = a.corners()?;
            Some((top, left, bottom, right))
        }
        _ => None,
    }
}

#[test]
fn each_form_gives_its_area() {
    let t = sales();
    let col = |c| Some((c, c));
    assert_eq!(cells(&t, &spec(Part::Data, None), None), Some((2, 1, 3, 2)));
    assert_eq!(
        cells(&t, &spec(Part::Headers, None), None),
        Some((1, 1, 1, 2))
    );
    assert_eq!(
        cells(&t, &spec(Part::Totals, None), None),
        Some((4, 1, 4, 2))
    );
    assert_eq!(cells(&t, &spec(Part::All, None), None), Some((1, 1, 4, 2)));
    assert_eq!(
        cells(&t, &spec(Part::Data, col("qty")), None),
        Some((2, 1, 3, 1))
    );
    assert_eq!(
        cells(&t, &spec(Part::Data, Some(("Price", "Qty"))), None),
        Some((2, 1, 3, 2))
    );
    assert_eq!(
        cells(&t, &spec(Part::Totals, col("Price")), None),
        Some((4, 2, 4, 2))
    );
    // This row, the column of the calling cell not asked.
    assert_eq!(
        cells(&t, &spec(Part::ThisRow, col("Price")), Some((3, 9))),
        Some((3, 2, 3, 2))
    );
    assert_eq!(
        cells(&t, &spec(Part::ThisRow, None), Some((2, 1))),
        Some((2, 1, 2, 2))
    );
}

#[test]
fn what_a_form_gives_at_each_side_of_its_limits() {
    let t = sales();
    let col = |c| Some((c, c));
    // This row: the header and totals rows and a row outside are #VALUE!.
    for row in [1, 4, 5] {
        assert_eq!(
            area(&t, &spec(Part::ThisRow, col("Qty")), Some((row, 1))),
            Got::Error(ErrorValue::Value),
            "{row}"
        );
    }
    assert_eq!(area(&t, &spec(Part::ThisRow, None), None), Got::Refused);
    // A table on another sheet: this row is the calling cell's row
    // (specs/0066 ruling J 12, round 2's R67b).
    let mut other = sales();
    other.sheet = Some(Sheet::named("Data"));
    assert!(matches!(
        area(&other, &spec(Part::ThisRow, None), Some((2, 1))),
        Got::Area(_)
    ));
    // The short form is #REF!, wherever the calling cell is (R66a, R67a,
    // R66e).
    for own in [Some((2, 1)), Some((9, 9)), None] {
        assert_eq!(
            area(&t, &spec(Part::Short, col("Qty")), own),
            Got::Error(ErrorValue::Ref)
        );
    }
    assert!(matches!(
        area(&other, &spec(Part::Data, None), None),
        Got::Area(_)
    ));
    // No header row, no totals row.
    let mut bare = sales();
    bare.header = false;
    bare.totals = false;
    assert_eq!(
        area(&bare, &spec(Part::Headers, None), None),
        Got::Error(ErrorValue::Ref)
    );
    assert_eq!(
        area(&bare, &spec(Part::Totals, None), None),
        Got::Error(ErrorValue::Ref)
    );
    assert_eq!(
        cells(&bare, &spec(Part::Data, None), None),
        Some((1, 1, 4, 2))
    );
    assert_eq!(
        cells(&bare, &spec(Part::ThisRow, None), Some((1, 1))),
        Some((1, 1, 1, 2))
    );
    // A column the table does not hold.
    assert_eq!(
        area(&t, &spec(Part::Data, col("Nope")), None),
        Got::Error(ErrorValue::Ref)
    );
    // Columns not as many as the area's.
    let mut short = sales();
    short.columns.pop();
    assert_eq!(area(&short, &spec(Part::Data, None), None), Got::Refused);
    // A table of a header and a totals row alone has no data.
    let thin = Table::new(None, (1, 1), (2, 1), true, true, vec!["Qty".to_string()]);
    assert_eq!(
        area(&thin, &spec(Part::Data, None), None),
        Got::Error(ErrorValue::Ref)
    );
}

fn grid() -> Grid {
    Grid::default()
        .with("", 1, 1, Value::Text("Qty".to_string()))
        .with("", 1, 2, Value::Text("Price".to_string()))
        .with("", 2, 1, Value::Number(2.0))
        .with("", 2, 2, Value::Number(10.0))
        .with("", 3, 1, Value::Number(3.0))
        .with("", 3, 2, Value::Number(20.0))
        .with("", 4, 1, Value::Number(5.0))
        .table("Sales", sales())
        .table("", sales())
}

#[test]
fn a_table_reference_in_a_formula() {
    let ev = |g: &mut Grid, text: &str| {
        show(&eval_in(g, text).unwrap_or_else(|r| panic!("{text:?}: {r:?}")))
    };
    let mut g = grid().at(3, 3);
    assert_eq!(ev(&mut g, "SUM(Sales[Qty])"), "5");
    assert_eq!(ev(&mut g, "Sales[[#Totals],[Qty]]"), "5");
    assert_eq!(ev(&mut g, "COUNTA(Sales[#Headers])"), "2");
    assert_eq!(ev(&mut g, "ROWS(Sales[])"), "2");
    assert_eq!(ev(&mut g, "ROWS(Sales[#All])"), "4");
    assert_eq!(
        ev(&mut g, "[[#This Row],[Qty]]*Sales[[#This Row],[Price]]"),
        "60"
    );
    assert_eq!(ev(&mut g, "Sales[[#This Row],[Price]]"), "20");
    // The short form stored in a file is #REF! (specs/0066 ruling J 12).
    assert_eq!(ev(&mut g, "[@Qty]*[@Price]"), "#REF!");
    assert_eq!(ev(&mut g, "Sales[@Price]"), "#REF!");
    assert_eq!(ev(&mut g, "SUM(Sales[[Qty]:[Price]])"), "35");
    assert_eq!(ev(&mut g, "Sales[Nope]"), "#REF!");
    let mut g = grid().at(1, 3);
    assert_eq!(ev(&mut g, "Sales[[#This Row],[Qty]]"), "#VALUE!");
    // Refused: a table not given, a form not read, this row with no
    // calling cell.
    let mut g = grid().at(3, 3);
    for text in ["Other[Qty]", "Sales[[#Headers],[#Data]]"] {
        assert_eq!(
            eval_in(&mut g, text).unwrap_err().class,
            Class::Table,
            "{text:?}"
        );
    }
    let mut g = grid();
    let r = eval_in(&mut g, "1+Sales[[#This Row],[Qty]]").unwrap_err();
    assert_eq!((r.class, r.at), (Class::Table, 2));
}

#[test]
fn a_table_that_is_no_area_of_the_grid_is_refused() {
    // specs/0065 ruling H 4: no sum of the caller's rows and columns
    // overflows; a table outside the grid is refused.
    use crate::eval::area::{MAX_COLUMN, MAX_ROW};
    let one = |n: usize| (0..n).map(|i| format!("C{i}")).collect::<Vec<_>>();
    let all = |t: &Table| area(t, &spec(Part::All, None), None);
    // The grid's corners: read.
    let corner = Table::new(
        None,
        (MAX_ROW - 1, MAX_COLUMN),
        (MAX_ROW, MAX_COLUMN),
        true,
        false,
        one(1),
    );
    assert!(matches!(all(&corner), Got::Area(_)));
    assert!(matches!(
        area(&corner, &spec(Part::Data, None), None),
        Got::Area(_)
    ));
    let first = Table::new(None, (1, 1), (2, 1), true, false, one(1));
    assert!(matches!(all(&first), Got::Area(_)));
    // Row or column 0, past the last row or column, and u32::MAX: refused.
    for (top_left, bottom_right, columns) in [
        ((0, 1), (2, 1), 1),
        ((1, 0), (2, 0), 1),
        ((1, 1), (MAX_ROW + 1, 1), 1),
        ((1, 1), (2, MAX_COLUMN + 1), MAX_COLUMN as usize + 1),
        ((u32::MAX, 1), (u32::MAX, 1), 1),
        ((1, 0), (1, u32::MAX), 1),
    ] {
        let t = Table::new(None, top_left, bottom_right, true, true, one(columns));
        for part in [Part::All, Part::Data, Part::Headers, Part::Totals] {
            assert_eq!(
                area(&t, &spec(part, None), None),
                Got::Refused,
                "{top_left:?} {bottom_right:?}"
            );
        }
        assert_eq!(
            area(&t, &spec(Part::Data, Some(("C0", "C0"))), None),
            Got::Refused
        );
    }
}
