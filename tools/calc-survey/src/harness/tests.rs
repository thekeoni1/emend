//! Tests of the recalculation harness on fictional workbooks made here by
//! emend's own calls at this commit; no value in them comes from a real
//! workbook.

use super::*;

const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";

/// A workbook whose one worksheet holds `rows`.
fn workbook(rows: &str) -> Vec<u8> {
    let sheet = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
         <sheetData>{rows}</sheetData></worksheet>"
    );
    let mut package = Package::new().expect("the template");
    package.replace_part(SHEET, emend::replacement_from_reader(Cursor::new(sheet)));
    let mut out = Vec::new();
    package.write_to(&mut out).expect("written");
    out
}

/// A1 is read by two formulas (C1 and the array), A2 by three, A3 by none; A5 lies in the range
/// the array formula at B5 fills.
const ROWS: &str = "\
<row r=\"1\"><c r=\"A1\"><v>1</v></c><c r=\"C1\"><f>A1+1</f><v>2</v></c></row>\
<row r=\"2\"><c r=\"A2\"><v>5</v></c><c r=\"C2\"><f>A2*2</f><v>10</v></c>\
<c r=\"D2\"><f>A2+C2</f><v>15</v></c><c r=\"E2\"><f>A2-1</f><v>4</v></c></row>\
<row r=\"3\"><c r=\"A3\"><v>7</v></c></row>\
<row r=\"5\"><c r=\"A5\"><v>3</v></c><c r=\"B5\"><f t=\"array\" ref=\"A5:B5\">A1*{1,2}</f><v>2</v></c></row>";

