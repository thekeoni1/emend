//! Tests of the twelve database functions: the five of `specs/0070`,
//! "Database (P2)", and planning's ruling F, and the seven of `specs/0076`,
//! "Database, information and text (P3)", and its ruling N. Each value is counted by hand from the
//! fictional grid below. No corpus is read.

use crate::eval::tests::{Grid, NA, V, eval_in, show};
use crate::eval::{Class, Table};
use crate::value::{ErrorValue, Value};

const DIV0: &str = "#DIV/0!";
const NUM: &str = "#NUM!";
const FIVE: [&str; 5] = ["DSUM", "DAVERAGE", "DCOUNT", "DMAX", "DMIN"];

/// The database A1:E7, a header row over six records:
///
/// | Name    | Kind  | Qty | Price   | Date  |
/// |---------|-------|-----|---------|-------|
/// | Apple   | Fruit | 10  | 1.5     | 45000 |
/// | Apricot | Fruit | 20  | 2.5     | 45010 |
/// | Banana  | Fruit | 30  | "n/a"   | 45020 |
/// | Carrot  | Veg   | 40  | TRUE    |       |
/// | Cabbage | Veg   | 50  | #DIV/0! | 45040 |
/// | Ab      | Veg   | 60  | "7"     | 45050 |
///
/// 45000 is 2023-03-15 and 45020 is 2023-04-04. Criteria go in G1 on,
/// given to each test by [`with`].
fn grid() -> Grid {
    let t = |s: &str| Value::Text(s.to_string());
    let n = Value::Number;
    let rows: [[Value; 5]; 7] = [
        [t("Name"), t("Kind"), t("Qty"), t("Price"), t("Date")],
        [t("Apple"), t("Fruit"), n(10.0), n(1.5), n(45000.0)],
        [t("Apricot"), t("Fruit"), n(20.0), n(2.5), n(45010.0)],
        [t("Banana"), t("Fruit"), n(30.0), t("n/a"), n(45020.0)],
        [
            t("Carrot"),
            t("Veg"),
            n(40.0),
            Value::Boolean(true),
            Value::Empty,
        ],
        [
            t("Cabbage"),
            t("Veg"),
            n(50.0),
            Value::Error(ErrorValue::Div0),
            n(45040.0),
        ],
        [t("Ab"), t("Veg"), n(60.0), t("7"), n(45050.0)],
    ];
    let mut grid = Grid::default();
    for (r, row) in rows.into_iter().enumerate() {
        for (c, v) in row.into_iter().enumerate() {
            if v != Value::Empty {
                let (r, c) = (
                    u32::try_from(r).expect("small"),
                    u32::try_from(c).expect("small"),
                );
                grid = grid.with("", r + 1, c + 1, v);
            }
        }
    }
    grid
}

/// The grid with criteria cells (row, column, value) added; G is 7.
fn with(criteria: &[(u32, u32, Value)]) -> Grid {
    criteria
        .iter()
        .fold(grid(), |g, (r, c, v)| g.with("", *r, *c, v.clone()))
}

fn text(s: &str) -> Value {
    Value::Text(s.to_string())
}

/// The criteria G1:G2 of one header and one condition.
fn one(header: &str, condition: Value) -> Grid {
    with(&[(1, 7, text(header)), (2, 7, condition)])
}

fn shown(grid: &mut Grid, formula: &str) -> String {
    match eval_in(grid, formula) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    }
}

/// The records of A1:E7 that pass G1:G2 holding `header` over
/// `condition`, counted by `DCOUNT` with no field.
fn passing(header: &str, condition: Value) -> String {
    shown(&mut one(header, condition), "DCOUNT(A1:E7,,G1:G2)")
}

/// Each of the five over `args`, in the order of [`FIVE`].
fn each(grid: &mut Grid, args: &str) -> [String; 5] {
    FIVE.map(|f| shown(grid, &format!("{f}({args})")))
}

#[test]
fn each_function_by_field_name() {
    // Kind "Fruit": Qty 10, 20 and 30.
    let mut g = one("Kind", text("Fruit"));
    assert_eq!(
        each(&mut g, "A1:E7,\"Qty\",G1:G2"),
        ["60", "20", "3", "30", "10"]
    );
    // The name with its case ignored, in the criteria's header too.
    assert_eq!(
        each(&mut g, "A1:E7,\"qTY\",G1:G2"),
        ["60", "20", "3", "30", "10"]
    );
    let mut g = one("KIND", text("fruit"));
    assert_eq!(
        each(&mut g, "A1:E7,\"Qty\",G1:G2"),
        ["60", "20", "3", "30", "10"]
    );
}

