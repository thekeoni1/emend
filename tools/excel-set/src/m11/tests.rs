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

/// The cells a formula reads, as emend-calc reads them in its probe
/// workbook as built: each read is recorded by sheet name and cell.
struct Recording<'a> {
    book: &'a Book,
    sheet: usize,
    own: (u32, u32),
    read: BTreeSet<(String, u32, u32)>,
}

impl Recording<'_> {
    fn sheet_name(&self, sheet: Option<&emend_calc::eval::Sheet>) -> String {
        sheet.map_or(self.book.sheets[self.sheet].name.clone(), |s| {
            s.name.clone()
        })
    }

    fn find_name(&self, scope: Option<&str>, name: &str) -> Option<String> {
        self.book
            .names
            .iter()
            .find(|(n, _, s)| n.eq_ignore_ascii_case(name) && s.as_deref() == scope)
            .map(|(_, t, _)| t.clone())
    }
}

impl emend_calc::eval::Cells for Recording<'_> {
    fn value(&mut self, cell: &emend_calc::eval::Cell) -> Option<emend_calc::value::Value> {
        use emend_calc::value::Value as W;
        let sheet = self.sheet_name(cell.sheet.as_ref());
        self.read.insert((sheet.clone(), cell.row, cell.column));
        let at = emend::CellRef {
            row: cell.row,
            col: cell.column,
        }
        .a1();
        let held = self
            .book
            .sheets
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(&sheet))
            .and_then(|s| s.cells.iter().find(|(a, _)| *a == at))
            .map(|(_, c)| c);
        Some(match held {
            None => W::Empty,
            Some(Content::Formula(_)) => W::Number(0.0),
            Some(Content::Input(_)) => W::Error(emend_calc::value::ErrorValue::NA),
            Some(Content::Value(V::N(n))) => W::Number(*n),
            Some(Content::Value(V::S(t))) => W::Text(t.clone()),
            Some(Content::Value(V::B(b))) => W::Boolean(*b),
        })
    }

    fn own_cell(&self) -> Option<(u32, u32)> {
        Some(self.own)
    }

    fn used(&mut self, sheet: Option<&emend_calc::eval::Sheet>) -> Option<(u32, u32)> {
        let name = self.sheet_name(sheet);
        let mut last = (0, 0);
        for s in self
            .book
            .sheets
            .iter()
            .filter(|s| s.name.eq_ignore_ascii_case(&name))
        {
            for (at, _) in &s.cells {
                let c = cell(at).expect("a cell");
                last = (last.0.max(c.row), last.1.max(c.col));
            }
        }
        Some(last)
    }

    fn today(&self) -> Option<f64> {
        Some(46005.0)
    }

    fn name(&mut self, sheet: Option<&emend_calc::eval::Sheet>, name: &str) -> Option<String> {
        let scope = self.sheet_name(sheet);
        self.find_name(Some(&scope), name)
            .or_else(|| self.find_name(None, name))
    }

    fn workbook_name(&mut self, name: &str) -> Option<String> {
        self.find_name(None, name)
    }

    fn name_is_the_sheets(
        &mut self,
        sheet: Option<&emend_calc::eval::Sheet>,
        name: &str,
    ) -> Option<bool> {
        let scope = self.sheet_name(sheet);
        Some(self.find_name(Some(&scope), name).is_some())
    }
}

/// The areas a formula's text names: sheet (`None` for its own), top, left,
/// bottom, right; whole columns and rows run to the grid's edge. A
/// reference to a deleted sheet (`#REF!A1`) names none.
fn written_areas(
    text: &str,
    expr: &emend_calc::parser::Expr,
    out: &mut Vec<(Option<String>, u32, u32, u32, u32)>,
) {
    use emend::refs::{Axis, Sheets};
    use emend_calc::parser::Expr;
    match expr {
        Expr::Reference {
            reference,
            qualifier,
            ..
        } => {
            if qualifier
                .as_ref()
                .is_some_and(|q| q.sheets == Sheets::Deleted)
            {
                return;
            }
            let sheet = qualifier
                .as_ref()
                .map(|q| text[q.range.clone()].trim_matches('\'').to_string());
            let (mut rows, mut cols) = (Vec::new(), Vec::new());
            for c in &reference.components {
                match c.axis {
                    Axis::Row => rows.push(c.index),
                    _ => cols.push(c.index),
                }
            }
            let span = |v: &[u32], max: u32| match v {
                [] => (1, max),
                [a] => (*a, *a),
                [a, b, ..] => ((*a).min(*b), (*a).max(*b)),
            };
            let (top, bottom) = span(&rows, 1_048_576);
            let (left, right) = span(&cols, 16_384);
            out.push((sheet, top, left, bottom, right));
        }
        Expr::Call { arguments, .. } => {
            for a in arguments {
                if let Some(e) = &a.value {
                    written_areas(text, e, out);
                }
            }
        }
        Expr::Group { inner, .. } => written_areas(text, inner, out),
        Expr::Prefix { operand, .. } | Expr::Percent { operand, .. } => {
            written_areas(text, operand, out);
        }
        Expr::Chain { first, steps } => {
            written_areas(text, first, out);
            for s in steps {
                written_areas(text, &s.right, out);
            }
        }
        _ => {}
    }
}

