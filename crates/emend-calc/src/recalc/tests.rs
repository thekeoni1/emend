//! Tests of [`super::recalculate`] (`specs/0065-calc-recalculation.md`,
//! planning's rulings M 10 and N 4) over one fictional workbook.
//!
//! The fixture is made here, by emend's own calls at this commit
//! (`Package::new`, `replace_part`, `add_part`, `add_relationship`,
//! `add_override`, `add_defined_name` and `add_table`): one worksheet,
//! `Sheet1`, whose cells are written below as XML, a defined name `Rate`
//! for `Sheet1!$R$1`, a table `Sales` over `F1:G4` (columns `Qty` and
//! `Price`), and, where a test asks, a calculation chain. No value in it
//! comes from a real workbook. Each test asserts the values written, the
//! cells not written, the report's count of formulas fed, its kept list
//! and the flag (ruling Q 3); each test that writes asserts that every
//! entry but the ones the design changes is byte for byte the input's. A
//! test whose call or write fails asserts which error.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use emend::cache::Cached as Written;
use emend::cells::CellRef;
use emend::package::{CALC_CHAIN, Package};
use emend::{Archive, DateTime, Table};

use super::*;

const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";
const WORKBOOK: &[u8] = b"xl/workbook.xml";
const CHAIN: &[u8] = b"xl/calcChain.xml";
const RELS: &[u8] = b"xl/_rels/workbook.xml.rels";
const TYPES: &[u8] = b"[Content_Types].xml";

/// The cells every fixture holds: the inputs, the chain, the name, the
/// table and its column sum, a shared formula and its member, and a
/// formula no edit here feeds, its cached value wrong on purpose.
const BASE: &str = "\
<row r=\"1\">\
<c r=\"A1\"><v>2</v></c>\
<c r=\"B1\"><f>A1*3</f><v>6</v></c>\
<c r=\"C1\"><f>B1+1</f><v>7</v></c>\
<c r=\"D1\"><f>Rate*A1</f><v>1</v></c>\
<c r=\"F1\" t=\"inlineStr\"><is><t>Qty</t></is></c>\
<c r=\"G1\" t=\"inlineStr\"><is><t>Price</t></is></c>\
<c r=\"R1\"><v>0.5</v></c>\
<c r=\"Z1\"><f>1+1</f><v>99</v></c>\
</row>\
<row r=\"2\">\
<c r=\"A2\"><v>5</v></c>\
<c r=\"E2\"><f>SUM(Sales[Qty])</f><v>6</v></c>\
<c r=\"F2\"><v>1</v></c><c r=\"G2\"><v>10</v></c>\
<c r=\"H2\"><f t=\"shared\" ref=\"H2:H3\" si=\"0\">A1+10</f><v>12</v></c>\
</row>\
<row r=\"3\">\
<c r=\"F3\"><v>2</v></c><c r=\"G3\"><v>20</v></c>\
<c r=\"H3\"><f t=\"shared\" si=\"0\"/><v>15</v></c>\
</row>\
<row r=\"4\">\
<c r=\"F4\"><v>3</v></c><c r=\"G4\"><v>30</v></c>\
</row>";

/// The fixture with `extra` rows after the base's (rows 5 on), and a
/// calculation chain when `chain`.
fn fixture(extra: &str, chain: bool) -> Vec<u8> {
    fixture_with(extra, chain, &[])
}

/// [`fixture`] with more defined names, each (name, text), workbook-wide.
fn fixture_with(extra: &str, chain: bool, names: &[(&str, &str)]) -> Vec<u8> {
    let mut first = Vec::new();
    Package::new()
        .expect("the template")
        .write_to(&mut first)
        .expect("the template is written");
    let mut package = Package::open(Cursor::new(first)).expect("the template opens");
    let sheet = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" \
         xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
         <sheetData>{BASE}{extra}</sheetData></worksheet>"
    );
    package.replace_part(SHEET, emend::replacement_from_reader(Cursor::new(sheet)));
    package
        .add_defined_name("Rate", "Sheet1!$R$1", None)
        .expect("the name");
    for (name, text) in names {
        package.add_defined_name(name, text, None).expect("a name");
    }
    if chain {
        package.add_part(
            CHAIN,
            emend::replacement_from_reader(Cursor::new(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
                 <calcChain xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
                 <c r=\"B1\" i=\"1\"/><c r=\"C1\"/></calcChain>",
            )),
        );
        package
            .add_relationship(WORKBOOK, CALC_CHAIN[0], b"calcChain.xml", false)
            .expect("the chain's relationship");
        package.add_override(
            b"/xl/calcChain.xml",
            b"application/vnd.openxmlformats-officedocument.spreadsheetml.calcChain+xml",
        );
    }
    let mut second = Vec::new();
    package
        .write_to(&mut second)
        .expect("the cells are written");
    // The name's addition set `fullCalcOnLoad`; the fixture is a workbook
    // without it, so a test sees whether the call sets it.
    let unflagged = String::from_utf8(entries(&second)[WORKBOOK].clone())
        .expect("UTF-8")
        .replace("<calcPr fullCalcOnLoad=\"1\"/>", "");
    let mut package = Package::open(Cursor::new(second)).expect("it opens");
    package.replace_part(
        WORKBOOK,
        emend::replacement_from_reader(Cursor::new(unflagged)),
    );
    package
        .add_table(
            SHEET,
            emend::Area::parse(b"F1:G4").expect("an area"),
            Table {
                name: "Sales",
                columns: &["Qty", "Price"],
                style: None,
            },
        )
        .expect("the table");
    let mut third = Vec::new();
    package.write_to(&mut third).expect("the table is written");
    assert!(
        !full_calc(&third),
        "the fixture asks for no calculation on load"
    );
    third
}

/// `input` with a chart sheet, `Graph`, after its worksheet: the workbook's
/// element and the part's relationship, its part empty of a chart.
fn with_chart_sheet(input: &[u8]) -> Vec<u8> {
    let kind = b"http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartsheet";
    let mut package = Package::open(Cursor::new(input.to_vec())).expect("it opens");
    package.add_part(
        b"xl/chartsheets/sheet1.xml",
        emend::replacement_from_reader(Cursor::new(
            "<chartsheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"/>",
        )),
    );
    let id = package
        .add_relationship(WORKBOOK, kind, b"chartsheets/sheet1.xml", false)
        .expect("the relationship");
    let id = String::from_utf8(id).expect("UTF-8");
    let workbook = String::from_utf8(entries(input)[WORKBOOK].clone())
        .expect("UTF-8")
        .replace(
            "</sheets>",
            &format!("<sheet name=\"Graph\" sheetId=\"9\" r:id=\"{id}\"/></sheets>"),
        );
    package.replace_part(
        WORKBOOK,
        emend::replacement_from_reader(Cursor::new(workbook)),
    );
    let mut out = Vec::new();
    package.write_to(&mut out).expect("written");
    out
}

/// The report and the output of `edits` over `input`.
fn recalculated(input: &[u8], edits: &[Edit], today: Option<DateTime>) -> (Report, Vec<u8>) {
    let mut package = Package::open(Cursor::new(input.to_vec())).expect("the input opens");
    let report = recalculate(&mut package, edits, today).expect("recalculated");
    let mut out = Vec::new();
    package.write_to(&mut out).expect("written");
    (report, out)
}

/// Every entry of a package by name.
fn entries(bytes: &[u8]) -> BTreeMap<Vec<u8>, Vec<u8>> {
    let mut archive = Archive::open(Cursor::new(bytes.to_vec())).expect("an archive");
    let names: Vec<Vec<u8>> = archive
        .entries()
        .iter()
        .map(|e| e.name().to_vec())
        .collect();
    names
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            let mut data = Vec::new();
            archive
                .read(i)
                .expect("the entry reads")
                .read_to_end(&mut data)
                .expect("the entry reads whole");
            (name, data)
        })
        .collect()
}

/// Asserts every entry of `output` but `changed` is the input's, and that
/// `gone` are gone.
#[track_caller]
fn assert_untouched(input: &[u8], output: &[u8], changed: &[&[u8]], gone: &[&[u8]]) {
    let (a, b) = (entries(input), entries(output));
    for (name, data) in &a {
        if gone.contains(&name.as_slice()) {
            assert!(
                !b.contains_key(name),
                "{} is still there",
                String::from_utf8_lossy(name)
            );
        } else if !changed.contains(&name.as_slice()) {
            assert_eq!(
                b.get(name),
                Some(data),
                "{} changed",
                String::from_utf8_lossy(name)
            );
        }
    }
    assert!(
        b.keys().all(|name| a.contains_key(name)),
        "an entry was added"
    );
}

/// The worksheet part of `output`, as text.
fn sheet_text(output: &[u8]) -> String {
    String::from_utf8(entries(output)[SHEET].clone()).expect("UTF-8")
}

/// The cached value and formula text of each cell of `output`'s sheet.
fn cells(output: &[u8]) -> BTreeMap<String, (Option<String>, Option<String>)> {
    let mut package = Package::open(Cursor::new(output.to_vec())).expect("it opens");
    package
        .cells(SHEET)
        .expect("the cells")
        .map(|c| {
            let c = c.expect("a cell");
            (
                c.reference.a1(),
                (c.value.clone(), c.formula.map(|f| f.text)),
            )
        })
        .collect()
}

fn at(a1: &str) -> CellRef {
    CellRef::parse(a1.as_bytes()).expect("an A1 reference")
}

fn edit(a1: &str, to: To) -> Edit {
    Edit {
        sheet: "sheet1".to_string(),
        cell: at(a1),
        to,
    }
}

fn written(report: &Report) -> BTreeMap<String, Written> {
    report
        .written
        .iter()
        .map(|(at, value)| (at.cell.a1(), value.clone()))
        .collect()
}

fn kept(report: &Report) -> BTreeMap<String, Class> {
    report
        .kept
        .iter()
        .map(|(at, class)| (at.cell.a1(), *class))
        .collect()
}

fn full_calc(output: &[u8]) -> bool {
    let mut package = Package::open(Cursor::new(output.to_vec())).expect("it opens");
    package.workbook().expect("the workbook").full_calc_on_load
}

#[test]
fn a_chain_a_name_a_table_column_and_a_shared_member_are_written() {
    let input = fixture("", true);
    let edits = [
        edit("A1", To::Number(4.0)),
        edit("A2", To::Number(7.0)),
        edit("F2", To::Number(5.0)),
    ];
    let (report, output) = recalculated(&input, &edits, None);
    let n = |x: f64| Written::Number(x);
    assert_eq!(
        written(&report),
        BTreeMap::from([
            ("B1".to_string(), n(12.0)),
            ("C1".to_string(), n(13.0)),
            ("D1".to_string(), n(2.0)),
            ("E2".to_string(), n(10.0)),
            ("H2".to_string(), n(14.0)),
            ("H3".to_string(), n(17.0)),
        ])
    );
    assert_eq!(report.fed, 6);
    assert_eq!(report.unchanged, 0);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    // The sheet alone changes: value edits on cells without a formula keep
    // the chain, and the flag is not set.
    assert_untouched(&input, &output, &[SHEET], &[]);
    assert!(!full_calc(&output));
    let read = cells(&output);
    assert_eq!(read["A1"].0.as_deref(), Some("4"));
    // A member reads back with no text of its own, as emend reads one.
    assert_eq!(read["H3"], (Some("17".to_string()), Some(String::new())));
    // The formula elements byte for byte; the cell not fed, with its wrong
    // cached value, never evaluated nor written.
    let text = sheet_text(&output);
    assert!(
        text.contains("<c r=\"H2\"><f t=\"shared\" ref=\"H2:H3\" si=\"0\">A1+10</f><v>14</v></c>")
    );
    assert!(text.contains("<c r=\"H3\"><f t=\"shared\" si=\"0\"/><v>17</v></c>"));
    assert!(text.contains("<c r=\"Z1\"><f>1+1</f><v>99</v></c>"));
    assert!(text.contains("<c r=\"E2\"><f>SUM(Sales[Qty])</f><v>10</v></c>"));
}

#[test]
fn a_value_equal_to_the_cached_one_is_still_written_and_counted() {
    let input = fixture("", false);
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(2.0))], None);
    // B1, C1, D1 and H2 hold what they cached.
    assert_eq!(report.written.len(), 4);
    assert_eq!(report.fed, 4);
    assert!(report.kept.is_empty());
    assert_eq!(report.unchanged, 4);
    assert_eq!(report.flag, Flag::Untouched);
    assert_untouched(&input, &output, &[SHEET], &[]);
}