#[test]
fn each_function_by_field_number() {
    let mut g = one("Kind", text("Fruit"));
    assert_eq!(each(&mut g, "A1:E7,3,G1:G2"), ["60", "20", "3", "30", "10"]);
    // The last column, Date, and the first, Name, of texts alone.
    assert_eq!(
        each(&mut g, "A1:E7,5,G1:G2"),
        ["135030", "45010", "3", "45020", "45000"]
    );
    assert_eq!(each(&mut g, "A1:E7,1,G1:G2"), ["0", DIV0, "0", "0", "0"]);
}

#[test]
fn the_field_out_of_range_or_not_found() {
    let mut g = one("Kind", text("Fruit"));
    for field in ["0", "-1", "6", "1E308", "-1E308", "\"nope\"", "\"\"", "0.5"] {
        assert_eq!(
            each(&mut g, &format!("A1:E7,{field},G1:G2")),
            [V; 5],
            "{field}"
        );
    }
}

#[test]
fn a_fractional_field_is_truncated() {
    let mut g = one("Kind", text("Fruit"));
    assert_eq!(
        each(&mut g, "A1:E7,3.9,G1:G2"),
        ["60", "20", "3", "30", "10"]
    );
    assert_eq!(each(&mut g, "A1:E7,5.999,G1:G2")[2], "3");
}

/// A database H!A1:F3 whose headers are a number 3, TRUE, an empty
/// cell, #N/A, "Q" and "q", over the records 1 to 6 and 10 to 60; the
/// criteria H!H1:H2 take every record (a header over an empty cell).
fn headers() -> Grid {
    let mut g = Grid::default();
    let heads = [
        Value::Number(3.0),
        Value::Boolean(true),
        Value::Empty,
        Value::Error(ErrorValue::NA),
        text("Q"),
        text("q"),
    ];
    for (c, h) in (1..).zip(heads) {
        if h != Value::Empty {
            g = g.with("H", 1, c, h);
        }
        g = g.with("H", 2, c, Value::Number(f64::from(c)));
        g = g.with("H", 3, c, Value::Number(f64::from(c * 10)));
    }
    g.with("H", 1, 8, text("Q"))
}

#[test]
fn a_number_text_field_is_a_name() {
    let mut g = headers();
    // "3" is the header 3 (column A); 3 is column C.
    assert_eq!(shown(&mut g, "DSUM(H!A1:F3,\"3\",H!H1:H2)"), "11");
    assert_eq!(shown(&mut g, "DSUM(H!A1:F3,3,H!H1:H2)"), "33");
    // A number text that is no header is not a position.
    assert_eq!(shown(&mut g, "DSUM(H!A1:F3,\"2\",H!H1:H2)"), V);
}

#[test]
fn a_logical_or_error_field() {
    let mut g = one("Kind", text("Fruit"))
        .with("", 9, 1, Value::Error(ErrorValue::NA))
        .with("", 9, 2, Value::Boolean(false));
    // TRUE is the first column, Name, whose cells are texts; FALSE is no
    // column (specs/0071 ruling K 12).
    assert_eq!(
        each(&mut g, "A1:E7,TRUE,G1:G2"),
        ["0", "#DIV/0!", "0", "0", "0"]
    );
    assert_eq!(
        each(&mut headers(), "H!A1:F3,TRUE,H!H1:H2"),
        ["11", "5.5", "2", "10", "1"]
    );
    assert_eq!(each(&mut g, "A1:E7,FALSE,G1:G2"), [V; 5]);
    // One in a cell is taken alike (ruling O 7): D5 is TRUE, B9 FALSE.
    assert_eq!(
        each(&mut g, "A1:E7,D5,G1:G2"),
        ["0", "#DIV/0!", "0", "0", "0"]
    );
    let mut h = headers().with("", 1, 1, Value::Boolean(true));
    assert_eq!(
        each(&mut h, "H!A1:F3,A1,H!H1:H2"),
        ["11", "5.5", "2", "10", "1"]
    );
    assert_eq!(each(&mut g, "A1:E7,B9,G1:G2"), [V; 5]);
    assert_eq!(each(&mut g, "A1:E7,#N/A,G1:G2"), [NA; 5]);
    assert_eq!(each(&mut g, "A1:E7,A9,G1:G2"), [NA; 5]);
}

