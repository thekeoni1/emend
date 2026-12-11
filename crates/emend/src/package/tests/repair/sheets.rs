//! The reference repair of a sheet's rename and removal on generated,
//! fictional packages (`specs/0056-reference-repair-sheets.md`,
//! "Acceptance", second bullet, and the brief's points): two worksheets
//! `S1` and `S2` as `sheeted` builds them, `S1` renamed to a name that
//! needs quotes and holds an apostrophe, or removed; each written part
//! compared with the bytes the repair gives, every other part asserted
//! untouched.

use super::*;

/// The new name: it needs quotes and holds an apostrophe.
const NEW: &str = "Bob's Plan";
/// The new name as a qualifier writes it.
const QUALIFIER: &str = "'Bob''s Plan'";
const CHART_PART: &[u8] = b"xl/charts/chart1.xml";
const CACHE_PART: &[u8] = b"xl/pivotCache/pivotCacheDefinition1.xml";

fn rename(p: &mut Package<Cursor<Vec<u8>>>) {
    p.rename_sheet("S1", NEW).expect("recorded");
}

fn remove(p: &mut Package<Cursor<Vec<u8>>>) {
    p.remove_sheet("S1").expect("recorded");
}

/// `S1`'s body: a formula naming its own sheet by name.
const OWN: &str = "<sheetData><row r=\"1\"><c r=\"A1\"><f>S1!B1+A1</f></c></row></sheetData>";

/// `S2`'s body: `S1` named by a plain and an array formula, a conditional
/// format, a data validation and a hyperlink, and a sheet range.
const PLACES: &str = "<sheetData><row r=\"1\">\
     <c r=\"A1\"><f>S1!A1+1</f><v>0</v></c>\
     <c r=\"B1\"><f t=\"array\" ref=\"B1\">SUM('S1'!B2:B3)</f></c>\
     <c r=\"E1\"><f>SUM('S1:S2'!E5)</f></c>\
     </row></sheetData>\
     <conditionalFormatting sqref=\"A1\"><cfRule type=\"expression\" priority=\"1\">\
     <formula>s1!$A$1&gt;0</formula></cfRule></conditionalFormatting>\
     <dataValidations count=\"1\"><dataValidation type=\"list\" sqref=\"C1\">\
     <formula1>S1!$A$1:$A$3</formula1></dataValidation></dataValidations>\
     <hyperlinks><hyperlink ref=\"D1\" location=\"S1!A1\" display=\"x\"/></hyperlinks>";

/// Defined names: one of the workbook, one scoped to `S2` (index 1) and
/// one scoped to `S1` (index 0).
const NAMES: &str = "<definedNames>\
     <definedName name=\"a\">S1!$A$1</definedName>\
     <definedName name=\"b\" localSheetId=\"1\">'S1'!$B$1+S2!A1</definedName>\
     <definedName name=\"c\" localSheetId=\"0\">S1!$C$1</definedName>\
     </definedNames>";

/// The two sheets with every place, a chart part and a pivot cache
/// definition naming `S1`.
fn places() -> Parts {
    let parts = two(OWN, PLACES, NAMES);
    let parts = with_part(parts, "xl/charts/chart1.xml", CHART, chart_naming("S1"));
    with_part(
        parts,
        "xl/pivotCache/pivotCacheDefinition1.xml",
        PIVOT_CACHE,
        cache_naming("S1"),
    )
}

/// The report of `edit` on `parts` with the repair on.
fn sheet_report(parts: Parts, edit: impl FnOnce(&mut Package<Cursor<Vec<u8>>>)) -> RepairReport {
    let (_, mut package) = opened(parts);
    package.set_reference_repair(true);
    edit(&mut package);
    let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    package.write_to_reporting(Vec::new()).expect("written")
}

/// The output of `edit` with the repair on.
fn on(parts: Parts, edit: impl FnOnce(&mut Package<Cursor<Vec<u8>>>)) -> Vec<u8> {
    edited_output(parts, |p| {
        p.set_reference_repair(true);
        edit(p);
    })
}

// --- a rename ---

