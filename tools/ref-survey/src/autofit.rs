//! The corpus comparison of `specs/0057-autofit.md`, "P3: the brief's
//! points" 2 to 4: four modes of `ref-survey`, which links emend with the
//! feature `autofit` for them.
//!
//! - `--autofit-compare <corpus>` (point 2): for each `<col>` of every
//!   worksheet that carries `bestFit` and a `width`, each of its columns is
//!   fitted with `Package::fitted_column_width` and the stored width is
//!   compared with the fitted one, in digit widths (the unit of a column
//!   width). The columns are counted by the size of the difference, and the
//!   column's own cells by the fit's buckets: the worksheet is written with
//!   that column's cells alone (every other `<c>` taken out, nothing else
//!   changed), opened again, and fitted with `Package::autofit_columns`,
//!   whose report then counts that column's cells; the width that fit gives
//!   is compared with the first. For each compared column a line
//!   `<id> column <n> <kind> <substituted|named> <characters|none>
//!   <difference>` says what set the fitted width (ruling H 3); `<n>` is the
//!   column's ordinal among the workbook's compared columns, counted from 1
//!   in the order they are compared, and not its column number. Each of the
//!   column's cells is fitted alone, and the widest one's kind (`string`,
//!   `number_rendered`, `number_estimated`, `boolean`, `other`), whether its
//!   font was substituted, and the characters measured (a string's longest
//!   line, a boolean's or another kind's text; `none` for a number, whose
//!   rendered text is the crate's), with the column's signed difference.
//! - `--autofit-fit <corpus>` (point 3): `Package::autofit_columns` on every
//!   worksheet of every workbook, each on a package opened afresh, nothing
//!   written. A refusal is counted by the call that refused, found by
//!   replaying the reads the fit makes, in its order, on a package opened
//!   afresh: `sheet_settings`, `workbook`, `styles` (with `default_font`),
//!   `shared_strings`, then the cells one by one, each cell's style index
//!   read with `cell_style` (counted as the styles). The first read that
//!   refuses names the call when its error is the fit's error, compared by
//!   their `Debug` forms, which are never printed; otherwise the refusal is
//!   `unattributed`.
//! - `--autofit-write <corpus> <out>` (point 4): for each member of part 2's
//!   sample (`crate::lo::sample`, the first worksheet the round trip writes
//!   on the row axis), `Package::autofit_columns` on that sheet, written to
//!   `<out>/<id>.xlsx`; `<out>/parts.tsv` holds each written id, the input's
//!   file name and the sheet's part, for the open check and the harness.
//! - `--cols-alone <input> <output> <part>`: whether the part differs
//!   between the two packages in its `<cols>` element alone. Each side's
//!   part is read, the root's one `<cols>` child (from its `<` to the end
//!   of its end tag, or of its empty tag) is cut out, and what is left is
//!   compared byte for byte. Prints `cols_alone yes|no` and `cols_equal
//!   yes|no` (the two `<cols>` elements' bytes, an absent one as empty);
//!   exits 0 when the rest is equal, 1 when not, 2 when a side cannot be
//!   read or holds two `<cols>`.
//!
//! The first three print ids, keys and counts, a summary, and for the
//! comparison the signed mean of the differences (fitted less stored), over
//! every column compared, over the `small` workbooks' and over the columns
//! within 5 digit widths:
//! never a sheet name, a cell's content, a format code, a font name or a
//! refusal's message. `total` lines sum every workbook; `small` lines sum
//! the workbooks counting at most 1,000,000 cells in the report's five
//! buckets (merged, wrapped, rotated, unread and measured, summed). In
//! `--autofit-fit` and `--autofit-write` those are the cells of the
//! workbook's fit, so the two scale workbooks of the corpus are left out.
//! In `--autofit-compare` they are the cells of the workbook's compared
//! columns alone, each column fitted by itself, and not the workbook's.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use emend::autofit::AutofitReport;
use emend::package::{Package, SheetKind};
use emend::{Cell, CellKind, Error};
use quick_xml::events::Event;
use quick_xml::{Reader, Writer};
use zip::ZipArchive;

use crate::{Counts, add, attr, corpus_id, read_entry};

/// A workbook whose fit counts more cells than this is left out of the
/// `small` lines.
const LARGE: u64 = 1_000_000;

/// The calls a refusal is counted under.
const CALLS: &[&str] = &[
    "sheet_settings",
    "workbook",
    "styles",
    "shared_strings",
    "cells",
    "unattributed",
];

