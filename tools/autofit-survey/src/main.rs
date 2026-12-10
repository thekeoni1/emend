//! autofit-survey: what the autofit of `specs/0057-autofit.md` would meet in
//! a corpus, counted (P1, "the corpus survey").
//!
//! It reads every file of the directory named `<id>.xlsx`, `<id>.xlsm` or
//! `<id>.xltx`, `<id>` twelve lower-case hexadecimal digits, in the order of
//! the ids, and counts any other file without naming it. For each workbook
//! it reads the styles part, the shared strings part and every worksheet the
//! content types name, and counts:
//!
//! - fonts: each `<font>` of `<fonts>`, the default font (the one the first
//!   `<cellStyleXfs>` format names, font 0 when it names none) and the font
//!   of each value cell, by the class of its name (below), with the default
//!   font's size and the bold value cells, and per workbook the number of
//!   distinct names of class `other` (`font.defined.other_distinct`, names
//!   compared without regard to ASCII case; the names are not printed);
//! - number formats: each custom `<numFmt>` by class and flags (below), and
//!   each number cell by its format: a built-in id as its id, a custom one
//!   by its class;
//! - columns: `<col>` elements, those with a width, those with
//!   `bestFit="1"` and a width (elements, columns covered, with
//!   `customWidth`, columns holding a value cell), and the value cells in
//!   those columns by the class of their font's name
//!   (`cols.bestfit_width.cells.font.<class>`; `no_style` for a cell whose
//!   style index is past `<cellXfs>`);
//! - cells: value cells by type, formulas, formulas with no cached value,
//!   value cells wrapped, rotated, indented, inside a merge across more than
//!   one column, and with a style index past `<cellXfs>`;
//! - characters of each string cell's text (shared, inline, or a formula's
//!   cached string), after `_xHHHH_` escapes are decoded: in the width table
//!   (U+0020 to U+007E, U+00A0 to U+00FF), line feeds, carriage returns,
//!   East Asian wide (`WIDE`, below) and other.
//!
//! It prints ids, counts and booleans, and the names of built-in format ids
//! and font sizes as numbers. A font's name prints only when it is one of
//! the fixed list `FONT_NAMES` (compared without regard to ASCII case); any other name counts as `other`, and a font with
//! no name as `none`. A custom number format's code is never printed. No
//! cell text, sheet name, part name or file name is printed.
//!
//! # A custom format code's class
//!
//! The code is read once, left to right. Text in double quotes and the
//! character after `\` are literals (flag `literal`); the character after
//! `_` or `*` is padding (flag `padding`); text in `[...]` is a bracket
//! (flag `bracket`), and a bracket holding only `h`, `m` or `s` letters is
//! an elapsed time. What remains is the code's bare text; its `;` separate
//! sections (flag `sections` when there is more than one). The class is the
//! first that holds, over the bare text in ASCII lower case:
//!
//! 1. `general`: it is `general` alone (no other bare character but
//!    spaces, and no literal, padding or bracket); `general_mixed`: it
//!    contains `general` with anything else;
//! 2. `datetime`: it contains any of `y m d h s`, or `am/pm` or `a/p`, or
//!    the code holds an elapsed time bracket;
//! 3. `scientific`: it contains `e+` or `e-`;
//! 4. `percent`: it contains `%`;
//! 5. `fraction`: it contains `/`;
//! 6. `text`: it contains `@` and none of `0 # ?`;
//! 7. `fixed`: every character is one of `0 # ? , . ;`, one of the signs
//!    `$ - + ( ) : ! ^ & ' ~ { } < > =`, a space, or the euro, pound or yen
//!    sign (`specs/0057-autofit.md`, ruling F 2), and at least one of
//!    `0 # ?` is present;
//! 8. `other`: anything else.
//!
//! Each code, and each number cell in a custom format, is also counted by
//! its class and the set of its flags joined by `+` (`none` for no flag),
//! as `...<class>.flags.<set>`.
//!
//! # East Asian wide
//!
//! A character is wide when it lies in one of the ranges of `WIDE`: Hangul
//! Jamo, the CJK radicals to CJK symbols and punctuation, Hiragana to the CJK
//! compatibility block, CJK extension A, the CJK unified ideographs, Yi,
//! Hangul syllables, the CJK compatibility ideographs, the CJK compatibility
//! forms, the fullwidth forms and fullwidth signs, and the supplementary
//! ideographic planes 2 and 3.
//!
//! Output: one line per count, `<id>\t<key>\t<count>`, for each count of a
//! workbook that is not 0, then `total\t<key>\t<count>` for every key the
//! tool knows, 0 included, then the summary lines. Exit status 0 when every
//! workbook was read; 1 when not; 2 on a usage or directory error.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Seek, Write};
use std::path::Path;
use std::process::ExitCode;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use zip::ZipArchive;

const USAGE: &str = "usage: autofit-survey <corpus directory>";

/// The font names that print, in the spelling printed: a fixed list of
/// public names (`specs/0057-autofit.md`, ruling A 5), with the three of
/// ruling C that P2 adds: Times, Courier and Bitstream Vera Sans.
const FONT_NAMES: [&str; 29] = [
    "Calibri",
    "Carlito",
    "Arial",
    "Helvetica",
    "Liberation Sans",
    "Times New Roman",
    "Liberation Serif",
    "Courier New",
    "Liberation Mono",
    "Verdana",
    "Tahoma",
    "Aptos",
    "Aptos Narrow",
    "Calibri Light",
    "Cambria",
    "Segoe UI",
    "Arial Narrow",
    "Georgia",
    "Trebuchet MS",
    "Century Gothic",
    "MS Sans Serif",
    "DejaVu Sans",
    "Noto Sans",
    "Open Sans",
    "Roboto",
    "Helvetica Neue",
    "Times",
    "Courier",
    "Bitstream Vera Sans",
];

