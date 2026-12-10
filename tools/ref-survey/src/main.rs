//! ref-survey: where a workbook's references live and in which forms,
//! counted over a corpus directory (`specs/0054-reference-lexer.md`, "The
//! survey", "Acceptance" and planning's rulings A 3, B 4 and B 5).
//!
//! It reads every file of the directory named `<id>.xlsx`, `<id>.xlsm` or
//! `<id>.xltx`, `<id>` twelve lower-case hexadecimal digits, in the order of
//! the ids, and counts any other file without naming it. For each workbook it
//! reads the parts the content types name as the workbook, worksheets,
//! charts, tables, pivot cache definitions, comments and drawings; every
//! formula text and every range those parts hold goes through
//! `emend::refs::spans`, and the joined spans are compared with the text (the
//! identity). It prints ids, counts and the names of Excel's built-in
//! functions alone: never a formula's text, a sheet name, a table name, a
//! defined name or a file name.
//!
//! With `--round-trip`, the round trip of
//! `specs/0055-reference-repair-rows-columns.md` instead (`round_trip`).
//! With `--lo-generate`, `--lo-prepare` or `--lo-compare`, that spec's P3
//! comparison with LibreOffice (`lo`, and `lo/run.sh` beside this crate).
//! With `--rename-round-trip` or `--removal`, the two corpus runs of
//! `specs/0056-reference-repair-sheets.md` (`sheet_runs`); with
//! `--lo-sheets-generate`, `--lo-sheets-prepare` or `--lo-sheets-compare`,
//! that spec's P3 comparison with LibreOffice (`lo_sheets`).
//!
//! Output: one line per count, `<id>\t<key>\t<count>`, for each count of a
//! workbook that is not 0, then `total\t<key>\t<count>` for every key the
//! tool knows, 0 included, then the summary lines. Exit status 0 when every
//! workbook was read, every text lexed and every joined text equal; 1 when
//! not; 2 on a usage or directory error.

mod autofit;
mod functions;
mod lo;
mod lo_sheets;
mod round_trip;
mod sheet_runs;

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use emend::refs::{self, Form, Kind, Sheets};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use zip::ZipArchive;

const USAGE: &str = "usage: ref-survey <corpus directory> | --round-trip <rows|columns> <corpus directory> [<keep directory>] | --lo-generate <dir> | --lo-prepare <corpus> <generated> <out> | --lo-compare <out> | --lo-sheets-generate <dir> | --lo-sheets-prepare <corpus> <generated> <out> | --lo-sheets-compare <out> | --rename-round-trip <corpus directory> <refusals file> [<keep directory>] | --removal <corpus directory> <keep directory> <refusals file> | --sheet-name-rules <corpus directory> | --autofit-compare <corpus> | --autofit-fit <corpus> | --autofit-write <corpus> <out> | --cols-alone <input> <output> <part>";

/// The places that hold a formula's text, whose spans are counted.
const FORMULA_PLACES: &[&str] = &[
    "place.cell_formula",
    "place.defined_name",
    "place.print_area",
    "place.print_titles",
    "place.cf_formula",
    "place.dv_formula",
    "place.chart_formula",
    "place.table_formula",
    "place.ext_formula",
];

/// The places that hold a range or a cell reference, lexed for the identity
/// and counted, their spans not.
const RANGE_PLACES: &[&str] = &[
    "place.shared_ref",
    "place.array_ref",
    "place.data_table_ref",
    "place.cf_sqref",
    "place.dv_sqref",
    "place.hyperlink_location",
    "place.hyperlink_ref",
    "place.autofilter_ref",
    "place.pane_top_left",
    "place.selection_active",
    "place.selection_sqref",
    "place.ext_sqref",
    "place.table_ref",
    "place.pivot_source_ref",
    "place.pivot_source_name",
    "place.comment_anchor",
];