#[test]
fn dcount_with_no_field_counts_records() {
    let mut g = one("Kind", text("Fruit"));
    // Left out, and a reference to an empty cell (Z1).
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,G1:G2)"), "3");
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,Z1,G1:G2)"), "3");
    // The other four have no field to take.
    for f in ["DSUM", "DAVERAGE", "DMAX", "DMIN"] {
        assert_eq!(shown(&mut g, &format!("{f}(A1:E7,,G1:G2)")), V, "{f}");
        assert_eq!(shown(&mut g, &format!("{f}(A1:E7,Z1,G1:G2)")), V, "{f}");
    }
}

#[test]
fn header_cells_of_each_kind() {
    let mut g = headers();
    // A logical header by TRUE, case ignored.
    assert_eq!(shown(&mut g, "DSUM(H!A1:F3,\"true\",H!H1:H2)"), "22");
    // An error header matches no name, its text included.
    assert_eq!(shown(&mut g, "DSUM(H!A1:F3,\"#N/A\",H!H1:H2)"), V);
    // Of "Q" and "q" the first from the left.
    assert_eq!(shown(&mut g, "DSUM(H!A1:F3,\"q\",H!H1:H2)"), "55");
    // The empty header is found by position alone.
    assert_eq!(shown(&mut g, "DSUM(H!A1:F3,3,H!H1:H2)"), "33");
    // A criteria header of a number reads the number header.
    let mut g = headers()
        .with("H", 1, 8, Value::Number(3.0))
        .with("H", 2, 8, text(">1"));
    assert_eq!(shown(&mut g, "DSUM(H!A1:F3,\"q\",H!H1:H2)"), "50");
}

#[test]
fn each_form_of_condition() {
    let n = Value::Number;
    for (condition, records) in [
        (n(30.0), "1"),
        (text("30"), "1"),
        (text("<30"), "2"),
        (text("<=30"), "3"),
        (text(">30"), "3"),
        (text(">=30"), "4"),
        (text("<>30"), "5"),
        (text("=30"), "1"),
    ] {
        assert_eq!(passing("Qty", condition.clone()), records, "{condition:?}");
    }
    // Wildcards in a name, case ignored.
    assert_eq!(passing("Name", text("?pple")), "1");
    assert_eq!(passing("Name", text("*an*")), "1");
    assert_eq!(passing("Name", text("=A?")), "1");
    // A date text, compared as its serial.
    assert_eq!(passing("Date", text(">=2023-04-01")), "3");
    assert_eq!(passing("Date", text("2023-03-15")), "1");
    // A logical, an error, the empty cell and the cell not empty.
    assert_eq!(passing("Price", Value::Boolean(true)), "1");
    assert_eq!(passing("Price", Value::Error(ErrorValue::Div0)), "1");
    assert_eq!(passing("Date", text("=")), "1");
    assert_eq!(passing("Date", text("<>")), "5");
}

#[test]
fn a_bare_text_is_a_prefix_and_eq_text_is_exact() {
    // Apple, Apricot and Ab begin with "A"; "Ap" two of them.
    assert_eq!(passing("Name", text("A")), "3");
    assert_eq!(passing("Name", text("ap")), "2");
    assert_eq!(passing("Name", text("Ab")), "1");
    // Written with "=" the text is equal or not.
    assert_eq!(passing("Name", text("=A")), "0");
    assert_eq!(passing("Name", text("=Ap")), "0");
    assert_eq!(passing("Name", text("=apple")), "1");
}

#[test]
fn rows_are_or_and_cells_are_and() {
    // Fruit over 15 (20, 30), or Veg under 45 (40).
    let mut g = with(&[
        (1, 7, text("Kind")),
        (1, 8, text("Qty")),
        (2, 7, text("Fruit")),
        (2, 8, text(">15")),
        (3, 7, text("Veg")),
        (3, 8, text("<45")),
    ]);
    assert_eq!(shown(&mut g, "DSUM(A1:E7,\"Qty\",G1:H3)"), "90");
    assert_eq!(shown(&mut g, "DSUM(A1:E7,\"Qty\",G1:H2)"), "50");
    // One field named twice: both hold.
    let mut g = with(&[
        (1, 7, text("Qty")),
        (1, 8, text("qty")),
        (2, 7, text(">15")),
        (2, 8, text("<45")),
    ]);
    assert_eq!(shown(&mut g, "DSUM(A1:E7,\"Qty\",G1:H2)"), "90");
}

