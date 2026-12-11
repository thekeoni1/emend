//! The repair rule against fictional formulas
//! (`specs/0055-reference-repair-rows-columns.md`, "Acceptance", first
//! bullet): each form against each case of the shift rule on each axis, with
//! and without `$`, with and without a qualifier, quoted and unquoted, and
//! each kind left as written; and an insertion then the same deletion over a
//! table of formulas. Every expected text is written out here, never computed
//! by the code under test.

use super::*;

/// The shifted sheet's name in every test that does not name another.
const SHEET: &str = "Data";

fn rows(insert: bool, at: u32, count: u32) -> Shift {
    Shift {
        axis: Axis::Row,
        at,
        count,
        insert,
    }
}

fn columns(insert: bool, at: u32, count: u32) -> Shift {
    Shift {
        axis: Axis::Column,
        at,
        count,
        insert,
    }
}

/// What a case expects: `None` the formula unchanged, `Some((text, changed,
/// removed))` the repaired text and its counts.
type Expected<'a> = Option<(&'a str, u32, u32)>;

/// Checks each `(formula, expected)` pair under one shift, in the shifted
/// sheet: `None` expects the formula unchanged, `Some((text, changed,
/// removed))` the repaired text and its counts.
fn check(shift: Shift, sheet: &str, in_sheet: bool, cases: &[(&str, Expected)]) {
    for &(formula, expected) in cases {
        let got = repair(formula, &shift, sheet, in_sheet);
        let want = Ok(match expected {
            None => Repaired::Unchanged,
            Some((text, changed, removed)) => Repaired::Changed {
                text: text.to_string(),
                changed,
                removed,
            },
        });
        assert_eq!(got, want, "{formula} under {shift:?}, in sheet {in_sheet}");
    }
}

fn moved(text: &str) -> Expected<'_> {
    Some((text, 1, 0))
}

const GONE: Expected<'static> = Some(("#REF!", 0, 1));

#[test]
fn row_insertion() {
    // Two rows inserted at row 5: rows 5 and 6 are new.
    check(
        rows(true, 5, 2),
        SHEET,
        true,
        &[
            // A cell: before, at, after, and at the grid's edge.
            ("A4", None),
            ("A5", moved("A7")),
            ("A9", moved("A11")),
            ("A1048574", moved("A1048576")),
            ("A1048575", GONE),
            ("A1048576", GONE),
            // `$` follows the cell and stays as written.
            ("$A$5", moved("$A$7")),
            ("A$5", moved("A$7")),
            ("$A5", moved("$A7")),
            ("$A$4", None),
            // A changed reference is written in upper case; an unchanged one
            // as written.
            ("a5", moved("A7")),
            ("b4", None),
            // An area: before, ending at the point, straddling, starting at
            // it, after, grown past the grid, moved past it.
            ("A1:B4", None),
            ("A4:B5", moved("A4:B7")),
            ("A3:B6", moved("A3:B8")),
            ("A5:B6", moved("A7:B8")),
            ("A8:B9", moved("A10:B11")),
            ("A10:B1048576", moved("A12:B1048576")),
            ("A1:B1048576", None),
            ("A1048575:B1048576", GONE),
            ("$A$3:$B$6", moved("$A$3:$B$8")),
            ("$A3:B$6", moved("$A3:B$8")),
            // Corners written in reverse: the lower one is the start.
            ("B6:A3", moved("B8:A3")),
            // Whole rows.
            ("1:4", None),
            ("3:6", moved("3:8")),
            ("5:6", moved("7:8")),
            ("$5:$6", moved("$7:$8")),
            ("$3:6", moved("$3:8")),
            ("1:1048576", None),
            ("7:1048576", moved("9:1048576")),
            ("1048576:1048576", GONE),
            // Whole columns are untouched by a row shift.
            ("A:C", None),
            ("$A:$XFD", None),
        ],
    );
}

#[test]
fn row_deletion() {
    // Two rows deleted at row 5: rows 5 and 6 are gone.
    check(
        rows(false, 5, 2),
        SHEET,
        true,
        &[
            // A cell: before, inside, after, at the grid's edge.
            ("A4", None),
            ("A5", GONE),
            ("A6", GONE),
            ("$A$6", GONE),
            ("A7", moved("A5")),
            ("$A$7", moved("$A$5")),
            ("A$9", moved("A$7")),
            ("A1048576", moved("A1048574")),
            // An area: before, ending inside, straddling, wholly inside,
            // starting inside, after, to the grid's edge.
            ("A1:B4", None),
            ("A1:B5", moved("A1:B4")),
            ("A1:B6", moved("A1:B4")),
            ("A3:B8", moved("A3:B6")),
            ("A5:B6", GONE),
            ("$A$5:$B$6", GONE),
            ("A5:B5", GONE),
            ("A5:B8", moved("A5:B6")),
            ("A6:B9", moved("A5:B7")),
            ("A7:B9", moved("A5:B7")),
            // The whole axis stays whole (ruling H 1).
            ("A1:B1048576", None),
            ("$A$3:$B$8", moved("$A$3:$B$6")),
            ("B8:A3", moved("B6:A3")),
            // Whole rows.
            ("1:4", None),
            ("5:6", GONE),
            ("$6:$6", GONE),
            ("4:7", moved("4:5")),
            ("6:7", moved("5:5")),
            ("7:7", moved("5:5")),
            ("$7:$9", moved("$5:$7")),
            ("1:1048576", None),
            // Whole columns are untouched by a row shift.
            ("A:C", None),
        ],
    );
}