/// The report's eight counts, by name.
fn report_counts(report: &AutofitReport) -> [(&'static str, u64); 8] {
    [
        ("columns_set", report.columns_set),
        ("cells_measured", report.cells_measured),
        ("merged", report.merged),
        ("wrapped", report.wrapped),
        ("rotated", report.rotated),
        ("estimated", report.estimated),
        ("substituted", report.substituted),
        ("unread", report.unread),
    ]
}

/// The report's five buckets summed, each cell with a value counted once
/// (`estimated` and `substituted` count measured cells).
fn cells_of(report: &AutofitReport) -> u64 {
    report.cells_measured + report.merged + report.wrapped + report.rotated + report.unread
}

fn open(bytes: &[u8]) -> Option<Package<Cursor<Vec<u8>>>> {
    Package::open(Cursor::new(bytes.to_vec())).ok()
}

/// The corpus's workbooks by id, each its file name and bytes.
fn corpus(dir: &str) -> Result<BTreeMap<String, (String, PathBuf)>, ExitCode> {
    let Ok(entries) = fs::read_dir(dir) else {
        let _ = writeln!(io::stderr(), "error: the corpus directory cannot be read");
        return Err(ExitCode::from(2));
    };
    let mut books = BTreeMap::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if let Some(id) = corpus_id(name) {
            books.insert(id, (name.to_string(), entry.path()));
        }
    }
    Ok(books)
}

fn read_book(path: &Path) -> Result<Vec<u8>, ExitCode> {
    fs::read(path).map_err(|_| {
        let _ = writeln!(io::stderr(), "error: a corpus file cannot be read");
        ExitCode::from(2)
    })
}

/// The worksheets' parts, in the workbook's order.
fn worksheets(package: &mut Package<Cursor<Vec<u8>>>) -> Option<(Vec<Vec<u8>>, u64)> {
    let workbook = package.workbook().ok()?;
    let mut parts = Vec::new();
    let mut other = 0;
    for sheet in &workbook.sheets {
        if sheet.kind == SheetKind::Worksheet {
            parts.push(sheet.part.clone());
        } else {
            other += 1;
        }
    }
    Some((parts, other))
}

/// The call that refused, as `--autofit-fit` attributes it.
fn attribute(input: &[u8], part: &[u8], refused: &Error) -> &'static str {
    let want = format!("{refused:?}");
    let named = |call: &'static str, error: Error| {
        if format!("{error:?}") == want {
            call
        } else {
            "unattributed"
        }
    };
    let Some(mut package) = open(input) else {
        return "unattributed";
    };
    if let Err(error) = package.sheet_settings(part) {
        return named("sheet_settings", error);
    }
    let has_styles = match package.workbook() {
        Ok(workbook) => workbook.styles.is_some(),
        Err(error) => return named("workbook", error),
    };
    if has_styles {
        if let Err(error) = package.styles() {
            return named("styles", error);
        }
        if let Err(error) = package.default_font() {
            return named("styles", error);
        }
    }
    if let Err(error) = package.shared_strings() {
        return named("shared_strings", error);
    }
    // The cells in order, each one's style index, up to the first cell the
    // reader refuses; the fit reads a cell's style as it reaches the cell,
    // so a style refused before that cell refused first.
    let mut styles_seen = Vec::new();
    let mut cell_error = None;
    {
        let cells = match package.cells(part) {
            Ok(cells) => cells,
            Err(error) => return named("cells", error),
        };
        for cell in cells {
            match cell {
                Ok(cell) => styles_seen.push(cell.style),
                Err(error) => {
                    cell_error = Some(error);
                    break;
                }
            }
        }
    }
    if has_styles {
        for index in styles_seen.into_iter().flatten() {
            if let Err(error) = package.cell_style(index) {
                return named("styles", error);
            }
        }
    }
    match cell_error {
        Some(error) => named("cells", error),
        None => "unattributed",
    }
}

/// Writes the id's counts and adds them to the totals.
fn emit(
    out: &mut impl Write,
    id: &str,
    counts: &Counts,
    totals: &mut Counts,
    small: &mut Counts,
    large: bool,
) {
    for (key, n) in counts {
        if *n != 0 {
            let _ = writeln!(out, "{id}\t{key}\t{n}");
        }
        add(totals, key, *n);
        if !large {
            add(small, key, *n);
        }
    }
}

