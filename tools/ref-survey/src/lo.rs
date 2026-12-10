//! The LibreOffice comparison of `specs/0055-reference-repair-rows-columns.md`,
//! "P3: the LibreOffice comparison": three modes of `ref-survey`.
//!
//! - `--lo-generate <dir>` writes the four generated, fictional workbooks of
//!   the sample: `gen-rule.xlsx` (a conditional format and a data validation
//!   whose first cell row 2's deletion removes while their ranges survive,
//!   ruling B 1), `gen-full.xlsx` (full-height and full-width areas, ruling
//!   A 7), `gen-quoted.xlsx` (references from a second sheet and a defined
//!   name to a first sheet whose name needs quotes) and `gen-shared.xlsx`
//!   (a shared group that an edit at row 2 cuts, so it is unshared).
//! - `--lo-prepare <corpus> <generated> <out>` picks the sample: for each
//!   corpus workbook, the first worksheet the round trip writes on the row
//!   axis (one row inserted at row 2 with the repair on, then deleted from
//!   that output); for each generated workbook, its first sheet. For each
//!   member it writes emend's two outputs, each on the input, with the
//!   repair on: `<out>/emend/<id>-insert.xlsx` (one row inserted at row 2)
//!   and `<out>/emend/<id>-delete.xlsx` (row 2 deleted), and one line of
//!   `<out>/plan.tsv` per edit: the id, the input's file name (the id and
//!   its extension), the sheet's position in the workbook's sheet order
//!   from 0, the edit, and `written` or `refused`. `tools/ref-survey/lo/run.sh`
//!   then has LibreOffice perform the same edits.
//! - `--lo-compare <out>` reads each pair of outputs, emend's and
//!   LibreOffice's (`<out>/lo/<id>-<edit>.xlsx`), and compares, for every
//!   cell formula (shared members expanded), defined name and rule formula
//!   present in both, the list of reference spans: each reference's
//!   qualifier sheet name folded to upper case and unquoted, its text in
//!   upper case with its `$` kept, and each `#REF!`. An area over every
//!   column of its rows is read in the whole-row form, and one over every
//!   row of its columns in the whole-column form (ruling H 2). A shared
//!   member is read through its master: the master's text with each
//!   relative component moved by the member's offset, from the lexer's
//!   spans (ruling H 3). A text present in one output only is counted by
//!   its place and side (ruling H 4), and by its cause, read from shape
//!   alone (ruling I 2); `--lo-prepare` writes `<out>/names.tsv`, each
//!   member's count of defined names in the input, for that.
//!
//! It prints ids, edits, keys, counts and booleans: never a formula's text, a
//! sheet name, a defined name, a cell's content or a file name of the
//! corpus. For a generated workbook alone, whose content is fictional, it
//! prints each differing text's place and its two lists.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Cursor, Write};
use std::path::Path;
use std::process::ExitCode;

use emend::package::{Package, SheetKind};
use emend::refs::{self, Axis, Kind, Sheets};
use quick_xml::Reader;
use quick_xml::events::Event;
use zip::ZipArchive;
use zip::write::SimpleFileOptions;

use crate::round_trip::{cell_of, letters, shifted, translated};
use crate::{Counts, add, attr, corpus_id, read_entry};

/// The generated workbooks, by id.
pub(crate) const GENERATED: &[&str] = &["gen-full", "gen-quoted", "gen-rule", "gen-shared"];

const EDITS: &[&str] = &["insert", "delete"];

/// The keys printed for each pair, in this order.
pub(crate) const KEYS: &[&str] = &[
    "emend_written",
    "lo_written",
    "compared",
    "sheets_same_order",
    "texts_compared",
    "texts_equal",
    "texts_differing",
    "one_only",
    "one_only_emend_cell",
    "one_only_emend_name",
    "one_only_emend_rule",
    "one_only_lo_cell",
    "one_only_lo_name",
    "one_only_lo_rule",
    "cause_lo_rule_second_no_ref",
    "cause_lo_rule_emend_rule_no_formula",
    "cause_lo_rule_emend_rule_has_formula",
    "cause_lo_rule_sqref_absent",
    "cause_lo_rule_neither",
    "cause_lo_cell_in_array",
    "cause_lo_cell_emend_boolean",
    "cause_lo_cell_no_formula",
    "cause_lo_cell_absent",
    "cause_emend_name_fewer_in_lo",
    "cause_emend_name_not",
    "cause_unlisted",
    "kind_removed_kept",
    "kind_area_shape",
    "kind_rule",
    "kind_other",
];

fn usage() -> ExitCode {
    let _ = writeln!(
        io::stderr(),
        "error: usage: ref-survey --lo-generate <dir> | --lo-prepare <corpus> <generated> <out> | --lo-compare <out>"
    );
    ExitCode::from(2)
}

pub fn generate_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [dir] = args else { return usage() };
    let dir = Path::new(dir);
    for id in GENERATED {
        let bytes = match generated(id) {
            Ok(bytes) => bytes,
            Err(()) => {
                let _ = writeln!(io::stderr(), "error: {id} could not be built");
                return ExitCode::from(2);
            }
        };
        if fs::write(dir.join(format!("{id}.xlsx")), bytes).is_err() {
            let _ = writeln!(io::stderr(), "error: {id} could not be written");
            return ExitCode::from(2);
        }
        let _ = writeln!(io::stdout(), "generated\t{id}");
    }
    ExitCode::SUCCESS
}