#[test]
fn a_rename_rewrites_every_place_and_sets_no_recalculation() {
    let parts = places();
    let off = edited_output(parts.clone(), rename);
    let out = on(parts.clone(), rename);
    let q = QUALIFIER;
    assert_only(&out, &off, S1, &[("S1!B1+A1", &format!("{q}!B1+A1"))]);
    assert_only(
        &out,
        &off,
        S2,
        &[
            ("S1!A1+1", &format!("{q}!A1+1")),
            ("SUM('S1'!B2:B3)", &format!("SUM({q}!B2:B3)")),
            ("s1!$A$1&gt;0", &format!("{q}!$A$1&gt;0")),
            ("S1!$A$1:$A$3", &format!("{q}!$A$1:$A$3")),
            ("location=\"S1!A1\"", &format!("location=\"{q}!A1\"")),
        ],
    );
    // The names of both scopes; no `fullCalcOnLoad`, since a rename changes
    // no value.
    assert_only(
        &out,
        &off,
        WORKBOOK,
        &[
            (">S1!$A$1<", &format!(">{q}!$A$1<")),
            ("'S1'!$B$1+S2!A1", &format!("{q}!$B$1+S2!A1")),
            ("S1!$C$1", &format!("{q}!$C$1")),
        ],
    );
    // The chart's `c:f` text and the cache's `sheet` alone, through
    // `write_to`.
    assert_eq!(
        text_of_part(&out, CHART_PART),
        chart_naming("S1").replace("S1!$B$2", &format!("{q}!$B$2"))
    );
    assert_eq!(
        text_of_part(&out, CACHE_PART),
        cache_naming("S1").replace("sheet=\"S1\"", "sheet=\"Bob's Plan\"")
    );
    assert_untouched(&out, &parts, &[S1, S2, WORKBOOK, CHART_PART, CACHE_PART]);
}

#[test]
fn a_rename_is_counted() {
    let report = sheet_report(places(), rename);
    // S1's formula, S2's four texts and the three names: one qualifier each.
    let want = RepairReport {
        formulas_changed: 8,
        qualifiers_renamed: 8,
        chart_formulas_changed: 1,
        pivot_sources_changed: 1,
        hyperlinks_changed: 1,
        sheet_range_references: 1,
        ..RepairReport::default()
    };
    assert_eq!(report, want);
}

#[test]
fn a_rename_keeps_a_shared_group_shared() {
    let body = "<sheetData>\
                <row r=\"1\"><c r=\"A1\"><f t=\"shared\" ref=\"A1:A3\" si=\"0\">S1!B1</f></c></row>\
                <row r=\"2\"><c r=\"A2\"><f t=\"shared\" si=\"0\"/></c></row>\
                <row r=\"3\"><c r=\"A3\"><f t=\"shared\" si=\"0\">S1!B3</f></c></row>\
                </sheetData>";
    let parts = two("<sheetData/>", body, "");
    let off = edited_output(parts.clone(), rename);
    let out = on(parts.clone(), rename);
    // The master's text and a member's own, the tags as written.
    assert_only(
        &out,
        &off,
        S2,
        &[
            (">S1!B1<", &format!(">{QUALIFIER}!B1<")),
            (">S1!B3<", &format!(">{QUALIFIER}!B3<")),
        ],
    );
    assert_untouched(&out, &parts, &[S2, WORKBOOK]);
    assert_eq!(sheet_report(parts, rename).groups_unshared, 0);
}

#[test]
fn a_rename_writes_a_bare_name_bare_and_passes_an_untouched_part_through() {
    let parts = two("<sheetData/>", PLACES, "");
    let out = on(parts.clone(), |p| {
        p.rename_sheet("S1", "Plan").expect("recorded")
    });
    let off = edited_output(parts.clone(), |p| {
        p.rename_sheet("S1", "Plan").expect("recorded")
    });
    assert_only(
        &out,
        &off,
        S2,
        &[
            ("S1!A1+1", "Plan!A1+1"),
            ("SUM('S1'!B2:B3)", "SUM(Plan!B2:B3)"),
            ("s1!$A$1&gt;0", "Plan!$A$1&gt;0"),
            ("S1!$A$1:$A$3", "Plan!$A$1:$A$3"),
            ("location=\"S1!A1\"", "location=\"Plan!A1\""),
        ],
    );
    // S1 names nothing: its entry is the input's.
    assert_untouched(&out, &parts, &[S2, WORKBOOK]);
}

