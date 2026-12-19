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
            assert!(c.formula.contains(&format!("{}(", c.function)), "{}", c.id);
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
    // generated workbook's bytes.
    let file = parse(FILE).expect("reads");
    assert_eq!(file.cases.len(), 387);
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
    assert_eq!(fnv(text.as_bytes()), 0x464a_e4fe_a986_ec36);
    assert_eq!(fnv(&write(&file).expect("written")), 0x2267_2fea_746c_a61a);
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
    assert_eq!(file.cases.len(), 281);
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
            assert!(c.formula.contains(&format!("{}(", c.function)), "{}", c.id);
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
    let file = parse(FILE_0069).expect("reads");
    assert_eq!(file.cases.len(), 281);
    for c in &file.cases {
        assert!(c.block.is_empty() && c.block_col == 0, "{}", c.id);
    }
    assert_eq!(fnv(&write(&file).expect("written")), 0x3435_a25e_f16f_65c1);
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
    assert_eq!(file.cases.len(), 136);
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
            assert!(c.formula.contains(&format!("{}(", c.function)), "{}", c.id);
        }
        assert!(!marker_in_literal(&c.formula), "{}", c.id);
        assert!(!block_marker_in_literal(&c.formula), "{}", c.id);
    }
    // The ten ROUND twins of ruling I 4, five IRR and five RATE, untagged.
    let twins: Vec<&Case> = file
        .cases
        .iter()
        .filter(|c| c.formula.starts_with("ROUND(") && c.formula.ends_with(",12)"))
        .collect();
    assert_eq!(twins.len(), 10);
    for f in ["IRR", "RATE"] {
        assert_eq!(twins.iter().filter(|c| c.function == f).count(), 5, "{f}");
    }
    assert!(twins.iter().all(|c| c.tag == "-"));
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
