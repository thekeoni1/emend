//! The lexer against fictional formulas (`specs/0054-reference-lexer.md`,
//! "Acceptance": each span kind, each qualifier kind, the grid rule at both
//! edges and each unreadable input). Every expected value is written out
//! here, never computed by the code under test; the identity test joins the
//! spans of every formula in this file.

use super::*;

/// Every formula a test below reads, for the identity and coverage tests.
const FORMULAS: &[&str] = &[
    "A1+$B$2",
    "SUM(b2:$D$4)",
    "A:C",
    "$B:$B",
    "2:4",
    "$7:$7",
    "Sheet1!A1",
    "'Q1 Plan'!$C$3",
    "'Bob''s'!A1",
    "First:Last!B2",
    "'Jan 1:Dec 2'!A1",
    "[1]Data!A1",
    "'[2]Q1 Plan'!$A$1:$B$9",
    "[1]!Rate*2",
    "#REF!A1+#REF!",
    "Data!#REF!",
    "Data!Rate",
    "Sales[Amount]",
    "Sales[[#This Row],[Amount]]",
    "[@Amount]*2",
    "Sales[Price'[usd']]",
    "Rate*_xlfn.XLOOKUP(A1,B:B,C:C)",
    "LOG10(100)",
    "IF(TRUE,\"A1\",#DIV/0!)+#N/A",
    "#N/A/ROUND(A1,0)",
    "Data!#n/a/2",
    "1.5E+3*2",
    "XFD1048576",
    "XFE1+A1048577",
    "XFD:XFD",
    "1048576:1048576",
    "1048577:1048577",
    "A0+ABCD1",
    "'\u{dc}bersicht'!A1+Donn\u{e9}es!B2",
    "SUM(A1 B1:C2)",
    "{1,2;3,4}",
    "'[1]'!Rate",
    "[1]Total",
    "XFE:XFE",
    "",
];

/// The span texts in order.
fn texts<'a>(formula: &'a str, spans: &[Span]) -> Vec<&'a str> {
    spans.iter().map(|s| &formula[s.range.clone()]).collect()
}

fn lex(formula: &str) -> Vec<Span> {
    spans(formula).expect("the fixture is readable")
}

fn component(axis: Axis, index: u32, absolute: bool, range: Range<usize>) -> Component {
    Component {
        axis,
        index,
        absolute,
        range,
    }
}

fn col(index: u32, absolute: bool, range: Range<usize>) -> Component {
    component(Axis::Column, index, absolute, range)
}

fn row(index: u32, absolute: bool, range: Range<usize>) -> Component {
    component(Axis::Row, index, absolute, range)
}

fn reference(span: &Span) -> &Reference {
    match &span.kind {
        Kind::Reference(reference) => reference,
        other => panic!("not a reference: {other:?}"),
    }
}

fn qualifier(
    range: Range<usize>,
    quoted: bool,
    workbook: Option<u32>,
    sheets: Sheets,
) -> Qualifier {
    Qualifier {
        range,
        quoted,
        workbook,
        sheets,
    }
}

#[test]
fn joined_spans_are_the_input_for_every_formula_here() {
    let mut read = 0;
    for formula in FORMULAS {
        let spans = lex(formula);
        let mut at = 0;
        for span in &spans {
            assert_eq!(span.range.start, at, "a gap or an overlap in {formula:?}");
            assert!(
                span.range.end > span.range.start,
                "an empty span in {formula:?}"
            );
            at = span.range.end;
        }
        assert_eq!(at, formula.len(), "the spans stop short in {formula:?}");
        let joined: String = texts(formula, &spans).concat();
        assert_eq!(joined, *formula);
        read += 1;
    }
    assert_eq!(read, 40);
}

