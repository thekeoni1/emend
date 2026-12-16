//! The cached values of the Cargo feature `cache`
//! (`specs/0065-calc-recalculation.md`, planning's rulings M 3, M 8 and
//! N 2), on byte-built worksheets: each test records edits, writes, and
//! compares the parts it names with the bytes the design gives, every
//! other part asserted untouched.

use super::*;
use crate::cache::Cached;

/// The worksheet after setting `value` beside the formula of `A1` in
/// `rows`; every other part untouched.
#[track_caller]
fn beside(rows: &str, value: Cached) -> String {
    edited_sheet(rows, |p| p.set_cached_value(SHEET, at("A1"), value))
}

#[test]
fn a_cached_value_is_written_beside_a_normal_formula_kept_byte_for_byte() {
    let f = "<f>B1*2</f>";
    let rows = |c: &str| format!("<row r=\"1\">{c}<c r=\"B1\"><v>2</v></c></row>");
    // A number: no `t`, the text a number takes; the read gives the same
    // double back.
    let out = beside(
        &rows(&format!("<c r=\"A1\" s=\"1\">{f}<v>4</v></c>")),
        Cached::Number(0.1 + 0.2),
    );
    assert_eq!(
        out,
        sheet_with(&rows(&format!(
            "<c r=\"A1\" s=\"1\">{f}<v>0.30000000000000004</v></c>"
        )))
    );
    // A text, escaped, replacing a number: `t="str"`.
    let out = beside(
        &rows(&format!("<c r=\"A1\">{f}<v>4</v></c>")),
        Cached::Text("a<b & \"c\"".to_string()),
    );
    assert_eq!(
        out,
        sheet_with(&rows(&format!(
            "<c r=\"A1\" t=\"str\">{f}<v>a&lt;b &amp; &quot;c&quot;</v></c>"
        )))
    );
    // A text with white space at either end: `xml:space="preserve"` on
    // `<v>` (specs/0066 ruling J 13); none inside alone.
    for (text, written) in [
        (" a", " xml:space=\"preserve\"> a"),
        ("a ", " xml:space=\"preserve\">a "),
        ("\ta", " xml:space=\"preserve\">\ta"),
        ("a\n", " xml:space=\"preserve\">a\n"),
        ("\ra", " xml:space=\"preserve\">&#13;a"),
        ("a b", ">a b"),
        ("", ">"),
    ] {
        let out = beside(
            &rows(&format!("<c r=\"A1\">{f}<v>4</v></c>")),
            Cached::Text(text.to_string()),
        );
        assert_eq!(
            out,
            sheet_with(&rows(&format!(
                "<c r=\"A1\" t=\"str\">{f}<v{written}</v></c>"
            ))),
            "{text:?}"
        );
    }
    // A boolean and an error.
    let out = beside(
        &rows(&format!("<c r=\"A1\">{f}<v>4</v></c>")),
        Cached::Boolean(true),
    );
    assert_eq!(
        out,
        sheet_with(&rows(&format!("<c r=\"A1\" t=\"b\">{f}<v>1</v></c>")))
    );
    let out = beside(
        &rows(&format!("<c r=\"A1\">{f}<v>4</v></c>")),
        Cached::Error("#DIV/0!".to_string()),
    );
    // Every error value is taken, the last two Excel's later ones.
    for error in crate::cache::ERRORS {
        let out = beside(
            &rows(&format!("<c r=\"A1\">{f}<v>4</v></c>")),
            Cached::Error(error.to_string()),
        );
        assert!(
            out.contains(&format!("t=\"e\">{f}<v>{error}</v>")),
            "{error}"
        );
    }
    assert!(crate::cache::ERRORS.contains(&"#UNKNOWN!"));
    assert_eq!(
        out,
        sheet_with(&rows(&format!("<c r=\"A1\" t=\"e\">{f}<v>#DIV/0!</v></c>")))
    );
    // A number replacing a text: the `t` goes.
    let out = beside(
        &rows(&format!("<c r=\"A1\" t=\"str\">{f}<v>x</v></c>")),
        Cached::Number(-2.5),
    );
    assert_eq!(
        out,
        sheet_with(&rows(&format!("<c r=\"A1\">{f}<v>-2.5</v></c>")))
    );
}