#[test]
fn column_insertion() {
    // Two columns inserted at column C: C and D are new.
    check(
        columns(true, 3, 2),
        SHEET,
        true,
        &[
            // A cell: before, at, after, the letters carrying, the grid's
            // edge.
            ("B1", None),
            ("C1", moved("E1")),
            ("D7", moved("F7")),
            ("Z1", moved("AB1")),
            ("AZ1", moved("BB1")),
            ("ZZ1", moved("AAB1")),
            ("XFB1", moved("XFD1")),
            ("XFC1", GONE),
            ("XFD1", GONE),
            ("$C$1", moved("$E$1")),
            ("$C1", moved("$E1")),
            ("C$1", moved("E$1")),
            ("c1", moved("E1")),
            ("b1", None),
            // An area.
            ("A1:B5", None),
            ("B1:C5", moved("B1:E5")),
            ("C1:D5", moved("E1:F5")),
            ("$B$1:$C$5", moved("$B$1:$E$5")),
            ("D1:XFD1", moved("F1:XFD1")),
            ("A1:XFD1", None),
            ("XFC1:XFD1", GONE),
            ("C5:B1", moved("E5:B1")),
            // Whole columns.
            ("A:B", None),
            ("B:C", moved("B:E")),
            ("C:D", moved("E:F")),
            ("$C:$D", moved("$E:$F")),
            ("c:d", moved("E:F")),
            ("A:XFD", None),
            ("XFD:XFD", GONE),
            // Whole rows are untouched by a column shift.
            ("2:4", None),
            ("$1:$1048576", None),
        ],
    );
}

#[test]
fn column_deletion() {
    // Two columns deleted at column C: C and D are gone.
    check(
        columns(false, 3, 2),
        SHEET,
        true,
        &[
            ("B1", None),
            ("C1", GONE),
            ("$D$1", GONE),
            ("E1", moved("C1")),
            ("$E$1", moved("$C$1")),
            ("AB1", moved("Z1")),
            ("XFD1", moved("XFB1")),
            ("A1:B5", None),
            ("B1:C5", moved("B1:B5")),
            ("B1:E5", moved("B1:C5")),
            ("C1:D5", GONE),
            ("D1:F5", moved("C1:D5")),
            ("A1:XFD1", None),
            ("A:B", None),
            ("B:D", moved("B:B")),
            ("C:D", GONE),
            ("$C:$C", GONE),
            ("D:F", moved("C:D")),
            ("E:E", moved("C:C")),
            ("2:4", None),
        ],
    );
}

#[test]
fn deletion_from_the_first_index() {
    check(
        rows(false, 1, 3),
        SHEET,
        true,
        &[
            ("A1", GONE),
            ("A3", GONE),
            ("A4", moved("A1")),
            ("A1:A3", GONE),
            ("A2:A9", moved("A1:A6")),
            ("1:1048576", None),
        ],
    );
    check(
        columns(false, 1, 1),
        SHEET,
        true,
        &[
            ("A1", GONE),
            ("B1", moved("A1")),
            ("A:B", moved("A:A")),
            ("A:A", GONE),
        ],
    );
}

#[test]
fn an_interval_over_the_whole_axis_is_left_as_written() {
    // Ruling H 1: on each axis, by an insertion and a deletion, with and
    // without `$`, in the area, whole-row and whole-column forms; and an
    // interval one short of the whole axis still takes the rule.
    for insert in [true, false] {
        check(
            rows(insert, 2, 1),
            SHEET,
            true,
            &[
                ("A1:B1048576", None),
                ("$A$1:$B$1048576", None),
                ("B1048576:A1", None),
                ("1:1048576", None),
                ("$1:$1048576", None),
                ("A1:XFD1048576", None),
                ("$A$1:$XFD$1048576", None),
                ("Data!A1:A1048576", None),
            ],
        );
        check(
            columns(insert, 2, 1),
            SHEET,
            true,
            &[
                ("A1:XFD1", None),
                ("$A$1:$XFD$3", None),
                ("A:XFD", None),
                ("$A:$XFD", None),
                ("A1:XFD1048576", None),
                ("$A$1:$XFD$1048576", None),
            ],
        );
    }
    check(
        rows(false, 2, 1),
        SHEET,
        true,
        &[
            ("A1:B1048575", moved("A1:B1048574")),
            ("A2:B1048576", moved("A2:B1048575")),
            ("1:1048575", moved("1:1048574")),
            ("$2:$1048576", moved("$2:$1048575")),
        ],
    );
    check(
        rows(true, 2, 1),
        SHEET,
        true,
        &[
            ("A1:B1048575", moved("A1:B1048576")),
            ("2:1048576", moved("3:1048576")),
        ],
    );
    check(
        columns(false, 2, 1),
        SHEET,
        true,
        &[("A1:XFC1", moved("A1:XFB1")), ("$B:$XFD", moved("$B:$XFC"))],
    );
    check(
        columns(true, 2, 1),
        SHEET,
        true,
        &[("A:XFC", moved("A:XFD")), ("B1:XFD1", moved("C1:XFD1"))],
    );
}

