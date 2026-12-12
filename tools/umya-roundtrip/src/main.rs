//! The umya-spreadsheet side of the comparison
//! (specs/0059-umya-comparison-and-docs.md, "The measurement (P1)").
//!
//! usage: umya-roundtrip <in> <out> roundtrip|edit
//!
//! Run by `scripts/passthrough-run.sh --label umya`, which passes the mode
//! with `--tool-arg`. Both modes read the workbook with
//! `umya_spreadsheet::reader::xlsx::read`, the library's default (eager)
//! reader, and write it with `umya_spreadsheet::writer::xlsx::write`.
//!
//! - `roundtrip`: read; write.
//! - `edit`: read; on the first sheet of the library's sheet collection
//!   (index 0), with M its highest row (`Worksheet::highest_row`), set the
//!   cells the `edit` op of `scripts/openpyxl-ops.py` sets: EDIT_NUMBER 42.5
//!   in (M+1, A), EDIT_TEXT "emend compare" in (M+1, B), EDIT_BOOLEAN true in
//!   (M+1, C); write.
//!
//! Only the library's public API is called. Exit status: 0 when the output
//! is written; 2 on a usage error or an error the library returns, its
//! message on standard error (the runner keeps that in the run directory);
//! a panic in the library ends the process with Rust's status 101, which the
//! runner counts as a panic. Nothing is retried.

use std::process::ExitCode;

const EDIT_NUMBER: f64 = 42.5;
const EDIT_TEXT: &str = "emend compare";
const EDIT_BOOLEAN: bool = true;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [input, output, mode] = args.as_slice() else {
        eprintln!("usage: umya-roundtrip <in> <out> roundtrip|edit");
        return ExitCode::from(2);
    };
    let edit = match mode.as_str() {
        "roundtrip" => false,
        "edit" => true,
        _ => {
            eprintln!("usage: umya-roundtrip <in> <out> roundtrip|edit");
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
    let mut book = umya_spreadsheet::reader::xlsx::read(input).map_err(|e| format!("read: {e:?}"))?;
    if edit {
        let sheet = book.sheet_mut(0).map_err(|e| format!("sheet 0: {e:?}"))?;
        let row = sheet
            .highest_row()
            .checked_add(1)
            .ok_or_else(|| "no row below the highest".to_string())?;
        sheet.cell_mut((1, row)).set_value_number(EDIT_NUMBER);
        sheet.cell_mut((2, row)).set_value_string(EDIT_TEXT);
        sheet.cell_mut((3, row)).set_value_bool(EDIT_BOOLEAN);
    }
    umya_spreadsheet::writer::xlsx::write(&book, output).map_err(|e| format!("write: {e:?}"))
}