#[test]
fn the_formula_element_is_copied_as_written() {
    // Attributes, entities and whitespace inside `<f>` stay as they are.
    let f = "<f aca=\"0\" >IF(B1&gt;1,\"a\",  \"b\")</f>";
    let out = beside(
        &format!(
            "<row r=\"1\"><c r=\"A1\" t=\"str\">{f}<v>a</v></c><c r=\"B1\"><v>2</v></c></row>"
        ),
        Cached::Text("b".to_string()),
    );
    assert_eq!(
        out,
        sheet_with(&format!(
            "<row r=\"1\"><c r=\"A1\" t=\"str\">{f}<v>b</v></c><c r=\"B1\"><v>2</v></c></row>"
        ))
    );
}

#[test]
fn a_shared_master_and_a_member_take_a_cached_value() {
    let master = "<f t=\"shared\" ref=\"A1:A2\" si=\"0\">B1+1</f>";
    let member = "<f t=\"shared\" si=\"0\"/>";
    let rows = |a1: &str, a2: &str| {
        format!(
            "<row r=\"1\"><c r=\"A1\">{master}<v>{a1}</v></c><c r=\"B1\"><v>2</v></c></row>\
             <row r=\"2\"><c r=\"A2\">{member}<v>{a2}</v></c><c r=\"B2\"><v>5</v></c></row>"
        )
    };
    let out = edited_sheet(&rows("3", "6"), |p| {
        p.set_cached_value(SHEET, at("A1"), Cached::Number(30.0));
        p.set_cached_value(SHEET, at("A2"), Cached::Number(60.0));
    });
    assert_eq!(out, sheet_with(&rows("30", "60")));
}

#[test]
fn a_value_is_written_where_the_old_stood_or_after_the_formula() {
    // No `<v>`: after `<f>`.
    assert_eq!(
        beside(
            "<row r=\"1\"><c r=\"A1\"><f>1+1</f></c></row>",
            Cached::Number(2.0)
        ),
        sheet_with("<row r=\"1\"><c r=\"A1\"><f>1+1</f><v>2</v></c></row>")
    );
    // An empty `<v/>`, and an inline string, are replaced.
    assert_eq!(
        beside(
            "<row r=\"1\"><c r=\"A1\"><f>1+1</f><v/></c></row>",
            Cached::Number(2.0)
        ),
        sheet_with("<row r=\"1\"><c r=\"A1\"><f>1+1</f><v>2</v></c></row>")
    );
    assert_eq!(
        beside(
            "<row r=\"1\"><c r=\"A1\" t=\"inlineStr\"><f>\"x\"</f><is><t>x</t></is></c></row>",
            Cached::Text("y".to_string())
        ),
        sheet_with("<row r=\"1\"><c r=\"A1\" t=\"str\"><f>\"x\"</f><v>y</v></c></row>")
    );
    // A child after the value stays after it.
    assert_eq!(
        beside(
            "<row r=\"1\"><c r=\"A1\"><f>1+1</f><extLst><ext uri=\"u\"/></extLst></c></row>",
            Cached::Number(2.0)
        ),
        sheet_with(
            "<row r=\"1\"><c r=\"A1\"><f>1+1</f><v>2</v><extLst><ext uri=\"u\"/></extLst></c></row>"
        )
    );
}

#[test]
fn a_cell_without_a_normal_or_shared_formula_is_refused() {
    const NO_FORMULA: &str =
        "a cached value is set on a cell that holds no normal or shared formula";
    for rows in [
        // A value alone, an empty cell, no cell, no row.
        "<row r=\"1\"><c r=\"A1\"><v>1</v></c></row>",
        "<row r=\"1\"><c r=\"A1\" s=\"1\"/></row>",
        "<row r=\"1\"><c r=\"B1\"><v>1</v></c></row>",
        "<row r=\"2\"><c r=\"B2\"><v>1</v></c></row>",
        // An array formula and a data table.
        "<row r=\"1\"><c r=\"A1\"><f t=\"array\" ref=\"A1\">B1*2</f><v>1</v></c></row>",
        "<row r=\"1\"><c r=\"A1\"><f t=\"dataTable\" ref=\"A1:B2\" dt2D=\"0\" dtr=\"0\" r1=\"C1\"/><v>1</v></c></row>",
    ] {
        let error = refused_edit(rows, |p| {
            p.set_cached_value(SHEET, at("A1"), Cached::Number(1.0))
        });
        assert_package(error, NO_FORMULA);
    }
    // A cell inside an array formula's area, not its master.
    let error = refused_edit(
        "<row r=\"1\"><c r=\"A1\"><f t=\"array\" ref=\"A1:B1\">C1:D1</f><v>1</v></c><c r=\"B1\"><v>2</v></c></row>",
        |p| p.set_cached_value(SHEET, at("B1"), Cached::Number(1.0)),
    );
    assert_package(error, NO_FORMULA);
}

