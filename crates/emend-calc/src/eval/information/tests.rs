//! Tests of the ten functions of information (`specs/0068`, "Logic,
//! information, counting and statistics (P1)", and ruling A): each
//! function over each kind of value, by reference and written, and each
//! rule the module documents as chosen. No corpus is read.

use crate::eval::tests::{Grid, NA, V, ev, eval_in, show};
use crate::eval::{Class, Value};
use crate::value::ErrorValue;

/// A1:A7 = 1, "x", TRUE, empty, #DIV/0!, "", #N/A; B1 = "4", B2 = -3.7,
/// B3 = "2020-01-15"; the formula at `own` if given.
fn grid(own: Option<(u32, u32)>) -> Grid {
    Grid {
        own,
        ..Grid::default()
    }
    .with("", 1, 1, Value::Number(1.0))
    .with("", 2, 1, Value::Text("x".into()))
    .with("", 3, 1, Value::Boolean(true))
    .with("", 5, 1, Value::Error(ErrorValue::Div0))
    .with("", 6, 1, Value::Text(String::new()))
    .with("", 7, 1, Value::Error(ErrorValue::NA))
    .with("", 1, 2, Value::Text("4".into()))
    .with("", 2, 2, Value::Number(-3.7))
    .with("", 3, 2, Value::Text("2020-01-15".into()))
}

fn on(own: Option<(u32, u32)>, text: &str) -> String {
    match eval_in(&mut grid(own), text) {
        Ok(v) => show(&v),
        Err(r) => panic!("{text:?}: {r:?}"),
    }
}

fn g(text: &str) -> String {
    on(None, text)
}

/// Each of the seven tests over A1 to A7, in order.
fn row(f: &str) -> Vec<String> {
    (1..=7).map(|r| g(&format!("{f}(A{r})"))).collect()
}

#[test]
fn the_seven_tests_over_each_kind_of_cell() {
    // 1, "x", TRUE, empty, #DIV/0!, "", #N/A.
    let (y, n) = ("TRUE", "FALSE");
    assert_eq!(row("ISBLANK"), [n, n, n, y, n, n, n]);
    assert_eq!(row("ISTEXT"), [n, y, n, n, n, y, n]);
    assert_eq!(row("ISNONTEXT"), [y, n, y, y, y, n, y]);
    assert_eq!(row("ISERROR"), [n, n, n, n, y, n, y]);
    assert_eq!(row("ISERR"), [n, n, n, n, y, n, n]);
    assert_eq!(row("ISNA"), [n, n, n, n, n, n, y]);
    assert_eq!(row("ISLOGICAL"), [n, n, y, n, n, n, n]);
}

#[test]
fn the_seven_tests_over_values_written() {
    assert_eq!(ev("ISTEXT(\"\")"), "TRUE");
    assert_eq!(ev("ISTEXT(1)"), "FALSE");
    assert_eq!(ev("ISNONTEXT(#REF!)"), "TRUE");
    assert_eq!(ev("ISLOGICAL(\"TRUE\")"), "FALSE");
    assert_eq!(ev("ISLOGICAL(1=1)"), "TRUE");
    assert_eq!(ev("ISERROR(1/0)"), "TRUE");
    assert_eq!(ev("ISERR(NA())"), "FALSE");
    assert_eq!(ev("ISNA(NA())"), "TRUE");
    // Each of the fifteen errors is an error; ISERR excepts #N/A alone.
    for e in ErrorValue::ALL {
        let text = format!("ISERR({})", e.text());
        assert_eq!(
            ev(&text),
            if e == ErrorValue::NA { "FALSE" } else { "TRUE" },
            "{text}"
        );
        assert_eq!(ev(&format!("ISERROR({})", e.text())), "TRUE");
    }
    // Never an error: a written text, a number and an empty value.
    assert_eq!(ev("ISBLANK(\"\")"), "FALSE");
    assert_eq!(ev("ISBLANK(0)"), "FALSE");
}

#[test]
fn isblank_takes_a_cell_alone() {
    assert_eq!(g("ISBLANK(A4)"), "TRUE");
    // A cell past those in use is empty.
    assert_eq!(g("ISBLANK(Z99)"), "TRUE");
    // IF keeps its branch as a reference: still a cell.
    assert_eq!(g("ISBLANK(IF(TRUE,A4))"), "TRUE");
    // Chosen: an empty value a function gives is not a cell.
    assert_eq!(g("ISBLANK(IFERROR(A4,0))"), "FALSE");
    // The empty text is not empty.
    assert_eq!(g("ISBLANK(A6)"), "FALSE");
}