#[test]
fn every_kind_and_every_qualifier_kind_appears_in_the_fixtures() {
    let (mut cell, mut area, mut columns, mut rows) = (false, false, false, false);
    let (mut structured, mut name, mut function, mut text) = (false, false, false, false);
    let (mut one, mut range, mut no_sheet, mut deleted, mut external) =
        (false, false, false, false, false);
    for formula in FORMULAS {
        for span in lex(formula) {
            match &span.kind {
                Kind::Reference(r) => match r.form {
                    Form::Cell => cell = true,
                    Form::Area => area = true,
                    Form::Columns => columns = true,
                    Form::Rows => rows = true,
                },
                Kind::Structured { .. } => structured = true,
                Kind::Name => name = true,
                Kind::Function => function = true,
                Kind::Text => text = true,
            }
            if let Some(q) = &span.qualifier {
                external |= q.workbook.is_some();
                match q.sheets {
                    Sheets::One => one = true,
                    Sheets::Range => range = true,
                    Sheets::NoSheet => no_sheet = true,
                    Sheets::Deleted => deleted = true,
                }
            }
        }
    }
    assert_eq!(
        [cell, area, columns, rows, structured, name, function, text],
        [true; 8]
    );
    assert_eq!([one, range, no_sheet, deleted, external], [true; 5]);
}

#[test]
fn a_cell_relative_and_absolute() {
    let f = "A1+$B$2";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["A1", "+", "$B$2"]);
    assert_eq!(
        reference(&s[0]),
        &Reference {
            form: Form::Cell,
            components: vec![col(1, false, 0..1), row(1, false, 1..2)],
        }
    );
    assert_eq!(s[1].kind, Kind::Text);
    assert_eq!(
        reference(&s[2]).components,
        [col(2, true, 4..5), row(2, true, 6..7)]
    );
    assert!(s.iter().all(|span| span.qualifier.is_none()));
}

#[test]
fn an_area_in_a_function_case_as_written() {
    let f = "SUM(b2:$D$4)";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["SUM", "(", "b2:$D$4", ")"]);
    assert_eq!(s[0].kind, Kind::Function);
    let r = reference(&s[2]);
    assert_eq!(r.form, Form::Area);
    assert_eq!(
        r.components,
        [
            col(2, false, 4..5),
            row(2, false, 5..6),
            col(4, true, 8..9),
            row(4, true, 10..11),
        ]
    );
    assert_eq!(&f[4..5], "b");
}

#[test]
fn whole_columns_and_whole_rows() {
    let r = lex("A:C");
    assert_eq!(r.len(), 1);
    assert_eq!(
        reference(&r[0]),
        &Reference {
            form: Form::Columns,
            components: vec![col(1, false, 0..1), col(3, false, 2..3)],
        }
    );
    assert_eq!(
        reference(&lex("$B:$B")[0]).components,
        [col(2, true, 1..2), col(2, true, 4..5)]
    );
    let r = lex("2:4");
    assert_eq!(r.len(), 1);
    assert_eq!(
        reference(&r[0]),
        &Reference {
            form: Form::Rows,
            components: vec![row(2, false, 0..1), row(4, false, 2..3)],
        }
    );
    assert_eq!(
        reference(&lex("$7:$7")[0]).components,
        [row(7, true, 1..2), row(7, true, 4..5)]
    );
}

#[test]
fn an_unquoted_sheet() {
    let f = "Sheet1!A1";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["Sheet1!A1"]);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..6, false, None, Sheets::One))
    );
    assert_eq!(
        reference(&s[0]).components,
        [col(1, false, 7..8), row(1, false, 8..9)]
    );
}

#[test]
fn a_quoted_sheet() {
    let f = "'Q1 Plan'!$C$3";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["'Q1 Plan'!$C$3"]);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..9, true, None, Sheets::One))
    );
    assert_eq!(reference(&s[0]).form, Form::Cell);
}

#[test]
fn a_quoted_sheet_with_an_escaped_quote() {
    let f = "'Bob''s'!A1";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["'Bob''s'!A1"]);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..8, true, None, Sheets::One))
    );
}

#[test]
fn a_sheet_range_unquoted_and_quoted() {
    let f = "First:Last!B2";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..10, false, None, Sheets::Range))
    );
    let f = "'Jan 1:Dec 2'!A1";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..13, true, None, Sheets::Range))
    );
}

