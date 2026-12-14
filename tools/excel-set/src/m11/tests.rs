//! The tests of Milestone 11's set (specs/0066, the brief's point 3 and
//! ruling C 2).

use super::*;

fn made() -> (Vec<Book>, Vec<Made>) {
    let books = items::books();
    let made = books.iter().map(|b| make(b).expect(&b.file)).collect();
    (books, made)
}

#[test]
fn the_set_is_made_twice_the_same() {
    let (books, first) = made();
    let (_, second) = made();
    for ((b, x), y) in books.iter().zip(&first).zip(&second) {
        assert!(x.input == y.input, "{}: the input differs", b.file);
        assert!(x.output == y.output, "{}: the output differs", b.file);
    }
    let a = texts(&books, &first).expect("the texts are written");
    let b = texts(&books, &second).expect("the texts are written");
    assert_eq!(a.results, b.results);
    assert_eq!(a.manifest, b.manifest);
    assert_eq!(a.cases, b.cases);
    assert_eq!(a.edits, b.edits);
    assert_eq!(a.checklist, b.checklist);
}

#[test]
fn no_result_is_the_sentinel_and_every_case_has_its_lines() {
    let (books, made) = made();
    let t = texts(&books, &made).expect("no result equals the sentinel");
    assert!(t.manifest.starts_with("# set m11\ncase\t"));
    // The tables the opener reads hold no quote character (D 4).
    assert!(!t.manifest.contains('"') && !t.edits.contains('"'));
    assert!(t.edits.contains("\\u0022"));
    let cases = t.manifest.lines().count() - 2;
    assert_eq!(t.cases.lines().count() - 1, cases);
    let post = t.results.lines().filter(|l| l.contains("\tpost\t")).count();
    assert_eq!(post, cases);
    for line in t.results.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 9, "{line}");
        assert!(!(f[5] == "s" && f[6] == SENTINEL), "{line}");
        // A recalculation's pre line exists only in a file with edits.
        if f[4] == "pre" {
            let book = books.iter().find(|b| b.file == f[1]).expect("its book");
            assert!(!book.edits.is_empty(), "{line}");
        }
    }
}

#[test]
fn the_texts_refuse_a_result_that_is_the_sentinel() {
    let (books, mut made) = made();
    let key = made[0].outcomes.keys().next().expect("a case").clone();
    made[0].outcomes.get_mut(&key).expect("the case").1 = Outcome {
        kind: "s",
        value: SENTINEL.into(),
        class: "written".into(),
    };
    assert!(texts(&books, &made).is_err());
}

#[test]
fn every_function_and_rule_item_is_in_the_set() {
    let books = items::books();
    let items: BTreeSet<String> = books
        .iter()
        .flat_map(|b| b.listed())
        .map(|(_, _, f)| f.item)
        .collect();
    for i in 1..=28 {
        assert!(items.contains(&format!("F{i:02}")), "F{i:02}");
    }
    for i in 1..=87 {
        assert!(items.contains(&format!("R{i}")), "R{i}");
    }
    // Every function keeps its head case, on a sheet of its own name
    // (ruling C 10).
    let functions = &books[0];
    for i in 1..=28 {
        let name = format!("F{i:02}");
        let sheet = functions
            .sheets
            .iter()
            .find(|s| s.name == name)
            .expect("the head case's sheet");
        assert!(
            sheet
                .cells
                .iter()
                .any(|(_, c)| matches!(c, Content::Formula(_)))
        );
    }
}

#[test]
fn every_unit_case_is_carried_once() {
    let (_, in1900) = items::unit_sheets(false);
    let (_, in1904) = items::unit_sheets(true);
    assert_eq!(in1900.len(), unit::ROWS.len());
    for (k, u) in unit::ROWS.iter().enumerate() {
        let (a, b) = (&in1900[k], &in1904[k]);
        assert!(a.is_empty() != b.is_empty(), "{}", u.formula);
        let outcome = if a.is_empty() { b } else { a };
        assert!(
            outcome.starts_with("carried ") || outcome.starts_with("not carried: "),
            "{outcome}"
        );
    }
}

#[test]
fn every_input_formula_holds_the_sentinel_or_a_given_value() {
    for b in items::books() {
        let input = build(&b).expect(&b.file);
        let mut archive = emend::Archive::open(Cursor::new(input.clone())).expect("an archive");
        let sheets: Vec<Vec<u8>> = archive
            .entries()
            .iter()
            .map(|e| e.name().to_vec())
            .filter(|n| n.starts_with(b"xl/worksheets/sheet"))
            .collect();
        let mut held = 0;
        for name in sheets {
            let index = archive
                .entries()
                .iter()
                .position(|e| e.name() == &name[..])
                .expect("the entry");
            let mut part = String::new();
            archive
                .read(index)
                .expect("the entry reads")
                .read_to_string(&mut part)
                .expect("UTF-8");
            held += part.matches(&format!("<v>{SENTINEL}</v>")).count();
        }
        let formulas = b
            .sheets
            .iter()
            .flat_map(|s| &s.cells)
            .filter(|(_, c)| matches!(c, Content::Formula(_)))
            .count();
        // A shared member's cell keeps its sentinel; a given value is not
        // the sentinel.
        assert_eq!(held + b.given.len(), formulas, "{}", b.file);
    }
}

#[test]
fn a_substitution_must_occur_exactly_once() {
    assert_eq!(once("a-b-c", "b", "x").expect("once"), "a-x-c");
    assert!(once("a-b-b", "b", "x").is_err());
    assert!(once("a-c", "b", "x").is_err());
}

#[test]
fn texts_are_escaped_to_ascii() {
    assert_eq!(escape("a\\b"), "a\\\\b");
    assert_eq!(escape("\u{e9}"), "\\u00E9");
    assert_eq!(escape("\u{1F600}"), "\\uD83D\\uDE00");
    assert_eq!(escape("\t\n"), "\\u0009\\u000A");
    assert_eq!(escape("=SUM(A1:A3)&\"x\""), "=SUM(A1:A3)&\"x\"");
}

#[test]
fn a_case_id_names_its_item() {
    assert_eq!(item_of("R79c"), "R79");
    assert_eq!(item_of("R42ah"), "R42");
    assert_eq!(item_of("F07t012"), "F07");
    assert_eq!(item_of("Ca"), "C");
    assert_eq!(item_of("R85n"), "R85");
}

#[test]
fn numbers_are_written_as_the_shortest_text_of_their_double() {
    assert_eq!(number(0.1 + 0.2), "0.30000000000000004");
    assert_eq!(number(1300.0), "1300.0");
    assert_eq!(number(-0.0), "-0.0");
    assert_eq!(number(5.551115123125783e-17), "5.551115123125783e-17");
}