#[test]
fn one_value_by_implicit_intersection() {
    assert_eq!(on(Some((4, 3)), "ISBLANK(A1:A7)"), "TRUE");
    assert_eq!(on(Some((2, 3)), "ISTEXT(A1:A7)"), "TRUE");
    // No cell in the row: #VALUE!, so an error and not blank.
    assert_eq!(on(Some((9, 3)), "ISERROR(A1:A7)"), "TRUE");
    assert_eq!(on(Some((9, 3)), "ISBLANK(A1:A7)"), "FALSE");
    assert_eq!(on(Some((9, 3)), "ISEVEN(A1:A7)"), V);
    for f in [
        "ISBLANK",
        "ISTEXT",
        "ISNONTEXT",
        "ISERROR",
        "ISERR",
        "ISNA",
        "ISLOGICAL",
        "ISEVEN",
        "ISODD",
    ] {
        let text = format!("{f}(A1:A7)");
        assert_eq!(
            eval_in(&mut grid(None), &text).unwrap_err().class,
            Class::Area,
            "{text}"
        );
    }
}

#[test]
fn n_of_an_area_is_n_of_its_first_cell() {
    // specs/0071 ruling G 1 (n-8). A1:A7 starts with 1; A3 is TRUE and A2
    // a text, which implicit intersection would give in rows 3 and 2.
    for own in [None, Some((2, 3)), Some((3, 3)), Some((9, 3))] {
        assert_eq!(on(own, "N(A1:A7)"), "1", "{own:?}");
        // The first cell a text, then an error, then a boolean.
        assert_eq!(on(own, "N(A2:A3)"), "0", "{own:?}");
        assert_eq!(on(own, "N(A5:A6)"), "#DIV/0!", "{own:?}");
        assert_eq!(on(own, "N(A3:B3)"), "1", "{own:?}");
    }
}

#[test]
fn n_of_a_name_that_is_an_area_and_a_name_that_is_n_of_an_area() {
    // specs/0071 ruling I 1: the name's area is read as the area is; the
    // area in the name's own text is refused.
    for own in [None, Some((3, 3)), Some((9, 3))] {
        let mut names = grid(own)
            .with("Data", 1, 1, Value::Number(1.0))
            .with("Data", 2, 1, Value::Number(2.0))
            .with("Data", 3, 1, Value::Number(3.0))
            .name("", "Whole", "Data!$A$1:$A$3")
            .name("", "Inside", "N(Data!$A$1:$A$3)");
        let v = eval_in(&mut names, "N(Whole)").expect("read");
        assert_eq!(show(&v), "1", "{own:?}");
        for text in ["Inside", "N(Inside)"] {
            let refused = eval_in(&mut names, text).expect_err("refused");
            assert_eq!(refused.class, Class::NameArea, "{text} {own:?}");
        }
    }
}

#[test]
fn iseven_and_isodd_truncate_their_number() {
    assert_eq!(ev("ISEVEN(2)"), "TRUE");
    assert_eq!(ev("ISEVEN(2.9)"), "TRUE");
    assert_eq!(ev("ISODD(3.9)"), "TRUE");
    assert_eq!(ev("ISEVEN(-2.5)"), "TRUE");
    assert_eq!(ev("ISODD(-3)"), "TRUE");
    assert_eq!(ev("ISEVEN(0)"), "TRUE");
    assert_eq!(ev("ISODD(-0.5)"), "FALSE");
    // B2 = -3.7: truncated to -3.
    assert_eq!(g("ISODD(B2)"), "TRUE");
    // An empty cell is 0; a text that reads as a number or a date gives it.
    assert_eq!(g("ISEVEN(A4)"), "TRUE");
    assert_eq!(g("ISEVEN(B1)"), "TRUE");
    assert_eq!(ev("ISODD(\"3\")"), "TRUE");
    // 2020-01-15 is serial 43845.
    assert_eq!(g("ISODD(B3)"), "TRUE");
    // Chosen: at or above 2^53 the double as it is.
    assert_eq!(ev("ISEVEN(2^53+1)"), "TRUE");
    assert_eq!(ev("ISODD(2^52+1)"), "TRUE");
}

#[test]
fn iseven_and_isodd_return_errors() {
    // The argument's error, and #VALUE! for a text not a number.
    assert_eq!(g("ISEVEN(A5)"), "#DIV/0!");
    assert_eq!(ev("ISODD(NA())"), NA);
    assert_eq!(g("ISEVEN(A2)"), V);
    assert_eq!(g("ISODD(A6)"), V);
    // Chosen: a boolean is #VALUE! (ruling A 1).
    assert_eq!(g("ISEVEN(A3)"), V);
    assert_eq!(ev("ISODD(TRUE)"), V);
    // A date text Excel may read and the reader does not is refused.
    let r = eval_in(&mut Grid::default(), "ISEVEN(\"1/2/2020\")").unwrap_err();
    assert_eq!(r.class, Class::DateTextNotRead);
}

