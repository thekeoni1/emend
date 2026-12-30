//! Tests of the reference cases: the committed file's shape (ruling F 4),
//! the generated workbook, and the comparison against copies built here
//! (no LibreOffice runs in a test).

use std::collections::BTreeMap;
use std::io::Cursor;

use emend::cache::Cached as Written;
use emend::cells::CellRef;
use emend::package::Package;

use super::*;

/// The committed case file.
const FILE: &str = include_str!("../../cases/0068.txt");

/// The 45 functions of specs/0068.
const FORTY_FIVE: [&str; 45] = [
    "OR",
    "ISBLANK",
    "ISTEXT",
    "ISERROR",
    "ISERR",
    "ISNA",
    "ISLOGICAL",
    "ISNONTEXT",
    "ISEVEN",
    "ISODD",
    "N",
    "COUNT",
    "COUNTBLANK",
    "AVERAGEIFS",
    "AVERAGEA",
    "MEDIAN",
    "MODE",
    "SMALL",
    "STDEV",
    "STDEVP",
    "VAR",
    "VARP",
    "PRODUCT",
    "MAXA",
    "MINA",
    "INTERCEPT",
    "CORREL",
    "PERCENTILE",
    "QUARTILE",
    "ROUNDUP",
    "ROUNDDOWN",
    "INT",
    "TRUNC",
    "CEILING",
    "FLOOR",
    "SQRT",
    "POWER",
    "EXP",
    "LN",
    "LOG",
    "LOG10",
    "SIGN",
    "PI",
    "MROUND",
    "SUMSQ",
];

#[test]
fn the_committed_file_reads_and_covers_the_45_and_each_tag() {
    let file = parse(FILE).expect("the case file reads");
    let mut by_function: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &file.cases {
        *by_function.entry(c.function.as_str()).or_default() += 1;
    }
    for f in FORTY_FIVE {
        assert!(by_function.get(f).copied().unwrap_or(0) >= 5, "{f}");
    }
    // Beside the 45: the two controls and SUBTOTAL's four (ruling A 3).
    for f in by_function.keys() {
        assert!(
            FORTY_FIVE.contains(f) || *f == CONTROL || *f == "SUBTOTAL",
            "{f}"
        );
    }
    assert_eq!(by_function.get(CONTROL), Some(&2));
    assert_eq!(by_function.get("SUBTOTAL"), Some(&4));
    for t in &file.tags {
        assert!(file.cases.iter().any(|c| &c.tag == t), "{t}");
    }
    // Every function the cases are counted under is called by them.
    for c in &file.cases {
        if c.function != CONTROL {
            assert!(calls(&c.formula, &c.function), "{}", c.id);
        }
    }
    assert!(FILE.is_ascii());
}

#[test]
fn a_line_that_does_not_read_is_refused() {
    let head = "# tags: t\n";
    assert!(parse(&format!("{head}a\tF\tF($1)\t1\t-\n")).is_ok());
    for bad in [
        "a\tF\tF($1)\t1\n",
        "A\tF\tF($1)\t1\t-\n",
        "a\tF\t=F($1)\t1\t-\n",
        "a\tF\tF($2)\t1\t-\n",
        "a\tF\tF($1)\tx\t-\n",
        "a\tF\tF($1)\t1\tu\n",
        "a\tF\tF($1)\t1\t-\na\tF\tF($1)\t1\t-\n",
    ] {
        assert!(parse(&format!("{head}{bad}")).is_err(), "{bad:?}");
    }
    assert!(parse("a\tF\tF()\t-\t-\n").is_err());
    // An empty field is one empty cell.
    let one = parse(&format!("{head}a\tF\tF($1)\t\t-\n")).expect("reads");
    assert_eq!(one.cases[0].inputs, vec![Input::Empty]);
}

#[test]
fn the_placeholders_name_the_cases_own_row() {
    assert_eq!(expand("SUM($1:$3)+$9", 7), "SUM(C7:E7)+K7");
    assert_eq!(expand("\"$\"&$1", 2), "\"$\"&C2");
    assert_eq!(letters(27), "AA");
}

/// A small file: one control and two cases.
fn small() -> File {
    parse(
        "# tags: t\n\
         ctl-1\tcontrol\t$1*3\t2\t-\n\
         a-1\tINT\tINT($1)\t2.5\t-\n\
         b-1\tISBLANK\tISBLANK($1)\t\"x\"\tt\n",
    )
    .expect("reads")
}

/// The generated workbook with each case's cached value set as given, as
/// a LibreOffice copy would hold them.
fn copy_with(file: &File, values: &[Written]) -> Vec<u8> {
    let generated = write(file).expect("written");
    let mut package = Package::open(Cursor::new(generated)).expect("opens");
    let part = package.workbook().expect("workbook").sheets[0].part.clone();
    for (i, (c, v)) in file.cases.iter().zip(values).enumerate() {
        let row = row_of(i);
        package.set_formula_with_value(
            &part,
            CellRef { row, col: 2 },
            expand(&c.formula, row),
            v.clone(),
        );
    }
    let mut out = Vec::new();
    package.write_to(&mut out).expect("written");
    out
}

fn run(file: &File, copy: &[u8]) -> (bool, String) {
    let generated = write(file).expect("written");
    let mut out = Vec::new();
    let whole = compare(file, &generated, copy, &mut out).expect("compares");
    (whole, String::from_utf8(out).expect("utf-8"))
}

#[test]
fn the_generated_workbook_caches_stale_and_the_controls_999() {
    let file = small();
    let generated = write(&file).expect("written");
    let values = copy_values(&generated, 3).expect("reads");
    assert_eq!(values.get(&1), Some(&Ok(Value::Number(CONTROL_CACHED))));
    assert_eq!(values.get(&2), Some(&Ok(Value::Text(STALE.into()))));
    // Unrecalculated, it is not whole: two cells stale, the control wrong.
    let (whole, text) = run(&file, &generated);
    assert!(!whole);
    assert!(text.contains("summary\tstale\t2\n"), "{text}");
    assert!(text.contains("control\tctl-1\t999.0\tno\n"), "{text}");
}

#[test]
fn a_copy_that_agrees_is_whole_and_one_planted_value_is_one_difference() {
    let file = small();
    let right = [
        Written::Number(6.0),
        Written::Number(2.0),
        Written::Boolean(false),
    ];
    let copy = copy_with(&file, &right);
    let (whole, text) = run(&file, &copy);
    assert!(whole, "{text}");
    assert!(text.contains("summary\tagree\t2\n"), "{text}");
    assert!(text.contains("summary\tdiffer\t0\n"), "{text}");
    assert!(text.contains("function\tINT\t1\t1\t0\t0\n"), "{text}");
    // The spec's control: one reference value changed.
    let planted = plant(&file, &copy, "a-1").expect("planted");
    let (_, text) = run(&file, &planted);
    assert!(text.contains("summary\tdiffer\t1\n"), "{text}");
    assert!(text.contains("summary\tuntagged_differ\t1\n"), "{text}");
    assert!(text.contains("differ\ta-1\tINT\t-\t2.0\t3.0\n"), "{text}");
    // A tagged difference is counted, not untagged.
    let wrong = [
        Written::Number(6.0),
        Written::Number(2.0),
        Written::Boolean(true),
    ];
    let (_, text) = run(&file, &copy_with(&file, &wrong));
    assert!(text.contains("summary\tuntagged_differ\t0\n"), "{text}");
    assert!(
        text.contains("differ\tb-1\tISBLANK\tt\tFALSE\tTRUE\n"),
        "{text}"
    );
    assert!(plant(&file, &copy, "zz").is_err());
}

#[test]
fn a_case_emend_calc_refuses_is_listed_with_its_class() {
    let file = parse(
        "# tags: t\n\
         a-1\tINT\tINT($1)\t\"1/2/2020\"\t-\n",
    )
    .expect("reads");
    let copy = copy_with(&file, &[Written::Number(43832.0)]);
    let (_, text) = run(&file, &copy);
    assert!(text.contains("summary\tuntagged_refused\t1\n"), "{text}");
    assert!(
        text.contains("refused\ta-1\tINT\t-\trefused.date_text_not_read\t43832.0\n"),
        "{text}"
    );
}