fn print_totals(out: &mut impl Write, keys: &[String], totals: &Counts, small: &Counts) {
    for (label, counts) in [("total", totals), ("small", small)] {
        for key in keys {
            let _ = writeln!(
                out,
                "{label}\t{key}\t{}",
                counts.get(key).copied().unwrap_or(0)
            );
        }
    }
}

// ------------------------------------------------------------- the fit

pub fn fit_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [dir] = args else {
        let _ = writeln!(io::stderr(), "usage: ref-survey --autofit-fit <corpus>");
        return ExitCode::from(2);
    };
    let Some(dir) = dir.to_str() else {
        return ExitCode::from(2);
    };
    let books = match corpus(dir) {
        Ok(books) => books,
        Err(code) => return code,
    };
    let mut keys: Vec<String> = [
        "fit.workbooks_read",
        "fit.workbooks_unreadable",
        "fit.sheets_other_kind",
        "fit.sheets",
        "fit.sheets_fitted",
        "fit.sheets_refused",
    ]
    .iter()
    .map(|k| (*k).to_string())
    .collect();
    keys.extend(CALLS.iter().map(|c| format!("fit.refused.{c}")));
    keys.extend(
        report_counts(&AutofitReport::default())
            .iter()
            .map(|(k, _)| format!("fit.report.{k}")),
    );
    let (mut totals, mut small) = (Counts::new(), Counts::new());
    let mut large_books = 0u64;
    let mut out = io::stdout().lock();
    for (id, (_, path)) in &books {
        let input = match read_book(path) {
            Ok(input) => input,
            Err(code) => return code,
        };
        let mut counts = Counts::new();
        let mut cells = 0u64;
        let listed = open(&input).and_then(|mut p| worksheets(&mut p));
        match listed {
            None => add(&mut counts, "fit.workbooks_unreadable", 1),
            Some((parts, other)) => {
                add(&mut counts, "fit.workbooks_read", 1);
                add(&mut counts, "fit.sheets_other_kind", other);
                for part in parts {
                    add(&mut counts, "fit.sheets", 1);
                    let Some(mut package) = open(&input) else {
                        add(&mut counts, "fit.sheets_refused", 1);
                        add(&mut counts, "fit.refused.unattributed", 1);
                        continue;
                    };
                    match package.autofit_columns(&part) {
                        Ok(report) => {
                            add(&mut counts, "fit.sheets_fitted", 1);
                            for (key, n) in report_counts(&report) {
                                add(&mut counts, &format!("fit.report.{key}"), n);
                            }
                            cells += cells_of(&report);
                        }
                        Err(error) => {
                            add(&mut counts, "fit.sheets_refused", 1);
                            let call = attribute(&input, &part, &error);
                            add(&mut counts, &format!("fit.refused.{call}"), 1);
                        }
                    }
                }
            }
        }
        let large = cells > LARGE;
        if large {
            large_books += 1;
        }
        emit(&mut out, id, &counts, &mut totals, &mut small, large);
    }
    print_totals(&mut out, &keys, &totals, &small);
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tlarge_workbooks\t{large_books}");
    ExitCode::SUCCESS
}

// ------------------------------------------------------ the comparison

/// The difference's buckets, by its size in digit widths.
const BUCKETS: &[(&str, f64)] = &[
    ("within_half", 0.5),
    ("within_1", 1.0),
    ("within_2", 2.0),
    ("within_5", 5.0),
];

/// The `<col>` elements of a worksheet part that carry `bestFit` and a
/// `width`: each its first and last column and its width.
fn best_fit_cols(data: &[u8]) -> Result<Vec<(u32, u32, f64)>, ()> {
    let mut reader = Reader::from_reader(data);
    let mut buf = Vec::new();
    let mut found = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e) | Event::Empty(e))
                if e.local_name().as_ref().as_bytes() == b"col" =>
            {
                let set = attr(&e, b"bestFit").is_some_and(|v| v == "1" || v == "true");
                let width = attr(&e, b"width").and_then(|v| v.parse::<f64>().ok());
                let first = attr(&e, b"min").and_then(|v| v.parse::<u32>().ok());
                let last = attr(&e, b"max").and_then(|v| v.parse::<u32>().ok());
                if set && let (Some(width), Some(first), Some(last)) = (width, first, last) {
                    found.push((first, last, width));
                }
            }
            Ok(Event::Start(e)) if e.local_name().as_ref().as_bytes() == b"sheetData" => break,
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return Err(()),
        }
        buf.clear();
    }
    Ok(found)
}