fn scratch(name: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join(format!("calc-survey-harness-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("a scratch directory");
    dir
}

#[test]
fn runs_a_and_b_take_the_first_cell_read_and_the_one_read_most() {
    let bytes = workbook(ROWS);
    let shape = shape(&bytes).expect("read");
    // A5 is filled by the array formula's range: no cell to edit.
    assert!(!shape.numbers.iter().any(|n| (n.row, n.column) == (5, 1)));
    let loaded = compare::load(Cursor::new(bytes.clone())).expect("loaded");
    let place_of = vec![0usize];
    let counts = readers(&loaded, &shape.numbers, &place_of).expect("a graph");
    let runs = choose(&shape.numbers, &counts, &shape.unreadable);
    let cells: Vec<(u32, u32, f64)> = runs.iter().map(|c| (c.row, c.column, c.old)).collect();
    assert_eq!(cells, vec![(1, 1, 1.0), (2, 1, 5.0)]);
}

#[test]
fn there_is_no_run_b_when_the_cell_read_most_is_the_first() {
    let bytes =
        workbook("<row r=\"1\"><c r=\"A1\"><v>1</v></c><c r=\"C1\"><f>A1+1</f><v>2</v></c></row>");
    let shape = shape(&bytes).expect("read");
    let loaded = compare::load(Cursor::new(bytes.clone())).expect("loaded");
    let counts = readers(&loaded, &shape.numbers, &[0]).expect("a graph");
    assert_eq!(choose(&shape.numbers, &counts, &shape.unreadable).len(), 1);
}

#[test]
fn a_sheet_with_a_range_that_cannot_be_read_gives_no_cell() {
    // Ruling S 2: the array formula has no ref.
    let bytes = workbook(
        "<row r=\"1\"><c r=\"A1\"><v>1</v></c><c r=\"C1\"><f>A1+1</f><v>2</v></c></row>\
         <row r=\"2\"><c r=\"B2\"><f t=\"array\">A1*2</f><v>2</v></c></row>",
    );
    let dir = scratch("unreadable");
    let out = book("000000000001", &bytes, &dir).expect("read");
    assert_eq!(out.counts.get("harness.no_cell"), Some(&1));
    assert_eq!(
        out.counts.get("harness.no_cell.unreadable_range_only"),
        Some(&1)
    );
    assert!(out.manifest.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_run_writes_its_output_and_manifest_with_no_finding() {
    let bytes = workbook(ROWS);
    let dir = scratch("runs");
    let out = book("000000000002", &bytes, &dir).expect("read");
    assert!(out.findings.is_empty(), "{:?}", out.findings);
    assert_eq!(out.counts.get("harness.a.runs"), Some(&1));
    assert_eq!(out.counts.get("harness.b.runs"), Some(&1));
    // Run a edits A1: C1 and the array at B5, which is kept.
    assert_eq!(out.counts.get("harness.a.written"), Some(&1));
    assert_eq!(out.counts.get("harness.a.class.kept.array"), Some(&1));
    assert_eq!(out.counts.get("harness.a.flag_set"), Some(&1));
    // Run b edits A2: C2, D2 and E2.
    assert_eq!(out.counts.get("harness.b.written"), Some(&3));
    assert_eq!(out.counts.get("harness.b.flag_set"), None);
    assert!(dir.join("out").join("000000000002-A.xlsx").exists());
    assert!(dir.join("out").join("000000000002-B.xlsx").exists());
    let runs = manifest(&format!("{}\n", out.manifest.join("\n"))).expect("it reads");
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[1].edited, (2, 1));
    assert_eq!(runs[1].new, Ok(Value::Number(6.0)));
    let written: Vec<_> = runs[1]
        .cells
        .iter()
        .map(|(position, at, c, _)| (*position, *at, c.clone()))
        .collect();
    assert_eq!(
        written,
        vec![
            (0, (2, 3), Ok(Value::Number(12.0))),
            (0, (2, 4), Ok(Value::Number(18.0))),
            (0, (2, 5), Ok(Value::Number(5.0)))
        ]
    );
    // The probe's edit reads nothing, and the array is fed by no edit but
    // one it reads: the flag is not set by every edit.
    assert_eq!(out.counts.get("harness.every_edit_sets_flag"), None);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_sheet_check_refuses_any_other_difference() {
    let input = b"<sheetData><row r=\"1\"><c r=\"A1\"><v>1</v></c>\
<c r=\"B1\" s=\"2\"><f>A1+1</f><v>2</v></c><c r=\"C1\"><v>9</v></c></row></sheetData>";
    let changed = HashSet::from([(1, 1), (1, 2)]);
    let ok = b"<sheetData><row r=\"1\"><c r=\"A1\"><v>2</v></c>\
<c r=\"B1\" s=\"2\" t=\"str\"><f>A1+1</f><v>x</v></c><c r=\"C1\"><v>9</v></c></row></sheetData>";
    assert!(sheet_ok(input, ok, &changed));
    // A cell outside the changed ones.
    let other = b"<sheetData><row r=\"1\"><c r=\"A1\"><v>2</v></c>\
<c r=\"B1\" s=\"2\"><f>A1+1</f><v>3</v></c><c r=\"C1\"><v>8</v></c></row></sheetData>";
    assert!(!sheet_ok(input, other, &changed));
    // A style changed on a written cell.
    let style = b"<sheetData><row r=\"1\"><c r=\"A1\"><v>2</v></c>\
<c r=\"B1\" s=\"3\"><f>A1+1</f><v>3</v></c><c r=\"C1\"><v>9</v></c></row></sheetData>";
    assert!(!sheet_ok(input, style, &changed));
    // The formula changed.
    let formula = b"<sheetData><row r=\"1\"><c r=\"A1\"><v>2</v></c>\
<c r=\"B1\" s=\"2\"><f>A1+2</f><v>3</v></c><c r=\"C1\"><v>9</v></c></row></sheetData>";
    assert!(!sheet_ok(input, formula, &changed));
    // A value gained where there was none.
    let none = b"<sheetData><row r=\"1\"><c r=\"B1\"><f>1</f></c></row></sheetData>";
    let gained = b"<sheetData><row r=\"1\"><c r=\"B1\"><f>1</f><v>1</v></c></row></sheetData>";
    assert!(sheet_ok(none, gained, &HashSet::from([(1, 2)])));
}

#[test]
fn the_workbook_check_allows_the_flag_alone() {
    let without = b"<workbook><sheets><sheet name=\"S\"/></sheets></workbook>";
    let added =
        b"<workbook><sheets><sheet name=\"S\"/></sheets><calcPr fullCalcOnLoad=\"1\"/></workbook>";
    assert!(workbook_ok(without, added));
    let with = b"<workbook><sheets><sheet name=\"S\"/></sheets><calcPr calcId=\"9\"/></workbook>";
    let flagged =
        b"<workbook><sheets><sheet name=\"S\"/></sheets><calcPr calcId=\"9\" fullCalcOnLoad=\"1\"/></workbook>";
    assert!(workbook_ok(with, flagged));
    let other =
        b"<workbook><sheets><sheet name=\"S\"/></sheets><calcPr calcId=\"8\" fullCalcOnLoad=\"1\"/></workbook>";
    assert!(!workbook_ok(with, other));
    let renamed =
        b"<workbook><sheets><sheet name=\"T\"/></sheets><calcPr fullCalcOnLoad=\"1\"/></workbook>";
    assert!(!workbook_ok(without, renamed));
}

#[test]
fn a_manifest_value_survives_a_tab_and_a_line_break() {
    for v in [
        Ok(Value::Text("a\tb\nc".to_string())),
        Ok(Value::Number(0.1 + 0.2)),
        Ok(Value::Boolean(true)),
        Ok(Value::Empty),
    ] {
        assert_eq!(decode(&encode(&v)), v);
    }
}

#[test]
fn the_controls_cache_a_wrong_value_and_differ_by_the_flag_alone() {
    let [first, second] = controls().expect("the controls");
    for bytes in [&first, &second] {
        let mut package = Package::open(Cursor::new(bytes.clone())).expect("opens");
        let values = values_at(&mut package, SHEET, &HashSet::from([(1, 2)])).expect("read");
        assert_eq!(values[&(1, 2)], Ok(Value::Number(999.0)));
    }
    let a = entries(&first).expect("entries");
    let b = entries(&second).expect("entries");
    let wb: &[u8] = b"xl/workbook.xml";
    for (name, data) in &a {
        if name.as_slice() != wb {
            assert_eq!(b.get(name), Some(data));
        }
    }
    assert!(workbook_ok(&a[wb], &b[wb]));
    let open = |bytes: &[u8]| {
        Package::open(Cursor::new(bytes.to_vec()))
            .expect("opens")
            .workbook()
            .expect("workbook")
            .full_calc_on_load
    };
    assert!(!open(&first));
    assert!(open(&second));
}

#[test]
fn the_second_pass_agrees_with_copies_that_hold_emends_values() {
    let bytes = workbook(ROWS);
    let dir = scratch("compare");
    let out = book("000000000003", &bytes, &dir).expect("read");
    // The array anchor at B5 is fed and kept: the manifest names it.
    assert!(
        out.manifest
            .iter()
            .any(|l| l == "kept\t000000000003\ta\t0\t5\t2"),
        "{:?}",
        out.manifest
    );
    fs::write(
        dir.join("manifest.tsv"),
        format!("{}\n", out.manifest.join("\n")),
    )
    .expect("written");
    let copies = dir.join("copies");
    let controls_dir = dir.join("controls");
    fs::create_dir_all(&copies).expect("copies");
    fs::create_dir_all(&controls_dir).expect("controls");
    // The outputs stand for LibreOffice's copies; the input for its own.
    for run in ["A", "B"] {
        let name = format!("000000000003-{run}.xlsx");
        fs::copy(dir.join("out").join(&name), copies.join(&name)).expect("copied");
    }
    fs::write(copies.join("000000000003-input.xlsx"), &bytes).expect("written");
    let [c1, c2] = controls().expect("the controls");
    fs::write(controls_dir.join("control-1.xlsx"), &c1).expect("written");
    fs::write(controls_dir.join("control-2.xlsx"), &c2).expect("written");
    // A copy that was not recalculated fails the controls.
    fs::write(copies.join("control-1.xlsx"), &c1).expect("written");
    fs::write(copies.join("control-2.xlsx"), &c2).expect("written");
    let mut text = Vec::new();
    assert!(!compare_pass(&dir, &mut text));
    let text = String::from_utf8(text).expect("UTF-8");
    assert!(text.contains("control\t1\tcopy_holds_6\tno"));
    assert!(text.contains("total\tlo.a.agree.same_double\t1"));
    assert!(text.contains("total\tlo.b.agree.same_double\t3"));
    assert!(text.contains("summary\tfindings\t0"));
    // A copy holding 6 passes them.
    let six =
        workbook("<row r=\"1\"><c r=\"A1\"><v>2</v></c><c r=\"B1\"><f>A1*3</f><v>6</v></c></row>");
    fs::write(copies.join("control-1.xlsx"), &six).expect("written");
    fs::write(copies.join("control-2.xlsx"), &six).expect("written");
    let mut text = Vec::new();
    assert!(compare_pass(&dir, &mut text));
    // A missing copy is a finding.
    fs::remove_file(copies.join("000000000003-B.xlsx")).expect("removed");
    let mut text = Vec::new();
    compare_pass(&dir, &mut text);
    let text = String::from_utf8(text).expect("UTF-8");
    assert!(text.contains("finding\t000000000003\tb\tno_copy\t1"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_cell_written_on_another_sheet_is_checked_and_listed_by_its_position() {
    // Sheet1's A1 is read by Sheet2's B2; the run changes both sheets.
    let mut package = Package::open(Cursor::new(workbook(
        "<row r=\"1\"><c r=\"A1\"><v>1</v></c></row>",
    )))
    .expect("opens");
    let part = package.add_sheet("Sheet2").expect("a sheet");
    let mut first = Vec::new();
    package.write_to(&mut first).expect("written");
    let mut package = Package::open(Cursor::new(first)).expect("opens");
    let sheet = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
         <sheetData><row r=\"2\"><c r=\"B2\"><f>Sheet1!A1*4</f><v>4</v></c></row></sheetData>\
         </worksheet>";
    package.replace_part(&part, emend::replacement_from_reader(Cursor::new(sheet)));
    let mut bytes = Vec::new();
    package.write_to(&mut bytes).expect("written");
    let dir = scratch("other-sheet");
    let out = book("000000000004", &bytes, &dir).expect("read");
    assert!(out.findings.is_empty(), "{:?}", out.findings);
    assert_eq!(out.counts.get("harness.a.other_sheets_written"), Some(&1));
    let runs = manifest(&format!("{}\n", out.manifest.join("\n"))).expect("it reads");
    assert_eq!(runs[0].position, 0);
    assert_eq!(runs[0].sheet_count, 2);
    assert_eq!(
        runs[0].cells,
        vec![(1, (2, 2), Ok(Value::Number(8.0)), Ok(Value::Number(4.0)))]
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_committed_controls_are_the_generators() {
    let [first, second] = controls().expect("the controls");
    assert_eq!(
        first.as_slice(),
        include_bytes!("../../tests/fixtures/recalc-control-1.xlsx")
    );
    assert_eq!(
        second.as_slice(),
        include_bytes!("../../tests/fixtures/recalc-control-2.xlsx")
    );
}

#[test]
fn a_gap_is_banded_by_its_relative_size() {
    assert_eq!(gap_band(1.0, 1.0 + 1e-13), "e15_to_e12");
    assert_eq!(gap_band(100.0, 100.0 + 1e-8), "e12_to_e9");
    assert_eq!(gap_band(1.0, -1.0), "one_or_more");
    assert_eq!(gap_band(2.0, 1.0), "e3_to_1");
}

#[test]
fn a_new_difference_is_split_by_evaluating_the_copy_and_cells_not_written_are_counted() {
    // A1 is edited from 1 to 2; B1, C1, D1 and G1 are written, E1 and F1
    // are read by no edit and stay as cached.
    let input = workbook(
        "<row r=\"1\"><c r=\"A1\"><v>1</v></c><c r=\"B1\"><f>A1*3</f><v>3</v></c>\
         <c r=\"C1\"><f>B1+1</f><v>4</v></c><c r=\"D1\"><f>A1+1</f><v>2</v></c>\
         <c r=\"E1\"><f>2+3</f><v>5</v></c><c r=\"F1\"><f>1+1</f><v>2</v></c>\
         <c r=\"G1\"><f>B1*2</f><v>6</v></c></row>",
    );
    let dir = scratch("split");
    let out = book("000000000005", &input, &dir).expect("read");
    assert!(out.findings.is_empty(), "{:?}", out.findings);
    fs::write(
        dir.join("manifest.tsv"),
        format!("{}\n", out.manifest.join("\n")),
    )
    .expect("written");
    let copies = dir.join("copies");
    fs::create_dir_all(&copies).expect("copies");
    fs::write(copies.join("000000000005-input.xlsx"), &input).expect("written");
    // The copy: B1 is computed otherwise from the same A1 (own), C1 reads
    // the copy's B1 (reads), D1 agrees, G1's formula is refused in the
    // copy (unevaluated), E1 agrees and F1 does not.
    let copy = workbook(
        "<row r=\"1\"><c r=\"A1\"><v>2</v></c><c r=\"B1\"><f>A1*3</f><v>6.5</v></c>\
         <c r=\"C1\"><f>B1+1</f><v>7.5</v></c><c r=\"D1\"><f>A1+1</f><v>3</v></c>\
         <c r=\"E1\"><f>2+3</f><v>5</v></c><c r=\"F1\"><f>1+1</f><v>2.5</v></c>\
         <c r=\"G1\"><f>FOO(B1)</f><v>99</v></c></row>",
    );
    fs::write(copies.join("000000000005-A.xlsx"), &copy).expect("written");
    let mut text = Vec::new();
    compare_pass(&dir, &mut text);
    let text = String::from_utf8(text).expect("UTF-8");
    for line in [
        "total\tlo.a.cells\t4",
        "total\tlo.a.agree.same_double\t1",
        "total\tlo.a.differ.new\t3",
        "total\tlo.a.split.reads\t1",
        "total\tlo.a.split.reads.same_double\t1",
        "total\tlo.a.agree.digits_15_two_step\t0",
        "total\tlo.a.split.own\t1",
        "total\tlo.a.split.own.gap.e3_to_1\t1",
        "total\tlo.a.split.own.no_function\t1",
        "total\tlo.a.split.own.no_function.op.multiply_divide\t1",
        "total\tlo.a.split.own.no_function.op.add_subtract\t0",
        "total\tlo.a.split.unevaluated\t1",
        "total\tlo.a.split.unevaluated.refused.function\t1",
        "total\tlo.a.split.copy_unloaded\t0",
        "total\tlo.a.not_written.agree.same_double\t1",
        "total\tlo.a.not_written.differ\t1",
        "total\tlo.a.under.none\t3",
        "total\tlo.a.under.no_graph\t0",
        "000000000005\tby.absent.lo.a.split.own\t1",
        "finding\t000000000005\ta\tdiffer_new\t3",
    ] {
        assert!(text.contains(&format!("{line}\n")), "{line}\n{text}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_formulas_operators_are_classed() {
    let formula = parser::parse("-A1+B1*2^2&\"x\"=SUM(A1:A2 A2:A3)%").expect("parses");
    let found: Vec<&str> = whole::operators(&formula).into_iter().collect();
    assert_eq!(
        found,
        vec![
            "add_subtract",
            "compare",
            "concatenate",
            "multiply_divide",
            "percent",
            "power",
            "prefix",
            "reference"
        ]
    );
}

#[test]
fn control_3_is_the_committed_fixture_and_its_run_writes_both_forms() {
    let input = control_3().expect("control 3");
    assert!(input == include_bytes!("../../tests/fixtures/recalc-control-3.xlsx"));
    let (output, manifest) = control_3_run(&input).expect("the run");
    // Sheet1: the payment and four cells a row; Sheet2: four a row.
    let on = |p: &str| {
        manifest
            .lines()
            .filter(|l| l.starts_with(&format!("written\t{p}\t")))
            .count()
    };
    assert_eq!((on("0"), on("1"), on("2")), (145, 144, 0));
    // A copy that holds the output's own values agrees in every cell. Of
    // its cells near 0, emend-calc gives 0 for the 13 Excel gave 0 for
    // (specs/0066 ruling J 1), and the IEEE double for 100.1-100-0.1.
    let (counts, lines) = control_3_compare(&output, &manifest, &output).expect("compared");
    assert_eq!(counts.get("control3.pmt.agree.same_double"), Some(&145));
    assert_eq!(counts.get("control3.number.agree.same_double"), Some(&144));
    assert_eq!(counts.get("control3.pmt.differ"), Some(&0));
    let n = near_zero().len() as u64;
    assert_eq!(n, 14);
    assert_eq!(counts.get("control3.near_zero.lo.ieee_15"), Some(&1));
    assert_eq!(counts.get("control3.near_zero.lo.zero"), Some(&13));
    assert_eq!(counts.get("control3.near_zero.emend.same_double"), Some(&1));
    assert_eq!(counts.get("control3.near_zero.emend.differ"), Some(&13));
    assert_eq!(lines.len() as u64, 289 + n);
    assert!(lines[0].starts_with(
        "control3\tpmt\tB4\temend 753.8006096161577\tlibreoffice 753.8006096161577\t"
    ));
}

#[test]
fn a_copy_that_rounds_near_zero_to_zero_and_moves_a_balance_is_counted() {
    let input = control_3().expect("control 3");
    let (output, manifest) = control_3_run(&input).expect("the run");
    // A copy whose Sheet3 cells near 0 hold 0, and whose Sheet2 E6 differs.
    let mut package = Package::open(Cursor::new(output.clone())).expect("opens");
    let near: String = (0..near_zero().len())
        .map(|i| {
            format!(
                "<row r=\"{}\"><c r=\"E{}\"><v>0</v></c></row>",
                i + 2,
                i + 2
            )
        })
        .collect();
    let sheet3 = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
         <sheetData>{near}</sheetData></worksheet>"
    );
    package.replace_part(
        b"xl/worksheets/sheet3.xml",
        emend::replacement_from_reader(Cursor::new(sheet3)),
    );
    let sheet2 = String::from_utf8(
        entries(&output).expect("entries")[&b"xl/worksheets/sheet2.xml".to_vec()].clone(),
    )
    .expect("UTF-8");
    let at = sheet2.find("<c r=\"E6\"><f>B6-D6</f><v>").expect("E6") + 25;
    let end = at + sheet2[at..].find('<').expect("the value's end");
    let moved = format!("{}24000{}", &sheet2[..at], &sheet2[end..]);
    package.replace_part(
        b"xl/worksheets/sheet2.xml",
        emend::replacement_from_reader(Cursor::new(moved)),
    );
    let mut copy = Vec::new();
    package.write_to(&mut copy).expect("written");
    let (counts, _) = control_3_compare(&output, &manifest, &copy).expect("compared");
    assert_eq!(counts.get("control3.number.differ"), Some(&1));
    assert_eq!(counts.get("control3.pmt.differ"), Some(&0));
    assert_eq!(
        counts.get("control3.near_zero.lo.zero"),
        Some(&(near_zero().len() as u64))
    );
}

#[test]
fn under_a_new_difference_are_the_fed_functions_and_the_moved_cells_it_reads() {
    // B1 is fed and calls SUM; C1 reads B1; D1 is not written and its copy
    // differs; E1 reads D1 and C1; F1 reads nothing; G1 calls MAX and is
    // not fed, and H1 reads it.
    let bytes = workbook(
        "<row r=\"1\"><c r=\"A1\"><v>1</v></c><c r=\"B1\"><f>SUM(A1)</f><v>1</v></c>\
         <c r=\"C1\"><f>B1+1</f><v>2</v></c><c r=\"D1\"><f>2+2</f><v>4</v></c>\
         <c r=\"E1\"><f>D1+C1</f><v>6</v></c><c r=\"F1\"><f>1+1</f><v>2</v></c>\
         <c r=\"G1\"><f>MAX(1)</f><v>1</v></c><c r=\"H1\"><f>G1+1</f><v>2</v></c></row>",
    );
    let loaded = compare::load(Cursor::new(bytes)).expect("loads");
    let at: HashMap<(usize, u32, u32), usize> = loaded
        .all
        .iter()
        .enumerate()
        .map(|(i, c)| ((c.sheet, c.at.0, c.at.1), i))
        .collect();
    let fed = HashSet::from([(0, 1, 2), (0, 1, 3), (0, 1, 5), (0, 1, 6), (0, 1, 8)]);
    let differ = HashSet::from([(0, 1, 4)]);
    let found = under(
        &loaded,
        &at,
        &[(0, 1, 3), (0, 1, 5), (0, 1, 4), (0, 1, 6), (0, 1, 8)],
        &fed,
        &differ,
    )
    .expect("a graph");
    assert_eq!(
        found,
        vec![
            vec!["fn.sum".to_string()],
            vec!["fn.sum".to_string(), "not_written_differ".to_string()],
            vec!["not_written_differ".to_string()],
            vec!["none".to_string()],
            vec!["none".to_string()],
        ]
    );
}

#[test]
fn a_copys_value_is_the_double_rounded_to_16_digits_then_15() {
    // Control 3's pairs (fictional): the double, given exactly, lies
    // under the 15-digit midpoint, and LibreOffice's copy holds it
    // rounded up; once to 15 digits it rounds down.
    for (double, copy) in [
        (644.181_942_109_430_5, 644.181_942_109_431),
        (22_418.448_563_152_75, 22_418.448_563_152_8),
        (23.323_019_948_791_15, 23.323_019_948_791_2),
        (9_498.277_678_597_115, 9_498.277_678_597_12),
    ] {
        assert_ne!(format!("{double:.14e}"), format!("{copy:.14e}"));
        assert_eq!(two_step_15(double), Some(format!("{copy:.14e}")));
        assert_eq!(
            agreement_lo(&Ok(Value::Number(double)), &Ok(Value::Number(copy))),
            Some("digits_15_two_step")
        );
        // The comparison of cached values does not use it.
        assert_eq!(
            agreement(&Ok(Value::Number(double)), &Ok(Value::Number(copy))),
            None
        );
    }
    // A carry through every digit moves the exponent; a negative keeps
    // its sign; a half rounds away from 0.
    assert_eq!(
        two_step_15(9.999_999_999_999_995).as_deref(),
        Some("1.00000000000000e1")
    );
    assert_eq!(two_step_15(-0.125).as_deref(), Some("-1.25000000000000e-1"));
    assert_eq!(
        two_step_15(1.000_000_000_000_005).as_deref(),
        Some("1.00000000000001e0")
    );
    // An agreement once rounded is digits_15, not the two-step one.
    assert_eq!(
        agreement_lo(&Ok(Value::Number(0.1 + 0.2)), &Ok(Value::Number(0.3))),
        Some("digits_15")
    );
    // Two numbers apart past the 15th digit still differ.
    assert_eq!(
        agreement_lo(
            &Ok(Value::Number(1.0)),
            &Ok(Value::Number(1.000_000_000_001))
        ),
        None
    );
}

#[test]
fn a_number_not_finite_has_no_two_step_agreement() {
    // Ruling Y 1: a cached value may parse as one of these.
    for n in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert_eq!(two_step_15(n), None);
        for (a, b) in [(1.0, n), (n, 1.0), (n, n)] {
            assert_eq!(
                agreement_lo(&Ok(Value::Number(a)), &Ok(Value::Number(b))),
                agreement(&Ok(Value::Number(a)), &Ok(Value::Number(b)))
            );
        }
    }
    assert_eq!(
        agreement_lo(
            &Ok(Value::Number(f64::INFINITY)),
            &Ok(Value::Number(f64::INFINITY))
        ),
        Some("same_double")
    );
    assert_eq!(
        agreement_lo(&Ok(Value::Number(f64::NAN)), &Ok(Value::Number(1.0))),
        None
    );
}

#[test]
fn a_number_read_back_is_the_same_double() {
    // Ruling Y 3: equal to 15 digits is not enough for the first pass's
    // read-back of its own output.
    let n = |x: f64| -> Cached { Ok(Value::Number(x)) };
    assert!(read_back_agrees(&n(0.1 + 0.2), &n(0.1 + 0.2)));
    assert!(agreement(&n(0.1 + 0.2), &n(0.3)).is_some());
    assert!(!read_back_agrees(&n(0.1 + 0.2), &n(0.3)));
    assert!(!read_back_agrees(&n(1.0), &Ok(Value::Text("1".into()))));
    assert!(read_back_agrees(
        &Ok(Value::Text("a".into())),
        &Ok(Value::Text("a".into()))
    ));
    assert!(read_back_agrees(
        &Ok(Value::Boolean(true)),
        &Ok(Value::Boolean(true))
    ));
}