/// FNV-1a over bytes: a digest that does not change with the toolchain.
fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[test]
fn the_file_of_specs_0068_reads_as_before() {
    // specs/0069 ruling J 3. The two digests were taken at f889914, before
    // the escape, the second row and the date: of each case's id,
    // function, formula, expanded formula, inputs and tag, and of the
    // generated workbook's bytes. They held through c14569d (specs/0071
    // ruling F 4's header line) and were taken again when specs/0071
    // rulings G 9, H 2 and H 5 added 31 lines and a tag to mround-2, and
    // once more when its rulings K 1, K 3 and K 15 added 14 lines.
    let file = parse(FILE).expect("reads");
    assert_eq!(file.cases.len(), 432);
    assert!(file.not_sent.is_empty());
    let mut text = String::new();
    for (i, c) in file.cases.iter().enumerate() {
        assert!(c.second.is_empty(), "{}", c.id);
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{:?}\t{}\n",
            c.id,
            c.function,
            c.formula,
            expand(&c.formula, row_of(i)),
            c.inputs,
            c.tag
        ));
    }
    assert_eq!(fnv(text.as_bytes()), 0xccbd_1fa1_5728_a499);
    assert_eq!(fnv(&write(&file).expect("written")), 0xcd16_1345_2c71_9a7c);
}

/// The 31 functions of specs/0069.
const THIRTY_ONE: [&str; 31] = [
    "CONCATENATE",
    "RIGHT",
    "MID",
    "FIND",
    "SEARCH",
    "SUBSTITUTE",
    "REPLACE",
    "REPT",
    "EXACT",
    "PROPER",
    "CHAR",
    "CODE",
    "CLEAN",
    "T",
    "NOW",
    "HOUR",
    "MINUTE",
    "SECOND",
    "TIME",
    "TIMEVALUE",
    "DAYS360",
    "WORKDAY",
    "WEEKNUM",
    "YEARFRAC",
    "DATEDIF",
    "HLOOKUP",
    "LOOKUP",
    "COLUMNS",
    "ADDRESS",
    "INDIRECT",
    "HYPERLINK",
];

/// The committed case file of specs/0069.
const FILE_0069: &str = include_str!("../../cases/0069.txt");

/// The causes in LibreOffice that specs/0069 ruling K 3 names, read from
/// the two values of P4's first dry run.
const RULING_K_CAUSES: [&str; 9] = [
    "LO-logical-text",
    "LO-error-kind",
    "LO-error-order",
    "LO-char-zero",
    "LO-code-empty",
    "LO-negative-serial",
    "LO-weeknum-type",
    "LO-columns-scalar",
    "LO-address-sheet",
];

/// Whether `$` or `@` followed by a digit stands inside a text literal.
fn marker_in_literal(formula: &str) -> bool {
    let mut quoted = false;
    let mut chars = formula.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            quoted = !quoted;
        } else if quoted && (c == '$' || c == '@') && chars.peek().is_some_and(char::is_ascii_digit)
        {
            return true;
        }
    }
    false
}

#[test]
fn the_file_of_specs_0069_reads_and_covers_the_31_and_each_tag() {
    // specs/0069 rulings I 6 and 7, J 2 and J 4.
    let file = parse(FILE_0069).expect("the case file reads");
    // 281, the four of specs/0071 ruling H 3 and the 16 of its rulings K
    // and L.
    assert_eq!(file.cases.len(), 301);
    let mut by_function: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &file.cases {
        *by_function.entry(c.function.as_str()).or_default() += 1;
    }
    for f in THIRTY_ONE {
        assert!(by_function.get(f).copied().unwrap_or(0) >= 6, "{f}");
    }
    // Beside the 31: the two controls and specs/0068 ruling J 1's MODE.
    for f in by_function.keys() {
        assert!(
            THIRTY_ONE.contains(f) || *f == CONTROL || *f == "MODE",
            "{f}"
        );
    }
    assert_eq!(by_function.get(CONTROL), Some(&2));
    assert_eq!(by_function.get("MODE"), Some(&1));
    for t in &file.tags {
        assert!(file.cases.iter().any(|c| &c.tag == t), "{t}");
        // A tag names a cause in LibreOffice only once a run has shown
        // it: the nine of ruling K 3, after P4's first dry run.
        assert!(
            !t.starts_with(CAUSE_PREFIX) || RULING_K_CAUSES.contains(&t.as_str()),
            "{t}"
        );
    }
    for c in &file.cases {
        if c.function != CONTROL {
            assert!(calls(&c.formula, &c.function), "{}", c.id);
        }
        // specs/0068 ruling J 2 will leave a marker in a literal alone.
        assert!(!marker_in_literal(&c.formula), "{}", c.id);
    }
    assert!(file.cases.iter().any(|c| c.tag == NO_DATE_TAG));
    assert!(FILE_0069.is_ascii());
}