/// The column of a cell reference's letters.
fn column_of(reference: &str) -> Option<u32> {
    let mut column = 0u32;
    let mut letters = 0;
    for b in reference.bytes() {
        if b.is_ascii_uppercase() {
            column = column.checked_mul(26)? + u32::from(b - b'A' + 1);
            letters += 1;
        } else {
            break;
        }
    }
    (letters > 0).then_some(column)
}

/// The worksheet with every `<c>` outside the column `column` taken out;
/// `None` when a cell has no `r` or the part does not parse.
fn one_column(data: &[u8], column: u32) -> Option<Vec<u8>> {
    keep_cells(data, |r| column_of(r) == Some(column))
}

/// The worksheet with every `<c>` but the one at `reference` taken out.
fn one_cell(data: &[u8], reference: &str) -> Option<Vec<u8>> {
    keep_cells(data, |r| r == reference)
}

/// The worksheet with every `<c>` whose `r` `keep` refuses taken out;
/// `None` when a cell has no `r` or the part does not parse.
fn keep_cells(data: &[u8], keep: impl Fn(&str) -> bool) -> Option<Vec<u8>> {
    let mut reader = Reader::from_reader(data);
    let mut writer = Writer::new(Vec::new());
    let mut buf = Vec::new();
    let mut skipping = 0usize;
    loop {
        let event = reader.read_event_into(&mut buf).ok()?;
        if skipping > 0 {
            match &event {
                Event::Start(e) if e.local_name().as_ref().as_bytes() == b"c" => skipping += 1,
                Event::End(e) if e.local_name().as_ref().as_bytes() == b"c" => skipping -= 1,
                Event::Eof => return None,
                _ => {}
            }
            buf.clear();
            continue;
        }
        match &event {
            Event::Start(e) | Event::Empty(e) if e.local_name().as_ref().as_bytes() == b"c" => {
                if !keep(&attr(e, b"r")?) {
                    if matches!(event, Event::Start(_)) {
                        skipping = 1;
                    }
                    buf.clear();
                    continue;
                }
            }
            Event::Eof => break,
            _ => {}
        }
        writer.write_event(event).ok()?;
        buf.clear();
    }
    Some(writer.into_inner())
}

/// The fit of the column's cells alone: the report and the width.
fn alone(input: &[u8], part: &[u8], column: u32) -> Option<(AutofitReport, Option<f64>)> {
    let name = std::str::from_utf8(part).ok()?;
    let mut zip = ZipArchive::new(Cursor::new(input)).ok()?;
    let data = read_entry(&mut zip, name).ok()?;
    refit(input, part, column, one_column(&data, column)?)
}

/// The fit of the column in the package with the part's bytes replaced.
fn refit(
    input: &[u8],
    part: &[u8],
    column: u32,
    filtered: Vec<u8>,
) -> Option<(AutofitReport, Option<f64>)> {
    let mut package = open(input)?;
    package.replace_part(
        part,
        Box::new(move |out: &mut dyn Write| out.write_all(&filtered)),
    );
    let mut written = Vec::new();
    package.write_to(&mut written).ok()?;
    let mut fitted = open(&written)?;
    let width = fitted.fitted_column_width(part, column).ok()?;
    let report = fitted.autofit_columns(part).ok()?;
    Some((report, width))
}

/// The A1 text of a cell reference.
fn a1(row: u32, mut column: u32) -> String {
    let mut letters = Vec::new();
    while column > 0 {
        let digit = u8::try_from((column - 1) % 26).unwrap_or(0);
        letters.push(b'A' + digit);
        column = (column - 1) / 26;
    }
    letters.reverse();
    format!("{}{row}", String::from_utf8_lossy(&letters))
}

/// The cell that set a column's fitted width: its kind, whether its font
/// was substituted, and the characters measured when the tool can count
/// them (a string's longest line, a boolean's or another kind's text; a
/// number's rendered text is the crate's and is not counted).
struct Widest {
    kind: &'static str,
    substituted: bool,
    chars: Option<usize>,
}

fn longest_line(text: &str) -> usize {
    text.split(['\n', '\r'])
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0)
}

