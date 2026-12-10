//! The reference repair of the write on generated, fictional packages
//! (`specs/0055-reference-repair-rows-columns.md`, "Acceptance", second
//! bullet, with planning's rulings B, C and D): two worksheets `S1` and
//! `S2`, one insertion or deletion in `S1`, each written part compared with
//! the bytes the repair gives, every other part asserted untouched.

use super::*;

const S1: &[u8] = b"xl/worksheets/sheet1.xml";
const S2: &[u8] = b"xl/worksheets/sheet2.xml";
const ALONE: &str =
    "reference repair takes one insertion, deletion, rename or removal and no other edit per write";

type Edit = Box<dyn FnOnce(&mut Package<Cursor<Vec<u8>>>)>;

/// Two worksheets holding `one` and `two`, the workbook's children after
/// `</sheets>` being `after`.
fn two(one: &str, two: &str, after: &str) -> Parts {
    let mut parts = sheeted(2, "", after);
    set(&mut parts, S1, worksheet(one));
    set(&mut parts, S2, worksheet(two));
    parts
}

fn rows_in(at: u32, count: u32) -> Edit {
    Box::new(move |p| p.insert_rows(S1, at, count).expect("recorded"))
}

fn rows_out(at: u32, count: u32) -> Edit {
    Box::new(move |p| p.delete_rows(S1, at, count).expect("recorded"))
}

fn cols_in(at: u32, count: u32) -> Edit {
    Box::new(move |p| p.insert_columns(S1, at, count).expect("recorded"))
}

/// The output of `edit` on `parts` with the repair on.
fn repaired(parts: Parts, edit: Edit) -> Vec<u8> {
    edited_output(parts, |p| {
        p.set_reference_repair(true);
        edit(p);
    })
}

/// The output of `edit` on `parts` with the repair off, the switch never
/// touched.
fn plain(parts: Parts, edit: Edit) -> Vec<u8> {
    edited_output(parts, edit)
}

fn text_of_part(output: &[u8], name: &[u8]) -> String {
    String::from_utf8(stored_data(output, name)).expect("UTF-8")
}

/// The workbook part `sheeted` builds with `after` after `</sheets>`.
fn book(after: &str) -> String {
    part_text(&sheeted(2, "", after), WORKBOOK)
}

/// A workbook part as the formula-change rule leaves `book(after)`.
fn flagged(after: &str) -> String {
    book(after).replace("</workbook>", "<calcPr fullCalcOnLoad=\"1\"/></workbook>")
}

/// A shifted sheet's part through the repair; `before` and `after` the
/// switch-off output's and the repaired output's texts to swap.
#[track_caller]
fn assert_only(output: &[u8], off: &[u8], name: &[u8], swaps: &[(&str, &str)]) {
    let mut want = text_of_part(off, name);
    for (from, to) in swaps {
        assert_eq!(
            want.matches(from).count(),
            1,
            "{from} once in the switch-off output"
        );
        want = want.replace(from, to);
    }
    assert_eq!(text_of_part(output, name), want);
}

// --- the switch ---

#[test]
fn the_switch_off_gives_todays_bytes() {
    // Every shape below, written with the switch never touched and with it
    // turned on and back off, gives the same archive.
    let bodies = [
        "<sheetData><row r=\"1\"><c r=\"A1\"><f>SUM(A3:A5)</f><v>0</v></c></row></sheetData>",
        "<sheetData><row r=\"1\"><c r=\"A1\"><f t=\"shared\" ref=\"A1:A2\" si=\"0\">B3</f></c></row>\
         <row r=\"2\"><c r=\"A2\"><f t=\"shared\" si=\"0\"/></c></row></sheetData>",
        "<sheetData/><conditionalFormatting sqref=\"A5:A9\"><cfRule type=\"expression\" priority=\"1\">\
         <formula>A5&gt;0</formula></cfRule></conditionalFormatting>",
    ];
    for body in bodies {
        let parts = two(
            body,
            "<sheetData><row r=\"1\"><c r=\"A1\"><f>S1!A5</f></c></row></sheetData>",
            "",
        );
        for edit in [rows_in as fn(u32, u32) -> Edit, rows_out, cols_in] {
            let off = plain(parts.clone(), edit(2, 1));
            let toggled = edited_output(parts.clone(), |p| {
                p.set_reference_repair(true);
                p.set_reference_repair(false);
                edit(2, 1)(p);
            });
            assert_eq!(toggled, off, "the switch turned back off changes nothing");
            assert_untouched(&off, &parts, &[S1, WORKBOOK]);
        }
    }
}

