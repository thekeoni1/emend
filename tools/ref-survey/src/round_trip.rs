//! The round trip of `specs/0055-reference-repair-rows-columns.md`,
//! "Acceptance", third bullet, with planning's ruling B 7: for every
//! worksheet of every corpus workbook, one row inserted at row 2 (or one
//! column at column B) with the reference repair on and written, then the
//! same row or column deleted from that output with the repair on and
//! written again. Every cell formula, defined name and rule formula of the
//! second output is compared with the input's.
//!
//! It prints ids, counts and booleans only: per workbook, the sheets
//! tried, refused and written (and of those refused, the ones the same
//! insertion refuses with the repair off), the texts compared and equal, the
//! differences in case alone, those at the grid's edge (ruling E 1) and the
//! other differences, and the groups the
//! two writes unshared. Never a formula's text, a sheet name, a defined
//! name or a file name.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use emend::package::{Package, SheetKind};
use emend::refs::{self, Axis, Kind};
use quick_xml::Reader;
use quick_xml::events::Event;
use zip::ZipArchive;

use crate::{Counts, PartKind, add, attr, content_types, corpus_id, part_kind, read_entry};

const KEYS: &[&str] = &[
    "sheets_tried",
    "sheets_refused",
    "sheets_refused_first",
    "sheets_refused_second",
    "sheets_refused_without_repair",
    "sheets_written",
    "texts_compared",
    "texts_equal",
    "case_only",
    "other_differences",
    "edge_removed",
    "groups_unshared",
    "workbook_unreadable",
];

