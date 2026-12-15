//! The cell sink (`specs/0066` ruling G 10): with the environment variable
//! `CALC_SURVEY_CELLS` naming a file, `--compare` and `--whole` append to it
//! one line per cell they count, so that two runs of the tool (at two
//! commits) can be joined cell by cell. Nothing of it is printed.
//!
//! A line is `<mode>\t<workbook id>\t<set>\t<sheet>\t<row>\t<column>\t<outcome>\t<functions>`:
//! the mode (`compare` or `whole`), the workbook's id, the set the cell was
//! counted in, its sheet as a hash of its name in lower case (no sheet's
//! name is written), its row and column, its outcome as the tool counts it
//! (`agree.*`, `differ`, `refused.*` and the rest), and the listed
//! functions it calls, joined by `,`, or `-`. The file holds cell
//! positions of the corpus: the caller keeps it outside any record.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::collections::hash_map::DefaultHasher;
use std::fs::{File, OpenOptions};
use std::hash::{Hash, Hasher};
use std::io::{BufWriter, Write};

thread_local! {
    static SINK: RefCell<Option<(BufWriter<File>, String)>> = const { RefCell::new(None) };
}

/// Starts the lines of the workbook `id`: opens the sink on the first
/// call when `CALC_SURVEY_CELLS` names a file.
pub fn begin(id: &str) {
    SINK.with(|s| {
        let mut s = s.borrow_mut();
        if s.is_none() {
            let Some(path) = std::env::var_os("CALC_SURVEY_CELLS") else {
                return;
            };
            let Ok(file) = OpenOptions::new().create(true).append(true).open(path) else {
                return;
            };
            *s = Some((BufWriter::new(file), String::new()));
        }
        if let Some((_, current)) = s.as_mut() {
            *current = id.to_string();
        }
    });
}

/// One cell's line, when the sink is open.
pub fn cell<'a>(
    mode: &str,
    set: &str,
    sheet: &str,
    at: (u32, u32),
    outcome: &str,
    functions: impl IntoIterator<Item = &'a str>,
) {
    SINK.with(|s| {
        let mut s = s.borrow_mut();
        let Some((out, id)) = s.as_mut() else {
            return;
        };
        let _ = writeln!(
            out,
            "{}",
            line(mode, id, set, sheet, at, outcome, functions)
        );
    });
}

/// One cell's line, its sheet's name hashed.
fn line<'a>(
    mode: &str,
    id: &str,
    set: &str,
    sheet: &str,
    at: (u32, u32),
    outcome: &str,
    functions: impl IntoIterator<Item = &'a str>,
) -> String {
    let mut hasher = DefaultHasher::new();
    sheet.to_lowercase().hash(&mut hasher);
    let listed: BTreeSet<&str> = functions.into_iter().collect();
    let listed = if listed.is_empty() {
        "-".to_string()
    } else {
        listed.into_iter().collect::<Vec<_>>().join(",")
    };
    format!(
        "{mode}\t{id}\t{set}\t{:016x}\t{}\t{}\t{outcome}\t{listed}",
        hasher.finish(),
        at.0,
        at.1
    )
}

/// Writes what the sink holds.
pub fn flush() {
    SINK.with(|s| {
        if let Some((out, _)) = s.borrow_mut().as_mut() {
            let _ = out.flush();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::line;

    #[test]
    fn a_line_holds_eight_fields_and_no_sheet_name() {
        let a = line(
            "whole",
            "0123456789ab",
            "whole",
            "Costs",
            (2, 3),
            "differ",
            ["SUM", "PMT"],
        );
        let fields: Vec<&str> = a.split('\t').collect();
        assert_eq!(fields.len(), 8);
        assert_eq!(fields[..3], ["whole", "0123456789ab", "whole"]);
        assert_eq!(fields[3].len(), 16);
        assert_eq!(fields[4..], ["2", "3", "differ", "PMT,SUM"]);
        assert!(!a.to_lowercase().contains("costs"));
        // The same sheet in another case is the same hash; no function is -.
        let b = line(
            "compare",
            "0123456789ab",
            "part2",
            "COSTS",
            (1, 1),
            "agree.same_double",
            [],
        );
        assert_eq!(b.split('\t').nth(3), Some(fields[3]));
        assert!(b.ends_with("\t-"));
    }
}