#[test]
fn a_cycle_left_and_a_kept_formula_upstream_set_the_flag() {
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"J5\"><f>K5+A1</f><v>0</v></c>\
         <c r=\"K5\"><f>J5+1</f><v>0</v></c>\
         <c r=\"L5\"><f>NOPE(A1)</f><v>9</v></c>\
         <c r=\"M5\"><f>L5+1</f><v>10</v></c>\
         <c r=\"N5\"><f>M5+C1</f><v>17</v></c>\
         </row>",
        true,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(
        kept(&report),
        BTreeMap::from([
            ("J5".to_string(), Class::Refused(Refused::Cycle)),
            ("K5".to_string(), Class::Refused(Refused::Cycle)),
            ("L5".to_string(), Class::Kept("other_function")),
            ("M5".to_string(), Class::Stale),
            ("N5".to_string(), Class::Stale),
        ])
    );
    assert_eq!(report.fed, 9);
    assert_eq!(report.flag, Flag::Set { not_computed: 5 });
    // What was computed is written; the cells kept keep their values.
    assert_eq!(written(&report)["C1"], Written::Number(13.0));
    let read = cells(&output);
    for (a1, v) in [
        ("J5", "0"),
        ("K5", "0"),
        ("L5", "9"),
        ("M5", "10"),
        ("N5", "17"),
    ] {
        assert_eq!(read[a1].0.as_deref(), Some(v), "{a1}");
    }
    // The flag set in the workbook part; the chain kept, no formula edit.
    assert!(full_calc(&output));
    assert_untouched(&input, &output, &[SHEET, WORKBOOK], &[]);
}

#[test]
fn a_cycle_that_reads_another_cell_is_computed() {
    // Ruling J 2: the INDEX of its own column picks another cell.
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"S5\"><f>INDEX(S5:T5,1,2)+A1</f><v>3</v></c>\
         <c r=\"T5\"><f>A1*2</f><v>4</v></c>\
         </row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    let w = written(&report);
    assert_eq!(w["T5"], Written::Number(8.0));
    assert_eq!(w["S5"], Written::Number(12.0));
    assert_eq!(report.fed, 6);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    assert_untouched(&input, &output, &[SHEET], &[]);
    assert!(!full_calc(&output));
}

#[test]
fn the_formulas_fed_by_every_edit() {
    // Ruling M 5: OFFSET, TODAY, the range operator between operands not
    // both written references, a kept text that does not parse and a kept
    // RAND are fed though no edge leads to them from A1; so is INDIRECT,
    // computed since specs/0069 P3 (it was kept before).
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"A5\"><f>OFFSET(G2,0,0)*2</f><v>20</v></c>\
         <c r=\"B5\"><f>TODAY()</f><v>1</v></c>\
         <c r=\"C5\"><f>SUM(G2:INDEX(G2:G4,2))</f><v>30</v></c>\
         <c r=\"D5\"><f>1+</f><v>1</v></c>\
         <c r=\"E5\"><f>INDIRECT(\"G2\")</f><v>10</v></c>\
         <c r=\"F5\"><f>NOPE(G2)</f><v>10</v></c>\
         <c r=\"G5\"><f>G2+1</f><v>11</v></c>\
         <c r=\"H5\"><f>RAND()*0+G2</f><v>10</v></c>\
         </row>",
        false,
    );
    let today = DateTime {
        year: 2026,
        month: 12,
        day: 13,
        hour: 9,
        minute: 30,
        second: 0,
        millisecond: 0,
    };
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], Some(today));
    let w = written(&report);
    assert_eq!(report.fed, 10);
    assert_eq!(w["A5"], Written::Number(20.0));
    assert_eq!(w["E5"], Written::Number(10.0));
    // 2026-12-13 in the 1900 system, the time of day dropped.
    assert_eq!(w["B5"], Written::Number(46369.0));
    assert_eq!(w["C5"], Written::Number(30.0));
    assert_eq!(
        kept(&report),
        BTreeMap::from([
            ("D5".to_string(), Class::Kept("unparsed")),
            ("H5".to_string(), Class::Kept("other_function")),
        ])
    );
    // A kept formula that parses and calls no such function, and a formula
    // that reads no edited cell, are not fed.
    assert!(!w.contains_key("F5") && !w.contains_key("G5"));
    assert_eq!(report.flag, Flag::Set { not_computed: 2 });
    assert!(full_calc(&output));
    assert_untouched(&input, &output, &[SHEET, WORKBOOK], &[]);
    // With no date, TODAY is refused.
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(report.fed, 10);
    assert_eq!(
        kept(&report),
        BTreeMap::from([
            ("B5".to_string(), Class::Refused(Refused::TodayNotGiven)),
            ("D5".to_string(), Class::Kept("unparsed")),
            ("H5".to_string(), Class::Kept("other_function")),
        ])
    );
    assert!(!written(&report).contains_key("B5"));
    assert_eq!(report.flag, Flag::Set { not_computed: 3 });
    assert_untouched(&input, &output, &[SHEET, WORKBOOK], &[]);
}

#[test]
fn a_new_formula_drops_the_chain_and_not_the_flag() {
    // Ruling N 4: a new formula among the edits; its value written.
    let input = fixture("", true);
    let edits = [
        edit("A1", To::Number(4.0)),
        edit("C6", To::Formula("B1*2".to_string())),
    ];
    let (report, output) = recalculated(&input, &edits, None);
    let w = written(&report);
    assert_eq!(w["C6"], Written::Number(24.0));
    assert_eq!(w["B1"], Written::Number(12.0));
    assert_eq!(report.fed, 5);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    assert!(sheet_text(&output).contains("<c r=\"C6\"><f>B1*2</f><v>24</v></c>"));
    // The chain's three places change and nothing else.
    assert_untouched(&input, &output, &[SHEET, RELS, TYPES], &[CHAIN]);
    assert!(!full_calc(&output));
}

#[test]
fn a_formula_replaced_by_a_value_drops_the_chain_and_not_the_flag() {
    let input = fixture("", true);
    let (report, output) = recalculated(&input, &[edit("B1", To::Number(100.0))], None);
    let w = written(&report);
    assert_eq!(
        w,
        BTreeMap::from([("C1".to_string(), Written::Number(101.0))])
    );
    assert_eq!(report.fed, 1);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    let read = cells(&output);
    assert_eq!(read["B1"], (Some("100".to_string()), None));
    assert_untouched(&input, &output, &[SHEET, RELS, TYPES], &[CHAIN]);
    assert!(!full_calc(&output));
}

#[test]
fn a_new_formula_not_computed_is_written_without_a_value_and_sets_the_flag() {
    let input = fixture("", true);
    let (report, output) = recalculated(
        &input,
        &[edit("C6", To::Formula("NOPE(1)".to_string()))],
        None,
    );
    assert_eq!(
        kept(&report),
        BTreeMap::from([("C6".to_string(), Class::Kept("other_function"))])
    );
    assert_eq!(report.fed, 1);
    assert!(report.written.is_empty());
    assert_eq!(report.flag, Flag::Set { not_computed: 1 });
    assert!(sheet_text(&output).contains("<c r=\"C6\"><f>NOPE(1)</f></c>"));
    assert!(full_calc(&output));
    assert_untouched(&input, &output, &[SHEET, RELS, TYPES, WORKBOOK], &[CHAIN]);
}