#[test]
fn qualifiers_in_the_shifted_sheet() {
    check(
        rows(true, 5, 1),
        SHEET,
        true,
        &[
            // The sheet's own name, unquoted and quoted, in any ASCII case.
            ("Data!A5", moved("Data!A6")),
            ("'Data'!A5", moved("'Data'!A6")),
            ("data!A5", moved("data!A6")),
            ("DATA!$A$5:$B$5", moved("DATA!$A$6:$B$6")),
            ("'dAtA'!5:5", moved("'dAtA'!6:6")),
            // Another sheet's name.
            ("Other!A5", None),
            ("'Data 2'!A5", None),
        ],
    );
    check(
        rows(false, 5, 1),
        SHEET,
        true,
        &[
            ("Data!A5", Some(("Data!#REF!", 0, 1))),
            ("'Data'!$A$5", Some(("'Data'!#REF!", 0, 1))),
            ("Other!A5", None),
        ],
    );
}

#[test]
fn qualifiers_in_another_sheet_or_a_defined_name() {
    // Not in the shifted sheet: only a qualifier naming it is repaired.
    check(
        rows(true, 5, 1),
        SHEET,
        false,
        &[
            ("A5", None),
            ("$A$5:$B$9", None),
            ("Data!A5", moved("Data!A6")),
            ("'Data'!$A$5:$B$9", moved("'Data'!$A$6:$B$10")),
            ("Other!A5", None),
            ("A5+Data!A5", Some(("A5+Data!A6", 1, 0))),
        ],
    );
    check(
        columns(false, 2, 1),
        SHEET,
        false,
        &[
            ("B1", None),
            ("Data!B1", Some(("Data!#REF!", 0, 1))),
            ("Data!C1", moved("Data!B1")),
        ],
    );
}

#[test]
fn quoted_names() {
    // A doubled quote is one quote of the name.
    check(
        rows(true, 2, 1),
        "Bob's",
        false,
        &[
            ("'Bob''s'!A2", moved("'Bob''s'!A3")),
            ("'bob''S'!A2:A4", moved("'bob''S'!A3:A5")),
            ("'Bob'''!A2", None),
            ("'Bobs'!A2", None),
        ],
    );
    check(
        rows(false, 2, 1),
        "Q1 Plan",
        false,
        &[
            ("'Q1 Plan'!$A$2", Some(("'Q1 Plan'!#REF!", 0, 1))),
            ("'q1 plan'!A3", moved("'q1 plan'!A2")),
        ],
    );
    // Case is compared for ASCII letters alone: other letters compare as
    // written.
    check(
        rows(true, 2, 1),
        "\u{c9}t\u{e9}",
        false,
        &[
            ("'\u{c9}t\u{e9}'!A2", moved("'\u{c9}t\u{e9}'!A3")),
            ("\u{c9}T\u{e9}!A2", moved("\u{c9}T\u{e9}!A3")),
            ("'\u{e9}t\u{e9}'!A2", None),
        ],
    );
}

/// The kinds left as written under every shift, in the shifted sheet named
/// `Data`, each with a reference that would otherwise move or be removed.
const LEFT_AS_WRITTEN: &[&str] = &[
    // An external workbook, unquoted and quoted, and its own name.
    "[1]Data!A5",
    "'[1]Data'!$A$5:$B$9",
    "[1]!Rate",
    // A sheet range, unquoted and quoted.
    "Data:Other!A5",
    "'Data:Other'!A5",
    "Other:Data!C5",
    // A deleted sheet's qualifier.
    "#REF!A5",
    "#REF!C3:D9",
    // Structured references.
    "Sales[Amount]",
    "Sales[[#This Row],[A5]]",
    "[@A5]",
    // Names, qualified or not, and a function's name.
    "Rate",
    "Data!Rate",
    "A5x",
    "LOG10(100)",
    "C5(1)",
    // Text: a string, an error literal, a number, a boolean.
    "\"A5\"",
    "#REF!",
    "Data!#REF!",
    "5.5",
    "TRUE",
];

#[test]
fn kinds_left_as_written() {
    for shift in [
        rows(true, 5, 1),
        rows(false, 5, 1),
        rows(false, 3, 3),
        columns(true, 3, 1),
        columns(false, 3, 1),
        columns(false, 1, 3),
    ] {
        let cases: Vec<_> = LEFT_AS_WRITTEN.iter().map(|&f| (f, None)).collect();
        check(shift, SHEET, true, &cases);
        check(shift, SHEET, false, &cases);
    }
}