const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const RELS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A workbook of `sheets` (name, worksheet body) with `names` (the inside of
/// `<definedNames>`, or empty).
fn workbook(sheets: &[(&str, &str)], names: &str) -> Result<Vec<u8>, ()> {
    workbook_with(sheets, names, &[], "")
}

/// [`workbook`] with `extra` parts (name, content) added after the
/// worksheets and `extra_overrides` added to the content types.
pub(crate) fn workbook_with(
    sheets: &[(&str, &str)],
    names: &str,
    extra: &[(String, String)],
    extra_overrides: &str,
) -> Result<Vec<u8>, ()> {
    let mut overrides = String::new();
    let mut entries = String::new();
    let mut rels = String::new();
    for (i, (name, _)) in sheets.iter().enumerate() {
        let n = i + 1;
        overrides.push_str(&format!(
            "<Override PartName=\"/xl/worksheets/sheet{n}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>"
        ));
        entries.push_str(&format!(
            "<sheet name=\"{name}\" sheetId=\"{n}\" r:id=\"rId{n}\"/>"
        ));
        rels.push_str(&format!(
            "<Relationship Id=\"rId{n}\" Type=\"{RELS}/worksheet\" Target=\"worksheets/sheet{n}.xml\"/>"
        ));
    }
    let names = if names.is_empty() {
        String::new()
    } else {
        format!("<definedNames>{names}</definedNames>")
    };
    let mut parts = vec![
        (
            "[Content_Types].xml".to_string(),
            format!(
                "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
                 <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
                 <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
                 <Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
                 {overrides}{extra_overrides}</Types>"
            ),
        ),
        (
            "_rels/.rels".to_string(),
            format!(
                "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
                 <Relationship Id=\"rId1\" Type=\"{RELS}/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>"
            ),
        ),
        (
            "xl/workbook.xml".to_string(),
            format!(
                "<workbook xmlns=\"{MAIN}\" xmlns:r=\"{RELS}\"><sheets>{entries}</sheets>{names}</workbook>"
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels".to_string(),
            format!(
                "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{rels}</Relationships>"
            ),
        ),
    ];
    for (i, (_, body)) in sheets.iter().enumerate() {
        parts.push((
            format!("xl/worksheets/sheet{}.xml", i + 1),
            format!("<worksheet xmlns=\"{MAIN}\">{body}</worksheet>"),
        ));
    }
    parts.extend(extra.iter().cloned());
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in parts {
        out.start_file(name, options).map_err(|_| ())?;
        out.write_all(data.as_bytes()).map_err(|_| ())?;
    }
    Ok(out.finish().map_err(|_| ())?.into_inner())
}

/// Cells `(reference, formula)` in rows, each row's cells in order.
fn rows(cells: &[(&str, &str)]) -> String {
    let mut by_row: BTreeMap<i64, String> = BTreeMap::new();
    for (reference, formula) in cells {
        let (row, _) = cell_of(reference).unwrap_or((1, 1));
        by_row
            .entry(row)
            .or_default()
            .push_str(&format!("<c r=\"{reference}\">{formula}</c>"));
    }
    let mut out = String::from("<sheetData>");
    for (row, cells) in by_row {
        out.push_str(&format!("<row r=\"{row}\">{cells}</row>"));
    }
    out.push_str("</sheetData>");
    out
}

pub(crate) fn generated(id: &str) -> Result<Vec<u8>, ()> {
    let f = |text: &str| format!("<f>{text}</f>");
    match id {
        "gen-rule" => {
            let body = rows(&[
                ("A1", &f("SUM(A2:A6)")),
                ("A2", "<v>1</v>"),
                ("A3", "<v>2</v>"),
                ("E2", "<v>3</v>"),
            ]) + "<conditionalFormatting sqref=\"A2:A6\"><cfRule type=\"expression\" dxfId=\"0\" priority=\"1\">\
                    <formula>A2&gt;B$1</formula></cfRule></conditionalFormatting>\
                    <dataValidations count=\"2\">\
                    <dataValidation type=\"list\" allowBlank=\"1\" sqref=\"C2:C6\"><formula1>$E$2:$E$5</formula1></dataValidation>\
                    <dataValidation type=\"custom\" allowBlank=\"1\" sqref=\"D2:D6\"><formula1>D2&gt;C2</formula1></dataValidation>\
                    </dataValidations>";
            workbook(&[("Rules", &body)], "")
        }
        "gen-full" => {
            let body = rows(&[
                ("A1", &f("SUM(B:B)")),
                ("B1", &f("SUM(2:3)")),
                ("C1", &f("SUM(B1:B1048576)")),
                ("D1", &f("SUM(A2:XFD2)")),
                ("E1", &f("SUM(A3:XFD4)")),
                ("F1", &f("SUM($A$1:$XFD$1048576)")),
                ("B2", "<v>1</v>"),
                ("B3", "<v>2</v>"),
            ]);
            workbook(&[("Full", &body)], "")
        }
        "gen-quoted" => {
            let data = rows(&[("A1", "<v>1</v>"), ("A3", "<v>2</v>"), ("B2", "<v>3</v>")]);
            let summary = rows(&[
                ("A1", &f("'Data Set'!A3")),
                ("A2", &f("SUM('Data Set'!B2:B5)")),
                ("A3", &f("'Data Set'!$A$1+'Data Set'!A2")),
            ]);
            workbook(
                &[("Data Set", &data), ("Summary", &summary)],
                "<definedName name=\"Total\">'Data Set'!$C$4</definedName>\
                 <definedName name=\"Band\">'Data Set'!$A$2:$A$9</definedName>",
            )
        }
        "gen-shared" => {
            let body = rows(&[
                ("A1", "<f t=\"shared\" ref=\"A1:A4\" si=\"0\">B3*2</f>"),
                ("A2", "<f t=\"shared\" si=\"0\"/>"),
                ("A3", "<f t=\"shared\" si=\"0\"/>"),
                ("A4", "<f t=\"shared\" si=\"0\"/>"),
                ("B3", "<v>1</v>"),
            ]);
            workbook(&[("Shared", &body)], "")
        }
        _ => Err(()),
    }
}

pub fn prepare_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [corpus, generated_dir, out] = args else {
        return usage();
    };
    let out = Path::new(out);
    if fs::create_dir_all(out.join("emend")).is_err() {
        let _ = writeln!(io::stderr(), "error: the output directory cannot be made");
        return ExitCode::from(2);
    }
    let Ok(entries) = fs::read_dir(corpus) else {
        let _ = writeln!(io::stderr(), "error: the corpus directory cannot be read");
        return ExitCode::from(2);
    };
    let mut books: BTreeMap<String, (String, Vec<u8>)> = BTreeMap::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if let Some(id) = corpus_id(name) {
            let Ok(bytes) = fs::read(entry.path()) else {
                let _ = writeln!(io::stderr(), "error: a corpus file cannot be read");
                return ExitCode::from(2);
            };
            books.insert(id, (name.to_string(), bytes));
        }
    }
    let corpus_count = books.len();
    for id in GENERATED {
        let name = format!("{id}.xlsx");
        let Ok(bytes) = fs::read(Path::new(generated_dir).join(&name)) else {
            let _ = writeln!(io::stderr(), "error: {name} cannot be read");
            return ExitCode::from(2);
        };
        books.insert((*id).to_string(), (name, bytes));
    }
    let mut plan = String::new();
    let mut names = String::new();
    let mut stdout = io::stdout().lock();
    let (mut members, mut none) = (0u64, 0u64);
    for (id, (name, input)) in &books {
        let generated = id.starts_with("gen-");
        let Some((position, part)) = sample(input, generated) else {
            none += 1;
            let _ = writeln!(stdout, "{id}\tsample\tnone");
            continue;
        };
        members += 1;
        // The input's defined names, for the causes (ruling I 2).
        match book(input) {
            Ok((_, _, shape)) => names.push_str(&format!("{id}\t{}\n", shape.names)),
            Err(()) => names.push_str(&format!("{id}\t-\n")),
        }
        for edit in EDITS {
            let written = shifted(input, &part, false, *edit == "insert");
            let status = match written {
                Some((bytes, _)) => {
                    if fs::write(out.join("emend").join(format!("{id}-{edit}.xlsx")), bytes)
                        .is_err()
                    {
                        let _ = writeln!(io::stderr(), "error: an output cannot be written");
                        return ExitCode::from(2);
                    }
                    "written"
                }
                None => "refused",
            };
            plan.push_str(&format!("{id}\t{name}\t{position}\t{edit}\t{status}\n"));
            let _ = writeln!(stdout, "{id}\t{edit}\temend\t{status}");
        }
    }
    if fs::write(out.join("plan.tsv"), plan).is_err()
        || fs::write(out.join("names.tsv"), names).is_err()
    {
        let _ = writeln!(io::stderr(), "error: the plan cannot be written");
        return ExitCode::from(2);
    }
    let _ = writeln!(stdout, "summary\tcorpus_workbooks\t{corpus_count}");
    let _ = writeln!(stdout, "summary\tgenerated_workbooks\t{}", GENERATED.len());
    let _ = writeln!(stdout, "summary\tsample_members\t{members}");
    let _ = writeln!(stdout, "summary\tno_sample\t{none}");
    ExitCode::SUCCESS
}