#[test]
fn a_number_reads_back_as_the_double_computed() {
    let input = fixture(
        "<row r=\"5\"><c r=\"A5\"><f>A1/10+0.2</f><v>0.4</v></c></row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(1.0))], None);
    let w = written(&report);
    assert_eq!(w["A5"], Written::Number(0.1 + 0.2));
    assert_eq!(report.fed, 5);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    assert_untouched(&input, &output, &[SHEET], &[]);
    let text = cells(&output)["A5"].0.clone().expect("a value");
    assert_eq!(text, "0.30000000000000004");
    assert_eq!(text.parse::<f64>().ok(), Some(0.1 + 0.2));
}

#[test]
fn an_edit_of_a_cell_in_a_shared_formula_or_of_no_sheet_records_nothing() {
    // The call fails, so there is no report: the errors are asserted, and
    // the write gives the input's entries.
    let input = fixture("", false);
    let mut package = Package::open(Cursor::new(input.clone())).expect("opens");
    let error = recalculate(&mut package, &[edit("H3", To::Number(1.0))], None).unwrap_err();
    assert!(matches!(error, Error::InFormulaGroup(ref cell) if cell.cell == at("H3")));
    let error = recalculate(
        &mut package,
        &[Edit {
            sheet: "Other".to_string(),
            cell: at("A1"),
            to: To::Number(1.0),
        }],
        None,
    )
    .unwrap_err();
    assert!(matches!(error, Error::NoSuchSheet(_)));
    let mut out = Vec::new();
    package.write_to(&mut out).expect("written");
    assert_eq!(entries(&out), entries(&input));
}

#[test]
fn a_text_value_and_a_text_result() {
    let input = fixture(
        "<row r=\"5\"><c r=\"A5\" t=\"str\"><f>A1&amp;\"!\"</f><v>2!</v></c></row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Text("a<".to_string()))], None);
    assert_eq!(written(&report)["A5"], Written::Text("a<!".to_string()));
    let text = sheet_text(&output);
    assert!(text.contains("<c r=\"A5\" t=\"str\"><f>A1&amp;\"!\"</f><v>a&lt;!</v></c>"));
    // B1 reads A1 times 3: a text gives #VALUE!.
    let value = Written::Error("#VALUE!".to_string());
    assert_eq!(
        written(&report),
        BTreeMap::from([
            ("A5".to_string(), Written::Text("a<!".to_string())),
            ("B1".to_string(), value.clone()),
            ("C1".to_string(), value.clone()),
            ("D1".to_string(), value.clone()),
            ("H2".to_string(), value),
        ])
    );
    assert_eq!(report.fed, 5);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    assert_untouched(&input, &output, &[SHEET], &[]);
}

#[test]
fn a_formula_replaced_by_a_new_formula() {
    let input = fixture("", true);
    let (report, output) =
        recalculated(&input, &[edit("B1", To::Formula("A1*5".to_string()))], None);
    assert_eq!(
        written(&report),
        BTreeMap::from([
            ("B1".to_string(), Written::Number(10.0)),
            ("C1".to_string(), Written::Number(11.0)),
        ])
    );
    assert_eq!(report.fed, 2);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    assert!(sheet_text(&output).contains("<c r=\"B1\"><f>A1*5</f><v>10</v></c>"));
    assert_untouched(&input, &output, &[SHEET, RELS, TYPES], &[CHAIN]);
    assert!(!full_calc(&output));
}

#[test]
fn a_name_whose_text_calls_offset_feeds_its_reader_by_every_edit() {
    // Ruling O 3: Shift reaches A1 through OFFSET, so no edge leads from A1
    // to the reader.
    let input = fixture_with(
        "<row r=\"7\"><c r=\"C7\"><f>Shift*2</f><v>4</v></c></row>",
        false,
        &[("Shift", "OFFSET(Sheet1!$A$1,0,0)")],
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(written(&report)["C7"], Written::Number(8.0));
    assert_eq!(report.fed, 5);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    assert!(sheet_text(&output).contains("<c r=\"C7\"><f>Shift*2</f><v>8</v></c>"));
    assert_untouched(&input, &output, &[SHEET], &[]);
}

#[test]
fn a_name_inside_a_name_is_looked_into() {
    let input = fixture_with(
        "<row r=\"7\"><c r=\"C7\"><f>Outer+1</f><v>3</v></c></row>",
        false,
        &[("Outer", "Inner*1"), ("Inner", "OFFSET(Sheet1!$A$1,0,0)")],
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(written(&report)["C7"], Written::Number(5.0));
    assert_eq!(report.fed, 5);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    assert!(sheet_text(&output).contains("<c r=\"C7\"><f>Outer+1</f><v>5</v></c>"));
    assert_untouched(&input, &output, &[SHEET], &[]);
}

#[test]
fn a_name_whose_text_does_not_parse_feeds_its_reader_which_is_not_written() {
    let input = fixture_with(
        "<row r=\"7\"><c r=\"C7\"><f>Broken+1</f><v>3</v></c></row>",
        false,
        &[("Broken", "1+")],
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert!(!written(&report).contains_key("C7"));
    assert_eq!(
        kept(&report),
        BTreeMap::from([("C7".to_string(), Class::Refused(Refused::Name))])
    );
    assert_eq!(report.fed, 5);
    assert_eq!(report.flag, Flag::Set { not_computed: 1 });
    assert!(full_calc(&output));
    assert!(sheet_text(&output).contains("<c r=\"C7\"><f>Broken+1</f><v>3</v></c>"));
    assert_untouched(&input, &output, &[SHEET, WORKBOOK], &[]);
}

#[test]
fn a_reader_of_a_cell_an_array_formula_fills_is_stale_when_the_edit_reaches_it() {
    // Ruling O 4: J7:L7 is filled by the array formula at J7, which reads
    // A1; M7 reads K7 by an edge and N7 through OFFSET, with no edge.
    let input = fixture(
        "<row r=\"7\">\
         <c r=\"J7\"><f t=\"array\" ref=\"J7:L7\">A1*{1,2,3}</f><v>2</v></c>\
         <c r=\"K7\"><v>4</v></c><c r=\"L7\"><v>6</v></c>\
         <c r=\"M7\"><f>K7+1</f><v>5</v></c>\
         <c r=\"N7\"><f>OFFSET(J7,0,1)+1</f><v>5</v></c>\
         <c r=\"O7\"><f>M7*2</f><v>10</v></c>\
         </row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    let k = kept(&report);
    assert_eq!(k["J7"], Class::Kept("array"));
    assert_eq!(k["M7"], Class::Stale);
    assert_eq!(k["N7"], Class::Stale);
    assert_eq!(k["O7"], Class::Stale);
    let w = written(&report);
    for a1 in ["J7", "K7", "L7", "M7", "N7", "O7"] {
        assert!(!w.contains_key(a1), "{a1}");
    }
    assert_eq!(w["B1"], Written::Number(12.0));
    assert_eq!(k.len(), 4);
    assert_eq!(report.fed, 8);
    assert_eq!(report.flag, Flag::Set { not_computed: 4 });
    assert!(full_calc(&output));
    assert_untouched(&input, &output, &[SHEET, WORKBOOK], &[]);
    let read = cells(&output);
    assert_eq!(read["M7"].0.as_deref(), Some("5"));
    // An edit the array does not read leaves its readers alone.
    let (report, output) = recalculated(&input, &[edit("A2", To::Number(1.0))], None);
    assert!(report.kept.is_empty());
    // N7 calls OFFSET, so every edit feeds it: it reads K7 as cached.
    assert_eq!(
        written(&report),
        BTreeMap::from([
            ("H3".to_string(), Written::Number(11.0)),
            ("N7".to_string(), Written::Number(5.0)),
        ])
    );
    assert_eq!(report.fed, 2);
    assert_eq!(report.flag, Flag::Untouched);
    assert_untouched(&input, &output, &[SHEET], &[]);
}

#[test]
fn an_array_formula_whose_range_cannot_be_read_makes_its_sheet_stale() {
    // The array is written with a range, which the fixture's table edit
    // needs, then its `ref` is taken out of the finished workbook.
    let made = fixture(
        "<row r=\"7\"><c r=\"J7\"><f t=\"array\" ref=\"J7:J7\">A2*2</f><v>10</v></c></row>",
        false,
    );
    let text = sheet_text(&made).replace(" ref=\"J7:J7\"", "");
    assert!(text.contains("<c r=\"J7\"><f t=\"array\">A2*2</f><v>10</v></c>"));
    let mut package = Package::open(Cursor::new(made)).expect("it opens");
    package.replace_part(SHEET, emend::replacement_from_reader(Cursor::new(text)));
    let mut input = Vec::new();
    package.write_to(&mut input).expect("written");
    let mut package = Package::open(Cursor::new(input)).expect("it opens");
    let report =
        recalculate(&mut package, &[edit("A1", To::Number(4.0))], None).expect("recalculated");
    assert!(report.written.is_empty());
    let k = kept(&report);
    assert_eq!(k["J7"], Class::Kept("array"));
    for a1 in ["B1", "C1", "D1", "E2", "H2", "H3", "Z1"] {
        assert_eq!(k[a1], Class::Stale, "{a1}");
    }
    assert_eq!(k.len(), 8);
    assert_eq!(report.fed, 8);
    assert_eq!(report.flag, Flag::Set { not_computed: 8 });
    // emend itself refuses an edit to a sheet holding an array formula
    // whose range it cannot read: the write fails, with this error.
    let mut out = Vec::new();
    let error = package.write_to(&mut out).unwrap_err();
    assert_eq!(
        error.to_string(),
        emend::Error::Package("a cell in a shared, array or data table formula cannot be edited")
            .to_string()
    );
}

#[test]
fn offset_reaching_a_formula_the_edit_does_not_feed_reads_its_cached_value() {
    // Ruling O 5: A8 is fed by every edit (OFFSET); B9, after it in the
    // order, is fed by none and reads as cached.
    let input = fixture(
        "<row r=\"8\"><c r=\"A8\"><f>OFFSET(B9,0,0)+0</f><v>0</v></c></row>\
         <row r=\"9\"><c r=\"B9\"><f>1+1</f><v>99</v></c></row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(written(&report)["A8"], Written::Number(99.0));
    assert!(!written(&report).contains_key("B9"));
    assert_eq!(report.fed, 5);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    assert_untouched(&input, &output, &[SHEET], &[]);
}

#[test]
fn a_filled_cell_the_edits_do_not_reach_reads_as_cached_in_any_order() {
    // Ruling P 3: J8:L8 is filled by the array formula at J8, which reads
    // A1; the edit is A2, which it does not read. A6 and A9 read K8 through
    // OFFSET, so every edit feeds them, one before the array in the order
    // and one after.
    let input = fixture(
        "<row r=\"6\"><c r=\"A6\"><f>OFFSET(K8,0,0)+1</f><v>0</v></c></row>\
         <row r=\"8\">\
         <c r=\"J8\"><f t=\"array\" ref=\"J8:L8\">A1*{1,2,3}</f><v>2</v></c>\
         <c r=\"K8\"><v>4</v></c><c r=\"L8\"><v>6</v></c>\
         </row>\
         <row r=\"9\"><c r=\"A9\"><f>OFFSET(K8,0,0)+2</f><v>0</v></c></row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A2", To::Number(1.0))], None);
    assert_eq!(
        written(&report),
        BTreeMap::from([
            ("A6".to_string(), Written::Number(5.0)),
            ("A9".to_string(), Written::Number(6.0)),
            ("H3".to_string(), Written::Number(11.0)),
        ])
    );
    assert_eq!(report.fed, 3);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    assert_untouched(&input, &output, &[SHEET], &[]);
}

#[test]
fn the_cells_filled_in_a_workbook_are_bounded_together() {
    // Ruling P 3: two array formulas of three cells each, under a bound of
    // five cells for the workbook: the first is read, the second is read
    // as a range that cannot be read, and its sheet is stale. Under a bound
    // of six both are read.
    let input = fixture(
        "<row r=\"7\">\
         <c r=\"J7\"><f t=\"array\" ref=\"J7:L7\">A2*{1,2,3}</f><v>5</v></c>\
         <c r=\"K7\"><v>10</v></c><c r=\"L7\"><v>15</v></c>\
         </row>\
         <row r=\"8\">\
         <c r=\"J8\"><f t=\"array\" ref=\"J8:L8\">A2*{4,5,6}</f><v>20</v></c>\
         <c r=\"K8\"><v>25</v></c><c r=\"L8\"><v>30</v></c>\
         </row>",
        false,
    );
    let edits = [edit("A1", To::Number(4.0))];
    let mut package = Package::open(Cursor::new(input.clone())).expect("it opens");
    let report = recalculate_capped(&mut package, &edits, None, 6).expect("recalculated");
    assert_eq!(report.fed, 4);
    assert_eq!(report.written.len(), 4);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    let mut package = Package::open(Cursor::new(input)).expect("it opens");
    let report = recalculate_capped(&mut package, &edits, None, 5).expect("recalculated");
    assert!(report.written.is_empty());
    let k = kept(&report);
    assert_eq!(k["J7"], Class::Kept("array"));
    assert_eq!(k["J8"], Class::Kept("array"));
    for a1 in ["B1", "C1", "D1", "E2", "H2", "H3", "Z1"] {
        assert_eq!(k[a1], Class::Stale, "{a1}");
    }
    assert_eq!(k.len(), 9);
    assert_eq!(report.fed, 9);
    assert_eq!(report.flag, Flag::Set { not_computed: 9 });
}

#[test]
fn a_data_table_and_an_array_without_text_are_reported_by_their_kind() {
    // Ruling Q 1: a data table, as Excel writes one, has no formula text;
    // it is fed by every edit, reported as a data table, and sets the flag.
    // An array formula without text is reported as an array.
    let input = fixture(
        "<row r=\"7\">\
         <c r=\"J7\"><f t=\"dataTable\" ref=\"J7:K7\" dt2D=\"0\" dtr=\"0\" r1=\"R1\"/><v>1</v></c>\
         <c r=\"K7\"><v>2</v></c>\
         <c r=\"M7\"><f>K7+1</f><v>3</v></c>\
         </row>\
         <row r=\"8\"><c r=\"J8\"><f t=\"array\" ref=\"J8:J8\"/><v>4</v></c></row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A2", To::Number(1.0))], None);
    assert_eq!(
        kept(&report),
        BTreeMap::from([
            ("J7".to_string(), Class::Kept("data_table")),
            ("J8".to_string(), Class::Kept("array")),
            ("M7".to_string(), Class::Stale),
        ])
    );
    assert_eq!(
        written(&report),
        BTreeMap::from([("H3".to_string(), Written::Number(11.0))])
    );
    assert_eq!(report.fed, 4);
    assert_eq!(report.flag, Flag::Set { not_computed: 3 });
    assert!(full_calc(&output));
    assert_untouched(&input, &output, &[SHEET, WORKBOOK], &[]);
}

#[test]
fn a_new_formula_without_a_chain_changes_the_sheet_alone() {
    // Ruling Q 4: no chain to drop and no flag to set.
    let input = fixture("", false);
    let edits = [
        edit("A1", To::Number(4.0)),
        edit("C6", To::Formula("B1*2".to_string())),
    ];
    let (report, output) = recalculated(&input, &edits, None);
    let w = written(&report);
    assert_eq!(w["C6"], Written::Number(24.0));
    assert_eq!(report.fed, 5);
    assert!(report.kept.is_empty());
    assert_eq!(report.flag, Flag::Untouched);
    assert!(sheet_text(&output).contains("<c r=\"C6\"><f>B1*2</f><v>24</v></c>"));
    assert_untouched(&input, &output, &[SHEET], &[]);
    assert!(!full_calc(&output));
}

#[test]
fn a_computed_value_the_format_cannot_carry_is_not_written() {
    // Ruling Q 5: Q5's cached text holds U+0001, so B5's result does too;
    // B5 is kept, its reader C5 is stale, the flag is set, and the write
    // does not fail.
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"B5\" t=\"str\"><f>Q5&amp;A1</f><v>x</v></c>\
         <c r=\"C5\" t=\"str\"><f>B5&amp;\"!\"</f><v>x!</v></c>\
         <c r=\"Q5\" t=\"inlineStr\"><is><t>a&#1;</t></is></c>\
         </row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(
        kept(&report),
        BTreeMap::from([
            ("B5".to_string(), Class::Unwritable),
            ("C5".to_string(), Class::Stale),
        ])
    );
    assert_eq!(report.written.len(), 4);
    assert_eq!(report.fed, 6);
    assert_eq!(report.flag, Flag::Set { not_computed: 2 });
    assert!(full_calc(&output));
    let text = sheet_text(&output);
    assert!(text.contains("<c r=\"B5\" t=\"str\"><f>Q5&amp;A1</f><v>x</v></c>"));
    assert!(text.contains("<c r=\"C5\" t=\"str\"><f>B5&amp;\"!\"</f><v>x!</v></c>"));
    assert_untouched(&input, &output, &[SHEET, WORKBOOK], &[]);
}

#[test]
fn a_formula_of_specs_0068_p1_is_fed_by_the_cell_it_reads() {
    // specs/0068 ruling A 7: the graph is unchanged; ISBLANK, COUNTBLANK
    // and OR take their precedents as every function does.
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"B5\" t=\"b\"><f>ISBLANK(J5)</f><v>1</v></c>\
         <c r=\"C5\"><f>COUNTBLANK(J5:K5)</f><v>2</v></c>\
         <c r=\"D5\" t=\"b\"><f>OR(J5&gt;0)</f><v>0</v></c>\
         </row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("J5", To::Number(3.0))], None);
    let w = written(&report);
    assert_eq!(w["B5"], Written::Boolean(false));
    assert_eq!(w["C5"], Written::Number(1.0));
    assert_eq!(w["D5"], Written::Boolean(true));
    assert_eq!(w.len(), 3);
    assert!(report.kept.is_empty());
    assert_untouched(&input, &output, &[SHEET], &[]);
}

#[test]
fn a_formula_calling_now_is_fed_by_every_edit() {
    // specs/0069 ruling D 1: NOW leaves the kept list and joins TODAY's.
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"B5\"><f>INT(NOW())-TODAY()</f><v>1</v></c>\
         <c r=\"C5\"><f>HOUR(NOW())</f><v>1</v></c>\
         </row>",
        false,
    );
    let now = DateTime {
        year: 2026,
        month: 12,
        day: 13,
        hour: 9,
        minute: 30,
        second: 0,
        millisecond: 0,
    };
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], Some(now));
    let w = written(&report);
    assert_eq!(w["B5"], Written::Number(0.0));
    assert_eq!(w["C5"], Written::Number(9.0));
    assert!(report.kept.is_empty());
    assert_untouched(&input, &output, &[SHEET, WORKBOOK], &[]);
    // With no date and time, NOW is refused.
    let (report, _) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(
        kept(&report),
        BTreeMap::from([
            ("B5".to_string(), Class::Refused(Refused::TodayNotGiven)),
            ("C5".to_string(), Class::Refused(Refused::TodayNotGiven)),
        ])
    );
    assert!(!READS_OUTSIDE.contains(&"NOW") && RECALCULATED.contains(&"NOW"));
}