// --- cell formulas ---

#[test]
fn a_cell_formula_in_the_shifted_sheet_is_repaired() {
    let one =
        "<sheetData><row r=\"1\"><c r=\"A1\"><f>SUM(A3:A5)+$B$9</f><v>0</v></c></row></sheetData>";
    let parts = two(one, "<sheetData/>", "");
    let off = plain(parts.clone(), rows_in(2, 1));
    let out = repaired(parts.clone(), rows_in(2, 1));
    assert_only(&out, &off, S1, &[("SUM(A3:A5)+$B$9", "SUM(A4:A6)+$B$10")]);
    assert_eq!(text_of_part(&out, WORKBOOK), flagged(""), "fullCalcOnLoad");
    assert_untouched(&out, &parts, &[S1, WORKBOOK]);
}

#[test]
fn an_array_formula_and_a_data_table_are_repaired() {
    let one = "<sheetData><row r=\"1\">\
               <c r=\"A1\"><f t=\"array\" ref=\"A1\">SUM(C4:C6*D4:D6)</f></c>\
               <c r=\"B1\"><f t=\"dataTable\" ref=\"B1\" dt2D=\"1\" r1=\"E5\" r2=\"F1\"/></c>\
               </row></sheetData>";
    let parts = two(one, "<sheetData/>", "");
    let off = plain(parts.clone(), rows_in(3, 2));
    let out = repaired(parts.clone(), rows_in(3, 2));
    assert_only(
        &out,
        &off,
        S1,
        &[
            ("SUM(C4:C6*D4:D6)", "SUM(C6:C8*D6:D8)"),
            ("r1=\"E5\"", "r1=\"E7\""),
        ],
    );
}

#[test]
fn a_data_table_input_cell_the_shift_removes_is_refused() {
    let one = "<sheetData><row r=\"1\"><c r=\"B1\"><f t=\"dataTable\" ref=\"B1\" r1=\"E5\"/></c></row></sheetData>";
    let error = refused_on_repair(two(one, "<sheetData/>", ""), rows_out(5, 1));
    assert_package(
        error,
        "an insertion or deletion removes a data table's input cell",
    );
}

#[test]
fn a_deleted_reference_is_written_as_ref() {
    let one = "<sheetData><row r=\"1\"><c r=\"A1\"><f>A5+A7</f></c></row></sheetData>";
    let parts = two(one, "<sheetData/>", "");
    let off = plain(parts.clone(), rows_out(5, 1));
    let out = repaired(parts, rows_out(5, 1));
    assert_only(&out, &off, S1, &[("A5+A7", "#REF!+A6")]);
}

#[test]
fn a_cross_sheet_reference_is_repaired_and_an_untouched_sheet_passed_through() {
    let two_body =
        "<sheetData><row r=\"1\"><c r=\"A1\"><f>S1!A5+A5</f><v>1</v></c></row></sheetData>";
    let mut parts = sheeted(3, "", "");
    set(&mut parts, S2, worksheet(two_body));
    set(
        &mut parts,
        b"xl/worksheets/sheet3.xml",
        worksheet("<sheetData><row r=\"1\"><c r=\"A1\"><f>S2!A5</f></c></row></sheetData>"),
    );
    let out = edited_output(parts.clone(), |p| {
        p.set_reference_repair(true);
        p.insert_rows(S1, 2, 1).expect("recorded");
    });
    assert_eq!(
        text_of_part(&out, S2),
        worksheet(
            "<sheetData><row r=\"1\"><c r=\"A1\"><f>S1!A6+A5</f><v>1</v></c></row></sheetData>"
        )
    );
    // The third sheet names no moved cell: byte for byte.
    assert_untouched(&out, &parts, &[S1, S2, WORKBOOK]);
}

