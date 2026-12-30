//! Tests of `--whole` over small generated workbooks (no corpus).

use std::io::Cursor;

use super::*;
use crate::graph::tests::{row, workbook};

fn count(counts: &Counts, key: &str) -> u64 {
    counts.get(key).copied().unwrap_or(0)
}

#[test]
fn each_formula_cell_gets_one_outcome_from_computed_precedents() {
    let names = r#"<definedName name="Rate">Data!$A$1</definedName>"#;
    let home = [
        row(
            1,
            &[
                ("A1", "<v>1</v>"),
                ("B1", "<v>2</v>"),
                // Agrees from computed precedents.
                ("C1", "<f>A1+B1</f><v>3</v>"),
                // Reads C1's computed value: 6.
                ("D1", "<f>C1*2</f><v>6</v>"),
                // C1's cached value says 3, but E1's cached value is stale: it
                // agreed from cached precedents only if C1 were 4.
                ("E1", "<f>C1+1</f><v>5</v>"),
            ],
        ),
        row(
            2,
            &[
                // A cycle of two, and a cell that reads itself.
                ("A2", "<f>B2</f><v>0</v>"),
                ("B2", "<f>A2</f><v>0</v>"),
                ("C2", "<f>C2+1</f><v>0</v>"),
                // Reads the cycle: stale.
                ("D2", "<f>A2+1</f><v>1</v>"),
                // Refused: the own sheet unnamed beside a named one.
                ("E2", "<f>SUM(A1:Data!A1)</f><v>1</v>"),
                // Reads a refused cell: stale.
                ("F2", "<f>E2+1</f><v>2</v>"),
            ],
        ),
        row(
            3,
            &[
                // Kept: a function outside the crate's list; its cached value
                // stands.
                ("A3", "<f>NOPE(1)</f><v>7</v>"),
                ("B3", "<f>A3+1</f><v>8</v>"),
                // A name; ROW's argument gives no edge, so no cycle.
                ("C3", "<f>Rate+ROW(C3)</f><v>13</v>"),
                // An array formula is kept.
                ("D3", r#"<f t="array" ref="D3">A1*2</f><v>2</v>"#),
                // An empty text is kept.
                ("E3", "<f></f><v>0</v>"),
            ],
        ),
    ]
    .join("");
    let data = row(1, &[("A1", "<v>10</v>")]);
    let counts = book(Cursor::new(workbook(names, &home, &data))).expect("read");
    let get = |k: &str| count(&counts, k);
    assert_eq!(get("whole.read"), 14);
    assert_eq!(get("whole.agree.same_double"), 4, "{counts:?}");
    assert_eq!(get("whole.differ"), 1);
    assert_eq!(get("whole.refused.cycle"), 3);
    assert_eq!(get("whole.refused.range_operator"), 1);
    assert_eq!(get("whole.stale"), 2);
    assert_eq!(get("whole.kept"), 3);
    assert_eq!(get("whole.kept.other_function"), 1);
    assert_eq!(get("whole.kept.array"), 1);
    assert_eq!(get("whole.kept.empty_text"), 1);
    assert_eq!(get("whole.reads_kept"), 1);
    let outcomes: u64 = counts
        .iter()
        .filter(|(k, _)| {
            k.starts_with("whole.agree.")
                || k.starts_with("whole.refused.")
                || ["whole.differ", "whole.kept", "whole.stale"].contains(&k.as_str())
        })
        .map(|(_, n)| *n)
        .sum();
    assert_eq!(outcomes, 14);
    // Each cycle edge by its form: three references, direct, outside any
    // listed call.
    assert_eq!(get("whole.cycle.edge.reference.direct.none.none"), 3);
    assert_eq!(get("whole.fn.ROW.read"), 1);
    assert_eq!(get("whole.fn.ROW.agree"), 1);
    // The two components on a cycle: three cells, every one left.
    assert_eq!(get("whole.cycle.components"), 2);
    assert_eq!(get("whole.cycle.cells"), 3);
    assert_eq!(get("whole.cycle.left"), 3);
    assert_eq!(get("whole.cycle.computed"), 0);
    // Each differ accounted for by its sets.
    assert_eq!(
        get("whole.differ"),
        get("whole.differ.set_agree")
            + get("whole.differ.set_differ")
            + get("whole.differ.set_other")
            + get("whole.differ.no_set")
    );
}

#[test]
fn a_component_on_a_cycle_is_evaluated_by_what_its_cells_read() {
    // Planning's ruling J 2 and J 4.
    let home = [row(
        1,
        &[
            // Each INDEX names its own column: the graph marks A1 and
            // A2 as one component, yet each reads another cell.
            ("A1", "<f>INDEX(A1:A3,3)</f><v>7</v>"),
            ("A2", "<f>INDEX(A1:A3,1)+1</f><v>8</v>"),
            ("A3", "<v>7</v>"),
            // Refused: the own sheet unnamed beside a named one.
            ("C1", "<f>SUM(A3:Data!A3)</f><v>1</v>"),
            // OFFSET reaches C1, done and refused: stale, not order.
            ("D1", "<f>OFFSET(C1,0,0)+1</f><v>2</v>"),
        ],
    )]
    .join("");
    let data = row(1, &[("A1", "<v>10</v>")]);
    let counts = book(Cursor::new(workbook("", &home, &data))).expect("read");
    let get = |k: &str| count(&counts, k);
    assert_eq!(get("whole.read"), 4, "{counts:?}");
    assert_eq!(get("whole.agree.same_double"), 2);
    assert_eq!(get("whole.refused.cycle"), 0);
    assert_eq!(get("whole.cycle.components"), 1);
    assert_eq!(get("whole.cycle.cells"), 2);
    assert_eq!(get("whole.cycle.computed"), 2);
    assert_eq!(get("whole.cycle.left"), 0);
    assert!(get("whole.cycle.tries") >= 2);
    assert_eq!(get("whole.refused.range_operator"), 1);
    assert_eq!(get("whole.stale"), 1);
    assert_eq!(get("whole.reads_refused"), 1);
    assert_eq!(get("whole.order"), 0);
}

#[test]
fn a_cell_that_agreed_from_cached_precedents_and_differs_is_counted_apart() {
    let home = row(
        1,
        &[
            ("A1", "<v>1</v>"),
            // Cached 5, computed 2.
            ("B1", "<f>A1+1</f><v>5</v>"),
            // Agrees with B1's cached 5; differs with its computed 2.
            ("C1", "<f>ROUND(B1*2,0)</f><v>10</v>"),
        ],
    );
    let counts = book(Cursor::new(workbook("", &home, ""))).expect("read");
    let get = |k: &str| count(&counts, k);
    assert_eq!(get("whole.differ"), 2);
    assert_eq!(get("whole.changed"), 1);
    assert_eq!(get("whole.changed.fn.ROUND"), 1);
    assert_eq!(get("whole.changed.precedent.differ"), 1);
}

#[test]
fn offset_reaching_a_cell_not_yet_computed_is_refused_as_order() {
    let home = row(
        1,
        &[
            ("A1", "<v>1</v>"),
            // OFFSET's first argument gives no edge, and the cell it reaches
            // is none.
            ("C1", "<f>OFFSET(A1,0,3)</f><v>2</v>"),
            ("D1", "<f>A1+1</f><v>2</v>"),
        ],
    );
    let counts = book(Cursor::new(workbook("", &home, ""))).expect("read");
    let get = |k: &str| count(&counts, k);
    // C1 comes before D1 in the order (no edge between them), so D1 is not
    // yet computed.
    assert_eq!(get("whole.read"), 2);
    assert_eq!(get("whole.order"), 1);
    assert_eq!(get("whole.refused.cell_refused"), 1);
    assert_eq!(get("whole.agree.same_double"), 1);
}

#[test]
fn indirect_reads_the_sheets_the_workbook_holds() {
    // specs/0076 ruling N 3: #REF! for a sheet not there and for another
    // workbook, and the value for one that is.
    let home = row(
        1,
        &[
            ("A1", "<v>4</v>"),
            ("B1", "<f>IFERROR(INDIRECT(\"Gone!A1\"),5)</f><v>5</v>"),
            ("C1", "<f>IFERROR(INDIRECT(\"[1]Data!A1\"),6)</f><v>6</v>"),
            ("D1", "<f>IFERROR(INDIRECT(\"DATA!A1\"),7)</f><v>9</v>"),
        ],
    );
    let data = row(1, &[("A1", "<v>9</v>")]);
    let counts = book(Cursor::new(workbook("", &home, &data))).expect("read");
    let get = |k: &str| count(&counts, k);
    assert_eq!(get("whole.read"), 3);
    assert_eq!(get("whole.agree.same_double"), 3);
}

/// `input` with a chart sheet, `Graph`, after its worksheets.
fn with_chart_sheet(input: Vec<u8>) -> Vec<u8> {
    let kind = b"http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartsheet";
    let mut package = emend::package::Package::open(Cursor::new(input)).expect("it opens");
    let sheet = "<chartsheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"/>";
    package.add_part(
        b"xl/chartsheets/sheet1.xml",
        emend::replacement_from_reader(Cursor::new(sheet)),
    );
    let part = b"xl/workbook.xml";
    let id = package
        .add_relationship(part, kind, b"chartsheets/sheet1.xml", false)
        .expect("the relationship");
    let id = String::from_utf8(id).expect("UTF-8");
    let index = package.part(part).expect("held");
    let mut text = String::new();
    std::io::Read::read_to_string(&mut package.read_part(index).expect("the part"), &mut text)
        .expect("UTF-8");
    let element = format!("<sheet name=\"Graph\" sheetId=\"9\" r:id=\"{id}\"/></sheets>");
    let text = text.replace("</sheets>", &element);
    package.replace_part(part, emend::replacement_from_reader(Cursor::new(text)));
    let mut out = Vec::new();
    package.write_to(&mut out).expect("written");
    out
}

#[test]
fn a_sheet_that_is_no_worksheet_is_not_known_to_indirect() {
    // specs/0076 rulings N 3 and P 1: refused, where a sheet not there is
    // #REF!.
    let home = row(
        1,
        &[
            ("A1", "<f>INDIRECT(\"Graph!A1\")</f><v>0</v>"),
            ("B1", "<f>INDIRECT(\"GRAPH!A1\")</f><v>0</v>"),
            ("C1", "<f>IFERROR(INDIRECT(\"Gone!A1\"),5)</f><v>5</v>"),
        ],
    );
    let input = with_chart_sheet(workbook("", &home, &row(1, &[("A1", "<v>9</v>")])));
    let counts = book(Cursor::new(input)).expect("read");
    let get = |k: &str| count(&counts, k);
    assert_eq!(get("whole.refused.cell_refused"), 2);
    assert_eq!(get("whole.agree.same_double"), 1);
}

#[test]
fn the_keys_hold_each_outcome_and_function() {
    let keys = keys();
    assert!(keys.contains(&"whole.refused.cycle".to_string()));
    assert!(keys.contains(&"by.whole.excel.stale".to_string()));
    assert!(keys.contains(&"whole.fn.SLOPE.excel_agree".to_string()));
    assert!(keys.contains(&"whole.kept.other_function".to_string()));
    let mut sorted = keys.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), keys.len());
}