#[test]
fn a_formula_calling_indirect_is_fed_by_every_edit() {
    // specs/0069 ruling G 5: INDIRECT leaves the kept list and joins
    // OFFSET's. J5 reads A1 through INDIRECT, with no edge; K5 reads C1, a
    // formula the edit feeds, the same way.
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"J5\"><f>INDIRECT(\"A1\")*2</f><v>4</v></c>\
         <c r=\"K5\"><f>INDIRECT(\"C1\")+0</f><v>7</v></c>\
         </row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    let w = written(&report);
    assert_eq!(w["J5"], Written::Number(8.0));
    assert!(!READS_OUTSIDE.contains(&"INDIRECT") && RECALCULATED.contains(&"INDIRECT"));
    // K5 is computed from C1's new value, not C1's cached 7. The order of
    // the components is fixed by a rule (graph.rs, `components`: Tarjan's
    // walk over the nodes in the workbook's order, each component after
    // those it reads), and C1's component comes before K5's, which has no
    // edge (specs/0069 ruling I 1).
    assert_eq!(w["K5"], Written::Number(13.0));
    assert!(!kept(&report).contains_key("K5"));
    assert_untouched(&input, &output, &[SHEET, WORKBOOK], &[]);
}

#[test]
fn a_0_with_a_sign_is_written_as_0() {
    // specs/0076 ruling Q 11: A1 is 0 after the edit. K5's cached value is a 0
    // with a sign already.
    let input = fixture(
        "<row r=\"5\"><c r=\"J5\"><f>PRODUCT(-1,A1)</f><v>5</v></c>\
         <c r=\"K5\"><f>-A1</f><v>-0</v></c><c r=\"L5\"><f>J5+0</f><v>5</v></c></row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(0.0))], None);
    for cell in ["J5", "K5", "L5"] {
        let Written::Number(n) = written(&report)[cell] else {
            panic!("{cell}");
        };
        assert_eq!(n.to_bits(), 0, "{cell}");
    }
    let sheet = String::from_utf8(entries(&output)[SHEET].clone()).expect("UTF-8");
    assert!(sheet.contains("<f>PRODUCT(-1,A1)</f><v>0</v>"), "{sheet}");
    assert!(!sheet.contains("<v>-0</v>"), "{sheet}");
}

#[test]
fn a_formula_calling_indirect_in_the_r1c1_style_is_fed_by_every_edit() {
    // specs/0076, "The limits (P4)": J5 reads A1 by its place, K5 by steps
    // from its own cell, L5 reads K5's new value, M5 the whole of row 1 cut to
    // one column.
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"J5\"><f>INDIRECT(\"R1C1\",FALSE)*2</f><v>4</v></c>\
         <c r=\"K5\"><f>INDIRECT(\"R[-4]C[-10]\",FALSE)+1</f><v>3</v></c>\
         <c r=\"L5\"><f>INDIRECT(\"RC[-1]\",FALSE)+K5</f><v>6</v></c>\
         <c r=\"M5\"><f>INDIRECT(\"Sheet1!R1C1\",)</f><v>2</v></c>\
         </row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    let w = written(&report);
    for (cell, want) in [("J5", 8.0), ("K5", 5.0), ("L5", 10.0), ("M5", 4.0)] {
        assert_eq!(w[cell], Written::Number(want), "{cell}");
    }
    assert_untouched(&input, &output, &[SHEET, WORKBOOK], &[]);
}

#[test]
fn indirect_reads_the_sheets_the_workbook_holds() {
    // specs/0076 ruling N 3: B1's text is edited to a sheet the workbook has,
    // one it has not, another workbook, and a sheet that is no worksheet.
    for (text, want) in [
        ("Sheet1!A1", Some(Written::Number(2.0))),
        ("sheet1!A1", Some(Written::Number(2.0))),
        ("Gone!A1", Some(Written::Error("#REF!".to_string()))),
        ("[1]Sheet1!A1", Some(Written::Error("#REF!".to_string()))),
        ("Graph!A1", None),
        ("GRAPH!A1", None),
    ] {
        let input = with_chart_sheet(&fixture(
            "<row r=\"5\"><c r=\"J5\"><f>INDIRECT(K5)</f><v>0</v></c>\
             <c r=\"K5\" t=\"inlineStr\"><is><t>A1</t></is></c></row>",
            false,
        ));
        let (report, _) = recalculated(&input, &[edit("K5", To::Text(text.to_string()))], None);
        assert_eq!(written(&report).get("J5").cloned(), want, "{text}");
        if want.is_none() {
            assert_eq!(kept(&report)["J5"], Class::Refused(Refused::CellRefused));
        }
    }
}

#[test]
fn a_cycle_through_indirect_is_left() {
    // J5 reads itself through INDIRECT: no edge shows it, it waits on
    // itself in its own component, is left and refused as a cycle. K5
    // reads L5 through INDIRECT and L5 reads K5 by an edge: the graph puts
    // K5's component first, so K5 reads L5 before it is computed and is
    // refused (`order`), and L5, reading a refused cell, is stale. Neither
    // is computed from a cached value.
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"J5\"><f>INDIRECT(\"J5\")+A1</f><v>0</v></c>\
         <c r=\"K5\"><f>INDIRECT(\"L5\")+A1</f><v>0</v></c>\
         <c r=\"L5\"><f>K5+1</f><v>0</v></c>\
         </row>",
        false,
    );
    let (report, _) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    let k = kept(&report);
    assert_eq!(k["J5"], Class::Refused(Refused::Cycle));
    assert_eq!(k["K5"], Class::Refused(Refused::CellRefused));
    assert_eq!(k["L5"], Class::Stale);
    let w = written(&report);
    for a1 in ["J5", "K5", "L5"] {
        assert!(!w.contains_key(a1), "{a1}");
    }
    assert_eq!(report.flag, Flag::Set { not_computed: 3 });
}

#[test]
fn indirect_reading_a_later_component_is_refused_as_order() {
    // M5 reads N5 through INDIRECT; N5 is fed by A1 and found after M5,
    // so M5 reads it before it is computed: refused, as OFFSET's read is.
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"M5\"><f>INDIRECT(\"N5\")+1</f><v>0</v></c>\
         <c r=\"N5\"><f>A1*3</f><v>6</v></c>\
         </row>",
        false,
    );
    let (report, _) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(written(&report)["N5"], Written::Number(12.0));
    assert_eq!(kept(&report)["M5"], Class::Refused(Refused::CellRefused));
}

#[test]
fn a_cell_with_a_style_alone_keeps_its_row_in_use_for_a_database() {
    // specs/0071 rulings K 13, L 9 and M 1. The records of F1:G1000 end at
    // the sheet's last row in use, 5 without A9 and 9 with it, a cell with
    // a style and no value; T1:T2 is empty, so every record passes.
    for (styled, records) in [("", 4.0), ("<row r=\"9\"><c r=\"A9\" s=\"0\"/></row>", 8.0)] {
        let input = fixture(
            &format!(
                "<row r=\"5\"><c r=\"J5\"><f>DCOUNT(F1:G1000,,T1:T2)+A1*0</f><v>0</v></c></row>{styled}"
            ),
            false,
        );
        let (report, _) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
        assert_eq!(written(&report)["J5"], Written::Number(records), "{styled}");
    }
}

#[test]
fn a_newer_function_is_known_by_its_stored_name_alone() {
    // specs/0074 ruling A: the other form of each of the 31, and a prefix on
    // a name of the standard's list, are kept as `other_function`; no stored
    // form is. Each reads A1.
    use crate::eval::functions::tests::{STORED, other_form};
    let mut formulas: Vec<(String, Class)> = Vec::new();
    for name in STORED {
        formulas.push((other_form(name), Class::Kept("other_function")));
    }
    formulas.push(("_xlfn.SUM".into(), Class::Kept("other_function")));
    formulas.push(("_xlfn._xlws.SORT".into(), Class::Kept("other_function")));
    let rows: String = formulas
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let r = i + 5;
            format!("<row r=\"{r}\"><c r=\"A{r}\"><f>{name}(A1)</f><v>7</v></c></row>")
        })
        .collect();
    let input = fixture(&rows, false);
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    let expected: BTreeMap<String, Class> = formulas
        .iter()
        .enumerate()
        .map(|(i, (_, class))| (format!("A{}", i + 5), *class))
        .collect();
    assert_eq!(expected.len(), 33);
    assert_eq!(kept(&report), expected);
    assert_eq!(report.flag, Flag::Set { not_computed: 33 });
    // Each keeps its cached value.
    let read = cells(&output);
    for a1 in expected.keys() {
        assert_eq!(read[a1].0.as_deref(), Some("7"), "{a1}");
    }
    let rows: String = (5..)
        .zip(STORED)
        .map(|(r, name)| format!("<row r=\"{r}\"><c r=\"A{r}\"><f>{name}(A1)</f></c></row>"))
        .collect();
    let (report, _) = recalculated(&fixture(&rows, false), &[edit("A1", To::Number(4.0))], None);
    // Computed, or refused for its count of arguments; UNICHAR(4) alone is
    // computed and cannot be written.
    let mut unwritable = 0;
    for class in kept(&report).values() {
        match class {
            Class::Unwritable => unwritable += 1,
            class => assert_eq!(*class, Class::Refused(Refused::ArgumentCount)),
        }
    }
    assert_eq!(unwritable, 1);
}

#[test]
fn a_prefixed_volatile_function_is_fed_by_every_edit() {
    // `RANDARRAY` is stored with the prefix, and the list of the functions
    // that read outside their arguments names it bare (specs/0074 ruling
    // A 6), in a formula and in a name's text.
    let input = fixture_with(
        "<row r=\"5\">\
         <c r=\"A5\"><f>_xlfn.RANDARRAY()*0+G2</f><v>10</v></c>\
         <c r=\"B5\"><f>Noise+G2</f><v>10</v></c>\
         <c r=\"C5\"><f>_xlfn.NOPE()*0+G2</f><v>10</v></c>\
         </row>",
        false,
        &[("Noise", "_xlfn.RANDARRAY()*0")],
    );
    let (report, _) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    let kept = kept(&report);
    assert_eq!(kept["A5"], Class::Kept("other_function"));
    assert!(kept.contains_key("B5"));
    assert!(!kept.contains_key("C5"));
    assert_eq!(kept.len(), 2);
}

#[test]
fn an_outer_subtotal_skips_a_cell_that_calls_a_prefixed_subtotal() {
    // specs/0074 ruling D 1: `_xlfn.SUBTOTAL` is kept as `other_function`,
    // and its cell is marked as one that holds a SUBTOTAL, as before the
    // names were read whole. T6 is not fed: its cached 100 would be counted.
    for (inner, sum) in [
        ("_xlfn.SUBTOTAL(9,V5:V6)", 3.0),
        ("SUBTOTAL(9,V5:V6)", 3.0),
        ("_xlfn.SUM(V5:V6)", 103.0),
    ] {
        let input = fixture(
            &format!(
                "<row r=\"5\"><c r=\"T5\"><v>7</v></c>\
                 <c r=\"U5\"><f>SUBTOTAL(9,T5:T7)</f><v>0</v></c></row>\
                 <row r=\"6\"><c r=\"T6\"><f>{inner}</f><v>100</v></c></row>\
                 <row r=\"7\"><c r=\"T7\"><v>2</v></c></row>"
            ),
            false,
        );
        let (report, _) = recalculated(&input, &[edit("T5", To::Number(1.0))], None);
        assert_eq!(
            written(&report),
            BTreeMap::from([("U5".to_string(), Written::Number(sum))]),
            "{inner}"
        );
        assert!(report.kept.is_empty(), "{inner}");
    }
}

#[test]
fn a_name_in_a_branch_not_taken_is_kept_unless_the_set_or_newer_has_it() {
    // specs/0074 ruling F: whether a formula is kept is asked before it is
    // evaluated, of every name in the formula's own text; the text of a
    // defined name it reads is not looked into (ruling G 2, the test
    // below). One of the 31 in its stored form passes, so a branch that is
    // not taken does not refuse it; a prefixed name of the standard's list
    // and a newer name written bare are kept wherever they stand in that
    // text. Each formula is the one added to its workbook, and the others
    // the edit feeds are computed, so the flag is its own.
    for (call, computed) in [
        ("_xlfn.IFS(TRUE,2)", true),
        ("_xlfn.DAYS(2,1)", true),
        ("_xlfn.SUM(1)", false),
        ("IFS(TRUE,2)", false),
    ] {
        for formula in [
            format!("IF(A1=4,A1,{call})"),
            format!("IFERROR(A1,{call})"),
            format!("CHOOSE(1,A1,{call})"),
            // P2's three.
            format!("_xlfn.IFS(A1=4,A1,TRUE,{call})"),
            format!("_xlfn.IFNA(A1,{call})"),
            format!("_xlfn.SWITCH(A1,4,A1,{call})"),
        ] {
            let input = fixture(
                &format!("<row r=\"5\"><c r=\"A5\"><f>{formula}</f><v>77</v></c></row>"),
                false,
            );
            let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
            let read = cells(&output)["A5"].0.clone();
            if computed {
                assert_eq!(written(&report)["A5"], Written::Number(4.0), "{formula}");
                assert_eq!(kept(&report), BTreeMap::new(), "{formula}");
                assert_eq!(read.as_deref(), Some("4"), "{formula}");
            } else {
                assert!(!written(&report).contains_key("A5"), "{formula}");
                assert_eq!(
                    kept(&report),
                    BTreeMap::from([("A5".to_string(), Class::Kept("other_function"))]),
                    "{formula}"
                );
                assert_eq!(report.flag, Flag::Set { not_computed: 1 }, "{formula}");
                assert_eq!(read.as_deref(), Some("77"), "{formula}");
            }
            assert_eq!(full_calc(&output), !computed, "{formula}");
        }
    }
}

