//! Tests of the count by producer and function, over the comparison's
//! fictional workbook (`compare::tests::book_with_app`).

use super::*;
use crate::compare::tests::book_with_app;

const EXCEL: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>Microsoft Excel</Application></Properties>"#;
const OTHER: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application xml:space="preserve">SomeOtherTool</Application></Properties>"#;

fn run(home: &str, app: Option<&str>) -> Counts {
    book(book_with_app(home, "", app)).expect("the fictional workbook reads")
}

fn n(c: &Counts, key: &str) -> u64 {
    c.get(key).copied().unwrap_or(0)
}

#[test]
fn each_function_is_counted_once_per_cell_by_plan_and_producer() {
    let c = run(
        r#"<c r="A1"><v>1</v></c><c r="B1"><f>SUM(A1,SUM(A1))+MAX(A1)</f><v>2</v></c><c r="C1"><f>SUM(A1)</f><v>1</v></c><c r="D1"><f>A1+1</f><v>2</v></c>"#,
        Some(EXCEL),
    );
    assert_eq!(n(&c, "producer.excel"), 1);
    assert_eq!(n(&c, "formula.cells"), 3);
    assert_eq!(n(&c, "fn.excel.cells.SUM"), 2);
    assert_eq!(n(&c, "fn.excel.part3_4.SUM"), 2);
    assert_eq!(n(&c, "fn.excel.cells.MAX"), 1);
    assert_eq!(n(&c, "first_set.excel.cells"), 2);
    assert_eq!(n(&c, "first_set.excel.part3_4"), 2);
    assert!(
        c.keys()
            .all(|k| !k.contains(".other.") && !k.contains(".absent."))
    );
}

#[test]
fn a_name_a_table_or_a_function_outside_the_set_is_not_first_set() {
    let c = run(
        r#"<c r="A1"><f>SUM(Rate)</f><v>1</v></c><c r="B1"><f>SUM(A1)+LEN(A1)</f><v>1</v></c><c r="C1"><f>SUM(T[x])</f><v>1</v></c><c r="D1"><f>IF(A1,1,2)</f><v>1</v></c>"#,
        Some(OTHER),
    );
    assert_eq!(n(&c, "producer.other"), 1);
    assert_eq!(n(&c, "fn.other.cells.SUM"), 3);
    assert_eq!(n(&c, "fn.other.part5.SUM"), 2);
    assert_eq!(n(&c, "fn.other.cells.LEN"), 1);
    assert_eq!(n(&c, "fn.other.cells.IF"), 1);
    assert_eq!(n(&c, "first_set.other.cells"), 1);
}

#[test]
fn a_shared_member_calls_its_masters_functions() {
    let c = run(
        r#"<c r="A1"><f t="shared" ref="A1:C1" si="0">ROUND(1,0)</f><v>1</v></c><c r="B1"><f t="shared" si="0"/><v>1</v></c><c r="C1"><f t="shared" si="7"/><v>1</v></c>"#,
        None,
    );
    assert_eq!(n(&c, "producer.absent"), 1);
    assert_eq!(n(&c, "formula.cells"), 3);
    assert_eq!(n(&c, "fn.absent.cells.ROUND"), 2);
    assert_eq!(n(&c, "fn.absent.part3_4.ROUND"), 1);
    assert_eq!(n(&c, "fn.absent.part5.ROUND"), 1);
    assert_eq!(n(&c, "first_set.absent.cells"), 2);
}

#[test]
fn a_kept_plan_key_is_written_with_underscores_and_the_name_is_last() {
    let c = run(
        r#"<c r="A1"><f>OFFSET(A1,0,0)</f><v>1</v></c><c r="B1"><f>SUM(1)</f></c>"#,
        Some(EXCEL),
    );
    assert_eq!(n(&c, "fn.excel.kept_volatile.OFFSET"), 1);
    assert_eq!(n(&c, "fn.excel.kept_no_cached.SUM"), 1);
    assert_eq!(n(&c, "first_set.excel.kept_volatile"), 1);
    assert_eq!(corpus_functions().count(), 52);
    let all: std::collections::BTreeSet<_> = corpus_functions().collect();
    assert_eq!(all.len(), 52);
}

#[test]
fn the_printout_holds_ids_keys_counts_and_function_names_alone() {
    let books = vec![
        (
            "000000000001".to_string(),
            Ok(run(r#"<c r="A1"><f>SUM(1)</f><v>1</v></c>"#, Some(EXCEL))),
        ),
        (
            "000000000002".to_string(),
            Ok(run(
                r#"<c r="A1"><f>LEN("ab")</f><v>2</v></c>"#,
                Some(OTHER),
            )),
        ),
    ];
    let mut out = Vec::new();
    assert!(crate::print_functions(&books, 0, &mut out));
    let text = String::from_utf8(out).expect("utf-8");
    assert!(!text.contains("SomeOtherTool"));
    assert!(!text.contains("Home"));
    assert!(text.contains("total\tfn.excel.cells.LEN\t0\n"));
    assert!(text.contains("total\tfn.absent.cells.SLOPE\t0\n"));
    assert!(text.contains("summary\tcorpus_functions\t52\n"));
    assert!(text.contains("summary\tfunctions_called\t2\n"));
    assert!(text.contains("summary\tfunctions_uncalled.all\t50\n"));
    assert!(text.contains("summary\tfunctions_uncalled.excel\t51\n"));
    assert!(text.contains("summary\tfunctions_uncalled.other\t51\n"));
    assert!(text.contains("summary\tfunctions_uncalled.absent\t52\n"));
    assert!(text.contains("summary\tfirst_set_uncalled.excel\t32\n"));
    assert!(text.contains("summary\tfirst_set_uncalled.other\t33\n"));
    assert!(text.contains("excel_function\tSUM\t1\n"));
    assert!(!text.contains("excel_function\tLEN"));
    assert!(text.contains("summary\tproducers_cover_every_workbook\tyes\n"));
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 3, "{line}");
        assert!(
            fields[2].bytes().all(|b| b.is_ascii_digit()) || matches!(fields[2], "yes" | "no"),
            "{line}"
        );
    }
}