#[test]
fn empty_conditions() {
    // An empty cell and the empty text are no condition.
    for blank in [Value::Empty, text("")] {
        let mut g = with(&[
            (1, 7, text("Kind")),
            (1, 8, text("Qty")),
            (2, 7, blank.clone()),
            (2, 8, text(">35")),
        ]);
        assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,G1:H2)"), "3", "{blank:?}");
    }
    // A row with no condition takes every record.
    let mut g = one("Kind", text("Fruit"));
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,G1:G3)"), "6");
    assert_eq!(shown(&mut g, "DSUM(A1:E7,3,G1:G3)"), "210");
    // The header row alone is #VALUE!, one cell included (ruling F 5).
    let mut g = with(&[(1, 7, text("Kind")), (1, 8, text("Qty"))]);
    assert_eq!(each(&mut g, "A1:E7,3,G1:H1"), [V; 5]);
    assert_eq!(each(&mut g, "A1:E7,3,G1"), [V; 5]);
    assert_eq!(each(&mut g, "A1:E7,3,G1:G1"), [V; 5]);
    // An area past the criteria sheet's rows in use: its empty rows take
    // every record.
    let mut g = grid()
        .with("C", 1, 1, text("Kind"))
        .with("C", 2, 1, text("Fruit"));
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,C!A1:A2)"), "3");
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,C!A1:A20)"), "6");
}

#[test]
fn a_computed_criterion_is_refused() {
    // A header that is no field, with a condition under it.
    let mut g = one("Nope", text(">1"));
    let r = eval_in(&mut g, "DCOUNT(A1:E7,,G1:G2)").expect_err("refused");
    assert_eq!((r.class, r.at), (Class::ComputedCriterion, 14));
    assert_eq!(
        each(&mut g, "A1:E7,3,G1:G2"),
        ["refused computed_criterion"; 5].map(String::from)
    );
    // An empty header with one.
    let mut g = with(&[
        (2, 7, text(">1")),
        (1, 8, text("Kind")),
        (2, 8, text("Veg")),
    ]);
    assert_eq!(
        shown(&mut g, "DCOUNT(A1:E7,,G1:H2)"),
        "refused computed_criterion"
    );
    // A header that is no field with nothing under it takes no part.
    let mut g = with(&[
        (1, 7, text("Nope")),
        (1, 8, text("Kind")),
        (2, 8, text("Veg")),
    ]);
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,G1:H2)"), "3");
}

#[test]
fn a_row_with_no_condition_takes_every_record_in_either_order() {
    // Ruling H 2: a header that is no field over a condition, then an
    // empty row, and the other order: 6 either way.
    let mut g = with(&[(1, 7, text("Nope")), (2, 7, text(">1"))]);
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,G1:G3)"), "6");
    let mut g = with(&[(1, 7, text("Nope")), (3, 7, text(">1"))]);
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,G1:G3)"), "6");
    // The same with no empty row stays refused.
    let mut g = with(&[(1, 7, text("Nope")), (2, 7, text(">1"))]);
    assert_eq!(
        shown(&mut g, "DCOUNT(A1:E7,,G1:G2)"),
        "refused computed_criterion"
    );
    // A date text not read, before an empty row, and alone.
    let mut g = with(&[(1, 7, text("Date")), (2, 7, text("1/2/2020"))]);
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,G1:G3)"), "6");
    assert_eq!(
        shown(&mut g, "DCOUNT(A1:E7,,G1:G2)"),
        "refused date_text_not_read"
    );
    // The area past its rows in use takes every record.
    let mut g = grid()
        .with("C", 1, 1, text("Nope"))
        .with("C", 2, 1, text(">1"));
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,C!A1:A20)"), "6");
}

#[test]
fn what_each_takes_from_a_record() {
    // Price: 1.5, 2.5, a text, TRUE, #DIV/0! and a number text. Every
    // record passes: the error is the result, and DCOUNT skips it.
    let mut g = one("Kind", Value::Empty);
    assert_eq!(
        each(&mut g, "A1:E7,\"Price\",G1:G2"),
        [DIV0, DIV0, "2", DIV0, DIV0]
    );
    // The error's record not passing is not read.
    let mut g = one("Name", text("<>Cabbage"));
    assert_eq!(
        each(&mut g, "A1:E7,\"Price\",G1:G2"),
        ["4", "2", "2", "2.5", "1.5"]
    );
    // An empty cell is skipped: five dates of six records.
    let mut g = one("Kind", Value::Empty);
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,\"Date\",G1:G2)"), "5");
}