/// The sample sheet's position in the workbook's sheet order and its part:
/// a generated workbook's first sheet, or the first worksheet the round trip
/// writes on the row axis.
pub(crate) fn sample(input: &[u8], generated: bool) -> Option<(usize, Vec<u8>)> {
    let mut package = Package::open(Cursor::new(input.to_vec())).ok()?;
    let sheets: Vec<(SheetKind, Vec<u8>)> = package
        .workbook()
        .ok()?
        .sheets
        .iter()
        .map(|sheet| (sheet.kind, sheet.part.clone()))
        .collect();
    for (position, (kind, part)) in sheets.into_iter().enumerate() {
        if kind != SheetKind::Worksheet {
            continue;
        }
        if generated {
            return Some((position, part));
        }
        if let Some((first, _)) = shifted(input, &part, false, true)
            && shifted(&first, &part, false, false).is_some()
        {
            return Some((position, part));
        }
    }
    None
}

pub fn compare_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [out] = args else { return usage() };
    let out = Path::new(out);
    let Ok(plan) = fs::read_to_string(out.join("plan.tsv")) else {
        let _ = writeln!(io::stderr(), "error: the plan cannot be read");
        return ExitCode::from(2);
    };
    let input_names: BTreeMap<String, u64> = fs::read_to_string(out.join("names.tsv"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let (id, n) = line.split_once('\t')?;
            Some((id.to_string(), n.parse().ok()?))
        })
        .collect();
    let mut stdout = io::stdout().lock();
    let mut totals: BTreeMap<String, Counts> = BTreeMap::new();
    let mut pairs = 0u64;
    for line in plan.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [id, _, _, edit, status] = fields.as_slice() else {
            let _ = writeln!(io::stderr(), "error: a plan line has the wrong form");
            return ExitCode::from(2);
        };
        pairs += 1;
        let mut counts = Counts::new();
        let ours = out.join("emend").join(format!("{id}-{edit}.xlsx"));
        let theirs = out.join("lo").join(format!("{id}-{edit}.xlsx"));
        let emend = (*status == "written")
            .then(|| fs::read(&ours).ok())
            .flatten();
        let lo = fs::read(&theirs).ok();
        add(&mut counts, "emend_written", u64::from(emend.is_some()));
        add(&mut counts, "lo_written", u64::from(lo.is_some()));
        let mut lists = Vec::new();
        if let (Some(emend), Some(lo)) = (&emend, &lo) {
            match (book(emend), book(lo)) {
                (Ok((a_order, a, a_shape)), Ok((b_order, b, b_shape))) => {
                    add(&mut counts, "compared", 1);
                    add(
                        &mut counts,
                        "sheets_same_order",
                        u64::from(a_order == b_order),
                    );
                    compare(&a, &b, &mut counts, &mut lists);
                    causes(
                        &a,
                        &b,
                        &a_shape,
                        &b_shape,
                        input_names.get(*id).copied(),
                        &mut counts,
                    );
                }
                _ => add(&mut counts, "unreadable", 1),
            }
        }
        for key in KEYS.iter().copied().chain(["unreadable"]) {
            let n = counts.get(key).copied().unwrap_or(0);
            if key == "unreadable" && n == 0 {
                continue;
            }
            let _ = writeln!(stdout, "{id}\t{edit}\t{key}\t{n}");
            let group = if id.starts_with("gen-") {
                "generated"
            } else {
                "corpus"
            };
            add(
                totals.entry(format!("{group}\t{edit}")).or_default(),
                key,
                n,
            );
        }
        if id.starts_with("gen-") {
            for (place, a, b) in lists {
                let _ = writeln!(stdout, "{id}\t{edit}\tlist\t{place}\temend=[{a}]\tlo=[{b}]");
            }
        }
    }
    for (group, counts) in &totals {
        for key in KEYS.iter().copied().chain(["unreadable"]) {
            let _ = writeln!(
                stdout,
                "total\t{group}\t{key}\t{}",
                counts.get(key).copied().unwrap_or(0)
            );
        }
    }
    let _ = writeln!(stdout, "summary\tpairs\t{pairs}");
    ExitCode::SUCCESS
}

/// A place a text is read from: a cell formula, a defined name or a rule
/// formula, keyed by its sheet's name (never printed for the corpus).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Place {
    Cell {
        sheet: String,
        cell: String,
    },
    Name {
        name: String,
        scope: Option<String>,
    },
    Rule {
        sheet: String,
        kind: String,
        sqref: String,
        slot: usize,
    },
    /// A hyperlink's `location`, read only by the sheet comparison
    /// (`specs/0056`, P3 point 3).
    Link {
        sheet: String,
        cell: String,
    },
}

impl Place {
    /// The place's kind as a count's key ends (ruling H 4).
    fn key(&self) -> &'static str {
        match self {
            Place::Cell { .. } => "cell",
            Place::Name { .. } => "name",
            Place::Rule { .. } => "rule",
            Place::Link { .. } => "link",
        }
    }

    fn is_rule(&self) -> bool {
        matches!(self, Place::Rule { .. })
    }

    /// A generated workbook's place as printed.
    fn shown(&self) -> String {
        match self {
            Place::Cell { sheet, cell } => format!("cell {sheet}!{cell}"),
            Place::Name { name, scope } => {
                format!("name {name}@{}", scope.as_deref().unwrap_or("-"))
            }
            Place::Rule {
                sheet,
                kind,
                sqref,
                slot,
            } => format!("rule {sheet} {kind} {sqref} #{slot}"),
            Place::Link { sheet, cell } => format!("link {sheet}!{cell}"),
        }
    }
}

/// One reference span or `#REF!`, normalised.
#[derive(Clone, Debug)]
pub(crate) struct Item {
    pub(crate) text: String,
    removed: bool,
    form: Option<refs::Form>,
}

/// Two items are equal by their text and removed flag; the lexer's form is
/// left out, so a whole-axis area equals its short form (ruling I 1).
impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text && self.removed == other.removed
    }
}

impl Eq for Item {}

