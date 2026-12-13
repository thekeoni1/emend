use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;

use super::*;

const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const RELS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A fictional workbook: sheet `Home` (with table `Sales` at A1:B4, a header
/// row and a totals row, columns `Qty` and `Price`) and sheet `Data`, the
/// defined names `names` (each `<definedName>` element, written as given)
/// and each sheet's `<sheetData>` content.
pub(crate) fn workbook(names: &str, home: &str, data: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default();
    let parts: Vec<(&str, String)> = vec![
        (
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/tables/table1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.table+xml"/></Types>"#.to_string(),
        ),
        (
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#.to_string(),
        ),
        (
            "xl/workbook.xml",
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><workbook xmlns="{MAIN}" xmlns:r="{RELS}"><sheets><sheet name="Home" sheetId="1" r:id="rId1"/><sheet name="Data" sheetId="2" r:id="rId2"/></sheets><definedNames>{names}</definedNames></workbook>"#
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#.to_string(),
        ),
        (
            "xl/worksheets/sheet1.xml",
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="{MAIN}" xmlns:r="{RELS}"><sheetData>{home}</sheetData><tableParts count="1"><tablePart r:id="rId1"/></tableParts></worksheet>"#
            ),
        ),
        (
            "xl/worksheets/_rels/sheet1.xml.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/table" Target="../tables/table1.xml"/></Relationships>"#.to_string(),
        ),
        (
            "xl/tables/table1.xml",
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><table xmlns="{MAIN}" id="1" name="Sales" displayName="Sales" ref="A1:B4" totalsRowCount="1"><autoFilter ref="A1:B3"/><tableColumns count="2"><tableColumn id="1" name="Qty"/><tableColumn id="2" name="Price"/></tableColumns></table>"#
            ),
        ),
        (
            "xl/worksheets/sheet2.xml",
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="{MAIN}"><sheetData>{data}</sheetData></worksheet>"#
            ),
        ),
    ];
    for (name, text) in parts {
        zip.start_file(name, opts).expect("start");
        zip.write_all(text.as_bytes()).expect("write");
    }
    zip.finish().expect("finish").into_inner()
}

