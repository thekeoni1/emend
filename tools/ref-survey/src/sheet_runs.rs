//! The two corpus runs of `specs/0056-reference-repair-sheets.md`,
//! "Acceptance", third and fourth bullets.
//!
//! `--rename-round-trip`: for every sheet of every corpus workbook, the
//! sheet renamed to [`FIXED`] with the reference repair on and written, then
//! renamed back to its own name in that output and written again. Every cell
//! formula, defined name, rule formula, hyperlink location, chart series
//! formula (`c:f`) and pivot cache source of the second output is compared
//! with the input's; a text that differs only in how a qualifier naming the
//! sheet is quoted is counted apart and is no failure.
//!
//! `--removal`: for every sheet `remove_sheet` accepts, the sheet removed
//! with the repair on and written. In the output no cell, rule or name
//! formula holds a qualifier naming the removed sheet, and every such
//! formula the lexer read in the input it reads in the output. Each output
//! goes to the keep directory as `<id>-<n>.xlsx`, `n` the sheet's ordinal,
//! for the LibreOffice open check.
//!
//! Both print ids, counts and booleans only: never a formula's text, a sheet
//! name, a defined name or a file name.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use emend::package::{Package, RepairReport};
use emend::refs::{self, Sheets};
use quick_xml::Reader;
use quick_xml::events::Event;
use zip::ZipArchive;

use crate::round_trip::{CELL, NAME, RULE, Texts, texts};
use crate::{Counts, PartKind, add, attr, content_types, corpus_id, part_kind, read_entry};

/// The fixed fictional name of the rename: it needs quotes and holds an
/// apostrophe.
pub(crate) const FIXED: &str = "Zq Renamed's";

/// A hyperlink location, a chart's `c:f` and a pivot cache's source.
const LINK: u8 = 3;
const SERIES: u8 = 4;
const SOURCE: u8 = 5;

const RENAME_KEYS: &[&str] = &[
    "sheets_tried",
    "sheets_refused_first",
    "sheets_refused_second",
    "sheets_written",
    "texts_compared",
    "texts_equal",
    "quoting_only",
    "case_only",
    "other_differences",
    "qualifiers_renamed",
    "chart_formulas_changed",
    "pivot_sources_changed",
    "hyperlinks_changed",
    "hyperlinks_left",
    "workbook_unreadable",
];

const REMOVAL_KEYS: &[&str] = &[
    "sheets_tried",
    "refused_at_call",
    "refused_at_write",
    "removals_written",
    "texts_read_input",
    "texts_read_both",
    "texts_lost",
    "qualifiers_naming_removed",
    "qualifiers_removed",
    "formulas_changed",
    "chart_parts",
    "chart_formulas_changed",
    "hyperlinks_left",
    "sheet_range_references",
    "sheet_ranges_changed",
    "workbook_unreadable",
];

/// The corpus files by id, and the count of other files.
fn corpus(dir: &std::ffi::OsStr) -> Result<(BTreeMap<String, PathBuf>, u64), ExitCode> {
    let Ok(entries) = fs::read_dir(dir) else {
        let _ = writeln!(io::stderr(), "error: the corpus directory cannot be read");
        return Err(ExitCode::from(2));
    };
    let mut books = BTreeMap::new();
    let mut other_files = 0u64;
    for entry in entries {
        let Ok(entry) = entry else {
            let _ = writeln!(io::stderr(), "error: the corpus directory cannot be listed");
            return Err(ExitCode::from(2));
        };
        match entry.file_name().to_str().and_then(corpus_id) {
            Some(id) => {
                books.insert(id, entry.path());
            }
            None => other_files += 1,
        }
    }
    Ok((books, other_files))
}

fn usage() -> ExitCode {
    let _ = writeln!(
        io::stderr(),
        "error: usage: ref-survey --rename-round-trip <corpus directory> <refusals file> [<keep directory>] | --rename-round-trip --compare <sheet> <input> <second> | --removal <corpus directory> <keep directory> <refusals file> | --removal --check <sheet> <part> <input> <output>"
    );
    ExitCode::from(2)
}