/// `ref-survey --round-trip <rows|columns> <corpus> [<keep>]`: `keep`, when
/// given, receives each first output as `<id>-<n>.xlsx`, `n` the
/// worksheet's ordinal, for the fidelity harness.
pub fn main(args: &[std::ffi::OsString]) -> ExitCode {
    if args.first().is_some_and(|first| first == "--compare") {
        return compare_main(&args[1..]);
    }
    let (columns, dir, keep) = match args {
        [axis, dir] | [axis, dir, _] => {
            let columns = match axis.to_str() {
                Some("rows") => false,
                Some("columns") => true,
                _ => return usage(),
            };
            (columns, dir, args.get(2).map(PathBuf::from))
        }
        _ => return usage(),
    };
    let Ok(entries) = fs::read_dir(dir) else {
        let _ = writeln!(io::stderr(), "error: the corpus directory cannot be read");
        return ExitCode::from(2);
    };
    let mut books = BTreeMap::new();
    let mut other_files = 0u64;
    for entry in entries {
        let Ok(entry) = entry else {
            let _ = writeln!(io::stderr(), "error: the corpus directory cannot be listed");
            return ExitCode::from(2);
        };
        match entry.file_name().to_str().and_then(corpus_id) {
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
        if book(id, path, columns, keep.as_deref(), &mut counts).is_err() {
            add(&mut counts, "workbook_unreadable", 1);
        }
        for key in KEYS {
            let n = counts.get(*key).copied().unwrap_or(0);
            let _ = writeln!(out, "{id}\trt.{key}\t{n}");
            add(&mut totals, key, n);
        }
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    for key in KEYS {
        let _ = writeln!(out, "total\trt.{key}\t{}", get(key));
    }
    let _ = writeln!(
        out,
        "summary\taxis\t{}",
        if columns { "columns" } else { "rows" }
    );
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let whole = !books.is_empty()
        && get("other_differences") == 0
        && get("texts_compared") > 0
        && get("sheets_tried") == get("sheets_written") + get("sheets_refused")
        && get("workbook_unreadable") == 0;
    let _ = writeln!(
        out,
        "summary\tround_trip_whole\t{}",
        if whole { "yes" } else { "no" }
    );
    if whole {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// `ref-survey --round-trip --compare <rows|columns> <input> <second>`: the
/// comparison alone, of two given workbooks, for the driver's controls.
fn compare_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [axis, input, second] = args else {
        return usage();
    };
    let columns = match axis.to_str() {
        Some("rows") => false,
        Some("columns") => true,
        _ => return usage(),
    };
    let (Ok(input), Ok(second)) = (fs::read(input), fs::read(second)) else {
        let _ = writeln!(io::stderr(), "error: a workbook cannot be read");
        return ExitCode::from(2);
    };
    let (Ok(before), Ok(after)) = (texts(&input), texts(&second)) else {
        let _ = writeln!(io::stderr(), "error: a workbook cannot be read");
        return ExitCode::from(2);
    };
    let mut counts = Counts::new();
    compare(&before, &after, columns, &mut counts);
    let mut out = io::stdout().lock();
    for key in [
        "texts_compared",
        "texts_equal",
        "case_only",
        "other_differences",
        "edge_removed",
    ] {
        let _ = writeln!(
            out,
            "compare\trt.{key}\t{}",
            counts.get(key).copied().unwrap_or(0)
        );
    }
    ExitCode::SUCCESS
}

fn usage() -> ExitCode {
    let _ = writeln!(
        io::stderr(),
        "error: usage: ref-survey --round-trip <rows|columns> <corpus directory> [<keep directory>] | --round-trip --compare <rows|columns> <input> <second>"
    );
    ExitCode::from(2)
}

/// One workbook: every worksheet through the round trip.
fn book(
    id: &str,
    path: &Path,
    columns: bool,
    keep: Option<&Path>,
    counts: &mut Counts,
) -> Result<(), ()> {
    let input = fs::read(path).map_err(|_| ())?;
    let parts: Vec<Vec<u8>> = {
        let mut package = Package::open(Cursor::new(input.clone())).map_err(|_| ())?;
        let workbook = package.workbook().map_err(|_| ())?;
        workbook
            .sheets
            .iter()
            .filter(|sheet| sheet.kind == SheetKind::Worksheet)
            .map(|sheet| sheet.part.clone())
            .collect()
    };
    let before = texts(&input)?;
    for (n, part) in parts.iter().enumerate() {
        add(counts, "sheets_tried", 1);
        let Some((first, unshared)) = shifted(&input, part, columns, true) else {
            add(counts, "sheets_refused", 1);
            add(counts, "sheets_refused_first", 1);
            if plain_refused(&input, part, columns) {
                add(counts, "sheets_refused_without_repair", 1);
            }
            continue;
        };
        if let Some(keep) = keep {
            fs::write(keep.join(format!("{id}-{n}.xlsx")), &first).map_err(|_| ())?;
        }
        let Some((second, again)) = shifted(&first, part, columns, false) else {
            add(counts, "sheets_refused", 1);
            add(counts, "sheets_refused_second", 1);
            continue;
        };
        add(counts, "sheets_written", 1);
        add(counts, "groups_unshared", unshared + again);
        let after = texts(&second)?;
        compare(&before, &after, columns, counts);
    }
    Ok(())
}

/// One write with the repair on: one row or column inserted (`insert`) or
/// deleted at 2 in `part`. `None` when the write refuses.
pub(crate) fn shifted(
    input: &[u8],
    part: &[u8],
    columns: bool,
    insert: bool,
) -> Option<(Vec<u8>, u64)> {
    let mut package = Package::open(Cursor::new(input.to_vec())).ok()?;
    package.set_reference_repair(true);
    let recorded = match (columns, insert) {
        (false, true) => package.insert_rows(part, 2, 1),
        (false, false) => package.delete_rows(part, 2, 1),
        (true, true) => package.insert_columns(part, 2, 1),
        (true, false) => package.delete_columns(part, 2, 1),
    };
    recorded.ok()?;
    let mut out = Vec::new();
    let report = package.write_to_reporting(&mut out).ok()?;
    Some((out, report.groups_unshared))
}

/// Whether the same insertion with the repair off is refused too.
fn plain_refused(input: &[u8], part: &[u8], columns: bool) -> bool {
    let Ok(mut package) = Package::open(Cursor::new(input.to_vec())) else {
        return true;
    };
    let recorded = if columns {
        package.insert_columns(part, 2, 1)
    } else {
        package.insert_rows(part, 2, 1)
    };
    recorded.is_err() || package.write_to(io::sink()).is_err()
}

/// A workbook's texts by place: `(part, kind, key)` to text, a cell's key its
/// reference, a rule's and a name's their ordinal.
pub(crate) type Texts = BTreeMap<(String, u8, String), String>;

/// A shared formula's `si` and whether it is the master.
type Group = Option<(String, bool)>;

pub(crate) const CELL: u8 = 0;
pub(crate) const RULE: u8 = 1;
pub(crate) const NAME: u8 = 2;

/// The input's texts against the second output's. A text that differs and
/// whose input holds a reference at the grid's last row (`columns` false)
/// or column on the axis, which the insertion pushes off the grid, counts
/// under `edge_removed` and not as another difference (planning's ruling
/// E 1).
fn compare(before: &Texts, after: &Texts, columns: bool, counts: &mut Counts) {
    for (key, text) in before {
        add(counts, "texts_compared", 1);
        match after.get(key) {
            Some(other) if other == text => add(counts, "texts_equal", 1),
            Some(other) if other.eq_ignore_ascii_case(text) => add(counts, "case_only", 1),
            Some(_) if at_edge(text, columns) => add(counts, "edge_removed", 1),
            _ => add(counts, "other_differences", 1),
        }
    }
    // A text the second output holds that the input did not.
    let extra = after
        .keys()
        .filter(|key| !before.contains_key(*key))
        .count();
    add(counts, "other_differences", extra as u64);
}

/// Whether `text` holds a reference with a row (or column) at the grid's
/// last.
fn at_edge(text: &str, columns: bool) -> bool {
    let (axis, limit) = if columns {
        (Axis::Column, 16_384)
    } else {
        (Axis::Row, 1_048_576)
    };
    refs::spans(text).is_ok_and(|spans| {
        spans.iter().any(|span| match &span.kind {
            Kind::Reference(reference) => reference
                .components
                .iter()
                .any(|c| c.axis == axis && c.index == limit),
            _ => false,
        })
    })
}

/// Every cell formula (shared members expanded from their master), rule
/// formula and defined name of a workbook.
pub(crate) fn texts(data: &[u8]) -> Result<Texts, ()> {
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(|_| ())?;
    let types = read_entry(&mut zip, "[Content_Types].xml")?;
    let (defaults, overrides) = content_types(&types)?;
    let names: Vec<String> = zip.file_names().map(str::to_string).collect();
    let mut out = Texts::new();
    for name in names {
        let part = format!("/{name}").to_ascii_lowercase();
        let content_type = overrides.get(&part).or_else(|| {
            let ext = part.rsplit_once('.').map(|(_, e)| e)?;
            defaults.get(ext)
        });
        let kind = content_type.and_then(|t| part_kind(t));
        if !matches!(kind, Some(PartKind::Worksheet | PartKind::Workbook)) {
            continue;
        }
        let bytes = read_entry(&mut zip, &name)?;
        read_part(&name, &bytes, &mut out)?;
    }
    Ok(out)
}

/// A cell's `(row, column)` from its `r`.
pub(crate) fn cell_of(reference: &str) -> Option<(i64, i64)> {
    let split = reference.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = reference.split_at(split);
    let mut col = 0i64;
    for b in letters.bytes() {
        if !b.is_ascii_alphabetic() {
            return None;
        }
        col = col * 26 + i64::from(b.to_ascii_uppercase() - b'A' + 1);
    }
    Some((digits.parse().ok()?, col))
}

/// One part's texts. In a worksheet: `<c><f>` and the rules' formulas,
/// outside `extLst`; in the workbook: the root's defined names.
fn read_part(name: &str, data: &[u8], out: &mut Texts) -> Result<(), ()> {
    let mut reader = Reader::from_reader(data);
    let mut buf = Vec::new();
    let mut stack: Vec<Vec<u8>> = Vec::new();
    let mut cell: Option<String> = None;
    // The element whose text is captured: its depth, kind, key, and for a
    // shared formula its `si` and whether it is the master.
    let mut capture: Option<(usize, u8, String, Group, String)> = None;
    let mut rules = 0u64;
    let mut names = 0u64;
    let mut masters: BTreeMap<String, ((i64, i64), String)> = BTreeMap::new();
    let mut members: Vec<(String, String)> = Vec::new();
    loop {
        let event = reader.read_event_into(&mut buf).map_err(|_| ())?;
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                let local = e.local_name().as_ref().as_bytes().to_vec();
                let parent = stack.last().map(Vec::as_slice);
                let in_ext = stack.iter().any(|n| n == b"extLst");
                let mut place: Option<(u8, String, Group)> = None;
                if local == b"c" && !in_ext {
                    cell = attr(e, b"r");
                } else if local == b"f" && parent == Some(b"c") && !in_ext {
                    let shared = attr(e, b"t").as_deref() == Some("shared");
                    let group = attr(e, b"si").filter(|_| shared);
                    let master = attr(e, b"ref").is_some();
                    if let Some(r) = cell.clone() {
                        place = Some((CELL, r, group.map(|si| (si, master))));
                    }
                } else if !in_ext
                    && (local == b"formula" && parent == Some(b"cfRule")
                        || (local == b"formula1" || local == b"formula2")
                            && parent == Some(b"dataValidation"))
                {
                    place = Some((RULE, format!("{rules}"), None));
                    rules += 1;
                } else if local == b"definedName"
                    && parent == Some(b"definedNames")
                    && stack.len() == 2
                {
                    place = Some((NAME, format!("{names}"), None));
                    names += 1;
                }
                match (place, empty) {
                    (Some((kind, key, group)), false) => {
                        stack.push(local);
                        capture = Some((stack.len(), kind, key, group, String::new()));
                    }
                    (Some((CELL, key, Some((si, false)))), true) => members.push((key, si)),
                    (Some((kind, key, _)), true) => {
                        out.insert((name.to_string(), kind, key), String::new());
                    }
                    (None, false) => stack.push(local),
                    (None, true) => {}
                }
            }
            Event::Text(ref t) => {
                if let Some(c) = capture.as_mut() {
                    c.4.push_str(t.as_ref());
                }
            }
            Event::GeneralRef(ref r) => {
                if let Some(c) = capture.as_mut() {
                    c.4.push('&');
                    c.4.push_str(r.as_ref());
                    c.4.push(';');
                }
            }
            Event::CData(ref t) => {
                if let Some(c) = capture.as_mut() {
                    c.4.push_str(&AsRef::<str>::as_ref(t).replace('&', "&amp;"));
                }
            }
            Event::End(_) => {
                if let Some((depth, kind, key, group, raw)) = capture.take() {
                    if depth == stack.len() {
                        let text = quick_xml::escape::unescape(&raw)
                            .map_err(|_| ())?
                            .into_owned();
                        match group {
                            Some((si, false)) if text.is_empty() => members.push((key, si)),
                            Some((si, true)) => {
                                if let Some(at) = cell_of(&key) {
                                    masters.insert(si, (at, text.clone()));
                                }
                                out.insert((name.to_string(), kind, key), text);
                            }
                            _ => {
                                out.insert((name.to_string(), kind, key), text);
                            }
                        }
                    } else {
                        capture = Some((depth, kind, key, group, raw));
                    }
                }
                if stack.last().map(Vec::as_slice) == Some(b"c") {
                    cell = None;
                }
                stack.pop();
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    for (key, si) in members {
        let text = match (masters.get(&si), cell_of(&key)) {
            (Some(((row, col), master)), Some((r, c))) => {
                translated(master, r - row, c - col).unwrap_or_else(|| "\u{0}untranslatable".into())
            }
            _ => "\u{0}no master".into(),
        };
        out.insert((name.to_string(), CELL, key), text);
    }
    Ok(())
}

/// A formula's text moved by `(dr, dc)`: each relative row or column of each
/// reference moved, the rest as written; `None` when it cannot be read or
/// leaves the grid.
pub(crate) fn translated(text: &str, dr: i64, dc: i64) -> Option<String> {
    let spans = refs::spans(text).ok()?;
    let mut out = String::with_capacity(text.len());
    let mut at = 0usize;
    for span in &spans {
        let Kind::Reference(reference) = &span.kind else {
            continue;
        };
        for component in &reference.components {
            if component.absolute {
                continue;
            }
            let limit = match component.axis {
                Axis::Row => 1_048_576,
                _ => 16_384,
            };
            let moved =
                i64::from(component.index) + if component.axis == Axis::Row { dr } else { dc };
            if !(1..=limit).contains(&moved) {
                return None;
            }
            let written = if component.axis == Axis::Row {
                moved.to_string()
            } else {
                letters(moved)
            };
            out.push_str(&text[at..component.range.start]);
            out.push_str(&written);
            at = component.range.end;
        }
    }
    out.push_str(&text[at..]);
    Some(out)
}

pub(crate) fn letters(mut n: i64) -> String {
    let mut out = Vec::new();
    while n > 0 {
        let d = (n - 1) % 26;
        out.push(b'A' + d as u8);
        n = (n - 1) / 26;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}
