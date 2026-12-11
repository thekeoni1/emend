//! The LibreOffice comparison of `specs/0056-reference-repair-sheets.md`,
//! P3, on part 2's route: three modes of `ref-survey`.
//!
//! - `--lo-sheets-generate <dir>` writes the sample's five generated,
//!   fictional workbooks: part 2's four (`lo::GENERATED`) and `gen-sheet`,
//!   whose second sheet holds a chart series, a hyperlink and formulas
//!   naming its first sheet, with a defined name on the first sheet.
//! - `--lo-sheets-prepare <corpus> <generated> <out>` picks part 2's sample
//!   (`lo::sample`: per corpus workbook the first worksheet part 2's round
//!   trip writes on the row axis, per generated workbook its first sheet),
//!   and writes emend's two outputs of each member with the repair on:
//!   `<out>/emend/<id>-rename.xlsx` (the sheet renamed to
//!   `sheet_runs::FIXED`) and `<out>/emend/<id>-remove.xlsx` (the sheet
//!   removed), each from the input, and one line of `<out>/plan.tsv` per
//!   edit: the id, the input's file name, the sheet's position from 0, the
//!   edit, and `written` or `refused`. A refusal's message goes to
//!   `<out>/refusals.tsv` (the id, the edit, where it came: `open`, `call`
//!   or `write`, and the message) and is never printed; stdout says
//!   `<id> <edit> refused_at <where>`. `tools/ref-survey/lo/run.sh` then has LibreOffice
//!   perform the same edits, and skips an edit emend refused.
//! - `--lo-sheets-compare <out>` compares each pair as `--lo-compare` does
//!   (cell formulas, defined names and rule formulas, by their reference
//!   lists, with part 2's normalisation), with each hyperlink location read
//!   as a place too, and the chart series formulas of each side compared
//!   as two lists, by their reference lists.
//!
//! It prints ids, edits, keys, counts and booleans: never a formula's text,
//! a sheet name, a defined name, a message or a file name of the corpus.
//! For a generated workbook alone, whose content is fictional, it prints
//! each differing text's place and its two lists, and each series list.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Cursor, Write};
use std::path::Path;
use std::process::ExitCode;

use emend::package::Package;
use quick_xml::Reader;
use quick_xml::events::Event;
use zip::ZipArchive;

use crate::lo::{self, GENERATED, Place};
use crate::sheet_runs::FIXED;
use crate::{Counts, add, corpus_id, read_entry};

const EDITS: &[&str] = &["rename", "remove"];

/// The generated workbook this comparison adds to part 2's four.
const SHEET_BOOK: &str = "gen-sheet";

/// The keys this comparison prints for each pair after part 2's
/// (`lo::KEYS`).
const SHEET_KEYS: &[&str] = &[
    "kind_qualifier",
    "kind_qualifier_emend_new",
    "kind_qualifier_lo_new",
    "kind_qualifier_neither",
    "kind_qualifier_cell",
    "kind_qualifier_name",
    "kind_qualifier_rule",
    "kind_qualifier_link",
    "link_emend_new",
    "link_lo_new",
    "unlisted_key",
    "kind_qualifier_lo_deleted",
    "kind_qualifier_lo_present",
    "kind_qualifier_lo_absent",
    "one_only_emend_link",
    "one_only_lo_link",
    "cause_emend_link_lo_none_on_sheet",
    "cause_lo_link_emend_none_on_sheet",
    "series_emend",
    "series_lo",
    "series_equal",
    "series_emend_only",
    "series_lo_only",
    "series_emend_only_dangling",
    "series_emend_only_present",
    "series_lo_only_dangling",
    "series_lo_only_present",
    "series_lo_none",
    "series_emend_new",
    "series_lo_new",
    "series_emend_only_new",
    "series_lo_only_new",
    "lo_skipped",
];

fn usage() -> ExitCode {
    let _ = writeln!(
        io::stderr(),
        "error: usage: ref-survey --lo-sheets-generate <dir> | --lo-sheets-prepare <corpus> <generated> <out> | --lo-sheets-compare <out>"
    );
    ExitCode::from(2)
}

/// Every key of a pair, in the order printed.
fn keys() -> impl Iterator<Item = &'static str> {
    lo::KEYS.iter().chain(SHEET_KEYS).copied()
}

/// The ids of the generated workbooks, part 2's four and this one.
fn generated_ids() -> Vec<&'static str> {
    GENERATED.iter().copied().chain([SHEET_BOOK]).collect()
}