#[test]
fn an_external_workbook_unquoted_quoted_and_without_a_sheet() {
    let f = "[1]Data!A1";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..7, false, Some(1), Sheets::One))
    );
    let f = "'[2]Q1 Plan'!$A$1:$B$9";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..12, true, Some(2), Sheets::One))
    );
    assert_eq!(reference(&s[0]).form, Form::Area);
    let f = "[1]!Rate*2";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["[1]!Rate", "*2"]);
    assert_eq!(s[0].kind, Kind::Name);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..3, false, Some(1), Sheets::NoSheet))
    );
}

#[test]
fn a_quoted_workbook_index_alone_names_no_sheet() {
    // specs/0054 ruling B 2: corrected to read as naming no sheet.
    let f = "'[1]'!Rate";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(s[0].kind, Kind::Name);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..5, true, Some(1), Sheets::NoSheet))
    );
}

#[test]
fn a_workbook_index_with_no_bang_after_it_stays_a_structured_reference() {
    let f = "[1]Total";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["[1]", "Total"]);
    assert_eq!(s[0].kind, Kind::Structured { table: None });
    assert_eq!(s[0].qualifier, None);
    assert_eq!(s[1].kind, Kind::Name);
}

#[test]
fn a_deleted_sheet_and_a_qualified_error() {
    let f = "#REF!A1+#REF!";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["#REF!A1", "+#REF!"]);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..4, false, None, Sheets::Deleted))
    );
    assert_eq!(reference(&s[0]).form, Form::Cell);
    assert_eq!(s[1].kind, Kind::Text);
    assert_eq!(s[1].qualifier, None);
    let f = "Data!#REF!";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(s[0].kind, Kind::Text);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..4, false, None, Sheets::One))
    );
}

/// Excel's error values as the spec lists them, written out here.
const ERROR_VALUES_WRITTEN: [&str; 15] = [
    "#NULL!",
    "#DIV/0!",
    "#VALUE!",
    "#REF!",
    "#NAME?",
    "#NUM!",
    "#N/A",
    "#GETTING_DATA",
    "#SPILL!",
    "#CALC!",
    "#FIELD!",
    "#BLOCKED!",
    "#CONNECT!",
    "#UNKNOWN!",
    "#BUSY!",
];

/// The operators and separators a formula may hold after a value.
const OPERATORS: [&str; 16] = [
    "+", "-", "*", "/", "^", "&", "=", "<>", "<", ">", "<=", ">=", "%", ",", " ", ":",
];

#[test]
fn each_error_value_ends_where_the_value_ends() {
    for value in ERROR_VALUES_WRITTEN {
        for written in [value.to_string(), value.to_ascii_lowercase()] {
            for op in OPERATORS {
                // A reference after the operator is a reference span, so
                // the error literal and the operator are one text span
                // and no more.
                let f = format!("{written}{op}A1");
                let s = lex(&f);
                assert_eq!(
                    texts(&f, &s),
                    [format!("{written}{op}"), "A1".to_string()],
                    "{f:?}"
                );
                assert_eq!(s[0].kind, Kind::Text, "{f:?}");
                assert_eq!(reference(&s[1]).form, Form::Cell, "{f:?}");
                // A function call after the operator is a function's name.
                let f = format!("{written}{op}ROUND(B2,0)");
                let s = lex(&f);
                assert_eq!(
                    texts(&f, &s),
                    [
                        format!("{written}{op}"),
                        "ROUND".to_string(),
                        "(".to_string(),
                        "B2".to_string(),
                        ",0)".to_string()
                    ],
                    "{f:?}"
                );
                assert_eq!(s[1].kind, Kind::Function, "{f:?}");
            }
        }
    }
}