#[test]
fn a_cell_of_an_unmarked_component_that_reads_itself_is_left_on_a_cycle() {
    // Planning's ruling L 6: OFFSET's first argument gives no edge, so the
    // graph does not mark A1, yet its evaluation reads A1 itself.
    let home = row(
        1,
        &[
            ("A1", "<f>OFFSET(B1,0,-1)+1</f><v>1</v>"),
            ("B1", "<v>1</v>"),
        ],
    );
    let counts = book(Cursor::new(workbook("", &home, ""))).expect("read");
    let get = |k: &str| count(&counts, k);
    assert_eq!(get("whole.read"), 1, "{counts:?}");
    assert_eq!(get("whole.refused.cycle"), 1);
    assert_eq!(get("whole.cycle.components"), 1);
    assert_eq!(get("whole.cycle.cells"), 1);
    assert_eq!(get("whole.cycle.left"), 1);
    assert_eq!(get("by.whole.absent.cycle.cells"), 1);
    assert_eq!(get("by.whole.absent.cycle.left"), 1);
    // The two sums `print_whole` checks agree.
    assert_eq!(
        get("whole.cycle.cells"),
        get("whole.cycle.computed") + get("whole.cycle.other") + get("whole.cycle.left")
    );
    assert_eq!(get("whole.cycle.left"), get("whole.refused.cycle"));
}