/// The East Asian wide ranges, inclusive.
const WIDE: [(u32, u32); 13] = [
    (0x1100, 0x115F),
    (0x2E80, 0x303E),
    (0x3041, 0x33FF),
    (0x3400, 0x4DBF),
    (0x4E00, 0x9FFF),
    (0xA000, 0xA4CF),
    (0xAC00, 0xD7A3),
    (0xF900, 0xFAFF),
    (0xFE30, 0xFE4F),
    (0xFF00, 0xFF60),
    (0xFFE0, 0xFFE6),
    (0x20000, 0x2FFFD),
    (0x30000, 0x3FFFD),
];

/// The custom format classes, in the order they are tried.
const CLASSES: [&str; 9] = [
    "general",
    "general_mixed",
    "datetime",
    "scientific",
    "percent",
    "fraction",
    "text",
    "fixed",
    "other",
];

/// The custom format flags.
const FLAGS: [&str; 4] = ["literal", "padding", "bracket", "sections"];

/// The keys printed in the totals whatever their count.
const KEYS: &[&str] = &[
    "workbook.read",
    "workbook.unreadable",
    "workbook.no_styles",
    "workbook.no_shared_strings",
    "sheets",
    "cols.elements",
    "cols.with_width",
    "cols.bestfit_width",
    "cols.bestfit_width.columns",
    "cols.bestfit_width.custom_width",
    "cols.bestfit_width.columns_with_cells",
    "cells.value",
    "cells.styled_empty",
    "cells.type.n",
    "cells.type.s",
    "cells.type.inlineStr",
    "cells.type.str",
    "cells.type.b",
    "cells.type.e",
    "cells.type.d",
    "cells.type.unknown",
    "cells.formula",
    "cells.formula.no_cache",
    "cells.wrapped",
    "cells.rotated",
    "cells.indented",
    "cells.merged_across",
    "cells.style_unreadable",
    "cells.shared_index_unreadable",
    "cells.font.bold",
    "cells.string.rich",
    "cells.string.multiline",
    "merges",
    "merges.across_columns",
    "numfmt.custom.defined",
    "font.defined.other_distinct",
    "numfmt.id_unreadable",
    "cells.number.fmt.missing",
    "sst.items",
    "sst.rich",
    "chars.in_table",
    "chars.line_feed",
    "chars.carriage_return",
    "chars.wide",
    "chars.other_outside",
    "chars.x_escape",
];

type Counts = BTreeMap<String, u64>;

fn add(counts: &mut Counts, key: &str, n: u64) {
    *counts.entry(key.to_string()).or_insert(0) += n;
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [dir] = args.as_slice() else {
        let _ = writeln!(io::stderr(), "error: {USAGE}");
        return ExitCode::from(2);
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
        match survey(path, &mut counts) {
            Ok(()) => add(&mut counts, "workbook.read", 1),
            Err(()) => {
                // A workbook that fails part way counts nothing but the
                // failure, so no partial count is taken for a whole one.
                counts.clear();
                add(&mut counts, "workbook.unreadable", 1);
            }
        }
        for (key, n) in &counts {
            if *n != 0 {
                let _ = writeln!(out, "{id}\t{key}\t{n}");
            }
            add(&mut totals, key, *n);
        }
    }
    let mut keys: BTreeSet<String> = totals.keys().cloned().collect();
    for key in KEYS {
        keys.insert((*key).to_string());
    }
    for class in CLASSES {
        keys.insert(format!("numfmt.custom.class.{class}"));
        keys.insert(format!("cells.number.fmt.custom.{class}"));
    }
    for flag in FLAGS {
        keys.insert(format!("numfmt.custom.flag.{flag}"));
    }
    for name in FONT_NAMES.iter().chain(&["other", "none"]) {
        keys.insert(format!("cols.bestfit_width.cells.font.{name}"));
        keys.insert(format!("font.defined.{name}"));
        keys.insert(format!("font.default.{name}"));
        keys.insert(format!("cells.font.{name}"));
    }
    for key in &keys {
        let n = totals.get(key).copied().unwrap_or(0);
        let _ = writeln!(out, "total\t{key}\t{n}");
    }
    let unreadable = totals.get("workbook.unreadable").copied().unwrap_or(0);
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let whole = unreadable == 0 && !books.is_empty();
    let _ = writeln!(
        out,
        "summary\tall_read\t{}",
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

/// The class of a font's name: its printed spelling when it is one of
/// `FONT_NAMES`, `other` for any other name, `none` for no name.
fn font_class(name: Option<&str>) -> &'static str {
    match name {
        None => "none",
        Some(name) => FONT_NAMES
            .iter()
            .find(|known| known.eq_ignore_ascii_case(name))
            .copied()
            .unwrap_or("other"),
    }
}

/// A font size as printed: digits and at most one `.`, at most six
/// characters; anything else is `other`.
fn size_key(size: Option<&str>) -> String {
    match size {
        None => "none".to_string(),
        Some(s)
            if !s.is_empty()
                && s.len() <= 6
                && s.bytes().all(|b| b.is_ascii_digit() || b == b'.')
                && s.bytes().filter(|&b| b == b'.').count() <= 1 =>
        {
            s.to_string()
        }
        Some(_) => "other".to_string(),
    }
}

/// A custom format code's class and flags (the module's documentation).
fn classify(code: &str) -> (&'static str, Vec<&'static str>) {
    let mut bare = String::new();
    let (mut literal, mut padding, mut bracket, mut elapsed) = (false, false, false, false);
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                literal = true;
                for d in chars.by_ref() {
                    if d == '"' {
                        break;
                    }
                }
            }
            '\\' => {
                literal = true;
                chars.next();
            }
            '_' | '*' => {
                padding = true;
                chars.next();
            }
            '[' => {
                bracket = true;
                let mut inner = String::new();
                for d in chars.by_ref() {
                    if d == ']' {
                        break;
                    }
                    inner.push(d);
                }
                let lower = inner.to_ascii_lowercase();
                if !lower.is_empty() && lower.bytes().all(|b| matches!(b, b'h' | b'm' | b's')) {
                    elapsed = true;
                }
            }
            _ => bare.push(c.to_ascii_lowercase()),
        }
    }
    let sections = bare.matches(';').count() > 0;
    let digits = bare.contains(['0', '#', '?']);
    let class = if bare.contains("general") {
        if bare.trim() == "general" && !literal && !padding && !bracket {
            "general"
        } else {
            "general_mixed"
        }
    } else if elapsed
        || bare.contains(['y', 'm', 'd', 'h', 's'])
        || bare.contains("am/pm")
        || bare.contains("a/p")
    {
        "datetime"
    } else if bare.contains("e+") || bare.contains("e-") {
        "scientific"
    } else if bare.contains('%') {
        "percent"
    } else if bare.contains('/') {
        "fraction"
    } else if bare.contains('@') && !digits {
        "text"
    } else if digits
        && bare.chars().all(|c| {
            matches!(
                c,
                '0' | '#'
                    | '?'
                    | ','
                    | '.'
                    | ';'
                    | '$'
                    | '-'
                    | '+'
                    | '('
                    | ')'
                    | ':'
                    | '!'
                    | '^'
                    | '&'
                    | '\''
                    | '~'
                    | '{'
                    | '}'
                    | '<'
                    | '>'
                    | '='
                    | ' '
                    | '\u{20ac}'
                    | '\u{a3}'
                    | '\u{a5}'
            )
        })
    {
        "fixed"
    } else {
        "other"
    };
    let mut flags = Vec::new();
    for (on, flag) in [
        (literal, "literal"),
        (padding, "padding"),
        (bracket, "bracket"),
        (sections, "sections"),
    ] {
        if on {
            flags.push(flag);
        }
    }
    (class, flags)
}