#[test]
fn an_escape_writes_a_character_outside_ascii() {
    let head = "# tags: t\n";
    let one = parse(&format!(
        "{head}a\tF\tF($1)\t\"x\\u{{1F600}}\\u{{e9}}\\\\y\"\t-\n"
    ))
    .expect("reads");
    assert_eq!(
        one.cases[0].inputs,
        vec![Input::Text("x\u{1F600}\u{e9}\\y".to_string())]
    );
    for bad in [
        "\"\\u{}\"",
        "\"\\u{1234567}\"",
        "\"\\u{d800}\"",
        "\"\\u{41\"",
        "\"\\x\"",
        "\"a\\\"",
    ] {
        assert!(
            parse(&format!("{head}a\tF\tF($1)\t{bad}\t-\n")).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn a_second_row_is_written_below_and_named_by_its_markers() {
    let head = "# tags: t\n";
    let file = parse(&format!("{head}a-1\tF\tSUM($1:@2)\t1|2;3|4\t-\n")).expect("reads");
    assert_eq!(file.cases[0].second.len(), 2);
    assert_eq!(expand("SUM($1:@2)+@1", 1), "SUM(C1:D10001)+C10001");
    for bad in [
        "a\tF\tF(@3)\t1;2|3\t-\n",
        "a\tF\tF(@1)\t1\t-\n",
        "a\tF\tF($1)\t1;2;3\t-\n",
    ] {
        assert!(parse(&format!("{head}{bad}")).is_err(), "{bad:?}");
    }
    let generated = write(&file).expect("written");
    let mut package = Package::open(Cursor::new(generated)).expect("opens");
    let part = package.workbook().expect("workbook").sheets[0].part.clone();
    let wanted = [(1, 3), (1, 4), (10_001, 3), (10_001, 4)]
        .into_iter()
        .collect();
    let got = harness::values_at(&mut package, &part, &wanted).expect("reads");
    assert_eq!(got[&(10_001, 3)], Ok(Value::Number(3.0)));
    assert_eq!(got[&(10_001, 4)], Ok(Value::Number(4.0)));
    assert_eq!(got[&(1, 4)], Ok(Value::Number(2.0)));
}

#[test]
fn the_cases_are_given_the_fixed_date_but_the_no_date_tag() {
    let file = parse(&format!(
        "# tags: {NO_DATE_TAG}\n\
         a-1\tNOW\tINT(NOW())\t-\t-\n\
         b-1\tNOW\tNOW()\t-\t{NO_DATE_TAG}\n\
         c-1\tTODAY\tTODAY()\t-\t-\n"
    ))
    .expect("reads");
    let generated = write(&file).expect("written");
    let got = computed(&file, &generated).expect("computes");
    // 2027-03-09 in the 1900 system.
    assert_eq!(got[&1], Ok(Ok(Value::Number(46455.0))));
    assert_eq!(got[&3], Ok(Ok(Value::Number(46455.0))));
    assert_eq!(got[&2], Err("refused.today_not_given".to_string()));
    let copy = copy_with(
        &file,
        &[
            Written::Number(46455.0),
            Written::Number(46455.5),
            Written::Number(46455.0),
        ],
    );
    let (_, text) = run(&file, &copy);
    assert!(
        text.contains("summary\tdate\t2027-03-09T14:25:36.000\n"),
        "{text}"
    );
}

#[test]
fn a_tagged_case_that_agrees_is_counted_by_its_tag() {
    // specs/0069 ruling J 5.
    let file = parse(
        "# tags: t LO-x\n\
         a-1\tINT\tINT($1)\t2.5\tt\n\
         b-1\tINT\tINT($1)\t3.5\tLO-x\n\
         c-1\tINT\tINT($1)\t4.5\t-\n",
    )
    .expect("reads");
    let copy = copy_with(
        &file,
        &[
            Written::Number(2.0),
            Written::Number(3.0),
            Written::Number(4.0),
        ],
    );
    let (_, text) = run(&file, &copy);
    assert!(text.contains("summary\ttagged_agree\t2\n"), "{text}");
    assert!(text.contains("summary\tcause_tagged_agree\t1\n"), "{text}");
    assert!(text.contains("tagged_agree\tt\t1\n"), "{text}");
    assert!(text.contains("tagged_agree\tLO-x\t1\n"), "{text}");
}

#[test]
fn the_file_of_specs_0069_reads_as_before() {
    // specs/0070 ruling I 3 b. The digest was taken at bf48dee, before the
    // block: of the generated workbook's bytes, which hold every case's
    // id, expanded formula and inputs. The driver also compares the
    // workbook's sha256 with the one specs/0069 P4's logged run printed.
    // It held through c14569d and was taken again when specs/0071 rulings
    // F 3 and H 3 changed rept-7 and added four lines, and once more when
    // its rulings K and L added 16.
    let file = parse(FILE_0069).expect("reads");
    assert_eq!(file.cases.len(), 301);
    assert!(file.not_sent.is_empty());
    for c in &file.cases {
        assert!(c.block.is_empty() && c.block_col == 0, "{}", c.id);
    }
    assert_eq!(fnv(&write(&file).expect("written")), 0xff47_36d0_ed92_75e4);
    let file = parse(FILE).expect("reads");
    for c in &file.cases {
        assert!(c.block.is_empty() && c.block_col == 0, "{}", c.id);
    }
}

#[test]
fn a_block_is_written_in_its_own_columns_and_named_by_its_markers() {
    // specs/0070 ruling I 3.
    let head = "# tags: t\n";
    let text = format!(
        "{head}a-1\tF\tSUM(#1:2.2)+#2.1\t-^1|2;3|4\t-\n\
         a-2\tF\tF($1)\t5\t-\n\
         a-3\tF\tCOUNT(#1:1)+#1:1.4\t7^8;9;10;11\t-\n"
    );
    let file = parse(&text).expect("reads");
    assert_eq!(
        (
            file.cases[0].block_col,
            file.cases[1].block_col,
            file.cases[2].block_col
        ),
        (BLOCK_FIRST, 0, BLOCK_FIRST + BLOCK_WIDTH)
    );
    assert_eq!(file.cases[2].inputs.len(), 1);
    assert_eq!(file.cases[0].expanded(1), "SUM(AA1:AB2)+AB1");
    assert_eq!(file.cases[2].expanded(3), "COUNT(AK:AK)+AK1:AK4");
    for bad in [
        "a\tF\tF(#1:2.2)\t1\t-\n",
        "a\tF\tF(#1)\t-^1\t-\n",
        "a\tF\tF(#2:1.3)\t-^1\t-\n",
        "a\tF\tF(#1.0)\t-^1\t-\n",
        "a\tF\tF(#1:2.2)\t-^1|2|3|4|5|6|7|8|9|10\t-\n",
    ] {
        assert!(parse(&format!("{head}{bad}")).is_err(), "{bad:?}");
    }
    let tall = format!("{head}a\tF\tF(#1:1.2)\t-^{}\t-\n", ["1"; 301].join(";"));
    assert!(parse(&tall).is_err());
    // The blocks' cells, beside the cases' rows and past the last.
    let generated = write(&file).expect("written");
    let mut package = Package::open(Cursor::new(generated)).expect("opens");
    let part = package.workbook().expect("workbook").sheets[0].part.clone();
    let wanted = [(1, 27), (2, 28), (1, 37), (4, 37), (3, 3)]
        .into_iter()
        .collect();
    let got = harness::values_at(&mut package, &part, &wanted).expect("reads");
    assert_eq!(got[&(1, 27)], Ok(Value::Number(1.0)));
    assert_eq!(got[&(2, 28)], Ok(Value::Number(4.0)));
    assert_eq!(got[&(1, 37)], Ok(Value::Number(8.0)));
    assert_eq!(got[&(4, 37)], Ok(Value::Number(11.0)));
    assert_eq!(got[&(3, 3)], Ok(Value::Number(7.0)));
}

/// The 13 functions of specs/0070.
const THIRTEEN: [&str; 13] = [
    "PV", "FV", "NPV", "IRR", "RATE", "NPER", "IPMT", "PPMT", "DAVERAGE", "DSUM", "DCOUNT", "DMAX",
    "DMIN",
];

/// The committed case file of specs/0070.
const FILE_0070: &str = include_str!("../../cases/0070.txt");

/// The causes in LibreOffice that specs/0070 ruling J 4 names, read from
/// the two values of P3's first dry run.
const RULING_J_CAUSES: [&str; 5] = [
    "LO-precision",
    "LO-error-order",
    "LO-error-kind",
    "LO-boolean-cell",
    "LO-direct-argument",
];

/// The cases that mean an area past the sheet's rows in use (ruling I 3 a).
const PAST_ROWS_IN_USE: [&str; 2] = ["dcount-10", "dcount-13"];

/// Whether a block marker, `#` and a digit, stands inside a text literal.
fn block_marker_in_literal(formula: &str) -> bool {
    let mut quoted = false;
    let mut chars = formula.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            quoted = !quoted;
        } else if quoted && c == '#' && chars.peek().is_some_and(char::is_ascii_digit) {
            return true;
        }
    }
    false
}

#[test]
fn the_file_of_specs_0070_reads_and_covers_the_13_and_each_tag() {
    // specs/0070 rulings H 4 and I 2 to I 4.
    let file = parse(FILE_0070).expect("the case file reads");
    // 136, irr-18 of specs/0071 ruling A 6 and the nine of its rulings K
    // and L.
    assert_eq!(file.cases.len(), 146);
    // specs/0071 ruling F 4: dsum-11 alone is not sent to Excel.
    assert_eq!(file.not_sent, ["dsum-11"]);
    assert_eq!(file.for_excel().0.cases.len(), 145);
    let mut by_function: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &file.cases {
        *by_function.entry(c.function.as_str()).or_default() += 1;
    }
    for f in THIRTEEN {
        assert!(by_function.get(f).copied().unwrap_or(0) >= 6, "{f}");
    }
    for f in by_function.keys() {
        assert!(THIRTEEN.contains(f) || *f == CONTROL, "{f}");
    }
    assert_eq!(by_function.get(CONTROL), Some(&2));
    for t in &file.tags {
        assert!(file.cases.iter().any(|c| &c.tag == t), "{t}");
        // A tag names a cause in LibreOffice only once a run has shown
        // it: the five of ruling J 4, after P3's first dry run.
        assert!(
            !t.starts_with(CAUSE_PREFIX) || RULING_J_CAUSES.contains(&t.as_str()),
            "{t}"
        );
    }
    for c in &file.cases {
        if c.function != CONTROL {
            assert!(calls(&c.formula, &c.function), "{}", c.id);
        }
        assert!(!marker_in_literal(&c.formula), "{}", c.id);
        assert!(!block_marker_in_literal(&c.formula), "{}", c.id);
    }
    // The ten ROUND twins of ruling I 4, five IRR and five RATE, untagged
    // but for rate-6, whose other root Excel gave (specs/0071 ruling K).
    let twins: Vec<&Case> = file
        .cases
        .iter()
        .filter(|c| c.formula.starts_with("ROUND(") && c.formula.ends_with(",12)"))
        .collect();
    assert_eq!(twins.len(), 10);
    for f in ["IRR", "RATE"] {
        assert_eq!(twins.iter().filter(|c| c.function == f).count(), 5, "{f}");
    }
    for c in &twins {
        let tag = if c.id == "rate-6" {
            "A7-other-root"
        } else {
            "-"
        };
        assert_eq!(c.tag, tag, "{}", c.id);
    }
    // Ruling I 3 a: a case that means an area past the sheet's rows in use
    // names rows past the greatest row any case's row, second row or block
    // writes.
    let greatest = file
        .cases
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let r = row_of(i);
            let second = if c.second.is_empty() {
                0
            } else {
                r + SECOND_ROW
            };
            r.max(second).max(c.block.len() as u32)
        })
        .max()
        .unwrap_or(0);
    for id in PAST_ROWS_IN_USE {
        let c = file.cases.iter().find(|c| c.id == id).expect(id);
        let markers = block_markers(&c.formula).expect("reads");
        assert!(
            markers
                .iter()
                .any(|m| m.last.is_some() && m.rows.is_some_and(|h| h > greatest)),
            "{id}: no area past row {greatest}"
        );
    }
    assert!(FILE_0070.is_ascii());
}