#[test]
fn none_taken() {
    let mut g = one("Kind", text("Nothing"));
    assert_eq!(each(&mut g, "A1:E7,3,G1:G2"), ["0", DIV0, "0", "0", "0"]);
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,G1:G2)"), "0");
}

#[test]
fn a_database_of_the_header_row_alone() {
    let mut g = one("Qty", text(">0"));
    assert_eq!(each(&mut g, "A1:E1,3,G1:G2"), ["0", DIV0, "0", "0", "0"]);
    assert_eq!(shown(&mut g, "DCOUNT(A1:E1,,G1:G2)"), "0");
    // And of one cell, the header Qty.
    assert_eq!(each(&mut g, "C1,1,G1:G2"), ["0", DIV0, "0", "0", "0"]);
    assert_eq!(
        each(&mut g, "C1:C1,\"Qty\",G1:G2"),
        ["0", DIV0, "0", "0", "0"]
    );
}

#[test]
fn the_array_places() {
    let mut g = one("Kind", text("Fruit")).table(
        "Food",
        Table::new(
            None,
            (1, 1),
            (7, 5),
            true,
            false,
            ["Name", "Kind", "Qty", "Price", "Date"]
                .map(String::from)
                .to_vec(),
        ),
    );
    // A table reference passes; a name, in both places, below.
    assert_eq!(
        each(&mut g, "Food[#All],\"Qty\",G1:G2"),
        ["60", "20", "3", "30", "10"]
    );
    // An expression that holds a reference is refused; an array is too.
    for args in [
        "A1:E7+0,3,G1:G2",
        "A1:E7,3,G1:G2&\"\"",
        "IF(TRUE,A1:E7),3,G1:G2",
    ] {
        assert_eq!(
            each(&mut g, args),
            ["refused array_argument"; 5].map(String::from),
            "{args}"
        );
    }
    assert_eq!(
        each(&mut g, "{1,2},3,G1:G2"),
        ["refused array"; 5].map(String::from)
    );
    // A written value is #VALUE!, an error its own.
    assert_eq!(each(&mut g, "5,3,G1:G2"), [V; 5]);
    assert_eq!(each(&mut g, "\"x\",3,G1:G2"), [V; 5]);
    assert_eq!(each(&mut g, "A1:E7,3,\"Fruit\""), [V; 5]);
    assert_eq!(each(&mut g, "#N/A,3,G1:G2"), [NA; 5]);
    assert_eq!(each(&mut g, "A1:E7,3,#N/A"), [NA; 5]);
    let mut g = headers()
        .name("", "Base", "H!$A$1:$F$3")
        .name("", "Crit", "H!$H$1:$H$2");
    assert_eq!(each(&mut g, "Base,1,Crit"), ["11", "5.5", "2", "10", "1"]);
}

#[test]
fn whole_columns_are_read_to_their_extent() {
    let mut g = one("Kind", text("Fruit"));
    assert_eq!(
        each(&mut g, "A:E,\"Qty\",G1:G2"),
        ["60", "20", "3", "30", "10"]
    );
    // G:G runs past its rows in use, so takes every record.
    assert_eq!(shown(&mut g, "DSUM(A:E,\"Qty\",G:G)"), "210");
    // DCOUNT with no field: the records end at the last row in use, 7
    // (specs/0071 ruling K 13).
    assert_eq!(shown(&mut g, "DCOUNT(A:E,,G1:G2)"), "3");
    assert_eq!(shown(&mut g, "DCOUNT(A:E,,G:G)"), "6");
    let mut g = one("Kind", text("<>Fruit"));
    assert_eq!(shown(&mut g, "DCOUNT(A:E,,G1:G2)"), "3");
    assert_eq!(shown(&mut g, "DCOUNT(A1:E1000,,G1:G2)"), "3");
    assert_eq!(shown(&mut g, "DCOUNT(A1:E5,,G1:G2)"), "1");
    // The sheet's last row in use, in a column of neither area; its rows
    // 8 to 10 are empty records of the database.
    let mut g = one("Kind", text("<>Fruit")).with("", 10, 20, Value::Number(1.0));
    assert_eq!(shown(&mut g, "DCOUNT(A:E,,G1:G2)"), "6");
    assert_eq!(shown(&mut g, "DCOUNT(A1:E1000,,G1:G2)"), "6");
    assert_eq!(shown(&mut g, "DCOUNT(A1:E7,,G1:G2)"), "3");
    assert_eq!(shown(&mut g, "DSUM(A:E,3,G1:G2)"), "150");
    // A database right of the last column in use, and one below the last
    // row: G5:G6 is empty, so takes every record.
    assert_eq!(shown(&mut g, "DCOUNT(Z:AA,,G5:G6)"), "9");
    assert_eq!(shown(&mut g, "DCOUNT(A11:E1000,,G5:G6)"), "0");
    // An area whose cells in use are not given is refused.
    let mut g = one("Kind", text("Fruit"));
    g.unbounded = true;
    assert_eq!(shown(&mut g, "DSUM(A:E,3,G1:G2)"), "refused unbounded_area");
    // A small one is read to its end.
    assert_eq!(shown(&mut g, "DCOUNT(A1:E20,,G5:G6)"), "19");
}