/// Each cell of the column fitted alone, the sheet holding that cell and
/// nothing else of its cells; the widest one, the first among equals.
fn widest(input: &[u8], part: &[u8], column: u32) -> Option<Widest> {
    let name = std::str::from_utf8(part).ok()?;
    let mut zip = ZipArchive::new(Cursor::new(input)).ok()?;
    let data = read_entry(&mut zip, name).ok()?;
    let mut package = open(input)?;
    let strings = package.shared_strings().ok()?;
    let cells: Vec<Cell> = package
        .cells(part)
        .ok()?
        .filter_map(Result::ok)
        .filter(|cell| cell.reference.col == column)
        .collect();
    let mut best: Option<(f64, Widest)> = None;
    for cell in cells {
        let reference = a1(cell.reference.row, cell.reference.col);
        let Some((report, Some(width))) = refit(input, part, column, one_cell(&data, &reference)?)
        else {
            continue;
        };
        if best.as_ref().is_some_and(|(w, _)| *w >= width) {
            continue;
        }
        let value = cell.value.as_deref().unwrap_or("");
        let (kind, chars) = if report.estimated > 0 {
            ("number_estimated", None)
        } else {
            match cell.kind {
                CellKind::Number => ("number_rendered", None),
                CellKind::SharedString => (
                    "string",
                    value
                        .parse::<u32>()
                        .ok()
                        .and_then(|i| strings.get(i))
                        .map(longest_line),
                ),
                CellKind::InlineString | CellKind::FormulaString => {
                    ("string", Some(longest_line(value)))
                }
                CellKind::Boolean => ("boolean", Some(if value == "1" { 4 } else { 5 })),
                CellKind::Error | CellKind::Date => ("other", Some(longest_line(value))),
            }
        };
        best = Some((
            width,
            Widest {
                kind,
                substituted: report.substituted > 0,
                chars,
            },
        ));
    }
    best.map(|(_, w)| w)
}