/// A set of flags as printed: joined by `+`, `none` when empty.
fn flag_set(flags: &[&str]) -> String {
    if flags.is_empty() {
        "none".to_string()
    } else {
        flags.join("+")
    }
}

/// Whether a character lies in the width table.
fn in_table(c: char) -> bool {
    matches!(c as u32, 0x20..=0x7E | 0xA0..=0xFF)
}

/// Whether a character is East Asian wide (`WIDE`).
fn is_wide(c: char) -> bool {
    let c = c as u32;
    WIDE.iter().any(|&(lo, hi)| (lo..=hi).contains(&c))
}

/// A string's text with each `_xHHHH_` escape decoded, and the number of
/// escapes decoded.
fn decode_x(text: &str) -> (String, u64) {
    let mut out = String::with_capacity(text.len());
    let mut n = 0;
    let mut rest = text;
    while let Some(at) = rest.find("_x") {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let hex = tail.get(2..6);
        let decoded = hex
            .filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))
            .filter(|_| tail.as_bytes().get(6) == Some(&b'_'))
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .and_then(char::from_u32);
        match decoded {
            Some(c) => {
                out.push(c);
                n += 1;
                rest = &tail[7..];
            }
            None => {
                out.push_str("_x");
                rest = &tail[2..];
            }
        }
    }
    out.push_str(rest);
    (out, n)
}

/// Counts a string cell's characters.
fn count_text(text: &str, counts: &mut Counts) {
    let (text, escapes) = decode_x(text);
    add(counts, "chars.x_escape", escapes);
    let (mut table, mut lf, mut cr, mut wide, mut other) = (0, 0, 0, 0, 0);
    for c in text.chars() {
        if in_table(c) {
            table += 1;
        } else if c == '\n' {
            lf += 1;
        } else if c == '\r' {
            cr += 1;
        } else if is_wide(c) {
            wide += 1;
        } else {
            other += 1;
        }
    }
    add(counts, "chars.in_table", table);
    add(counts, "chars.line_feed", lf);
    add(counts, "chars.carriage_return", cr);
    add(counts, "chars.wide", wide);
    add(counts, "chars.other_outside", other);
    if lf > 0 {
        add(counts, "cells.string.multiline", 1);
    }
}

/// A column's number from its letters, `A` = 1; `None` past `XFD` or for
/// anything that is not letters.
fn column_number(letters: &str) -> Option<u32> {
    if letters.is_empty() || letters.len() > 3 {
        return None;
    }
    let mut n = 0u32;
    for b in letters.bytes() {
        if !b.is_ascii_alphabetic() {
            return None;
        }
        n = n * 26 + u32::from(b.to_ascii_uppercase() - b'A' + 1);
    }
    (n <= 16384).then_some(n)
}

/// A cell reference's column and row.
fn cell_ref(text: &str) -> Option<(u32, u32)> {
    let split = text.find(|c: char| c.is_ascii_digit())?;
    let col = column_number(&text[..split])?;
    let row = text[split..].parse().ok()?;
    Some((col, row))
}

/// One `<cellXfs>` format, as the survey needs it.
#[derive(Default, Clone)]
struct Xf {
    num_fmt: Option<u32>,
    font: u32,
    wrap: bool,
    rotated: bool,
    indented: bool,
}

/// One `<font>` of `<fonts>`.
#[derive(Default, Clone)]
struct FontInfo {
    name: Option<String>,
    size: Option<String>,
    bold: bool,
}