#[test]
fn n_of_each_kind() {
    assert_eq!(g("N(A1)"), "1");
    assert_eq!(g("N(A2)"), "0");
    assert_eq!(g("N(A3)"), "1");
    assert_eq!(ev("N(FALSE)"), "0");
    assert_eq!(g("N(A4)"), "0");
    assert_eq!(g("N(A5)"), "#DIV/0!");
    assert_eq!(g("N(A6)"), "0");
    // A text that reads as a number or a date is still 0.
    assert_eq!(g("N(B1)"), "0");
    assert_eq!(ev("N(\"7\")"), "0");
    assert_eq!(g("N(B3)"), "0");
    assert_eq!(g("N(B2)"), "-3.7");
    assert_eq!(ev("N(NA())"), NA);
}

/// The formula where A1 and `S`'s B2 hold a formula, itself at `own`;
/// `known` is whether the caller says.
fn formula_of(own: Option<(u32, u32)>, known: bool, text: &str) -> String {
    let mut grid = grid(own)
        .name("", "One", "S!$B$2")
        .name("", "Two", "S!$B$2:$B$3")
        .name("", "Inside", "_xlfn.ISFORMULA(S!$B$2:$B$3)");
    grid.formulas = known.then(|| vec![(String::new(), 1, 1), ("S".into(), 2, 2)]);
    match eval_in(&mut grid, text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    }
}

/// [`formula_of`] a call of `ISFORMULA`.
fn formula(own: Option<(u32, u32)>, known: bool, argument: &str) -> String {
    formula_of(own, known, &format!("_xlfn.ISFORMULA({argument})"))
}

#[test]
fn isformula_is_what_the_caller_says() {
    // specs/0074 ruling H 4.
    for (text, expected) in [
        ("A1", "TRUE"),
        ("A2", "FALSE"),
        // An error's cell and an empty one: the value is not read.
        ("A5", "FALSE"),
        ("Z99", "FALSE"),
        ("S!B2", "TRUE"),
        ("S!A1", "FALSE"),
        ("One", "TRUE"),
        ("OFFSET(A2,-1,0)", "TRUE"),
        // No reference; an error is itself.
        ("1", V),
        ("\"A1\"", V),
        ("NA()", NA),
    ] {
        assert_eq!(formula(None, true, text), expected, "{text:?}");
    }
    for text in ["A1", "A2", "S!B2"] {
        assert_eq!(formula(None, false, text), "refused cell_refused");
    }
    assert_eq!(formula(None, false, "1"), V);
}

#[test]
fn isformula_of_an_area_is_of_one_cell() {
    assert_eq!(formula(Some((1, 5)), true, "A1:A3"), "TRUE");
    assert_eq!(formula(Some((2, 5)), true, "A1:A3"), "FALSE");
    assert_eq!(formula(Some((9, 5)), true, "A1:A3"), V);
    assert_eq!(formula(None, true, "A1:A3"), "refused area");
    // A name of an area is read as the area is; an area inside a name's own
    // text is refused.
    assert_eq!(formula(Some((2, 5)), true, "Two"), "TRUE");
    assert_eq!(formula(Some((3, 5)), true, "Two"), "FALSE");
    assert_eq!(
        formula_of(Some((2, 5)), true, "Inside"),
        "refused name_area"
    );
}

/// The grid of the four of `specs/0076` P3: [`grid`]'s cells, the formula at
/// J1, a sheet `Data` held and `Gone` not, names, and a table `T` over A1:B3.
fn four() -> Grid {
    Grid {
        sheets: Some(vec!["Data".into()]),
        ..grid(Some((1, 10)))
    }
    .with("Data", 1, 1, Value::Number(5.0))
    .name("", "ONE", "Data!$A$1")
    .name("", "SOME", "Data!$A$1:$B$2")
    .name("", "FIVE", "5")
    .name("", "MOVED", "OFFSET(Data!$A$1,1,0)")
    .name("", "TWO", "Data!$A$1,Data!$B$2")
    .name("", "HELD", "{1,2}")
    .name("", "THERE", "ISREF(Data!$A$1)")
    .table(
        "T",
        crate::eval::Table::new(
            None,
            (1, 1),
            (3, 2),
            true,
            false,
            vec!["N".into(), "M".into()],
        ),
    )
}