pub fn compare_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [dir] = args else {
        let _ = writeln!(io::stderr(), "usage: ref-survey --autofit-compare <corpus>");
        return ExitCode::from(2);
    };
    let Some(dir) = dir.to_str() else {
        return ExitCode::from(2);
    };
    let books = match corpus(dir) {
        Ok(books) => books,
        Err(code) => return code,
    };
    let mut keys: Vec<String> = [
        "compare.workbooks_unreadable",
        "compare.elements",
        "compare.columns",
        "compare.no_measured_cell",
        "compare.refused",
        "compare.compared",
        "compare.beyond_5",
        "compare.wider",
        "compare.narrower",
        "compare.equal",
        "compare.alone_unusable",
        "compare.alone_width_agrees",
        "compare.alone_width_differs",
        "compare.widest.string",
        "compare.widest.number_rendered",
        "compare.widest.number_estimated",
        "compare.widest.boolean",
        "compare.widest.other",
        "compare.widest.substituted",
        "compare.widest.unfound",
    ]
    .iter()
    .map(|k| (*k).to_string())
    .collect();
    keys.extend(BUCKETS.iter().map(|(b, _)| format!("compare.{b}")));
    keys.extend(
        report_counts(&AutofitReport::default())
            .iter()
            .map(|(k, _)| format!("compare.cells.{k}")),
    );
    keys.sort();
    let (mut totals, mut small) = (Counts::new(), Counts::new());
    let (mut sum, mut sum_small) = (0.0f64, 0.0f64);
    // The same without the columns beyond 5 digit widths.
    let (mut sum_near, mut near) = (0.0f64, 0u64);
    let mut out = io::stdout().lock();
    for (id, (_, path)) in &books {
        let input = match read_book(path) {
            Ok(input) => input,
            Err(code) => return code,
        };
        let mut counts = Counts::new();
        let mut id_sum = 0.0f64;
        let mut ordinal = 0u32;
        let mut cells = 0u64;
        let listed = open(&input).and_then(|mut p| worksheets(&mut p));
        let Some((parts, _)) = listed else {
            add(&mut counts, "compare.workbooks_unreadable", 1);
            emit(&mut out, id, &counts, &mut totals, &mut small, false);
            continue;
        };
        let Ok(mut zip) = ZipArchive::new(Cursor::new(&input[..])) else {
            add(&mut counts, "compare.workbooks_unreadable", 1);
            emit(&mut out, id, &counts, &mut totals, &mut small, false);
            continue;
        };
        for part in parts {
            let Some(data) = std::str::from_utf8(&part)
                .ok()
                .and_then(|name| read_entry(&mut zip, name).ok())
            else {
                add(&mut counts, "compare.refused", 1);
                continue;
            };
            let Ok(cols) = best_fit_cols(&data) else {
                add(&mut counts, "compare.refused", 1);
                continue;
            };
            for (first, last, stored) in cols {
                add(&mut counts, "compare.elements", 1);
                for column in first..=last {
                    add(&mut counts, "compare.columns", 1);
                    let Some(mut package) = open(&input) else {
                        add(&mut counts, "compare.refused", 1);
                        continue;
                    };
                    let fitted = match package.fitted_column_width(&part, column) {
                        Ok(Some(width)) => width,
                        Ok(None) => {
                            add(&mut counts, "compare.no_measured_cell", 1);
                            continue;
                        }
                        Err(_) => {
                            add(&mut counts, "compare.refused", 1);
                            continue;
                        }
                    };
                    add(&mut counts, "compare.compared", 1);
                    let difference = fitted - stored;
                    id_sum += difference;
                    let size = difference.abs();
                    let bucket = BUCKETS
                        .iter()
                        .find(|(_, limit)| size <= *limit)
                        .map_or("beyond_5", |(b, _)| b);
                    add(&mut counts, &format!("compare.{bucket}"), 1);
                    if bucket != "beyond_5" {
                        sum_near += difference;
                        near += 1;
                    }
                    let side = if difference > 0.0 {
                        "wider"
                    } else if difference < 0.0 {
                        "narrower"
                    } else {
                        "equal"
                    };
                    add(&mut counts, &format!("compare.{side}"), 1);
                    ordinal += 1;
                    match widest(&input, &part, column) {
                        Some(w) => {
                            add(&mut counts, &format!("compare.widest.{}", w.kind), 1);
                            if w.substituted {
                                add(&mut counts, "compare.widest.substituted", 1);
                            }
                            let _ = writeln!(
                                out,
                                "{id}\tcolumn\t{ordinal}\t{}\t{}\t{}\t{difference:.3}",
                                w.kind,
                                if w.substituted {
                                    "substituted"
                                } else {
                                    "named"
                                },
                                w.chars.map_or("none".to_string(), |n| n.to_string()),
                            );
                        }
                        None => add(&mut counts, "compare.widest.unfound", 1),
                    }
                    match alone(&input, &part, column) {
                        Some((report, width)) => {
                            let agrees = width == Some(fitted);
                            add(
                                &mut counts,
                                if agrees {
                                    "compare.alone_width_agrees"
                                } else {
                                    "compare.alone_width_differs"
                                },
                                1,
                            );
                            for (key, n) in report_counts(&report) {
                                add(&mut counts, &format!("compare.cells.{key}"), n);
                            }
                            cells += cells_of(&report);
                        }
                        None => add(&mut counts, "compare.alone_unusable", 1),
                    }
                }
            }
        }
        let large = cells > LARGE;
        sum += id_sum;
        if !large {
            sum_small += id_sum;
        }
        emit(&mut out, id, &counts, &mut totals, &mut small, large);
    }
    print_totals(&mut out, &keys, &totals, &small);
    let mean_of = |s: f64, n: u64| {
        if n == 0 {
            "none".to_string()
        } else {
            #[allow(clippy::cast_precision_loss)]
            let m = s / n as f64;
            format!("{m:.3}")
        }
    };
    let compared = |counts: &Counts| counts.get("compare.compared").copied().unwrap_or(0);
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(
        out,
        "summary\tsigned_mean\t{}",
        mean_of(sum, compared(&totals))
    );
    let _ = writeln!(
        out,
        "summary\tsigned_mean_small\t{}",
        mean_of(sum_small, compared(&small))
    );
    let _ = writeln!(
        out,
        "summary\tsigned_mean_within_5\t{}",
        mean_of(sum_near, near)
    );
    ExitCode::SUCCESS
}

// ----------------------------------------------------------- the outputs