pub fn generate_main(args: &[std::ffi::OsString]) -> ExitCode {
    let [dir] = args else { return usage() };
    let dir = Path::new(dir);
    for id in generated_ids() {
        let built = if id == SHEET_BOOK {
            sheet_book()
        } else {
            lo::generated(id)
        };
        let Ok(bytes) = built else {
            let _ = writeln!(io::stderr(), "error: {id} could not be built");
            return ExitCode::from(2);
        };
        if fs::write(dir.join(format!("{id}.xlsx")), bytes).is_err() {
            let _ = writeln!(io::stderr(), "error: {id} could not be written");
            return ExitCode::from(2);
        }
        let _ = writeln!(io::stdout(), "generated\t{id}");
    }
    ExitCode::SUCCESS
}

const RELS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PACKAGE_RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const CHART_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const DRAWING_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";

/// `gen-sheet`: sheet `Data` (values, one formula, the defined name
/// `Rates` over it) and sheet `Plan`, whose formulas, hyperlink and chart
/// series all name `Data`.
fn sheet_book() -> Result<Vec<u8>, ()> {
    let data = "<sheetData><row r=\"1\"><c r=\"A1\"><v>1</v></c><c r=\"B1\"><f>A1*2</f></c></row>\
                <row r=\"2\"><c r=\"A2\"><v>2</v></c></row><row r=\"3\"><c r=\"A3\"><v>3</v></c></row></sheetData>";
    let plan = format!(
        "<sheetData><row r=\"1\"><c r=\"A1\"><f>SUM(Data!A1:A3)</f></c></row>\
         <row r=\"2\"><c r=\"A2\"><f>Data!A2*2</f></c></row>\
         <row r=\"3\"><c r=\"A3\"><f>SUM(Rates)</f></c></row></sheetData>\
         <hyperlinks><hyperlink ref=\"B1\" location=\"Data!A1\" display=\"Data A1\"/></hyperlinks>\
         <drawing xmlns:r=\"{RELS}\" r:id=\"rId1\"/>"
    );
    let anchor = "<xdr:from><xdr:col>3</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>1</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from>\
                  <xdr:to><xdr:col>9</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>15</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to>";
    let drawing = format!(
        "<xdr:wsDr xmlns:xdr=\"http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing\" xmlns:a=\"{DRAWING_NS}\">\
         <xdr:twoCellAnchor>{anchor}<xdr:graphicFrame macro=\"\"><xdr:nvGraphicFramePr><xdr:cNvPr id=\"2\" name=\"Chart 1\"/>\
         <xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/></xdr:xfrm>\
         <a:graphic><a:graphicData uri=\"{CHART_NS}\"><c:chart xmlns:c=\"{CHART_NS}\" xmlns:r=\"{RELS}\" r:id=\"rId1\"/>\
         </a:graphicData></a:graphic></xdr:graphicFrame><xdr:clientData/></xdr:twoCellAnchor></xdr:wsDr>"
    );
    let points = "<c:pt idx=\"0\"><c:v>1</c:v></c:pt><c:pt idx=\"1\"><c:v>2</c:v></c:pt><c:pt idx=\"2\"><c:v>3</c:v></c:pt>";
    let chart = format!(
        "<c:chartSpace xmlns:c=\"{CHART_NS}\" xmlns:a=\"{DRAWING_NS}\"><c:chart><c:plotArea><c:layout/>\
         <c:barChart><c:barDir val=\"col\"/><c:grouping val=\"clustered\"/>\
         <c:ser><c:idx val=\"0\"/><c:order val=\"0\"/><c:tx><c:strRef><c:f>Data!$B$1</c:f></c:strRef></c:tx>\
         <c:val><c:numRef><c:f>Data!$A$1:$A$3</c:f><c:numCache><c:formatCode>General</c:formatCode>\
         <c:ptCount val=\"3\"/>{points}</c:numCache></c:numRef></c:val></c:ser>\
         <c:axId val=\"1\"/><c:axId val=\"2\"/></c:barChart>\
         <c:catAx><c:axId val=\"1\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/>\
         <c:axPos val=\"b\"/><c:crossAx val=\"2\"/></c:catAx>\
         <c:valAx><c:axId val=\"2\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/>\
         <c:axPos val=\"l\"/><c:crossAx val=\"1\"/></c:valAx></c:plotArea></c:chart></c:chartSpace>"
    );
    let rel = |target: &str, kind: &str| {
        format!(
            "<Relationships xmlns=\"{PACKAGE_RELS}\"><Relationship Id=\"rId1\" Type=\"{RELS}/{kind}\" Target=\"{target}\"/></Relationships>"
        )
    };
    let extra = vec![
        (
            "xl/worksheets/_rels/sheet2.xml.rels".to_string(),
            rel("../drawings/drawing1.xml", "drawing"),
        ),
        ("xl/drawings/drawing1.xml".to_string(), drawing),
        (
            "xl/drawings/_rels/drawing1.xml.rels".to_string(),
            rel("../charts/chart1.xml", "chart"),
        ),
        ("xl/charts/chart1.xml".to_string(), chart),
    ];
    lo::workbook_with(
        &[("Data", data), ("Plan", &plan)],
        "<definedName name=\"Rates\">Data!$A$1:$A$3</definedName>",
        &extra,
        "<Override PartName=\"/xl/drawings/drawing1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.drawing+xml\"/>\
         <Override PartName=\"/xl/charts/chart1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.drawingml.chart+xml\"/>",
    )
}