#[test]
fn an_open_error_value_needs_a_boundary() {
    // `#N/A` and `#GETTING_DATA` end in neither `!` nor `?`. Followed by a
    // letter, a digit or `_` the text is one literal, read as before the
    // fix (specs/0062 ruling D); followed by an operator the value ends.
    for value in ["#N/A", "#n/a", "#GETTING_DATA", "#getting_data"] {
        for next in ["B", "b", "2", "_"] {
            let f = format!("{value}{next}+C3");
            let s = lex(&f);
            assert_eq!(
                texts(&f, &s),
                [format!("{value}{next}+"), "C3".to_string()],
                "{f:?}"
            );
            assert_eq!(s[0].kind, Kind::Text, "{f:?}");
            assert_eq!(s.len(), 2, "{f:?}");
        }
        // Before the fix the literal ran over `B2`; it still does.
        let f = format!("{value}B2");
        let s = lex(&f);
        assert_eq!(texts(&f, &s), [f.as_str()], "{f:?}");
        assert_eq!(s[0].kind, Kind::Text, "{f:?}");
        for op in OPERATORS {
            let f = format!("{value}{op}D4");
            let s = lex(&f);
            assert_eq!(
                texts(&f, &s),
                [format!("{value}{op}"), "D4".to_string()],
                "{f:?}"
            );
            assert_eq!(reference(&s[1]).form, Form::Cell, "{f:?}");
        }
    }
    // A value that ends in `!` or `?` needs no boundary.
    let f = "#NAME?B2";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["#NAME?", "B2"]);
    assert_eq!(reference(&s[1]).form, Form::Cell);
}

#[test]
fn a_digit_after_an_open_error_value_starts_no_row_range() {
    // specs/0062 ruling F: a digit after `#N/A` or `#GETTING_DATA` is part
    // of one literal, so `1:3` after it is not read as whole rows. Without
    // the boundary of ruling D, `#N/A` would end and `1:3` be rows.
    for value in ["#N/A", "#n/a", "#GETTING_DATA", "#getting_data"] {
        let f = format!("{value}1:3");
        let s = lex(&f);
        assert_eq!(texts(&f, &s), [f.as_str()], "{f:?}");
        assert_eq!(s.len(), 1, "{f:?}");
        assert_eq!(s[0].kind, Kind::Text, "{f:?}");
    }
}

#[test]
fn a_qualified_error_value_ends_where_the_value_ends() {
    let f = "Data!#n/a/2";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["Data!#n/a", "/2"]);
    assert_eq!(s[0].kind, Kind::Text);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..4, false, None, Sheets::One))
    );
    assert_eq!(s[1].qualifier, None);
    let f = "#N/A/ROUND(A1,0)";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["#N/A/", "ROUND", "(", "A1", ",0)"]);
    assert_eq!(s[1].kind, Kind::Function);
}

#[test]
fn a_deleted_sheet_qualifier_is_still_read_as_one() {
    for (f, want) in [
        ("#REF!A1", ["#REF!A1"].as_slice()),
        ("#ref!$B$2:C3", ["#ref!$B$2:C3"].as_slice()),
        ("#REF!Rate*2", ["#REF!Rate", "*2"].as_slice()),
    ] {
        let s = lex(f);
        assert_eq!(texts(f, &s), want, "{f:?}");
        assert_eq!(
            s[0].qualifier,
            Some(qualifier(0..4, false, None, Sheets::Deleted)),
            "{f:?}"
        );
    }
}

#[test]
fn other_text_after_a_hash_is_read_as_before() {
    // Not one of Excel's error values: the run of letters, digits, `/` and
    // `_` to a `!` or `?` is one literal, so a reference inside it is not
    // found.
    for (f, want) in [
        ("#WHAT/A1+B2", ["#WHAT/A1+", "B2"].as_slice()),
        ("#X_1!*C3", ["#X_1!*", "C3"].as_slice()),
        ("#+D4", ["#+", "D4"].as_slice()),
    ] {
        let s = lex(f);
        assert_eq!(texts(f, &s), want, "{f:?}");
        assert_eq!(s[0].kind, Kind::Text, "{f:?}");
    }
}

#[test]
fn a_qualified_name() {
    let f = "Data!Rate";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(s[0].kind, Kind::Name);
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..4, false, None, Sheets::One))
    );
}

#[test]
fn structured_references_kept_whole() {
    let f = "Sales[Amount]";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(s[0].kind, Kind::Structured { table: Some(0..5) });
    let f = "Sales[[#This Row],[Amount]]";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(s[0].kind, Kind::Structured { table: Some(0..5) });
    let f = "[@Amount]*2";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["[@Amount]", "*2"]);
    assert_eq!(s[0].kind, Kind::Structured { table: None });
    let f = "Sales[Price'[usd']]";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(s[0].kind, Kind::Structured { table: Some(0..5) });
}