pub fn write_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [dir, out_dir] = args else {
        let _ = writeln!(
            io::stderr(),
            "usage: ref-survey --autofit-write <corpus> <out>"
        );
        return ExitCode::from(2);
    };
    let Some(dir) = dir.to_str() else {
        return ExitCode::from(2);
    };
    let out_dir = Path::new(out_dir);
    if fs::create_dir_all(out_dir).is_err() {
        let _ = writeln!(io::stderr(), "error: the output directory cannot be made");
        return ExitCode::from(2);
    }
    let books = match corpus(dir) {
        Ok(books) => books,
        Err(code) => return code,
    };
    let mut plan = String::new();
    let mut totals = Counts::new();
    let mut out = io::stdout().lock();
    let (mut members, mut none, mut written) = (0u64, 0u64, 0u64);
    for (id, (name, path)) in &books {
        let input = match read_book(path) {
            Ok(input) => input,
            Err(code) => return code,
        };
        let Some((_, part)) = crate::lo::sample(&input, false) else {
            none += 1;
            let _ = writeln!(out, "{id}\tsample\tnone");
            continue;
        };
        members += 1;
        let mut counts = Counts::new();
        let Some(mut package) = open(&input) else {
            add(&mut counts, "write.refused.unattributed", 1);
            emit(
                &mut out,
                id,
                &counts,
                &mut totals,
                &mut Counts::new(),
                false,
            );
            continue;
        };
        match package.autofit_columns(&part) {
            Ok(report) => {
                for (key, n) in report_counts(&report) {
                    add(&mut counts, &format!("write.report.{key}"), n);
                }
                let mut bytes = Vec::new();
                if package.write_to(&mut bytes).is_err() {
                    add(&mut counts, "write.write_refused", 1);
                } else {
                    if fs::write(out_dir.join(format!("{id}.xlsx")), bytes).is_err() {
                        let _ = writeln!(io::stderr(), "error: an output cannot be written");
                        return ExitCode::from(2);
                    }
                    written += 1;
                    add(&mut counts, "write.written", 1);
                    plan.push_str(&format!(
                        "{id}\t{name}\t{}\n",
                        String::from_utf8_lossy(&part)
                    ));
                }
            }
            Err(error) => {
                let call = attribute(&input, &part, &error);
                add(&mut counts, &format!("write.refused.{call}"), 1);
            }
        }
        emit(
            &mut out,
            id,
            &counts,
            &mut totals,
            &mut Counts::new(),
            false,
        );
    }
    if fs::write(out_dir.join("parts.tsv"), plan).is_err() {
        let _ = writeln!(io::stderr(), "error: the plan cannot be written");
        return ExitCode::from(2);
    }
    for (key, n) in &totals {
        let _ = writeln!(out, "total\t{key}\t{n}");
    }
    let _ = writeln!(out, "summary\tcorpus_workbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tsample_members\t{members}");
    let _ = writeln!(out, "summary\tno_sample\t{none}");
    let _ = writeln!(out, "summary\twritten\t{written}");
    ExitCode::SUCCESS
}

// ------------------------------------------------------- <cols> alone