/// emend's output of `edit` on the sheet at `position`, the repair on; on
/// a refusal, where it came (`open`, `call` or `write`) and its message,
/// which the caller writes to a file and never prints (`specs/0056` ruling
/// E 1).
fn edited(input: &[u8], position: usize, edit: &str) -> Result<Vec<u8>, (&'static str, String)> {
    let refused = |place: &'static str| move |e: emend::Error| (place, e.to_string());
    let mut package = Package::open(Cursor::new(input.to_vec())).map_err(refused("open"))?;
    let workbook = package.workbook().map_err(refused("open"))?;
    let Some(sheet) = workbook.sheets.get(position) else {
        return Err(("open", "no sheet at the position".to_string()));
    };
    let name = sheet.name.clone();
    package.set_reference_repair(true);
    match edit {
        "rename" => package.rename_sheet(&name, FIXED),
        _ => package.remove_sheet(&name),
    }
    .map_err(refused("call"))?;
    let mut out = Vec::new();
    package.write_to(&mut out).map_err(refused("write"))?;
    Ok(out)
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
    let generated = generated_ids();
    for id in &generated {
        let name = format!("{id}.xlsx");
        let Ok(bytes) = fs::read(Path::new(generated_dir).join(&name)) else {
            let _ = writeln!(io::stderr(), "error: {name} cannot be read");
            return ExitCode::from(2);
        };
        books.insert((*id).to_string(), (name, bytes));
    }
    let mut plan = String::new();
    let mut names = String::new();
    let mut refusals = String::new();
    let mut stdout = io::stdout().lock();
    let (mut members, mut none) = (0u64, 0u64);
    for (id, (name, input)) in &books {
        let Some((position, _)) = lo::sample(input, id.starts_with("gen-")) else {
            none += 1;
            let _ = writeln!(stdout, "{id}\tsample\tnone");
            continue;
        };
        members += 1;
        match lo::book_with(input, true) {
            Ok((_, _, shape)) => names.push_str(&format!("{id}\t{}\n", shape.names)),
            Err(()) => names.push_str(&format!("{id}\t-\n")),
        }
        for edit in EDITS {
            let status = match edited(input, position, edit) {
                Ok(bytes) => {
                    if fs::write(out.join("emend").join(format!("{id}-{edit}.xlsx")), bytes)
                        .is_err()
                    {
                        let _ = writeln!(io::stderr(), "error: an output cannot be written");
                        return ExitCode::from(2);
                    }
                    "written"
                }
                Err((place, message)) => {
                    refusals.push_str(&format!("{id}\t{edit}\t{place}\t{message}\n"));
                    let _ = writeln!(stdout, "{id}\t{edit}\trefused_at\t{place}");
                    "refused"
                }
            };
            plan.push_str(&format!("{id}\t{name}\t{position}\t{edit}\t{status}\n"));
            let _ = writeln!(stdout, "{id}\t{edit}\temend\t{status}");
        }
    }
    if fs::write(out.join("plan.tsv"), plan).is_err()
        || fs::write(out.join("names.tsv"), names).is_err()
        || fs::write(out.join("refusals.tsv"), refusals).is_err()
    {
        let _ = writeln!(io::stderr(), "error: the plan cannot be written");
        return ExitCode::from(2);
    }
    let _ = writeln!(stdout, "summary\tcorpus_workbooks\t{corpus_count}");
    let _ = writeln!(stdout, "summary\tgenerated_workbooks\t{}", generated.len());
    let _ = writeln!(stdout, "summary\tsample_members\t{members}");
    let _ = writeln!(stdout, "summary\tno_sample\t{none}");
    ExitCode::SUCCESS
}

