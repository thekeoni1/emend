//! The ironcalc side of the comparison
//! (specs/0067-ironcalc-comparison.md, "The program (P1)", planning's
//! ruling A).
//!
//! usage: ironcalc-compare <in> <out> roundtrip|values
//!        ironcalc-compare --arguments
//!
//! The argument order is `tools/umya-roundtrip`'s: `scripts/passthrough-run.sh
//! --label ironcalc` passes `<in> <out>` and the mode by `--tool-arg`. Only
//! ironcalc's documented calls are used:
//! `ironcalc::import::load_from_xlsx`, `ironcalc::export::save_to_xlsx`,
//! `Model::evaluate` and, to read cells, `Model::get_worksheets_properties`,
//! `get_all_cells`, `get_cell_formula`, `get_cell_type` and
//! `get_cell_value_by_index`. The import's arguments the workbook does not
//! carry are fixed: locale [`LOCALE`], time zone [`TZ`], language
//! [`LANGUAGE`].
//!
//! - `roundtrip`: import; export. No evaluation call: the import keeps each
//!   formula cell's cached value and the export writes it back.
//! - `values`: import; evaluate once; write the values file (below) to
//!   `<out>`. The file holds corpus content: the caller keeps it in scratch
//!   and never prints it.
//! - `--arguments`: prints whether [`LOCALE`] is among
//!   `get_supported_locales()` and [`TZ`] among `get_all_timezones()`,
//!   `locale\t<yes|no>` and `tz\t<yes|no>`.
//!
//! The values file: first one line per worksheet in ironcalc's order,
//! `sheet\t<index>\t<hash>`, the hash the 64-bit FNV-1a of the sheet's name
//! in lower case, in hexadecimal, as `tools/calc-survey/src/cells.rs` hashes
//! it; then one line per cell whose formula `get_cell_formula` gives,
//! `<sheet>\t<row>\t<column>\t<type>\t<value>`: the sheet's index from 0,
//! the row and column from 1, the type `number`, `text`, `boolean`,
//! `error`, `none` or `other`, and the value (a number by Rust's `{}` for
//! f64, the shortest text that reads back to the same double; a text with
//! `\`, tab, CR and LF escaped as `\\`, `\t`, `\r`, `\n`; a boolean `TRUE`
//! or `FALSE`; an error its text; empty for `none` and `other`). The file
//! is written whole to `<out>.part` and renamed to `<out>` at the end, so a
//! run stopped early leaves no `<out>`.
//!
//! Exit status: 0 when the output is written; 2 on a usage error or an
//! error the library returns, its message on standard error; a panic in
//! the library ends the process with Rust's status 101. Nothing is retried.

use std::fmt::Write as _;
use std::process::ExitCode;

use ironcalc::base::Model;
use ironcalc::base::cell::CellValue;
use ironcalc::base::types::CellType;

/// The import's locale.
const LOCALE: &str = "en";
/// The import's time zone.
const TZ: &str = "UTC";
/// The import's language, which also gives the text of error values.
const LANGUAGE: &str = "en";

const USAGE: &str = "usage: ironcalc-compare <in> <out> roundtrip|values | --arguments";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [flag] = args.as_slice()
        && flag == "--arguments"
    {
        let yes = |b: bool| if b { "yes" } else { "no" };
        let locales = ironcalc::base::get_supported_locales();
        let zones = ironcalc::base::get_all_timezones();
        println!("locale\t{}", yes(locales.iter().any(|l| l == LOCALE)));
        println!("tz\t{}", yes(zones.iter().any(|z| z == TZ)));
        return ExitCode::SUCCESS;
    }
    let [input, output, mode] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let result = match mode.as_str() {
        "roundtrip" => roundtrip(input, output),
        "values" => values(input, output),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn load(input: &str) -> Result<Model<'static>, String> {
    ironcalc::import::load_from_xlsx(input, LOCALE, TZ, LANGUAGE)
        .map_err(|e| format!("import: {e:?}"))
}

fn roundtrip(input: &str, output: &str) -> Result<(), String> {
    let model = load(input)?;
    ironcalc::export::save_to_xlsx(&model, output).map_err(|e| format!("export: {e:?}"))
}

fn values(input: &str, output: &str) -> Result<(), String> {
    let mut model = load(input)?;
    model.evaluate();
    let mut text = String::new();
    for (i, sheet) in model.get_worksheets_properties().iter().enumerate() {
        let _ = writeln!(
            text,
            "sheet\t{i}\t{:016x}",
            fnv1a(sheet.name.to_lowercase().as_bytes())
        );
    }
    for c in model.get_all_cells() {
        let (s, r, col) = (c.index, c.row, c.column);
        match model.get_cell_formula(s, r, col) {
            Ok(Some(_)) => {}
            Ok(None) => continue,
            Err(e) => return Err(format!("formula: {e}")),
        }
        let kind = model
            .get_cell_type(s, r, col)
            .map_err(|e| format!("type: {e}"))?;
        let value = model
            .get_cell_value_by_index(s, r, col)
            .map_err(|e| format!("value: {e}"))?;
        let (kind, value) = line_parts(kind, value);
        let _ = writeln!(text, "{s}\t{r}\t{col}\t{kind}\t{value}");
    }
    let part = format!("{output}.part");
    std::fs::write(&part, text).map_err(|e| format!("write: {e}"))?;
    std::fs::rename(&part, output).map_err(|e| format!("rename: {e}"))
}

/// A cell's type and value as the values file writes them.
fn line_parts(kind: CellType, value: CellValue) -> (&'static str, String) {
    match (kind, value) {
        (_, CellValue::None) => ("none", String::new()),
        (CellType::ErrorValue, CellValue::String(e)) => ("error", escape(&e)),
        (CellType::Number, CellValue::Number(n)) => ("number", format!("{n}")),
        (CellType::Text, CellValue::String(t)) => ("text", escape(&t)),
        (CellType::LogicalValue, CellValue::Boolean(b)) => {
            ("boolean", if b { "TRUE" } else { "FALSE" }.to_string())
        }
        _ => ("other", String::new()),
    }
}

/// `\`, tab, CR and LF escaped.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}

/// The 64-bit FNV-1a hash of `bytes`, as `tools/calc-survey/src/cells.rs`.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}