/// The reference list of a text, or `None` when the lexer cannot read it.
pub(crate) fn items(text: &str) -> Option<Vec<Item>> {
    let spans = refs::spans(text).ok()?;
    let mut out = Vec::new();
    for span in &spans {
        let written = &text[span.range.clone()];
        match &span.kind {
            Kind::Reference(reference) => {
                let (qualifier, rest) = match &span.qualifier {
                    Some(q) => {
                        let raw = &text[q.range.clone()];
                        let name = if q.quoted && raw.len() >= 2 {
                            raw[1..raw.len() - 1].replace("''", "'")
                        } else {
                            raw.to_string()
                        };
                        let name = match q.sheets {
                            Sheets::Deleted => "#REF!".to_string(),
                            _ => name.to_ascii_uppercase(),
                        };
                        let after = text[q.range.end..span.range.end].trim_start_matches('!');
                        (Some(name), after)
                    }
                    None => (None, written),
                };
                let body = whole_form(reference).unwrap_or_else(|| rest.to_ascii_uppercase());
                let text = match qualifier {
                    Some(q) => format!("{q}!{body}"),
                    None => body,
                };
                out.push(Item {
                    removed: false,
                    form: Some(reference.form),
                    text,
                });
            }
            Kind::Text => {
                for _ in written.to_ascii_uppercase().matches("#REF!") {
                    out.push(Item {
                        text: "#REF!".to_string(),
                        removed: true,
                        form: None,
                    });
                }
            }
            _ => {}
        }
    }
    Some(out)
}

/// An area covering every column of its rows in the whole-row form, and
/// one covering every row of its columns in the whole-column form, each
/// component's `$` kept (ruling H 2); `None` for any other reference.
fn whole_form(reference: &refs::Reference) -> Option<String> {
    if reference.form != refs::Form::Area {
        return None;
    }
    let on = |axis: Axis| -> Vec<&refs::Component> {
        reference
            .components
            .iter()
            .filter(|c| c.axis == axis)
            .collect()
    };
    let (columns, rows) = (on(Axis::Column), on(Axis::Row));
    let [c1, c2] = columns.as_slice() else {
        return None;
    };
    let [r1, r2] = rows.as_slice() else {
        return None;
    };
    let whole = |a: &refs::Component, b: &refs::Component, last: u32| {
        a.index.min(b.index) == 1 && a.index.max(b.index) == last
    };
    let dollar = |c: &refs::Component| if c.absolute { "$" } else { "" };
    if whole(c1, c2, 16_384) {
        Some(format!(
            "{}{}:{}{}",
            dollar(r1),
            r1.index,
            dollar(r2),
            r2.index
        ))
    } else if whole(r1, r2, 1_048_576) {
        Some(format!(
            "{}{}:{}{}",
            dollar(c1),
            letters(i64::from(c1.index)),
            dollar(c2),
            letters(i64::from(c2.index))
        ))
    } else {
        None
    }
}

/// A normalised reference's text after its qualifier's `!`, or all of it.
fn after_qualifier(text: &str) -> &str {
    text.rsplit_once('!').map_or(text, |(_, body)| body)
}

pub(crate) fn shown(list: &Option<Vec<Item>>) -> String {
    match list {
        Some(list) => list
            .iter()
            .map(|i| i.text.as_str())
            .collect::<Vec<_>>()
            .join(" "),
        None => "unreadable".to_string(),
    }
}

/// The two outputs' places against each other.
pub(crate) fn compare(
    a: &BTreeMap<Place, String>,
    b: &BTreeMap<Place, String>,
    counts: &mut Counts,
    lists: &mut Vec<(String, String, String)>,
) {
    compare_with(a, b, None, counts, lists);
}

/// [`compare`], with `renamed` set by the sheet comparison to the name a
/// rename gives, in upper case (empty for a removal), and LibreOffice's
/// sheet order: a differing text whose references agree but for a
/// qualifier's sheet name is counted as `kind_qualifier` before
/// `kind_other`; also by list (`kind_qualifier_cell`, `_name`, `_rule`);
/// by which side alone names the new name there
/// (`kind_qualifier_emend_new`, `kind_qualifier_lo_new` or
/// `kind_qualifier_neither`); and, where emend's alone does, each of
/// LibreOffice's qualifiers that differ by what they name: a deleted sheet
/// (`kind_qualifier_lo_deleted`), a sheet its workbook holds
/// (`kind_qualifier_lo_present`) or a sheet its workbook does not hold
/// (`kind_qualifier_lo_absent`); the count does not test which sheet that
/// is (`specs/0056`, P3 point 4, and ruling I 1).
pub(crate) fn compare_with(
    a: &BTreeMap<Place, String>,
    b: &BTreeMap<Place, String>,
    renamed: Option<(&str, &[String])>,
    counts: &mut Counts,
    lists: &mut Vec<(String, String, String)>,
) {
    for (place, text) in a {
        let Some(other) = b.get(place) else {
            add(counts, "one_only", 1);
            add(counts, &format!("one_only_emend_{}", place.key()), 1);
            lists.push((place.shown(), shown(&items(text)), "absent".to_string()));
            continue;
        };
        add(counts, "texts_compared", 1);
        let (x, y) = (items(text), items(other));
        if x.is_some() && x == y {
            add(counts, "texts_equal", 1);
            continue;
        }
        add(counts, "texts_differing", 1);
        lists.push((place.shown(), shown(&x), shown(&y)));
        let kind = match (&x, &y) {
            _ if place.is_rule() => "kind_rule",
            (Some(x), Some(y))
                if x.iter().filter(|i| i.removed).count()
                    != y.iter().filter(|i| i.removed).count() =>
            {
                "kind_removed_kept"
            }
            (Some(x), Some(y))
                if x.len() == y.len()
                    && x.iter().zip(y).any(|(p, q)| {
                        p != q
                            && [p.form, q.form].iter().any(|f| {
                                matches!(
                                    f,
                                    Some(refs::Form::Area | refs::Form::Columns | refs::Form::Rows)
                                )
                            })
                    }) =>
            {
                "kind_area_shape"
            }
            (Some(x), Some(y))
                if renamed.is_some()
                    && x.len() == y.len()
                    && x.iter().zip(y).all(|(p, q)| {
                        p.removed == q.removed
                            && after_qualifier(&p.text) == after_qualifier(&q.text)
                    }) =>
            {
                let (new, lo_order) = renamed.unwrap_or_default();
                let names = |list: &[Item]| {
                    !new.is_empty()
                        && list
                            .iter()
                            .any(|i| i.text.rsplit_once('!').is_some_and(|(q, _)| q == new))
                };
                let side = match (names(x), names(y)) {
                    (true, false) => "kind_qualifier_emend_new",
                    (false, true) => "kind_qualifier_lo_new",
                    _ => "kind_qualifier_neither",
                };
                add(counts, side, 1);
                add(counts, &format!("kind_qualifier_{}", place.key()), 1);
                if side == "kind_qualifier_emend_new" {
                    for (p, q) in x.iter().zip(y) {
                        let Some((sheet, _)) = q.text.rsplit_once('!') else {
                            continue;
                        };
                        if p.text == q.text {
                            continue;
                        }
                        let what = if sheet.starts_with('#') {
                            "kind_qualifier_lo_deleted"
                        } else if lo_order.iter().any(|s| s == sheet) {
                            "kind_qualifier_lo_present"
                        } else {
                            "kind_qualifier_lo_absent"
                        };
                        add(counts, what, 1);
                    }
                }
                "kind_qualifier"
            }
            _ => "kind_other",
        };
        add(counts, kind, 1);
    }
    for (place, text) in b {
        if !a.contains_key(place) {
            add(counts, "one_only", 1);
            add(counts, &format!("one_only_lo_{}", place.key()), 1);
            lists.push((place.shown(), "absent".to_string(), shown(&items(text))));
        }
    }
}