/// The case file of specs/0074 P4.
const FILE_0074: &str = include_str!("../../cases/0074.txt");

/// The 31 functions of specs/0074 part 1, by their stored names.
const THIRTY_ONE_NEWER: [&str; 31] = [
    "_xlfn.IFS",
    "_xlfn.IFNA",
    "_xlfn.XOR",
    "_xlfn.SWITCH",
    "_xlfn.CONCAT",
    "_xlfn.TEXTJOIN",
    "_xlfn.NUMBERVALUE",
    "_xlfn.UNICHAR",
    "_xlfn.UNICODE",
    "_xlfn.MAXIFS",
    "_xlfn.MINIFS",
    "_xlfn.XLOOKUP",
    "_xlfn.XMATCH",
    "_xlfn.ISFORMULA",
    "_xlfn.STDEV.S",
    "_xlfn.STDEV.P",
    "_xlfn.VAR.S",
    "_xlfn.VAR.P",
    "_xlfn.MODE.SNGL",
    "_xlfn.PERCENTILE.INC",
    "_xlfn.QUARTILE.INC",
    "_xlfn.RANK.EQ",
    "_xlfn.RANK.AVG",
    "_xlfn.COVARIANCE.P",
    "_xlfn.COVARIANCE.S",
    "_xlfn.CEILING.MATH",
    "_xlfn.FLOOR.MATH",
    "_xlfn.ISOWEEKNUM",
    "_xlfn.DAYS",
    "NETWORKDAYS.INTL",
    "WORKDAY.INTL",
];

/// The causes in LibreOffice that a saved probe of specs/0074 P2 or P3
/// showed for the same form (its ruling P 1), and the one P4's dry run
/// showed (ruling Q 2).
const RULING_P_CAUSES: [&str; 16] = [
    "LO-boolean-cell",
    "LO-boolean-text",
    "LO-date-range",
    "LO-direct-argument",
    "LO-empty-argument",
    "LO-empty-text-cell",
    "LO-error-kind",
    "LO-error-order",
    "LO-isformula-value",
    "LO-long-text",
    "LO-numbervalue-empty",
    "LO-quart-negative",
    "LO-rank-value",
    "LO-separators",
    "LO-unichar",
    "LO-xmatch-value",
];

#[test]
fn the_file_of_specs_0074_reads_and_covers_the_31_and_each_tag() {
    // specs/0074 rulings O 4 and P.
    let file = parse(FILE_0074).expect("the case file reads");
    assert_eq!(file.cases.len(), 377);
    // Ruling P 4: a written value where Excel wants a reference.
    let (sent, left) = file.for_excel();
    assert_eq!(sent.cases.len(), 373);
    assert_eq!(
        left.iter().map(|c| c.formula.as_str()).collect::<Vec<_>>(),
        [
            "_xlfn.ISFORMULA(5)",
            "_xlfn.ISFORMULA(1/0)",
            "_xlfn.RANK.EQ(5,5)",
            "_xlfn.RANK.AVG(5,5)",
        ]
    );
    let mut by_function: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &file.cases {
        *by_function.entry(c.function.as_str()).or_default() += 1;
    }
    for f in THIRTY_ONE_NEWER {
        assert!(by_function.get(f).copied().unwrap_or(0) >= 5, "{f}");
    }
    for f in by_function.keys() {
        assert!(THIRTY_ONE_NEWER.contains(f) || *f == CONTROL, "{f}");
    }
    assert_eq!(by_function.get(CONTROL), Some(&2));
    // B1, which isformula-4 names, is ctl-1's formula cell in both workbooks.
    assert_eq!((file.cases[0].id.as_str(), row_of(0)), ("ctl-1", 1));
    for t in &file.tags {
        assert!(file.cases.iter().any(|c| &c.tag == t), "{t}");
        assert!(
            !t.starts_with(CAUSE_PREFIX) || RULING_P_CAUSES.contains(&t.as_str()),
            "{t}"
        );
    }
    for c in &file.cases {
        if c.function != CONTROL {
            assert!(calls(&c.formula, &c.function), "{}", c.id);
        }
        assert!(!marker_in_literal(&c.formula), "{}", c.id);
        assert!(!block_marker_in_literal(&c.formula), "{}", c.id);
    }
    assert!(FILE_0074.is_ascii());
}

/// The case file of specs/0075 P3.
const FILE_0075: &str = include_str!("../../cases/0075.txt");

/// The 47 functions of specs/0075.
const FORTY_SEVEN: [&str; 47] = [
    "SIN",
    "COS",
    "TAN",
    "ASIN",
    "ACOS",
    "ATAN",
    "ATAN2",
    "SINH",
    "COSH",
    "TANH",
    "ASINH",
    "ACOSH",
    "ATANH",
    "DEGREES",
    "RADIANS",
    "SQRTPI",
    "EVEN",
    "ODD",
    "FACT",
    "COMBIN",
    "PERMUT",
    "QUOTIENT",
    "GCD",
    "LCM",
    "AVEDEV",
    "DEVSQ",
    "GEOMEAN",
    "HARMEAN",
    "TRIMMEAN",
    "STDEVA",
    "STDEVPA",
    "VARA",
    "VARPA",
    "COVAR",
    "PEARSON",
    "RSQ",
    "STEYX",
    "FORECAST",
    "SKEW",
    "KURT",
    "PERCENTRANK",
    "STANDARDIZE",
    "FISHER",
    "FISHERINV",
    "SUMX2MY2",
    "SUMX2PY2",
    "SUMXMY2",
];

/// The names whose code the fix of specs/0075 ruling K touches.
const THE_FIXED: [&str; 10] = [
    "VAR",
    "VARP",
    "STDEV",
    "STDEVP",
    "SUBTOTAL",
    "CORREL",
    "SLOPE",
    "INTERCEPT",
    "_xlfn.COVARIANCE.P",
    "_xlfn.COVARIANCE.S",
];

/// The causes in LibreOffice of specs/0075 rulings U 2 and V 1.
const RULING_U_CAUSES: [&str; 5] = [
    "LO-boolean-cell",
    "LO-direct-argument",
    "LO-error-kind",
    "LO-no-error",
    "LO-percentrank-round",
];

#[test]
fn the_file_of_specs_0075_reads_and_covers_the_47_the_fixed_and_each_tag() {
    // specs/0075 rulings T 5 and U.
    let file = parse(FILE_0075).expect("the case file reads");
    assert_eq!(file.cases.len(), 794);
    // Ruling U 5: a number below 2.2E-308.
    let (sent, left) = file.for_excel();
    assert_eq!(sent.cases.len(), 790);
    assert_eq!(
        left.iter().map(|c| c.formula.as_str()).collect::<Vec<_>>(),
        [
            "GEOMEAN(5E-324)",
            "HARMEAN(1E-309)",
            "HARMEAN(1E-320,1E-320)",
            "STANDARDIZE(1,0,1E-320)",
        ]
    );
    let mut by_function: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &file.cases {
        *by_function.entry(c.function.as_str()).or_default() += 1;
    }
    for f in FORTY_SEVEN.iter().chain(&THE_FIXED) {
        assert!(by_function.get(f).copied().unwrap_or(0) >= 5, "{f}");
    }
    // The 57 and the controls, and no other name.
    assert_eq!(by_function.len(), 58);
    assert_eq!(by_function.get(CONTROL), Some(&2));
    // Each form of `SUBTOTAL` the fix touches.
    for n in [7, 8, 10, 11, 107, 108, 110, 111] {
        let start = format!("SUBTOTAL({n},");
        assert!(file.cases.iter().any(|c| c.formula.starts_with(&start)));
    }
    for t in &file.tags {
        assert!(file.cases.iter().any(|c| &c.tag == t), "{t}");
        assert!(
            !t.starts_with(CAUSE_PREFIX) || RULING_U_CAUSES.contains(&t.as_str()),
            "{t}"
        );
    }
    for c in &file.cases {
        if c.function != CONTROL {
            assert!(calls(&c.formula, &c.function), "{}", c.id);
        }
        assert!(!marker_in_literal(&c.formula), "{}", c.id);
        assert!(!block_marker_in_literal(&c.formula), "{}", c.id);
    }
    assert!(FILE_0075.is_ascii());
}