// --- shared groups ---

#[test]
fn a_shared_group_whose_members_agree_stays_shared() {
    let one = "<sheetData><row r=\"1\">\
               <c r=\"A1\"><f t=\"shared\" ref=\"A1:C1\" si=\"0\">A5</f></c>\
               <c r=\"B1\"><f t=\"shared\" si=\"0\"/></c><c r=\"C1\"><f t=\"shared\" si=\"0\"/></c>\
               </row></sheetData>";
    let parts = two(one, "<sheetData/>", "");
    let off = plain(parts.clone(), rows_in(3, 1));
    let out = repaired(parts, rows_in(3, 1));
    assert_only(&out, &off, S1, &[(">A5</f>", ">A6</f>")]);
}

#[test]
fn a_shared_group_whose_members_would_disagree_is_unshared() {
    // Members below the master reach across the insertion point.
    let one = "<sheetData>\
               <row r=\"1\"><c r=\"A1\"><f t=\"shared\" ref=\"A1:A3\" si=\"0\">B3</f></c></row>\
               <row r=\"2\"><c r=\"A2\"><f t=\"shared\" si=\"0\"/></c></row>\
               <row r=\"3\"><c r=\"A3\"><f t=\"shared\" si=\"0\"/></c></row>\
               </sheetData>";
    let parts = two(one, "<sheetData/>", "");
    let out = edited_output(parts, |p| {
        p.set_reference_repair(true);
        p.insert_rows(S1, 4, 1).expect("recorded");
    });
    let written = text_of_part(&out, S1);
    assert_eq!(
        written,
        worksheet(
            "<sheetData>\
             <row r=\"1\"><c r=\"A1\"><f>B3</f></c></row>\
             <row r=\"2\"><c r=\"A2\"><f>B5</f></c></row>\
             <row r=\"3\"><c r=\"A3\"><f>B6</f></c></row>\
             </sheetData>"
        )
    );
}

// --- rule formulas ---

#[test]
fn a_conditional_format_losing_its_first_cell_is_re_anchored() {
    let one = "<sheetData/><conditionalFormatting sqref=\"A5:A10\">\
               <cfRule type=\"expression\" priority=\"1\"><formula>A5&gt;B$1</formula></cfRule>\
               </conditionalFormatting>";
    let parts = two(one, "<sheetData/>", "");
    let off = plain(parts.clone(), rows_out(5, 1));
    let out = repaired(parts, rows_out(5, 1));
    // The new first cell A5 was A6, whose formula read A6>B$1.
    assert_only(&out, &off, S1, &[("A5&gt;B$1", "A5&gt;B$1")]);
    let off = plain(two(one, "<sheetData/>", ""), rows_out(3, 1));
    let out = repaired(two(one, "<sheetData/>", ""), rows_out(3, 1));
    // Moved whole: the rule is repaired alone.
    assert_only(&out, &off, S1, &[("A5&gt;B$1", "A4&gt;B$1")]);
}

#[test]
fn a_data_validation_formula_is_repaired() {
    let one = "<sheetData/><dataValidations count=\"1\">\
               <dataValidation type=\"list\" sqref=\"A1\"><formula1>$C$3:$C$5</formula1></dataValidation>\
               </dataValidations>";
    let parts = two(one, "<sheetData/>", "");
    let off = plain(parts.clone(), rows_in(2, 1));
    let out = repaired(parts, rows_in(2, 1));
    assert_only(&out, &off, S1, &[("$C$3:$C$5", "$C$4:$C$6")]);
}