/// Every other key, so the totals print each one, 0 included.
const OTHER_KEYS: &[&str] = &[
    "formulas.plain",
    "formulas.shared_master",
    "formulas.shared_member",
    "formulas.array",
    "formulas.data_table",
    "place.drawing_anchor",
    "identity.texts_read",
    "identity.texts_equal",
    "identity.texts_unequal",
    "identity.unreadable",
    "spans.reference",
    "ref.cell",
    "ref.area",
    "ref.columns",
    "ref.rows",
    "ref.dollar",
    "qualifier.none",
    "qualifier.sheet",
    "qualifier.sheet_range",
    "qualifier.no_sheet",
    "qualifier.deleted",
    "qualifier.workbook_index",
    "qualifier.quoted",
    "qualifier.quoted_colon_no_bracket",
    "spans.structured",
    "spans.structured_with_table",
    "spans.name",
    "spans.function",
    "spans.text",
    "function.other",
    "function.prefixed",
    "calls.INDIRECT",
    "calls.OFFSET",
    "calls.ADDRESS",
    "calls.ROW",
    "calls.COLUMN",
    "workbook.read",
    "workbook.unreadable",
];

/// The functions whose formulas a text rewrite cannot make whole.
const TEXT_BUILT: &[&str] = &["INDIRECT", "OFFSET", "ADDRESS", "ROW", "COLUMN"];

type Counts = BTreeMap<String, u64>;