const FILE_0076: &str = include_str!("../../cases/0076.txt");

/// The 24 of specs/0076.
const TWENTY_FOUR: [&str; 24] = [
    "SLN",
    "SYD",
    "DB",
    "DDB",
    "EFFECT",
    "NOMINAL",
    "CUMIPMT",
    "CUMPRINC",
    "ISPMT",
    "MIRR",
    "XNPV",
    "DCOUNTA",
    "DGET",
    "DPRODUCT",
    "DSTDEV",
    "DSTDEVP",
    "DVAR",
    "DVARP",
    "TYPE",
    "ERROR.TYPE",
    "ISREF",
    "AREAS",
    "FIXED",
    "DOLLAR",
];

/// The 15 whose powers and logarithms its P1 moved, and the other five its P4
/// touches.
const MOVED_AND_LIMITS: [&str; 20] = [
    "EXP",
    "LN",
    "LOG",
    "LOG10",
    "POWER",
    "^",
    "PV",
    "FV",
    "PMT",
    "NPER",
    "IPMT",
    "PPMT",
    "NPV",
    "IRR",
    "RATE",
    "TIMEVALUE",
    "HOUR",
    "MINUTE",
    "SECOND",
    "INDIRECT",
];

/// The names that hold a ruling's case and no more, each with its count
/// (specs/0076 ruling T 9).
const RULINGS_ALONE: [(&str, usize); 4] =
    [("VALUE", 3), ("TRIMMEAN", 1), ("STDEV", 1), ("PRODUCT", 3)];

/// The causes in LibreOffice that a page's sentence or an answer of Excel
/// states (specs/0076 ruling T 2).
const RULING_T_CAUSES: [&str; 3] = ["LO-error-kind", "LO-no-error", "LO-type"];

#[test]
fn the_file_of_specs_0076_reads_and_covers_the_24_the_moved_the_limits_and_each_tag() {
    let file = parse(FILE_0076).expect("the case file reads");
    assert_eq!(file.cases.len(), 650);
    let (sent, left) = file.for_excel();
    assert_eq!(sent.cases.len(), 648);
    assert_eq!(
        left.iter().map(|c| c.formula.as_str()).collect::<Vec<_>>(),
        ["ISREF($1,$2)", "AREAS($1,$2)"]
    );
    let mut by_function: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &file.cases {
        *by_function.entry(c.function.as_str()).or_default() += 1;
    }
    for f in TWENTY_FOUR.iter().chain(&MOVED_AND_LIMITS) {
        assert!(by_function.get(f).copied().unwrap_or(0) >= 5, "{f}");
    }
    for (f, count) in RULINGS_ALONE {
        assert_eq!(by_function.get(f), Some(&count), "{f}");
    }
    // The 48 and the controls, and no other name.
    assert_eq!(by_function.len(), 49);
    assert_eq!(by_function.get(CONTROL), Some(&2));
    for t in &file.tags {
        assert!(file.cases.iter().any(|c| &c.tag == t), "{t}");
        assert!(
            !t.starts_with(CAUSE_PREFIX) || RULING_T_CAUSES.contains(&t.as_str()),
            "{t}"
        );
    }
    for c in &file.cases {
        // The operator has no name to call, and two cases of VALUE are
        // arithmetic on a time text.
        let held = match c.function.as_str() {
            CONTROL => true,
            "^" => c.formula.contains('^'),
            "VALUE" => {
                calls(&c.formula, "VALUE")
                    || ["\"10:30\"+0", "\"10:30\"*24"].contains(&c.formula.as_str())
            }
            name => calls(&c.formula, name),
        };
        assert!(held, "{}", c.id);
        assert!(!marker_in_literal(&c.formula), "{}", c.id);
        assert!(!block_marker_in_literal(&c.formula), "{}", c.id);
    }
    assert!(FILE_0076.is_ascii());
}

/// Whether `formula` calls `name`: `name(` at the start or after a
/// character that is no letter, digit, `.` or `_`, outside a text literal
/// (specs/0068 ruling J 2: the name read whole).
fn calls(formula: &str, name: &str) -> bool {
    let call = format!("{name}(");
    let mut quoted = false;
    let mut before: Option<char> = None;
    for (i, c) in formula.char_indices() {
        if c == '"' {
            quoted = !quoted;
        } else if !quoted
            && formula[i..].starts_with(&call)
            && !before.is_some_and(|b| b.is_ascii_alphanumeric() || b == '.' || b == '_')
        {
            return true;
        }
        before = Some(c);
    }
    false
}

#[test]
fn the_function_check_reads_the_name_whole() {
    assert!(!calls("MIN(1)", "N"));
    assert!(!calls("LN(2)", "N"));
    assert!(!calls("DSUM(x)", "SUM"));
    assert!(!calls("\"N(\"", "N"));
    assert!(!calls("STDEV.S(1)", "S"));
    assert!(calls("N(1)", "N"));
    assert!(calls("1+N(2)", "N"));
    assert!(calls("SUM(N(1))", "N"));
    assert!(calls("\"x\"&N(1)", "N"));
}

#[test]
fn a_marker_inside_a_text_literal_is_left_alone() {
    assert_eq!(expand("\"$1@1\"&$1&@1", 3), "\"$1@1\"&C3&C10003");
    assert_eq!(expand("\"a\"\"$1\"&$1", 2), "\"a\"\"$1\"&C2");
    assert_eq!(expand_in("\"#1.2\"&#1.2", 5, 27), "\"#1.2\"&AA2");
    assert_eq!(expand_in("SUM(#1:2.3)", 5, 27), "SUM(AA1:AB3)");
}

#[test]
fn a_stale_copy_cell_is_counted_apart_and_not_compared() {
    let file = small();
    let copy = copy_with(
        &file,
        &[
            Written::Number(6.0),
            Written::Text(STALE.into()),
            Written::Boolean(false),
        ],
    );
    let (whole, text) = run(&file, &copy);
    assert!(!whole, "{text}");
    assert!(text.contains("summary\tstale\t1\n"), "{text}");
    assert!(text.contains("summary\tcases_read\t3\n"), "{text}");
    assert!(text.contains("summary\tagree\t1\n"), "{text}");
    assert!(text.contains("summary\tdiffer\t0\n"), "{text}");
    assert!(text.contains("summary\trefused\t0\n"), "{text}");
    assert!(text.contains("stale\ta-1\tINT\t-\n"), "{text}");
    // The stale case is in no function's tally.
    assert!(!text.contains("function\tINT"), "{text}");
}