#[test]
fn a_rename_to_the_same_name_or_with_nothing_naming_the_sheet_changes_nothing_else() {
    let parts = places();
    let same = |p: &mut Package<Cursor<Vec<u8>>>| p.rename_sheet("S1", "S1").expect("recorded");
    assert_eq!(on(parts.clone(), same), edited_output(parts, same));
    let parts = two("<sheetData/>", "<sheetData/>", "");
    assert_eq!(on(parts.clone(), rename), edited_output(parts, rename));
}

#[test]
fn a_location_or_series_the_lexer_does_not_read_is_left_and_counted() {
    let links = "<sheetData/><hyperlinks>\
                 <hyperlink ref=\"A1\" location=\"'open\"/>\
                 <hyperlink ref=\"A2\" location=\"Rate\"/>\
                 <hyperlink ref=\"A3\" location=\"S1!A1,S1!B2\"/>\
                 </hyperlinks>";
    let chart = chart_naming("S1").replace("<c:f>S1!$B$2:$B$9</c:f>", "<c:f>'open</c:f>");
    let parts = with_part(
        two("<sheetData/>", links, ""),
        "xl/charts/chart1.xml",
        CHART,
        chart,
    );
    let out = on(parts.clone(), rename);
    assert_untouched(&out, &parts, &[WORKBOOK]);
    let report = sheet_report(parts, rename);
    // The unreadable one and the list naming the sheet; the name does not.
    assert_eq!(report.hyperlinks_left, 2);
    assert_eq!(report.hyperlinks_changed, 0);
    assert_eq!(report.chart_formulas_changed, 0);
}

#[test]
fn an_unreadable_formula_refuses_a_rename_or_a_removal() {
    let cell = "<sheetData><row r=\"1\"><c r=\"A1\"><f>\"open</f></c></row></sheetData>";
    let names = "<definedNames><definedName name=\"a\">\"open</definedName></definedNames>";
    let rule = "<sheetData/><conditionalFormatting sqref=\"A1\"><cfRule type=\"expression\" priority=\"1\">\
                <formula>\"open</formula></cfRule></conditionalFormatting>";
    for edit in [rename as fn(&mut Package<Cursor<Vec<u8>>>), remove] {
        let cases = [
            (
                two("<sheetData/>", cell, ""),
                "a cell formula could not be read for reference repair",
            ),
            (
                two("<sheetData/>", rule, ""),
                "a rule formula could not be read for reference repair",
            ),
            (
                two("<sheetData/>", "<sheetData/>", names),
                "a defined name could not be read for reference repair",
            ),
        ];
        for (parts, message) in cases {
            assert_package(refused_on_repair(parts, Box::new(edit)), message);
        }
    }
}

// --- a removal ---

#[test]
fn a_removal_writes_excels_forms_and_sets_the_recalculation() {
    // `specs/0058` ruling H 3: a span naming the removed sheet becomes
    // `#REF!` whole; the sheet range `S1:S2` loses its removed end and names
    // `S2` alone, quoted since `S2` reads as a cell.
    let parts = places();
    let off = edited_output(parts.clone(), remove);
    let out = on(parts.clone(), remove);
    // The hyperlink is left as written.
    assert_only(
        &out,
        &off,
        S2,
        &[
            ("S1!A1+1", "#REF!+1"),
            ("SUM('S1'!B2:B3)", "SUM(#REF!)"),
            ("SUM('S1:S2'!E5)", "SUM('S2'!E5)"),
            ("s1!$A$1&gt;0", "#REF!&gt;0"),
            ("S1!$A$1:$A$3", "#REF!"),
        ],
    );
    // The names of what remains, `b`'s scope remapped to 0 as the removal
    // writes it, `c` dropped with its sheet; the formula-change rule's
    // `fullCalcOnLoad`.
    let book = text_of_part(&off, WORKBOOK);
    assert!(book.contains("<definedName name=\"b\" localSheetId=\"0\">"));
    assert!(!book.contains("name=\"c\""));
    assert_only(
        &out,
        &off,
        WORKBOOK,
        &[
            (">S1!$A$1<", ">#REF!<"),
            ("'S1'!$B$1+S2!A1", "#REF!+S2!A1"),
            ("</workbook>", "<calcPr fullCalcOnLoad=\"1\"/></workbook>"),
        ],
    );
    // The chart's series formula as Excel writes it; the cache as written.
    assert_eq!(
        text_of_part(&out, CHART_PART),
        chart_naming("S1").replace("S1!$B$2:$B$9", "#REF!")
    );
    assert_eq!(text_of_part(&out, CACHE_PART), cache_naming("S1"));
    // Every other entry as the switch-off write gives it.
    let entries = names(&parse_independently(&off));
    assert_eq!(names(&parse_independently(&out)), entries);
    for name in entries {
        if name != S2 && name != WORKBOOK && name != CHART_PART {
            assert_eq!(stored_data(&out, &name), stored_data(&off, &name));
        }
    }
}

