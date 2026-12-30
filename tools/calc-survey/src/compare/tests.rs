//! Tests of the comparison over small fictional workbooks: two worksheets,
//! Home and Data, and a shared strings table.

use super::*;
use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;

/// A fictional workbook: Home's row 1 holds `home`, Data's row 1 holds
/// `data` (the `<c>` elements as given); the shared strings are "ab" (0)
/// and "3" (1); the defined name Rate.
fn book_of(home: &str, data: &str) -> Cursor<Vec<u8>> {
    book_with_app(home, data, None)
}

/// As [`book_of`], with a `docProps/app.xml` entry holding `app` when given.
pub(crate) fn book_with_app(home: &str, data: &str, app: Option<&str>) -> Cursor<Vec<u8>> {
    book_with_entry(home, data, app.map(|a| ("docProps/app.xml", a)))
}

/// As [`book_of`], with one more package entry, its name and text, when
/// given.
fn book_with_entry(home: &str, data: &str, entry: Option<(&str, &str)>) -> Cursor<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default();
    let sheet = |cells: &str| {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1">{cells}</row></sheetData></worksheet>"#
        )
    };
    let parts: [(&str, String); 7] = [
        (
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/></Types>"#.to_string(),
        ),
        (
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#.to_string(),
        ),
        (
            "xl/workbook.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Home" sheetId="1" r:id="rId1"/><sheet name="Data" sheetId="2" r:id="rId2"/></sheets><definedNames><definedName name="Rate">Home!$A$1</definedName></definedNames></workbook>"#.to_string(),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#.to_string(),
        ),
        (
            "xl/sharedStrings.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="2" uniqueCount="2"><si><t>ab</t></si><si><t>3</t></si></sst>"#.to_string(),
        ),
        ("xl/worksheets/sheet1.xml", sheet(home)),
        ("xl/worksheets/sheet2.xml", sheet(data)),
    ];
    if let Some((name, text)) = entry {
        zip.start_file(name, opts).expect("start");
        zip.write_all(text.as_bytes()).expect("write");
    }
    for (name, data) in parts {
        zip.start_file(name, opts).expect("start");
        zip.write_all(data.as_bytes()).expect("write");
    }
    let mut cursor = zip.finish().expect("finish");
    cursor.set_position(0);
    cursor
}

fn run(home: &str, data: &str) -> Counts {
    book(book_of(home, data)).expect("the fictional workbook reads")
}

fn n(c: &Counts, key: &str) -> u64 {
    c.get(key).copied().unwrap_or(0)
}

#[test]
fn only_the_plans_part2_cells_are_read() {
    // A part2 formula; a function (part3_4); a defined name (part5); no
    // cached value (kept); a shared member (part5); an array (kept).
    let c = run(
        r#"<c r="A1"><v>2</v></c><c r="B1"><f>A1*3</f><v>6</v></c><c r="C1"><f>ROUND(A1,0)</f><v>2</v></c><c r="D1"><f>Rate+1</f><v>3</v></c><c r="E1"><f>A1+1</f></c><c r="F1"><f t="shared" ref="F1:G1" si="0">A1+1</f><v>3</v></c><c r="G1"><f t="shared" si="0"/><v>3</v></c><c r="H1"><f t="array" ref="H1">A1</f><v>2</v></c>"#,
        "",
    );
    assert_eq!(n(&c, "compare.read"), 2);
    assert_eq!(n(&c, "compare.evaluated"), 2);
    assert_eq!(n(&c, "agree.same_double"), 2);
}

#[test]
fn the_survey_and_the_comparison_count_the_same_part2_cells() {
    let home = r#"<c r="A1"><v>2</v></c><c r="B1"><f>A1*3</f><v>6</v></c><c r="C1"><f>Data!A1&amp;"x"</f><v>1x</v></c><c r="D1"><f>[1]Ext!A1</f><v>1</v></c><c r="E1"><f>"open</f><v>1</v></c><c r="F1"><f>A1 B1</f><v>1</v></c>"#;
    let data = r#"<c r="A1"><v>1</v></c><c r="B1"><f>Home!A1-1</f><v>1</v></c>"#;
    let survey = crate::book::survey(book_of(home, data)).expect("reads");
    let c = run(home, data);
    assert_eq!(n(&c, "compare.read"), n(&survey, "plan.part2"));
    assert_eq!(n(&c, "compare.read"), 4);
}

#[test]
fn precedents_are_read_from_each_kind_of_cached_value_and_another_sheet() {
    let c = run(
        r#"<c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c><c r="C1" t="b"><v>1</v></c><c r="D1" t="e"><v>#N/A</v></c><c r="E1" t="inlineStr"><is><t>q</t></is></c><c r="F1" t="str"><f>A1&amp;E1</f><v>abq</v></c><c r="G1"><f>B1*2+C1</f><v>7</v></c><c r="H1" t="e"><f>D1+1</f><v>#N/A</v></c><c r="I1"><f>Data!A1+Z9</f><v>4</v></c><c r="J1" t="b"><f>'Data'!B1=TRUE</f><v>0</v></c>"#,
        r#"<c r="A1"><v>4</v></c><c r="B1" t="str"><v>TRUE</v></c>"#,
    );
    assert_eq!(n(&c, "compare.read"), 5);
    assert_eq!(n(&c, "agree.text"), 1);
    assert_eq!(n(&c, "agree.same_double"), 2);
    assert_eq!(n(&c, "agree.error"), 1);
    // A text "TRUE" compared with a boolean is not equal.
    assert_eq!(n(&c, "agree.boolean"), 1);
}

#[test]
fn agreement_to_15_digits_and_a_number_difference_with_its_gap_and_holds() {
    let c = run(
        r#"<c r="A1"><v>0.1</v></c><c r="B1"><f>A1+0.2</f><v>0.30000000000000004</v></c><c r="C1"><f>A1+0.2</f><v>0.3</v></c><c r="D1"><f>A1*2</f><v>0.3</v></c><c r="E1"><f>A1-0.1</f><v>1E-3</v></c>"#,
        "",
    );
    assert_eq!(n(&c, "agree.same_double"), 1);
    assert_eq!(n(&c, "agree.digits_15"), 1);
    assert_eq!(n(&c, "differ.number"), 2);
    assert_eq!(n(&c, "gap.1e-3_to_1"), 1);
    assert_eq!(n(&c, "gap.1_or_more"), 1);
    assert_eq!(n(&c, "gap.computed_zero"), 1);
    assert_eq!(n(&c, "differ.number.holds.multiply"), 1);
    assert_eq!(n(&c, "differ.number.holds.subtract"), 1);
    assert_eq!(n(&c, "differ.number.holds.reference"), 2);
    assert_eq!(n(&c, "differ.number.holds.number"), 2);
}