#[test]
fn a_rule_in_another_sheet_naming_the_shifted_sheet_is_repaired() {
    let two_body = "<sheetData/><dataValidations count=\"1\">\
               <dataValidation type=\"list\" sqref=\"A1\"><formula1>S1!$C$3:$C$5</formula1></dataValidation>\
               </dataValidations>";
    let parts = two("<sheetData/>", two_body, "");
    let out = repaired(parts.clone(), rows_in(2, 1));
    assert_eq!(
        text_of_part(&out, S2),
        part_text(&parts, S2).replace("S1!$C$3:$C$5", "S1!$C$4:$C$6")
    );
}

// --- defined names ---

#[test]
fn a_defined_name_is_repaired() {
    let names = "<definedNames><definedName name=\"a\">S1!$A$3:$A$5</definedName>\
                 <definedName name=\"b\" localSheetId=\"1\">S2!$A$3</definedName></definedNames>";
    let parts = two("<sheetData/>", "<sheetData/>", names);
    let out = repaired(parts.clone(), rows_in(2, 1));
    assert_eq!(
        text_of_part(&out, WORKBOOK),
        flagged(&names.replace("S1!$A$3:$A$5", "S1!$A$4:$A$6"))
    );
    assert_untouched(&out, &parts, &[S1, WORKBOOK]);
}

// --- the column axis (ruling B 5) ---

#[test]
fn qualifiers_under_a_column_insertion() {
    let one =
        "<sheetData><row r=\"1\"><c r=\"A1\"><f>S1!B1+'S1'!C1+S2!B1+B1</f></c></row></sheetData>";
    let two_body =
        "<sheetData><row r=\"1\"><c r=\"A1\"><f>S1!B1+B1+'s1'!D1</f></c></row></sheetData>";
    let parts = two(one, two_body, "");
    let off = plain(parts.clone(), cols_in(2, 1));
    let out = repaired(parts, cols_in(2, 1));
    assert_only(
        &out,
        &off,
        S1,
        &[("S1!B1+'S1'!C1+S2!B1+B1", "S1!C1+'S1'!D1+S2!B1+C1")],
    );
    assert_eq!(
        text_of_part(&out, S2),
        worksheet(
            "<sheetData><row r=\"1\"><c r=\"A1\"><f>S1!C1+B1+'s1'!E1</f></c></row></sheetData>"
        )
    );
}

#[test]
fn an_area_with_mixed_dollars_under_a_column_insertion() {
    let one = "<sheetData><row r=\"1\"><c r=\"A1\"><f>SUM($B1:C$2)+SUM(B$1:$D2)</f></c></row></sheetData>";
    let parts = two(one, "<sheetData/>", "");
    let off = plain(parts.clone(), cols_in(3, 2));
    let out = repaired(parts, cols_in(3, 2));
    assert_only(
        &out,
        &off,
        S1,
        &[("SUM($B1:C$2)+SUM(B$1:$D2)", "SUM($B1:E$2)+SUM(B$1:$F2)")],
    );
}

// --- refusals ---

/// The refusal a write with the repair on gives after `edit`.
#[track_caller]
fn refused_on_repair(parts: Parts, edit: Edit) -> Error {
    let (_, mut package) = opened(parts);
    package.set_reference_repair(true);
    edit(&mut package);
    match refusal(package) {
        Ok(error) => error,
        Err(_) => panic!("the write was not refused"),
    }
}

#[test]
fn an_unreadable_formula_is_refused_by_where_it_stands() {
    let cell = "<sheetData><row r=\"1\"><c r=\"A1\"><f>\"open</f></c></row></sheetData>";
    assert_package(
        refused_on_repair(two(cell, "<sheetData/>", ""), rows_in(2, 1)),
        "a cell formula could not be read for reference repair",
    );
    // In another sheet too.
    assert_package(
        refused_on_repair(two("<sheetData/>", cell, ""), rows_in(2, 1)),
        "a cell formula could not be read for reference repair",
    );
    let rule = "<sheetData/><conditionalFormatting sqref=\"A1\"><cfRule type=\"expression\" priority=\"1\">\
                <formula>\"open</formula></cfRule></conditionalFormatting>";
    assert_package(
        refused_on_repair(two(rule, "<sheetData/>", ""), rows_in(2, 1)),
        "a rule formula could not be read for reference repair",
    );
    let names = "<definedNames><definedName name=\"a\">\"open</definedName></definedNames>";
    assert_package(
        refused_on_repair(two("<sheetData/>", "<sheetData/>", names), rows_in(2, 1)),
        "a defined name could not be read for reference repair",
    );
    // With the switch off the same packages write.
    let off = plain(two(cell, "<sheetData/>", names), rows_in(2, 1));
    assert!(!off.is_empty());
}