/// `f(argument)`, a refusal by its class, and whether a cell was read.
fn told(f: &str, argument: &str) -> (String, bool) {
    let mut grid = four();
    let shown = match eval_in(&mut grid, &format!("{f}({argument})")) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    };
    (shown, !grid.asked.is_empty())
}

const REF: &str = "#REF!";
const NAME: &str = "#NAME?";
const REFUSED: &str = "refused cell_refused";

#[test]
fn isref_and_areas_of_each_form_of_argument() {
    // The argument, ISREF, AREAS and whether a cell is read. A5 is #DIV/0!, B1
    // a text: neither is read.
    let (y, n) = ("TRUE", "FALSE");
    for (argument, isref, areas, read) in [
        ("A1", y, "1", false),
        ("A5", y, "1", false),
        ("A4", y, "1", false),
        ("A1:B3", y, "1", false),
        ("A:A", y, "1", false),
        ("((A1))", y, "1", false),
        ("A1:INDEX(B1:B3,2)", y, "1", false),
        ("T", y, "1", false),
        ("T[N]", y, "1", false),
        ("Data!A1", y, "1", false),
        ("ONE", y, "1", false),
        ("SOME", y, "1", false),
        ("MOVED", y, "1", false),
        ("OFFSET(A1,1,0)", y, "1", false),
        ("INDEX(A1:B3,2,1)", y, "1", false),
        ("INDIRECT(\"A1\")", y, "1", false),
        ("INDIRECT(\"Data!A1\")", y, "1", false),
        ("IF(TRUE,A1,5)", y, "1", false),
        ("CHOOSE(2,5,A1)", y, "1", false),
        // Joined by commas in parentheses of their own.
        ("(A1,B2)", y, "2", false),
        ("(A1:B2,C3,Data!D4:E5)", y, "3", false),
        ("((A1,B2),(C3),(D4,(E5,A1)))", y, "6", false),
        ("(A1,A1)", y, "2", false),
        ("(ONE,SOME)", y, "2", false),
        ("(A1,IF(TRUE,B2))", y, "2", false),
        ("(A1,5)", n, V, false),
        ("(A1,#N/A,(1/0))", n, NA, false),
        ("(5,#N/A)", n, V, false),
        // No reference.
        ("5", n, V, false),
        ("\"A1\"", n, V, false),
        ("TRUE", n, V, false),
        ("FIVE", n, V, false),
        ("A1+0", n, V, true),
        ("+A1", n, V, true),
        ("IFERROR(A1,0)", n, V, true),
        ("IFERROR(A5,A1)", y, "1", true),
        ("SUM(A1:B1)", n, V, true),
        ("IF(FALSE,A1)", n, V, false),
        // Errors.
        ("#REF!", n, REF, false),
        ("Data!#REF!", n, REF, false),
        ("#REF!A1", n, REF, false),
        ("1/0", n, "#DIV/0!", false),
        ("NOPE", n, NAME, false),
        ("XYZ1048577", n, NAME, false),
        ("OFFSET(A1,-1,0)", n, REF, false),
        ("INDIRECT(\"NOPE\")", n, REF, false),
        ("INDIRECT(\"Gone!A1\")", n, REF, false),
        ("INDIRECT(\"[1]Data!A1\")", n, REF, false),
        // Refused: a sheet not there, written, and the operators.
        ("Gone!A1", REFUSED, REFUSED, false),
        ("(A1,Gone!A1)", REFUSED, REFUSED, false),
        ("[1]Data!A1", REFUSED, REFUSED, false),
        ("Data:Gone!A1", REFUSED, REFUSED, false),
        (
            "A1:B2 B2:B3",
            "refused intersection_operator",
            "refused intersection_operator",
            false,
        ),
        (
            "TWO",
            "refused union_operator",
            "refused union_operator",
            false,
        ),
        ("{1,2}", "refused array", "refused array", false),
    ] {
        assert_eq!(
            told("ISREF", argument),
            (isref.into(), read),
            "ISREF({argument})"
        );
        assert_eq!(
            told("AREAS", argument),
            (areas.into(), read),
            "AREAS({argument})"
        );
    }
    // The page's own, its first area three times the size.
    assert_eq!(told("AREAS", "B2:D4").0, "1");
    assert_eq!(told("AREAS", "(B2:D4,E5,F6:I9)").0, "3");
    // In a name's text.
    assert_eq!(told("", "THERE").0, "TRUE");
    // A caller that does not say which sheets it holds.
    let mut silent = Grid {
        sheets: None,
        ..four()
    };
    for (text, want) in [("ISREF(Data!A1)", None), ("ISREF(A1)", Some("TRUE"))] {
        let got = eval_in(&mut silent, text).ok().map(|v| show(&v));
        assert_eq!(got.as_deref(), want, "{text}");
    }
}