#[test]
fn the_sides_are_matched_by_case_id() {
    let file = small();
    // The copy's rows of a-1 and b-1 swapped, ids and values together.
    let swapped = parse(
        "# tags: t\n\
         ctl-1\tcontrol\t$1*3\t2\t-\n\
         b-1\tISBLANK\tISBLANK($1)\t\"x\"\tt\n\
         a-1\tINT\tINT($1)\t2.5\t-\n",
    )
    .expect("reads");
    let copy = copy_with(
        &swapped,
        &[
            Written::Number(6.0),
            Written::Boolean(false),
            Written::Number(2.0),
        ],
    );
    let (whole, text) = run(&file, &copy);
    assert!(whole, "{text}");
    assert!(text.contains("summary\tagree\t2\n"), "{text}");
    assert!(text.contains("summary\tmismatched\t0\n"), "{text}");
    // A row that holds another id, where the case's id is at no row.
    let other = parse(
        "# tags: t\n\
         ctl-1\tcontrol\t$1*3\t2\t-\n\
         z-1\tINT\tINT($1)\t2.5\t-\n\
         b-1\tISBLANK\tISBLANK($1)\t\"x\"\tt\n",
    )
    .expect("reads");
    let copy = copy_with(
        &other,
        &[
            Written::Number(6.0),
            Written::Number(2.0),
            Written::Boolean(false),
        ],
    );
    let (whole, text) = run(&file, &copy);
    assert!(!whole, "{text}");
    assert!(text.contains("summary\tmismatched\t1\n"), "{text}");
    assert!(
        text.contains("mismatched\ta-1\tINT\t-\trow 2 holds z-1\n"),
        "{text}"
    );
    assert!(text.contains("summary\tagree\t1\n"), "{text}");
    // An id at two rows.
    let right = [
        Written::Number(6.0),
        Written::Number(2.0),
        Written::Boolean(false),
    ];
    let copy = copy_with(&file, &right);
    let mut package = Package::open(Cursor::new(copy)).expect("opens");
    let part = package.workbook().expect("workbook").sheets[0].part.clone();
    package.set_cell(
        &part,
        CellRef { row: 3, col: 1 },
        emend::cells::Value::Text("a-1".into()),
    );
    let mut twice = Vec::new();
    package.write_to(&mut twice).expect("written");
    let (whole, text) = run(&file, &twice);
    assert!(!whole, "{text}");
    assert!(
        text.contains("mismatched\ta-1\tINT\t-\tthe id at rows [2, 3]\n"),
        "{text}"
    );
    // b-1's id is at no row and its row holds a-1: mismatched too.
    assert!(
        text.contains("mismatched\tb-1\tISBLANK\tt\trow 3 holds a-1\n"),
        "{text}"
    );
}

#[test]
fn a_case_emend_calc_does_not_report_is_counted_apart_from_a_refusal() {
    let file = small();
    let mut ours = BTreeMap::new();
    ours.insert("ctl-1".to_string(), Ok(Ok(Value::Number(6.0))));
    ours.insert("b-1".to_string(), Ok(Ok(Value::Boolean(false))));
    let mut theirs = BTreeMap::new();
    theirs.insert("ctl-1".to_string(), Theirs::Value(Ok(Value::Number(6.0))));
    theirs.insert("a-1".to_string(), Theirs::Value(Ok(Value::Number(2.0))));
    theirs.insert("b-1".to_string(), Theirs::Value(Ok(Value::Boolean(false))));
    let mut out = Vec::new();
    let whole = compare_core(&file, &ours, &theirs, Source::LibreOffice, &mut out).expect("runs");
    let text = String::from_utf8(out).expect("utf-8");
    assert!(!whole, "{text}");
    assert!(text.contains("summary\tnot_reported\t1\n"), "{text}");
    assert!(text.contains("summary\trefused\t0\n"), "{text}");
    assert!(text.contains("summary\tuntagged_refused\t0\n"), "{text}");
    assert!(text.contains("not_reported\ta-1\tINT\t-\t2.0\n"), "{text}");
    // A side not read is counted apart too, and is not whole.
    theirs.insert("a-1".to_string(), Theirs::NotRead("read-error: x".into()));
    ours.insert("a-1".to_string(), Ok(Ok(Value::Number(2.0))));
    let mut out = Vec::new();
    let whole = compare_core(&file, &ours, &theirs, Source::LibreOffice, &mut out).expect("runs");
    let text = String::from_utf8(out).expect("utf-8");
    assert!(!whole, "{text}");
    assert!(text.contains("summary\tnot_read\t1\n"), "{text}");
    assert!(
        text.contains("not_read\ta-1\tINT\t-\tread-error: x\n"),
        "{text}"
    );
}

#[test]
fn the_opener_escape_reads_back_and_a_g17_number_is_the_same_double() {
    for t in ["abc", "a\\b", "x\u{1F600}y", "\u{E9}\t\n", ""] {
        assert_eq!(
            unescape_opener(&escape_opener(t)).as_deref(),
            Ok(t),
            "{t:?}"
        );
    }
    assert_eq!(escape_opener("\u{1F600}"), "\\uD83D\\uDE00");
    assert_eq!(escape_opener("a\\"), "a\\\\");
    assert!(unescape_opener("\\uD83D").is_err());
    assert!(unescape_opener("\\x").is_err());
    assert!(unescape_opener("\\u12").is_err());
    // .NET's ToString("G17") forms, read as Rust reads them.
    for (g17, x) in [
        ("0.10000000000000001", 0.1),
        ("1.0000000000000001E-05", 1e-5),
        ("-1E+300", -1e300),
        ("6", 6.0),
        ("1E+16", 1e16),
    ] {
        assert_eq!(g17.parse::<f64>().ok(), Some(x), "{g17}");
    }
}

/// The results of the small file from emend-calc's own values, with the
/// header line the opener writes.
fn small_results(plant: Option<&str>) -> (File, Vec<u8>, String) {
    let file = small();
    let generated = write(&file).expect("written");
    let mut text = RESULTS_COLUMNS.join("\t");
    text.push('\n');
    for l in results(&file, &generated, "small.xlsx", plant).expect("results") {
        text.push_str(&l);
        text.push('\n');
    }
    (file, generated, text)
}

fn run_excel(file: &File, generated: &[u8], results: &str) -> (bool, String) {
    let mut out = Vec::new();
    let whole = compare_excel(file, generated, "small.xlsx", results, &mut out).expect("compares");
    (whole, String::from_utf8(out).expect("utf-8"))
}

#[test]
fn excel_results_made_from_emend_calc_agree_and_one_planted_value_differs() {
    let (file, generated, text) = small_results(None);
    assert!(
        text.contains("a-1\tsmall.xlsx\t2\ta-1\tn\t2.0\t=INT(C2)\t=INT(C2)\tFalse\tFalse\t\n"),
        "{text}"
    );
    let (whole, out) = run_excel(&file, &generated, &text);
    assert!(whole, "{out}");
    assert!(out.starts_with("summary\tsource\texcel\n"), "{out}");
    assert!(out.contains("summary\tagree\t2\n"), "{out}");
    assert!(out.contains("summary\ttwo_step\t0\n"), "{out}");
    assert!(out.contains("control\tctl-1\t6.0\tyes\n"), "{out}");
    let (_, _, planted) = small_results(Some("a-1"));
    let (whole, out) = run_excel(&file, &generated, &planted);
    assert!(whole, "{out}");
    assert!(out.contains("summary\tdiffer\t1\n"), "{out}");
    assert!(out.contains("differ\ta-1\tINT\t-\t2.0\t3.0\n"), "{out}");
    // Another workbook's lines are not this one's.
    let (whole, out) = run_excel(&file, &generated, &text.replace("small.xlsx", "other.xlsx"));
    assert!(!whole, "{out}");
    assert!(out.contains("summary\tcases_missing\t3\n"), "{out}");
    let mut ids = manifest(&file, "small.xlsx");
    assert_eq!(ids.remove(0), "ctl-1\tsmall.xlsx\t1");
    assert_eq!(ids, ["a-1\tsmall.xlsx\t2", "b-1\tsmall.xlsx\t3"]);
}