#[test]
fn a_second_shift_or_another_edit_is_refused_at_the_record() {
    let (_, mut package) = opened(two("<sheetData/>", "<sheetData/>", ""));
    package.set_reference_repair(true);
    package.insert_rows(S1, 2, 1).expect("recorded");
    assert_package(package.insert_rows(S1, 5, 1).expect_err("refused"), ALONE);
    assert_package(
        package.delete_columns(S2, 1, 1).expect_err("refused"),
        ALONE,
    );

    let (_, mut package) = opened(two("<sheetData/>", "<sheetData/>", ""));
    package.set_reference_repair(true);
    package.set_cell(S2, CellRef { row: 1, col: 1 }, Value::Number(1.0));
    assert_package(package.insert_rows(S1, 2, 1).expect_err("refused"), ALONE);
}

#[test]
fn edits_before_the_switch_or_through_a_call_that_returns_nothing_are_refused_at_the_write() {
    // Two shifts, then the switch.
    let (_, mut package) = opened(two("<sheetData/>", "<sheetData/>", ""));
    package.insert_rows(S1, 2, 1).expect("recorded");
    package.insert_rows(S1, 5, 1).expect("recorded");
    package.set_reference_repair(true);
    assert_package(refusal(package).expect("refused"), ALONE);
    // A shift, then an edit by a call that returns nothing.
    let (_, mut package) = opened(two("<sheetData/>", "<sheetData/>", ""));
    package.set_reference_repair(true);
    package.insert_rows(S1, 2, 1).expect("recorded");
    package.set_cell(S2, CellRef { row: 1, col: 1 }, Value::Number(1.0));
    assert_package(refusal(package).expect("refused"), ALONE);
    // A shift, then a fallible recorder that is not a shift.
    let (_, mut package) = opened(two("<sheetData/>", "<sheetData/>", ""));
    package.set_reference_repair(true);
    package.insert_rows(S1, 2, 1).expect("recorded");
    package.set_row_height(S2, 1, Some(20.0)).expect("recorded");
    assert_package(refusal(package).expect("refused"), ALONE);
}

#[test]
fn the_switch_on_without_a_shift_writes_other_edits_as_before() {
    let parts = two("<sheetData/>", "<sheetData/>", "");
    let edit = |p: &mut Package<Cursor<Vec<u8>>>| {
        p.set_cell(S2, CellRef { row: 1, col: 1 }, Value::Number(1.0));
    };
    let off = edited_output(parts.clone(), edit);
    let on = edited_output(parts, |p| {
        p.set_reference_repair(true);
        edit(p);
    });
    assert_eq!(on, off);
}

// --- the report ---

#[test]
fn the_report_counts_what_changed_and_what_was_left() {
    let one = "<sheetData>\
               <row r=\"1\"><c r=\"A1\"><f t=\"shared\" ref=\"A1:A3\" si=\"0\">B3</f></c></row>\
               <row r=\"2\"><c r=\"A2\"><f t=\"shared\" si=\"0\"/></c></row>\
               <row r=\"3\"><c r=\"A3\"><f t=\"shared\" si=\"0\"/></c></row>\
               <row r=\"9\"><c r=\"A9\"><f>A5+A6+'S1:S2'!A5</f></c></row>\
               </sheetData>\
               <extLst><ext uri=\"{78C0D931-6437-407d-A8EE-F0AAD7539E65}\" \
               xmlns:x14=\"http://schemas.microsoft.com/office/spreadsheetml/2009/9/main\">\
               <x14:conditionalFormattings><x14:conditionalFormatting/></x14:conditionalFormattings>\
               </ext></extLst>";
    let names = "<definedNames><definedName name=\"a\">S1!$A$5</definedName></definedNames>";
    let (_, mut package) = opened(two(one, "<sheetData/>", names));
    package.set_reference_repair(true);
    package.delete_rows(S1, 5, 1).expect("recorded");
    let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let report = package.write_to_reporting(Vec::new()).expect("written");
    // A3 (B5 removed), A9 (A5 removed, A6 moved, the sheet range left) and
    // the name (removed); the group unshared since A3 no longer agrees.
    let want = RepairReport {
        formulas_changed: 3,
        references_changed: 1,
        references_removed: 3,
        groups_unshared: 1,
        extlst_rules: 1,
        sheet_range_references: 1,
        ..RepairReport::default()
    };
    assert_eq!(report, want);
}