#[test]
fn the_gap_against_the_operands_shows_cancellation() {
    // Ruling L 2 (a): 1000000 - 999999.9 cancels; the gap is about 2e-10 of
    // the result but about 2e-17 of the largest operand.
    let c = run(
        r#"<c r="A1"><v>1000000</v></c><c r="B1"><v>999999.9</v></c><c r="C1"><f>A1-B1</f><v>0.1</v></c>"#,
        "",
    );
    assert_eq!(n(&c, "differ.number"), 1);
    assert_eq!(n(&c, "gap.1e-12_to_1e-9"), 1);
    assert_eq!(n(&c, "opgap.under_1e-15"), 1);
    assert_eq!(n(&c, "differ.number.formula_precedent"), 0);
}

#[test]
fn a_literal_counts_as_an_operand_and_a_formula_precedent_is_counted() {
    // Ruling L 2 (a) and (b): Data!A1 is a formula cell (2); 2*3 = 6 against
    // a cached 7; the largest operand is the literal 3.
    let c = run(
        r#"<c r="B1"><f>Data!A1*3</f><v>7</v></c><c r="C1"><f>Z9+0</f><v>1</v></c>"#,
        r#"<c r="A1"><f>1+1</f><v>2</v></c>"#,
    );
    assert_eq!(n(&c, "differ.number"), 2);
    assert_eq!(n(&c, "opgap.1e-3_to_1"), 1);
    assert_eq!(n(&c, "differ.number.formula_precedent"), 1);
    // Z9 is empty and the literal is 0: no operand above 0.
    assert_eq!(n(&c, "opgap.no_magnitude"), 1);
}

#[test]
fn a_gap_falls_in_one_band_each() {
    assert_eq!(gap_band(0.0), "gap.under_1e-15");
    assert_eq!(gap_band(1e-15), "gap.1e-15_to_1e-12");
    assert_eq!(gap_band(5e-10), "gap.1e-12_to_1e-9");
    assert_eq!(gap_band(1e-6), "gap.1e-6_to_1e-3");
    assert_eq!(gap_band(0.5), "gap.1e-3_to_1");
    assert_eq!(gap_band(1.0), "gap.1_or_more");
    assert_eq!(gap_band(2.0), "gap.1_or_more");
}

#[test]
fn differences_of_text_boolean_error_kind_and_error_against_value() {
    let c = run(
        r#"<c r="A1" t="str"><f>"a"&amp;"b"</f><v>AB</v></c><c r="B1" t="b"><f>1=1</f><v>0</v></c><c r="C1" t="e"><f>1/0</f><v>#N/A</v></c><c r="D1" t="str"><f>1+1</f><v>2</v></c><c r="E1" t="e"><f>1+1</f><v>#VALUE!</v></c><c r="F1"><f>"a"&amp;"b"</f><v/></c>"#,
        "",
    );
    assert_eq!(n(&c, "differ.text"), 1);
    assert_eq!(n(&c, "differ.boolean"), 1);
    assert_eq!(n(&c, "differ.error"), 1);
    assert_eq!(n(&c, "differ.error.div0_na"), 1);
    assert_eq!(n(&c, "differ.kind"), 2);
    assert_eq!(n(&c, "differ.kind.number_text"), 1);
    assert_eq!(n(&c, "differ.kind.text_empty"), 1);
    assert_eq!(n(&c, "differ.error_value"), 1);
    assert_eq!(n(&c, "differ.error_value.number_error"), 1);
}

#[test]
fn refusals_by_class_and_the_callers_reasons() {
    let c = run(
        r#"<c r="A1" t="d"><v>2026-01-01</v></c><c r="B1"><f>A1:A2</f><v>1</v></c><c r="C1"><f>A1+1</f><v>1</v></c><c r="D1"><f>Nowhere!A1+1</f><v>1</v></c><c r="E1"><f>Data:Home!A1+1</f><v>1</v></c>"#,
        r#"<c r="A1"><v>x</v></c><c r="B1"><f>A1+1</f><v>1</v></c>"#,
    );
    // B1's area takes the own row since P4, A1, a date: refused.
    assert_eq!(n(&c, "compare.refused"), 5);
    assert_eq!(n(&c, "refused.area"), 0);
    assert_eq!(n(&c, "refused.cell_refused"), 5);
    assert_eq!(n(&c, "cell_refused.date"), 2);
    assert_eq!(n(&c, "cell_refused.unknown_sheet"), 1);
    assert_eq!(n(&c, "cell_refused.sheet_range"), 1);
    assert_eq!(n(&c, "cell_refused.unreadable"), 1);
}

#[test]
fn the_keys_are_fixed_and_name_every_class() {
    let keys = keys();
    // A listed function's name, upper case, is the part after `first.fn.`
    // (one of the first set) or `second.fn.` or `third.fn.` (one of the
    // 52).
    assert!(keys.iter().all(|k| {
        let of_52 = k
            .strip_prefix("second.fn.")
            .or_else(|| k.strip_prefix("third.fn."));
        let (fixed, name, of_set) = match (k.strip_prefix("first.fn."), of_52) {
            (Some(rest), _) => rest
                .split_once('.')
                .map_or((k.as_str(), "", true), |(f, w)| {
                    (w, f, crate::byfunction::FIRST_SET.contains(&f))
                }),
            (_, Some(rest)) => rest
                .split_once('.')
                .map_or((k.as_str(), "", true), |(f, w)| {
                    (w, f, crate::byfunction::corpus_functions().any(|g| g == f))
                }),
            _ => (k.as_str(), "", false),
        };
        of_set == !name.is_empty()
            && fixed.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b'-')
            })
    }));
    // Every class the evaluator gives; the graph's cycle is --whole's alone
    // (specs/0065 ruling I 12).
    assert!(!keys.iter().any(|k| k.ends_with("refused.cycle")));
    for class in super::evaluator_classes() {
        for set in ["", "first.", "second.", "third."] {
            assert!(keys.contains(&format!("{set}refused.{}", class.key())));
            let by = if set.is_empty() { "part2." } else { set };
            assert!(keys.contains(&format!("by.{by}excel.refused.{}", class.key())));
        }
    }
    for set in ["second", "third"] {
        assert!(keys.contains(&format!("{set}.compare.member_out_of_grid")));
        assert_eq!(
            keys.iter()
                .filter(|k| k.starts_with(&format!("{set}.fn.")))
                .count(),
            52 * 3
        );
    }
    let mut sorted = keys.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), keys.len());
}

#[test]
fn a_package_that_is_not_a_workbook_is_unreadable() {
    assert!(book(Cursor::new(b"not a zip".to_vec())).is_err());
}