#[test]
fn a_refused_cell_or_condition_is_the_call_refused() {
    // A cell of a sheet that is not read, in either area, at its token;
    // whole columns there, whose cells in use are not given.
    let mut g = one("Kind", text("Fruit")).with("X", 1, 1, text("Kind"));
    g.refuse_sheet = Some("X".to_string());
    let r = eval_in(&mut g, "DSUM(X!A1:E7,3,G1:G2)").expect_err("refused");
    assert_eq!((r.class, r.at), (Class::CellRefused, 5));
    let r = eval_in(&mut g, "DSUM(A1:E7,3,X!A1:A2)").expect_err("refused");
    assert_eq!((r.class, r.at), (Class::CellRefused, 13));
    assert_eq!(
        shown(&mut g, "DSUM(X!A:E,3,G1:G2)"),
        "refused unbounded_area"
    );
    assert_eq!(
        shown(&mut g, "DSUM(A1:E7,3,X!A:A)"),
        "refused unbounded_area"
    );
    // A condition's date text not read, and a day and month with no
    // today, as SUMIF's: at the function's name.
    for (condition, class) in [
        ("1/2/2020", Class::DateTextNotRead),
        ("15 Jan", Class::TodayNotGiven),
    ] {
        let r = eval_in(&mut one("Date", text(condition)), "1+DCOUNT(A1:E7,,G1:G2)")
            .expect_err("refused");
        assert_eq!((r.class, r.at), (class, 2), "{condition}");
    }
}

/// The orchard of Microsoft's pages, its criteria above it: A1:F3 and the
/// database A4:E10. `pear` is the condition on the height of the pears.
fn orchard(pear: Option<&str>) -> Grid {
    let n = Value::Number;
    let headers = ["Tree", "Height", "Age", "Yield", "Profit", "Height"];
    let trees: [(&str, [f64; 4]); 6] = [
        ("Apple", [18.0, 20.0, 14.0, 105.0]),
        ("Pear", [12.0, 12.0, 10.0, 96.0]),
        ("Cherry", [13.0, 14.0, 9.0, 105.0]),
        ("Apple", [14.0, 15.0, 10.0, 75.0]),
        ("Pear", [9.0, 8.0, 8.0, 76.8]),
        ("Apple", [8.0, 9.0, 6.0, 45.0]),
    ];
    let mut g = Grid::default();
    for (column, header) in (1..).zip(headers) {
        g = g.with("", 1, column, text(header));
        if column < 6 {
            g = g.with("", 4, column, text(header));
        }
    }
    g = g
        .with("", 2, 1, text("=Apple"))
        .with("", 2, 2, text(">10"))
        .with("", 2, 6, text("<16"))
        .with("", 3, 1, text("=Pear"));
    if let Some(height) = pear {
        g = g.with("", 3, 2, text(height));
    }
    for (row, (tree, values)) in (5..).zip(trees) {
        g = g.with("", row, 1, text(tree));
        for (column, v) in (2..).zip(values) {
            g = g.with("", row, column, n(v));
        }
    }
    g
}