#[test]
fn a_removal_is_counted() {
    let report = sheet_report(places(), remove);
    // S2's five texts and the names a and b, the sheet range among them;
    // the chart's series formula rewritten; the hyperlink left.
    let want = RepairReport {
        formulas_changed: 7,
        qualifiers_removed: 7,
        chart_formulas_changed: 1,
        hyperlinks_left: 1,
        sheet_range_references: 1,
        sheet_ranges_changed: 1,
        ..RepairReport::default()
    };
    assert_eq!(report, want);
}

/// A chart part with a cache under each series: one series naming `S1`, one
/// a sheet range ending at it, one naming `S2`.
fn chart_with_caches() -> String {
    let ser = |f: &str| {
        format!(
            "<c:ser><c:val><c:numRef><c:f>{f}</c:f><c:numCache><c:ptCount val=\"1\"/>\
             <c:pt idx=\"0\"><c:v>10</c:v></c:pt></c:numCache></c:numRef></c:val></c:ser>"
        )
    };
    format!(
        "{DECLARATION}\n<c:chartSpace xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\">\
         <c:chart><c:plotArea><c:barChart>{}{}{}</c:barChart></c:plotArea></c:chart></c:chartSpace>",
        ser("S1!$B$2:$B$9"),
        ser("'S0:S1'!$B$2"),
        ser("S2!$B$2:$B$9")
    )
}

#[test]
fn a_removal_rewrites_a_charts_series_formulas_and_leaves_its_caches() {
    // Three worksheets S0, S1, S2 would be needed for `S0:S1` to move; with
    // two, `S0` is no worksheet and the range is left (ruling I 2).
    let parts = with_part(
        two("<sheetData/>", "<sheetData/>", ""),
        "xl/charts/chart1.xml",
        CHART,
        chart_with_caches(),
    );
    let out = on(parts.clone(), remove);
    assert_eq!(
        text_of_part(&out, CHART_PART),
        chart_with_caches().replace("S1!$B$2:$B$9", "#REF!")
    );
    // A chart rewrite alone sets no recalculation (ruling I 6).
    assert!(!text_of_part(&out, WORKBOOK).contains("fullCalcOnLoad"));
    let report = sheet_report(parts, remove);
    assert_eq!(report.chart_formulas_changed, 1);
    assert_eq!(report.chart_parts, 0);
    assert_eq!(report.formulas_changed, 0);
}

#[test]
fn a_removal_counts_a_chart_whose_series_formula_cannot_be_read() {
    let chart = chart_naming("S1").replace("S1!$B$2:$B$9", "'S1!$B$2");
    let parts = with_part(
        two("<sheetData/>", "<sheetData/>", ""),
        "xl/charts/chart1.xml",
        CHART,
        chart.clone(),
    );
    let out = on(parts.clone(), remove);
    assert_eq!(text_of_part(&out, CHART_PART), chart);
    let report = sheet_report(parts, remove);
    assert_eq!((report.chart_parts, report.chart_formulas_changed), (1, 0));
}

#[test]
fn a_removal_changing_no_formula_sets_no_recalculation() {
    let parts = two("<sheetData/>", "<sheetData/>", "");
    assert_eq!(on(parts.clone(), remove), edited_output(parts, remove));
}

// --- the one-edit rule ---

/// One of the three edits on the sheet `S<n>` of `sheeted(3)`.
type OnSheet = fn(&mut Package<Cursor<Vec<u8>>>, usize) -> Result<(), Error>;

const EDITS: [(&str, OnSheet); 3] = [
    ("rename", |p, n| {
        p.rename_sheet(&format!("S{n}"), &format!("T{n}"))
    }),
    ("removal", |p, n| p.remove_sheet(&format!("S{n}"))),
    ("shift", |p, n| {
        p.insert_rows(format!("xl/worksheets/sheet{n}.xml").as_bytes(), 2, 1)
    }),
];