#[test]
fn a_stale_cell_is_not_counted_as_reading_a_kept_cell() {
    // Planning's ruling L 7.
    let home = [
        row(
            1,
            &[
                ("A1", "<v>1</v>"),
                // Refused: the own sheet unnamed beside a named one.
                ("E1", "<f>SUM(A1:Data!A1)</f><v>1</v>"),
                // Reads the kept A2 by an edge, and E1 through OFFSET (no
                // edge): stale, not reads_kept.
                ("G1", "<f>A2+OFFSET(E1,0,0)</f><v>8</v>"),
                // Reads the kept A2 and is evaluated: reads_kept.
                ("H1", "<f>A2+1</f><v>8</v>"),
            ],
        ),
        // Kept: a function outside the crate's list.
        row(2, &[("A2", "<f>NOPE(1)</f><v>7</v>")]),
    ]
    .join("");
    let data = row(1, &[("A1", "<v>10</v>")]);
    let counts = book(Cursor::new(workbook("", &home, &data))).expect("read");
    let get = |k: &str| count(&counts, k);
    assert_eq!(get("whole.read"), 4, "{counts:?}");
    assert_eq!(get("whole.stale"), 1);
    assert_eq!(get("whole.reads_refused"), 1);
    assert_eq!(get("whole.agree.same_double"), 1);
    assert_eq!(get("whole.reads_kept"), 1);
}