#[test]
fn names_and_function_names() {
    let f = "Rate*_xlfn.XLOOKUP(A1,B:B,C:C)";
    let s = lex(f);
    assert_eq!(
        texts(f, &s),
        [
            "Rate",
            "*",
            "_xlfn.XLOOKUP",
            "(",
            "A1",
            ",",
            "B:B",
            ",",
            "C:C",
            ")"
        ]
    );
    assert_eq!(s[0].kind, Kind::Name);
    assert_eq!(s[2].kind, Kind::Function);
    assert_eq!(reference(&s[6]).form, Form::Columns);
    // A cell's letters and digits before `(` are a function's name.
    let f = "LOG10(100)";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["LOG10", "(100)"]);
    assert_eq!(s[0].kind, Kind::Function);
}

#[test]
fn text_holds_strings_errors_numbers_and_booleans() {
    let f = "IF(TRUE,\"A1\",#DIV/0!)+#N/A";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["IF", "(TRUE,\"A1\",#DIV/0!)+#N/A"]);
    assert_eq!(s[1].kind, Kind::Text);
    let f = "1.5E+3*2";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(s[0].kind, Kind::Text);
    let f = "{1,2;3,4}";
    assert_eq!(texts(f, &lex(f)), [f]);
    let f = "SUM(A1 B1:C2)";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["SUM", "(", "A1", " ", "B1:C2", ")"]);
    assert!(lex("").is_empty());
}

#[test]
fn the_grid_rule_at_its_last_column_and_row() {
    let f = "XFD1048576";
    let s = lex(f);
    assert_eq!(
        reference(&s[0]).components,
        [col(16384, false, 0..3), row(1_048_576, false, 3..10)]
    );
    let r = lex("XFD:XFD");
    assert_eq!(
        reference(&r[0]).components,
        [col(16384, false, 0..3), col(16384, false, 4..7)]
    );
    let r = lex("1048576:1048576");
    assert_eq!(
        reference(&r[0]).components,
        [row(1_048_576, false, 0..7), row(1_048_576, false, 8..15)]
    );
}

#[test]
fn the_grid_rule_one_past_each_edge_gives_a_name() {
    let f = "XFE1+A1048577";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["XFE1", "+", "A1048577"]);
    assert_eq!(s[0].kind, Kind::Name);
    assert_eq!(s[2].kind, Kind::Name);
    let f = "1048577:1048577";
    let s = lex(f);
    assert_eq!(texts(f, &s), [f]);
    assert_eq!(s[0].kind, Kind::Text);
    // A row from 0 and a column of four letters are not on the grid either.
    // One column past the last, as whole columns: two names around a `:`.
    let f = "XFE:XFE";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["XFE", ":", "XFE"]);
    assert_eq!(
        [&s[0].kind, &s[1].kind, &s[2].kind],
        [&Kind::Name, &Kind::Text, &Kind::Name]
    );
    let f = "A0+ABCD1";
    let s = lex(f);
    assert_eq!(texts(f, &s), ["A0", "+", "ABCD1"]);
    assert_eq!([&s[0].kind, &s[2].kind], [&Kind::Name, &Kind::Name]);
}

#[test]
fn sheets_named_past_ascii() {
    let f = "'\u{dc}bersicht'!A1+Donn\u{e9}es!B2";
    let s = lex(f);
    assert_eq!(
        texts(f, &s),
        ["'\u{dc}bersicht'!A1", "+", "Donn\u{e9}es!B2"]
    );
    assert_eq!(
        s[0].qualifier,
        Some(qualifier(0..12, true, None, Sheets::One))
    );
    assert_eq!(
        s[2].qualifier,
        Some(qualifier(16..24, false, None, Sheets::One))
    );
}

#[test]
fn each_unreadable_input_is_refused_with_the_one_message() {
    for formula in [
        "\"unclosed",
        "A1&\"x\"\"",
        "'Q1 Plan!A1",
        "'Q1 Plan'A1",
        "Sales[Amount",
        "[@Amount",
        "Sales[Price']",
        "Data!",
        "'Q1 Plan'!+1",
    ] {
        assert_eq!(spans(formula), Err(Unreadable), "{formula:?}");
    }
    assert_eq!(Unreadable.to_string(), "a formula could not be read");
}
