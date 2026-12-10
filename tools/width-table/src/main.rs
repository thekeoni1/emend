//! width-table: the advance widths of `specs/0057-autofit.md`, "The width
//! table", read from font files and printed as Rust source.
//!
//! `width-table table --face <NAME>=<font file> ... [--note <text> ...]`
//! prints, for each face in the order given, a constant `<NAME>` of type
//! `Face` (defined beside the table in `crates/emend/src/autofit.rs`): the
//! face's units per em, its mean advance over the table's characters, and
//! the advance in font units of each character U+0020 to U+007E and U+00A0
//! to U+00FF, in that order. Each `--note` becomes a line of the head
//! comment, so the caller names the source (package, version, file, sha256).
//! A character the face maps to no glyph, or a glyph with no advance, is an
//! error: the tool prints its code point and exits 1, and prints no table,
//! unless a `--same-as U+XXXX=U+YYYY` names it: then a face with no glyph
//! for U+XXXX takes its own advance for U+YYYY, and the face's constant
//! carries a comment saying so. A face that has the glyph keeps its own.
//!
//! `width-table info <font file>` prints what the record needs of one face:
//! the name table's copyright (0), family (1), subfamily (2), version (5),
//! licence (13) and licence URL (14) in English, the units per em, the
//! glyph count, the table's character count mapped and the code points of
//! those not mapped (`-` for none).
//!
//! The mean advance is the sum of the table's advances divided by their
//! number, rounded to the nearest unit, a half rounded up.
//!
//! Exit status: 0 on success, 1 when a face cannot be read or lacks a
//! character, 2 on a usage error.

use std::fmt::Write as _;
use std::io::{self, Write};
use std::process::ExitCode;

const USAGE: &str = "usage: width-table table --face <NAME>=<font file> ... [--note <text> ...] [--same-as U+XXXX=U+YYYY ...] | width-table info <font file>";

/// The table's characters, in order: U+0020 to U+007E, then U+00A0 to
/// U+00FF.
fn characters() -> impl Iterator<Item = char> {
    (0x20u32..=0x7e)
        .chain(0xa0..=0xff)
        .filter_map(char::from_u32)
}

/// The number of characters in the table.
const LEN: usize = (0x7e - 0x20 + 1) + (0xff - 0xa0 + 1);

/// One face's measurements.
struct Measured {
    units_per_em: u16,
    mean_advance: u16,
    advances: Vec<u16>,
    /// Each character the face has no glyph for, with the character whose
    /// advance it took (`--same-as`).
    substituted: Vec<(char, char)>,
}

/// A code point written `U+` and four to six hexadecimal digits.
fn code_point(text: &str) -> Option<char> {
    let hex = text.strip_prefix("U+")?;
    if !(4..=6).contains(&hex.len()) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    char::from_u32(u32::from_str_radix(hex, 16).ok()?)
}

fn measure(data: &[u8], same_as: &[(char, char)]) -> Result<Measured, String> {
    let face =
        ttf_parser::Face::parse(data, 0).map_err(|e| format!("the face cannot be read: {e}"))?;
    let advance_of = |c: char| -> Result<u16, String> {
        let glyph = face
            .glyph_index(c)
            .ok_or_else(|| format!("no glyph for U+{:04X}", c as u32))?;
        face.glyph_hor_advance(glyph)
            .ok_or_else(|| format!("no advance for U+{:04X}", c as u32))
    };
    let mut advances = Vec::with_capacity(LEN);
    let mut substituted = Vec::new();
    for c in characters() {
        let advance = match (
            face.glyph_index(c),
            same_as.iter().find(|(from, _)| *from == c),
        ) {
            (None, Some(&(from, to))) => {
                substituted.push((from, to));
                advance_of(to)?
            }
            _ => advance_of(c)?,
        };
        advances.push(advance);
    }
    if advances.len() != LEN {
        return Err(format!(
            "{} characters measured, {LEN} expected",
            advances.len()
        ));
    }
    let sum: u64 = advances.iter().map(|&a| u64::from(a)).sum();
    let n = LEN as u64;
    let mean = (2 * sum + n) / (2 * n);
    let mean_advance =
        u16::try_from(mean).map_err(|_| "the mean advance overflows u16".to_string())?;
    Ok(Measured {
        units_per_em: face.units_per_em(),
        mean_advance,
        advances,
        substituted,
    })
}