#[test]
fn the_printout_holds_ids_keys_and_counts_alone() {
    let c = run(
        r#"<c r="A1" t="s"><v>0</v></c><c r="B1" t="str"><f>A1&amp;"zz"</f><v>abzz</v></c>"#,
        "",
    );
    let mut out = Vec::new();
    let whole = crate::print_compare(&[("000000000001".to_string(), Ok(c))], 0, &mut out);
    let out = String::from_utf8(out).expect("utf-8");
    assert!(whole);
    assert!(!out.contains("abzz") && !out.contains("Home") && !out.contains("B1"));
    assert!(out.contains("000000000001\tagree.text\t1\n"));
    assert!(out.contains("summary\tformulas_read\t1\n"));
    assert!(out.contains("summary\twhole\tyes\n"));
    for line in out.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 3, "{line}");
    }
}

#[test]
fn the_stored_digits_of_a_numbers_text() {
    let cases: &[(&str, Option<u8>)] = &[
        ("0", Some(0)),
        ("1200", Some(2)),
        ("1.50", Some(3)),
        ("0.000123", Some(3)),
        ("-1.2345678901234567E-5", Some(17)),
        ("123456789012345", Some(15)),
        ("1E+20", Some(1)),
        ("0.30000000000000004", Some(17)),
        ("2.5", Some(2)),
        ("abc", None),
        ("1e", None),
        ("1.2.3", None),
        ("", None),
        (".", None),
    ];
    for (text, want) in cases {
        assert_eq!(stored_digits(text), *want, "{text:?}");
    }
    assert_eq!(digit_band(0), "1_to_12");
    assert_eq!(digit_band(12), "1_to_12");
    assert_eq!(digit_band(13), "13_to_15");
    assert_eq!(digit_band(15), "13_to_15");
    assert_eq!(digit_band(16), "16");
    assert_eq!(digit_band(17), "17_or_more");
}

#[test]
fn the_digit_bands_by_outcome_and_of_the_precedents() {
    // Ruling M (a) and (b). A1 is stored with 1 digit, E1 with 15.
    let c = run(
        r#"<c r="A1"><v>0.1</v></c><c r="E1"><v>123456789.123456</v></c><c r="B1"><f>A1*3</f><v>0.30000000000000004</v></c><c r="C1"><f>A1*3</f><v>0.3</v></c><c r="D1"><f>A1+E1</f><v>5</v></c><c r="F1"><f>2+3</f><v>6</v></c>"#,
        "",
    );
    assert_eq!(n(&c, "digits.cached.same_double.17_or_more"), 1);
    assert_eq!(n(&c, "digits.cached.digits_15.1_to_12"), 1);
    assert_eq!(n(&c, "digits.cached.differ.1_to_12"), 2);
    assert_eq!(n(&c, "digits.precedent_fewest.1_to_12"), 1);
    assert_eq!(n(&c, "digits.precedent_most.13_to_15"), 1);
    assert_eq!(n(&c, "digits.precedent_none"), 1);
}

#[test]
fn the_producer_is_read_from_the_extended_properties() {
    // Ruling M (c): one key per workbook; the text is never kept.
    let app = |body: &str| {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties">{body}</Properties>"#
        )
    };
    let producer_of = |app: Option<String>| {
        let c = book(book_with_app("", "", app.as_deref())).expect("reads");
        ["producer.excel", "producer.other", "producer.absent"]
            .into_iter()
            .filter(|k| n(&c, k) == 1)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        producer_of(Some(app("<Application>Microsoft Excel</Application>"))),
        ["producer.excel"]
    );
    assert_eq!(
        producer_of(Some(app("<Application>SomeOtherTool</Application>"))),
        ["producer.other"]
    );
    assert_eq!(
        producer_of(Some(app("<DocSecurity>0</DocSecurity>"))),
        ["producer.absent"]
    );
    assert_eq!(producer_of(None), ["producer.absent"]);
    assert_eq!(application("<ap:Application>X</ap:Application>"), Some("X"));
    let mut out = Vec::new();
    let c = book(book_with_app(
        "",
        "",
        Some(&app("<Application>SomeOtherTool</Application>")),
    ))
    .expect("reads");
    crate::print_compare(&[("000000000001".to_string(), Ok(c))], 0, &mut out);
    assert!(
        !String::from_utf8(out)
            .expect("utf-8")
            .contains("SomeOtherTool")
    );
}