/// What the survey reads of the styles part.
#[derive(Default)]
struct Styles {
    fonts: Vec<FontInfo>,
    cell_xfs: Vec<Xf>,
    style_xf0_font: Option<u32>,
    style_xfs_seen: bool,
    /// The custom formats' classes by id.
    custom: BTreeMap<u32, (&'static str, String)>,
}

fn survey(path: &Path, counts: &mut Counts) -> Result<(), ()> {
    let file = File::open(path).map_err(|_| ())?;
    let mut zip = ZipArchive::new(BufReader::new(file)).map_err(|_| ())?;
    let types = read_entry(&mut zip, "[Content_Types].xml")?;
    let (defaults, overrides) = content_types(&types)?;
    let names: Vec<String> = zip.file_names().map(str::to_string).collect();
    let mut sheets = Vec::new();
    let mut styles_part = None;
    let mut sst_part = None;
    for name in names {
        let part = format!("/{name}").to_ascii_lowercase();
        let content_type = overrides.get(&part).or_else(|| {
            let ext = part.rsplit_once('.').map(|(_, e)| e)?;
            defaults.get(ext)
        });
        let Some(t) = content_type.map(|t| t.to_ascii_lowercase()) else {
            continue;
        };
        if t.ends_with("spreadsheetml.worksheet+xml") {
            sheets.push(name);
        } else if t.ends_with("spreadsheetml.styles+xml") {
            styles_part = Some(name);
        } else if t.ends_with("spreadsheetml.sharedstrings+xml") {
            sst_part = Some(name);
        }
    }
    let styles = match styles_part {
        Some(name) => read_styles(&read_entry(&mut zip, &name)?, counts)?,
        None => {
            add(counts, "workbook.no_styles", 1);
            Styles::default()
        }
    };
    let default_font = styles
        .style_xf0_font
        .or(if styles.style_xfs_seen || !styles.fonts.is_empty() {
            Some(0)
        } else {
            None
        })
        .and_then(|i| styles.fonts.get(i as usize));
    if let Some(font) = default_font {
        add(
            counts,
            &format!("font.default.{}", font_class(font.name.as_deref())),
            1,
        );
        add(
            counts,
            &format!("font.default.size.{}", size_key(font.size.as_deref())),
            1,
        );
    }
    let sst = match sst_part {
        Some(name) => read_sst(&read_entry(&mut zip, &name)?, counts)?,
        None => {
            add(counts, "workbook.no_shared_strings", 1);
            Vec::new()
        }
    };
    for name in sheets {
        add(counts, "sheets", 1);
        let data = read_entry(&mut zip, &name)?;
        read_sheet(&data, &styles, &sst, counts)?;
    }
    Ok(())
}

fn read_entry<R: Read + Seek>(zip: &mut ZipArchive<R>, name: &str) -> Result<Vec<u8>, ()> {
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
            a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .ok()
                .map(|v| v.into_owned())
        })
}

/// Whether an attribute is a true boolean (`1` or `true`).
fn attr_true(e: &BytesStart<'_>, local: &[u8]) -> bool {
    matches!(attr(e, local).as_deref(), Some("1" | "true"))
}