#[test]
fn each_differ_cell_is_counted_by_its_cached_digits() {
    // Planning's ruling K 5.
    let home = row(
        1,
        &[
            ("A1", "<v>1</v>"),
            // Computed 2, cached 5 at one digit: not equal at that digit.
            ("B1", "<f>A1+1</f><v>5</v>"),
            // Computed 1/3, cached to 10 digits: equal at those digits.
            ("C1", "<f>A1/3</f><v>0.3333333333</v>"),
            // Computed 1/3, cached to 13 digits, the last wrong.
            ("D1", "<f>A1/3</f><v>0.3333333333334</v>"),
        ],
    );
    let counts = book(Cursor::new(workbook("", &home, ""))).expect("read");
    let get = |k: &str| count(&counts, k);
    assert_eq!(get("whole.differ"), 3, "{counts:?}");
    assert_eq!(get("whole.differ.digits.1_to_12.no"), 1);
    assert_eq!(get("whole.differ.digits.1_to_12.yes"), 1);
    assert_eq!(get("whole.differ.digits.13_to_15.no"), 1);
    let digits: u64 = counts
        .iter()
        .filter(|(k, _)| k.starts_with("whole.differ.digits."))
        .map(|(_, n)| *n)
        .sum();
    assert_eq!(digits, get("whole.differ"));
    assert!(keys().contains(&"whole.differ.digits.none.no_digits".to_string()));
}