#[test]
fn whole_formulas() {
    check(
        rows(true, 5, 1),
        SHEET,
        true,
        &[
            (
                "SUM(A1:A9)+A5-Data!B7+Other!A9",
                Some(("SUM(A1:A10)+A6-Data!B8+Other!A9", 3, 0)),
            ),
            // Text between spans, spacing and case of what is unchanged are
            // copied as written.
            ("b4 + a5", Some(("b4 + A6", 1, 0))),
            (
                "IF( A5 >0 , \"A5\" ,b2 )",
                Some(("IF( A6 >0 , \"A5\" ,b2 )", 1, 0)),
            ),
            // A formula whose references all stay is unchanged.
            ("SUM(A1:A4)*Other!A5", None),
            ("", None),
            ("1+2", None),
        ],
    );
    check(
        rows(false, 5, 1),
        SHEET,
        true,
        &[
            (
                "SUM(A1:A9)+A5-Data!B7+Other!A9",
                Some(("SUM(A1:A8)+#REF!-Data!B6+Other!A9", 2, 1)),
            ),
            // Each span alone: the operator between them stays.
            ("Data!A1:Data!A5", Some(("Data!A1:Data!#REF!", 0, 1))),
            ("A1:A5 A5:B9", Some(("A1:A4 A5:B8", 2, 0))),
            ("A5+A5", Some(("#REF!+#REF!", 0, 2))),
            ("Data!A1:Data!A6", Some(("Data!A1:Data!A5", 1, 0))),
        ],
    );
}

#[test]
fn unreadable() {
    for formula in ["'Data", "\"A5", "Sales[A5", "'Data'A5", "Data!"] {
        assert_eq!(
            repair(formula, &rows(true, 5, 1), SHEET, true),
            Err(Unreadable),
            "{formula}"
        );
    }
}

/// Formulas written in Excel's own form (upper-case letters, no reference
/// at the grid's edge), for the round trip.
const ROUND_TRIP: &[&str] = &[
    "A1",
    "B2+C3*D4",
    "$A$1+A$2+$A3",
    "SUM(A1:D9)",
    "SUM($B$2:$C$7)/COUNT(B2:B7)",
    "A:A",
    "$B:$D",
    "1:1",
    "$2:$5",
    "Data!A1+'Data'!B5:C9",
    "Other!A1+Data!E5",
    "[1]Data!A5+#REF!A5+Sales[Amount]+Rate",
    "IF(A5>0,\"A5\",VLOOKUP(E5,Data!$A$1:$F$99,3,FALSE))",
    "SUMIFS(C:C,A:A,\">0\",B:B,E2)",
    "INDEX(A1:Z100,MATCH(Q7,A1:A100,0),5)",
    "OFFSET(C3,1,1)+INDIRECT(\"A1\")",
    "Data!A1:Data!C7",
    "AA10:AB20+ZZ5",
];

#[test]
fn insertion_then_deletion_gives_the_formula_back() {
    let points = [
        (1, 1),
        (1, 3),
        (2, 1),
        (3, 2),
        (5, 1),
        (5, 4),
        (26, 2),
        (100, 1),
    ];
    for axis in [Axis::Row, Axis::Column] {
        for &(at, count) in &points {
            let shift = |insert| Shift {
                axis,
                at,
                count,
                insert,
            };
            for in_sheet in [true, false] {
                for &formula in ROUND_TRIP {
                    let inserted = match repair(formula, &shift(true), SHEET, in_sheet) {
                        Ok(Repaired::Unchanged) => formula.to_string(),
                        Ok(Repaired::Changed { text, removed, .. }) => {
                            assert_eq!(removed, 0, "{formula}");
                            text
                        }
                        Err(e) => panic!("{formula}: {e}"),
                    };
                    let back = match repair(&inserted, &shift(false), SHEET, in_sheet) {
                        Ok(Repaired::Unchanged) => inserted.clone(),
                        Ok(Repaired::Changed { text, removed, .. }) => {
                            assert_eq!(removed, 0, "{inserted}");
                            text
                        }
                        Err(e) => panic!("{inserted}: {e}"),
                    };
                    assert_eq!(
                        back, formula,
                        "{axis:?} at {at} count {count} via {inserted}"
                    );
                }
            }
        }
    }
}

#[test]
fn insertion_changes_what_the_round_trip_restores() {
    // The round trip above would pass for a repair that changed nothing;
    // these show the insertion it undoes did change the text.
    let shift = rows(true, 1, 1);
    assert_eq!(
        repair("Data!A1+'Data'!B5:C9", &shift, SHEET, false),
        Ok(Repaired::Changed {
            text: "Data!A2+'Data'!B6:C10".to_string(),
            changed: 2,
            removed: 0,
        })
    );
    assert_eq!(
        repair("AA10:AB20+ZZ5", &columns(true, 26, 2), SHEET, true),
        Ok(Repaired::Changed {
            text: "AC10:AD20+AAB5".to_string(),
            changed: 2,
            removed: 0,
        })
    );
}

// The rename and removal rules on one formula
// (`specs/0056-reference-repair-sheets.md`, "Acceptance", first bullet).
// Every expected text is written out here, never computed by the code under
// test.

/// What a sheet rule expects: `None` the formula unchanged, `Some((text,
/// qualifiers))` the new text and the count of qualifiers rewritten.
type Requal<'a> = Option<(&'a str, u32)>;

fn expect(got: Result<Requalified, Unreadable>, expected: Requal, formula: &str) {
    let want = match expected {
        None => Requalified::Unchanged,
        Some((text, qualifiers)) => Requalified::Changed {
            text: text.to_owned(),
            qualifiers,
        },
    };
    assert_eq!(got, Ok(want), "{formula}");
}

fn check_rename(old: &str, new: &str, cases: &[(&str, Requal)]) {
    for &(formula, expected) in cases {
        expect(rename_qualifiers(formula, old, new), expected, formula);
    }
}