#[test]
fn the_seven_give_the_examples_of_the_pages_and_the_standard() {
    // Each page's own, and the standard's DPRODUCT and DGET (its database
    // ends at row 7).
    for (pear, formula, want) in [
        (None, "DCOUNTA(A4:E10,\"Profit\",A1:F2)", "1"),
        (Some(">12"), "DGET(A4:E10,\"Yield\",A1:A3)", NUM),
        (Some(">12"), "DGET(A4:E10,\"Yield\",A1:F3)", "10"),
        (None, "DGET(A4:E7,\"Yield\",A1:A2)", "14"),
        (None, "DPRODUCT(A4:E10,\"Yield\",A1:F3)", "800"),
        (None, "DPRODUCT(A4:E10,\"Yield\",A1:B2)", "140"),
        (None, "DSTDEV(A4:E10,\"Yield\",A1:A3)", "2.96647939483827"),
        (None, "DSTDEVP(A4:E10,\"Yield\",A1:A3)", "2.65329983228432"),
        (None, "DVAR(A4:E10,\"Yield\",A1:A3)", "8.8"),
        (None, "DVARP(A4:E10,\"Yield\",A1:A3)", "7.04"),
    ] {
        assert_eq!(shown(&mut orchard(pear), formula), want, "{formula}");
    }
}

/// `args` through DCOUNTA, DGET, DPRODUCT, DVAR, DSTDEV, DVARP and DSTDEVP.
fn seven(grid: &mut Grid, args: &str) -> [String; 7] {
    [
        "DCOUNTA", "DGET", "DPRODUCT", "DVAR", "DSTDEV", "DVARP", "DSTDEVP",
    ]
    .map(|f| shown(grid, &format!("{f}({args})")))
}

#[test]
fn the_seven_by_what_the_records_that_pass_hold() {
    // The records of Price: 1.5, 2.5, a text, TRUE, #DIV/0! and a number text.
    let price = "A1:E7,\"Price\",G1:G2";
    let one_of = |name: &str| one("Name", text(&format!("={name}")));
    assert_eq!(
        seven(&mut one_of("Apple"), price),
        ["1", "1.5", "1.5", DIV0, DIV0, "0", "0"]
    );
    assert_eq!(
        seven(&mut one_of("Banana"), price),
        ["1", "\"n/a\"", "0", DIV0, DIV0, DIV0, DIV0]
    );
    assert_eq!(
        seven(&mut one_of("Carrot"), price),
        ["1", "TRUE", "0", DIV0, DIV0, DIV0, DIV0]
    );
    assert_eq!(
        seven(&mut one_of("Cabbage"), price),
        ["1", DIV0, DIV0, DIV0, DIV0, DIV0, DIV0]
    );
    // An error as it is, and before the result of too few numbers.
    let mut na = one_of("Cabbage").with("", 6, 4, Value::Error(ErrorValue::NA));
    assert_eq!(seven(&mut na, price), ["1", NA, NA, NA, NA, NA, NA]);
    // An empty cell, and one holding the empty text.
    assert_eq!(
        seven(&mut one_of("Carrot"), "A1:E7,\"Date\",G1:G2"),
        ["0", V, "0", DIV0, DIV0, DIV0, DIV0]
    );
    let mut empty_text = one_of("Carrot").with("", 5, 5, text(""));
    assert_eq!(
        seven(&mut empty_text, "A1:E7,\"Date\",G1:G2"),
        ["1", "\"\"", "0", DIV0, DIV0, DIV0, DIV0]
    );
    // No record, and two: 10 and 20 of Qty.
    assert_eq!(
        seven(&mut one_of("Nothing"), "A1:E7,3,G1:G2"),
        ["0", V, "0", DIV0, DIV0, DIV0, DIV0]
    );
    assert_eq!(
        seven(&mut one("Name", text("Ap")), "A1:E7,3,G1:G2"),
        ["2", NUM, "200", "50", "7.07106781186548", "25", "5"]
    );
    // A product of 0 has no sign.
    let mut zero = one("Name", text("Ap"))
        .with("", 2, 3, Value::Number(-1.0))
        .with("", 3, 3, Value::Number(0.0));
    let product = eval_in(&mut zero, "DPRODUCT(A1:E7,3,G1:G2)");
    assert!(matches!(product, Ok(Value::Number(n)) if n == 0.0 && n.is_sign_positive()));
    // Texts, logicals and empty cells beside numbers are skipped, and only
    // DCOUNTA counts the first two. Two records are #NUM! to DGET whatever
    // they hold, an error among them.
    assert_eq!(
        seven(&mut one("Name", text("<>Cabbage")), price),
        ["5", NUM, "3.75", "0.5", "0.707106781186548", "0.25", "0.5"]
    );
    assert_eq!(
        shown(&mut one("Name", text("C")), &format!("DGET({price})")),
        NUM
    );
    assert_eq!(
        shown(
            &mut one("Kind", Value::Empty),
            "DCOUNTA(A1:E7,\"Date\",G1:G2)"
        ),
        "5"
    );
}