/// A constant's name: upper-case ASCII letters, digits and `_`, starting
/// with a letter.
fn valid_name(name: &str) -> bool {
    name.bytes().next().is_some_and(|b| b.is_ascii_uppercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// The comment beside a character: its code point and, for a printable
/// ASCII character other than the space, the character itself.
fn label(c: char) -> String {
    if c.is_ascii_graphic() {
        format!("U+{:04X} {c}", c as u32)
    } else {
        format!("U+{:04X}", c as u32)
    }
}

fn render(faces: &[(String, Measured)], notes: &[String]) -> String {
    let mut s = String::new();
    s.push_str("// The advance widths of specs/0057-autofit.md, \"The width table\", printed\n");
    s.push_str("// by tools/width-table; do not edit by hand. Each face: its units per em,\n");
    s.push_str("// its mean advance over the table (rounded, a half up) and the advance in\n");
    s.push_str("// font units of each character U+0020 to U+007E, then U+00A0 to U+00FF.\n");
    if !notes.is_empty() {
        s.push_str("//\n");
        for note in notes {
            let _ = writeln!(s, "// {note}");
        }
    }
    s.push_str("\nuse super::Face;\n");
    for (name, m) in faces {
        s.push('\n');
        for (from, to) in &m.substituted {
            let _ = writeln!(
                s,
                "// U+{:04X}: no glyph in this face; the advance of U+{:04X} (--same-as).",
                *from as u32, *to as u32
            );
        }
        let _ = writeln!(s, "pub(super) const {name}: Face = Face {{");
        let _ = writeln!(s, "    units_per_em: {},", m.units_per_em);
        let _ = writeln!(s, "    mean_advance: {},", m.mean_advance);
        s.push_str("    advances: [\n");
        // The comments line up after the widest value, as rustfmt lines
        // them up, so the printed file passes `cargo fmt --check` as is.
        let width = m
            .advances
            .iter()
            .map(|a| a.to_string().len())
            .max()
            .unwrap_or(0)
            + 1;
        for (c, a) in characters().zip(&m.advances) {
            let value = format!("{a},");
            let _ = writeln!(s, "        {value:<width$} // {}", label(c));
        }
        s.push_str("    ],\n");
        s.push_str("};\n");
    }
    s
}

fn table_main(args: &[String]) -> ExitCode {
    let mut faces: Vec<(String, String)> = Vec::new();
    let mut notes = Vec::new();
    let mut same_as: Vec<(char, char)> = Vec::new();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(value) = it.next() else {
            return usage();
        };
        match flag.as_str() {
            "--face" => {
                let Some((name, path)) = value.split_once('=') else {
                    return usage();
                };
                if !valid_name(name) || faces.iter().any(|(n, _)| n == name) {
                    return usage();
                }
                faces.push((name.to_string(), path.to_string()));
            }
            "--note" => {
                if value.contains('\n') || !value.is_ascii() {
                    return usage();
                }
                notes.push(value.clone());
            }
            "--same-as" => {
                let Some((from, to)) = value.split_once('=') else {
                    return usage();
                };
                let (Some(from), Some(to)) = (code_point(from), code_point(to)) else {
                    return usage();
                };
                if same_as.iter().any(|(f, _)| *f == from) {
                    return usage();
                }
                same_as.push((from, to));
            }
            _ => return usage(),
        }
    }
    if faces.is_empty() {
        return usage();
    }
    let mut measured = Vec::new();
    for (name, path) in &faces {
        let data = match std::fs::read(path) {
            Ok(data) => data,
            Err(e) => return fail(&format!("{name}: cannot read the font file: {e}")),
        };
        match measure(&data, &same_as) {
            Ok(m) => measured.push((name.clone(), m)),
            Err(e) => return fail(&format!("{name}: {e}")),
        }
    }
    let _ = io::stdout()
        .lock()
        .write_all(render(&measured, &notes).as_bytes());
    ExitCode::SUCCESS
}

fn info_main(args: &[String]) -> ExitCode {
    let [path] = args else {
        return usage();
    };
    let data = match std::fs::read(path) {
        Ok(data) => data,
        Err(e) => return fail(&format!("cannot read the font file: {e}")),
    };
    let face = match ttf_parser::Face::parse(&data, 0) {
        Ok(face) => face,
        Err(e) => return fail(&format!("the face cannot be read: {e}")),
    };
    let mut out = io::stdout().lock();
    for (id, what) in [
        (0u16, "copyright"),
        (1, "family"),
        (2, "subfamily"),
        (5, "version"),
        (13, "licence"),
        (14, "licence_url"),
    ] {
        let text = face
            .names()
            .into_iter()
            .find(|n| n.name_id == id && n.is_unicode() && n.language_id == 0x0409)
            .and_then(|n| n.to_string());
        // One line each: a line break in the name is written `\n`.
        let text = text.map(|t| t.replace('\r', "").replace('\n', "\\n"));
        let _ = writeln!(out, "name.{id}.{what}\t{}", text.as_deref().unwrap_or("-"));
    }
    let _ = writeln!(out, "units_per_em\t{}", face.units_per_em());
    let _ = writeln!(out, "glyphs\t{}", face.number_of_glyphs());
    let mapped = characters()
        .filter(|&c| face.glyph_index(c).is_some())
        .count();
    let _ = writeln!(out, "table_characters_mapped\t{mapped} of {LEN}");
    let unmapped: Vec<String> = characters()
        .filter(|&c| face.glyph_index(c).is_none())
        .map(|c| format!("U+{:04X}", c as u32))
        .collect();
    let unmapped = if unmapped.is_empty() {
        "-".to_string()
    } else {
        unmapped.join(" ")
    };
    let _ = writeln!(out, "table_characters_unmapped\t{unmapped}");
    ExitCode::SUCCESS
}

fn usage() -> ExitCode {
    let _ = writeln!(io::stderr(), "error: {USAGE}");
    ExitCode::from(2)
}

fn fail(message: &str) -> ExitCode {
    let _ = writeln!(io::stderr(), "error: {message}");
    ExitCode::from(1)
}

fn main() -> ExitCode {
    let args: Vec<String> = match std::env::args_os()
        .skip(1)
        .map(|a| a.into_string())
        .collect()
    {
        Ok(args) => args,
        Err(_) => return usage(),
    };
    match args.first().map(String::as_str) {
        Some("table") => table_main(&args[1..]),
        Some("info") => info_main(&args[1..]),
        _ => usage(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_has_191_characters_in_order() {
        let all: Vec<char> = characters().collect();
        assert_eq!(all.len(), LEN);
        assert_eq!(LEN, 191);
        assert_eq!(all[0], ' ');
        assert_eq!(all[94], '~');
        assert_eq!(all[95], '\u{a0}');
        assert_eq!(all[190], '\u{ff}');
    }

    #[test]
    fn names_are_upper_case_identifiers() {
        assert!(valid_name("CARLITO_REGULAR"));
        assert!(valid_name("A1"));
        assert!(!valid_name(""));
        assert!(!valid_name("1A"));
        assert!(!valid_name("carlito"));
        assert!(!valid_name("A-B"));
    }

    #[test]
    fn labels_name_printable_ascii_alone() {
        assert_eq!(label('A'), "U+0041 A");
        assert_eq!(label(' '), "U+0020");
        assert_eq!(label('\u{e9}'), "U+00E9");
    }

    #[test]
    fn render_prints_one_line_per_character() {
        let m = Measured {
            units_per_em: 2048,
            mean_advance: 1000,
            advances: vec![7; LEN],
            substituted: vec![('\u{ad}', '-')],
        };
        let text = render(&[("X".to_string(), m)], &["note".to_string()]);
        assert!(text.contains("// note\n"));
        assert!(
            text.contains("// U+00AD: no glyph in this face; the advance of U+002D (--same-as).\n")
        );
        assert!(text.contains("pub(super) const X: Face = Face {\n"));
        assert_eq!(text.matches("        7, // U+").count(), LEN);
        let m = Measured {
            units_per_em: 2048,
            mean_advance: 1000,
            advances: (0..LEN).map(|i| if i == 0 { 1020 } else { 7 }).collect(),
            substituted: vec![],
        };
        let text = render(&[("X".to_string(), m)], &[]);
        assert!(text.contains("        1020, // U+0020\n"));
        assert!(text.contains("        7,    // U+0021 !\n"));
    }

    #[test]
    fn a_face_that_cannot_be_read_is_an_error() {
        assert!(measure(b"not a font", &[]).is_err());
    }

    #[test]
    fn code_points_are_read_strictly() {
        assert_eq!(code_point("U+00AD"), Some('\u{ad}'));
        assert_eq!(code_point("U+1F600"), Some('\u{1f600}'));
        assert_eq!(code_point("U+AD"), None);
        assert_eq!(code_point("00AD"), None);
        assert_eq!(code_point("U+D800"), None);
        assert_eq!(code_point("U+00AG"), None);
    }
}
