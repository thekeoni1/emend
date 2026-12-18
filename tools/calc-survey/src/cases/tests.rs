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