/// Both workbooks' texts, or the usage error's exit.
fn two_books(input: &std::ffi::OsStr, other: &std::ffi::OsStr) -> Result<(Texts, Texts), ExitCode> {
    let read = |path: &std::ffi::OsStr| fs::read(path).ok().and_then(|data| all_texts(&data).ok());
    match (read(input), read(other)) {
        (Some(before), Some(after)) => Ok((before, after)),
        _ => {
            let _ = writeln!(io::stderr(), "error: a workbook cannot be read");
            Err(ExitCode::from(2))
        }
    }
}

/// `ref-survey --rename-round-trip --compare <sheet> <input> <second>`: the
/// comparison alone, of two given workbooks, for the driver's controls.
fn rename_compare_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [sheet, input, second] = args else {
        return usage();
    };
    let Some(sheet) = sheet.to_str() else {
        return usage();
    };
    let (before, after) = match two_books(input, second) {
        Ok(both) => both,
        Err(code) => return code,
    };
    let mut counts = Counts::new();
    compare(&before, &after, sheet, &mut counts);
    let mut out = io::stdout().lock();
    for key in [
        "texts_compared",
        "texts_equal",
        "quoting_only",
        "case_only",
        "other_differences",
    ] {
        let _ = writeln!(
            out,
            "compare\trn.{key}\t{}",
            counts.get(key).copied().unwrap_or(0)
        );
    }
    ExitCode::SUCCESS
}

/// `ref-survey --removal --check <sheet> <part> <input> <output>`: the
/// removal's checks alone, of two given workbooks, for the driver's
/// controls.
fn removal_check_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [sheet, part, input, output] = args else {
        return usage();
    };
    let (Some(sheet), Some(part)) = (sheet.to_str(), part.to_str()) else {
        return usage();
    };
    let (before, after) = match two_books(input, output) {
        Ok(both) => both,
        Err(code) => return code,
    };
    let mut counts = Counts::new();
    check_removal(&before, &after, sheet, part, &mut counts);
    let mut out = io::stdout().lock();
    for key in [
        "texts_read_input",
        "texts_read_both",
        "texts_lost",
        "qualifiers_naming_removed",
    ] {
        let _ = writeln!(
            out,
            "check\trm.{key}\t{}",
            counts.get(key).copied().unwrap_or(0)
        );
    }
    ExitCode::SUCCESS
}