/// Why each text stands on one side only, by shape and never content
/// (ruling I 2): `a` emend's places, `b` LibreOffice's, `input_names` the
/// input's count of defined names when it was read.
pub(crate) fn causes(
    a: &BTreeMap<Place, String>,
    b: &BTreeMap<Place, String>,
    a_shape: &Shape,
    b_shape: &Shape,
    input_names: Option<u64>,
    counts: &mut Counts,
) {
    let emend_only_names = a
        .keys()
        .filter(|place| matches!(place, Place::Name { .. }) && !b.contains_key(*place))
        .count() as u64;
    for place in b.keys().filter(|place| !a.contains_key(*place)) {
        let key = match place {
            Place::Rule {
                sheet,
                kind,
                sqref,
                slot,
            } => {
                let first = Place::Rule {
                    sheet: sheet.clone(),
                    kind: kind.clone(),
                    sqref: sqref.clone(),
                    slot: 0,
                };
                let no_ref = items(&b[place]).is_some_and(|list| list.is_empty());
                let element = a_shape
                    .rules
                    .get(&(sheet.clone(), kind.clone(), sqref.clone()));
                if *slot > 0 && no_ref && a.contains_key(&first) {
                    "cause_lo_rule_second_no_ref"
                } else if element.is_some_and(|slots| slots.is_empty()) {
                    // Emend's side has the same rule element and it holds
                    // no formula at all, so none in this slot (ruling K 1).
                    "cause_lo_rule_emend_rule_no_formula"
                } else if element.is_some_and(|slots| slots.contains(slot)) {
                    // The same element holds a formula in this slot
                    // (ruling K 1's new key).
                    "cause_lo_rule_emend_rule_has_formula"
                } else if !a.keys().any(|other| {
                    matches!(other, Place::Rule { sheet: s, kind: k, sqref: q, .. }
                        if s == sheet && k == kind && q == sqref)
                }) {
                    "cause_lo_rule_sqref_absent"
                } else {
                    "cause_lo_rule_neither"
                }
            }
            Place::Cell { sheet, cell } => {
                if a_shape.in_array(sheet, cell) {
                    "cause_lo_cell_in_array"
                } else if a_shape.booleans.contains(&(sheet.clone(), cell.clone())) {
                    // A boolean value cell where LibreOffice writes a
                    // formula: a cause seen by shape, its own key.
                    "cause_lo_cell_emend_boolean"
                } else if a_shape.cells.contains(&(sheet.clone(), cell.clone())) {
                    "cause_lo_cell_no_formula"
                } else {
                    "cause_lo_cell_absent"
                }
            }
            Place::Name { .. } => "cause_unlisted",
            // A location LibreOffice writes on a sheet where emend's side
            // has none at all, or the rest.
            Place::Link { sheet, .. } => {
                if a.keys()
                    .any(|other| matches!(other, Place::Link { sheet: s, .. } if s == sheet))
                {
                    "cause_unlisted"
                } else {
                    "cause_lo_link_emend_none_on_sheet"
                }
            }
        };
        add(counts, key, 1);
    }
    for place in a.keys().filter(|place| !b.contains_key(*place)) {
        let key = match place {
            // A location emend writes on a sheet where LibreOffice writes
            // none at all, or the rest.
            Place::Link { sheet, .. } => {
                if b.keys()
                    .any(|other| matches!(other, Place::Link { sheet: s, .. } if s == sheet))
                {
                    "cause_unlisted"
                } else {
                    "cause_emend_link_lo_none_on_sheet"
                }
            }
            Place::Name { .. } => {
                if input_names
                    .is_some_and(|n| n >= b_shape.names && n - b_shape.names == emend_only_names)
                {
                    "cause_emend_name_fewer_in_lo"
                } else {
                    "cause_emend_name_not"
                }
            }
            _ => "cause_unlisted",
        };
        add(counts, key, 1);
    }
}

/// An array formula's sheet and its range's two corners, `(row, column)`.
type Array = (String, (i64, i64), (i64, i64));

/// What a workbook holds besides its texts, read for the causes of a text
/// on one side only (ruling I 2): every cell element by sheet, the ranges of
/// array formulas by sheet, and the count of defined names.
#[derive(Default)]
pub(crate) struct Shape {
    cells: std::collections::BTreeSet<(String, String)>,
    arrays: Vec<Array>,
    /// Every rule element by (sheet, kind, `sqref`), and the slots in it
    /// that hold a formula element (ruling K 1).
    rules: BTreeMap<(String, String, String), std::collections::BTreeSet<usize>>,
    booleans: std::collections::BTreeSet<(String, String)>,
    pub(crate) names: u64,
}

impl Shape {
    fn in_array(&self, sheet: &str, cell: &str) -> bool {
        let Some((r, c)) = cell_of(cell) else {
            return false;
        };
        self.arrays.iter().any(|(s, (r1, c1), (r2, c2))| {
            s == sheet && (*r1..=*r2).contains(&r) && (*c1..=*c2).contains(&c)
        })
    }
}

/// A workbook's sheet names in order and its places' texts.
#[cfg(test)]
#[allow(clippy::type_complexity)]
fn places(data: &[u8]) -> Result<(Vec<String>, BTreeMap<Place, String>), ()> {
    book(data).map(|(order, places, _)| (order, places))
}

/// The sheet names, the places' texts and the workbook's [`Shape`] (`places` reads the first two).
#[allow(clippy::type_complexity)]
fn book(data: &[u8]) -> Result<(Vec<String>, BTreeMap<Place, String>, Shape), ()> {
    book_with(data, false)
}