#[test]
fn a_prefixed_name_in_a_defined_names_text_is_refused_where_it_is_reached() {
    // specs/0074 ruling G 2: `Pre` is `_xlfn.SUM(1)`. Whether a formula is
    // kept is asked of its own text, so one that reads the name is
    // evaluated: refused where it reaches the call, written where not.
    for (formula, computed) in [
        ("Pre+A1", false),
        ("IF(A1=4,Pre,A1)", false),
        ("IF(A1=4,A1,Pre)", true),
    ] {
        let input = fixture_with(
            &format!("<row r=\"5\"><c r=\"A5\"><f>{formula}</f><v>77</v></c></row>"),
            false,
            &[("Pre", "_xlfn.SUM(1)")],
        );
        let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
        let read = cells(&output)["A5"].0.clone();
        if computed {
            assert_eq!(written(&report)["A5"], Written::Number(4.0), "{formula}");
            assert_eq!(kept(&report), BTreeMap::new(), "{formula}");
            assert_eq!(read.as_deref(), Some("4"), "{formula}");
        } else {
            assert_eq!(
                kept(&report),
                BTreeMap::from([("A5".to_string(), Class::Refused(Refused::Function))]),
                "{formula}"
            );
            assert_eq!(read.as_deref(), Some("77"), "{formula}");
        }
        assert_eq!(full_calc(&output), !computed, "{formula}");
    }
}

#[test]
fn the_fourteen_are_computed_in_their_stored_form_and_kept_bare() {
    // specs/0074 P2: each reads A1, edited to 4, F2:F4 = 1, 2, 3 and
    // G2:G4 = 10, 20, 30.
    let n = Written::Number;
    let t = |s: &str| Written::Text(s.into());
    let calls = [
        ("IFS(A1=2,1,A1=4,2)", n(2.0)),
        ("IFNA(A1,1)", n(4.0)),
        ("XOR(A1=4,FALSE)", Written::Boolean(true)),
        ("SWITCH(A1,4,\"four\",\"other\")", t("four")),
        ("CONCAT(A1,F2:F4)", t("4123")),
        ("TEXTJOIN(\"-\",TRUE,A1,F2:F4)", t("4-1-2-3")),
        ("NUMBERVALUE(A1&\",5\",\",\",\".\")", n(4.5)),
        ("UNICHAR(A1+61)", t("A")),
        ("UNICODE(A1)", n(52.0)),
        ("MAXIFS(G2:G4,F2:F4,\"<\"&A1)", n(30.0)),
        ("MINIFS(G2:G4,F2:F4,\"<\"&A1)", n(10.0)),
        ("XLOOKUP(A1-1,F2:F4,G2:G4)", n(30.0)),
        ("XMATCH(A1-1,F2:F4)", n(3.0)),
        ("ISFORMULA(A1)", Written::Boolean(false)),
    ];
    let rows: String = (5..)
        .zip(&calls)
        .map(|(r, (call, _))| {
            let call = call.replace('&', "&amp;").replace('<', "&lt;");
            format!(
                "<row r=\"{r}\"><c r=\"A{r}\"><f>_xlfn.{call}</f><v>77</v></c>\
                 <c r=\"B{r}\"><f>{call}</f><v>77</v></c></row>"
            )
        })
        .collect();
    let input = fixture(&rows, false);
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    let (written, kept) = (written(&report), kept(&report));
    let read = cells(&output);
    for (r, (call, expected)) in (5..).zip(&calls) {
        assert_eq!(&written[&format!("A{r}")], expected, "{call}");
        assert_eq!(
            kept[&format!("B{r}")],
            Class::Kept("other_function"),
            "{call}"
        );
        assert_eq!(read[&format!("B{r}")].0.as_deref(), Some("77"), "{call}");
    }
    assert_eq!(kept.len(), 14);
}

#[test]
fn isformula_follows_the_edits_and_the_arrays() {
    // specs/0074 ruling H 4. D1 is a formula and A2 a value.
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"A5\"><f>_xlfn.ISFORMULA(D1)</f><v>7</v></c>\
         <c r=\"B5\"><f>_xlfn.ISFORMULA(A2)</f><v>7</v></c>\
         <c r=\"C5\"><f>_xlfn.ISFORMULA(C5)+A1*0</f><v>7</v></c>\
         <c r=\"D5\"><f>_xlfn.ISFORMULA(L7)+A1*0</f><v>7</v></c>\
         <c r=\"E5\"><f>_xlfn.ISFORMULA(M7)+A1*0</f><v>7</v></c>\
         <c r=\"F5\"><f>_xlfn.ISFORMULA(Nowhere!A1)+A1*0</f><v>7</v></c>\
         <c r=\"G5\"><f>_xlfn.ISFORMULA(H5)+A1*0</f><v>7</v></c>\
         <c r=\"H5\"><f>_xlfn.SUM(1)</f><v>7</v></c>\
         </row><row r=\"7\">\
         <c r=\"J7\"><f t=\"array\" ref=\"J7:L7\">G2*{1,2,3}</f><v>10</v></c>\
         <c r=\"K7\"><v>20</v></c><c r=\"L7\"><v>30</v></c></row>",
        false,
    );
    let (report, _) = recalculated(
        &input,
        &[
            edit("D1", To::Number(3.0)),
            edit("A2", To::Formula("1+1".into())),
            edit("A1", To::Number(4.0)),
        ],
        None,
    );
    let w = written(&report);
    assert_eq!(w["A5"], Written::Boolean(false));
    assert_eq!(w["B5"], Written::Boolean(true));
    // Its own cell, though the graph has it on a cycle.
    assert_eq!(w["C5"], Written::Number(1.0));
    // A cell the array formula fills, and the one beside it.
    assert_eq!(w["D5"], Written::Number(1.0));
    assert_eq!(w["E5"], Written::Number(0.0));
    // A kept formula is one.
    assert_eq!(w["G5"], Written::Number(1.0));
    assert_eq!(
        kept(&report),
        BTreeMap::from([("F5".to_string(), Class::Refused(Refused::CellRefused))])
    );
}

#[test]
fn xlookup_reads_and_is_fed_by_cells_of_the_same_run() {
    // B1 is A1*3. A5 finds it beside F1; B5 adds F2 to F4, of which F3, the
    // one between, is edited.
    let input = fixture(
        "<row r=\"5\">\
         <c r=\"A5\"><f>_xlfn.XLOOKUP(\"Qty\",F1:G1,B1:C1)</f><v>7</v></c>\
         <c r=\"B5\"><f>SUM(_xlfn.XLOOKUP(10,G2:G4,F2:F4):_xlfn.XLOOKUP(30,G2:G4,F2:F4))</f>\
         <v>6</v></c></row>",
        false,
    );
    let (report, _) = recalculated(
        &input,
        &[edit("A1", To::Number(4.0)), edit("F3", To::Number(9.0))],
        None,
    );
    let w = written(&report);
    assert_eq!(w["A5"], Written::Number(12.0));
    assert_eq!(w["B5"], Written::Number(13.0));
    assert!(report.kept.is_empty());
}

#[test]
fn a_control_character_of_unichar_is_unwritable_as_chars_is() {
    for call in ["_xlfn.UNICHAR(A1)", "CHAR(A1)"] {
        let input = fixture(
            &format!("<row r=\"5\"><c r=\"A5\"><f>{call}</f><v>7</v></c></row>"),
            false,
        );
        let (report, output) = recalculated(&input, &[edit("A1", To::Number(5.0))], None);
        assert_eq!(
            kept(&report),
            BTreeMap::from([("A5".to_string(), Class::Unwritable)]),
            "{call}"
        );
        assert_eq!(cells(&output)["A5"].0.as_deref(), Some("7"), "{call}");
    }
}

#[test]
fn isformula_of_another_sheets_cells() {
    // `Other` holds a formula at A1, a value at A2 and an array formula at
    // C1. With no `ref` it may fill any cell of its sheet, so one with no
    // formula of its own is not known, and the sheet's formulas are stale
    // (specs/0065 ruling O 4), A5 with them. Each reads A1 too, so the edit
    // feeds it.
    for range in [" ref=\"C1:C2\"", ""] {
        let made = fixture(
            "<row r=\"5\">\
             <c r=\"A5\"><f>_xlfn.ISFORMULA(Other!A1)+A1*0</f><v>7</v></c>\
             <c r=\"B5\"><f>_xlfn.ISFORMULA(Other!C2)+A1*0</f><v>7</v></c>\
             <c r=\"C5\"><f>_xlfn.ISFORMULA(Other!A2)+A1*0</f><v>7</v></c></row>",
            false,
        );
        let mut package = Package::open(Cursor::new(made)).expect("it opens");
        let part = package.add_sheet("Other").expect("a sheet");
        let mut added = Vec::new();
        package.write_to(&mut added).expect("written");
        let mut package = Package::open(Cursor::new(added)).expect("it opens");
        let sheet = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
             <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
             <sheetData><row r=\"1\"><c r=\"A1\"><f>1+1</f><v>2</v></c>\
             <c r=\"C1\"><f t=\"array\"{range}>A2:A3*1</f><v>5</v></c></row>\
             <row r=\"2\"><c r=\"A2\"><v>5</v></c></row></sheetData></worksheet>"
        );
        package.replace_part(&part, emend::replacement_from_reader(Cursor::new(sheet)));
        let mut input = Vec::new();
        package.write_to(&mut input).expect("written");
        let (report, _) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
        let (w, k) = (written(&report), kept(&report));
        if range.is_empty() {
            let refused = Class::Refused(Refused::CellRefused);
            assert_eq!(k["A5"], Class::Stale);
            assert_eq!((k["B5"], k["C5"]), (refused, refused));
        } else {
            for (a1, n) in [("A5", 1.0), ("B5", 1.0), ("C5", 0.0)] {
                assert_eq!(w[a1], Written::Number(n), "{a1}");
            }
        }
    }
}

/// The value written at A5 for `formula`, its cached value 77, when A1
/// becomes 4; `Pick` picks A1's cell of F1:F4 and `Far` is `Pick`.
fn written_at_a5(formula: &str) -> Option<Written> {
    let input = fixture_with(
        &format!("<row r=\"5\"><c r=\"A5\"><f>{formula}</f><v>77</v></c></row>"),
        false,
        &[
            ("Pick", "INDEX(Sheet1!$F$1:$F$4,Sheet1!$A$1)"),
            ("Far", "Pick"),
        ],
    );
    let (report, _) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(kept(&report), BTreeMap::new(), "{formula}");
    written(&report).get("A5").cloned()
}

/// Each formula reads A1 only inside a call in the argument of one of the
/// four functions that read no value (specs/0074 ruling I).
fn assert_fed(formulas: &[(&str, f64)]) {
    for (formula, expected) in formulas {
        assert_eq!(
            written_at_a5(formula),
            Some(Written::Number(*expected)),
            "{formula}"
        );
    }
}

#[test]
fn an_edit_read_by_a_call_inside_row_is_not_missed() {
    assert_fed(&[
        ("ROW(INDEX(F1:F4,A1))", 4.0),
        ("ROW((INDEX(F1:F4,A1)))", 4.0),
        ("ROW(INDEX(F1:F9,ROW(INDEX(F1:F9,A1))))", 4.0),
        ("ROW(CHOOSE(A1,F1,F2,F3,F9))", 9.0),
        ("ROW(_xlfn.XLOOKUP(A1-1,F1:F4,G1:G4))", 4.0),
        ("ROW(_xlfn.IFS(A1=4,F3,TRUE,F1))", 3.0),
        ("ROW(_xlfn.SWITCH(A1,4,F2,F1))", 2.0),
    ]);
}

#[test]
fn an_edit_read_by_a_call_inside_column_is_not_missed() {
    assert_fed(&[("COLUMN(INDEX(F1:I1,A1))", 9.0)]);
}

#[test]
fn an_edit_read_by_a_call_inside_rows_is_not_missed() {
    assert_fed(&[("ROWS(INDEX(F1:F4,A1-4,1))", 4.0)]);
}

#[test]
fn an_edit_read_by_a_call_inside_columns_is_not_missed() {
    assert_fed(&[("COLUMNS(INDEX(F1:I1,1,A1-4))", 4.0)]);
}

#[test]
fn an_edit_read_by_a_call_in_a_names_text_inside_row_is_not_missed() {
    assert_fed(&[("ROW(Pick)", 4.0), ("ROW(Far)", 4.0)]);
}