#[test]
fn an_excel_line_is_matched_by_row_and_id_and_read_by_its_kind() {
    let (file, generated, text) = small_results(None);
    let line_of = |id: &str| {
        text.lines()
            .find(|l| l.starts_with(&format!("{id}\t")))
            .expect("a line")
            .to_string()
    };
    let a = line_of("a-1");
    let with = |new: &str| text.replace(&a, new);
    let cols: Vec<&str> = a.split('\t').collect();
    let set = |k: usize, v: &str| {
        let mut c = cols.clone();
        c[k] = v;
        c.join("\t")
    };
    // A row or an id read at A that is not the case's.
    for bad in [set(2, "3"), set(3, "b-1")] {
        let (whole, out) = run_excel(&file, &generated, &with(&bad));
        assert!(!whole, "{out}");
        assert!(out.contains("summary\tmismatched\t1\n"), "{out}");
    }
    // A second line for a case.
    let (whole, out) = run_excel(&file, &generated, &format!("{text}{a}\n"));
    assert!(!whole, "{out}");
    assert!(
        out.contains("mismatched\ta-1\tINT\t-\ttwo lines\n"),
        "{out}"
    );
    // A read that failed, and the text stale.
    let (whole, out) = run_excel(
        &file,
        &generated,
        &with(&set(10, "boom").replace("\tn\t2.0\t", "\tread-error\t\t")),
    );
    assert!(!whole, "{out}");
    assert!(
        out.contains("not_read\ta-1\tINT\t-\tread-error: boom\n"),
        "{out}"
    );
    let (whole, out) = run_excel(
        &file,
        &generated,
        &with(&set(4, "s").replace("\t2.0\t", "\tstale\t")),
    );
    assert!(!whole, "{out}");
    assert!(out.contains("summary\tstale\t1\n"), "{out}");
    assert!(out.contains("summary\tdiffer\t0\n"), "{out}");
    // An error the tool does not know differs; a line of no case is not
    // whole.
    let unknown = set(4, "e").replace("\t2.0\t", "\t#SPILL!\t");
    let (_, out) = run_excel(&file, &generated, &with(&unknown));
    assert!(out.contains("differ\ta-1\tINT\t-\t2.0\t#SPILL!\n"), "{out}");
    let stray = a.replacen("a-1", "q-9", 1);
    let (whole, out) = run_excel(&file, &generated, &format!("{text}{stray}\n"));
    assert!(!whole, "{out}");
    assert!(
        out.contains("summary\tunknown_lines\t1\nunknown_line\tq-9\n"),
        "{out}"
    );
    // Formula2 with an @ the formula has not, and an array: listed, not
    // gating.
    let at = set(7, "=@INT(C2)");
    let (whole, out) = run_excel(&file, &generated, &with(&at));
    assert!(whole, "{out}");
    assert!(out.contains("implicit\ta-1\tINT\t=@INT(C2)\n"), "{out}");
    let arr = set(9, "True");
    let (whole, out) = run_excel(&file, &generated, &with(&arr));
    assert!(whole, "{out}");
    assert!(out.contains("summary\tarray\t1\n"), "{out}");
    // A line that is not eleven columns does not read.
    let mut sink = Vec::new();
    assert!(compare_excel(&file, &generated, "small.xlsx", "a\tb\n", &mut sink).is_err());
}

/// Excel's side of a file of one case `a-1`, its value a text as the
/// opener writes it: whether it is whole, and the lines.
fn excel_text(
    function: &str,
    formula: &str,
    inputs: &str,
    tag: &str,
    text: &str,
) -> (bool, String) {
    let file = parse(&format!(
        "# tags: {tag}\na-1\t{function}\t{formula}\t{inputs}\t{tag}\n"
    ))
    .expect("reads");
    let generated = write(&file).expect("written");
    let line = format!("a-1\tsmall.xlsx\t1\ta-1\ts\t{text}\t=x\t=x\tFalse\tFalse\t\n");
    run_excel(&file, &generated, &line)
}

#[test]
fn a_self_naming_case_left_stale_in_excel_is_refused_when_emend_calc_refuses_it() {
    // specs/0071 ruling K 20, as indirect-12.
    let own = "INDIRECT(\"B\"&ROW())+1";
    let (whole, out) = excel_text("INDIRECT", own, "-", SELF_TAG, STALE);
    assert!(whole, "{out}");
    assert!(out.contains("summary\tstale\t0\n"), "{out}");
    assert!(out.contains("summary\trefused\t1\n"), "{out}");
    assert!(
        out.contains("refused\ta-1\tINDIRECT\tH2-indirect-self\trefused.cycle\tstale\n"),
        "{out}"
    );
    // With a value from emend-calc, and with another tag, it is stale.
    for (function, formula, tag) in [("INT", "INT(2.5)", SELF_TAG), ("INDIRECT", own, "t")] {
        let (whole, out) = excel_text(function, formula, "-", tag, STALE);
        assert!(!whole, "{out}");
        assert!(out.contains("summary\tstale\t1\n"), "{out}");
        assert!(out.contains("summary\trefused\t0\n"), "{out}");
    }
    // LibreOffice's side is not Excel's.
    let file = parse(&format!(
        "# tags: {SELF_TAG}\na-1\tINDIRECT\t{own}\t-\t{SELF_TAG}\n"
    ))
    .expect("reads");
    let (whole, out) = run(&file, &copy_with(&file, &[Written::Text(STALE.into())]));
    assert!(!whole, "{out}");
    assert!(out.contains("summary\tstale\t1\n"), "{out}");
}

#[test]
fn half_of_a_pair_from_excel_is_refused_or_differs_and_is_read() {
    // specs/0071 ruling K 20, as mid-9 and replace-10.
    let pair = "\"\\u{1F600}b\"";
    let (whole, out) = excel_text("MID", "MID($1,2,1)", pair, "t", "\\uDE00");
    assert!(whole, "{out}");
    assert!(
        out.contains("refused\ta-1\tMID\tt\trefused.split_character\t\\uDE00\n"),
        "{out}"
    );
    let (whole, out) = excel_text("MID", "MID($1,3,1)", pair, "t", "\\uDE00");
    assert!(whole, "{out}");
    assert!(
        out.contains("differ\ta-1\tMID\tt\t\"b\"\t\\uDE00\n"),
        "{out}"
    );
    assert!(out.contains("summary\tnot_read\t0\n"), "{out}");
    // An escape that does not read is not read.
    let (whole, out) = excel_text("MID", "MID($1,3,1)", pair, "t", "\\uDE");
    assert!(!whole, "{out}");
    assert!(out.contains("summary\tnot_read\t1\n"), "{out}");
}

#[test]
fn a_line_the_opener_could_not_read_holds_no_id_and_is_not_read() {
    // specs/0071 ruling G 10: the opener's own form of the two lines, the
    // id empty and the message last.
    let (file, generated, text) = small_results(None);
    let a = text
        .lines()
        .find(|l| l.starts_with("a-1\t"))
        .expect("a line");
    for kind in ["open-error", "read-error"] {
        let line = format!("a-1\tsmall.xlsx\t2\t\t{kind}\t\t\t\t\t\tno; repair: no");
        let (whole, out) = run_excel(&file, &generated, &text.replace(a, &line));
        assert!(!whole, "{out}");
        assert!(out.contains("summary\tnot_read\t1\n"), "{out}");
        assert!(out.contains("summary\tmismatched\t0\n"), "{out}");
        assert!(
            out.contains(&format!("not_read\ta-1\tINT\t-\t{kind}: no; repair: no\n")),
            "{out}"
        );
        // Its row is still checked.
        let (_, out) = run_excel(
            &file,
            &generated,
            &text.replace(a, &line.replace("\t2\t\t", "\t3\t\t")),
        );
        assert!(out.contains("summary\tmismatched\t1\n"), "{out}");
    }
    // A line that was read and holds no id is still mismatched.
    let bare = a.replace("\t2\ta-1\t", "\t2\t\t");
    assert_ne!(bare, a);
    let (whole, out) = run_excel(&file, &generated, &text.replace(a, &bare));
    assert!(!whole, "{out}");
    assert!(out.contains("summary\tmismatched\t1\n"), "{out}");
    assert!(out.contains("summary\tnot_read\t0\n"), "{out}");
}

