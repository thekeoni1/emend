//! The office_oxide side of the comparison
//! (specs/0067-ironcalc-comparison.md, Amendment 1 and planning's ruling D).
//!
//! usage: office-oxide-roundtrip <in> <out> roundtrip|edit
//!
//! The argument order is `tools/umya-roundtrip`'s: `scripts/passthrough-run.sh
//! --label office-oxide` passes `<in> <out>` and the mode by `--tool-arg`.
//! Every write is through the library's documented editing calls,
//! `office_oxide::edit::EditableDocument::open`, `set_cell` and `save`.
//!
//! - `roundtrip`: `EditableDocument::open`; `save`. No call between them.
//! - `edit`: read once with the library's own reader,
//!   `office_oxide::xlsx::XlsxDocument::open`, to find the first worksheet
//!   (the first entry of `worksheets` whose kind is `SheetKind::Worksheet`,
//!   as openpyxl's `worksheets[0]` leaves chartsheets out) and M, the largest
//!   `Row::index` of its rows (0 when it has none). The reader's
//!   `worksheets` must name the workbook's `<sheets>` list one to one, in
//!   order (`workbook.sheets`), since `set_cell`'s index counts that list;
//!   if it does not, the tool stops with "sheet mapping". Then
//!   `EditableDocument::open`, the cells the `edit` op of
//!   `scripts/openpyxl-ops.py` sets: EDIT_NUMBER 42.5 in (M+1, A), EDIT_TEXT
//!   "emend compare" in (M+1, B), EDIT_BOOLEAN true in (M+1, C); `save`.
//!   The reading call writes nothing (ruling D 1).
//!
//! Exit status: 0 when the output is written; 2 on a usage error or an
//! error the library returns, `error: <call>: <error>` on standard error
//! (the runner keeps that in the run directory); a panic in the library
//! ends the process with Rust's status 101, which the runner counts as a
//! panic. Nothing is retried.

use std::process::ExitCode;

use office_oxide::edit::EditableDocument;
use office_oxide::ir::SheetKind;
use office_oxide::xlsx::XlsxDocument;
use office_oxide::xlsx::edit::CellValue;

const EDIT_NUMBER: f64 = 42.5;
const EDIT_TEXT: &str = "emend compare";
const EDIT_BOOLEAN: bool = true;

const USAGE: &str = "usage: office-oxide-roundtrip <in> <out> roundtrip|edit";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [input, output, mode] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let edit = match mode.as_str() {
        "roundtrip" => false,
        "edit" => true,
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(input, output, edit) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(input: &str, output: &str, edit: bool) -> Result<(), String> {
    let target = if edit {
        Some(edit_target(input)?)
    } else {
        None
    };
    let mut doc = EditableDocument::open(input).map_err(|e| format!("open: {e:?}"))?;
    if let Some((sheet, row)) = target {
        let cells = [
            ("A", CellValue::Number(EDIT_NUMBER)),
            ("B", CellValue::String(EDIT_TEXT.to_string())),
            ("C", CellValue::Boolean(EDIT_BOOLEAN)),
        ];
        for (column, value) in cells {
            doc.set_cell(sheet, &format!("{column}{row}"), value)
                .map_err(|e| format!("set_cell: {e:?}"))?;
        }
    }
    doc.save(output).map_err(|e| format!("save: {e:?}"))
}

/// The first worksheet's index in the `<sheets>` list and the row below its
/// last row, read with the library's reader.
fn edit_target(input: &str) -> Result<(usize, u64), String> {
    let book = XlsxDocument::open(input).map_err(|e| format!("read: {e:?}"))?;
    let listed: Vec<&str> = book
        .workbook
        .sheets
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    let read: Vec<&str> = book.worksheets.iter().map(|w| w.name.as_str()).collect();
    if listed != read {
        return Err(format!(
            "sheet mapping: the workbook lists {} sheets, the reader gives {}, or their order differs",
            listed.len(),
            read.len()
        ));
    }
    let (index, sheet) = book
        .worksheets
        .iter()
        .enumerate()
        .find(|(_, w)| w.kind == SheetKind::Worksheet)
        .ok_or_else(|| "read: no worksheet".to_string())?;
    let last = sheet
        .rows
        .iter()
        .map(|r| u64::from(r.index))
        .max()
        .unwrap_or(0);
    Ok((index, last + 1))
}