#[test]
fn a_cell_that_reads_itself_through_row_is_computed_beside_a_call() {
    // A5's own reference gives no edge (the graph's test); the call does.
    assert_fed(&[
        ("ROW(A5)+ROW(INDEX(F1:F4,A1))", 9.0),
        ("ROWS(A1:A5)+ROW(INDEX(F1:F4,A1))", 9.0),
    ]);
}

#[test]
fn an_edit_read_by_a_call_in_offsets_first_argument_is_not_missed() {
    // Ruling I 4: every edit feeds a formula that calls OFFSET.
    assert_fed(&[
        ("ROW(OFFSET(INDEX(F1:F4,A1),1,0))", 5.0),
        ("OFFSET(INDEX(F1:F4,A1),0,0)", 3.0),
    ]);
}

#[test]
fn a_call_not_computed_inside_rows_and_columns_is_reported() {
    // Refused as before the fix where it was reached; now it is reached.
    for formula in [
        "ROWS(IF(A1=4,F1:F2,F1:F4))",
        "COLUMNS(IF(A1=4,F1:G1,F1:F1))",
    ] {
        let input = fixture(
            &format!("<row r=\"5\"><c r=\"A5\"><f>{formula}</f><v>77</v></c></row>"),
            false,
        );
        let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
        assert_eq!(
            kept(&report),
            BTreeMap::from([("A5".to_string(), Class::Refused(Refused::ArrayArgument))]),
            "{formula}"
        );
        assert!(full_calc(&output), "{formula}");
    }
}

#[test]
fn p2_isformula_of_a_kept_formula_an_edit_feeds_is_stale() {
    // specs/0074 ruling K 2, P2's: H5 is kept and reads A1. H6, which no
    // edit feeds, is kept too, and what asks of it is computed.
    let input = fixture(
        "<row r=\"5\"><c r=\"A5\"><f>_xlfn.ISFORMULA(H5)</f><v>7</v></c>\
         <c r=\"B5\"><f>_xlfn.ISFORMULA(H6)+A1*0</f><v>7</v></c>\
         <c r=\"H5\"><f>_xlfn.SUM(A1)</f><v>7</v></c></row>\
         <row r=\"6\"><c r=\"H6\"><f>_xlfn.SUM(1)</f><v>7</v></c></row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(
        kept(&report),
        BTreeMap::from([
            ("A5".to_string(), Class::Stale),
            ("H5".to_string(), Class::Kept("other_function")),
        ])
    );
    assert_eq!(written(&report)["B5"], Written::Number(1.0));
    assert!(full_calc(&output));
}

#[test]
fn the_seventeen_are_computed_in_their_stored_form_and_kept_in_the_other() {
    // specs/0074 P3: each reads A1, edited from 2 to 4; A2 is 5, F2:F4 = 1,
    // 2, 3. 43836 is Monday 6 January 2020.
    let calls = [
        ("STDEV.S(A1,2,6)", 2.0),
        ("STDEV.P(A1,2)", 1.0),
        ("VAR.S(A1,2,6)", 4.0),
        ("VAR.P(A1,2)", 1.0),
        ("MODE.SNGL(A1,3,3,4)", 4.0),
        ("PERCENTILE.INC(F2:F4,A1/8)", 2.0),
        ("QUARTILE.INC(F2:F4,A1)", 3.0),
        ("RANK.EQ(A1,A1:A2)", 2.0),
        ("RANK.AVG(A1,A1:A2)", 2.0),
        ("COVARIANCE.P(A1:A2,F2:F3)", 0.25),
        ("COVARIANCE.S(A1:A2,F2:F3)", 0.5),
        ("CEILING.MATH(A1,3)", 6.0),
        ("FLOOR.MATH(A1,3)", 3.0),
        ("ISOWEEKNUM(A1+43832)", 2.0),
        ("DAYS(A1,1)", 3.0),
        ("NETWORKDAYS.INTL(43836,A1+43838,11)", 6.0),
        ("WORKDAY.INTL(43836,A1+1,11)", 43841.0),
    ];
    let rows: String = (5..)
        .zip(&calls)
        .map(|(r, (call, _))| {
            let (stored, other) = if call.contains(".INTL") {
                ("", "_xlfn.")
            } else {
                ("_xlfn.", "")
            };
            format!(
                "<row r=\"{r}\"><c r=\"C{r}\"><f>{stored}{call}</f><v>77</v></c>\
                 <c r=\"D{r}\"><f>{other}{call}</f><v>77</v></c></row>"
            )
        })
        .collect();
    let input = fixture(&rows, false);
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    let (written, kept) = (written(&report), kept(&report));
    let read = cells(&output);
    for (r, (call, expected)) in (5..).zip(&calls) {
        assert_eq!(
            written[&format!("C{r}")],
            Written::Number(*expected),
            "{call}"
        );
        assert_eq!(
            kept[&format!("D{r}")],
            Class::Kept("other_function"),
            "{call}"
        );
        assert_eq!(read[&format!("D{r}")].0.as_deref(), Some("77"), "{call}");
    }
    assert_eq!(kept.len(), 17);
}

#[test]
fn an_edit_read_by_each_argument_of_the_seventeen_is_not_missed() {
    // specs/0074 P3: A1, edited to 4, is read by one argument of each.
    assert_fed(&[
        ("_xlfn.STDEV.S(2,6,A1)", 2.0),
        ("_xlfn.STDEV.P(2,A1)", 1.0),
        ("_xlfn.VAR.S(2,6,A1)", 4.0),
        ("_xlfn.VAR.P(2,A1)", 1.0),
        ("_xlfn.MODE.SNGL(4,3,3,A1)", 4.0),
        ("_xlfn.PERCENTILE.INC(A1:A2,0)", 4.0),
        ("_xlfn.PERCENTILE.INC(F2:F4,A1/8)", 2.0),
        ("_xlfn.QUARTILE.INC(A1:A2,0)", 4.0),
        ("_xlfn.QUARTILE.INC(F2:F4,A1)", 3.0),
        ("_xlfn.RANK.EQ(A1-1,F2:F4)", 1.0),
        ("_xlfn.RANK.EQ(4,A1:A2)", 2.0),
        ("_xlfn.RANK.EQ(1,F2:F4,A1)", 1.0),
        ("_xlfn.RANK.AVG(A1-1,F2:F4)", 1.0),
        ("_xlfn.RANK.AVG(4,A1:A2)", 2.0),
        ("_xlfn.RANK.AVG(1,F2:F4,A1)", 1.0),
        ("_xlfn.COVARIANCE.P(A1:A2,F2:F3)", 0.25),
        ("_xlfn.COVARIANCE.P(F2:F3,A1:A2)", 0.25),
        ("_xlfn.COVARIANCE.S(A1:A2,F2:F3)", 0.5),
        ("_xlfn.COVARIANCE.S(F2:F3,A1:A2)", 0.5),
        ("_xlfn.CEILING.MATH(A1,3)", 6.0),
        ("_xlfn.CEILING.MATH(5,A1)", 8.0),
        ("_xlfn.CEILING.MATH(-5.5,2,A1)", -6.0),
        ("_xlfn.FLOOR.MATH(A1,3)", 3.0),
        ("_xlfn.FLOOR.MATH(5,A1)", 4.0),
        ("_xlfn.FLOOR.MATH(-5.5,2,A1)", -4.0),
        ("_xlfn.ISOWEEKNUM(A1+43832)", 2.0),
        ("_xlfn.DAYS(A1,1)", 3.0),
        ("_xlfn.DAYS(9,A1)", 5.0),
        // 43836 is a Monday and 43842 the Sunday after it.
        ("NETWORKDAYS.INTL(A1+43834,43842)", 3.0),
        ("NETWORKDAYS.INTL(43836,A1+43834)", 3.0),
        ("NETWORKDAYS.INTL(43836,43842,A1)", 5.0),
        (
            "NETWORKDAYS.INTL(43836,43842,REPT(\"0\",A1)&amp;\"001\")",
            6.0,
        ),
        ("NETWORKDAYS.INTL(43836,43842,1,A1+43832)", 4.0),
        ("WORKDAY.INTL(A1+43832,1)", 43837.0),
        ("WORKDAY.INTL(43836,A1)", 43840.0),
        ("WORKDAY.INTL(43836,1,A1)", 43839.0),
        ("WORKDAY.INTL(43836,1,REPT(\"0\",A1)&amp;\"001\")", 43837.0),
        ("WORKDAY.INTL(43836,1,1,A1+43833)", 43838.0),
    ]);
}

#[test]
fn a_weekend_text_and_a_holiday_in_cells_are_fed_by_their_edits() {
    // specs/0074 P3: J5 is the weekend, K5 a holiday, both edited.
    let input = fixture(
        "<row r=\"5\"><c r=\"A5\"><f>NETWORKDAYS.INTL(43836,43842,J5,K5:K6)</f><v>77</v></c>\
         <c r=\"B5\"><f>WORKDAY.INTL(43836,1,J5,K5:K6)</f><v>77</v></c>\
         <c r=\"J5\"><v>1</v></c><c r=\"K5\"><v>43840</v></c></row>",
        false,
    );
    let edits = [
        edit("J5", To::Text("0000001".into())),
        edit("K5", To::Number(43837.0)),
    ];
    let (report, _) = recalculated(&input, &edits, None);
    assert_eq!(
        written(&report),
        BTreeMap::from([
            ("A5".to_string(), Written::Number(5.0)),
            ("B5".to_string(), Written::Number(43838.0)),
        ])
    );
    assert!(report.kept.is_empty());
}

#[test]
fn days_of_a_text_not_read_is_reported() {
    // specs/0074 P3: the text may be a date in Excel, so nothing is written.
    let input = fixture(
        "<row r=\"5\"><c r=\"A5\"><f>_xlfn.DAYS(\"1/2/2020\",A1)</f><v>77</v></c></row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(
        kept(&report),
        BTreeMap::from([("A5".to_string(), Class::Refused(Refused::DateTextNotRead))])
    );
    assert_eq!(cells(&output)["A5"].0.as_deref(), Some("77"));
    assert!(full_calc(&output));
}

#[test]
fn p3_days_of_a_text_with_no_year_and_no_date_given_is_reported() {
    // specs/0074 ruling O 1.
    let input = fixture(
        "<row r=\"5\"><c r=\"A5\"><f>_xlfn.DAYS(\"15-MAR\",A1)</f><v>77</v></c></row>",
        false,
    );
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(
        kept(&report),
        BTreeMap::from([("A5".to_string(), Class::Refused(Refused::TodayNotGiven))])
    );
    assert_eq!(cells(&output)["A5"].0.as_deref(), Some("77"));
    assert!(full_calc(&output));
}

#[test]
fn p1_each_of_the_24_is_computed_and_written() {
    // specs/0075 P1: each reads A1, edited from 2 to 4; A2 is 5. The digits
    // of the first thirteen are the reference's (ruling A 9).
    let calls = [
        ("SIN(A1)", -0.756_802_495_307_928_2),
        ("COS(A1)", -0.653_643_620_863_611_9),
        ("TAN(A1)", 1.157_821_282_349_577_5),
        ("ASIN(A1/8)", std::f64::consts::FRAC_PI_6),
        ("ACOS(A1/8)", std::f64::consts::FRAC_PI_3),
        ("ATAN(A1)", 1.325_817_663_668_032_6),
        ("ATAN2(A1,3)", 0.643_501_108_793_284_4),
        ("SINH(A1)", 27.289_917_197_127_753),
        ("COSH(A1)", 27.308_232_836_016_487),
        ("TANH(A1)", 0.999_329_299_739_067),
        ("ASINH(A1)", 2.094_712_547_261_101_2),
        ("ACOSH(A1)", 2.063_437_068_895_560_3),
        ("ATANH(A1/8)", 0.549_306_144_334_054_9),
        ("DEGREES(A1)", 229.183_118_052_329_3),
        ("RADIANS(A1)", 0.069_813_170_079_773_18),
        ("SQRTPI(A1)", 3.544_907_701_811_031_8),
        ("EVEN(A1-1)", 4.0),
        ("ODD(A1)", 5.0),
        ("FACT(A1)", 24.0),
        ("COMBIN(A1,2)", 6.0),
        ("PERMUT(A1,2)", 12.0),
        ("QUOTIENT(A1,3)", 1.0),
        ("GCD(A1,6)", 2.0),
        ("LCM(A1,6)", 12.0),
    ];
    assert_eq!(calls.len(), 24);
    let rows: String = (5..)
        .zip(&calls)
        .map(|(r, (call, _))| {
            format!("<row r=\"{r}\"><c r=\"C{r}\"><f>{call}</f><v>77</v></c></row>")
        })
        .collect();
    let input = fixture(&rows, false);
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(kept(&report), BTreeMap::new());
    assert!(!full_calc(&output));
    let (written, read) = (written(&report), cells(&output));
    for (r, (call, expected)) in (5..).zip(&calls) {
        let a1 = format!("C{r}");
        assert_eq!(written[&a1], Written::Number(*expected), "{call}");
        // What the file holds reads back as the same double.
        let text = read[&a1].0.as_deref().expect(call);
        assert_eq!(text.parse::<f64>(), Ok(*expected), "{call}");
    }
}