/// One row of cells, each `(reference, inner XML)`.
pub(crate) fn row(r: u32, cells: &[(&str, &str)]) -> String {
    let mut out = format!(r#"<row r="{r}">"#);
    for (at, inner) in cells {
        out.push_str(&format!(r#"<c r="{at}">{inner}</c>"#));
    }
    out.push_str("</row>");
    out
}

fn n(c: &Counts, key: &str) -> u64 {
    c.get(key).copied().unwrap_or(0)
}

#[test]
fn a_defined_names_text_is_read_by_kind() {
    let cases = [
        ("Home!$A$1", "one_cell"),
        ("'Home'!$A$1:$B$2", "one_area"),
        ("Home!$A:$B", "whole_column_or_row"),
        ("Home!$2:$2", "whole_column_or_row"),
        ("Home!$A$1,Home!$B$2", "union"),
        ("(Home!$A$1,Home!$B$2:$B$3)", "union"),
        ("0.5", "constant"),
        ("\"a text\"", "constant"),
        ("#REF!", "constant"),
        ("{1,2;3,4}", "constant"),
        ("-1", "constant"),
        ("OFFSET(Home!$A$1,0,0,2,1)", "formula_call"),
        ("[1]Sheet1!$A$1", "other_workbook"),
        ("1+", "refused"),
        ("Rate*2", "other"),
        ("Sales[Qty]", "other"),
        ("Home!$A$1+1", "other"),
        ("Home!$A$1 Home!$A$1:$B$2", "other"),
    ];
    for (text, kind) in cases {
        assert_eq!(name_kind(text), kind, "{text}");
    }
}

#[test]
fn a_table_spans_brackets_are_read_by_form() {
    let cases = [
        ("[Qty]", Some("column")),
        ("[[Qty]]", Some("column")),
        ("[[Qty]:[Price]]", Some("column_range")),
        ("[@Qty]", Some("this_row")),
        ("[@[Unit Price]]", Some("this_row")),
        ("[@]", Some("this_row")),
        ("[[#This Row],[Qty]]", Some("this_row")),
        ("[#Headers]", Some("headers")),
        ("[[#Headers],[Qty]]", Some("headers")),
        ("[#Totals]", Some("totals")),
        ("[#Data]", Some("data")),
        ("[#All]", Some("all")),
        ("[]", Some("name_alone")),
        ("[[#Headers],[#Data]]", Some("other")),
        ("[[#Headers],[#Data],[Qty]]", Some("other")),
        ("[[#Bogus]]", Some("other")),
        ("[Qty", None),
        ("[[Qty],x]", None),
        ("[[A]:[B]:[C]]", None),
    ];
    for (brackets, form) in cases {
        assert_eq!(
            structured(brackets).map(|s| form_key(&s)),
            form,
            "{brackets}"
        );
    }
    // An escaped bracket inside a column name.
    let s = structured("[Unit '[x']]").expect("reads");
    assert_eq!(s.columns, Some(("UNIT [X]".into(), "UNIT [X]".into())));
}

#[test]
fn a_table_forms_rows_come_from_the_tables_rows() {
    let t = TableAt {
        sheet: 0,
        first_row: 1,
        first_col: 1,
        last_row: 4,
        last_col: 2,
        header: true,
        totals: true,
        columns: vec!["QTY".into(), "PRICE".into()],
        names: ["SALES".into(), "SALES".into()],
    };
    let rect = |b: &str, row: u32| {
        table_rect(&structured(b).expect("reads"), &t, row).map(|r| (r.r1, r.c1, r.r2, r.c2))
    };
    assert_eq!(rect("[Qty]", 9), Ok((2, 1, 3, 1)));
    assert_eq!(rect("[[Qty]:[Price]]", 9), Ok((2, 1, 3, 2)));
    assert_eq!(rect("[]", 9), Ok((2, 1, 3, 2)));
    assert_eq!(rect("[#Headers]", 9), Ok((1, 1, 1, 2)));
    assert_eq!(rect("[[#Totals],[Price]]", 9), Ok((4, 2, 4, 2)));
    assert_eq!(rect("[#All]", 9), Ok((1, 1, 4, 2)));
    assert_eq!(rect("[[#Headers],[#Data]]", 9), Ok((1, 1, 3, 2)));
    assert_eq!(rect("[@Price]", 3), Ok((3, 2, 3, 2)));
    assert_eq!(rect("[@Price]", 4), Err("table_this_row"));
    assert_eq!(rect("[Cost]", 2), Err("table_column"));
    assert_eq!(rect("[[#Headers],[#Totals]]", 2), Err("table_form"));
    let plain = TableAt {
        header: false,
        totals: false,
        ..t
    };
    assert_eq!(
        table_rect(&structured("[#Totals]").unwrap(), &plain, 2),
        Err("table_no_totals")
    );
    assert_eq!(
        table_rect(&structured("[#Headers]").unwrap(), &plain, 2),
        Err("table_no_header")
    );
}

/// The workbook of the graph test: see each cell's comment in the test.
fn graph_book() -> Vec<u8> {
    let names = concat!(
        r#"<definedName name="Rate">Home!$D$2</definedName>"#,
        r#"<definedName name="Twice">Rate*2</definedName>"#,
        r#"<definedName name="Local" localSheetId="1">Data!$A$1</definedName>"#,
        r#"<definedName name="RelName">Home!A1</definedName>"#,
        r#"<definedName name="Bare">$A$1</definedName>"#,
    );
    let f = |text: &str, v: &str| format!("<f>{text}</f><v>{v}</v>");
    let home = [
        row(
            1,
            &[
                ("A1", "<v>1</v>"),
                ("B1", "<v>2</v>"),
                ("D1", &f("A4+B4", "10")),
            ],
        ),
        row(
            2,
            &[
                ("A2", "<v>1</v>"),
                ("B2", "<v>2</v>"),
                ("D2", &f("D1*2", "20")),
            ],
        ),
        row(
            3,
            &[
                ("A3", "<v>3</v>"),
                ("B3", "<v>4</v>"),
                ("D3", &f("Twice", "40")),
            ],
        ),
        row(
            4,
            &[
                ("A4", &f("SUBTOTAL(109,Sales[Qty])", "4")),
                ("B4", &f("SUM(Sales[Price])", "6")),
                ("D4", &f("E4", "0")),
                ("E4", &f("D4", "0")),
            ],
        ),
        row(5, &[("D5", &f("D5+1", "1"))]),
        row(6, &[("D6", &f("ROWS(Sales[])", "2"))]),
        row(7, &[("D7", &f("COUNTA(Sales[#Headers])", "2"))]),
        row(8, &[("D8", &f("Sales[[#Totals],[Qty]]", "4"))]),
        row(9, &[("D9", &f("Local+1", "1"))]),
        row(10, &[("D10", &f("RelName+1", "2"))]),
        row(11, &[("D11", r#"<f t="array" ref="D11">A2*2</f><v>2</v>"#)]),
        row(12, &[("D12", &f("D11+1", "3"))]),
        row(13, &[("D13", &f("TODAY()+0", "45000"))]),
        row(
            14,
            &[(
                "D14",
                r#"<f t="shared" ref="D14:D15" si="0">D13+1</f><v>45001</v>"#,
            )],
        ),
        row(15, &[("D15", r#"<f t="shared" si="0"/><v>45002</v>"#)]),
        row(16, &[("D16", &f("[1]Sheet1!A1", "5"))]),
        row(17, &[("D17", &f("Bare+Nowhere+Gone[x]+Data!A1:A2", "5"))]),
        row(18, &[("D18", &f("Sales", "4"))]),
    ]
    .concat();
    let data = row(
        1,
        &[
            ("A1", &f("Home!D2+Local", "20")),
            ("B1", &f("Home!D3", "40")),
        ],
    );
    workbook(names, &home, &data)
}

#[test]
fn the_graph_counts_cells_edges_chains_cycles_and_what_is_not_followed() {
    let c = book(&graph_book()).expect("the fictional workbook reads");
    // Home: D1..D18 but D18's row holds one, plus A4, B4, E4 (21 with D15
    // the member); Data: A1, B1.
    assert_eq!(n(&c, "graph.cells"), 23);
    assert_eq!(n(&c, "graph.cells.read"), 23);
    // Edges: D1 to A4 and B4; D2 to D1; D3 (Twice, Rate) to D2; D4 and E4
    // to each other; D5 to itself; D6 (Sales[], rows 2 and 3) none; D7 none;
    // D8 (totals of Qty) to A4; D12 to D11; D14 to D13; D15 (D14+1) to
    // D14; Data A1 to D2 (Home!D2; Local is Data!A1, itself); Data B1 to
    // D3.
    assert_eq!(n(&c, "graph.edges"), 15);
    assert_eq!(n(&c, "graph.cells.in_cycle"), 4);
    assert_eq!(n(&c, "graph.cells.reads_itself"), 2);
    assert_eq!(n(&c, "graph.cycles"), 3);
    // A4 -> D1 -> D2 -> D3 -> Data B1.
    assert_eq!(n(&c, "max.graph.longest_chain"), 5);
    assert_eq!(
        n(&c, "graph.cells.with_formula_precedent") + n(&c, "graph.cells.no_formula_precedent"),
        23
    );
    // D11 is an array formula, D16 reads another workbook, D17 names a
    // name the workbook does not define, and D18 a table's name alone,
    // which the survey's plan does not resolve (its rule for a name).
    assert_eq!(n(&c, "graph.cells.kept"), 4);
    assert_eq!(n(&c, "graph.cells.reading_kept"), 1);
    // D9: Local is Data's, read on Home; D10: a relative reference in a
    // name; D16: another workbook; D17: a reference with no sheet in a
    // name, an unknown name and an unknown table.
    assert_eq!(n(&c, "graph.cells.unfollowed"), 4);
    assert_eq!(n(&c, "graph.unfollowed.name_unknown"), 2);
    assert_eq!(n(&c, "graph.unfollowed.name_relative"), 1);
    assert_eq!(n(&c, "graph.unfollowed.other_workbook"), 1);
    assert_eq!(n(&c, "graph.unfollowed.name_unqualified"), 1);
    assert_eq!(n(&c, "graph.unfollowed.table_unknown"), 1);
}

#[test]
fn the_names_and_table_spans_are_counted_over_texts() {
    let c = book(&graph_book()).expect("reads");
    assert_eq!(n(&c, "name.defined"), 5);
    assert_eq!(n(&c, "name.scope.workbook"), 4);
    assert_eq!(n(&c, "name.scope.sheet"), 1);
    // Rate, Local, RelName and Bare are one cell each; Twice names a name.
    assert_eq!(n(&c, "name.kind.one_cell"), 4);
    assert_eq!(n(&c, "name.kind.other"), 1);
    // Twice (D3), Local (D9 is unknown on Home; Data A1 knows it), RelName
    // (D10), Bare (D17); Nowhere is unknown; Sales alone (D18) is a table.
    assert_eq!(n(&c, "name.spans.defined"), 4);
    assert_eq!(n(&c, "name.spans.unknown"), 2);
    assert_eq!(n(&c, "name.spans.table"), 1);
    assert_eq!(n(&c, "name.texts_using.1"), 4);
    assert_eq!(n(&c, "name.used"), 4);
    // Sales[Qty], Sales[Price], Sales[], Sales[#Headers],
    // Sales[[#Totals],[Qty]], Gone[x], and Sales alone.
    assert_eq!(n(&c, "table.spans"), 7);
    assert_eq!(n(&c, "table.form.column"), 3);
    assert_eq!(n(&c, "table.form.name_alone"), 2);
    assert_eq!(n(&c, "table.form.headers"), 1);
    assert_eq!(n(&c, "table.form.totals"), 1);
    assert_eq!(n(&c, "table.sheet.own"), 6);
    assert_eq!(n(&c, "table.sheet.unknown"), 1);
    assert_eq!(n(&c, "table.defined"), 1);
}

#[test]
fn the_once_volatile_cells_are_counted_by_what_the_comparison_does() {
    let c = book(&graph_book()).expect("reads");
    // D13 (TODAY()+0) alone calls a volatile function: the second set,
    // refused with no today (no saved day in this package).
    assert_eq!(n(&c, "volatile.cells"), 1);
    assert_eq!(n(&c, "volatile.second.refused.today_not_given"), 1);
    assert_eq!(n(&c, "producer.absent"), 1);
}

#[test]
fn the_graph_output_prints_no_text_of_the_workbook() {
    let books = vec![("000000000001".to_string(), book(&graph_book()))];
    let mut out = Vec::new();
    assert!(crate::print_graph(&books, 0, &mut out));
    let out = String::from_utf8(out).expect("utf-8");
    for secret in [
        "Home", "Data", "Rate", "Twice", "Local", "Qty", "Price", "Sales", "Gone", "Nowhere",
    ] {
        assert!(!out.contains(secret), "{secret}");
    }
    assert!(out.contains("summary\tgraph_cells_are_read_plus_not_read\tyes\n"));
    assert!(out.contains("summary\tvolatile_cells_are_their_outcomes\tyes\n"));
    assert!(out.contains("summary\twhole\tyes\n"));
    assert!(out.contains("total\tgraph.unfollowed.table_form\t0\n"));
}

#[test]
fn a_kept_cell_is_counted_whether_or_not_its_text_is_read() {
    // C1 is a shared formula's member whose master is not in the sheet:
    // its plan keeps it and its text is not read. C2 reads it (ruling C 1).
    let home = [
        row(1, &[("C1", r#"<f t="shared" si="7"/><v>1</v>"#)]),
        row(2, &[("C2", "<f>C1+1</f><v>2</v>")]),
    ]
    .concat();
    let c = book(&workbook("", &home, "")).expect("reads");
    assert_eq!(n(&c, "graph.cells"), 2);
    assert_eq!(n(&c, "graph.cells.member_without_master"), 1);
    assert_eq!(n(&c, "graph.cells.kept"), 1);
    assert_eq!(n(&c, "graph.cells.reading_kept"), 1);
}

#[test]
fn a_name_whose_sheet_is_not_the_workbooks_is_not_counted_as_defined() {
    // `Nowhere` is no sheet of the workbook: the span is neither looked up
    // in the workbook's scope nor followed (ruling C 1).
    let names = r#"<definedName name="Rate">Home!$A$1</definedName>"#;
    let home = row(2, &[("C2", "<f>Nowhere!Rate+Rate</f><v>2</v>")]);
    let c = book(&workbook(names, &home, "")).expect("reads");
    assert_eq!(n(&c, "name.spans.defined"), 1);
    assert_eq!(n(&c, "name.spans.unknown"), 1);
    assert_eq!(n(&c, "name.texts_using.1"), 1);
    assert_eq!(n(&c, "graph.cells.unfollowed"), 1);
    assert_eq!(n(&c, "graph.unfollowed.unknown_sheet"), 1);
}