/// specs/0066 ruling G 7: no probe reads a cell that holds another case's
/// formula, in its workbook as built: neither a cell emend-calc reads in
/// evaluating it nor one its text names, on any sheet. A probe of the ten
/// sheets holds its sheet's inputs, a grid's error cell among them as an
/// input formula.
#[test]
fn no_probe_reads_a_cell_that_holds_another_cases_formula() {
    let books = items::books();
    let probes: Vec<&Book> = books.iter().filter(|b| b.group == Group::Probe).collect();
    let (cases, found) = reads_of_other_cases(&probes);
    assert_eq!(cases, 137 + 42);
    assert!(found.is_empty(), "{found:#?}");
    // A planted control: a probe whose case reads another case's cell, and
    // the grid's error cell as a case.
    let mut planted = Book::new("planted.xlsx", Group::Probe);
    planted.sheets.push(Sheet {
        name: "Sheet1".into(),
        cells: vec![
            (
                "A1".into(),
                Content::Formula(Formula {
                    id: "P1".into(),
                    item: "P1".into(),
                    text: "NA()".into(),
                    rule: String::new(),
                    source: String::new(),
                }),
            ),
            (
                "B1".into(),
                Content::Formula(Formula {
                    id: "P2".into(),
                    item: "P2".into(),
                    text: "COUNTIF(A1:A2,\">0\")".into(),
                    rule: String::new(),
                    source: String::new(),
                }),
            ),
        ],
    });
    let (_, found) = reads_of_other_cases(&[&planted]);
    assert_eq!(found, ["P2 reads sheet1!A1"]);
}

/// The probes' cases, counted, and each read of another case's cell.
fn reads_of_other_cases(books: &[&Book]) -> (usize, Vec<String>) {
    let mut probes = 0;
    let mut found = Vec::new();
    for &book in books {
        let formulas: Vec<(String, String, (u32, u32))> = book
            .sheets
            .iter()
            .flat_map(|s| s.cells.iter().map(move |(a, c)| (s, a, c)))
            .filter(|(_, _, c)| matches!(c, Content::Formula(_)))
            .map(|(s, a, _)| {
                let c = cell(a).expect("a cell");
                (s.name.to_lowercase(), a.clone(), (c.row, c.col))
            })
            .collect();
        for (k, sheet) in book.sheets.iter().enumerate() {
            for (at, c) in &sheet.cells {
                let Content::Formula(f) = c else { continue };
                probes += 1;
                let own = cell(at).expect("a cell");
                let parsed = emend_calc::parser::parse(&f.text).expect(&f.id);
                let mut rec = Recording {
                    book,
                    sheet: k,
                    own: (own.row, own.col),
                    read: BTreeSet::new(),
                };
                let _ = emend_calc::eval::evaluate(&parsed, &mut rec);
                let mut areas = Vec::new();
                written_areas(&f.text, &parsed.expr, &mut areas);
                for (s, r, c) in &rec.read {
                    areas.push((Some(s.clone()), *r, *c, *r, *c));
                }
                for (s, top, left, bottom, right) in areas {
                    let s = s.unwrap_or(sheet.name.clone()).to_lowercase();
                    for (os, oa, (r, c)) in &formulas {
                        let inside = (top..=bottom).contains(r) && (left..=right).contains(c);
                        if inside && *os == s && !(oa == at && *os == sheet.name.to_lowercase()) {
                            found.push(format!("{} reads {os}!{oa}", f.id));
                        }
                    }
                }
            }
        }
    }
    found.sort();
    found.dedup();
    (probes, found)
}

/// specs/0066 ruling G 6: each input of R85's probe reads back from the
/// built workbook as the double meant, bit for bit.
#[test]
fn r85s_inputs_read_back_as_the_doubles_meant() {
    let books = items::books();
    let book = books
        .iter()
        .find(|b| b.file == "probe-R85.xlsx")
        .expect("R85's probe");
    let input = build(book).expect("built");
    let mut p = open(&input).expect("opens");
    let mut stored = BTreeMap::new();
    for c in p.cells(SHEET1).expect("the sheet") {
        let c = c.expect("a cell");
        if c.formula.is_none() {
            stored.insert(c.reference.a1(), c.number().expect("a number"));
        }
    }
    let meant = items::r85_inputs();
    assert_eq!(meant.len(), 48);
    assert_eq!(stored.len(), meant.len());
    for (at, x) in meant {
        assert_eq!(stored[&at].to_bits(), x.to_bits(), "{at}");
    }
    // The steps run from one unit in the last place to 128.
    assert_eq!(meant_ratio(1.0, 1), f64::EPSILON);
    assert_eq!(meant_ratio(1024.0, 128), 128.0 * f64::EPSILON);
}

fn meant_ratio(m: f64, k: u32) -> f64 {
    (m * (1.0 + f64::from(k) * f64::EPSILON) - m) / m
}