#[test]
fn a_comma_with_no_parentheses_of_its_own_is_an_argument_too_many() {
    // specs/0076 ruling N 9; and a union anywhere else is refused as it was.
    for (text, class) in [
        ("ISREF(A1,B2)", Class::ArgumentCount),
        ("AREAS(A1,B2)", Class::ArgumentCount),
        ("ISREF()", Class::ArgumentCount),
        ("AREAS()", Class::ArgumentCount),
        ("TYPE()", Class::ArgumentCount),
        ("ERROR.TYPE()", Class::ArgumentCount),
        ("TYPE(A1,B2)", Class::ArgumentCount),
        ("ERROR.TYPE(A1,B2)", Class::ArgumentCount),
        ("SUM((A1,B2))", Class::UnionOperator),
        ("ROWS((A1,B2))", Class::ArrayArgument),
        ("TYPE((A1,B2))", Class::UnionOperator),
        ("ISREF((A1,B2)+1)", Class::UnionOperator),
        ("ISREF(IF(TRUE,(A1,B2)))", Class::UnionOperator),
        ("[1]!ISREF(A1)", Class::Function),
        ("[1]!TYPE({1})", Class::Function),
    ] {
        let got = eval_in(&mut four(), text)
            .map(|v| show(&v))
            .map_err(|r| r.class);
        assert_eq!(got, Err(class), "{text}");
    }
}

#[test]
fn type_of_each_kind_of_value() {
    for (argument, want, read) in [
        ("A1", "1", true),
        ("A2", "2", true),
        ("A3", "4", true),
        // An empty cell and an empty argument: a choice.
        ("A4", "1", true),
        ("A5", "16", true),
        ("A6", "2", true),
        ("5", "1", false),
        ("\"5\"", "2", false),
        ("FALSE", "4", false),
        ("#N/A", "16", false),
        ("NOPE", "16", false),
        ("Data!#REF!", "16", false),
        // More than one cell: 64, a choice (ruling N 5), no cell read.
        ("A1:A2", "64", false),
        ("A1:B1", "64", false),
        ("A5:A7", "64", false),
        ("A:A", "64", false),
        ("SOME", "64", false),
        ("T", "64", false),
        ("Data!A1:A2", "64", false),
        ("A1:A1", "1", true),
        ("INDIRECT(\"A2\")", "2", true),
        // An array constant by its written form, and nowhere else.
        ("{1,2}", "64", false),
        ("({1})", "64", false),
        ("{1,2}+1", "refused array", false),
        ("HELD", "refused array", false),
        // A sheet not there.
        ("Gone!A1:A2", REFUSED, false),
        ("[1]Data!A1:A2", REFUSED, false),
    ] {
        assert_eq!(
            told("TYPE", argument),
            (want.into(), read),
            "TYPE({argument})"
        );
    }
    // Written in lower case, and in a sum.
    let sum = eval_in(&mut four(), "type({1})+Type(A1:A2)").map(|v| show(&v));
    assert_eq!(sum, Ok("128".into()));
}

#[test]
fn error_type_of_each_error() {
    let g = |e: Value| {
        let mut grid = Grid::default().with("", 1, 1, e);
        match eval_in(&mut grid, "ERROR.TYPE(A1)") {
            Ok(v) => show(&v),
            Err(r) => {
                assert_eq!(r.function.as_deref(), Some("ERROR.TYPE"));
                format!("refused {}", r.class.key())
            }
        }
    };
    let expected = ["1", "2", "3", "4", "5", "6", "7", "8"];
    for (i, e) in ErrorValue::ALL.into_iter().enumerate() {
        let want = expected.get(i).copied().unwrap_or("refused function");
        assert_eq!(g(Value::Error(e)), want, "{}", e.text());
    }
    // No error.
    for v in [
        Value::Number(1.0),
        Value::Text("#N/A".into()),
        Value::Boolean(false),
        Value::Empty,
    ] {
        assert_eq!(g(v), NA);
    }
    assert_eq!(told("ERROR.TYPE", "NOPE").0, "5");
    assert_eq!(told("ERROR.TYPE", "#SPILL!").0, "refused function");
    // An area gives one cell: A5 of A4:A6 from row 5, none from row 1.
    for (row, want) in [(5, "2"), (4, NA), (1, "3")] {
        let mut grid = grid(Some((row, 10)));
        let got = eval_in(&mut grid, "ERROR.TYPE(A4:A6)").map(|v| show(&v));
        assert_eq!(got, Ok(want.into()), "{row}");
    }
}
