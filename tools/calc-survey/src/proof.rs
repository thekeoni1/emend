//! The parser's corpus proof (`specs/0061-calc-survey-and-parser.md`, "The
//! parser (P2)", and planning's ruling B 3): every formula text the survey
//! reads is parsed by `emend_calc::parser::parse`, printed back by
//! `print_back`, and the two compared byte for byte.
//!
//! A formula text is what the survey counts as `formula.texts`: a worksheet
//! cell's formula that is not a shared formula's member and whose text is
//! not empty. Only counts are kept: nothing of a text, a name or a value.

use std::io::{Read, Seek};

use emend::cells::FormulaKind;
use emend::package::{Package, SheetKind};
use emend_calc::parser::{self, Class};

use crate::analyse::{Counts, add};

/// The keys every proof prints, 0 included: the counts, then one
/// `refused.<class>` per refusal class.
pub fn keys() -> Vec<String> {
    let mut keys: Vec<String> = [
        "workbook.read",
        "workbook.unreadable",
        "proof.read",
        "proof.parsed",
        "proof.equal",
        "proof.unequal",
        "proof.refused",
    ]
    .iter()
    .map(|k| (*k).to_string())
    .collect();
    keys.extend(Class::ALL.iter().map(|c| format!("refused.{}", c.key())));
    keys
}

/// Parses one text and counts what happened.
pub fn prove(text: &str, counts: &mut Counts) {
    add(counts, "proof.read", 1);
    match parser::parse(text) {
        Ok(formula) => {
            add(counts, "proof.parsed", 1);
            if parser::print_back(&formula) == text {
                add(counts, "proof.equal", 1);
            } else {
                add(counts, "proof.unequal", 1);
            }
        }
        Err(refusal) => {
            add(counts, "proof.refused", 1);
            add(counts, &format!("refused.{}", refusal.class.key()), 1);
        }
    }
}

/// The proof's counts of one workbook. Any refusal of emend's reader makes
/// the whole workbook unreadable; nothing of the refusal is kept.
pub fn book<R: Read + Seek + 'static>(reader: R) -> Result<Counts, ()> {
    let mut package = Package::open(reader).map_err(|_| ())?;
    let workbook = package.workbook().map_err(|_| ())?.clone();
    let mut counts = Counts::new();
    for sheet in workbook
        .sheets
        .iter()
        .filter(|s| s.kind == SheetKind::Worksheet)
    {
        let cells = package.cells(&sheet.part).map_err(|_| ())?;
        for cell in cells {
            let cell = cell.map_err(|_| ())?;
            let Some(formula) = &cell.formula else {
                continue;
            };
            if matches!(formula.kind, FormulaKind::Shared { master: false, .. }) {
                continue;
            }
            if formula.text.is_empty() {
                continue;
            }
            prove(&formula.text, &mut counts);
        }
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_parsed_and_printed_back_equal_and_a_refusal_counted_by_class() {
        let mut counts = Counts::new();
        prove("SUM(A1:B2)*2", &mut counts);
        prove(" IF( Rate ,, \"x\" )", &mut counts);
        prove("1+", &mut counts);
        prove("(1", &mut counts);
        let n = |k: &str| counts.get(k).copied().unwrap_or(0);
        assert_eq!(n("proof.read"), 4);
        assert_eq!(n("proof.parsed"), 2);
        assert_eq!(n("proof.equal"), 2);
        assert_eq!(n("proof.unequal"), 0);
        assert_eq!(n("proof.refused"), 2);
        assert_eq!(n("refused.expected_operand"), 1);
        assert_eq!(n("refused.unclosed"), 1);
    }

    #[test]
    fn the_keys_are_fixed_and_name_every_class() {
        let keys = keys();
        assert_eq!(keys.len(), 7 + Class::ALL.len());
        assert!(keys.iter().all(|k| {
            k.bytes()
                .all(|b| b.is_ascii_lowercase() || b == b'_' || b == b'.')
        }));
    }
}