// --- ruling G 2 ---

/// `parts` with `name` added and its content type overridden as `kind`.
fn with_part(mut parts: Parts, name: &str, kind: &str, bytes: String) -> Parts {
    let types = part_text(&parts, b"[Content_Types].xml").replace(
        "</Types>",
        &format!("<Override PartName=\"/{name}\" ContentType=\"{kind}\"/></Types>"),
    );
    set(&mut parts, b"[Content_Types].xml", types);
    parts.push((name.as_bytes().to_vec(), bytes.into_bytes()));
    parts
}

const CHART: &str = "application/vnd.openxmlformats-officedocument.drawingml.chart+xml";
const PIVOT_CACHE: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheDefinition+xml";

fn chart_naming(sheet: &str) -> String {
    format!(
        "{DECLARATION}\n<c:chartSpace xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\">\
         <c:chart><c:plotArea><c:barChart><c:ser><c:val><c:numRef><c:f>{sheet}!$B$2:$B$9</c:f>\
         </c:numRef></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"
    )
}

fn cache_naming(sheet: &str) -> String {
    format!(
        "{DECLARATION}\n<pivotCacheDefinition xmlns=\"{MAIN_NS}\"><cacheSource type=\"worksheet\">\
         <worksheetSource ref=\"A1:B9\" sheet=\"{sheet}\"/></cacheSource></pivotCacheDefinition>"
    )
}

/// The report of a write with the repair on and one row inserted in `S1`.
fn report_of(parts: Parts) -> RepairReport {
    let (_, mut package) = opened(parts);
    package.set_reference_repair(true);
    package.insert_rows(S1, 2, 1).expect("recorded");
    let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    package.write_to_reporting(Vec::new()).expect("written")
}

#[test]
fn chart_parts_and_pivot_caches_naming_the_shifted_sheet_are_counted() {
    let base = || two("<sheetData/>", "<sheetData/>", "");
    let named = with_part(
        with_part(base(), "xl/charts/chart1.xml", CHART, chart_naming("S1")),
        "xl/pivotCache/pivotCacheDefinition1.xml",
        PIVOT_CACHE,
        cache_naming("S1"),
    );
    let report = report_of(named);
    assert_eq!((report.chart_parts, report.pivot_caches), (1, 1));
    let other = with_part(
        with_part(base(), "xl/charts/chart1.xml", CHART, chart_naming("S2")),
        "xl/pivotCache/pivotCacheDefinition1.xml",
        PIVOT_CACHE,
        cache_naming("S2"),
    );
    let report = report_of(other);
    assert_eq!((report.chart_parts, report.pivot_caches), (0, 0));
    // write_to reads neither: the parts pass through.
    let parts = with_part(base(), "xl/charts/chart1.xml", CHART, chart_naming("S1"));
    let out = repaired(parts.clone(), rows_in(2, 1));
    assert_untouched(&out, &parts, &[S1, WORKBOOK]);
}