/// Every chart part's series formulas (`c:f` outside `extLst`), each read
/// to its reference list as part 2 reads a text (`lo::items`, shown), an
/// unreadable one as `?` and its text in upper case. Chart parts are found
/// by name, `xl/charts/chart<n>.xml`, since the two sides name them alike
/// in form if not in number.
fn series(data: &[u8]) -> Result<Vec<(String, String)>, ()> {
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(|_| ())?;
    let parts: Vec<String> = zip
        .file_names()
        .filter(|name| {
            name.strip_prefix("xl/charts/chart")
                .and_then(|rest| rest.strip_suffix(".xml"))
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
        .map(str::to_string)
        .collect();
    let mut out = Vec::new();
    for part in parts {
        let bytes = read_entry(&mut zip, &part)?;
        let mut reader = Reader::from_reader(bytes.as_slice());
        let mut buf = Vec::new();
        let mut stack: Vec<Vec<u8>> = Vec::new();
        let mut capture: Option<(usize, String)> = None;
        loop {
            let event = reader.read_event_into(&mut buf).map_err(|_| ())?;
            match event {
                Event::Start(ref e) => {
                    let local = e.local_name().as_ref().as_bytes().to_vec();
                    let in_ext = stack.iter().any(|n| n == b"extLst");
                    stack.push(local.clone());
                    if local == b"f" && !in_ext {
                        capture = Some((stack.len(), String::new()));
                    }
                }
                Event::Text(ref t) => {
                    if let Some(c) = capture.as_mut() {
                        c.1.push_str(t.as_ref());
                    }
                }
                Event::GeneralRef(ref r) => {
                    if let Some(c) = capture.as_mut() {
                        c.1.push('&');
                        c.1.push_str(r.as_ref());
                        c.1.push(';');
                    }
                }
                Event::End(_) => {
                    if let Some((depth, raw)) = capture.take() {
                        if depth == stack.len() {
                            let text = quick_xml::escape::unescape(&raw)
                                .map_err(|_| ())?
                                .into_owned();
                            out.push((series_item(&text), text));
                        } else {
                            capture = Some((depth, raw));
                        }
                    }
                    stack.pop();
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
    }
    out.sort();
    Ok(out)
}

/// One series formula as compared.
fn series_item(text: &str) -> String {
    match lo::items(text) {
        Some(list) => lo::shown(&Some(list)),
        None => format!("?{}", text.to_ascii_uppercase()),
    }
}

/// Whether a series formula names a sheet the workbook does not hold (its
/// sheet order `order`, upper case): a qualifier that is not `#REF!` and
/// not among the sheets. An unreadable formula is not dangling.
fn dangling(text: &str, order: &[String]) -> bool {
    lo::items(text).is_some_and(|list| {
        list.iter().any(|item| {
            item.text.rsplit_once('!').is_some_and(|(sheet, _)| {
                !sheet.starts_with('#') && !order.iter().any(|s| s == sheet)
            })
        })
    })
}

/// Whether a series formula has a qualifier naming `sheet` (upper case), as
/// normalised. An unreadable formula names none.
fn names_sheet(text: &str, sheet: &str) -> bool {
    lo::items(text).is_some_and(|list| {
        list.iter()
            .any(|item| item.text.rsplit_once('!').is_some_and(|(q, _)| q == sheet))
    })
}

/// The two sides' series lists, each sorted, against each other by their
/// shown form: equal as a multiset's common part, the rest one side's only,
/// each of those counted as dangling (it names a sheet its own workbook,
/// of sheet order `a_order` or `b_order`, does not hold) or present. On a
/// rename (`renamed`, the new name in upper case, not empty), also per
/// side the series naming the new name, and of each side's own those that
/// do (`specs/0056` ruling G 6).
fn compare_series(
    a: &[(String, String)],
    b: &[(String, String)],
    a_order: &[String],
    b_order: &[String],
    renamed: &str,
    counts: &mut Counts,
) {
    add(counts, "series_emend", a.len() as u64);
    add(counts, "series_lo", b.len() as u64);
    let new = |item: &(String, String)| !renamed.is_empty() && names_sheet(&item.1, renamed);
    add(
        counts,
        "series_emend_new",
        a.iter().filter(|i| new(i)).count() as u64,
    );
    add(
        counts,
        "series_lo_new",
        b.iter().filter(|i| new(i)).count() as u64,
    );
    let mut rest: Vec<&(String, String)> = b.iter().collect();
    let mut equal = 0u64;
    for item in a {
        if let Some(at) = rest.iter().position(|other| other.0 == item.0) {
            rest.remove(at);
            equal += 1;
            continue;
        }
        if new(item) {
            add(counts, "series_emend_only_new", 1);
        }
        if dangling(&item.1, a_order) {
            add(counts, "series_emend_only_dangling", 1);
        } else {
            add(counts, "series_emend_only_present", 1);
        }
    }
    for item in &rest {
        if new(item) {
            add(counts, "series_lo_only_new", 1);
        }
        if dangling(&item.1, b_order) {
            add(counts, "series_lo_only_dangling", 1);
        } else {
            add(counts, "series_lo_only_present", 1);
        }
    }
    add(counts, "series_equal", equal);
    add(counts, "series_emend_only", a.len() as u64 - equal);
    add(counts, "series_lo_only", rest.len() as u64);
    add(
        counts,
        "series_lo_none",
        u64::from(!a.is_empty() && b.is_empty()),
    );
}

/// The hyperlink locations among `places` with a qualifier naming `sheet`
/// (upper case), as normalised.
fn links_naming(places: &BTreeMap<Place, String>, sheet: &str) -> u64 {
    places
        .iter()
        .filter(|(place, text)| {
            matches!(place, Place::Link { .. })
                && lo::items(text).is_some_and(|list| {
                    list.iter()
                        .any(|item| item.text.rsplit_once('!').is_some_and(|(q, _)| q == sheet))
                })
        })
        .count() as u64
}

/// Counts every count whose key the mode does not print under
/// `unlisted_key`, so that none is dropped unseen (`specs/0056`, P3 point 4).
fn unlisted(counts: &mut Counts) {
    let n = counts
        .iter()
        .filter(|(key, _)| key.as_str() != "unreadable" && !keys().any(|k| k == key.as_str()))
        .count() as u64;
    add(counts, "unlisted_key", n);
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
        let generated = id.starts_with("gen-");
        let mut lists = Vec::new();
        let mut series_lists = None;
        if *status == "refused" {
            // The core refused the edit; LibreOffice was not run (P3 point 2).
            add(&mut counts, "lo_skipped", 1);
        } else {
            let ours = out.join("emend").join(format!("{id}-{edit}.xlsx"));
            let theirs = out.join("lo").join(format!("{id}-{edit}.xlsx"));
            let emend = fs::read(&ours).ok();
            let lo = fs::read(&theirs).ok();
            add(&mut counts, "emend_written", u64::from(emend.is_some()));
            add(&mut counts, "lo_written", u64::from(lo.is_some()));
            if let (Some(emend), Some(lo)) = (&emend, &lo) {
                match (
                    lo::book_with(emend, true),
                    lo::book_with(lo, true),
                    series(emend),
                    series(lo),
                ) {
                    (
                        Ok((a_order, a, a_shape)),
                        Ok((b_order, b, b_shape)),
                        Ok(a_series),
                        Ok(b_series),
                    ) => {
                        add(&mut counts, "compared", 1);
                        add(
                            &mut counts,
                            "sheets_same_order",
                            u64::from(a_order == b_order),
                        );
                        let renamed = if *edit == "rename" {
                            FIXED.to_ascii_uppercase()
                        } else {
                            String::new()
                        };
                        lo::compare_with(
                            &a,
                            &b,
                            Some((&renamed, &b_order)),
                            &mut counts,
                            &mut lists,
                        );
                        lo::causes(
                            &a,
                            &b,
                            &a_shape,
                            &b_shape,
                            input_names.get(*id).copied(),
                            &mut counts,
                        );
                        if !renamed.is_empty() {
                            add(&mut counts, "link_emend_new", links_naming(&a, &renamed));
                            add(&mut counts, "link_lo_new", links_naming(&b, &renamed));
                        }
                        compare_series(
                            &a_series,
                            &b_series,
                            &a_order,
                            &b_order,
                            &renamed,
                            &mut counts,
                        );
                        let shown = |list: Vec<(String, String)>| -> Vec<String> {
                            list.into_iter().map(|(shown, _)| shown).collect()
                        };
                        series_lists = Some((shown(a_series), shown(b_series)));
                    }
                    _ => add(&mut counts, "unreadable", 1),
                }
            }
        }
        unlisted(&mut counts);
        let group = if generated { "generated" } else { "corpus" };
        for key in keys().chain(["unreadable"]) {
            let n = counts.get(key).copied().unwrap_or(0);
            if key == "unreadable" && n == 0 {
                continue;
            }
            let _ = writeln!(stdout, "{id}\t{edit}\t{key}\t{n}");
            add(
                totals.entry(format!("{group}\t{edit}")).or_default(),
                key,
                n,
            );
        }
        if generated {
            for (place, a, b) in lists {
                let _ = writeln!(stdout, "{id}\t{edit}\tlist\t{place}\temend=[{a}]\tlo=[{b}]");
            }
            if let Some((a, b)) = series_lists
                && a != b
            {
                let _ = writeln!(
                    stdout,
                    "{id}\t{edit}\tlist\tseries\temend=[{}]\tlo=[{}]",
                    a.join(" | "),
                    b.join(" | ")
                );
            }
        }
    }
    for (group, counts) in &totals {
        for key in keys().chain(["unreadable"]) {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A series list's shown forms.
    fn shown(list: Vec<(String, String)>) -> Vec<String> {
        list.into_iter().map(|(shown, _)| shown).collect()
    }

    /// A place's kind, as a count's key ends.
    fn kind_of(place: &Place) -> &'static str {
        match place {
            Place::Cell { .. } => "cell",
            Place::Name { .. } => "name",
            Place::Rule { .. } => "rule",
            Place::Link { .. } => "link",
        }
    }

    #[test]
    fn the_sheet_book_reads_its_links_and_series() {
        let bytes = sheet_book().unwrap();
        let (order, places, shape) = lo::book_with(&bytes, true).unwrap();
        assert_eq!(order, ["DATA", "PLAN"]);
        assert_eq!(shape.names, 1);
        let links: Vec<_> = places
            .iter()
            .filter(|(place, _)| kind_of(place) == "link")
            .map(|(_, text)| text.as_str())
            .collect();
        assert_eq!(links, ["Data!A1"]);
        assert_eq!(
            shown(series(&bytes).unwrap()),
            ["DATA!$A$1:$A$3", "DATA!$B$1"]
        );
        // Without links, the places are part 2's alone.
        let (_, without, _) = lo::book_with(&bytes, false).unwrap();
        assert_eq!(without.len(), places.len() - 1);
    }

    #[test]
    fn the_sheet_book_renames_and_removes_with_the_repair_on() {
        let bytes = sheet_book().unwrap();
        let renamed = edited(&bytes, 0, "rename").unwrap();
        let (order, places, _) = lo::book_with(&renamed, true).unwrap();
        assert_eq!(order, [FIXED.to_ascii_uppercase(), "PLAN".to_string()]);
        assert!(places.values().any(|text| text == "'Zq Renamed''s'!A1"));
        assert_eq!(
            shown(series(&renamed).unwrap()),
            ["'ZQ RENAMED''S'!$A$1:$A$3", "'ZQ RENAMED''S'!$B$1"].map(|s| lo::shown(&lo::items(s)))
        );
        let removed = edited(&bytes, 0, "remove").unwrap();
        // A workbook of one sheet: the core refuses the removal at the call.
        let single = lo::generated("gen-full").unwrap();
        assert_eq!(edited(&single, 0, "remove").unwrap_err().0, "call");
        assert_eq!(edited(&single, 9, "rename").unwrap_err().0, "open");
        let (order, _, _) = lo::book_with(&removed, true).unwrap();
        assert_eq!(order, ["PLAN"]);
        // A removal writes each chart series naming the removed sheet as
        // `#REF!`, Excel's own form (`specs/0058` ruling H 3).
        let gone = ("#REF!".to_string(), "#REF!".to_string());
        assert_eq!(series(&removed).unwrap(), [gone.clone(), gone]);
        assert!(dangling("Data!$A$1:$A$3", &["PLAN".to_string()]));
    }

    #[test]
    fn series_lists_are_compared_as_multisets() {
        let mut counts = Counts::new();
        let item = |text: &str| (series_item(text), text.to_string());
        let order = ["DATA".to_string(), "PLAN".to_string()];
        let a = [item("Data!A1"), item("Data!A1"), item("Gone!B1")];
        let b = [item("Data!A1"), item("Plan!C1")];
        compare_series(&a, &b, &order, &order, "", &mut counts);
        let got: Vec<u64> = [
            "series_emend",
            "series_lo",
            "series_equal",
            "series_emend_only",
            "series_lo_only",
            "series_lo_none",
            "series_emend_only_dangling",
            "series_emend_only_present",
            "series_lo_only_dangling",
            "series_lo_only_present",
        ]
        .iter()
        .map(|k| counts.get(*k).copied().unwrap_or(0))
        .collect();
        // emend's second Data!A1 names a sheet the workbook holds; Gone!B1
        // does not; LibreOffice's Plan!C1 does.
        assert_eq!(got, [3, 2, 1, 2, 1, 0, 1, 1, 0, 1]);
        let mut counts = Counts::new();
        compare_series(&a, &[], &order, &order, "", &mut counts);
        assert_eq!(counts.get("series_lo_none"), Some(&1));
        // A deleted qualifier and an unreadable text are not dangling.
        assert!(!dangling("#REF!A1", &order));
        assert!(!dangling("(", &order));
        assert!(dangling("'Gone Sheet'!A1:B2", &order));
    }

    #[test]
    fn a_difference_in_a_qualifier_alone_has_its_kind() {
        let cell = |c: &str| Place::Cell {
            sheet: "PLAN".to_string(),
            cell: c.to_string(),
        };
        let a: BTreeMap<Place, String> = [
            (cell("A1"), "'Zq Renamed''s'!A1+B2".to_string()),
            (cell("A2"), "Data!A1".to_string()),
        ]
        .into();
        let b: BTreeMap<Place, String> = [
            (cell("A1"), "Data!A1+B2".to_string()),
            (cell("A2"), "Data!A2".to_string()),
        ]
        .into();
        let mut counts = Counts::new();
        let renamed = FIXED.to_ascii_uppercase();
        let lo_order = [renamed.clone(), "PLAN".to_string()];
        lo::compare_with(
            &a,
            &b,
            Some((&renamed, &lo_order)),
            &mut counts,
            &mut Vec::new(),
        );
        assert_eq!(counts.get("kind_qualifier"), Some(&1));
        assert_eq!(counts.get("kind_qualifier_emend_new"), Some(&1));
        assert_eq!(counts.get("kind_qualifier_cell"), Some(&1));
        // LibreOffice's Data names no sheet of its workbook: the old name.
        assert_eq!(counts.get("kind_qualifier_lo_absent"), Some(&1));
        let mut present = Counts::new();
        let with_data = ["DATA".to_string(), "PLAN".to_string()];
        lo::compare_with(
            &a,
            &b,
            Some((&renamed, &with_data)),
            &mut present,
            &mut Vec::new(),
        );
        assert_eq!(present.get("kind_qualifier_lo_present"), Some(&1));
        let deleted: BTreeMap<Place, String> = [
            (cell("A1"), "#REF!A1+B2".to_string()),
            (cell("A2"), "Data!A2".to_string()),
        ]
        .into();
        let mut gone = Counts::new();
        lo::compare_with(
            &a,
            &deleted,
            Some((&renamed, &lo_order)),
            &mut gone,
            &mut Vec::new(),
        );
        assert_eq!(gone.get("kind_qualifier_lo_deleted"), Some(&1));
        // The same pair on a removal: neither side names a new name.
        let mut removal = Counts::new();
        lo::compare_with(&a, &b, Some(("", &lo_order)), &mut removal, &mut Vec::new());
        assert_eq!(removal.get("kind_qualifier_neither"), Some(&1));
        assert_eq!(removal.get("kind_qualifier_lo_absent"), None);
        // A hyperlink location is a list of its own.
        let link = |c: &str| Place::Link {
            sheet: "PLAN".to_string(),
            cell: c.to_string(),
        };
        let la: BTreeMap<Place, String> = [(link("B1"), "'Zq Renamed''s'!A1".to_string())].into();
        let lb: BTreeMap<Place, String> = [(link("B1"), "Data!A1".to_string())].into();
        let mut links = Counts::new();
        lo::compare_with(
            &la,
            &lb,
            Some((&renamed, &lo_order)),
            &mut links,
            &mut Vec::new(),
        );
        assert_eq!(links.get("kind_qualifier_link"), Some(&1));
        assert!(links.keys().all(|key| keys().any(|k| k == key)));
        assert_eq!(links_naming(&la, &renamed), 1);
        assert_eq!(links_naming(&lb, &renamed), 0);
        links.insert("not_a_key".to_string(), 3);
        unlisted(&mut links);
        assert_eq!(links.get("unlisted_key"), Some(&1));
        // LibreOffice's side alone naming the new name.
        let mut reverse = Counts::new();
        lo::compare_with(
            &b,
            &a,
            Some((&renamed, &lo_order)),
            &mut reverse,
            &mut Vec::new(),
        );
        assert_eq!(reverse.get("kind_qualifier_lo_new"), Some(&1));
        assert_eq!(counts.get("kind_other"), Some(&1));
        // Without the flag, part 2's kinds alone.
        let mut counts = Counts::new();
        lo::compare(&a, &b, &mut counts, &mut Vec::new());
        assert_eq!(counts.get("kind_qualifier"), None);
        assert_eq!(counts.get("kind_other"), Some(&2));
    }

    #[test]
    fn series_naming_the_new_name_are_counted_on_a_rename() {
        let item = |text: &str| (series_item(text), text.to_string());
        let renamed = FIXED.to_ascii_uppercase();
        let order = [renamed.clone(), "PLAN".to_string()];
        // emend names the new name twice, once where LibreOffice agrees
        // and once alone; LibreOffice keeps the old name once.
        let a = [
            item("'Zq Renamed''s'!$A$1:$A$3"),
            item("'Zq Renamed''s'!$B$1"),
            item("Plan!$C$1"),
        ];
        let b = [
            item("'Zq Renamed''s'!$A$1:$A$3"),
            item("Data!$B$1"),
            item("Plan!$C$1"),
        ];
        let get = |counts: &Counts| -> Vec<u64> {
            [
                "series_emend_new",
                "series_lo_new",
                "series_emend_only_new",
                "series_lo_only_new",
            ]
            .iter()
            .map(|k| counts.get(*k).copied().unwrap_or(0))
            .collect()
        };
        let mut counts = Counts::new();
        compare_series(&a, &b, &order, &order, &renamed, &mut counts);
        assert_eq!(get(&counts), [2, 1, 1, 0]);
        assert!(counts.keys().all(|key| keys().any(|k| k == key)));
        // LibreOffice's side alone naming it.
        let mut counts = Counts::new();
        compare_series(&b, &a, &order, &order, &renamed, &mut counts);
        assert_eq!(get(&counts), [1, 2, 0, 1]);
        // A removal: none of the four.
        let mut counts = Counts::new();
        compare_series(&a, &b, &order, &order, "", &mut counts);
        assert_eq!(get(&counts), [0, 0, 0, 0]);
        // The generated gen-sheet's rename: emend's two series name it.
        let renamed_book = edited(&sheet_book().unwrap(), 0, "rename").unwrap();
        let mut counts = Counts::new();
        let own = series(&renamed_book).unwrap();
        compare_series(&own, &[], &order, &order, &renamed, &mut counts);
        assert_eq!(get(&counts), [2, 0, 2, 0]);
    }

    #[test]
    fn a_link_on_one_side_only_has_its_cause() {
        let link = |sheet: &str, cell: &str| Place::Link {
            sheet: sheet.to_string(),
            cell: cell.to_string(),
        };
        let a: BTreeMap<Place, String> = [
            (link("PLAN", "B1"), "Data!A1".to_string()),
            (link("NOTES", "C1"), "Data!A2".to_string()),
        ]
        .into();
        let b: BTreeMap<Place, String> = [
            (link("PLAN", "B2"), "Data!A1".to_string()),
            (link("OTHER", "A1"), "Data!A3".to_string()),
        ]
        .into();
        let mut counts = Counts::new();
        let shape = lo::Shape::default();
        lo::causes(&a, &b, &shape, &shape, None, &mut counts);
        // PLAN has links on both sides: no cause the tool tests.
        assert_eq!(counts.get("cause_unlisted"), Some(&2));
        assert_eq!(counts.get("cause_emend_link_lo_none_on_sheet"), Some(&1));
        assert_eq!(counts.get("cause_lo_link_emend_none_on_sheet"), Some(&1));
    }
}