/// The worksheets in tab order for a removal of `Data`.
const ORDER: &[&str] = &["Main", "First", "Data", "Other", "Last"];

fn check_remove(removed: &str, cases: &[(&str, Requal)]) {
    check_remove_in(removed, ORDER, cases);
}

fn check_remove_in(removed: &str, order: &[&str], cases: &[(&str, Requal)]) {
    for &(formula, expected) in cases {
        expect(
            remove_qualifiers(formula, removed, order),
            expected,
            formula,
        );
    }
}

#[test]
fn a_rename_from_bare_to_bare() {
    check_rename(
        "Data",
        "Plan",
        &[
            ("Data!A1", Some(("Plan!A1", 1))),
            ("SUM(Data!$B$2:C9)*2", Some(("SUM(Plan!$B$2:C9)*2", 1))),
            ("Data!A:A", Some(("Plan!A:A", 1))),
            ("Data!3:4", Some(("Plan!3:4", 1))),
            // The text after the `!` is copied byte for byte, letter case
            // and `$` included.
            ("Data!$b$2:c9", Some(("Plan!$b$2:c9", 1))),
        ],
    );
}

#[test]
fn a_rename_from_bare_to_quoted_and_from_quoted_to_bare() {
    check_rename(
        "Data",
        "My Plan",
        &[
            ("Data!A1", Some(("'My Plan'!A1", 1))),
            ("'Data'!A1", Some(("'My Plan'!A1", 1))),
        ],
    );
    check_rename(
        "My Data",
        "Plan",
        &[
            ("'My Data'!A1+1", Some(("Plan!A1+1", 1))),
            ("'my data'!B2", Some(("Plan!B2", 1))),
        ],
    );
    check_rename(
        "Old Name",
        "New Name",
        &[("'Old Name'!C3", Some(("'New Name'!C3", 1)))],
    );
}

#[test]
fn a_name_with_an_apostrophe() {
    // To a name with one: written quoted, the apostrophe doubled.
    check_rename("Data", "Bob's", &[("Data!A1", Some(("'Bob''s'!A1", 1)))]);
    // From one: the doubled quote undone before the comparison.
    check_rename("Bob's", "Plan", &[("'Bob''s'!A1", Some(("Plan!A1", 1)))]);
    check_rename("Bob's", "Al's", &[("'BOB''S'!A1", Some(("'Al''s'!A1", 1)))]);
}

#[test]
fn ascii_case_and_only_ascii_case() {
    check_rename(
        "Data",
        "Plan",
        &[
            ("data!A1", Some(("Plan!A1", 1))),
            ("DATA!A1", Some(("Plan!A1", 1))),
            ("'dAtA'!A1", Some(("Plan!A1", 1))),
        ],
    );
    // Letters past ASCII compare as written: no case folding for them.
    check_rename(
        "\u{c9}t\u{e9}",
        "Plan",
        &[
            ("\u{c9}t\u{e9}!A1", Some(("Plan!A1", 1))),
            ("\u{e9}t\u{e9}!A1", None),
        ],
    );
    // A case-only rename rewrites a qualifier that differs from the new
    // name; one already written as the new name is not counted.
    check_rename(
        "data",
        "Data",
        &[
            ("data!A1+Data!B2", Some(("Data!A1+Data!B2", 1))),
            ("Data!A1", None),
        ],
    );
}

#[test]
fn a_name_that_starts_with_a_digit_is_quoted() {
    check_rename("Data", "2024", &[("Data!A1", Some(("'2024'!A1", 1)))]);
    check_rename("Data", "1st", &[("Data!A1", Some(("'1st'!A1", 1)))]);
    check_rename("2024", "Plan", &[("'2024'!A1", Some(("Plan!A1", 1)))]);
}

#[test]
fn a_name_that_reads_as_a_cell_reference_or_a_boolean_is_quoted() {
    // Ruling A 1: a name the lexer reads as one bare qualifier is still
    // quoted when it reads as an A1 or R1C1 reference or a boolean.
    for (name, written) in [
        ("A1", "'A1'!B2"),
        ("XFD1", "'XFD1'!B2"),
        ("R1C1", "'R1C1'!B2"),
        ("TRUE", "'TRUE'!B2"),
        ("My Plan", "'My Plan'!B2"),
        ("x-y", "'x-y'!B2"),
        ("A1:B2", "'A1:B2'!B2"),
    ] {
        check_rename("Data", name, &[("Data!B2", Some((written, 1)))]);
    }
}