/// Prints each workbook's counts and the totals, then per place of
/// `places` the count of refusals, then the summary. The refusals by place
/// and message, summed over the corpus, go to the file `refusals` alone,
/// one line `<place>\t<message>\t<count>` each (ruling E 1): a message of
/// the name rules can say which name it refuses, so no message is printed.
fn print(
    prefix: &str,
    keys: &[&str],
    places: &[&str],
    refusals_file: &Path,
    per_book: &[(String, Counts)],
    other_files: u64,
    whole: impl Fn(&dyn Fn(&str) -> u64) -> bool,
) -> ExitCode {
    let mut out = io::stdout().lock();
    let mut totals = Counts::new();
    for (id, counts) in per_book {
        for key in keys {
            let n = counts.get(*key).copied().unwrap_or(0);
            let _ = writeln!(out, "{id}\t{prefix}.{key}\t{n}");
            add(&mut totals, key, n);
        }
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    for key in keys {
        let _ = writeln!(out, "total\t{prefix}.{key}\t{}", get(key));
    }
    let mut refusals = Counts::new();
    for (_, counts) in per_book {
        for (key, n) in counts.iter().filter(|(key, _)| key.starts_with(REFUSAL)) {
            add(&mut refusals, key, *n);
        }
    }
    let mut lines = String::new();
    let mut by_place = Counts::new();
    for (key, n) in &refusals {
        let (place, message) = key[REFUSAL.len()..].split_once('|').unwrap_or(("", ""));
        lines.push_str(&format!("{prefix}.{place}\t{message}\t{n}\n"));
        add(&mut by_place, place, *n);
    }
    if fs::write(refusals_file, lines).is_err() {
        let _ = writeln!(io::stderr(), "error: the refusals file cannot be written");
        return ExitCode::from(2);
    }
    for place in places {
        let n = by_place.get(*place).copied().unwrap_or(0);
        let _ = writeln!(out, "refused\t{prefix}.{place}\t{n}");
    }
    let _ = writeln!(out, "summary\tworkbooks\t{}", per_book.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let ok = !per_book.is_empty() && whole(&get);
    let _ = writeln!(
        out,
        "summary\t{prefix}_whole\t{}",
        if ok { "yes" } else { "no" }
    );
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// `ref-survey --rename-round-trip <corpus> <refusals> [<keep>]`: the
/// refusals by message go to the file `refusals`; `keep`, when given,
/// receives each first output as `<id>-<n>.xlsx`.
pub fn rename_main(args: &[std::ffi::OsString]) -> ExitCode {
    if args.first().is_some_and(|first| first == "--compare") {
        return rename_compare_main(&args[1..]);
    }
    let (dir, refusals, keep) = match args {
        [dir, refusals] => (dir, refusals, None),
        [dir, refusals, keep] => (dir, refusals, Some(PathBuf::from(keep))),
        _ => return usage(),
    };
    let (books, other_files) = match corpus(dir) {
        Ok(found) => found,
        Err(code) => return code,
    };
    let mut per_book = Vec::new();
    for (id, path) in &books {
        let mut counts = Counts::new();
        if rename_book(id, path, keep.as_deref(), &mut counts).is_err() {
            add(&mut counts, "workbook_unreadable", 1);
        }
        per_book.push((id.clone(), counts));
    }
    let places = ["first", "second"];
    print(
        "rn",
        RENAME_KEYS,
        &places,
        Path::new(refusals),
        &per_book,
        other_files,
        |get| {
            // Ruling D 1: case only counted apart, no other difference.
            get("other_differences") == 0
                && get("texts_equal") + get("quoting_only") + get("case_only")
                    == get("texts_compared")
                && get("texts_compared") > 0
                && get("sheets_tried")
                    == get("sheets_written")
                        + get("sheets_refused_first")
                        + get("sheets_refused_second")
                && get("workbook_unreadable") == 0
        },
    )
}

/// `ref-survey --removal <corpus> <keep> <refusals>`: the refusals by
/// message go to the file `refusals`.
pub fn removal_main(args: &[std::ffi::OsString]) -> ExitCode {
    if args.first().is_some_and(|first| first == "--check") {
        return removal_check_main(&args[1..]);
    }
    let [dir, keep, refusals] = args else {
        return usage();
    };
    let (books, other_files) = match corpus(dir) {
        Ok(found) => found,
        Err(code) => return code,
    };
    let keep = PathBuf::from(keep);
    let mut per_book = Vec::new();
    for (id, path) in &books {
        let mut counts = Counts::new();
        if removal_book(id, path, &keep, &mut counts).is_err() {
            add(&mut counts, "workbook_unreadable", 1);
        }
        per_book.push((id.clone(), counts));
    }
    let places = ["call", "write"];
    print(
        "rm",
        REMOVAL_KEYS,
        &places,
        Path::new(refusals),
        &per_book,
        other_files,
        |get| {
            get("texts_lost") == 0
                && get("qualifiers_naming_removed") == 0
                && get("removals_written") > 0
                && get("sheets_tried")
                    == get("removals_written") + get("refused_at_call") + get("refused_at_write")
                && get("workbook_unreadable") == 0
        },
    )
}

/// The names of a workbook's sheets, in order.
fn sheet_names(input: &[u8]) -> Result<Vec<String>, ()> {
    let mut package = Package::open(Cursor::new(input.to_vec())).map_err(|_| ())?;
    let workbook = package.workbook().map_err(|_| ())?;
    Ok(workbook
        .sheets
        .iter()
        .map(|sheet| sheet.name.clone())
        .collect())
}

/// The prefix of a refusal's count key: `refusal|<place>|<message>`.
const REFUSAL: &str = "refusal|";

/// A refusal's message as written to the refusals file: the core's own fixed text for a package
/// or unsupported error (a `&'static str`, which names nothing of a
/// workbook), and the error's kind alone for any other.
fn message(error: &emend::Error) -> String {
    match error {
        emend::Error::Package(text) | emend::Error::Unsupported(text) => (*text).to_string(),
        emend::Error::Io(_) => "(an I/O error)".to_string(),
        _ => "(an error of the archive)".to_string(),
    }
}

/// Counts a refusal at `place` by its message.
fn refused(counts: &mut Counts, place: &str, error: &emend::Error) {
    add(counts, &format!("{REFUSAL}{place}|{}", message(error)), 1);
}

/// One write with the repair on after `edit`; on a refusal, whether the
/// call refused (`true`) or the write (`false`), with the error.
fn written(
    input: &[u8],
    edit: impl FnOnce(&mut Package<Cursor<Vec<u8>>>) -> Result<(), emend::Error>,
) -> Result<(Vec<u8>, RepairReport), (bool, emend::Error)> {
    let mut package = Package::open(Cursor::new(input.to_vec())).map_err(|e| (true, e))?;
    package.set_reference_repair(true);
    edit(&mut package).map_err(|e| (true, e))?;
    let mut out = Vec::new();
    let report = package
        .write_to_reporting(&mut out)
        .map_err(|e| (false, e))?;
    Ok((out, report))
}

fn rename_book(id: &str, path: &Path, keep: Option<&Path>, counts: &mut Counts) -> Result<(), ()> {
    let input = fs::read(path).map_err(|_| ())?;
    let names = sheet_names(&input)?;
    let before = all_texts(&input)?;
    for (n, name) in names.iter().enumerate() {
        add(counts, "sheets_tried", 1);
        let (first, report) = match written(&input, |p| p.rename_sheet(name, FIXED)) {
            Ok(done) => done,
            Err((_, error)) => {
                add(counts, "sheets_refused_first", 1);
                refused(counts, "first", &error);
                continue;
            }
        };
        if let Some(keep) = keep {
            fs::write(keep.join(format!("{id}-{n}.xlsx")), &first).map_err(|_| ())?;
        }
        let second = match written(&first, |p| p.rename_sheet(FIXED, name)) {
            Ok((second, _)) => second,
            Err((_, error)) => {
                add(counts, "sheets_refused_second", 1);
                refused(counts, "second", &error);
                continue;
            }
        };
        add(counts, "sheets_written", 1);
        add(counts, "qualifiers_renamed", report.qualifiers_renamed);
        add(
            counts,
            "chart_formulas_changed",
            report.chart_formulas_changed,
        );
        add(
            counts,
            "pivot_sources_changed",
            report.pivot_sources_changed,
        );
        add(counts, "hyperlinks_changed", report.hyperlinks_changed);
        add(counts, "hyperlinks_left", report.hyperlinks_left);
        let after = all_texts(&second)?;
        compare(&before, &after, name, counts);
    }
    Ok(())
}

/// The input's texts against the second output's, for the sheet `sheet`.
fn compare(before: &Texts, after: &Texts, sheet: &str, counts: &mut Counts) {
    for (key, text) in before {
        add(counts, "texts_compared", 1);
        let kind = match after.get(key) {
            Some(other) if other == text => "texts_equal",
            Some(other) => differs(key.1, text, other, sheet),
            None => "other_differences",
        };
        add(counts, kind, 1);
    }
    let extra = after
        .keys()
        .filter(|key| !before.contains_key(*key))
        .count();
    add(counts, "other_differences", extra as u64);
}

/// How two unequal texts differ: only in the quoting of the qualifiers
/// naming `sheet`, also in their ASCII case, or otherwise.
fn differs(kind: u8, before: &str, after: &str, sheet: &str) -> &'static str {
    if kind == SOURCE {
        return if before.eq_ignore_ascii_case(after) {
            "case_only"
        } else {
            "other_differences"
        };
    }
    match (
        normalised(before, sheet, false),
        normalised(after, sheet, false),
    ) {
        (Some(a), Some(b)) if a == b => return "quoting_only",
        _ => {}
    }
    match (
        normalised(before, sheet, true),
        normalised(after, sheet, true),
    ) {
        (Some(a), Some(b)) if a == b => "case_only",
        _ => "other_differences",
    }
}

/// `text` with each qualifier naming `sheet` (one sheet, no workbook, the
/// name equal without regard to ASCII case once undoubled) written as the
/// bare name, lower-cased when `fold`; `None` when the lexer cannot read it.
fn normalised(text: &str, sheet: &str, fold: bool) -> Option<String> {
    let mut out = String::new();
    let mut at = 0;
    for span in refs::spans(text).ok()? {
        let Some(q) = span.qualifier.as_ref() else {
            continue;
        };
        if let Some(name) = names(text, q, sheet) {
            out.push_str(&text[at..q.range.start]);
            out.push_str(&if fold {
                name.to_ascii_lowercase()
            } else {
                name
            });
            at = q.range.end;
        }
    }
    out.push_str(&text[at..]);
    Some(out)
}

/// The name a qualifier writes, when it names `sheet`.
fn names(text: &str, q: &refs::Qualifier, sheet: &str) -> Option<String> {
    if q.workbook.is_some() || q.sheets != Sheets::One {
        return None;
    }
    let written = &text[q.range.clone()];
    let name = if q.quoted {
        written.get(1..written.len() - 1)?.replace("''", "'")
    } else {
        written.to_string()
    };
    name.eq_ignore_ascii_case(sheet).then_some(name)
}

fn removal_book(id: &str, path: &Path, keep: &Path, counts: &mut Counts) -> Result<(), ()> {
    let input = fs::read(path).map_err(|_| ())?;
    let names = sheet_names(&input)?;
    let parts: Vec<String> = {
        let mut package = Package::open(Cursor::new(input.clone())).map_err(|_| ())?;
        let workbook = package.workbook().map_err(|_| ())?;
        workbook
            .sheets
            .iter()
            .map(|sheet| String::from_utf8_lossy(&sheet.part).into_owned())
            .collect()
    };
    let before = all_texts(&input)?;
    for (n, name) in names.iter().enumerate() {
        add(counts, "sheets_tried", 1);
        let (output, report) = match written(&input, |p| p.remove_sheet(name)) {
            Ok(done) => done,
            Err((true, error)) => {
                add(counts, "refused_at_call", 1);
                refused(counts, "call", &error);
                continue;
            }
            Err((false, error)) => {
                add(counts, "refused_at_write", 1);
                refused(counts, "write", &error);
                continue;
            }
        };
        fs::write(keep.join(format!("{id}-{n}.xlsx")), &output).map_err(|_| ())?;
        add(counts, "removals_written", 1);
        add(counts, "qualifiers_removed", report.qualifiers_removed);
        add(counts, "formulas_changed", report.formulas_changed);
        add(counts, "chart_parts", report.chart_parts);
        add(
            counts,
            "chart_formulas_changed",
            report.chart_formulas_changed,
        );
        add(counts, "hyperlinks_left", report.hyperlinks_left);
        add(
            counts,
            "sheet_range_references",
            report.sheet_range_references,
        );
        add(counts, "sheet_ranges_changed", report.sheet_ranges_changed);
        let after = all_texts(&output)?;
        check_removal(&before, &after, name, &parts[n], counts);
    }
    Ok(())
}

/// A removal's checks: each cell, rule or name formula of the output with a
/// qualifier naming the removed sheet `sheet` counted, and each one the
/// lexer read in the input, outside the removed `part` and its scoped names,
/// counted as read in the output or lost.
fn check_removal(before: &Texts, after: &Texts, sheet: &str, part: &str, counts: &mut Counts) {
    for ((_, kind, _), text) in after {
        if is_formula(*kind) && naming(text, sheet) {
            add(counts, "qualifiers_naming_removed", 1);
        }
    }
    for ((at, kind, key), text) in before {
        if !is_formula(*kind) || at == part || refs::spans(text).is_err() {
            continue;
        }
        // A name scoped to the removed sheet goes with it.
        if *kind == NAME
            && key
                .rsplit_once('|')
                .is_some_and(|(_, scope)| scope == sheet)
        {
            continue;
        }
        add(counts, "texts_read_input", 1);
        let read = after
            .get(&(at.clone(), *kind, key.clone()))
            .is_some_and(|other| refs::spans(other).is_ok());
        add(
            counts,
            if read {
                "texts_read_both"
            } else {
                "texts_lost"
            },
            1,
        );
    }
}

fn is_formula(kind: u8) -> bool {
    kind == CELL || kind == RULE || kind == NAME
}

/// Whether any qualifier of `text` names `sheet`.
fn naming(text: &str, sheet: &str) -> bool {
    refs::spans(text).is_ok_and(|spans| {
        spans.iter().any(|span| {
            span.qualifier
                .as_ref()
                .is_some_and(|q| names(text, q, sheet).is_some())
        })
    })
}

/// Every text the runs compare: the round trip's cell and rule formulas,
/// the defined names keyed by name and scope's sheet name (so a removal's
/// reindexing keeps the key), the hyperlink locations, the chart series
/// formulas and the pivot cache sources.
fn all_texts(data: &[u8]) -> Result<Texts, ()> {
    let mut out: Texts = texts(data)?
        .into_iter()
        .filter(|((_, kind, _), _)| *kind != NAME)
        .collect();
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(|_| ())?;
    let types = read_entry(&mut zip, "[Content_Types].xml")?;
    let (defaults, overrides) = content_types(&types)?;
    let entries: Vec<String> = zip.file_names().map(str::to_string).collect();
    for name in entries {
        let part = format!("/{name}").to_ascii_lowercase();
        let content_type = overrides.get(&part).or_else(|| {
            let ext = part.rsplit_once('.').map(|(_, e)| e)?;
            defaults.get(ext)
        });
        let Some(kind) = content_type.and_then(|t| part_kind(t)) else {
            continue;
        };
        if matches!(
            kind,
            PartKind::Workbook | PartKind::Worksheet | PartKind::Chart | PartKind::PivotCache
        ) {
            let bytes = read_entry(&mut zip, &name)?;
            more_texts(&name, kind, &bytes, &mut out)?;
        }
    }
    Ok(out)
}

/// One part's names, locations, series formulas or source.
fn more_texts(name: &str, kind: PartKind, data: &[u8], out: &mut Texts) -> Result<(), ()> {
    let mut reader = Reader::from_reader(data);
    let mut buf = Vec::new();
    let mut stack: Vec<Vec<u8>> = Vec::new();
    let mut sheets: Vec<String> = Vec::new();
    let mut capture: Option<(usize, u8, String, String)> = None;
    let mut ordinal = 0u64;
    loop {
        let event = reader.read_event_into(&mut buf).map_err(|_| ())?;
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                let local = e.local_name().as_ref().as_bytes().to_vec();
                let parent = stack.last().map(Vec::as_slice);
                let in_ext = stack.iter().any(|n| n == b"extLst");
                let mut place: Option<(u8, String)> = None;
                match kind {
                    PartKind::Workbook if local == b"sheet" && parent == Some(b"sheets") => {
                        sheets.push(attr(e, b"name").unwrap_or_default());
                    }
                    PartKind::Workbook
                        if local == b"definedName"
                            && parent == Some(b"definedNames")
                            && stack.len() == 2 =>
                    {
                        let scope = match attr(e, b"localSheetId") {
                            Some(at) => at
                                .parse::<usize>()
                                .ok()
                                .and_then(|at| sheets.get(at).cloned())
                                .unwrap_or_else(|| format!("#{at}")),
                            None => String::new(),
                        };
                        let key = format!("{}|{scope}", attr(e, b"name").unwrap_or_default());
                        place = Some((NAME, key));
                    }
                    PartKind::Worksheet
                        if local == b"hyperlink" && parent == Some(b"hyperlinks") && !in_ext =>
                    {
                        if let Some(location) = attr(e, b"location") {
                            out.insert((name.to_string(), LINK, ordinal.to_string()), location);
                        }
                        ordinal += 1;
                    }
                    PartKind::Chart if local == b"f" && !in_ext => {
                        place = Some((SERIES, ordinal.to_string()));
                        ordinal += 1;
                    }
                    PartKind::PivotCache if local == b"worksheetSource" => {
                        if let Some(sheet) = attr(e, b"sheet") {
                            out.insert((name.to_string(), SOURCE, String::new()), sheet);
                        }
                    }
                    _ => {}
                }
                if !empty {
                    stack.push(local);
                    if let Some((kind, key)) = place {
                        capture = Some((stack.len(), kind, key, String::new()));
                    }
                } else if let Some((kind, key)) = place {
                    out.insert((name.to_string(), kind, key), String::new());
                }
            }
            Event::Text(ref t) => {
                if let Some(c) = capture.as_mut() {
                    c.3.push_str(t.as_ref());
                }
            }
            Event::GeneralRef(ref r) => {
                if let Some(c) = capture.as_mut() {
                    c.3.push('&');
                    c.3.push_str(r.as_ref());
                    c.3.push(';');
                }
            }
            Event::CData(ref t) => {
                if let Some(c) = capture.as_mut() {
                    c.3.push_str(&AsRef::<str>::as_ref(t).replace('&', "&amp;"));
                }
            }
            Event::End(_) => {
                if let Some((depth, kind, key, raw)) = capture.take() {
                    if depth == stack.len() {
                        let text = quick_xml::escape::unescape(&raw)
                            .map_err(|_| ())?
                            .into_owned();
                        out.insert((name.to_string(), kind, key), text);
                    } else {
                        capture = Some((depth, kind, key, raw));
                    }
                }
                stack.pop();
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(())
}

// ------------------------------------------------ sheet names as new names

/// The rules `rename_sheet` checks a new name against, each with the message
/// of the error the core gives for it (`specs/0058`, P1, finding 1).
const NAME_RULES: &[(&str, &str)] = &[
    ("empty", "a sheet name is empty"),
    ("long", "a sheet name is longer than 31 characters"),
    ("character", "a sheet name holds a character Excel refuses"),
    (
        "apostrophe",
        "a sheet name starts or ends with an apostrophe",
    ),
    ("history", "a sheet name is the reserved name History"),
    ("in_use", "a sheet name is already in use"),
    ("not_xml", "a text holds a character XML cannot carry"),
];

/// The key a rename's refusal is counted under: the rule whose message the
/// error carries, or `other`. The message itself is never printed.
fn name_rule(error: &emend::Error) -> &'static str {
    match error {
        emend::Error::Package(text) => NAME_RULES
            .iter()
            .find(|(_, message)| message == text)
            .map_or("other", |(key, _)| key),
        _ => "other",
    }
}

/// `ref-survey --sheet-name-rules <corpus>`: for every sheet of every corpus
/// workbook, on a package opened afresh, `rename_sheet` from the sheet's own
/// name to that same name: the core checks the name as a new name, its own
/// position excepted, and nothing is written. Each sheet is counted as
/// accepted or under the rule that refused it. Prints ids, rule keys and
/// counts: never a sheet name or a refusal's message.
pub fn name_rules_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [dir] = args else {
        let _ = writeln!(
            io::stderr(),
            "error: usage: ref-survey --sheet-name-rules <corpus directory>"
        );
        return ExitCode::from(2);
    };
    let (books, other_files) = match corpus(dir) {
        Ok(found) => found,
        Err(code) => return code,
    };
    let mut keys: Vec<String> = ["sheets", "accepted", "refused"]
        .iter()
        .map(|key| (*key).to_string())
        .collect();
    keys.extend(NAME_RULES.iter().map(|(key, _)| format!("refused.{key}")));
    keys.push("refused.other".to_string());
    keys.push("workbook_unreadable".to_string());
    let mut totals = Counts::new();
    let mut out = io::stdout().lock();
    for (id, path) in &books {
        let mut counts = Counts::new();
        match fs::read(path).map_err(|_| ()).and_then(|input| {
            let names = sheet_names(&input)?;
            Ok((input, names))
        }) {
            Ok((input, names)) => {
                for name in &names {
                    add(&mut counts, "sheets", 1);
                    let result = Package::open(Cursor::new(input.clone()))
                        .and_then(|mut package| package.rename_sheet(name, name));
                    match result {
                        Ok(()) => add(&mut counts, "accepted", 1),
                        Err(error) => {
                            add(&mut counts, "refused", 1);
                            add(&mut counts, &format!("refused.{}", name_rule(&error)), 1);
                        }
                    }
                }
            }
            Err(()) => add(&mut counts, "workbook_unreadable", 1),
        }
        for key in &keys {
            if let Some(n) = counts.get(key).copied().filter(|n| *n > 0) {
                let _ = writeln!(out, "{id}\tname.{key}\t{n}");
                add(&mut totals, key, n);
            }
        }
    }
    for key in &keys {
        let n = totals.get(key).copied().unwrap_or(0);
        let _ = writeln!(out, "total\tname.{key}\t{n}");
    }
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_difference_in_quoting_alone_is_counted_apart() {
        assert_eq!(
            differs(CELL, "'Data'!A1+1", "Data!A1+1", "Data"),
            "quoting_only"
        );
        assert_eq!(
            differs(NAME, "'Plan 2'!A1", "'Plan 2'!A1+0", "Plan 2"),
            "other_differences"
        );
        assert_eq!(differs(LINK, "data!A1", "Data!A1", "Data"), "case_only");
        assert_eq!(differs(CELL, "'data'!A1", "Data!A1", "Data"), "case_only");
        // Another sheet's qualifier, or the reference itself, is a difference.
        assert_eq!(
            differs(CELL, "'Other'!A1", "Other!A1", "Data"),
            "other_differences"
        );
        assert_eq!(
            differs(CELL, "Data!A1", "Data!A2", "Data"),
            "other_differences"
        );
        assert_eq!(
            differs(CELL, "\"open", "\"shut", "Data"),
            "other_differences"
        );
        assert_eq!(differs(SOURCE, "data", "Data", "Data"), "case_only");
        assert_eq!(
            differs(SOURCE, "Data", "Other", "Data"),
            "other_differences"
        );
    }

    #[test]
    fn a_qualifier_naming_the_removed_sheet_is_found() {
        assert!(naming("SUM('Data'!A1)", "data"));
        assert!(naming("Data!Rate", "Data"));
        assert!(!naming("#REF!A1+Other!B2", "Data"));
        assert!(!naming("[1]Data!A1+'Data:Other'!A1", "Data"));
        assert!(!naming("\"open", "Data"));
    }

    #[test]
    fn name_rule_keys_each_message_and_nothing_else() {
        for (key, message) in NAME_RULES {
            assert_eq!(name_rule(&emend::Error::Package(message)), *key);
        }
        assert_eq!(name_rule(&emend::Error::Package("a sheet name")), "other");
        assert_eq!(
            name_rule(&emend::Error::Unsupported(NAME_RULES[0].1)),
            "other"
        );
    }
}