#[test]
fn a_group_the_shift_unshares_is_repaired_and_counted() {
    // The deletion of row 2 cuts the group A1:A3: the shift unshares it.
    let one = "<sheetData>\
               <row r=\"1\"><c r=\"A1\"><f t=\"shared\" ref=\"A1:A3\" si=\"0\">B5</f></c></row>\
               <row r=\"2\"><c r=\"A2\"><f t=\"shared\" si=\"0\"/></c></row>\
               <row r=\"3\"><c r=\"A3\"><f t=\"shared\" si=\"0\"/></c></row>\
               </sheetData>";
    let (_, mut package) = opened(two(one, "<sheetData/>", ""));
    package.set_reference_repair(true);
    package.delete_rows(S1, 2, 1).expect("recorded");
    let mut out = Vec::new();
    let report = {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        package.write_to_reporting(&mut out).expect("written")
    };
    assert_eq!(
        text_of_part(&out, S1),
        worksheet(
            "<sheetData>\
             <row r=\"1\"><c r=\"A1\"><f>B4</f></c></row>\
             <row r=\"2\"><c r=\"A2\"><f>B6</f></c></row>\
             </sheetData>"
        )
    );
    assert_eq!(report.groups_unshared, 1);
}

#[test]
fn a_group_whose_master_row_is_deleted_is_counted_unshared() {
    // Ruling G 1: the master's row goes, its members stay, unshared.
    let one = "<sheetData>\
               <row r=\"2\"><c r=\"A2\"><f t=\"shared\" ref=\"A2:A4\" si=\"0\">B5</f></c></row>\
               <row r=\"3\"><c r=\"A3\"><f t=\"shared\" si=\"0\"/></c></row>\
               <row r=\"4\"><c r=\"A4\"><f t=\"shared\" si=\"0\"/></c></row>\
               </sheetData>";
    let (_, mut package) = opened(two(one, "<sheetData/>", ""));
    package.set_reference_repair(true);
    package.delete_rows(S1, 2, 1).expect("recorded");
    let mut out = Vec::new();
    let report = {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        package.write_to_reporting(&mut out).expect("written")
    };
    assert_eq!(
        text_of_part(&out, S1),
        worksheet(
            "<sheetData>\
             <row r=\"2\"><c r=\"A2\"><f>B5</f></c></row>\
             <row r=\"3\"><c r=\"A3\"><f>B6</f></c></row>\
             </sheetData>"
        )
    );
    assert_eq!(report.groups_unshared, 1);
}

#[test]
fn a_shared_member_carrying_its_own_text_is_repaired() {
    // Kept shared: the member's own text is repaired as the master's is.
    let one = "<sheetData><row r=\"1\">\
               <c r=\"A1\"><f t=\"shared\" ref=\"A1:B1\" si=\"0\">A5</f></c>\
               <c r=\"B1\"><f t=\"shared\" si=\"0\">B5</f></c>\
               </row></sheetData>";
    let parts = two(one, "<sheetData/>", "");
    let off = plain(parts.clone(), rows_in(3, 1));
    let out = repaired(parts, rows_in(3, 1));
    assert_only(
        &out,
        &off,
        S1,
        &[(">A5</f>", ">A6</f>"), (">B5</f>", ">B6</f>")],
    );
    // Unshared by the shift: the member keeps its own text, repaired.
    let one = "<sheetData>\
               <row r=\"1\"><c r=\"A1\"><f t=\"shared\" ref=\"A1:A3\" si=\"0\">B5</f></c></row>\
               <row r=\"2\"><c r=\"A2\"><f t=\"shared\" si=\"0\"/></c></row>\
               <row r=\"3\"><c r=\"A3\"><f t=\"shared\" si=\"0\">B7</f></c></row>\
               </sheetData>";
    let out = repaired(two(one, "<sheetData/>", ""), rows_out(2, 1));
    assert_eq!(
        text_of_part(&out, S1),
        worksheet(
            "<sheetData>\
             <row r=\"1\"><c r=\"A1\"><f>B4</f></c></row>\
             <row r=\"2\"><c r=\"A2\"><f>B6</f></c></row>\
             </sheetData>"
        )
    );
}

// --- a sheet's rename and removal (`specs/0056`) ---

mod sheets;