#[test]
fn a_value_the_format_cannot_carry_and_a_second_value_edit_are_refused() {
    let rows = "<row r=\"1\"><c r=\"A1\"><f>1+1</f><v>2</v></c></row>";
    for (value, message) in [
        (
            Cached::Number(f64::NAN),
            "a number that is not finite cannot be written",
        ),
        (
            Cached::Text("a\u{1}".to_string()),
            "a text holds a character XML cannot carry",
        ),
        (
            Cached::Error("#OOPS".to_string()),
            "a cached error is not an error value",
        ),
    ] {
        let error = refused_edit(rows, |p| p.set_cached_value(SHEET, at("A1"), value));
        assert_package(error, message);
    }
    let error = refused_edit(rows, |p| {
        p.set_cell(SHEET, at("A1"), Value::Number(3.0));
        p.set_cached_value(SHEET, at("A1"), Cached::Number(3.0));
    });
    assert_package(
        error,
        "a cached value is set on a cell that has a value edit",
    );
    let error = refused_edit(rows, |p| {
        p.replace_formula(SHEET, at("A1"), Value::Formula("1+2".to_string()))
    });
    assert_package(error, "a formula is replaced by a formula");
    // Through the quiet calls too: a value the format cannot carry, and a
    // cell in a shared formula.
    let error = refused_edit(rows, |p| {
        p.set_formula_with_value(
            SHEET,
            at("B1"),
            "1".to_string(),
            Cached::Number(f64::INFINITY),
        )
    });
    assert_package(error, "a number that is not finite cannot be written");
    let error = refused_edit(
        "<row r=\"1\"><c r=\"A1\"><f t=\"shared\" ref=\"A1:A2\" si=\"0\">1</f><v>1</v></c></row>",
        |p| p.replace_formula(SHEET, at("A1"), Value::Number(1.0)),
    );
    assert_package(
        error,
        "a cell in a shared, array or data table formula cannot be edited",
    );
}

#[test]
fn a_cached_value_leaves_the_chain_and_the_flag() {
    let parts = chain_with_formula();
    let output = edited_output(parts.clone(), |p| {
        p.set_cached_value(SHEET, at("A1"), Cached::Number(5.0))
    });
    assert_untouched(&output, &parts, &[SHEET]);
    assert_part(
        &output,
        SHEET,
        &sheet_with(
            "<row r=\"1\"><c r=\"A1\" s=\"1\"><f>B1*2</f><v>5</v></c><c r=\"B1\"><v>2</v></c></row>",
        ),
    );
}

#[test]
fn a_new_formula_with_its_value_drops_the_chain_and_not_the_flag() {
    // Ruling N 2: the chain's three places change and nothing else; the
    // workbook part is untouched.
    let parts = chain_with_formula();
    let output = edited_output(parts.clone(), |p| {
        p.set_formula_with_value(SHEET, at("C1"), "B1+1".to_string(), Cached::Number(3.0));
    });
    assert_chain_gone(&output);
    assert_part(
        &output,
        SHEET,
        &sheet_with(
            "<row r=\"1\"><c r=\"A1\" s=\"1\"><f>B1*2</f><v>4</v></c><c r=\"B1\"><v>2</v></c>\
             <c r=\"C1\"><f>B1+1</f><v>3</v></c></row>",
        ),
    );
    assert_untouched(
        &output,
        &parts,
        &[
            b"[Content_Types].xml",
            b"xl/_rels/workbook.xml.rels",
            b"xl/calcChain.xml",
            SHEET,
        ],
    );
    let mut package = Package::open(Cursor::new(output)).expect("the output opens");
    let workbook = package.workbook().expect("the workbook");
    assert!(workbook.calc_chain.is_none());
    assert!(!workbook.full_calc_on_load);
    // Over an existing formula, with a text value: the same.
    let output = edited_output(parts.clone(), |p| {
        p.set_formula_with_value(
            SHEET,
            at("A1"),
            "\"x\"".to_string(),
            Cached::Text("x".into()),
        );
    });
    assert_chain_gone(&output);
    assert_part(
        &output,
        SHEET,
        &sheet_with(
            "<row r=\"1\"><c r=\"A1\" s=\"1\" t=\"str\"><f>\"x\"</f><v>x</v></c>\
             <c r=\"B1\"><v>2</v></c></row>",
        ),
    );
    assert_untouched(
        &output,
        &parts,
        &[
            b"[Content_Types].xml",
            b"xl/_rels/workbook.xml.rels",
            b"xl/calcChain.xml",
            SHEET,
        ],
    );
}