#[test]
fn the_seven_by_the_form_of_the_field() {
    // Two records of Fruit past the first. Left out or empty: DCOUNTA counts
    // the records.
    for field in ["", "Z99"] {
        assert_eq!(
            seven(
                &mut one("Kind", text("Veg")),
                &format!("A1:E7,{field},G1:G2")
            ),
            ["3", V, V, V, V, V, V],
            "{field}"
        );
    }
    for (field, want) in [
        ("0", V),
        ("6", V),
        ("\"None\"", V),
        ("FALSE", V),
        ("#N/A", NA),
    ] {
        assert_eq!(
            seven(
                &mut one("Kind", text("Veg")),
                &format!("A1:E7,{field},G1:G2")
            ),
            [want; 7],
            "{field}"
        );
    }
    // A fraction truncated, a name with its case ignored, TRUE the first.
    for field in ["3.9", "\"QTY\""] {
        assert_eq!(
            shown(
                &mut one("Name", text("Ab")),
                &format!("DGET(A1:E7,{field},G1:G2)")
            ),
            "60"
        );
    }
    assert_eq!(
        shown(&mut one("Name", text("Ab")), "DGET(A1:E7,TRUE,G1:G2)"),
        "\"Ab\""
    );
}

#[test]
fn the_seven_refuse_and_end_as_the_five() {
    let mut computed = one("Nowhere", text(">1"));
    assert_eq!(
        seven(&mut computed, "A1:E7,3,G1:G2"),
        ["refused computed_criterion"; 7]
    );
    let mut g = one("Kind", text("Fruit"));
    assert_eq!(
        seven(&mut g, "A1:E7+0,3,G1:G2"),
        ["refused array_argument"; 7]
    );
    assert_eq!(
        seven(&mut g, "A1:E7,3,G1:G2+0"),
        ["refused array_argument"; 7]
    );
    assert_eq!(seven(&mut g, "A1:E7,3,G1:G1"), [V; 7]);
    // The records end at the sheet's last row in use, row 9 by T9; the two
    // empty ones pass with an empty condition, and DGET counts them.
    let mut g = one("Qty", text("=")).with("", 9, 20, Value::Number(1.0));
    assert_eq!(shown(&mut g, "DCOUNTA(A:E,,G5:G6)"), "8");
    // One record right of the last column in use: DGET sees it empty.
    let mut far = Grid::default().with("", 2, 1, Value::Number(1.0));
    assert_eq!(shown(&mut far, "DCOUNTA(Z:AA,,G5:G6)"), "1");
    assert_eq!(shown(&mut far, "DGET(Z:AA,1,G5:G6)"), V);
    let mut far = Grid::default().with("", 3, 1, Value::Number(1.0));
    assert_eq!(shown(&mut far, "DGET(Z:AA,1,G5:G6)"), NUM);
    assert_eq!(shown(&mut far, "DCOUNTA(Z:AA,1,G5:G6)"), "0");
    for f in [
        "DCOUNTA", "DGET", "DPRODUCT", "DVAR", "DSTDEV", "DVARP", "DSTDEVP",
    ] {
        for args in ["A1:E7,3", "A1:E7,3,G1:G2,1"] {
            assert_eq!(
                shown(&mut far, &format!("{f}({args})")),
                "refused argument_count",
                "{f}({args})"
            );
        }
    }
}

#[test]
fn a_step_past_the_doubles_does_as_in_the_function_of_numbers() {
    // specs/0076 ruling O 3, a stated limit: 1E100 is a double, and neither
    // deviation is 0.
    for (numbers, name, args, want) in [
        ([1e200, 1e200, 1e-300], "PRODUCT", "A2:A4", "#NUM!"),
        ([1e-170, 2e-170, 4e-170], "STDEV", "A2:A4", "0"),
        ([1e-170, 2e-170, 4e-170], "STDEVP", "A2:A4", "0"),
    ] {
        let mut grid = Grid::default()
            .with("", 1, 1, Value::Text("N".to_string()))
            .with("", 1, 3, Value::Text("N".to_string()));
        for (row, n) in (2..).zip(numbers) {
            grid = grid.with("", row, 1, Value::Number(n));
        }
        for text in [
            format!("{name}({args})"),
            format!("D{name}(A1:A4,\"N\",C1:C2)"),
        ] {
            let got = eval_in(&mut grid, &text).expect("a value");
            assert_eq!(show(&got), want, "{text}");
        }
    }
}