/// The part with the root's one `<cols>` child cut out, and that element's
/// bytes; `None` when it does not parse or has two.
fn cut_cols(data: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let mut reader = Reader::from_reader(data);
    let mut buf = Vec::new();
    let mut depth = 0usize;
    let mut found: Option<(u64, u64)> = None;
    loop {
        let before = reader.buffer_position();
        let event = reader.read_event_into(&mut buf).ok()?;
        match event {
            Event::Start(e) => {
                if depth == 1 && e.local_name().as_ref().as_bytes() == b"cols" {
                    if found.is_some() {
                        return None;
                    }
                    let mut inner = 1usize;
                    loop {
                        buf.clear();
                        match reader.read_event_into(&mut buf).ok()? {
                            Event::Start(_) => inner += 1,
                            Event::End(_) => {
                                inner -= 1;
                                if inner == 0 {
                                    break;
                                }
                            }
                            Event::Eof => return None,
                            _ => {}
                        }
                    }
                    let after = reader.buffer_position();
                    found = Some((before, after));
                } else {
                    depth += 1;
                }
            }
            Event::Empty(e) => {
                if depth == 1 && e.local_name().as_ref().as_bytes() == b"cols" {
                    if found.is_some() {
                        return None;
                    }
                    let after = reader.buffer_position();
                    found = Some((before, after));
                }
            }
            Event::End(_) => depth = depth.checked_sub(1)?,
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Some(match found {
        Some((start, end)) => {
            let start = usize::try_from(start).ok()?;
            let end = usize::try_from(end).ok()?;
            let mut rest = data[..start].to_vec();
            rest.extend_from_slice(&data[end..]);
            (rest, data[start..end].to_vec())
        }
        None => (data.to_vec(), Vec::new()),
    })
}

fn part_of(path: &std::ffi::OsString, part: &str) -> Option<Vec<u8>> {
    let bytes = fs::read(path).ok()?;
    let mut zip = ZipArchive::new(Cursor::new(bytes)).ok()?;
    read_entry(&mut zip, part).ok()
}

pub fn cols_alone_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [input, output, part] = args else {
        let _ = writeln!(
            io::stderr(),
            "usage: ref-survey --cols-alone <input> <output> <part>"
        );
        return ExitCode::from(2);
    };
    let Some(part) = part.to_str() else {
        return ExitCode::from(2);
    };
    let sides = part_of(input, part)
        .and_then(|a| cut_cols(&a))
        .zip(part_of(output, part).and_then(|b| cut_cols(&b)));
    let Some(((rest_in, cols_in), (rest_out, cols_out))) = sides else {
        let _ = writeln!(io::stderr(), "error: a side's part cannot be read");
        return ExitCode::from(2);
    };
    let yes = |b: bool| if b { "yes" } else { "no" };
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "cols_alone\t{}", yes(rest_in == rest_out));
    let _ = writeln!(out, "cols_equal\t{}", yes(cols_in == cols_out));
    if rest_in == rest_out {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_cols_takes_the_roots_one_cols_child_alone() {
        let with = b"<w><sheetPr/><cols><col min=\"1\" max=\"1\"/></cols><sheetData/></w>";
        let (rest, cols) = cut_cols(with).expect("cut");
        assert_eq!(rest, b"<w><sheetPr/><sheetData/></w>");
        assert_eq!(cols, b"<cols><col min=\"1\" max=\"1\"/></cols>");
        let empty = b"<w><cols/><sheetData/></w>";
        assert_eq!(cut_cols(empty).expect("cut").0, b"<w><sheetData/></w>");
        let none = b"<w><sheetData><row><cols/></row></sheetData></w>";
        let (rest, cols) = cut_cols(none).expect("cut");
        assert_eq!(rest, none);
        assert!(cols.is_empty());
        assert!(cut_cols(b"<w><cols/><cols/></w>").is_none());
        assert!(cut_cols(b"<w><cols></w>").is_none());
    }

    #[test]
    fn one_column_keeps_that_columns_cells_and_everything_else() {
        let sheet = b"<w><sheetData><row r=\"1\"><c r=\"A1\"><v>1</v></c><c r=\"B1\" s=\"1\"/>\
                      <c r=\"AA1\"><v>2</v></c></row></sheetData><mergeCells/></w>";
        let kept = one_column(sheet, 2).expect("kept");
        assert_eq!(
            kept,
            b"<w><sheetData><row r=\"1\"><c r=\"B1\" s=\"1\"/></row></sheetData><mergeCells/></w>"
        );
        let kept = one_column(sheet, 27).expect("kept");
        assert_eq!(
            kept,
            b"<w><sheetData><row r=\"1\"><c r=\"AA1\"><v>2</v></c></row></sheetData><mergeCells/></w>"
        );
        assert!(
            one_column(
                b"<w><sheetData><row><c><v>1</v></c></row></sheetData></w>",
                1
            )
            .is_none()
        );
    }

    #[test]
    fn best_fit_cols_reads_the_flagged_cols_with_a_width() {
        let sheet = b"<w><cols><col min=\"1\" max=\"2\" width=\"9.5\" bestFit=\"1\"/>\
                      <col min=\"3\" max=\"3\" width=\"4\"/><col min=\"4\" max=\"4\" bestFit=\"true\"/>\
                      <col min=\"5\" max=\"5\" width=\"7\" bestFit=\"0\"/></cols><sheetData/></w>";
        assert_eq!(best_fit_cols(sheet).expect("read"), vec![(1, 2, 9.5)]);
    }

    #[test]
    fn a1_writes_the_reference_and_one_cell_keeps_that_cell_alone() {
        assert_eq!(a1(1, 1), "A1");
        assert_eq!(a1(9, 26), "Z9");
        assert_eq!(a1(1, 27), "AA1");
        assert_eq!(a1(5, 16384), "XFD5");
        let sheet = b"<w><sheetData><row r=\"1\"><c r=\"A1\"><v>1</v></c><c r=\"A10\"><v>2</v></c>\
                      </row></sheetData></w>";
        assert_eq!(
            one_cell(sheet, "A1").expect("kept"),
            b"<w><sheetData><row r=\"1\"><c r=\"A1\"><v>1</v></c></row></sheetData></w>"
        );
        assert_eq!(longest_line("ab\ncdef\r\nx"), 4);
    }

    #[test]
    fn column_of_reads_the_letters() {
        assert_eq!(column_of("A1"), Some(1));
        assert_eq!(column_of("Z9"), Some(26));
        assert_eq!(column_of("AA1"), Some(27));
        assert_eq!(column_of("XFD1"), Some(16384));
        assert_eq!(column_of("1A"), None);
    }
}