#[test]
fn a_formula_replaced_by_a_value_drops_the_chain_and_not_the_flag() {
    let parts = chain_with_formula();
    let output = edited_output(parts.clone(), |p| {
        p.replace_formula(SHEET, at("A1"), Value::Number(5.0))
    });
    assert_chain_gone(&output);
    assert_part(
        &output,
        SHEET,
        &sheet_with("<row r=\"1\"><c r=\"A1\" s=\"1\"><v>5</v></c><c r=\"B1\"><v>2</v></c></row>"),
    );
    assert_untouched(
        &output,
        &parts,
        &[
            b"[Content_Types].xml",
            b"xl/_rels/workbook.xml.rels",
            b"xl/calcChain.xml",
            SHEET,
        ],
    );
    // A cell that held no formula: the sheet alone changes.
    let output = edited_output(parts.clone(), |p| {
        p.replace_formula(SHEET, at("B1"), Value::Number(7.0))
    });
    assert_untouched(&output, &parts, &[SHEET]);
}

#[test]
fn a_quiet_formula_edit_without_a_chain_changes_the_sheet_alone() {
    // Ruling Q 4: with no calculation chain there is nothing to drop, and
    // the flag is not set, so the sheet alone changes.
    let parts =
        with_rows("<row r=\"1\"><c r=\"A1\"><f>B1*2</f><v>4</v></c><c r=\"B1\"><v>2</v></c></row>");
    let output = edited_output(parts.clone(), |p| {
        p.set_formula_with_value(SHEET, at("C1"), "B1+1".to_string(), Cached::Number(3.0));
    });
    assert_untouched(&output, &parts, &[SHEET]);
    assert_part(
        &output,
        SHEET,
        &sheet_with(
            "<row r=\"1\"><c r=\"A1\"><f>B1*2</f><v>4</v></c><c r=\"B1\"><v>2</v></c>\
             <c r=\"C1\"><f>B1+1</f><v>3</v></c></row>",
        ),
    );
    let output = edited_output(parts.clone(), |p| {
        p.replace_formula(SHEET, at("A1"), Value::Number(5.0))
    });
    assert_untouched(&output, &parts, &[SHEET]);
    assert_part(
        &output,
        SHEET,
        &sheet_with("<row r=\"1\"><c r=\"A1\"><v>5</v></c><c r=\"B1\"><v>2</v></c></row>"),
    );
}

#[test]
fn check_refuses_what_the_write_refuses() {
    // Ruling Q 5: the check a caller can run first gives the write's
    // refusals.
    assert!(Cached::Number(f64::NAN).check().is_err());
    assert!(Cached::Number(f64::INFINITY).check().is_err());
    assert!(Cached::Text("a\u{1}".into()).check().is_err());
    assert!(Cached::Error("#OOPS!".into()).check().is_err());
    assert!(Cached::Number(1.5).check().is_ok());
    assert!(Cached::Text("a".into()).check().is_ok());
}

#[test]
fn emends_own_formula_edits_keep_the_rule_with_the_feature_on() {
    // Ruling N 2: through `set_cell` the rule drops the chain and sets the
    // flag, as it does without the feature
    // (`a_written_formula_drops_the_chain_and_sets_the_flag`,
    // `replacing_a_normal_formula_drops_the_chain_in_the_same_write`).
    let parts = chain_with_formula();
    for edit in [Value::Formula("B1+1".to_string()), Value::Number(5.0)] {
        let at_cell = if matches!(edit, Value::Formula(_)) {
            "C1"
        } else {
            "A1"
        };
        let output = edited_output(parts.clone(), |p| p.set_cell(SHEET, at(at_cell), edit));
        assert_chain_gone(&output);
        assert_part(&output, WORKBOOK, &flagged_workbook());
    }
    // A quiet edit beside one of emend's own: the rule as emend's.
    let output = edited_output(parts.clone(), |p| {
        p.set_formula_with_value(SHEET, at("C1"), "1".to_string(), Cached::Number(1.0));
        p.set_cell(SHEET, at("D1"), Value::Formula("2".to_string()));
    });
    assert_chain_gone(&output);
    assert_part(&output, WORKBOOK, &flagged_workbook());
    // A later `set_cell` of the same reference wins over a quiet edit.
    let output = edited_output(parts.clone(), |p| {
        p.set_formula_with_value(SHEET, at("C1"), "1".to_string(), Cached::Number(1.0));
        p.set_cell(SHEET, at("C1"), Value::Formula("2".to_string()));
    });
    assert_part(&output, WORKBOOK, &flagged_workbook());
}
