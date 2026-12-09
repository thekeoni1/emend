//! The lexer against the translator over a corpus (`specs/0054`,
//! "Acceptance", agreement with the translator). Runs only when
//! `EMEND_AGREEMENT_CORPUS` names a directory; skipped, and passing, when it
//! is unset, so the gate's test runs do nothing here.
//!
//! For every shared formula member of every worksheet of every
//! `<id>.<ext>` file in the directory, the master's text is moved by the
//! member's offset twice: by the lexer's relative references, moved and
//! joined here, and by `translated_formula`. The two are compared; a
//! difference is printed as a count by workbook id, never as text, and is a
//! finding for planning, not a failure of this test. The test prints ids and
//! counts alone.

use std::collections::BTreeMap;

use super::*;
use crate::FormulaKind;
use crate::refs::{self, Axis, Kind};

const VARIABLE: &str = "EMEND_AGREEMENT_CORPUS";

/// A column number's letters.
fn letters(mut column: i64) -> String {
    let mut out = Vec::new();
    while column > 0 {
        out.push(b'A' + ((column - 1) % 26) as u8);
        column = (column - 1) / 26;
    }
    out.reverse();
    String::from_utf8(out).expect("ASCII")
}

/// `text` with each relative component of each reference the lexer finds
/// moved `dr` rows and `dc` columns, every other byte as written; `None`
/// when the text is unreadable or a moved component leaves the grid.
fn moved_by_the_lexer(text: &str, dr: i64, dc: i64) -> Option<String> {
    let spans = refs::spans(text).ok()?;
    let mut out = String::with_capacity(text.len());
    for span in &spans {
        let Kind::Reference(reference) = &span.kind else {
            out.push_str(&text[span.range.clone()]);
            continue;
        };
        let mut at = span.range.start;
        for c in &reference.components {
            out.push_str(&text[at..c.range.start]);
            let written = &text[c.range.clone()];
            let column = c.axis == Axis::Column;
            let d = if column { dc } else { dr };
            if c.absolute || d == 0 {
                out.push_str(written);
            } else if column {
                let to = i64::from(c.index) + d;
                if !(1..=16384).contains(&to) {
                    return None;
                }
                let new = letters(to);
                if written.bytes().all(|b| b.is_ascii_lowercase()) {
                    out.push_str(&new.to_ascii_lowercase());
                } else {
                    out.push_str(&new);
                }
            } else {
                let to = i64::from(c.index) + d;
                if !(1..=1_048_576).contains(&to) {
                    return None;
                }
                out.push_str(&to.to_string());
            }
            at = c.range.end;
        }
        out.push_str(&text[at..span.range.end]);
    }
    Some(out)
}

/// The id of a corpus file's name, `<id>.<ext>`, when it has that form.
fn corpus_id(name: &str) -> Option<String> {
    let (stem, ext) = name.rsplit_once('.')?;
    let ok = stem.len() == 12
        && stem
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && matches!(ext, "xlsx" | "xlsm" | "xltx");
    ok.then(|| stem.to_string())
}

#[derive(Default)]
struct Tally {
    members: u64,
    agree: u64,
    differ: u64,
    both_refuse: u64,
    with_own_text: u64,
    no_master: u64,
    sheets_not_read: u64,
}

fn tally(path: &std::path::Path) -> Result<Tally, Error> {
    let file = std::fs::File::open(path)?;
    let mut book = Package::open(std::io::BufReader::new(file))?;
    let parts: Vec<Vec<u8>> = book
        .workbook()?
        .sheets
        .iter()
        .map(|s| s.part.clone())
        .collect();
    let mut t = Tally::default();
    for part in parts {
        let mut masters: BTreeMap<u32, (CellRef, String)> = BTreeMap::new();
        let mut members: Vec<(u32, CellRef, bool)> = Vec::new();
        let Ok(cells) = book.cells(&part) else {
            t.sheets_not_read += 1;
            continue;
        };
        for cell in cells {
            let cell = cell?;
            let Some(formula) = cell.formula else {
                continue;
            };
            if let FormulaKind::Shared { index, master } = formula.kind {
                if master {
                    masters.insert(index, (cell.reference, formula.text));
                } else {
                    members.push((index, cell.reference, !formula.text.is_empty()));
                }
            }
        }
        for (index, at, own) in members {
            t.members += 1;
            if own {
                t.with_own_text += 1;
                continue;
            }
            let Some((from, text)) = masters.get(&index) else {
                t.no_master += 1;
                continue;
            };
            let dr = i64::from(at.row) - i64::from(from.row);
            let dc = i64::from(at.col) - i64::from(from.col);
            let ours = moved_by_the_lexer(text, dr, dc);
            let theirs = translated_formula(text, dr, dc).ok();
            match (ours, theirs) {
                (None, None) => t.both_refuse += 1,
                (a, b) if a == b => t.agree += 1,
                _ => t.differ += 1,
            }
        }
    }
    Ok(t)
}

#[test]
fn shared_members_agree_with_the_translator_over_a_corpus() {
    let Some(dir) = std::env::var_os(VARIABLE) else {
        println!("agreement: skipped, {VARIABLE} is unset");
        return;
    };
    let mut books = BTreeMap::new();
    for entry in std::fs::read_dir(dir).expect("the corpus directory is read") {
        let entry = entry.expect("the corpus directory is listed");
        if let Some(id) = entry.file_name().to_str().and_then(corpus_id) {
            books.insert(id, entry.path());
        }
    }
    let mut total = Tally::default();
    let mut unreadable = 0u64;
    for (id, path) in &books {
        let Ok(t) = tally(path) else {
            println!("agreement\t{id}\tworkbook_unreadable\t1");
            unreadable += 1;
            continue;
        };
        if t.members > 0 || t.sheets_not_read > 0 {
            println!(
                "agreement\t{id}\tmembers\t{}\tagree\t{}\tdiffer\t{}\tboth_refuse\t{}\twith_own_text\t{}\tno_master\t{}\tsheets_not_read\t{}",
                t.members,
                t.agree,
                t.differ,
                t.both_refuse,
                t.with_own_text,
                t.no_master,
                t.sheets_not_read
            );
        }
        total.members += t.members;
        total.agree += t.agree;
        total.differ += t.differ;
        total.both_refuse += t.both_refuse;
        total.with_own_text += t.with_own_text;
        total.no_master += t.no_master;
        total.sheets_not_read += t.sheets_not_read;
    }
    println!(
        "agreement\ttotal\tworkbooks\t{}\tunreadable\t{unreadable}\tmembers\t{}\tagree\t{}\tdiffer\t{}\tboth_refuse\t{}\twith_own_text\t{}\tno_master\t{}\tsheets_not_read\t{}",
        books.len(),
        total.members,
        total.agree,
        total.differ,
        total.both_refuse,
        total.with_own_text,
        total.no_master,
        total.sheets_not_read
    );
    let whole = total.differ == 0 && unreadable == 0 && !books.is_empty();
    println!("agreement\twhole\t{}", if whole { "yes" } else { "no" });
}

#[test]
fn the_lexer_moves_as_the_translator_does_on_fictional_texts() {
    for (text, dr, dc) in [
        ("B2*2+C3", 2, 1),
        ("SUM($A$1:b2)", 1, 1),
        ("Data!A1+'Q1 Plan'!$B2", 3, 0),
        ("A:B+2:3", 1, 1),
        ("\"A1\"&Rate", 4, 4),
        ("XFD1", 0, 1),
    ] {
        assert_eq!(
            moved_by_the_lexer(text, dr, dc),
            translated_formula(text, dr, dc).ok(),
            "{text:?}"
        );
    }
}