#[test]
fn the_quoting_rule_name_by_name() {
    // Each condition of ruling A 1 and its nearest bare neighbour: `true`
    // means written bare.
    //
    // No row is decided by the lexer's test alone, and none can be: a name
    // that passes the character test is a run of `_`, ASCII letters and
    // digits and bytes past ASCII, which the lexer all reads as a name's
    // bytes, not starting with an ASCII digit; followed by `!A1` the lexer
    // reads it as one unquoted qualifier. The conditions after it quote
    // the names the lexer would read otherwise (a cell, an R1C1 form, a
    // boolean). A search over every name of one to four characters from
    // a set of letters, digits, `_` and characters past ASCII (237753 that
    // pass the other tests) found none the lexer's test alone quotes.
    let cases: &[(&str, bool)] = &[
        // The lexer's test and the character test.
        ("Plan", true),
        ("Plan_2024", true),
        ("_x", true),
        ("My Plan", false),
        ("a.b", false),
        ("Q?", false),
        ("a\\b", false),
        ("x-y", false),
        ("Bob's", false),
        ("\u{20ac}uro", false),
        ("Plan\u{a0}A", false),
        ("Tag\u{1f600}", false),
        // Letters past ASCII are alphanumeric: bare.
        ("Donn\u{e9}es", true),
        ("\u{c9}t\u{e9}", true),
        ("\u{30c7}\u{30fc}\u{30bf}", true),
        // A first character that is numeric is quoted, past ASCII too.
        ("2024", false),
        ("1st", false),
        ("\u{0663}x", false),
        ("x_2024", true),
        // One to three ASCII letters followed by one or more ASCII digits,
        // the grid aside (ruling B); letters alone are bare.
        ("A1", false),
        ("XFD1", false),
        ("XFE1", false),
        ("ZZZ99999999", false),
        ("ab12", false),
        ("Q1", false),
        // One letter and digits reads as a cell: quoted (ruling B 2).
        ("x2024", false),
        ("Q", true),
        ("Tax", true),
        ("Sum", true),
        ("Abc", true),
        ("A_1", true),
        ("ABCD1", true),
        ("Taxes", true),
        ("A1B", true),
        // The R1C1 forms, without regard to ASCII case.
        ("R", false),
        ("C", false),
        ("RC", false),
        ("r2", false),
        ("C30", false),
        ("R1C1", false),
        ("r1c", false),
        ("RC5", false),
        ("R10C20", false),
        ("R1D1x", true),
        ("RCxy", true),
        ("Rows", true),
        ("Col1A", true),
        // The booleans, without regard to ASCII case.
        ("TRUE", false),
        ("false", false),
        ("TRUEx", true),
        ("Falsey", true),
    ];
    for &(name, want) in cases {
        assert_eq!(bare(name), want, "{name}");
        let written = qualifier_text(name);
        if want {
            assert_eq!(written, name, "{name}");
        } else {
            assert_eq!(written, format!("'{}'", name.replace('\'', "''")), "{name}");
        }
    }
}