fn add(counts: &mut Counts, key: &str, n: u64) {
    *counts.entry(key.to_string()).or_insert(0) += n;
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|first| first == "--round-trip") {
        return round_trip::main(&args[1..]);
    }
    match args.first().and_then(|first| first.to_str()) {
        Some("--lo-generate") => return lo::generate_main(&args[1..]),
        Some("--lo-prepare") => return lo::prepare_main(&args[1..]),
        Some("--lo-compare") => return lo::compare_main(&args[1..]),
        Some("--lo-sheets-generate") => return lo_sheets::generate_main(&args[1..]),
        Some("--lo-sheets-prepare") => return lo_sheets::prepare_main(&args[1..]),
        Some("--lo-sheets-compare") => return lo_sheets::compare_main(&args[1..]),
        Some("--rename-round-trip") => return sheet_runs::rename_main(&args[1..]),
        Some("--removal") => return sheet_runs::removal_main(&args[1..]),
        Some("--sheet-name-rules") => return sheet_runs::name_rules_main(&args[1..]),
        Some("--autofit-compare") => return autofit::compare_main(&args[1..]),
        Some("--autofit-fit") => return autofit::fit_main(&args[1..]),
        Some("--autofit-write") => return autofit::write_main(&args[1..]),
        Some("--cols-alone") => return autofit::cols_alone_main(&args[1..]),
        _ => {}
    }
    let [dir] = args.as_slice() else {
        let _ = writeln!(io::stderr(), "error: {USAGE}");
        return ExitCode::from(2);
    };
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => {
            let _ = writeln!(io::stderr(), "error: the corpus directory cannot be read");
            return ExitCode::from(2);
        }
    };
    let mut books = BTreeMap::new();
    let mut other_files = 0u64;
    for entry in entries {
        let Ok(entry) = entry else {
            let _ = writeln!(io::stderr(), "error: the corpus directory cannot be listed");
            return ExitCode::from(2);
        };
        let name = entry.file_name();
        match name.to_str().and_then(corpus_id) {
            Some(id) => {
                books.insert(id, entry.path());
            }
            None => other_files += 1,
        }
    }
    let mut totals = Counts::new();
    let mut out = io::stdout().lock();
    for (id, path) in &books {
        let mut counts = Counts::new();
        match survey(path, &mut counts) {
            Ok(()) => add(&mut counts, "workbook.read", 1),
            Err(()) => add(&mut counts, "workbook.unreadable", 1),
        }
        for (key, n) in &counts {
            if *n != 0 {
                let _ = writeln!(out, "{id}\t{key}\t{n}");
            }
            add(&mut totals, key, *n);
        }
    }
    let mut keys: BTreeSet<String> = totals.keys().cloned().collect();
    for key in FORMULA_PLACES.iter().chain(RANGE_PLACES).chain(OTHER_KEYS) {
        keys.insert((*key).to_string());
    }
    for key in &keys {
        let _ = writeln!(
            out,
            "total\t{key}\t{}",
            totals.get(key).copied().unwrap_or(0)
        );
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let read = get("identity.texts_read");
    let equal = get("identity.texts_equal");
    let _ = writeln!(out, "summary\ttexts_read\t{read}");
    let _ = writeln!(out, "summary\ttexts_equal\t{equal}");
    let whole = read == equal && get("workbook.unreadable") == 0 && !books.is_empty();
    let _ = writeln!(
        out,
        "summary\tidentity_whole\t{}",
        if whole { "yes" } else { "no" }
    );
    if whole {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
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

/// What a part is, by its content type.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PartKind {
    Workbook,
    Worksheet,
    Chart,
    Table,
    PivotCache,
    Comments,
    Drawing,
}

fn part_kind(content_type: &str) -> Option<PartKind> {
    let t = content_type.to_ascii_lowercase();
    if t.ends_with("spreadsheetml.worksheet+xml") {
        Some(PartKind::Worksheet)
    } else if t.ends_with("spreadsheetml.sheet.main+xml")
        || t.ends_with("spreadsheetml.template.main+xml")
        || t.ends_with("ms-excel.sheet.macroenabled.main+xml")
    {
        Some(PartKind::Workbook)
    } else if t.ends_with("drawingml.chart+xml") {
        Some(PartKind::Chart)
    } else if t.ends_with("spreadsheetml.table+xml") {
        Some(PartKind::Table)
    } else if t.ends_with("spreadsheetml.pivotcachedefinition+xml") {
        Some(PartKind::PivotCache)
    } else if t.ends_with("spreadsheetml.comments+xml") {
        Some(PartKind::Comments)
    } else if t.ends_with("officedocument.drawing+xml") {
        Some(PartKind::Drawing)
    } else {
        None
    }
}

fn survey(path: &Path, counts: &mut Counts) -> Result<(), ()> {
    let file = File::open(path).map_err(|_| ())?;
    let mut zip = ZipArchive::new(BufReader::new(file)).map_err(|_| ())?;
    let types = read_entry(&mut zip, "[Content_Types].xml")?;
    let (defaults, overrides) = content_types(&types)?;
    let names: Vec<String> = zip.file_names().map(str::to_string).collect();
    for name in names {
        let part = format!("/{name}").to_ascii_lowercase();
        let content_type = overrides.get(&part).or_else(|| {
            let ext = part.rsplit_once('.').map(|(_, e)| e)?;
            defaults.get(ext)
        });
        let Some(kind) = content_type.and_then(|t| part_kind(t)) else {
            continue;
        };
        let data = read_entry(&mut zip, &name)?;
        walk(kind, &data, counts)?;
    }
    Ok(())
}

fn read_entry<R: Read + io::Seek>(zip: &mut ZipArchive<R>, name: &str) -> Result<Vec<u8>, ()> {
    let mut entry = zip.by_name(name).map_err(|_| ())?;
    let mut data = Vec::new();
    entry.read_to_end(&mut data).map_err(|_| ())?;
    Ok(data)
}

/// The content types' defaults, by lower-case extension, and overrides, by
/// lower-case part name.
#[allow(clippy::type_complexity)]
fn content_types(data: &[u8]) -> Result<(BTreeMap<String, String>, BTreeMap<String, String>), ()> {
    let mut defaults = BTreeMap::new();
    let mut overrides = BTreeMap::new();
    let mut reader = Reader::from_reader(data);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf).map_err(|_| ())? {
            Event::Start(e) | Event::Empty(e) => {
                let local = e.local_name().as_ref().as_bytes().to_vec();
                if local == b"Default" {
                    if let (Some(x), Some(t)) = (attr(&e, b"Extension"), attr(&e, b"ContentType")) {
                        defaults.insert(x.to_ascii_lowercase(), t);
                    }
                } else if local == b"Override"
                    && let (Some(p), Some(t)) = (attr(&e, b"PartName"), attr(&e, b"ContentType"))
                {
                    overrides.insert(p.to_ascii_lowercase(), t);
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok((defaults, overrides))
}

/// An attribute's value, unescaped, by its local name.
fn attr(e: &BytesStart<'_>, local: &[u8]) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.local_name().as_ref().as_bytes() == local)
        .and_then(|a| {
            a.normalized_value(XmlVersion::Implicit1_0)
                .ok()
                .map(|v| v.into_owned())
        })
}

/// A text found in a part and the place it counts under.
struct Found {
    place: &'static str,
    text: String,
}

/// Reads one part and hands every formula text and range it holds to `lex`.
fn walk(kind: PartKind, data: &[u8], counts: &mut Counts) -> Result<(), ()> {
    let mut reader = Reader::from_reader(data);
    let mut buf = Vec::new();
    let mut stack: Vec<Vec<u8>> = Vec::new();
    // The text of the element being captured, its raw bytes with each
    // reference written back as `&name;`, and the place it counts under.
    let mut capture: Option<(usize, &'static str, String)> = None;
    let mut found: Vec<Found> = Vec::new();
    loop {
        let event = reader.read_event_into(&mut buf).map_err(|_| ())?;
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                let local = e.local_name().as_ref().as_bytes().to_vec();
                let in_ext = stack.iter().any(|n| n == b"extLst");
                let place = on_start(kind, &local, &stack, in_ext, e, counts, &mut found);
                // An empty element has no text; its attributes were read
                // at its start.
                if !empty {
                    stack.push(local);
                    if let Some(place) = place {
                        capture = Some((stack.len(), place, String::new()));
                    }
                }
            }
            Event::Text(ref t) => {
                if let Some((_, _, text)) = capture.as_mut() {
                    text.push_str(t.as_ref());
                }
            }
            Event::CData(ref t) => {
                if let Some((_, _, text)) = capture.as_mut() {
                    let raw = AsRef::<str>::as_ref(t).replace('&', "&amp;");
                    text.push_str(&raw);
                }
            }
            Event::GeneralRef(ref r) => {
                if let Some((_, _, text)) = capture.as_mut() {
                    text.push('&');
                    text.push_str(r.as_ref());
                    text.push(';');
                }
            }
            Event::End(_) => {
                if let Some((depth, place, raw)) = capture.take() {
                    if depth == stack.len() {
                        let text = quick_xml::escape::unescape(&raw)
                            .map_err(|_| ())?
                            .into_owned();
                        // An empty `<f>` is a shared member's: counted at its
                        // start, with no text to read.
                        if !text.is_empty() {
                            found.push(Found { place, text });
                        }
                    } else {
                        capture = Some((depth, place, raw));
                    }
                }
                stack.pop();
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    for f in found {
        lex(f.place, &f.text, counts);
    }
    Ok(())
}

/// Reads an element's start: counts it, pushes the ranges its attributes
/// hold, and returns the place its text counts under when its text is a
/// formula.
fn on_start(
    kind: PartKind,
    local: &[u8],
    stack: &[Vec<u8>],
    in_ext: bool,
    e: &BytesStart<'_>,
    counts: &mut Counts,
    found: &mut Vec<Found>,
) -> Option<&'static str> {
    let mut range = |place: &'static str, name: &[u8]| {
        if let Some(text) = attr(e, name)
            && !text.is_empty()
        {
            found.push(Found { place, text });
        }
    };
    let parent = stack.last().map(Vec::as_slice);
    match kind {
        PartKind::Worksheet if in_ext => match local {
            b"f" => return Some("place.ext_formula"),
            b"sqref" => return Some("place.ext_sqref"),
            _ => {}
        },
        PartKind::Worksheet => match local {
            b"f" if parent == Some(b"c") => {
                let t = attr(e, b"t");
                let has_ref = attr(e, b"ref").is_some();
                match t.as_deref() {
                    Some("shared") if has_ref => {
                        add(counts, "formulas.shared_master", 1);
                        range("place.shared_ref", b"ref");
                    }
                    Some("shared") => add(counts, "formulas.shared_member", 1),
                    Some("array") => {
                        add(counts, "formulas.array", 1);
                        range("place.array_ref", b"ref");
                    }
                    Some("dataTable") => {
                        add(counts, "formulas.data_table", 1);
                        range("place.data_table_ref", b"ref");
                        range("place.data_table_ref", b"r1");
                        range("place.data_table_ref", b"r2");
                    }
                    _ => add(counts, "formulas.plain", 1),
                }
                return Some("place.cell_formula");
            }
            b"conditionalFormatting" => range("place.cf_sqref", b"sqref"),
            b"formula" if parent == Some(b"cfRule") => return Some("place.cf_formula"),
            b"dataValidation" => range("place.dv_sqref", b"sqref"),
            b"formula1" | b"formula2" => return Some("place.dv_formula"),
            b"hyperlink" => {
                range("place.hyperlink_location", b"location");
                range("place.hyperlink_ref", b"ref");
            }
            b"autoFilter" => range("place.autofilter_ref", b"ref"),
            b"pane" => range("place.pane_top_left", b"topLeftCell"),
            b"selection" => {
                range("place.selection_active", b"activeCell");
                range("place.selection_sqref", b"sqref");
            }
            _ => {}
        },
        PartKind::Workbook => {
            if local == b"definedName" && !in_ext {
                let place = match attr(e, b"name").as_deref() {
                    Some("_xlnm.Print_Area") => "place.print_area",
                    Some("_xlnm.Print_Titles") => "place.print_titles",
                    _ => "place.defined_name",
                };
                return Some(place);
            }
        }
        PartKind::Chart => {
            if local == b"f" {
                return Some("place.chart_formula");
            }
        }
        PartKind::Table => match local {
            b"table" if stack.is_empty() => range("place.table_ref", b"ref"),
            b"autoFilter" => range("place.autofilter_ref", b"ref"),
            b"calculatedColumnFormula" | b"totalsRowFormula" => {
                return Some("place.table_formula");
            }
            _ => {}
        },
        PartKind::PivotCache => {
            if local == b"worksheetSource" {
                range("place.pivot_source_ref", b"ref");
                range("place.pivot_source_name", b"name");
            }
        }
        PartKind::Comments => {
            if local == b"comment" {
                range("place.comment_anchor", b"ref");
            }
        }
        PartKind::Drawing => {
            if matches!(
                local,
                b"twoCellAnchor" | b"oneCellAnchor" | b"absoluteAnchor"
            ) {
                add(counts, "place.drawing_anchor", 1);
            }
        }
    }
    None
}

/// Lexes one text: the identity, and for a formula place its spans.
fn lex(place: &'static str, text: &str, counts: &mut Counts) {
    add(counts, place, 1);
    add(counts, "identity.texts_read", 1);
    let spans = match refs::spans(text) {
        Ok(spans) => spans,
        Err(_) => {
            add(counts, "identity.unreadable", 1);
            return;
        }
    };
    let joined: String = spans.iter().map(|s| &text[s.range.clone()]).collect();
    if joined == text {
        add(counts, "identity.texts_equal", 1);
    } else {
        add(counts, "identity.texts_unequal", 1);
    }
    if !FORMULA_PLACES.contains(&place) {
        return;
    }
    let mut calls = BTreeSet::new();
    for span in &spans {
        if let Some(q) = &span.qualifier {
            add(
                counts,
                match q.sheets {
                    Sheets::One => "qualifier.sheet",
                    Sheets::Range => "qualifier.sheet_range",
                    Sheets::NoSheet => "qualifier.no_sheet",
                    Sheets::Deleted => "qualifier.deleted",
                    _ => "qualifier.other",
                },
                1,
            );
            if q.workbook.is_some() {
                add(counts, "qualifier.workbook_index", 1);
            }
            if q.quoted {
                add(counts, "qualifier.quoted", 1);
                let inner = &text.as_bytes()[q.range.start + 1..q.range.end - 1];
                if inner.contains(&b':') && !inner.contains(&b'[') {
                    add(counts, "qualifier.quoted_colon_no_bracket", 1);
                }
            }
        } else if matches!(span.kind, Kind::Reference(_)) {
            add(counts, "qualifier.none", 1);
        }
        match &span.kind {
            Kind::Reference(r) => {
                add(counts, "spans.reference", 1);
                add(
                    counts,
                    match r.form {
                        Form::Cell => "ref.cell",
                        Form::Area => "ref.area",
                        Form::Columns => "ref.columns",
                        Form::Rows => "ref.rows",
                        _ => "ref.other",
                    },
                    1,
                );
                if r.components.iter().any(|c| c.absolute) {
                    add(counts, "ref.dollar", 1);
                }
            }
            Kind::Structured { table } => {
                add(counts, "spans.structured", 1);
                if table.is_some() {
                    add(counts, "spans.structured_with_table", 1);
                }
            }
            Kind::Name => add(counts, "spans.name", 1),
            Kind::Function => {
                add(counts, "spans.function", 1);
                let written = match &span.qualifier {
                    Some(q) => &text[q.range.end + 1..span.range.end],
                    None => &text[span.range.clone()],
                };
                let (listed, prefixed) = functions::listed(written);
                if prefixed {
                    add(counts, "function.prefixed", 1);
                }
                match listed {
                    Some(name) => {
                        add(counts, &format!("function.{name}"), 1);
                        if TEXT_BUILT.contains(&name) {
                            calls.insert(name);
                        }
                    }
                    None => add(counts, "function.other", 1),
                }
            }
            Kind::Text => add(counts, "spans.text", 1),
            _ => add(counts, "spans.other", 1),
        }
    }
    for name in calls {
        add(counts, &format!("calls.{name}"), 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corpus_name_gives_its_id_and_any_other_name_none() {
        assert_eq!(
            corpus_id("0123456789ab.xlsx").as_deref(),
            Some("0123456789ab")
        );
        assert_eq!(
            corpus_id("0123456789ab.xltx").as_deref(),
            Some("0123456789ab")
        );
        assert_eq!(corpus_id("0123456789AB.xlsx"), None);
        assert_eq!(corpus_id("0123456789a.xlsx"), None);
        assert_eq!(corpus_id("0123456789ab.ods"), None);
        assert_eq!(corpus_id("notes.txt"), None);
    }

    #[test]
    fn a_fictional_worksheet_is_counted_by_place_and_form() {
        let sheet = br#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView><pane topLeftCell="B2"/><selection activeCell="C3" sqref="C3"/></sheetView></sheetViews><sheetData><row r="1"><c r="A1"><f>SUM(B1:C1)+Data!$D$4</f></c><c r="A2"><f t="shared" ref="A2:A3" si="0">B2&amp;"x"</f></c><c r="A3"><f t="shared" si="0"/></c><c r="A4"><f>_xlfn.STDEV(A1:A3)+MyMacro(1)+INDIRECT("A1")</f></c></row></sheetData><conditionalFormatting sqref="A1:A4"><cfRule type="expression"><formula>A1&gt;0</formula></cfRule></conditionalFormatting></worksheet>"#;
        let mut counts = Counts::new();
        walk(PartKind::Worksheet, sheet, &mut counts).expect("read");
        let get = |k: &str| counts.get(k).copied().unwrap_or(0);
        assert_eq!(get("formulas.plain"), 2);
        assert_eq!(get("formulas.shared_master"), 1);
        assert_eq!(get("formulas.shared_member"), 1);
        assert_eq!(get("place.cell_formula"), 3);
        assert_eq!(get("place.shared_ref"), 1);
        assert_eq!(get("place.cf_sqref"), 1);
        assert_eq!(get("place.cf_formula"), 1);
        assert_eq!(get("place.pane_top_left"), 1);
        assert_eq!(get("place.selection_active"), 1);
        assert_eq!(get("place.selection_sqref"), 1);
        assert_eq!(get("identity.texts_read"), 9);
        assert_eq!(get("identity.texts_equal"), 9);
        assert_eq!(get("qualifier.sheet"), 1);
        assert_eq!(get("ref.dollar"), 1);
        assert_eq!(get("function.SUM"), 1);
        assert_eq!(get("function.STDEV"), 1);
        assert_eq!(get("function.prefixed"), 1);
        assert_eq!(get("function.other"), 1);
        assert_eq!(get("calls.INDIRECT"), 1);
    }

    #[test]
    fn an_unreadable_text_is_counted_and_not_equal() {
        let mut counts = Counts::new();
        lex("place.cell_formula", "\"open", &mut counts);
        assert_eq!(counts.get("identity.unreadable"), Some(&1));
        assert_eq!(counts.get("identity.texts_equal"), None);
    }
}