#[test]
fn the_application_element_is_matched_by_its_exact_local_name() {
    // specs/0062 ruling O 2: with or without attributes, with or without a
    // prefix; a name that only ends in Application is passed over.
    assert_eq!(application("<Application>X</Application>"), Some("X"));
    assert_eq!(
        application(r#"<Application xml:space="preserve">X</Application>"#),
        Some("X")
    );
    assert_eq!(
        application("<ap:Application a=\"1\">X</ap:Application>"),
        Some("X")
    );
    assert_eq!(
        application("<xApplication>Y</xApplication><Application>X</Application>"),
        Some("X")
    );
    assert_eq!(application("<ApplicationName>Y</ApplicationName>"), None);
    assert_eq!(application("</Application><Company>Y</Company>"), None);
    assert_eq!(application("<Application/>"), Some(""));
    assert_eq!(application("<Application />"), Some(""));
    assert_eq!(application("<a:b:Application>Y</a:b:Application>"), None);
    assert_eq!(application("<DocSecurity>0</DocSecurity>"), None);
}

/// Two rows of Home: `row1` and `row2` (the `<c>` elements as given).
fn run_rows(row1: &str, row2: &str) -> Counts {
    run(&format!(r#"{row1}</row><row r="2">{row2}"#), "")
}

#[test]
fn a_shared_formula_is_moved_by_its_members_place() {
    // specs/0063 P4: each component not held by `$` moves; off the sheet,
    // none.
    assert_eq!(
        translate("A1+$B$2+C$3+$D4", 2, 1).as_deref(),
        Some("B3+$B$2+D$3+$D6")
    );
    assert_eq!(translate("SUM(A:A)", 5, 1).as_deref(), Some("SUM(B:B)"));
    assert_eq!(translate("SUM(1:2)", 1, 3).as_deref(), Some("SUM(2:3)"));
    assert_eq!(
        translate("Data!A1&\"A1\"", 1, 0).as_deref(),
        Some("Data!A2&\"A1\"")
    );
    assert_eq!(translate("A1", 0, 0).as_deref(), Some("A1"));
    // The sheet's edges: one inside, at, one past.
    assert_eq!(translate("A1048575", 1, 0).as_deref(), Some("A1048576"));
    assert_eq!(translate("A1048575", 2, 0), None);
    assert_eq!(translate("XFC1", 0, 1).as_deref(), Some("XFD1"));
    assert_eq!(translate("XFC1", 0, 2), None);
    assert_eq!(translate("A2", -1, 0).as_deref(), Some("A1"));
    assert_eq!(translate("A2", -2, 0), None);
    assert_eq!(translate("\"", 1, 0), None);
    for (n, l) in [
        (1, "A"),
        (26, "Z"),
        (27, "AA"),
        (702, "ZZ"),
        (703, "AAA"),
        (16384, "XFD"),
    ] {
        assert_eq!(letters(n), l);
    }
}

#[test]
fn the_first_set_cells_are_read_beside_part_twos_members_included() {
    // B1 and G1 call first-set functions; C1 is part 2's; D1 holds a name;
    // E1 is a shared master over E1:F1 and F1 its member, SUM(B1) there.
    let c = run(
        r#"<c r="A1"><v>2</v></c><c r="B1"><f>SUM(A1)</f><v>2</v></c><c r="C1"><f>A1*3</f><v>6</v></c><c r="D1"><f>SUM(A1)+Rate</f><v>4</v></c><c r="E1"><f t="shared" ref="E1:F1" si="0">SUM(A1)</f><v>2</v></c><c r="F1"><f t="shared" si="0"/><v>2</v></c><c r="G1"><f>ROUND(A1,0)</f><v>2</v></c>"#,
        "",
    );
    assert_eq!(n(&c, "compare.read"), 1);
    assert_eq!(n(&c, "first.compare.read"), 4);
    assert_eq!(n(&c, "first.agree.same_double"), 4);
    assert_eq!(n(&c, "by.first.absent.read"), 4);
    assert_eq!(n(&c, "by.first.absent.evaluated"), 4);
    assert_eq!(n(&c, "by.first.absent.agree.same_double"), 4);
    assert_eq!(n(&c, "by.part2.absent.read"), 1);
    assert_eq!(n(&c, "first.fn.SUM.read"), 3);
    assert_eq!(n(&c, "first.fn.ROUND.read"), 1);
    // A member read as its master's text unmoved would be SUM(A1) = 2 too;
    // one whose cached value is that of SUM(B1) tells the two apart.
    let c = run(
        r#"<c r="A1"><v>2</v></c><c r="B1"><v>5</v></c><c r="C1"><f t="shared" ref="C1:D1" si="0">SUM(A1)</f><v>2</v></c><c r="D1"><f t="shared" si="0"/><v>5</v></c>"#,
        "",
    );
    assert_eq!(n(&c, "first.agree.same_double"), 2);
    // A member moved off the sheet is read and not evaluated.
    let c = run(
        r#"<c r="XFC1"><f t="shared" ref="XFC1:XFD1" si="0">SUM(XFD1)</f><v>0</v></c><c r="XFD1"><f t="shared" si="0"/><v>0</v></c>"#,
        "",
    );
    assert_eq!(n(&c, "first.compare.read"), 2);
    assert_eq!(n(&c, "first.compare.member_out_of_grid"), 1);
    assert_eq!(n(&c, "by.first.absent.member_out_of_grid"), 1);
    assert_eq!(n(&c, "first.compare.evaluated"), 1);
}

#[test]
fn the_second_set_cells_are_read_beside_the_others_members_included() {
    // specs/0064 P3: C1, D1 and the shared G1:H1 call a part 4 function,
    // all their functions among the 52; E1 is the first set's; F1 holds a
    // name. H1 is G1's member, LEN(B1) there.
    let c = run(
        r#"<c r="A1"><v>2</v></c><c r="B1"><v>12345</v></c><c r="C1"><f>LEN(A1)</f><v>1</v></c><c r="D1"><f>SUM(A1)+LEN(A1)</f><v>3</v></c><c r="E1"><f>SUM(A1)</f><v>2</v></c><c r="F1"><f>LEN(A1)+Rate</f><v>3</v></c><c r="G1"><f t="shared" ref="G1:H1" si="0">LEN(A1)</f><v>1</v></c><c r="H1"><f t="shared" si="0"/><v>5</v></c>"#,
        "",
    );
    assert_eq!(n(&c, "compare.read"), 0);
    assert_eq!(n(&c, "first.compare.read"), 1);
    assert_eq!(n(&c, "second.compare.read"), 4);
    assert_eq!(n(&c, "second.agree.same_double"), 4);
    assert_eq!(n(&c, "by.second.absent.read"), 4);
    assert_eq!(n(&c, "by.second.absent.evaluated"), 4);
    assert_eq!(n(&c, "second.fn.LEN.read"), 4);
    assert_eq!(n(&c, "second.fn.SUM.read"), 1);
    // A difference and a refusal, by function.
    let c = run(
        r#"<c r="A1"><f>LEN("ab")</f><v>3</v></c><c r="B1"><f>TEXT(1,"[Red]0")</f><v>0</v></c>"#,
        "",
    );
    assert_eq!(n(&c, "second.differ.number"), 1);
    assert_eq!(n(&c, "second.fn.LEN.differ"), 1);
    assert_eq!(n(&c, "second.refused.format_code_not_read"), 1);
    assert_eq!(n(&c, "second.fn.TEXT.refused"), 1);
    assert_eq!(n(&c, "by.second.absent.refused.format_code_not_read"), 1);
}

#[test]
fn the_criteria_operands_are_counted_by_kind() {
    // Shared string 0 is "ab". Each criterion argument once.
    let c = criteria_book(book_of(
        r#"<c r="A1"><v>1</v></c><c r="B1" t="s"><v>0</v></c><c r="C1"><f>COUNTIF(A:A,"&gt;=2020-01-15")</f><v>0</v></c><c r="D1"><f>SUMIF(A:A,B1)</f><v>0</v></c><c r="E1"><f>COUNTIFS(A:A,1,A:A,"=1/2/2020")</f><v>0</v></c><c r="F1"><f>COUNTIF(A:A,)</f><v>0</v></c><c r="G1"><f>AVERAGEIF(A:A,Rate)</f><v>0</v></c><c r="H1"><f>COUNTIF(A:A,"&lt;&gt;")</f><v>0</v></c><c r="I1"><f>COUNTIF(A:A,"5")</f><v>0</v></c><c r="J1"><f>COUNTIF(A:A,Z1)</f><v>0</v></c><c r="K1"><f>SUM(A1)</f><v>1</v></c>"#,
        "",
    ))
    .expect("read");
    let k = |kind: &str| n(&c, &format!("criteria.operand.absent.{kind}"));
    assert_eq!(n(&c, "criteria.cells.absent"), 8);
    assert_eq!(k("text.serial"), 1);
    assert_eq!(k("text.no_date"), 1);
    // E1's 1, G1's name (Home!$A$1, which holds 1), and J1's empty Z1,
    // which the evaluator gives as 0.
    assert_eq!(k("number"), 3);
    assert_eq!(k("text.not_read"), 1);
    assert_eq!(k("missing"), 1);
    // The caller gives G1's name since specs/0065 ruling D 6.
    assert_eq!(k("refused.name"), 0);
    assert_eq!(k("text.empty"), 1);
    assert_eq!(k("text.number"), 1);
    assert_eq!(k("empty"), 0);
    let all: u64 = c
        .iter()
        .filter(|(key, _)| key.starts_with("criteria.operand."))
        .map(|(_, v)| *v)
        .sum();
    assert_eq!(all, 9);
    for key in c.keys() {
        assert!(criteria_keys().contains(key), "{key}");
    }
}

#[test]
fn the_caller_gives_the_own_cell_the_cells_in_use_and_subtotals() {
    let c = run_rows(
        r#"<c r="A1"><v>1</v></c><c r="B1"><f>SUBTOTAL(9,A1)</f><v>1</v></c><c r="C1"><f>SUBTOTAL(9,A1:B2)</f><v>4</v></c><c r="D1"><f>ROW()+COLUMN()</f><v>5</v></c><c r="E1"><f>COUNTIF(Z:Z,"")</f><v>1048576</v></c><c r="F1"><f>COUNTIF(A:A,"")</f><v>1048574</v></c>"#,
        r#"<c r="A2"><v>3</v></c><c r="B2"><f t="shared" ref="B2" si="0">SUBTOTAL(9,A2)</f><v>3</v></c>"#,
    );
    // C1 skips B1 and B2, which hold SUBTOTAL: 1 + 3. D1 is row 1, column
    // 4. E1: column Z past the cells in use; F1: A1 and A2 in use.
    assert_eq!(n(&c, "first.compare.read"), 6);
    assert_eq!(n(&c, "first.agree.same_double"), 6);
    // Part 2's area takes the own row.
    let c = run_rows(
        r#"<c r="A1"><v>7</v></c><c r="B1"><f>A1:A2</f><v>7</v></c>"#,
        r#"<c r="A2"><v>8</v></c><c r="B2"><f>A1:A2</f><v>8</v></c>"#,
    );
    assert_eq!(n(&c, "compare.read"), 2);
    assert_eq!(n(&c, "agree.same_double"), 2);
    assert_eq!(n(&c, "by.part2.absent.evaluated"), 2);
}

#[test]
fn a_refused_call_is_named_only_when_it_is_one_of_the_52() {
    let values = Book {
        sheets: HashMap::new(),
        used: HashMap::new(),
        raw: HashMap::new(),
        epoch: eval::Epoch::Y1900,
        today: None,
        index: HashMap::new(),
        others: HashSet::new(),
        names: HashMap::new(),
        tables: Vec::new(),
    };
    let cell = |text: &str| Candidate {
        own: String::new(),
        text: Some(text.to_string()),
        at: (1, 1),
        value: Ok(Value::Number(1.0)),
        digits: None,
        functions: BTreeSet::new(),
        array: false,
    };
    let mut c = Counts::new();
    count_one(&cell("ROUND(1)"), "first", "excel", &values, &mut c);
    count_one(&cell("NOPE(1)"), "first", "excel", &values, &mut c);
    // LEFT with three arguments: one of the 52, refused by its count (each
    // of the 52 is implemented from part 4 P2).
    count_one(&cell("LEFT(1,2,3)"), "part2", "other", &values, &mut c);
    assert_eq!(n(&c, "first.refused_function.ROUND"), 1);
    assert_eq!(n(&c, "first.refused_function.other"), 1);
    assert_eq!(n(&c, "refused_function.LEFT"), 1);
    assert_eq!(n(&c, "first.refused.argument_count"), 1);
    assert_eq!(n(&c, "first.refused.function"), 1);
    assert_eq!(n(&c, "by.first.excel.refused.function"), 1);
    assert_eq!(n(&c, "by.other.excel.read"), 0);
    assert_eq!(n(&c, "by.part2.other.refused.argument_count"), 1);
    assert_eq!(n(&c, "by.part2.other.refused.function"), 0);
    assert!(c.keys().all(|k| !k.contains("NOPE")));
}

#[test]
fn the_producer_reader_skips_comments() {
    // specs/0063 ruling C 1.
    assert_eq!(
        application("<!-- <Application>Y</Application> --><Application>X</Application>"),
        Some("X")
    );
    assert_eq!(application("<!--<Application>Y</Application>-->"), None);
    assert_eq!(application("<!-- <Application>Y</Application>"), None);
    assert_eq!(
        application("<!----><Application>X</Application>"),
        Some("X")
    );
    assert_eq!(
        application("<!-- a -- b --><Application>X</Application>"),
        Some("X")
    );
}

#[test]
fn the_raw_part_gives_hidden_rows_the_autofilter_and_cm() {
    let xml = br#"<worksheet><!-- <row r="7" hidden="1"> --><sheetData><row r="2" hidden="1" spans="1:2"><c r="B2" cm="1"><f t="array" ref="B2">A1:A2</f><v>1</v></c></row><row r="3" x:hidden="1"><c r="AA3" s="1"/></row><x:row r='4' hidden='true'/></sheetData><x:autoFilter ref="A1:B4"/></worksheet>"#;
    let raw = diag::raw(xml);
    assert_eq!(raw.hidden.iter().copied().collect::<Vec<_>>(), vec![2, 4]);
    assert!(raw.autofilter);
    assert_eq!(raw.filter_rows, Some((1, 4)));
    assert!(!raw.filter_criterion);
    let criterion = |xml: &[u8]| diag::raw(xml).filter_criterion;
    assert!(criterion(br#"<x:autoFilter ref="A1:C9"><x:filterColumn colId="0"><x:filters/></x:filterColumn></x:autoFilter>"#));
    assert!(!criterion(
        br#"<autoFilter ref="A1:C9"></autoFilter><filterColumn colId="0"/>"#
    ));
    assert!(!criterion(br#"<autoFilter ref="A1:C9"/><autoFilter ref="A1:A2"><filterColumn colId="0"/></autoFilter>"#));
    assert_eq!(raw.cm.iter().copied().collect::<Vec<_>>(), vec![(2, 2)]);
    let merged = diag::raw(br#"<mergeCells count="2"><mergeCell ref="C5:B2"/><mergeCell ref="D7"/></mergeCells><autoFilter ref="B3:C9"/><autoFilter ref="A1:A2"/>"#);
    let mut ranges: Vec<_> = merged.merged.iter().copied().collect();
    ranges.sort_unstable();
    assert_eq!(ranges, vec![(2, 2, 5, 3), (7, 4, 7, 4)]);
    // The first autoFilter's rows alone.
    assert_eq!(merged.filter_rows, Some((3, 9)));
    assert_eq!(
        diag::raw(b"<sheetData><row r=\"1\"/></sheetData>"),
        diag::Raw::default()
    );
}

#[test]
fn the_diagnosis_answers_b_c_d_e_and_f_under_its_own_keys() {
    let c = run_rows(
        r#"<c r="A1"><v>5</v></c><c r="B1"><f>SUM(H1)</f><v>1</v></c><c r="C1"><f>TRUE()</f><v>1</v></c><c r="D1"><f>FALSE()</f><v>1</v></c><c r="E1"><f>COUNTIF(A1:A2,"&gt;1")</f><v>2</v></c><c r="F1"><f>SUBTOTAL(9,A1:A2)</f><v>9</v></c><c r="H1"><v>1.0000001</v></c>"#,
        r#"<c r="A2" t="s"><v>1</v></c><c r="B2"><f>SUM(H1)</f><v>2</v></c>"#,
    );
    // The plain keys are as before the diagnosis.
    assert_eq!(n(&c, "first.differ.number"), 4);
    assert_eq!(n(&c, "first.differ.kind.boolean_number"), 2);
    // b and d: 1.0000001 against 1 (one digit) and 2.
    assert_eq!(n(&c, "diag.first.b.equal_at_cached_digits.yes"), 1);
    assert_eq!(n(&c, "diag.first.b.equal_at_cached_digits.no"), 3);
    assert_eq!(n(&c, "diag.first.d.SUM.1e-9_to_1e-6.yes"), 1);
    assert_eq!(n(&c, "diag.first.d.SUM.1e-3_to_1.no"), 1);
    assert_eq!(n(&c, "diag.first.d.COUNTIF.1e-3_to_1.no"), 1);
    assert_eq!(n(&c, "diag.first.d.SUBTOTAL.1e-3_to_1.no"), 1);
    // c.
    assert_eq!(n(&c, "diag.first.c.boolean_number.true.yes"), 1);
    assert_eq!(n(&c, "diag.first.c.boolean_number.false.no"), 1);
    // e: the text "3" in A2 is counted by the rule before ruling I 2.
    assert_eq!(n(&c, "diag.first.e.criterion.number_text.gt"), 1);
    assert_eq!(n(&c, "diag.first.e.range.number"), 1);
    assert_eq!(n(&c, "diag.first.e.range.text_number"), 1);
    assert_eq!(n(&c, "diag.first.e.computed_less_cached.minus_1"), 1);
    assert_eq!(n(&c, "diag.first.e.cell_is_the_call.yes"), 1);
    assert_eq!(n(&c, "diag.first.e.p3_rule_extra.1"), 1);
    assert_eq!(n(&c, "diag.first.e.p3_rule_gives_cached.yes"), 1);
    // f: 5 against 9.
    assert_eq!(n(&c, "diag.first.f.function.9"), 1);
    assert_eq!(n(&c, "diag.first.f.set.1_to_11"), 1);
    assert_eq!(n(&c, "diag.first.f.autofilter.no"), 1);
    assert_eq!(n(&c, "diag.first.f.hidden_rows.0"), 1);
    assert_eq!(n(&c, "diag.first.f.subtotal_cells.0"), 1);
    assert_eq!(n(&c, "diag.first.f.band.1e-3_to_1"), 1);
    assert!(c.keys().all(|k| !k.starts_with("diag.part2.")));
}

#[test]
fn the_diagnosis_answers_a_for_an_error_against_a_text() {
    let c = run_rows(
        r#"<c r="A1" t="s"><v>0</v></c><c r="B1"><v>4</v></c>"#,
        r#"<c r="A2"><v>2</v></c></row><row r="3"><c r="C3" t="str"><f>A1:B2</f><v>ab</v></c><c r="D3" t="str"><f>Data!A1:B2</f><v>4</v></c>"#,
    );
    assert_eq!(n(&c, "differ.error_value.error_text"), 2);
    assert_eq!(n(&c, "diag.part2.a.error.value"), 2);
    assert_eq!(n(&c, "diag.part2.a.areas.1"), 2);
    assert_eq!(n(&c, "diag.part2.a.shape.block"), 2);
    assert_eq!(n(&c, "diag.part2.a.own_row_inside.no"), 2);
    assert_eq!(n(&c, "diag.part2.a.own_row_inside.yes"), 0);
    assert_eq!(n(&c, "diag.part2.a.qualified.yes"), 1);
    assert_eq!(n(&c, "diag.part2.a.cached_in_area.neither"), 1);
    assert_eq!(n(&c, "diag.part2.a.cached_in_area.no"), 1);
    assert_eq!(n(&c, "diag.part2.a.cached_in_area.as_number.no"), 1);
    assert_eq!(n(&c, "diag.part2.a.array.no"), 2);
    assert_eq!(n(&c, "diag.part2.a.cm.no"), 2);
    // C3's area A1:B2: A1 is "ab", B1 holds 4; not merged.
    assert_eq!(n(&c, "diag.part2.a.cached_cell_top_left.yes"), 1);
    assert_eq!(n(&c, "diag.part2.a.cached_cell_top_left.no"), 1);
    assert_eq!(n(&c, "diag.part2.a.merged_range.no"), 2);
    assert_eq!(n(&c, "diag.part2.a.others_empty.no"), 1);
    assert_eq!(n(&c, "diag.part2.a.others_empty.yes"), 1);
}

#[test]
fn the_caller_says_a_hidden_row_is_filtered_below_a_criterion_filters_first_row() {
    let number = |n: f64| Stored {
        value: Ok(Value::Number(n)),
        formula: false,
        digits: None,
        subtotal: false,
    };
    let cells = || -> SheetValues { (1..=5u32).map(|r| ((r, 1), number(f64::from(r)))).collect() };
    // Rows 2 to 4 are the filter's; 2 (its first), 4 and 5 hidden.
    let raw = |criterion: bool| diag::Raw {
        filter_rows: Some((2, 4)),
        filter_criterion: criterion,
        hidden: [2, 4, 5].into_iter().collect(),
        ..Default::default()
    };
    let book = |criterion: bool| Book {
        sheets: HashMap::from([("home".to_string(), cells())]),
        used: HashMap::from([("home".to_string(), (5, 1))]),
        raw: HashMap::from([("home".to_string(), raw(criterion))]),
        epoch: eval::Epoch::Y1900,
        today: None,
        index: HashMap::new(),
        others: HashSet::new(),
        names: HashMap::new(),
        tables: Vec::new(),
    };
    use eval::RowState::{Filtered, HiddenByHand, Shown};
    // No filterColumn: every hidden row is hidden by hand.
    let without = book(false);
    let mut plain = Caller {
        book: &without,
        own: "home",
        at: (9, 9),
        refused: None,
        magnitude: 0.0,
        formula_precedent: false,
        fewest: None,
        most: None,
    };
    let states: Vec<eval::RowState> = (1..=6).map(|r| plain.row_state(None, r)).collect();
    assert_eq!(
        states,
        vec![
            Shown,
            HiddenByHand,
            Shown,
            HiddenByHand,
            HiddenByHand,
            Shown
        ]
    );
    let values = book(true);
    let mut caller = Caller {
        book: &values,
        own: "home",
        at: (9, 9),
        refused: None,
        magnitude: 0.0,
        formula_precedent: false,
        fewest: None,
        most: None,
    };
    let states: Vec<eval::RowState> = (1..=6).map(|r| caller.row_state(None, r)).collect();
    // The filter's first row is not filtered.
    assert_eq!(
        states,
        vec![Shown, HiddenByHand, Shown, Filtered, HiddenByHand, Shown]
    );
    let cell = |text: &str, cached: f64| Candidate {
        own: "home".to_string(),
        text: Some(text.to_string()),
        at: (9, 9),
        value: Ok(Value::Number(cached)),
        digits: None,
        functions: BTreeSet::from(["SUBTOTAL".to_string()]),
        array: false,
    };
    let mut c = Counts::new();
    // 1 + 2 + 3 + 5 with 9; 1 + 3 with 109; A1:B2 is read as any area
    // (specs/0066 ruling G 3): #VALUE! at (9, 9), so it does not agree.
    count_one(
        &cell("SUBTOTAL(9,A1:A5)", 11.0),
        "first",
        "other",
        &values,
        &mut c,
    );
    count_one(
        &cell("SUBTOTAL(109,A1:A5)", 4.0),
        "first",
        "other",
        &values,
        &mut c,
    );
    count_one(&cell("A1:B2*7", 7.0), "part2", "other", &values, &mut c);
    assert_eq!(n(&c, "first.agree.same_double"), 2);
    assert_eq!(n(&c, "agree.same_double"), 0);
    // The filter keys, whatever the outcome: one SUBTOTAL call each.
    assert_eq!(n(&c, "diag.first.f.filter_criterion.yes"), 2);
    assert_eq!(n(&c, "diag.first.f.hidden_row_is_filter_first.yes"), 2);
}

/// A `docProps/core.xml` whose last-modified time is `modified`.
fn core(modified: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dcterms:created xsi:type="dcterms:W3CDTF">2001-01-01T00:00:00Z</dcterms:created><dcterms:modified xsi:type="dcterms:W3CDTF">{modified}</dcterms:modified></cp:coreProperties>"#
    )
}

/// The comparison of a workbook whose Home row 1 is `home` and whose
/// document properties are `core` when given.
fn run_core(home: &str, core: Option<&str>) -> Counts {
    book(book_with_entry(
        home,
        "",
        core.map(|c| ("docProps/core.xml", c)),
    ))
    .expect("read")
}

#[test]
fn todays_date_comes_from_the_saved_day_when_no_cell_is_today_alone() {
    // Ruling L 1. 2020-01-15 is 43845 in the 1900 system.
    let modified = core("2020-01-15T10:00:00Z");
    let one_cell = |cached: &str| {
        format!(
            r#"<c r="A1"><f>TODAY()+0</f><v>{cached}</v></c><c r="B1"><f>DAY(TODAY())</f><v>{}</v></c>"#,
            match cached {
                "43845" => 15,
                "43844" => 14,
                "43846" => 16,
                _ => 1,
            }
        )
    };
    let source = |c: &Counts| {
        TODAY_SOURCES
            .iter()
            .filter(|s| n(c, &format!("second.today.{s}")) == 1)
            .copied()
            .collect::<Vec<_>>()
    };
    // The saved day, the day before and the day after, tried in that order.
    let c = run_core(&one_cell("43845"), Some(&modified));
    assert_eq!(source(&c), ["saved_day"]);
    assert_eq!(n(&c, "second.agree.same_double"), 2);
    let c = run_core(&one_cell("43844"), Some(&modified));
    assert_eq!(source(&c), ["day_before"]);
    assert_eq!(n(&c, "second.agree.same_double"), 2);
    let c = run_core(&one_cell("43846"), Some(&modified));
    assert_eq!(source(&c), ["day_after"]);
    assert_eq!(n(&c, "second.agree.same_double"), 2);
    // None agrees: the saved day, and the differences are differences.
    let c = run_core(&one_cell("43900"), Some(&modified));
    assert_eq!(source(&c), ["saved_day"]);
    assert_eq!(n(&c, "second.differ.number"), 2);
    // A cell that is TODAY() alone gives it, the saved day aside.
    let c = run_core(
        r#"<c r="A1"><f>TODAY()</f><v>43900</v></c><c r="B1"><f>TODAY()+1</f><v>43901</v></c>"#,
        Some(&modified),
    );
    assert_eq!(source(&c), ["cell"]);
    assert_eq!(n(&c, "second.agree.same_double"), 2);
    // No saved day: none, and TODAY stays refused.
    let c = run_core(&one_cell("43845"), None);
    assert_eq!(source(&c), ["none"]);
    assert_eq!(n(&c, "second.refused.today_not_given"), 2);
    let c = run_core(&one_cell("43845"), Some(&core("not a date")));
    assert_eq!(source(&c), ["none"]);
    // TODAY() cells that disagree: none, as before.
    let c = run_core(
        r#"<c r="A1"><f>TODAY()</f><v>43900</v></c><c r="B1"><f>TODAY()</f><v>43901</v></c>"#,
        Some(&modified),
    );
    assert_eq!(source(&c), ["none"]);
}

#[test]
fn a_refused_today_cell_does_not_stop_a_candidate() {
    // Ruling O 3 of specs/0064: the candidate test asks the evaluated
    // cells alone. A1 agrees under the day before; B1 calls TODAY and is
    // refused (a format code TEXT does not read), so it is not asked.
    let modified = core("2020-01-15T10:00:00Z");
    let home = r#"<c r="A1"><f>TODAY()+0</f><v>43844</v></c><c r="B1" t="str"><f>TEXT(TODAY(),"[Red]0")</f><v>43844</v></c>"#;
    let c = run_core(home, Some(&modified));
    assert_eq!(n(&c, "second.today.day_before"), 1);
    assert_eq!(n(&c, "second.today.saved_day"), 0);
    assert_eq!(n(&c, "second.agree.same_double"), 1);
    assert_eq!(n(&c, "second.differ.number"), 0);
    assert_eq!(n(&c, "second.refused.format_code_not_read"), 1);
    // A refused cell alone: the saved day is the first candidate and
    // passes, as with no compared cell.
    let home = r#"<c r="B1" t="str"><f>TEXT(TODAY(),"[Red]0")</f><v>43844</v></c>"#;
    let c = run_core(home, Some(&modified));
    assert_eq!(n(&c, "second.today.saved_day"), 1);
}

#[test]
fn the_saved_day_is_read_from_the_modified_element() {
    let day = |xml: &str| {
        let mut package =
            Package::open(book_with_entry("", "", Some(("docProps/core.xml", xml)))).expect("open");
        saved_day(&mut package, eval::Epoch::Y1900)
    };
    assert_eq!(day(&core("2020-01-15T23:59:59Z")), Some(43845.0));
    assert_eq!(day(&core("2020-01-15")), Some(43845.0));
    assert_eq!(
        day("<modified>2020-01-15T00:00:00Z</modified>"),
        Some(43845.0)
    );
    assert_eq!(day(&core("2020/01/15T00:00:00Z")), None);
    assert_eq!(day(&core("2020-1-15")), None);
    assert_eq!(day(&core("2020-02-30T00:00:00Z")), None);
    assert_eq!(day("<created>2020-01-15</created>"), None);
    let mut package = Package::open(book_of("", "")).expect("open");
    assert_eq!(saved_day(&mut package, eval::Epoch::Y1900), None);
    let mut package = Package::open(book_with_entry(
        "",
        "",
        Some(("docProps/core.xml", &core("2020-01-15"))),
    ))
    .expect("open");
    assert_eq!(
        saved_day(&mut package, eval::Epoch::Y1904),
        Some(43845.0 - 1462.0)
    );
}

#[test]
fn a_today_cell_is_a_formula_whose_whole_text_is_today() {
    assert!(is_today("TODAY()"));
    assert!(is_today("today()"));
    assert!(is_today(" Today() "));
    assert!(!is_today("TODAY()+1"));
    assert!(!is_today("TODAY( )"));
    assert!(!is_today("_xlfn.TODAY()"));
}

#[test]
fn todays_date_is_the_number_every_today_cell_holds() {
    let num = |n: f64| -> Cached { Ok(Value::Number(n)) };
    assert_eq!(today_of(&[]), None);
    assert_eq!(today_of(&[num(45000.0)]), Some(45000.0));
    assert_eq!(today_of(&[num(45000.0), num(45000.0)]), Some(45000.0));
    assert_eq!(today_of(&[num(45000.0), num(45001.0)]), None);
    assert_eq!(today_of(&[num(45000.0), Ok(Value::Empty)]), None);
    assert_eq!(today_of(&[Ok(Value::Text("x".into()))]), None);
    assert_eq!(today_of(&[Err("date")]), None);
}

#[test]
fn the_caller_gives_the_date_system_and_today() {
    let book = |epoch, today| Book {
        sheets: HashMap::new(),
        used: HashMap::new(),
        raw: HashMap::new(),
        epoch,
        today,
        index: HashMap::new(),
        others: HashSet::new(),
        names: HashMap::new(),
        tables: Vec::new(),
    };
    for (epoch, today) in [
        (eval::Epoch::Y1900, None),
        (eval::Epoch::Y1904, Some(43000.0)),
    ] {
        let b = book(epoch, today);
        let caller = Caller {
            book: &b,
            own: "home",
            at: (1, 1),
            refused: None,
            magnitude: 0.0,
            formula_precedent: false,
            fewest: None,
            most: None,
        };
        assert_eq!(caller.date_system(), epoch);
        assert_eq!(caller.today(), today);
    }
}

/// The third set over the graph's fictional workbook: Home's table Sales
/// at A1:B4 (header and totals rows, columns Qty and Price), defined
/// names, and Data's cells.
fn third(names: &str, home: &[String], data: &[String]) -> Counts {
    let bytes = crate::graph::tests::workbook(names, &home.concat(), &data.concat());
    book(Cursor::new(bytes)).expect("the fictional workbook reads")
}

#[test]
fn the_third_set_reads_names_and_table_references() {
    use crate::graph::tests::row;
    let names = concat!(
        r#"<definedName name="Rate">Data!$A$1</definedName>"#,
        r#"<definedName name="Local" localSheetId="0">Data!$A$2</definedName>"#,
        r#"<definedName name="Local">Data!$A$3</definedName>"#,
        r#"<definedName name="Left">Data!$A1</definedName>"#,
    );
    let home = [
        row(1, &[("A1", "<v>0</v>"), ("B1", "<v>0</v>")]),
        row(
            2,
            &[
                ("A2", "<v>2</v>"),
                ("B2", "<v>10</v>"),
                (
                    "C2",
                    "<f>Sales[[#This Row],[Qty]]*Sales[[#This Row],[Price]]</f><v>20</v>",
                ),
                ("D2", "<f>Rate*2</f><v>8</v>"),
                ("E2", "<f>Local</f><v>5</v>"),
                ("F2", "<f>Left</f><v>5</v>"),
                ("G2", "<f>SUM(Sales[Qty])</f><v>5</v>"),
                ("H2", "<f>NOPE(Rate)</f><v>0</v>"),
                ("I2", "<f>Rate+1</f><v>99</v>"),
            ],
        ),
        row(
            3,
            &[
                ("A3", "<v>3</v>"),
                ("B3", "<v>20</v>"),
                ("C3", "<f>Sales[[#Totals],[Qty]]</f><v>5</v>"),
                ("D3", "<f>Sales[#This Row]</f><v>0</v>"),
                ("E3", "<f>Data!Local</f><v>5</v>"),
            ],
        ),
        row(4, &[("A4", "<v>5</v>"), ("C4", "<f>[@Qty]</f><v>0</v>")]),
    ];
    let data = [
        row(1, &[("A1", "<v>4</v>")]),
        row(2, &[("A2", "<v>5</v>")]),
        row(3, &[("A3", "<v>6</v>")]),
    ];
    let c = third(names, &home, &data);
    // H2 calls a function not in the crate's list and is not read. I2's and
    // E3's cached values are not the names' (E3's name is the workbook's:
    // Data holds no Local of its own); D3's this row, a row of two cells,
    // gives #VALUE! in column D; C4 is in no table. C2 is this row as a file
    // stores it; the short form stored is #REF! (specs/0066 ruling J 12).
    assert_eq!(n(&c, "third.compare.read"), 10);
    assert_eq!(n(&c, "third.agree.same_double"), 6);
    assert_eq!(n(&c, "third.differ.number"), 2);
    assert_eq!(n(&c, "third.differ.error_value.error_number"), 1);
    assert_eq!(n(&c, "third.refused.table"), 1);
    assert_eq!(n(&c, "third.fn.SUM.read"), 1);
    assert_eq!(n(&c, "by.third.absent.read"), 10);
    // No other set takes a name or a table reference.
    for set in ["", "first.", "second."] {
        assert_eq!(n(&c, &format!("{set}compare.read")), 0, "{set}");
    }
}