#[test]
fn p1_each_argument_feeds_its_call() {
    // specs/0075 P1: the arguments after the first, which the test above
    // edits; a cell inside an area of GCD and LCM.
    assert_fed(&[
        ("ATAN2(3,A1)", 0.927_295_218_001_612_2),
        ("COMBIN(6,A1)", 15.0),
        ("PERMUT(6,A1)", 360.0),
        ("QUOTIENT(9,A1)", 2.0),
        ("GCD(12,6,A1)", 2.0),
        ("GCD(12,A1:A2)", 1.0),
        ("LCM(3,2,A1)", 12.0),
        ("LCM(3,A1:A2)", 60.0),
    ]);
}

/// The formulas of specs/0076 P1's fifteen names, and `^`, that read A1, edited
/// from 2 to 4, by the value each has, worked outside the crate to 60 digits:
/// the double nearest it, or for the nine financial ones, which carry no
/// bound, one within 10^-14 of it.
#[test]
fn p1_each_of_the_moved_functions_is_computed_and_written() {
    let calls = [
        ("EXP(A1)", 54.598_150_033_144_236),
        ("LN(A1)", 1.386_294_361_119_890_6),
        ("LOG(A1)", 0.602_059_991_327_962_4),
        ("LOG(A1,3)", 1.261_859_507_142_914_8),
        ("LOG10(A1)", 0.602_059_991_327_962_4),
        ("POWER(A1,0.3)", 1.515_716_566_510_398),
        ("A1^2.5", 32.0),
        ("PV(0.05,A1,-100)", 354.595_050_416_236),
        ("FV(0.05,A1,-100)", 431.012_5),
        ("PMT(0.05,A1,1000)", -282.011_832_603_462_8),
        ("NPER(0.05,-100,A1*100)", 4.573_535_570_392_968),
        ("IPMT(0.05,A1,6,1000)", -26.826_371_589_131_57),
        ("PPMT(0.05,A1,6,1000)", -170.191_096_521_056_75),
        ("NPV(0.05,A1,30)", 31.020_408_163_265_305),
        ("IRR(A5:A6,A1/10)", 0.1),
        ("RATE(A1,-30,100)", 0.077_138_472_952_083_55),
        ("LOG(3,A1)", 0.792_481_250_360_578_1),
        ("POWER(3,A1)", 81.0),
        ("3^A1", 81.0),
        ("PV(A1/100,3,-100)", 277.509_103_322_712_8),
        ("PV(0.05,3,A1)", -10.892_992_117_481_914),
        ("FV(A1/100,3,-100)", 312.16),
        ("FV(0.05,3,-100,A1)", 310.619_5),
        ("PMT(A1/100,3,100)", -36.034_853_921_066_12),
        ("PMT(0.05,3,100,A1)", -37.989_690_721_649_49),
        ("NPER(0.05,-A1,20)", 5.896_312_860_369_906),
        ("NPV(A1/100,100,200)", 281.065_088_757_396_44),
        ("IPMT(0.05,2,A1,1000)", -38.399_408_369_826_865),
        ("PPMT(0.05,2,A1,1000)", -243.612_424_233_635_92),
        ("RATE(3,-A1*10,100)", 0.097_010_257_403_272_93),
    ];
    // A5:A6 are IRR's flow, -100 and 110.
    let rows: String = (5..)
        .zip(&calls)
        .map(|(r, (call, _))| {
            let flow = match r {
                5 => "<c r=\"A5\"><v>-100</v></c>",
                6 => "<c r=\"A6\"><v>110</v></c>",
                _ => "",
            };
            format!("<row r=\"{r}\">{flow}<c r=\"C{r}\"><f>{call}</f><v>77</v></c></row>")
        })
        .collect();
    let input = fixture(&rows, false);
    let (report, output) = recalculated(&input, &[edit("A1", To::Number(4.0))], None);
    assert_eq!(kept(&report), BTreeMap::new());
    assert!(!full_calc(&output));
    let (written, read) = (written(&report), cells(&output));
    for (r, (call, expected)) in (5..).zip(&calls) {
        let a1 = format!("C{r}");
        let Written::Number(got) = written[&a1] else {
            panic!("{call}: {:?}", written[&a1]);
        };
        let financial = call.contains("0.05,") || call.contains("A1/") || call.starts_with("RATE");
        let off = if financial { 1e-14 } else { 0.0 };
        assert!((got / expected - 1.0).abs() <= off, "{call}: {got:?}");
        // What the file holds reads back as the same double.
        let text = read[&a1].0.as_deref().expect(call);
        assert_eq!(text.parse::<f64>(), Ok(got), "{call}");
    }
}

#[test]
fn the_two_faults_of_0_4_0_are_mended_in_recalculate() {
    // specs/0075 ruling K 1: a spread of numbers far from 0, and xs that an
    // edit makes equal without an exact sum.
    let rows = "<row r=\"5\"><c r=\"C5\"><f>VAR(A1,100000000.2,100000000.4)</f><v>77</v></c></row>\
        <row r=\"6\"><c r=\"A6\"><v>9</v></c><c r=\"B6\"><v>1</v></c>\
        <c r=\"C6\"><f>SLOPE(B6:B8,A6:A8)</f><v>77</v></c></row>\
        <row r=\"7\"><c r=\"A7\"><v>0.1</v></c><c r=\"B7\"><v>2</v></c></row>\
        <row r=\"8\"><c r=\"A8\"><v>0.1</v></c><c r=\"B8\"><v>3</v></c></row>";
    let edits = [
        edit("A1", To::Number(100_000_000.1)),
        edit("A6", To::Number(0.1)),
    ];
    let (report, output) = recalculated(&fixture(rows, false), &edits, None);
    assert_eq!(kept(&report), BTreeMap::new());
    let (written, read) = (written(&report), cells(&output));
    assert_eq!(written["C5"], Written::Number(0.023_333_335_022_131_64));
    assert_eq!(read["C5"].0.as_deref(), Some("0.02333333502213164"));
    assert_eq!(written["C6"], Written::Error("#DIV/0!".to_string()));
}

/// What each formula gives once `edited`, a cell it reads, is given its number:
/// A1 is 4, J5:J7 are 4, 7, 2 and K5:K7 are 1, 5, 3 then, and `edited` held 9.
fn p2_after(edited: &str, number: f64, calls: &[(&str, f64)]) {
    let cell = |at: &str, v: f64| {
        let v = if at == edited { 9.0 } else { v };
        format!("<c r=\"{at}\"><v>{v}</v></c>")
    };
    let pairs = [(4.0, 1.0), (7.0, 5.0), (2.0, 3.0)];
    let rows: String = (5..)
        .zip(calls)
        .map(|(r, (call, _))| {
            let pair = pairs.get(r - 5).map_or(String::new(), |&(x, y)| {
                cell(&format!("J{r}"), x) + &cell(&format!("K{r}"), y)
            });
            format!("<row r=\"{r}\"><c r=\"C{r}\"><f>{call}</f><v>77</v></c>{pair}</row>")
        })
        .collect();
    let edits = [edit(edited, To::Number(number))];
    let (report, output) = recalculated(&fixture(&rows, false), &edits, None);
    assert_eq!(kept(&report), BTreeMap::new());
    assert!(!full_calc(&output));
    let (written, read) = (written(&report), cells(&output));
    for (r, (call, expected)) in (5..).zip(calls) {
        let at = format!("C{r}");
        assert_eq!(
            written.get(&at),
            Some(&Written::Number(*expected)),
            "{call}"
        );
        // What the file holds reads back as the same double.
        let text = read[&at].0.as_deref().expect(call);
        assert_eq!(text.parse::<f64>(), Ok(*expected), "{call}");
    }
}

#[test]
fn p2_each_of_the_23_is_computed_and_written() {
    // specs/0075 P2: each reads J5, edited to 4. The digits are Python's,
    // but for HARMEAN's, which plain doubles give.
    let calls = [
        ("AVEDEV(J5:J7)", 1.777_777_777_777_777_7),
        ("DEVSQ(J5:J7)", 12.666_666_666_666_666),
        ("GEOMEAN(J5:J7)", 3.825_862_365_544_778_3),
        ("HARMEAN(J5:J7)", 3.0 / (1.0 / 4.0 + 1.0 / 7.0 + 1.0 / 2.0)),
        ("TRIMMEAN(J5:J7,0.7)", 4.0),
        ("STDEVA(J5:J7)", 2.516_611_478_423_583),
        ("STDEVPA(J5:J7)", 2.054_804_667_656_325_6),
        ("VARA(J5:J7)", 6.333_333_333_333_333),
        ("VARPA(J5:J7)", 4.222_222_222_222_222),
        ("COVAR(J5:J7,K5:K7)", 2.0),
        ("PEARSON(J5:J7,K5:K7)", 0.596_039_560_679_269_7),
        ("RSQ(K5:K7,J5:J7)", 0.355_263_157_894_736_84),
        ("STEYX(K5:K7,J5:J7)", 2.271_099_895_830_675_4),
        ("FORECAST(6,K5:K7,J5:J7)", 3.789_473_684_210_526),
        ("SKEW(J5:J7)", 0.585_582_726_281_387_7),
        ("KURT(J5:J7,9)", -2.432_818_073_721_76),
        ("PERCENTRANK(J5:J7,4)", 0.5),
        ("STANDARDIZE(J5,1,2)", 1.5),
        ("FISHER(J5/8)", 0.549_306_144_334_054_9),
        ("FISHERINV(J5)", 0.999_329_299_739_067),
        ("SUMX2MY2(J5:J7,K5:K7)", 34.0),
        ("SUMX2PY2(J5:J7,K5:K7)", 104.0),
        ("SUMXMY2(J5:J7,K5:K7)", 14.0),
    ];
    assert_eq!(calls.len(), 23);
    p2_after("J5", 4.0, &calls);
}

#[test]
fn p2_each_argument_feeds_its_call() {
    // The other area of the pairs, then the values after a first argument.
    p2_after(
        "K5",
        1.0,
        &[
            ("COVAR(J5:J7,K5:K7)", 2.0),
            ("PEARSON(J5:J7,K5:K7)", 0.596_039_560_679_269_7),
            ("RSQ(K5:K7,J5:J7)", 0.355_263_157_894_736_84),
            ("STEYX(K5:K7,J5:J7)", 2.271_099_895_830_675_4),
            ("FORECAST(6,K5:K7,J5:J7)", 3.789_473_684_210_526),
            ("SUMX2MY2(J5:J7,K5:K7)", 34.0),
            ("SUMX2PY2(J5:J7,K5:K7)", 104.0),
            ("SUMXMY2(J5:J7,K5:K7)", 14.0),
        ],
    );
    p2_after(
        "A1",
        4.0,
        &[
            ("AVEDEV(7,2,A1)", 1.777_777_777_777_777_7),
            ("DEVSQ(7,2,A1)", 12.666_666_666_666_666),
            ("GEOMEAN(7,2,A1)", 3.825_862_365_544_778_3),
            ("HARMEAN(7,2,A1)", 3.0 / (1.0 / 7.0 + 1.0 / 2.0 + 1.0 / 4.0)),
            ("STDEVA(7,2,A1)", 2.516_611_478_423_583),
            ("STDEVPA(7,2,A1)", 2.054_804_667_656_325_6),
            ("VARA(7,2,A1)", 6.333_333_333_333_333),
            ("VARPA(7,2,A1)", 4.222_222_222_222_222),
            ("SKEW(7,2,A1)", 0.585_582_726_281_387_7),
            ("KURT(7,2,9,A1)", -2.432_818_073_721_76),
            ("TRIMMEAN(J5:J7,A1/5)", 4.0),
            ("PERCENTRANK(J5:J7,A1)", 0.5),
            ("PERCENTRANK(J5:J7,5,A1)", 0.6666),
            ("FORECAST(A1+2,K5:K7,J5:J7)", 3.789_473_684_210_526),
            ("STANDARDIZE(10,A1,2)", 3.0),
            ("STANDARDIZE(10,2,A1)", 2.0),
        ],
    );
}