#[test]
fn a_case_not_sent_is_left_out_of_excels_side_and_counted_apart() {
    // specs/0071 ruling F 4.
    let lines = "ctl-1\tcontrol\t$1*3\t2\t-\n\
                 a-1\tSUM\tSUM(#1:1.2)\t-^1;2\tt\n\
                 b-1\tSUM\tSUM(#1:1.2)\t-^3;4\t-\n";
    let plain = parse(&format!("# tags: t\n{lines}")).expect("reads");
    let file = parse(&format!("# tags: t\n# not-sent: a-1\n{lines}")).expect("reads");
    assert!(plain.not_sent.is_empty());
    assert_eq!(file.not_sent, ["a-1"]);
    assert!(parse(&format!("# tags: t\n# not-sent: q-1\n{lines}")).is_err());
    // LibreOffice's workbook holds every case, byte for byte as without
    // the header line.
    assert_eq!(
        write(&file).expect("written"),
        write(&plain).expect("written")
    );
    // Excel's side: the case gone, the next a row higher, its block where
    // it was.
    let (sent, left) = file.for_excel();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].id, "a-1");
    assert_eq!(sent.cases[1].expanded(2), file.cases[2].expanded(3));
    assert_eq!(
        manifest(&file, "x.xlsx"),
        ["ctl-1\tx.xlsx\t1", "b-1\tx.xlsx\t2"]
    );
    let generated = write(&sent).expect("written");
    let made = results(&file, &generated, "x.xlsx", None).expect("results");
    assert_eq!(made.len(), 2);
    assert!(
        made[1].starts_with("b-1\tx.xlsx\t2\tb-1\tn\t7.0\t"),
        "{made:?}"
    );
    assert!(results(&file, &generated, "x.xlsx", Some("a-1")).is_err());
    let excel = |text: &str| {
        let mut out = Vec::new();
        let whole = compare_excel(&file, &generated, "x.xlsx", text, &mut out).expect("compares");
        (whole, String::from_utf8(out).expect("utf-8"))
    };
    let (whole, out) = excel(&made.join("\n"));
    assert!(whole, "{out}");
    assert!(out.contains("summary\tcases_written\t2\n"), "{out}");
    assert!(out.contains("summary\tcases_missing\t0\n"), "{out}");
    assert!(out.contains("summary\tagree\t1\n"), "{out}");
    assert!(
        out.contains("summary\tnot_sent\t1\nnot_sent\ta-1\tSUM\tt\n"),
        "{out}"
    );
    // A results line for it is a line of no case.
    let stray = made[1].replacen("b-1", "a-1", 1);
    let (whole, out) = excel(&format!("{}\n{stray}\n", made.join("\n")));
    assert!(!whole, "{out}");
    assert!(out.contains("unknown_line\ta-1\n"), "{out}");
}

#[test]
fn excel_is_compared_without_the_two_step_rounding_and_lists_it() {
    // A value whose 15 digits differ but whose two-step rounding agrees:
    // 1.0000000000000049 is 1.000000000000005 to 16 digits, so
    // 1.00000000000001 two-step, and 1.00000000000000 to 15 directly.
    let file = parse("# tags: t\na-1\tINT\tINT($1)\t2.5\t-\n").expect("reads");
    let (mine, x) = (1.000_000_000_000_004_9_f64, 1.000_000_000_000_01_f64);
    let (m, t) = (Ok(Value::Number(mine)), Ok(Value::Number(x)));
    assert!(harness::agreement(&m, &t).is_none());
    assert_eq!(harness::agreement_lo(&m, &t), Some("digits_15_two_step"));
    let mut ours = BTreeMap::new();
    ours.insert("a-1".to_string(), Ok(m));
    let mut theirs = BTreeMap::new();
    theirs.insert("a-1".to_string(), Theirs::Value(Ok(Value::Number(x))));
    let mut out = Vec::new();
    compare_core(&file, &ours, &theirs, Source::Excel, &mut out).expect("runs");
    let text = String::from_utf8(out).expect("utf-8");
    assert!(text.contains("summary\tdiffer\t1\n"), "{text}");
    assert!(text.contains("summary\ttwo_step\t1\n"), "{text}");
    assert!(text.contains("two_step\ta-1\tINT\t-\n"), "{text}");
}

/// One checklist layout of specs/0071 ruling A 5, built by emend's own
/// calls: `values` set, `extra` run on the package (a table, a name), then
/// `formulas` given to `recalculate` as edits. emend-calc's value or class
/// at each formula cell, by its reference.
fn checklist_layout(
    values: &[(&str, emend::cells::Value)],
    extra: impl FnOnce(&mut Package<Cursor<Vec<u8>>>, &[u8]),
    formulas: &[(&str, &str)],
) -> BTreeMap<String, String> {
    let mut package = Package::new().expect("template");
    let (part, sheet) = first_sheet(&mut package).expect("a sheet");
    for (at, v) in values {
        let cell = CellRef::parse(at.as_bytes()).expect("a reference");
        package.set_cell(&part, cell, v.clone());
    }
    extra(&mut package, &part);
    let mut bytes = Vec::new();
    package.write_to(&mut bytes).expect("written");
    let mut package = Package::open(Cursor::new(bytes)).expect("opens");
    let edits: Vec<Edit> = formulas
        .iter()
        .map(|(at, f)| Edit {
            sheet: sheet.clone(),
            cell: CellRef::parse(at.as_bytes()).expect("a reference"),
            to: To::Formula((*f).to_string()),
        })
        .collect();
    let report = recalc::recalculate(&mut package, &edits, Some(NOW)).expect("recalculates");
    let name = |c: CellRef| format!("{}{}", letters(c.col), c.row);
    let mut out = BTreeMap::new();
    for (at, w) in &report.written {
        out.insert(name(at.cell), show(&harness::of_written(w)));
    }
    for (at, class) in &report.kept {
        out.insert(name(at.cell), harness::class_key(class));
    }
    out
}

#[test]
fn the_checklist_line_h2_a_cycle_of_two_cells_through_indirect() {
    // specs/0069 ruling H 2: neither cell is given a value.
    let got = checklist_layout(
        &[],
        |_, _| {},
        &[("A1", "INDIRECT(\"B1\")"), ("B1", "A1+1")],
    );
    // A1 is kept for the order, B1 stale.
    assert_eq!(
        got.get("A1").map(String::as_str),
        Some("refused.cell_refused"),
        "{got:?}"
    );
    assert_eq!(got.get("B1").map(String::as_str), Some("stale"), "{got:?}");
}

#[test]
fn the_checklist_line_h3_a_tables_bare_name_through_indirect() {
    // specs/0069 ruling H 3: the table's data, 1 + 2 + 3 + 4. The name is
    // Tbl: T1 reads as a cell reference and no table may take it.
    use emend::cells::Value as V;
    let got = checklist_layout(
        &[
            ("A1", V::Text("p".into())),
            ("B1", V::Text("q".into())),
            ("A2", V::Number(1.0)),
            ("B2", V::Number(2.0)),
            ("A3", V::Number(3.0)),
            ("B3", V::Number(4.0)),
        ],
        |package, part| {
            let area = emend::cells::Area::parse(b"A1:B3").expect("an area");
            let table = emend::Table {
                name: "Tbl",
                columns: &["p", "q"],
                style: None,
            };
            package.add_table(part, area, table).expect("a table");
        },
        &[("D1", "SUM(INDIRECT(\"Tbl\"))")],
    );
    assert_eq!(got.get("D1").map(String::as_str), Some("10.0"), "{got:?}");
}

#[test]
fn the_checklist_line_i2_a_defined_name_in_a_database_functions_array_place() {
    // specs/0070 ruling G 4 (b): the name names its sheet's area; the
    // records whose k begins with "a" (the prefix rule) are 1 and 3.
    use emend::cells::Value as V;
    let got = checklist_layout(
        &[
            ("A1", V::Text("k".into())),
            ("B1", V::Text("v".into())),
            ("A2", V::Text("a".into())),
            ("B2", V::Number(1.0)),
            ("A3", V::Text("b".into())),
            ("B3", V::Number(2.0)),
            ("A4", V::Text("a".into())),
            ("B4", V::Number(3.0)),
            ("D1", V::Text("k".into())),
            ("D2", V::Text("a".into())),
        ],
        |package, _| {
            let sheet = package.workbook().expect("workbook").sheets[0].name.clone();
            package
                .add_defined_name("DB", &format!("{sheet}!$A$1:$B$4"), None)
                .expect("a name");
        },
        &[("F1", "DSUM(DB,\"v\",D1:D2)")],
    );
    assert_eq!(got.get("F1").map(String::as_str), Some("4.0"), "{got:?}");
}