/// [`book`], with each worksheet's hyperlink locations read as places too
/// when `links` is set (the sheet comparison).
#[allow(clippy::type_complexity)]
pub(crate) fn book_with(
    data: &[u8],
    links: bool,
) -> Result<(Vec<String>, BTreeMap<Place, String>, Shape), ()> {
    let mut shape = Shape::default();
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(|_| ())?;
    let book = read_entry(&mut zip, "xl/workbook.xml")?;
    let rels = read_entry(&mut zip, "xl/_rels/workbook.xml.rels")?;
    let mut targets: BTreeMap<String, String> = BTreeMap::new();
    let mut reader = Reader::from_reader(rels.as_slice());
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf).map_err(|_| ())? {
            Event::Start(e) | Event::Empty(e)
                if e.local_name().as_ref().as_bytes() == b"Relationship" =>
            {
                if let (Some(id), Some(target)) = (attr(&e, b"Id"), attr(&e, b"Target")) {
                    let part = match target.strip_prefix('/') {
                        Some(absolute) => absolute.to_string(),
                        None => format!("xl/{target}"),
                    };
                    targets.insert(id, part);
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    let mut order = Vec::new();
    let mut sheets: Vec<(String, String)> = Vec::new();
    let mut out = BTreeMap::new();
    let mut reader = Reader::from_reader(book.as_slice());
    let mut capture: Option<(String, Option<String>, String)> = None;
    loop {
        match reader.read_event_into(&mut buf).map_err(|_| ())? {
            Event::Start(e) | Event::Empty(e) if e.local_name().as_ref().as_bytes() == b"sheet" => {
                let name = attr(&e, b"name").unwrap_or_default();
                order.push(name.to_ascii_uppercase());
                if let Some(part) = attr(&e, b"id").and_then(|id| targets.get(&id).cloned()) {
                    sheets.push((name, part));
                }
            }
            Event::Start(e) if e.local_name().as_ref().as_bytes() == b"definedName" => {
                capture = Some((
                    attr(&e, b"name").unwrap_or_default().to_ascii_uppercase(),
                    attr(&e, b"localSheetId"),
                    String::new(),
                ));
            }
            Event::Text(t) => {
                if let Some(c) = capture.as_mut() {
                    c.2.push_str(t.as_ref());
                }
            }
            Event::CData(t) => {
                if let Some(c) = capture.as_mut() {
                    c.2.push_str(&AsRef::<str>::as_ref(&t).replace('&', "&amp;"));
                }
            }
            Event::GeneralRef(r) => {
                if let Some(c) = capture.as_mut() {
                    c.2.push('&');
                    c.2.push_str(r.as_ref());
                    c.2.push(';');
                }
            }
            Event::End(e) if e.local_name().as_ref().as_bytes() == b"definedName" => {
                if let Some((name, scope, raw)) = capture.take() {
                    shape.names += 1;
                    let text = quick_xml::escape::unescape(&raw)
                        .map_err(|_| ())?
                        .into_owned();
                    // A scope is the sheet's name, so both outputs key alike.
                    let scope = scope
                        .and_then(|i| i.parse::<usize>().ok())
                        .and_then(|i| order.get(i).cloned());
                    out.insert(Place::Name { name, scope }, text);
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    for (sheet, part) in sheets {
        let Ok(bytes) = read_entry(&mut zip, &part) else {
            continue;
        };
        sheet_places(
            &sheet.to_ascii_uppercase(),
            &bytes,
            links,
            &mut out,
            &mut shape,
        )?;
    }
    Ok((order, out, shape))
}

/// A shared formula's `si` and whether it is the master.
type Group = Option<(String, bool)>;

/// One worksheet's cell formulas and rule formulas.
fn sheet_places(
    sheet: &str,
    data: &[u8],
    links: bool,
    out: &mut BTreeMap<Place, String>,
    shape: &mut Shape,
) -> Result<(), ()> {
    let mut reader = Reader::from_reader(data);
    let mut buf = Vec::new();
    let mut stack: Vec<Vec<u8>> = Vec::new();
    let mut cell: Option<String> = None;
    // The rule element open: its kind and sqref, and the next slot in it.
    let mut rule: Option<(String, String, usize)> = None;
    let mut capture: Option<(usize, Place, Group, String)> = None;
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
                let mut place = None;
                let mut group = None;
                if in_ext {
                } else if links && local == b"hyperlink" && parent == Some(b"hyperlinks") {
                    if let (Some(at), Some(location)) = (attr(e, b"ref"), attr(e, b"location")) {
                        out.insert(
                            Place::Link {
                                sheet: sheet.to_string(),
                                cell: at.to_ascii_uppercase(),
                            },
                            location,
                        );
                    }
                } else if local == b"c" {
                    cell = attr(e, b"r");
                    if let Some(c) = &cell {
                        let key = (sheet.to_string(), c.to_ascii_uppercase());
                        if attr(e, b"t").as_deref() == Some("b") {
                            shape.booleans.insert(key.clone());
                        }
                        shape.cells.insert(key);
                    }
                } else if local == b"f" && parent == Some(b"c") {
                    if attr(e, b"t").as_deref() == Some("array")
                        && let Some(range) = attr(e, b"ref")
                    {
                        let (a, b) = range.split_once(':').unwrap_or((&range, &range));
                        if let (Some(a), Some(b)) = (cell_of(a), cell_of(b)) {
                            shape.arrays.push((sheet.to_string(), a, b));
                        }
                    }
                    if let Some(c) = cell.clone() {
                        let shared = attr(e, b"t").as_deref() == Some("shared");
                        group = attr(e, b"si")
                            .filter(|_| shared)
                            .map(|si| (si, attr(e, b"ref").is_some()));
                        place = Some(Place::Cell {
                            sheet: sheet.to_string(),
                            cell: c.to_ascii_uppercase(),
                        });
                    }
                } else if local == b"conditionalFormatting" || local == b"dataValidation" {
                    let kind = String::from_utf8_lossy(&local).into_owned();
                    let sqref = attr(e, b"sqref").unwrap_or_default().to_ascii_uppercase();
                    shape
                        .rules
                        .entry((sheet.to_string(), kind.clone(), sqref.clone()))
                        .or_default();
                    rule = Some((kind, sqref, 0));
                } else if ((local == b"formula" && parent == Some(b"cfRule"))
                    || ((local == b"formula1" || local == b"formula2")
                        && parent == Some(b"dataValidation")))
                    && let Some((kind, sqref, slot)) = rule.as_mut()
                {
                    place = Some(Place::Rule {
                        sheet: sheet.to_string(),
                        kind: kind.clone(),
                        sqref: sqref.clone(),
                        slot: *slot,
                    });
                    shape
                        .rules
                        .entry((sheet.to_string(), kind.clone(), sqref.clone()))
                        .or_default()
                        .insert(*slot);
                    *slot += 1;
                }
                if empty {
                    if let (Some(Place::Cell { cell, .. }), Some((si, false))) = (place, group) {
                        members.push((cell, si));
                    }
                } else {
                    stack.push(local);
                    if let Some(place) = place {
                        capture = Some((stack.len(), place, group, String::new()));
                    }
                }
            }
            Event::Text(ref t) => {
                if let Some(c) = capture.as_mut() {
                    c.3.push_str(t.as_ref());
                }
            }
            Event::CData(ref t) => {
                if let Some(c) = capture.as_mut() {
                    c.3.push_str(&AsRef::<str>::as_ref(&t).replace('&', "&amp;"));
                }
            }
            Event::GeneralRef(ref r) => {
                if let Some(c) = capture.as_mut() {
                    c.3.push('&');
                    c.3.push_str(r.as_ref());
                    c.3.push(';');
                }
            }
            Event::End(_) => {
                if let Some((depth, place, group, raw)) = capture.take() {
                    if depth == stack.len() {
                        let text = quick_xml::escape::unescape(&raw)
                            .map_err(|_| ())?
                            .into_owned();
                        match (&place, group) {
                            (Place::Cell { cell, .. }, Some((si, false))) if text.is_empty() => {
                                members.push((cell.clone(), si));
                            }
                            (Place::Cell { cell, .. }, Some((si, true))) => {
                                if let Some(at) = cell_of(cell) {
                                    masters.insert(si, (at, text.clone()));
                                }
                                out.insert(place, text);
                            }
                            _ => {
                                out.insert(place, text);
                            }
                        }
                    } else {
                        capture = Some((depth, place, group, raw));
                    }
                }
                match stack.pop().as_deref() {
                    Some(b"c") => cell = None,
                    Some(b"conditionalFormatting") | Some(b"dataValidation") => rule = None,
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    for (cell, si) in members {
        let text = match (masters.get(&si), cell_of(&cell)) {
            (Some(((row, col), master)), Some((r, c))) => {
                translated(master, r - row, c - col).unwrap_or_else(|| "#UNTRANSLATABLE".into())
            }
            _ => "#NOMASTER".into(),
        };
        out.insert(
            Place::Cell {
                sheet: sheet.to_string(),
                cell,
            },
            text,
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(text: &str) -> Vec<String> {
        items(text).unwrap().into_iter().map(|i| i.text).collect()
    }

    #[test]
    fn a_list_folds_the_sheet_name_and_the_reference_and_keeps_dollars() {
        assert_eq!(
            texts("SUM('Data Set'!b2:$B$5)+a1"),
            ["DATA SET!B2:$B$5", "A1"]
        );
        assert_eq!(texts("'It''s'!A1"), ["IT'S!A1"]);
        assert_eq!(texts("#REF!+#ref!A1"), ["#REF!", "#REF!!A1"]);
    }

    #[test]
    fn an_area_over_a_whole_axis_reads_as_the_short_form() {
        assert_eq!(texts("SUM(B1:b1048576)"), ["B:B"]);
        assert_eq!(texts("SUM($B$1048576:$C$1)"), ["$B:$C"]);
        assert_eq!(texts("A3:XFD3+'x'!$A$4:$XFD5"), ["3:3", "X!$4:5"]);
        assert_eq!(texts("$A$1:$XFD$1048576"), ["$1:$1048576"]);
        // One short of the whole axis stays an area.
        assert_eq!(texts("B1:B1048575+A3:XFC3"), ["B1:B1048575", "A3:XFC3"]);
    }

    #[test]
    fn a_shared_member_reads_as_the_crate_writes_it_alone() {
        // Two groups below an insertion at row 2: the first moves whole and
        // stays shared (the crate's agreement); the second reaches above
        // the edit and is unshared. The same cells written with each
        // member's own text go through the same edit; the tool's reading of
        // the shared output must equal the crate's own per-cell repair.
        let shared = rows(&[
            ("A5", "<f t=\"shared\" ref=\"A5:A7\" si=\"0\">B5*2+$C$1</f>"),
            ("A6", "<f t=\"shared\" si=\"0\"/>"),
            ("A7", "<f t=\"shared\" si=\"0\"/>"),
            ("C5", "<f t=\"shared\" ref=\"C5:C7\" si=\"1\">D1+D5</f>"),
            ("C6", "<f t=\"shared\" si=\"1\"/>"),
            ("C7", "<f t=\"shared\" si=\"1\"/>"),
        ]);
        let plain = rows(&[
            ("A5", "<f>B5*2+$C$1</f>"),
            ("A6", "<f>B6*2+$C$1</f>"),
            ("A7", "<f>B7*2+$C$1</f>"),
            ("C5", "<f>D1+D5</f>"),
            ("C6", "<f>D2+D6</f>"),
            ("C7", "<f>D3+D7</f>"),
        ]);
        let part = b"xl/worksheets/sheet1.xml";
        let mut read = Vec::new();
        for body in [shared, plain] {
            let input = workbook(&[("S", &body)], "").unwrap();
            let (output, _) = shifted(&input, part, false, true).unwrap();
            let sheet = {
                let mut zip = ZipArchive::new(Cursor::new(output.as_slice())).unwrap();
                String::from_utf8(read_entry(&mut zip, "xl/worksheets/sheet1.xml").unwrap())
                    .unwrap()
            };
            read.push((places(&output).unwrap().1, sheet));
        }
        let ((shared, shared_xml), (plain, _)) = (&read[0], &read[1]);
        assert_eq!(
            shared_xml.matches("si=\"0\"").count(),
            3,
            "the first group stays shared"
        );
        assert_eq!(
            shared_xml.matches("si=\"1\"").count(),
            0,
            "the second group is unshared"
        );
        assert_eq!(shared.len(), 6);
        assert_eq!(shared, plain);
        let cell = |c: &str| Place::Cell {
            sheet: "S".into(),
            cell: c.into(),
        };
        assert_eq!(shared[&cell("A8")], "B8*2+$C$1");
        assert_eq!(shared[&cell("C6")], "D1+D6");
        assert_eq!(shared[&cell("C7")], "D3+D7");
        assert_eq!(shared[&cell("C8")], "D4+D8");
    }

    #[test]
    fn the_generated_workbooks_open_and_each_has_a_sample_sheet() {
        for id in GENERATED {
            let bytes = generated(id).unwrap();
            assert!(sample(&bytes, true).is_some(), "{id}");
            let (_, places) = places(&bytes).unwrap();
            assert!(!places.is_empty(), "{id}");
        }
        assert!(generated("gen-none").is_err());
    }

    #[test]
    fn a_whole_axis_area_equals_its_short_form_in_the_comparison() {
        let cell = Place::Cell {
            sheet: "S".into(),
            cell: "A1".into(),
        };
        let a = BTreeMap::from([(cell.clone(), "SUM(B1:B1048576)".to_string())]);
        let b = BTreeMap::from([(cell, "SUM(B:B)".to_string())]);
        let (mut counts, mut lists) = (Counts::new(), Vec::new());
        compare(&a, &b, &mut counts, &mut lists);
        assert_eq!(counts.get("texts_equal"), Some(&1));
        assert_eq!(counts.get("texts_differing"), None);
        assert!(lists.is_empty());
    }

    #[test]
    fn a_text_on_one_side_only_is_counted_by_its_cause() {
        let cell = |c: &str| Place::Cell {
            sheet: "S".into(),
            cell: c.into(),
        };
        let rule = |q: &str, slot| Place::Rule {
            sheet: "S".into(),
            kind: "dataValidation".into(),
            sqref: q.into(),
            slot,
        };
        let name = |n: &str| Place::Name {
            name: n.into(),
            scope: None,
        };
        let a = BTreeMap::from([
            (rule("C1", 0), "A1".to_string()),
            (rule("D1", 0), "A1".to_string()),
            (name("X"), "S!A1".to_string()),
        ]);
        let b = BTreeMap::from([
            (rule("C1", 0), "A1".to_string()),
            (rule("C1", 1), "0".to_string()),
            (rule("D1", 1), "B2".to_string()),
            (rule("E1", 0), "0".to_string()),
            (cell("B2"), "A1".to_string()),
            (cell("C3"), "A1".to_string()),
            (cell("H9"), "A1".to_string()),
            (cell("K1"), "TRUE()".to_string()),
            (rule("F1", 0), "0".to_string()),
            (name("Y"), "S!A1".to_string()),
        ]);
        let mut shape = Shape::default();
        shape.arrays.push(("S".into(), (1, 1), (2, 2)));
        shape.cells.insert(("S".into(), "C3".into()));
        shape.cells.insert(("S".into(), "K1".into()));
        shape.booleans.insert(("S".into(), "K1".into()));
        shape.rules.insert(
            ("S".into(), "dataValidation".into(), "F1".into()),
            Default::default(),
        );
        let lo = Shape {
            names: 1,
            ..Shape::default()
        };
        let mut counts = Counts::new();
        causes(&a, &b, &shape, &lo, Some(2), &mut counts);
        let get = |k: &str| counts.get(k).copied().unwrap_or(0);
        assert_eq!(
            [
                get("cause_lo_rule_second_no_ref"),
                get("cause_lo_rule_emend_rule_no_formula"),
                get("cause_lo_rule_emend_rule_has_formula"),
                get("cause_lo_rule_sqref_absent"),
                get("cause_lo_rule_neither"),
                get("cause_lo_cell_in_array"),
                get("cause_lo_cell_emend_boolean"),
                get("cause_lo_cell_no_formula"),
                get("cause_lo_cell_absent"),
                get("cause_emend_name_fewer_in_lo"),
                get("cause_emend_name_not"),
                get("cause_unlisted"),
            ],
            // Unlisted: LibreOffice's name Y and emend's D1 first formula.
            [1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 0, 2]
        );
        let mut counts = Counts::new();
        causes(&a, &b, &shape, &lo, Some(1), &mut counts);
        assert_eq!(counts.get("cause_emend_name_not"), Some(&1));
    }

    /// The rule cause of one LibreOffice-only formula at `slot` of the data
    /// validation `C1:C5`, given emend's places and the slots emend's
    /// element holds (`None`: no such element).
    fn rule_cause(
        emend: &[(usize, &str)],
        slots: Option<&[usize]>,
        slot: usize,
        text: &str,
    ) -> Counts {
        let rule = |q: &str, slot| Place::Rule {
            sheet: "S".into(),
            kind: "dataValidation".into(),
            sqref: q.into(),
            slot,
        };
        let a: BTreeMap<Place, String> = emend
            .iter()
            .map(|(s, t)| (rule("C1:C5", *s), t.to_string()))
            .collect();
        let b = BTreeMap::from([(rule("C1:C5", slot), text.to_string())]);
        let mut shape = Shape::default();
        if let Some(slots) = slots {
            shape.rules.insert(
                ("S".into(), "dataValidation".into(), "C1:C5".into()),
                slots.iter().copied().collect(),
            );
        }
        let mut counts = Counts::new();
        causes(&a, &b, &shape, &Shape::default(), Some(0), &mut counts);
        counts
    }

    fn only(counts: &Counts, key: &str) {
        assert_eq!(counts.get(key), Some(&1), "{key}");
        let rule_keys: u64 = counts
            .iter()
            .filter(|(k, _)| k.starts_with("cause_lo_rule_"))
            .map(|(_, n)| n)
            .sum();
        assert_eq!(rule_keys, 1, "{key}: one rule cause only");
    }

    #[test]
    fn the_rule_cause_second_no_ref() {
        // Emend has the first formula; LibreOffice adds a second with no
        // reference.
        only(
            &rule_cause(&[(0, "A1")], Some(&[0]), 1, "0"),
            "cause_lo_rule_second_no_ref",
        );
    }

    #[test]
    fn the_rule_cause_emend_rule_no_formula() {
        // Emend's element holds no formula; LibreOffice writes one.
        only(
            &rule_cause(&[], Some(&[]), 0, "0"),
            "cause_lo_rule_emend_rule_no_formula",
        );
    }

    #[test]
    fn the_rule_cause_emend_rule_has_formula() {
        // Emend's element holds a formula element in the same slot, which
        // gives no place (two elements under one key, say).
        only(
            &rule_cause(&[], Some(&[0]), 0, "B2"),
            "cause_lo_rule_emend_rule_has_formula",
        );
    }

    #[test]
    fn the_rule_cause_sqref_absent() {
        only(
            &rule_cause(&[], None, 0, "B2"),
            "cause_lo_rule_sqref_absent",
        );
    }

    #[test]
    fn the_rule_cause_neither() {
        // Emend's element holds its first formula only; LibreOffice's
        // second holds a reference, so it is not the second-no-ref case.
        only(
            &rule_cause(&[(0, "A1")], Some(&[0]), 1, "B2"),
            "cause_lo_rule_neither",
        );
    }

    #[test]
    fn a_differing_list_is_counted_by_kind_and_a_one_sided_text_apart() {
        let cell = |c: &str| Place::Cell {
            sheet: "S".into(),
            cell: c.into(),
        };
        let rule = Place::Rule {
            sheet: "S".into(),
            kind: "dataValidation".into(),
            sqref: "A1".into(),
            slot: 0,
        };
        let a = BTreeMap::from([
            (cell("A1"), "B1:B9".to_string()),
            (cell("A2"), "C3".to_string()),
            (cell("A3"), "D4".to_string()),
            (cell("A4"), "E5".to_string()),
            (rule.clone(), "A1".to_string()),
        ]);
        let b = BTreeMap::from([
            (cell("A1"), "B:B".to_string()),
            (cell("A2"), "#REF!".to_string()),
            (cell("A3"), "D5".to_string()),
            (cell("A5"), "E5".to_string()),
            (rule, "#REF!".to_string()),
        ]);
        let (mut counts, mut lists) = (Counts::new(), Vec::new());
        compare(&a, &b, &mut counts, &mut lists);
        let get = |k: &str| counts.get(k).copied().unwrap_or(0);
        assert_eq!(
            [
                get("texts_compared"),
                get("texts_equal"),
                get("texts_differing"),
                get("one_only")
            ],
            [4, 0, 4, 2]
        );
        assert_eq!(
            [
                get("kind_area_shape"),
                get("kind_removed_kept"),
                get("kind_other"),
                get("kind_rule")
            ],
            [1, 1, 1, 1]
        );
        assert_eq!(lists.len(), 6);
    }
}