/// What each formula gives once `edited`, a cell it reads, is given its number,
/// and that the file holds it: A1 is 4 then, J5:J7 -100, 60, 70 and K5:K7 40000,
/// 40100, 40365, and `edited` held 9.
fn finance_after(edited: &str, number: f64, calls: &[(&str, f64)]) {
    let cell = |at: &str, v: f64| {
        let v = if at == edited { 9.0 } else { v };
        format!("<c r=\"{at}\"><v>{v}</v></c>")
    };
    let pairs = [(-100.0, 40_000.0), (60.0, 40_100.0), (70.0, 40_365.0)];
    let rows: String = (5..)
        .zip(calls)
        .map(|(r, (call, _))| {
            let pair = pairs.get(r - 5).map_or(String::new(), |&(value, day)| {
                cell(&format!("J{r}"), value) + &cell(&format!("K{r}"), day)
            });
            format!("<row r=\"{r}\"><c r=\"C{r}\"><f>{call}</f><v>77</v></c>{pair}</row>")
        })
        .collect();
    let edits = [edit(edited, To::Number(number))];
    let (report, output) = recalculated(&fixture(&rows, false), &edits, None);
    assert_eq!(kept(&report), BTreeMap::new());
    assert!(!full_calc(&output));
    let (written, read) = (written(&report), cells(&output));
    for (r, (call, expected)) in (5..).zip(calls) {
        let at = format!("C{r}");
        let Some(&Written::Number(got)) = written.get(&at) else {
            panic!("{call}: {:?}", written.get(&at));
        };
        assert!(
            (got - expected).abs() <= 1e-14 * expected.abs(),
            "{call}: {got}"
        );
        // What the file holds reads back as the same double.
        let text = read[&at].0.as_deref().expect(call);
        assert_eq!(text.parse::<f64>(), Ok(got), "{call}");
    }
}

#[test]
fn finance_each_of_the_11_is_computed_and_written() {
    // specs/0076 P2: each reads A1, edited to 4, or an area.
    let calls = [
        ("SLN(300,75,A1)", 56.25),
        ("SYD(300,75,10,A1)", 28.636_363_636_363_637),
        ("DB(1000,100,6,A1)", 100.746_975_879),
        ("DDB(2400,300,10,A1)", 245.76),
        ("EFFECT(0.05,A1)", 0.050_945_336_914_062_5),
        ("NOMINAL(0.05,A1)", 0.049_088_937_716_157_084),
        ("CUMIPMT(0.1,A1,100,1,2,0)", -17.845_291_962_939_022),
        ("CUMPRINC(0.1,A1,100,1,2,0)", -45.248_868_778_280_546),
        ("ISPMT(0.1,A1,10,4000)", -240.0),
    ];
    assert_eq!(calls.len(), 9);
    finance_after("A1", 4.0, &calls);
    finance_after(
        "J6",
        60.0,
        &[
            ("MIRR(J5:J7,0.1,0.12)", 0.171_324_037_147_705_78),
            ("XNPV(0.1,J5:J7,K5:K7)", 22.089_899_750_622_962),
            // A third row, for J7 and K7.
            ("SLN(J6,0,4)", 15.0),
        ],
    );
}

#[test]
fn finance_each_argument_feeds_its_call() {
    finance_after(
        "A1",
        4.0,
        &[
            ("SLN(A1,75,10)", -7.1),
            ("SLN(300,A1,10)", 29.6),
            ("SLN(300,75,A1)", 56.25),
            ("SYD(A1,75,10,2)", -11.618_181_818_181_819),
            ("SYD(300,A1,10,2)", 48.436_363_636_363_64),
            ("SYD(300,75,A1,2)", 67.5),
            ("SYD(300,75,10,A1)", 28.636_363_636_363_637),
            ("DB(A1*50,100,6,2,7)", 20.413_883_333_333_334),
            ("DB(1000,A1,6,2,7)", 390.597_666_666_666_67),
            ("DB(1000,100,A1,2,7)", 326.091),
            ("DB(1000,100,6,A1,7)", 120.410_635_512_75),
            ("DB(1000,100,6,2,A1)", 285.079_666_666_666_7),
            ("DDB(A1*200,300,10,2,1.5)", 102.0),
            ("DDB(2400,A1,10,2,1.5)", 306.0),
            ("DDB(2400,300,A1,2,1.5)", 562.5),
            ("DDB(2400,300,10,A1,1.5)", 221.085),
            ("DDB(2400,300,10,2,A1)", 576.0),
            ("EFFECT(A1,4)", 15.0),
            ("EFFECT(0.05,A1)", 0.050_945_336_914_062_5),
            ("NOMINAL(A1,4)", 1.981_395_124_884_882_2),
            ("NOMINAL(0.05,A1)", 0.049_088_937_716_157_084),
            ("CUMIPMT(A1,5,100,2,4,1)", -236.107_554_417_413_58),
            ("CUMIPMT(0.1,A1,100,2,4,1)", -14.716_655_893_126_482),
            ("CUMIPMT(0.1,5,A1,2,4,1)", -0.709_112_053_856_611_7),
            ("CUMIPMT(0.1,5,100,A1,4,1)", -4.162_093_986_994_48),
            ("CUMIPMT(0.1,5,100,2,A1,1)", -17.727_801_346_415_294),
            ("CUMIPMT(0.1,5,100,2,4,A1-3)", -17.727_801_346_415_294),
            ("CUMPRINC(A1,5,100,2,4,0)", -19.846_350_832_266_324),
            ("CUMPRINC(0.1,A1,100,2,4,0)", -78.452_919_629_390_22),
            ("CUMPRINC(0.1,5,A1,2,4,0)", -2.385_546_510_294_671_6),
            ("CUMPRINC(0.1,5,100,A1,4,0)", -21.801_444_693_780_61),
            ("CUMPRINC(0.1,5,100,2,A1,0)", -59.638_662_757_366_795),
            ("CUMPRINC(0.1,5,100,2,4,A1-4)", -59.638_662_757_366_795),
            ("ISPMT(A1,1,3,4000)", -10_666.666_666_666_666),
            ("ISPMT(0.1,A1,3,4000)", 133.333_333_333_333_34),
            ("ISPMT(0.1,1,A1,4000)", -300.0),
            ("ISPMT(0.1,1,3,A1)", -0.266_666_666_666_666_66),
            ("MIRR(J5:J7,A1/40,0.12)", 0.171_324_037_147_705_78),
            ("MIRR(J5:J7,0.1,A1/40)", 0.166_190_378_969_060_08),
            ("XNPV(A1/40,J5:J7,K5:K7)", 22.089_899_750_622_962),
        ],
    );
    finance_after(
        "K6",
        40_100.0,
        &[
            ("XNPV(0.1,J5:J7,K5:K7)", 22.089899750622962),
            ("XNPV(0.2,J5:J7,K5:K7)", 15.409889125197136),
            ("XNPV(0.3,J5:J7,K5:K7)", 9.68467317693872),
        ],
    );
}

/// The value each formula gives at row 9 from B9 on when `edits` are made to
/// the fixture with `extra` rows, `None` for one not written.
fn p3_after(extra: &str, edits: &[Edit], formulas: &[&str]) -> Vec<Option<Written>> {
    let at = |i: usize| format!("{}9", char::from(b'B' + u8::try_from(i).expect("few")));
    let cells: String = formulas
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let f = f.replace('<', "&lt;").replace('>', "&gt;");
            format!("<c r=\"{}\"><f>{f}</f><v>-9</v></c>", at(i))
        })
        .collect();
    let input = fixture(&format!("{extra}<row r=\"9\">{cells}</row>"), false);
    let (report, output) = recalculated(&input, edits, None);
    let read = cells_of(&output);
    let written = written(&report);
    formulas
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let got = written.get(&at(i)).cloned();
            // What the file holds is what the report says.
            let text = match &got {
                None => "-9".to_string(),
                Some(Written::Number(n)) => n.to_string(),
                Some(Written::Boolean(b)) => u8::from(*b).to_string(),
                Some(Written::Text(t) | Written::Error(t)) => t.clone(),
            };
            assert_eq!(read[&at(i)].0.as_deref(), Some(&*text), "{f}");
            got
        })
        .collect()
}

fn cells_of(output: &[u8]) -> BTreeMap<String, (Option<String>, Option<String>)> {
    cells(output)
}

#[test]
fn p3_each_of_the_13_is_computed_and_written_and_fed_by_each_argument() {
    // The database F1:G4, Qty 1 to 3 and Price 10 to 30, and criteria J5:J6:
    // Qty >1. A cell of the database, of the field and of the criteria edited.
    let criteria = "<row r=\"5\"><c r=\"J5\" t=\"inlineStr\"><is><t>Qty</t></is></c>\
         <c r=\"K5\" t=\"inlineStr\"><is><t>Price</t></is></c></row>\
         <row r=\"6\"><c r=\"J6\" t=\"inlineStr\"><is><t>&gt;1</t></is></c></row>";
    let seven = [
        "DCOUNTA(F1:G4,K5,J5:J6)",
        "DGET(F1:G4,K5,J5:J6)",
        "DPRODUCT(F1:G4,K5,J5:J6)",
        "DVAR(F1:G4,K5,J5:J6)",
        "DVARP(F1:G4,K5,J5:J6)",
        "DSTDEV(F1:G4,K5,J5:J6)",
        "DSTDEVP(F1:G4,K5,J5:J6)",
    ];
    let n = |x: f64| Some(Written::Number(x));
    let e = |x: &str| Some(Written::Error(x.to_string()));
    // Prices 20 and 24.
    assert_eq!(
        p3_after(criteria, &[edit("G4", To::Number(24.0))], &seven),
        [
            n(2.0),
            e("#NUM!"),
            n(480.0),
            n(8.0),
            n(4.0),
            n(8.0_f64.sqrt()),
            n(2.0)
        ]
    );
    // The field: Qty 2 and 3.
    assert_eq!(
        p3_after(criteria, &[edit("K5", To::Text("Qty".into()))], &seven),
        [
            n(2.0),
            e("#NUM!"),
            n(6.0),
            n(0.5),
            n(0.25),
            n(0.5_f64.sqrt()),
            n(0.5)
        ]
    );
    // The criteria: the record of Qty 3 alone.
    assert_eq!(
        p3_after(criteria, &[edit("J6", To::Number(3.0))], &seven),
        [
            n(1.0),
            n(30.0),
            n(30.0),
            e("#DIV/0!"),
            n(0.0),
            e("#DIV/0!"),
            n(0.0)
        ]
    );
    let t = |x: &str| Some(Written::Text(x.to_string()));
    assert_eq!(
        p3_after(
            "",
            &[edit("A1", To::Number(4.0))],
            &[
                "FIXED(A1*1000)",
                "FIXED(1234.5678,A1-1)",
                "FIXED(1234.5,1,A1)",
                "DOLLAR(-A1)",
                "DOLLAR(1234.56789,A1)",
                "TYPE(A1)",
                "ERROR.TYPE(1/(A1-4))",
                "ISREF(IF(A1=4,A2,5))",
                "AREAS((A2,IF(A1=4,A2,5)))",
            ]
        ),
        [
            t("4,000.00"),
            t("1,234.568"),
            t("1234.5"),
            t("($4.00)"),
            t("$1,234.5679"),
            n(1.0),
            n(2.0),
            Some(Written::Boolean(true)),
            n(2.0)
        ]
    );
}

#[test]
fn p3_the_four_follow_what_an_edit_changes() {
    let n = |x: f64| Some(Written::Number(x));
    let e = |x: &str| Some(Written::Error(x.to_string()));
    // The kind of A1's value.
    let two = ["TYPE(A1)", "ERROR.TYPE(A1)"];
    for (to, want) in [
        (To::Text("x".into()), [n(2.0), e("#N/A")]),
        (To::Boolean(true), [n(4.0), e("#N/A")]),
        (To::Formula("1/0".into()), [n(16.0), n(2.0)]),
        (To::Formula("Rate+Nowhere".into()), [n(16.0), n(5.0)]),
    ] {
        assert_eq!(
            p3_after("", &[edit("A1", to.clone())], &two),
            want,
            "{to:?}"
        );
    }
    // What INDIRECT names, and the branch of IF.
    let named = ["ISREF(INDIRECT(A2))", "AREAS(IF(A2=1,A1,1/0))"];
    let text = |t: &str| [edit("A2", To::Text(t.into()))];
    assert_eq!(
        p3_after("", &text("Sheet1!A1"), &named)[0],
        Some(Written::Boolean(true))
    );
    for gone in ["nope", "Gone!A1"] {
        assert_eq!(
            p3_after("", &text(gone), &named),
            [Some(Written::Boolean(false)), e("#DIV/0!")],
            "{gone}"
        );
    }
    assert_eq!(
        p3_after("", &[edit("A2", To::Number(1.0))], &named)[1],
        n(1.0)
    );
}

#[test]
fn p3_isref_and_areas_of_their_own_cell_are_no_cycle_and_not_fed() {
    let input = fixture(
        "<row r=\"9\">\
         <c r=\"B9\"><f>AREAS((B9,A1:C9))*A2</f><v>0</v></c>\
         <c r=\"C9\"><f>IF(ISREF(C9),A2,0)</f><v>0</v></c>\
         <c r=\"D9\" t=\"b\"><f>ISREF(A1)</f><v>0</v></c>\
         <c r=\"E9\"><f>AREAS((A1,A2))</f><v>0</v></c>\
         </row>",
        false,
    );
    let (report, _) = recalculated(&input, &[edit("A2", To::Number(7.0))], None);
    let w = written(&report);
    assert_eq!(w["B9"], Written::Number(14.0));
    assert_eq!(w["C9"], Written::Number(7.0));
    assert!(report.kept.is_empty());
    let (report, _) = recalculated(&input, &[edit("A1", To::Number(7.0))], None);
    let w = written(&report);
    assert!(!w.contains_key("D9") && !w.contains_key("E9"));
}