fn read_styles(data: &[u8], counts: &mut Counts) -> Result<Styles, ()> {
    let mut styles = Styles::default();
    let mut reader = Reader::from_reader(data);
    let mut buf = Vec::new();
    let mut stack: Vec<Vec<u8>> = Vec::new();
    loop {
        let event = reader.read_event_into(&mut buf).map_err(|_| ())?;
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                let local = e.local_name().as_ref().as_bytes().to_vec();
                let parent = stack.last().map(Vec::as_slice);
                let grand = stack.len().checked_sub(2).map(|i| stack[i].as_slice());
                match (grand, parent, local.as_slice()) {
                    (_, Some(b"fonts"), b"font") => styles.fonts.push(FontInfo::default()),
                    (Some(b"fonts"), Some(b"font"), b"name") => {
                        if let Some(f) = styles.fonts.last_mut() {
                            f.name = attr(e, b"val");
                        }
                    }
                    (Some(b"fonts"), Some(b"font"), b"sz") => {
                        if let Some(f) = styles.fonts.last_mut() {
                            f.size = attr(e, b"val");
                        }
                    }
                    (Some(b"fonts"), Some(b"font"), b"b") => {
                        if let Some(f) = styles.fonts.last_mut() {
                            // `<b/>` is bold; `val` may turn it off.
                            f.bold = !matches!(attr(e, b"val").as_deref(), Some("0" | "false"));
                        }
                    }
                    (_, Some(b"numFmts"), b"numFmt") => {
                        add(counts, "numfmt.custom.defined", 1);
                        let id = attr(e, b"numFmtId").and_then(|v| v.parse::<u32>().ok());
                        let code = attr(e, b"formatCode").unwrap_or_default();
                        let (class, flags) = classify(&code);
                        add(counts, &format!("numfmt.custom.class.{class}"), 1);
                        let set = flag_set(&flags);
                        add(
                            counts,
                            &format!("numfmt.custom.class.{class}.flags.{set}"),
                            1,
                        );
                        for flag in flags {
                            add(counts, &format!("numfmt.custom.flag.{flag}"), 1);
                        }
                        match id {
                            Some(id) => {
                                styles.custom.insert(id, (class, set));
                            }
                            None => add(counts, "numfmt.id_unreadable", 1),
                        }
                    }
                    (_, Some(b"cellXfs"), b"xf") => {
                        let num_fmt = match attr(e, b"numFmtId") {
                            None => Some(0),
                            Some(v) => v.parse().ok(),
                        };
                        if num_fmt.is_none() {
                            add(counts, "numfmt.id_unreadable", 1);
                        }
                        let font = attr(e, b"fontId").and_then(|v| v.parse().ok()).unwrap_or(0);
                        styles.cell_xfs.push(Xf {
                            num_fmt,
                            font,
                            ..Xf::default()
                        });
                    }
                    (Some(b"cellXfs"), Some(b"xf"), b"alignment") => {
                        if let Some(xf) = styles.cell_xfs.last_mut() {
                            xf.wrap = attr_true(e, b"wrapText");
                            xf.rotated =
                                attr(e, b"textRotation").is_some_and(|v| v.parse::<i64>() != Ok(0));
                            xf.indented =
                                attr(e, b"indent").is_some_and(|v| v.parse::<i64>() != Ok(0));
                        }
                    }
                    (_, Some(b"cellStyleXfs"), b"xf") if !styles.style_xfs_seen => {
                        styles.style_xfs_seen = true;
                        styles.style_xf0_font = attr(e, b"fontId").and_then(|v| v.parse().ok());
                    }
                    _ => {}
                }
                if !empty {
                    stack.push(local);
                }
            }
            Event::End(_) => {
                stack.pop();
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    let mut other_names = BTreeSet::new();
    for font in &styles.fonts {
        let class = font_class(font.name.as_deref());
        add(counts, &format!("font.defined.{class}"), 1);
        if class == "other"
            && let Some(name) = &font.name
        {
            other_names.insert(name.to_ascii_lowercase());
        }
    }
    add(
        counts,
        "font.defined.other_distinct",
        other_names.len() as u64,
    );
    Ok(styles)
}

/// One shared string: its text (phonetic runs left out) and whether it has
/// rich text runs.
struct SharedString {
    text: String,
    rich: bool,
}

/// Collects the raw text of `<t>` elements between events, then unescapes
/// it.
#[derive(Default)]
struct TextBuf {
    raw: String,
}

impl TextBuf {
    fn push_event(&mut self, event: &Event<'_>) {
        match event {
            Event::Text(t) => self.raw.push_str(t.as_ref()),
            Event::CData(t) => self.raw.push_str(
                &AsRef::<str>::as_ref(t)
                    .replace('&', "&amp;")
                    .replace('<', "&lt;"),
            ),
            Event::GeneralRef(r) => {
                self.raw.push('&');
                self.raw.push_str(r.as_ref());
                self.raw.push(';');
            }
            _ => {}
        }
    }

    fn take(&mut self) -> Result<String, ()> {
        let raw = std::mem::take(&mut self.raw);
        let text = quick_xml::escape::unescape(&raw).map_err(|_| ())?;
        // XML 1.0's line ends: CR LF and a lone CR read as LF.
        Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
    }
}

fn read_sst(data: &[u8], counts: &mut Counts) -> Result<Vec<SharedString>, ()> {
    let mut out = Vec::new();
    let mut reader = Reader::from_reader(data);
    let mut buf = Vec::new();
    let mut stack: Vec<Vec<u8>> = Vec::new();
    let mut current: Option<SharedString> = None;
    let mut text = TextBuf::default();
    loop {
        let event = reader.read_event_into(&mut buf).map_err(|_| ())?;
        let in_t = stack.last().is_some_and(|n| n == b"t") && !stack.iter().any(|n| n == b"rPh");
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                let local = e.local_name().as_ref().as_bytes().to_vec();
                if local == b"si" {
                    if empty {
                        out.push(SharedString {
                            text: String::new(),
                            rich: false,
                        });
                    } else {
                        current = Some(SharedString {
                            text: String::new(),
                            rich: false,
                        });
                    }
                } else if local == b"r"
                    && let Some(s) = current.as_mut()
                {
                    s.rich = true;
                }
                if !empty {
                    stack.push(local);
                }
            }
            Event::Text(_) | Event::CData(_) | Event::GeneralRef(_) if in_t => {
                text.push_event(&event)
            }
            Event::End(_) => {
                let name = stack.pop();
                if name.as_deref() == Some(b"t") && !stack.iter().any(|n| n == b"rPh") {
                    let t = text.take()?;
                    if let Some(s) = current.as_mut() {
                        s.text.push_str(&t);
                    }
                } else if name.as_deref() == Some(b"si")
                    && let Some(s) = current.take()
                {
                    out.push(s);
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    add(counts, "sst.items", out.len() as u64);
    add(
        counts,
        "sst.rich",
        out.iter().filter(|s| s.rich).count() as u64,
    );
    Ok(out)
}

/// The cell being read.
#[derive(Default)]
struct CellState {
    at: (u32, u32),
    t: Option<String>,
    style: u32,
    formula: bool,
    v: Option<String>,
    inline: Option<String>,
}

fn read_sheet(
    data: &[u8],
    styles: &Styles,
    sst: &[SharedString],
    counts: &mut Counts,
) -> Result<(), ()> {
    let mut reader = Reader::from_reader(data);
    let mut buf = Vec::new();
    let mut stack: Vec<Vec<u8>> = Vec::new();
    let mut row = 0u32;
    let mut col = 0u32;
    let mut cell: Option<CellState> = None;
    let mut text = TextBuf::default();
    let mut value_cells: Vec<(u32, u32, &'static str)> = Vec::new();
    let mut merges_across: Vec<(u32, u32, u32, u32)> = Vec::new();
    let mut bestfit_spans: Vec<(u32, u32)> = Vec::new();
    loop {
        let event = reader.read_event_into(&mut buf).map_err(|_| ())?;
        let capture = match stack.last().map(Vec::as_slice) {
            Some(b"v") => true,
            Some(b"t") => stack.iter().any(|n| n == b"is") && !stack.iter().any(|n| n == b"rPh"),
            _ => false,
        } && cell.is_some();
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                let local = e.local_name().as_ref().as_bytes().to_vec();
                match local.as_slice() {
                    b"row" if stack.last().is_some_and(|n| n == b"sheetData") => {
                        row = match attr(e, b"r").and_then(|v| v.parse().ok()) {
                            Some(r) => r,
                            None => row + 1,
                        };
                        col = 0;
                    }
                    b"c" if stack.last().is_some_and(|n| n == b"row") => {
                        let at = attr(e, b"r")
                            .and_then(|r| cell_ref(&r))
                            .unwrap_or((col + 1, row));
                        col = at.0;
                        let state = CellState {
                            at,
                            t: attr(e, b"t"),
                            style: attr(e, b"s").and_then(|v| v.parse().ok()).unwrap_or(0),
                            ..CellState::default()
                        };
                        if empty {
                            finish_cell(state, styles, sst, counts, &mut value_cells);
                        } else {
                            cell = Some(state);
                        }
                    }
                    b"f" if stack.last().is_some_and(|n| n == b"c") => {
                        if let Some(c) = cell.as_mut() {
                            c.formula = true;
                        }
                    }
                    b"col" if stack.last().is_some_and(|n| n == b"cols") => {
                        add(counts, "cols.elements", 1);
                        let width = attr(e, b"width").is_some();
                        if width {
                            add(counts, "cols.with_width", 1);
                        }
                        if width && attr_true(e, b"bestFit") {
                            add(counts, "cols.bestfit_width", 1);
                            let min = attr(e, b"min")
                                .and_then(|v| v.parse::<u32>().ok())
                                .unwrap_or(1);
                            let max = attr(e, b"max")
                                .and_then(|v| v.parse::<u32>().ok())
                                .unwrap_or(min);
                            let (min, max) = (min.clamp(1, 16384), max.clamp(1, 16384));
                            if max >= min {
                                add(
                                    counts,
                                    "cols.bestfit_width.columns",
                                    u64::from(max - min + 1),
                                );
                                bestfit_spans.push((min, max));
                            }
                            if attr_true(e, b"customWidth") {
                                add(counts, "cols.bestfit_width.custom_width", 1);
                            }
                        }
                    }
                    b"mergeCell" => {
                        add(counts, "merges", 1);
                        if let Some(r) = attr(e, b"ref")
                            && let Some((a, b)) = r.split_once(':')
                            && let (Some(a), Some(b)) = (cell_ref(a), cell_ref(b))
                        {
                            let (c0, c1) = (a.0.min(b.0), a.0.max(b.0));
                            let (r0, r1) = (a.1.min(b.1), a.1.max(b.1));
                            if c1 > c0 {
                                add(counts, "merges.across_columns", 1);
                                merges_across.push((c0, c1, r0, r1));
                            }
                        }
                    }
                    _ => {}
                }
                if !empty {
                    stack.push(local);
                }
            }
            Event::Text(_) | Event::CData(_) | Event::GeneralRef(_) if capture => {
                text.push_event(&event)
            }
            Event::End(_) => {
                let name = stack.pop();
                match name.as_deref() {
                    Some(b"v") => {
                        if let Some(c) = cell.as_mut() {
                            c.v = Some(text.take()?);
                        }
                    }
                    Some(b"t")
                        if stack.iter().any(|n| n == b"is")
                            && !stack.iter().any(|n| n == b"rPh") =>
                    {
                        let t = text.take()?;
                        if let Some(c) = cell.as_mut() {
                            c.inline.get_or_insert_with(String::new).push_str(&t);
                        }
                    }
                    Some(b"is") => {
                        if let Some(c) = cell.as_mut() {
                            c.inline.get_or_insert_with(String::new);
                        }
                    }
                    Some(b"c") => {
                        if let Some(state) = cell.take() {
                            finish_cell(state, styles, sst, counts, &mut value_cells);
                        }
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    let merged = value_cells
        .iter()
        .filter(|(c, r, _)| {
            merges_across
                .iter()
                .any(|&(c0, c1, r0, r1)| (c0..=c1).contains(c) && (r0..=r1).contains(r))
        })
        .count();
    add(counts, "cells.merged_across", merged as u64);
    for &(c, _, class) in &value_cells {
        if bestfit_spans.iter().any(|&(lo, hi)| (lo..=hi).contains(&c)) {
            add(counts, &format!("cols.bestfit_width.cells.font.{class}"), 1);
        }
    }
    let cols_with_cells: BTreeSet<u32> = value_cells.iter().map(|&(c, _, _)| c).collect();
    let covered: BTreeSet<u32> = bestfit_spans
        .iter()
        .flat_map(|&(lo, hi)| cols_with_cells.range(lo..=hi).copied())
        .collect();
    add(
        counts,
        "cols.bestfit_width.columns_with_cells",
        covered.len() as u64,
    );
    Ok(())
}

fn finish_cell(
    state: CellState,
    styles: &Styles,
    sst: &[SharedString],
    counts: &mut Counts,
    value_cells: &mut Vec<(u32, u32, &'static str)>,
) {
    let has_v = state.v.as_deref().is_some_and(|v| !v.is_empty());
    let has_inline = state.inline.is_some();
    if state.formula {
        add(counts, "cells.formula", 1);
        if !has_v && !has_inline {
            add(counts, "cells.formula.no_cache", 1);
        }
    }
    if !has_v && !has_inline {
        if !state.formula {
            add(counts, "cells.styled_empty", 1);
        }
        return;
    }
    add(counts, "cells.value", 1);
    let t = state.t.as_deref().unwrap_or("n");
    let type_key = match t {
        "n" | "s" | "inlineStr" | "str" | "b" | "e" | "d" => t,
        _ => "unknown",
    };
    add(counts, &format!("cells.type.{type_key}"), 1);
    let xf = styles.cell_xfs.get(state.style as usize);
    let class = match xf {
        Some(xf) => font_class(
            styles
                .fonts
                .get(xf.font as usize)
                .and_then(|f| f.name.as_deref()),
        ),
        None => "no_style",
    };
    value_cells.push((state.at.0, state.at.1, class));
    match xf {
        Some(xf) => {
            if xf.wrap {
                add(counts, "cells.wrapped", 1);
            }
            if xf.rotated {
                add(counts, "cells.rotated", 1);
            }
            if xf.indented {
                add(counts, "cells.indented", 1);
            }
            let font = styles.fonts.get(xf.font as usize);
            add(
                counts,
                &format!(
                    "cells.font.{}",
                    font_class(font.and_then(|f| f.name.as_deref()))
                ),
                1,
            );
            if font.is_some_and(|f| f.bold) {
                add(counts, "cells.font.bold", 1);
            }
        }
        None if !styles.cell_xfs.is_empty() || state.style != 0 => {
            add(counts, "cells.style_unreadable", 1);
        }
        None => {}
    }
    match t {
        "n" => {
            let id = xf.and_then(|xf| xf.num_fmt).unwrap_or(0);
            match styles.custom.get(&id) {
                Some((class, set)) => {
                    add(counts, &format!("cells.number.fmt.custom.{class}"), 1);
                    add(
                        counts,
                        &format!("cells.number.fmt.custom.{class}.flags.{set}"),
                        1,
                    );
                }
                None if id >= 164 => add(counts, "cells.number.fmt.missing", 1),
                None => add(counts, &format!("cells.number.fmt.builtin.{id}"), 1),
            }
        }
        "s" => {
            let item = state
                .v
                .as_deref()
                .and_then(|v| v.trim().parse::<usize>().ok())
                .and_then(|i| sst.get(i));
            match item {
                Some(s) => {
                    if s.rich {
                        add(counts, "cells.string.rich", 1);
                    }
                    count_text(&s.text, counts);
                }
                None => add(counts, "cells.shared_index_unreadable", 1),
            }
        }
        "inlineStr" => count_text(state.inline.as_deref().unwrap_or(""), counts),
        "str" => count_text(state.v.as_deref().unwrap_or(""), counts),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_names_print_only_from_the_list() {
        assert_eq!(font_class(Some("calibri")), "Calibri");
        assert_eq!(font_class(Some("LIBERATION SANS")), "Liberation Sans");
        assert_eq!(font_class(Some("calibri light")), "Calibri Light");
        assert_eq!(font_class(Some("CAMBRIA")), "Cambria");
        assert_eq!(font_class(Some("Helvetica Neue")), "Helvetica Neue");
        assert_eq!(font_class(Some("times")), "Times");
        assert_eq!(font_class(Some("COURIER")), "Courier");
        assert_eq!(
            font_class(Some("Bitstream Vera Sans")),
            "Bitstream Vera Sans"
        );
        assert_eq!(font_class(Some("Times New Roman")), "Times New Roman");
        assert_eq!(font_class(Some("Calibri  Light")), "other");
        assert_eq!(font_class(Some("Gill Sans")), "other");
        assert_eq!(font_class(Some("")), "other");
        assert_eq!(font_class(None), "none");
    }

    #[test]
    fn sizes_print_only_as_numbers() {
        assert_eq!(size_key(Some("11")), "11");
        assert_eq!(size_key(Some("10.5")), "10.5");
        assert_eq!(size_key(Some("1.2.3")), "other");
        assert_eq!(size_key(Some("eleven")), "other");
        assert_eq!(size_key(Some("1234567")), "other");
        assert_eq!(size_key(None), "none");
    }

    #[test]
    fn codes_are_classed_by_the_written_rule() {
        assert_eq!(classify("General").0, "general");
        assert_eq!(classify(" general ").0, "general");
        assert_eq!(classify("General;-General").0, "general_mixed");
        assert_eq!(classify("General\" x\"").0, "general_mixed");
        assert_eq!(classify("yyyy-mm-dd").0, "datetime");
        assert_eq!(classify("[h]:mm").0, "datetime");
        assert_eq!(classify("[mm]").0, "datetime");
        assert_eq!(classify("h:mm AM/PM").0, "datetime");
        assert_eq!(classify("0.00E+00").0, "scientific");
        assert_eq!(classify("0.0%").0, "percent");
        assert_eq!(classify("# ?/?").0, "fraction");
        assert_eq!(classify("@").0, "text");
        assert_eq!(classify("#,##0.00;(#,##0.00)").0, "fixed");
        assert_eq!(classify("#,##0_);[Red](#,##0)").0, "fixed");
        assert_eq!(classify("\"days\" 0").0, "fixed");
        assert_eq!(classify("0 \\d").0, "fixed");
        assert_eq!(classify("[$EUR-409]#,##0").0, "fixed");
        assert_eq!(classify("$#,##0.00;($#,##0.00)").0, "fixed");
        assert_eq!(classify("\u{20ac}#,##0").0, "fixed");
        assert_eq!(classify("\u{a3}0.00").0, "fixed");
        assert_eq!(classify("\u{a5}#,##0").0, "fixed");
        assert_eq!(classify("[Red]General").0, "general_mixed");
        assert_eq!(classify("0 x").0, "other");
        assert_eq!(classify("").0, "other");
        let (_, flags) = classify("#,##0_);[Red]\"x\"(#,##0)");
        assert_eq!(flags, vec!["literal", "padding", "bracket", "sections"]);
        assert!(classify("0").1.is_empty());
    }

    #[test]
    fn characters_split_into_table_wide_and_other() {
        let mut counts = Counts::new();
        count_text("Ab\u{e9}\n\u{4e00}\u{ff21}\u{2014}_x000D_", &mut counts);
        assert_eq!(counts["chars.in_table"], 3);
        assert_eq!(counts["chars.line_feed"], 1);
        assert_eq!(counts["chars.wide"], 2);
        assert_eq!(counts["chars.other_outside"], 1);
        assert_eq!(counts["chars.carriage_return"], 1);
        assert_eq!(counts["chars.x_escape"], 1);
        assert_eq!(counts["cells.string.multiline"], 1);
    }

    #[test]
    fn escapes_decode_only_in_their_form() {
        assert_eq!(decode_x("a_x0041_b"), ("aAb".to_string(), 1));
        assert_eq!(decode_x("_x00_"), ("_x00_".to_string(), 0));
        assert_eq!(decode_x("_xZZZZ_"), ("_xZZZZ_".to_string(), 0));
        assert_eq!(decode_x("_x0041"), ("_x0041".to_string(), 0));
    }

    #[test]
    fn references_read_to_the_grid() {
        assert_eq!(cell_ref("A1"), Some((1, 1)));
        assert_eq!(cell_ref("XFD1048576"), Some((16384, 1_048_576)));
        assert_eq!(cell_ref("XFE1"), None);
        assert_eq!(cell_ref("1A"), None);
    }

    const STYLES: &str = r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<numFmts count="3"><numFmt numFmtId="164" formatCode="0.0%"/><numFmt numFmtId="165" formatCode="&quot;x&quot;0"/><numFmt numFmtId="166" formatCode="$#,##0"/></numFmts>
<fonts count="3"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Gill Sans"/></font><font><sz val="10"/></font></fonts>
<cellStyleXfs count="1"><xf numFmtId="0" fontId="0"/></cellStyleXfs>
<cellXfs count="4"><xf numFmtId="0" fontId="0"/><xf numFmtId="164" fontId="1"><alignment wrapText="1"/></xf><xf numFmtId="14" fontId="2"><alignment textRotation="90" indent="2"/></xf><xf numFmtId="165" fontId="0"/></cellXfs>
<dxfs count="1"><dxf><font><name val="Arial"/></font></dxf></dxfs>
</styleSheet>"#;

    const SST: &str = r#"<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<si><t>plain</t></si><si><r><t>ri</t></r><r><t>ch</t></r><rPh><t>ignored</t></rPh></si><si><t>a&amp;b</t></si></sst>"#;

    const SHEET: &str = r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<cols><col min="1" max="2" width="12" bestFit="1" customWidth="1"/><col min="3" max="3" width="9"/><col min="4" max="4" bestFit="1"/></cols>
<sheetData>
<row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s" s="1"><v>1</v></c><c r="C1" s="2"><v>45000</v></c></row>
<row r="2"><c r="A2" s="1"><v>0.5</v></c><c r="B2"><f>A2*2</f></c><c r="C2" t="str"><f>"x"</f><v>x&#10;y</v></c><c r="D2" s="3"><v>1</v></c><c r="E2" t="inlineStr"><is><t>in</t></is></c><c r="F2" s="9"><v>1</v></c><c r="G2" s="2"/></row>
<row r="3"><c t="b"><v>1</v></c><c t="e"><v>#N/A</v></c><c t="s"><v>7</v></c></row>
</sheetData>
<mergeCells count="2"><mergeCell ref="A2:B2"/><mergeCell ref="C1:C2"/></mergeCells>
</worksheet>"#;

    #[test]
    fn a_fictional_workbook_counts_as_written() {
        let mut counts = Counts::new();
        let styles = read_styles(STYLES.as_bytes(), &mut counts).unwrap();
        let sst = read_sst(SST.as_bytes(), &mut counts).unwrap();
        read_sheet(SHEET.as_bytes(), &styles, &sst, &mut counts).unwrap();
        let get = |k: &str| counts.get(k).copied().unwrap_or(0);
        assert_eq!(sst[1].text, "rich");
        assert!(sst[1].rich);
        assert_eq!(sst[2].text, "a&b");
        assert_eq!(get("font.defined.Calibri"), 1);
        assert_eq!(get("font.defined.other"), 1);
        assert_eq!(
            get("cols.bestfit_width.cells.font.Calibri"),
            3,
            "A1, A3, B3"
        );
        assert_eq!(get("cols.bestfit_width.cells.font.other"), 2);
        assert_eq!(get("cols.bestfit_width.cells.font.no_style"), 0);
        assert_eq!(get("font.defined.none"), 1);
        assert_eq!(get("font.defined.Arial"), 0, "a dxf's font is not counted");
        assert_eq!(get("numfmt.custom.defined"), 3);
        assert_eq!(get("numfmt.custom.class.percent"), 1);
        // "x"0 and, by ruling F 2, $#,##0.
        assert_eq!(get("numfmt.custom.class.fixed"), 2);
        assert_eq!(get("numfmt.custom.class.fixed.flags.none"), 1);
        assert_eq!(get("numfmt.custom.class.other"), 0);
        assert_eq!(get("numfmt.custom.class.percent.flags.none"), 1);
        assert_eq!(get("numfmt.custom.class.fixed.flags.literal"), 1);
        assert_eq!(get("font.defined.other_distinct"), 1);
        assert_eq!(get("numfmt.custom.flag.literal"), 1);
        assert_eq!(get("cols.elements"), 3);
        assert_eq!(get("cols.with_width"), 2);
        assert_eq!(get("cols.bestfit_width"), 1);
        assert_eq!(get("cols.bestfit_width.columns"), 2);
        assert_eq!(get("cols.bestfit_width.custom_width"), 1);
        assert_eq!(get("cols.bestfit_width.columns_with_cells"), 2);
        // A1 B1 C1 A2 C2 D2 E2 F2, then A3 B3 C3 by position.
        assert_eq!(get("cells.value"), 11);
        assert_eq!(get("cells.styled_empty"), 1);
        assert_eq!(get("cells.formula"), 2);
        assert_eq!(get("cells.formula.no_cache"), 1);
        assert_eq!(get("cells.type.s"), 3);
        assert_eq!(get("cells.type.n"), 4);
        assert_eq!(get("cells.type.str"), 1);
        assert_eq!(get("cells.type.inlineStr"), 1);
        assert_eq!(get("cells.type.b"), 1);
        assert_eq!(get("cells.type.e"), 1);
        assert_eq!(get("cells.shared_index_unreadable"), 1);
        assert_eq!(get("cells.style_unreadable"), 1);
        assert_eq!(get("cells.wrapped"), 2);
        assert_eq!(get("cells.rotated"), 1);
        assert_eq!(get("cells.indented"), 1);
        assert_eq!(get("cells.font.bold"), 2);
        assert_eq!(get("cells.string.rich"), 1);
        assert_eq!(get("cells.string.multiline"), 1);
        assert_eq!(get("merges"), 2);
        assert_eq!(get("merges.across_columns"), 1);
        assert_eq!(get("cells.merged_across"), 1);
        assert_eq!(get("cells.number.fmt.builtin.14"), 1);
        assert_eq!(get("cells.number.fmt.custom.percent"), 1);
        assert_eq!(get("cells.number.fmt.custom.fixed"), 1);
        assert_eq!(get("cells.number.fmt.custom.fixed.flags.literal"), 1);
        // plain (5) rich (4) x y (2) in (2)
        assert_eq!(get("chars.in_table"), 13);
        assert_eq!(get("chars.line_feed"), 1);
    }
}