#[test]
fn every_text_either_rule_changes_is_read_by_the_lexer() {
    // Ruling A 2: the qualified name and the qualified error literal on a
    // removal included.
    let formulas = [
        "Data!A1",
        "'Data'!$B$2:C9",
        "SUM(Data!A:A)+Data!3:4",
        "Data!Rate*2",
        "Data!#REF!",
        "Data!A1+Other!B2&\"Data!A1\"",
        "Data!Rate+'[1]Data'!A1",
    ];
    let names = [
        "Plan", "My Plan", "A1", "R1C1", "TRUE", "Bob's", "2024", "Tax", "a.b",
    ];
    let mut checked = 0;
    for formula in formulas {
        let mut texts = Vec::new();
        for new in names {
            texts.push(rename_qualifiers(formula, "Data", new));
        }
        texts.push(remove_qualifiers(formula, "Data", ORDER));
        for got in texts {
            let Ok(Requalified::Changed { text, .. }) = got else {
                panic!("{formula}: expected a change, got {got:?}");
            };
            assert!(
                spans(&text).is_ok(),
                "{formula} -> {text}: the lexer cannot read it"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, formulas.len() * (names.len() + 1));
}

#[test]
fn every_qualified_span_is_renamed_and_each_kind_left_as_written() {
    check_rename(
        "Data",
        "Plan",
        &[
            // A name, an error literal and a function carry the qualifier
            // too.
            ("Data!Rate*2", Some(("Plan!Rate*2", 1))),
            ("Data!#REF!", Some(("Plan!#REF!", 1))),
            ("Data!Fn(1)", Some(("Plan!Fn(1)", 1))),
            ("Data!Tbl[Col]", Some(("Plan!Tbl[Col]", 1))),
            // Left as written: no qualifier, another sheet, a sheet range,
            // an external workbook, a deleted sheet, and text.
            ("A1+B2", None),
            ("Other!A1", None),
            ("Data:Other!A1", None),
            ("'Data:Other'!A1", None),
            ("[1]Data!A1", None),
            ("'[1]Data'!A1", None),
            // A workbook index of 0 is another workbook to the rule
            // (ruling A 4).
            ("[0]Data!A1", None),
            ("'[0]Data'!A1", None),
            ("#REF!A1", None),
            ("\"Data!A1\"&Other!A1", None),
            // A name that only starts like the sheet's is another sheet.
            ("Data2!A1", None),
            ("'Data '!A1", None),
        ],
    );
}

#[test]
fn a_formula_naming_the_sheet_twice() {
    check_rename(
        "Data",
        "My Plan",
        &[
            (
                "Data!A1+'Data'!B2*data!C3",
                Some(("'My Plan'!A1+'My Plan'!B2*'My Plan'!C3", 3)),
            ),
            // A qualifier of another sheet between them is copied as written.
            (
                "Data!A1+'other sheet'!A1+Data!B2",
                Some(("'My Plan'!A1+'other sheet'!A1+'My Plan'!B2", 2)),
            ),
        ],
    );
}

#[test]
fn an_unreadable_formula_is_refused_by_both_rules() {
    for formula in ["'Data!A1", "\"open", "Data!"] {
        assert_eq!(
            rename_qualifiers(formula, "Data", "Plan"),
            Err(Unreadable),
            "{formula}"
        );
        assert_eq!(
            remove_qualifiers(formula, "Data", ORDER),
            Err(Unreadable),
            "{formula}"
        );
    }
}

#[test]
fn a_removal_writes_ref_whole_in_the_spans_place() {
    // `specs/0058` ruling H 3: Excel's own forms, `Gone!B2` as `#REF!`,
    // `SUM(Gone!B2:B4)` as `SUM(#REF!)`, `Gone!B2+First!B3*2` as
    // `#REF!+First!B3*2`; ruling I 1: every kind of span the same.
    check_remove(
        "Data",
        &[
            ("Data!A1", Some(("#REF!", 1))),
            ("SUM(Data!$B$2:C9)", Some(("SUM(#REF!)", 1))),
            ("Data!B2+First!B3*2", Some(("#REF!+First!B3*2", 1))),
            ("'My Data'!A1", None),
            ("'data'!A:A+DATA!3:4", Some(("#REF!+#REF!", 2))),
            ("SUM(Data!B:B)", Some(("SUM(#REF!)", 1))),
            ("Data!Rate", Some(("#REF!", 1))),
            ("Data!#REF!", Some(("#REF!", 1))),
            ("Data!Tbl[Col]", Some(("#REF!", 1))),
            ("Data!Fn(1)", Some(("#REF!(1)", 1))),
            ("Data!A1:Data!A5", Some(("#REF!:#REF!", 2))),
            // Two references joined by the range operator: each written
            // whole, as the rule reads them apart; Excel's own form is not
            // known (the set's case 2, A12).
            ("SUM(Data!B2:Data!B4)", Some(("SUM(#REF!:#REF!)", 2))),
            // Each kind left as written.
            ("A1+B2", None),
            ("Other!A1", None),
            ("[1]Data!A1", None),
            ("[0]Data!A1", None),
            ("'[1]Data'!A1", None),
            ("#REF!A1", None),
            ("#REF!", None),
            ("\"Data!A1\"", None),
            ("Data2!A1", None),
        ],
    );
    check_remove(
        "My Data",
        &[("'My Data'!A1+Other!B2", Some(("#REF!+Other!B2", 1)))],
    );
    check_remove("Bob's", &[("'Bob''s'!A1", Some(("#REF!", 1)))]);
}

#[test]
fn a_removal_moves_a_sheet_range_end_or_writes_ref_whole() {
    // `specs/0058` ruling H 3, the order Main, First, Data, Other, Last:
    // `SUM(First:Gone!B2)` as `SUM(First!B2)` and `SUM(First:Last!B2)`
    // unchanged were seen in Excel; the rest is inferred.
    check_remove(
        "Data",
        &[
            // The removed sheet strictly between the ends.
            ("SUM(First:Last!B2)", None),
            ("SUM(Main:Other!B2)", None),
            // Not an end and not between.
            ("SUM(Other:Last!B2)", None),
            ("SUM(Main:First!B2)", None),
            // At the last end, toward the first; the ends then one sheet.
            ("SUM(First:Data!B2)", Some(("SUM(First!B2)", 1))),
            ("SUM(Main:Data!B2)", Some(("SUM(Main:First!B2)", 1))),
            // At the first end, toward the last.
            ("SUM(Data:Last!B2)", Some(("SUM(Other:Last!B2)", 1))),
            ("SUM(Data:Other!B2)", Some(("SUM(Other!B2)", 1))),
            // Ends written last first: the end moves toward the other.
            ("SUM(Last:Data!B2)", Some(("SUM(Last:Other!B2)", 1))),
            ("SUM(Data:Main!B2)", Some(("SUM(First:Main!B2)", 1))),
            // Both ends the removed sheet.
            ("SUM(Data:Data!B2)", Some(("SUM(#REF!)", 1))),
            ("Data:Data!Rate", Some(("#REF!", 1))),
            // The address after the `!` is copied, whatever its form.
            ("Data:Other!$A$1:B2", Some(("Other!$A$1:B2", 1))),
            ("Main:Data!C:C", Some(("Main:First!C:C", 1))),
            ("Data:Last!3:4", Some(("Other:Last!3:4", 1))),
            // Letter case: compared without regard to it, the kept end as
            // written, the moved end as the order names it.
            ("SUM(data:LAST!B2)", Some(("SUM(Other:LAST!B2)", 1))),
            // Quoted where bare suffices: written bare.
            ("SUM('Main:Data'!B2)", Some(("SUM(Main:First!B2)", 1))),
            // An end the order does not hold, or another workbook's range.
            ("SUM(Data:Nowhere!B2)", None),
            ("SUM(Nowhere:Data!B2)", None),
            ("[1]Data:Other!A1", None),
            // A non-reference span's range moves too.
            ("Data:Other!Fn(1)", Some(("Other!Fn(1)", 1))),
            // Two at once.
            (
                "First:Data!A1+Data!A1+First:Last!A1",
                Some(("First!A1+#REF!+First:Last!A1", 2)),
            ),
        ],
    );
    let order = ["My Main", "X", "Data", "Bob's", "2024"];
    check_remove_in(
        "Data",
        &order,
        &[
            ("'My Main:Data'!A1", Some(("'My Main:X'!A1", 1))),
            ("'Data:Bob''s'!A1", Some(("'Bob''s'!A1", 1))),
            ("'Data:2024'!A1", Some(("'Bob''s:2024'!A1", 1))),
            ("'My Main:2024'!A1", None),
        ],
    );
    // The removed sheet not among the order (not a worksheet): every range
    // is left.
    check_remove_in(
        "Data",
        &["Main", "Other"],
        &[("Data:Other!A1", None), ("Data!A1", Some(("#REF!", 1)))],
    );
}

#[test]
fn a_removed_span_reads_back_with_no_qualifier_naming_the_sheet() {
    for formula in [
        "Data!A1",
        "'Data'!B2:C3",
        "SUM(data!A:A)",
        "Data!3:4",
        "SUM(First:Data!B2)",
        "Data:Last!B2",
        "Data:Data!B2",
        "'My Main:Data'!A1",
    ] {
        let order = ["My Main", "First", "Data", "Other", "Last"];
        let Ok(Requalified::Changed { text, .. }) = remove_qualifiers(formula, "Data", &order)
        else {
            panic!("{formula}: expected a change");
        };
        let read = spans(&text).expect("the new text reads");
        for span in &read {
            if let Some(q) = &span.qualifier {
                let written = text[q.range.clone()].to_ascii_lowercase();
                assert!(!written.contains("data"), "{formula} -> {text}");
            }
        }
    }
}

#[test]
fn a_rename_and_back_gives_the_input_where_its_quoting_is_the_rules() {
    // (formula, old, new, whether the input's own quoting of `old` is what
    // the rule writes, and if not the text the round trip gives).
    let cases: &[(&str, &str, &str, Option<&str>)] = &[
        ("Data!A1+Other!B2", "Data", "My Plan", None),
        ("SUM('My Data'!A:A)", "My Data", "Plan", None),
        ("'Bob''s'!A1*Bob!B2", "Bob's", "Al", None),
        ("Data!$A$1:$B$9&\"Data!A1\"", "Data", "2024", None),
        ("'2024'!A1", "2024", "x-y", None),
        ("Data!Rate+'[1]Data'!A1", "Data", "Plan", None),
        // Quoted where the rule writes it bare: the round trip writes it
        // bare.
        ("'Data'!A1", "Data", "My Plan", Some("Data!A1")),
        // Letter case: the round trip writes the old name as given.
        ("data!A1", "Data", "Plan", Some("Data!A1")),
    ];
    for &(formula, old, new, differs) in cases {
        let there = match rename_qualifiers(formula, old, new) {
            Ok(Requalified::Changed { text, .. }) => text,
            other => panic!("{formula}: {other:?}"),
        };
        let back = match rename_qualifiers(&there, new, old) {
            Ok(Requalified::Changed { text, .. }) => text,
            other => panic!("{there}: {other:?}"),
        };
        assert_eq!(back, differs.unwrap_or(formula), "{formula} -> {there}");
    }
}

#[test]
fn the_counting_siblings_count_every_sheet_range_reference() {
    // Ruling A 6: as part 2's counting function counts them, each
    // reference qualified with a sheet range, whichever sheets it spans.
    let mut ranges = 0;
    let got = rename_qualifiers_counting(
        "Data:Other!A1+First:Last!B2+Data!C3",
        "Data",
        "Plan",
        &mut ranges,
    );
    assert_eq!(
        got,
        Ok(Requalified::Changed {
            text: "Data:Other!A1+First:Last!B2+Plan!C3".into(),
            qualifiers: 1
        })
    );
    assert_eq!(ranges, 2);
    // A removal counts each one read and each one it rewrote.
    let mut counts = RangeCounts::default();
    let got = remove_qualifiers_counting(
        "'Data:Other'!A1+Other!B2+First:Last!C3",
        "Data",
        ORDER,
        &mut counts,
    );
    assert_eq!(
        got,
        Ok(Requalified::Changed {
            text: "Other!A1+Other!B2+First:Last!C3".into(),
            qualifiers: 1
        })
    );
    assert_eq!(
        counts,
        RangeCounts {
            read: 2,
            changed: 1
        }
    );
    // A function's or a name's qualifier is not a reference's: rewritten,
    // not read as a reference.
    assert_eq!(
        remove_qualifiers_counting("Data:Other!Fn(1)", "Data", ORDER, &mut counts),
        Ok(Requalified::Changed {
            text: "Other!Fn(1)".into(),
            qualifiers: 1
        })
    );
    assert_eq!(
        counts,
        RangeCounts {
            read: 2,
            changed: 2
        }
    );
}

#[test]
fn a_location_is_read_as_one_reference_or_left() {
    for text in ["A1", "Data!A1", "'My Plan'!$B$2:C9", "Data!A:A", "#REF!A1"] {
        assert!(reads_as_one_reference(text), "{text}");
    }
    for text in [
        "",
        "Rate",
        "Data!Rate",
        "Data!A1,Data!B2",
        "Data!A1+1",
        "'Data",
        "SUM(A1)",
    ] {
        assert!(!reads_as_one_reference(text), "{text}");
    }
}