#[test]
fn each_pair_of_the_three_edits_is_refused_at_the_record() {
    for (first_name, first) in EDITS {
        for (second_name, second) in EDITS {
            let (_, mut package) = opened(sheeted(3, "", ""));
            package.set_reference_repair(true);
            first(&mut package, 2).expect("the first recorded");
            let error =
                second(&mut package, 3).expect_err(&format!("{first_name} then {second_name}"));
            assert_package(error, ALONE);
        }
    }
    // After another edit too.
    for (name, edit) in EDITS {
        let (_, mut package) = opened(sheeted(3, "", ""));
        package.set_reference_repair(true);
        package.set_cell(S1, CellRef { row: 1, col: 1 }, Value::Number(1.0));
        assert_package(edit(&mut package, 2).expect_err(name), ALONE);
    }
}

#[test]
fn each_pair_recorded_before_the_switch_is_refused_at_the_write() {
    for (first_name, first) in EDITS {
        for (second_name, second) in EDITS {
            let (_, mut package) = opened(sheeted(3, "", ""));
            first(&mut package, 2).expect("the first recorded");
            second(&mut package, 3).expect("the second recorded");
            package.set_reference_repair(true);
            let error = refusal(package)
                .unwrap_or_else(|_| panic!("{first_name} then {second_name}: not refused"));
            assert_package(error, ALONE);
        }
    }
}

/// A rename or removal of `S2`.
type SheetCall = fn(&mut Package<Cursor<Vec<u8>>>) -> Result<(), Error>;

const RENAME: SheetCall = |p| p.rename_sheet("S2", "Other");
const REMOVE: SheetCall = |p| p.remove_sheet("S2");

#[test]
fn a_rename_or_removal_then_another_edit_is_refused_at_the_write() {
    for edit in [RENAME, REMOVE] {
        // An edit by a call that returns nothing.
        let (_, mut package) = opened(two("<sheetData/>", "<sheetData/>", ""));
        package.set_reference_repair(true);
        edit(&mut package).expect("recorded");
        package.set_cell(S1, CellRef { row: 1, col: 1 }, Value::Number(1.0));
        assert_package(refusal(package).expect("refused"), ALONE);
        // A move, which is no repair edit.
        let (_, mut package) = opened(sheeted(3, "", ""));
        package.set_reference_repair(true);
        edit(&mut package).expect("recorded");
        package.move_sheet("S1", 1).expect("recorded");
        assert_package(refusal(package).expect("refused"), ALONE);
        // A recalculation asked for.
        let (_, mut package) = opened(two("<sheetData/>", "<sheetData/>", ""));
        package.set_reference_repair(true);
        edit(&mut package).expect("recorded");
        package.recalculate_on_open();
        assert_package(refusal(package).expect("refused"), ALONE);
    }
}

#[test]
fn a_rename_recorded_alone_before_the_switch_is_repaired() {
    let parts = two("<sheetData/>", PLACES, "");
    let before = edited_output(parts.clone(), |p| {
        rename(p);
        p.set_reference_repair(true);
    });
    assert_eq!(before, on(parts, rename));
}

// --- the switch and a move ---

#[test]
fn the_switch_off_gives_todays_bytes_for_a_rename_and_a_removal() {
    for edit in [rename as fn(&mut Package<Cursor<Vec<u8>>>), remove] {
        let parts = places();
        let off = edited_output(parts.clone(), edit);
        let toggled = edited_output(parts.clone(), |p| {
            p.set_reference_repair(true);
            p.set_reference_repair(false);
            edit(p);
        });
        assert_eq!(toggled, off);
    }
    // A rename with the switch off touches the workbook part alone.
    let parts = places();
    let off = edited_output(parts.clone(), rename);
    assert_untouched(&off, &parts, &[WORKBOOK]);
}

#[test]
fn a_move_with_the_switch_on_changes_no_formula() {
    let parts = places();
    let edit = |p: &mut Package<Cursor<Vec<u8>>>| p.move_sheet("S1", 1).expect("recorded");
    let out = on(parts.clone(), edit);
    assert_eq!(out, edited_output(parts.clone(), edit));
    assert_untouched(&out, &parts, &[WORKBOOK]);
}
