//! The generated, fictional Excel check set of Milestone 10 part 5
//! (`specs/0058-excel-check-and-release-0-2-0.md`, "The set, the scripts and
//! the stage (P2)", the brief's points 2 to 5 and planning's ruling C; with
//! P3a's additions, rulings H 5 and I 4: case 2's forms a removal infers and
//! case 6's General probes).
//!
//! Usage: `excel-set <out dir>`; the directory must not exist. With `m11`
//! first, `excel-set m11 <out dir>` writes Milestone 11's set instead
//! ([`m11`]).
//!
//! Writes, under the directory:
//! - `files/input/<name>.xlsx`, each input, built through emend's calls from
//!   the new-workbook template ([`Package::new`]). Three are built with one
//!   recorded substitution in one template part, passed through
//!   [`Package::replace_part`] (ruling C 1): the two autofit workbooks whose
//!   default font is not the template's (the styles part, font 0's name and
//!   size) and case 9's (the workbook part, the sheet's name).
//! - `files/output/<name>.xlsx`, each output: its input opened, one edit made
//!   through emend, written. A repair edit is made with the reference repair
//!   on, the one edit of its write; a fit fits every column of every sheet.
//! - `manifest.tsv`, one line per item the opener reads (point 4): `case`,
//!   `input`, `output`, `edit`, `built`, `sheet`, `kind`, `item`. `edit` is
//!   the edit as the opener makes it in Excel: `rename:<old>:<new>`,
//!   `remove:<sheet>`, `insert-rows:<sheet>:<row>:<count>`, `delete-rows`,
//!   `insert-columns:<sheet>:<column number>:<count>`, `delete-columns`,
//!   `fit` or `none`. `built` is `calls` or `substitution`. `kind` is `cell`
//!   (the item a cell reference), `name` (a defined name), `rule` (the
//!   1-based index of a conditional format on the sheet), `validation` (a
//!   cell), `link` (a cell holding a hyperlink), `series` (`<chart>:<series>`,
//!   each 1-based) or `width` (a column's letters).
//! - `checklist.txt`, one line to fill per thing only the eye sees (point 8).
//!
//! It prints counts only. Every text in the set is fictional. Errors print
//! one `error: ` line and exit 2.

use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use emend::package::{
    BarDirection, EditAs, Grouping, ImageAnchor, LegendPosition, NewChart, NewPlot, NewSeries,
    Package,
};
use emend::{
    Alignment, Area, CellRef, Error, Font, LinkTarget, NumberFormat, Operator, Rule, Style,
    Validation, ValidationKind, Value, replacement_from_reader,
};

mod m11;

#[cfg(test)]
mod tests;

/// The template's styles part and workbook part, by entry name.
const STYLES: &[u8] = b"xl/styles.xml";
const WORKBOOK: &[u8] = b"xl/workbook.xml";
/// The template's one worksheet.
const SHEET1: &[u8] = b"xl/worksheets/sheet1.xml";

/// The manifest's header.
pub const MANIFEST_HEADER: &str = "case\tinput\toutput\tedit\tbuilt\tsheet\tkind\titem";

/// How an input was built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Built {
    /// Through emend's calls alone.
    Calls,
    /// Through emend's calls, one template part substituted (ruling C 1).
    Substitution,
}

impl Built {
    fn key(self) -> &'static str {
        match self {
            Built::Calls => "calls",
            Built::Substitution => "substitution",
        }
    }
}

/// One edit, as emend makes it and as the opener makes it in Excel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    Rename(&'static str, &'static str),
    Remove(&'static str),
    InsertRows(&'static str, u32, u32),
    DeleteRows(&'static str, u32, u32),
    InsertColumns(&'static str, u32, u32),
    DeleteColumns(&'static str, u32, u32),
    Fit,
    None,
}

impl Edit {
    /// The manifest's `edit` text.
    pub fn text(&self) -> String {
        match self {
            Edit::Rename(from, to) => format!("rename:{from}:{to}"),
            Edit::Remove(name) => format!("remove:{name}"),
            Edit::InsertRows(s, at, n) => format!("insert-rows:{s}:{at}:{n}"),
            Edit::DeleteRows(s, at, n) => format!("delete-rows:{s}:{at}:{n}"),
            Edit::InsertColumns(s, at, n) => format!("insert-columns:{s}:{at}:{n}"),
            Edit::DeleteColumns(s, at, n) => format!("delete-columns:{s}:{at}:{n}"),
            Edit::Fit => "fit".into(),
            Edit::None => "none".into(),
        }
    }
}

/// One item the opener reads: sheet, kind, item.
pub type Item = (&'static str, &'static str, String);

/// One input and how it was built.
pub struct Input {
    pub name: &'static str,
    pub built: Built,
    pub bytes: Vec<u8>,
}

/// One case: an input, an edit, the output's name and the items to read.
pub struct Case {
    pub id: &'static str,
    pub input: &'static str,
    pub output: &'static str,
    pub edit: Edit,
    pub items: Vec<Item>,
}

/// The whole set, inputs and outputs, in memory.
pub struct Set {
    pub inputs: Vec<Input>,
    pub cases: Vec<Case>,
    pub outputs: Vec<(&'static str, Vec<u8>)>,
}

fn cell(text: &str) -> Result<CellRef, Error> {
    CellRef::parse(text.as_bytes()).ok_or(Error::Package("a fixed cell reference does not parse"))
}

fn area(text: &str) -> Result<Area, Error> {
    Area::parse(text.as_bytes()).ok_or(Error::Package("a fixed area does not parse"))
}

fn write(package: Package<Cursor<Vec<u8>>>) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    package.write_to(&mut out)?;
    Ok(out)
}

fn open(bytes: &[u8]) -> Result<Package<Cursor<Vec<u8>>>, Error> {
    Package::open(Cursor::new(bytes.to_vec()))
}

fn text(p: &mut Package<Cursor<Vec<u8>>>, part: &[u8], at: &str, v: &str) -> Result<(), Error> {
    p.set_cell(part, cell(at)?, Value::Text(v.into()));
    Ok(())
}

fn number(p: &mut Package<Cursor<Vec<u8>>>, part: &[u8], at: &str, v: f64) -> Result<(), Error> {
    p.set_cell(part, cell(at)?, Value::Number(v));
    Ok(())
}

fn formula(p: &mut Package<Cursor<Vec<u8>>>, part: &[u8], at: &str, f: &str) -> Result<(), Error> {
    p.set_cell(part, cell(at)?, Value::Formula(f.into()));
    Ok(())
}

/// A part of the template, as [`Package::new`] holds it.
pub fn template_part(name: &[u8]) -> Result<Vec<u8>, Error> {
    let mut package = Package::new()?;
    let index = package.part(name).ok_or(Error::Package("no such part"))?;
    let mut bytes = Vec::new();
    package
        .read_part(index)?
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Package("a template part cannot be read"))?;
    Ok(bytes)
}

/// The one recorded substitution of ruling C 1: `from`, which must occur
/// exactly once in `part`, replaced by `to`.
pub fn substitute(part: &[u8], from: &[u8], to: &[u8]) -> Result<Vec<u8>, Error> {
    let at: Vec<usize> = part
        .windows(from.len())
        .enumerate()
        .filter(|(_, w)| *w == from)
        .map(|(i, _)| i)
        .collect();
    if at.len() != 1 {
        return Err(Error::Package(
            "a substitution's text does not occur exactly once",
        ));
    }
    let mut out = part[..at[0]].to_vec();
    out.extend_from_slice(to);
    out.extend_from_slice(&part[at[0] + from.len()..]);
    Ok(out)
}

/// The substitutions of ruling C 1, each `(part, from, to)`.
pub const FONT_FROM: &[u8] = b"<font><sz val=\"11\"/><name val=\"Calibri\"/></font>";
pub const ARIAL: &[u8] = b"<font><sz val=\"10\"/><name val=\"Arial\"/></font>";
pub const APTOS_NARROW: &[u8] = b"<font><sz val=\"11\"/><name val=\"Aptos Narrow\"/></font>";
pub const SHEET_FROM: &[u8] = b"<sheet name=\"Sheet1\"";
pub const HISTORY: &[u8] = b"<sheet name=\"History\"";

/// A new package from the template with one part replaced by `bytes`,
/// written and opened again, so every later call reads the substituted part.
fn substituted(name: &[u8], bytes: Vec<u8>) -> Result<Package<Cursor<Vec<u8>>>, Error> {
    let mut package = Package::new()?;
    package.replace_part(name, replacement_from_reader(Cursor::new(bytes)));
    let mut out = Vec::new();
    package.write_to(&mut out)?;
    open(&out)
}

fn series(values: &'static str) -> NewSeries<'static> {
    NewSeries {
        name: None,
        categories: None,
        values,
        sizes: None,
        color: None,
        labels: None,
        marker: None,
        line: None,
        points: &[],
        trendline: None,
        error_bars: &[],
    }
}

fn chart<'a>(series: &'a [NewSeries<'a>]) -> NewChart<'a> {
    NewChart {
        plot: NewPlot::Bar {
            direction: BarDirection::Column,
            grouping: Grouping::Clustered,
        },
        title: Some("Fictional figures"),
        series,
        category_axis_title: None,
        value_axis_title: None,
        category_axis_format: None,
        value_axis_format: None,
        legend: Some(LegendPosition::Bottom),
        size: None,
        combined: None,
        drop_lines: false,
        high_low_lines: false,
        up_down_bars: false,
        category_axis: None,
        value_axis: None,
        title_text: None,
        axis_title_text: None,
        axis_label_text: None,
        legend_text: None,
        style: None,
    }
}

fn anchor(from: &str, to: &str) -> Result<ImageAnchor, Error> {
    Ok(ImageAnchor::TwoCell {
        from: cell(from)?,
        to: cell(to)?,
        from_offset: (0, 0),
        to_offset: (0, 0),
        edit_as: EditAs::TwoCell,
    })
}

/// A data sheet: a label in A1 and the numbers 10, 20, 30 in B2:B4.
fn data_sheet(p: &mut Package<Cursor<Vec<u8>>>, part: &[u8], label: &str) -> Result<(), Error> {
    text(p, part, "A1", label)?;
    for (i, v) in [10.0, 20.0, 30.0].into_iter().enumerate() {
        number(p, part, &format!("B{}", i + 2), v)?;
    }
    Ok(())
}

/// A conditional format's differential style: bold.
fn bold_font() -> Style {
    Style {
        font: Some(Font {
            bold: true,
            ..Font::default()
        }),
        ..Style::default()
    }
}

/// Case 1's input: `Main` names `Data` and `Old Data` in formulas, two
/// defined names, a conditional format, a chart's two series and two
/// hyperlink locations.
fn rename_input() -> Result<Vec<u8>, Error> {
    let mut p = Package::new()?;
    p.rename_sheet("Sheet1", "Main")?;
    let data = p.add_sheet("Data")?;
    let old = p.add_sheet("Old Data")?;
    data_sheet(&mut p, &data, "Fictional data")?;
    data_sheet(&mut p, &old, "Fictional old data")?;
    let m = SHEET1;
    text(&mut p, m, "A1", "Formulas")?;
    formula(&mut p, m, "A2", "Data!B2*2")?;
    formula(&mut p, m, "A3", "SUM(Data!B2:B4)")?;
    formula(&mut p, m, "A4", "'Old Data'!B2+1")?;
    formula(&mut p, m, "A5", "SUM('Old Data'!B2:B4)")?;
    formula(&mut p, m, "A6", "SUM(DataRange)+SUM(OldRange)")?;
    p.add_defined_name("DataRange", "Data!$B$2:$B$4", None)?;
    p.add_defined_name("OldRange", "'Old Data'!$B$2:$B$4", None)?;
    let bold = p.add_differential_style(&bold_font())?;
    p.add_conditional_format(
        m,
        &[area("A2:A5")?],
        Rule::Expression("A2>Data!$B$2"),
        Some(bold),
        None,
        false,
    )?;
    text(&mut p, m, "C2", "To the data")?;
    text(&mut p, m, "C3", "To the old data")?;
    p.set_hyperlink(m, cell("C2")?, LinkTarget::Location("Data!A1"), None)?;
    p.set_hyperlink(m, cell("C3")?, LinkTarget::Location("'Old Data'!A1"), None)?;
    let two = [series("Data!$B$2:$B$4"), series("'Old Data'!$B$2:$B$4")];
    p.add_chart(m, anchor("E2", "K16")?, &chart(&two))?;
    write(p)
}

/// Case 2's input: `Main` names `Gone`, in the sheet order Main, First,
/// Gone, Last, by a cell reference, an area, two three-dimensional
/// references (one through it, one ending at it) and a mixed expression; a
/// defined name points into it; a chart series reads from it. P3a's
/// additions (`specs/0058` rulings H 5 and I 4): a range starting at it, a
/// range of it alone, a whole column, a name scoped to it used from `Main`,
/// a conditional format's formula naming it, and two references to it
/// joined by the range operator.
fn remove_input() -> Result<Vec<u8>, Error> {
    let mut p = Package::new()?;
    p.rename_sheet("Sheet1", "Main")?;
    let first = p.add_sheet("First")?;
    let gone = p.add_sheet("Gone")?;
    let last = p.add_sheet("Last")?;
    data_sheet(&mut p, &first, "Fictional first")?;
    data_sheet(&mut p, &gone, "Fictional gone")?;
    data_sheet(&mut p, &last, "Fictional last")?;
    let m = SHEET1;
    text(&mut p, m, "A1", "Formulas")?;
    formula(&mut p, m, "A2", "Gone!B2")?;
    formula(&mut p, m, "A3", "SUM(Gone!B2:B4)")?;
    formula(&mut p, m, "A4", "SUM(First:Last!B2)")?;
    formula(&mut p, m, "A5", "SUM(First:Gone!B2)")?;
    formula(&mut p, m, "A6", "Gone!B2+First!B3*2")?;
    formula(&mut p, m, "A7", "SUM(GoneRange)")?;
    formula(&mut p, m, "A8", "SUM(Gone:Last!B2)")?;
    formula(&mut p, m, "A9", "SUM(Gone:Gone!B2)")?;
    formula(&mut p, m, "A10", "SUM(Gone!B:B)")?;
    formula(&mut p, m, "A11", "Gone!GoneLocal")?;
    formula(&mut p, m, "A12", "SUM(Gone!B2:Gone!B4)")?;
    p.add_defined_name("GoneRange", "Gone!$B$2:$B$4", None)?;
    p.add_defined_name("GoneLocal", "Gone!$B$2", Some("Gone"))?;
    let bold = p.add_differential_style(&bold_font())?;
    p.add_conditional_format(
        m,
        &[area("A2:A11")?],
        Rule::Expression("A2>Gone!$B$2"),
        Some(bold),
        None,
        false,
    )?;
    let two = [series("Gone!$B$2:$B$4"), series("First!$B$2:$B$4")];
    p.add_chart(m, anchor("D2", "J16")?, &chart(&two))?;
    write(p)
}

/// Case 3's input: `Grid` holds numbers in A1:F20 (row times ten plus
/// column); `Calc` reads it above, inside and below the shifted rows and
/// columns, with areas cut and wholly deleted, and whole rows and columns.
fn shift_input() -> Result<Vec<u8>, Error> {
    let mut p = Package::new()?;
    p.rename_sheet("Sheet1", "Grid")?;
    let calc = p.add_sheet("Calc")?;
    let g = SHEET1;
    for row in 1..=20u32 {
        for (i, col) in ["A", "B", "C", "D", "E", "F"].iter().enumerate() {
            number(
                &mut p,
                g,
                &format!("{col}{row}"),
                f64::from(row * 10) + i as f64 + 1.0,
            )?;
        }
    }
    formula(&mut p, g, "H2", "SUM(B4:B8)")?;
    formula(&mut p, g, "H3", "B12-B2")?;
    for (at, f) in CALC_FORMULAS {
        formula(&mut p, &calc, at, f)?;
    }
    write(p)
}

/// Case 3's formulas on `Calc`, each `(cell, text)`.
const CALC_FORMULAS: [(&str, &str); 14] = [
    ("A1", "Grid!B2"),
    ("A2", "Grid!B6"),
    ("A3", "Grid!B12"),
    ("A4", "SUM(Grid!B4:B8)"),
    ("A5", "SUM(Grid!B5:B6)"),
    ("A6", "SUM(Grid!3:3)"),
    ("A7", "SUM(Grid!C:C)"),
    ("B1", "Grid!A2"),
    ("B2", "Grid!C2"),
    ("B3", "Grid!E2"),
    ("B4", "SUM(Grid!B2:D2)"),
    ("B5", "SUM(Grid!C2:C3)"),
    ("B6", "SUM(Grid!D:D)"),
    ("B7", "SUM(Grid!2:2)"),
];

/// Case 4's input: on `Rules`, a conditional format on B2:B10 and a data
/// validation on C2:C10, each with its first cell in row 2.
fn rules_input() -> Result<Vec<u8>, Error> {
    let mut p = Package::new()?;
    p.rename_sheet("Sheet1", "Rules")?;
    let r = SHEET1;
    text(&mut p, r, "A1", "Fictional rules")?;
    for row in 2..=10u32 {
        number(&mut p, r, &format!("B{row}"), f64::from(row))?;
        number(&mut p, r, &format!("C{row}"), f64::from(row % 9 + 1))?;
    }
    let bold = p.add_differential_style(&bold_font())?;
    p.add_conditional_format(
        r,
        &[area("B2:B10")?],
        Rule::Expression("B2>5"),
        Some(bold),
        None,
        false,
    )?;
    p.add_validation(
        r,
        &[area("C2:C10")?],
        Validation {
            kind: ValidationKind::Whole,
            operator: Some(Operator::Between),
            formula1: "1",
            formula2: Some("9"),
            allow_blank: true,
            hide_drop_down: false,
            input: None,
            error: None,
        },
    )?;
    write(p)
}

/// The autofit sheets of cases 5 to 8 and their columns, each `(sheet,
/// columns)`.
pub const FIT_SHEETS: [(&str, &[&str]); 4] = [
    ("Text", &["A", "B", "C", "D", "E", "F"]),
    (
        "Numbers",
        &[
            "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M",
        ],
    ),
    ("Formats", &["A", "B", "C", "D", "E", "F", "G"]),
    ("Layout", &["A", "B", "C", "D", "E", "F"]),
];

/// Case 5's fonts, a column each: the five families by a name Excel holds
/// on Windows (Verdana for DejaVu Sans, which Windows lacks), then Georgia,
/// a name substituted with Liberation Serif.
pub const FAMILIES: [&str; 6] = [
    "Calibri",
    "Arial",
    "Times New Roman",
    "Courier New",
    "Verdana",
    "Georgia",
];

const SHORT: &str = "Ab";
const LONG: &str = "A longer fictional line of text";

fn style(p: &mut Package<Cursor<Vec<u8>>>, s: Style) -> Result<u32, Error> {
    p.add_style(None, &s)
}

fn styled(
    p: &mut Package<Cursor<Vec<u8>>>,
    part: &[u8],
    at: &str,
    v: Value,
    s: u32,
) -> Result<(), Error> {
    let r = cell(at)?;
    p.set_cell(part, r, v);
    p.set_cell_style(part, r, Some(s));
    Ok(())
}

/// The autofit input for one default font (`size` the default's), cases 5
/// to 8 on the sheets of [`FIT_SHEETS`].
fn fit_input(mut p: Package<Cursor<Vec<u8>>>, size: f64) -> Result<Vec<u8>, Error> {
    p.rename_sheet("Sheet1", "Text")?;
    let numbers = p.add_sheet("Numbers")?;
    let formats = p.add_sheet("Formats")?;
    let layout = p.add_sheet("Layout")?;
    let t = SHEET1;
    // Case 5: each family's column holds a short text, a long one, the long
    // one bold and the long one indented at levels 1 and 3.
    for (i, family) in FAMILIES.iter().enumerate() {
        let col = ["A", "B", "C", "D", "E", "F"][i];
        let font = |bold| Font {
            name: Some((*family).into()),
            size: Some(size),
            bold,
            ..Font::default()
        };
        let plain = style(
            &mut p,
            Style {
                font: Some(font(false)),
                ..Style::default()
            },
        )?;
        let bold = style(
            &mut p,
            Style {
                font: Some(font(true)),
                ..Style::default()
            },
        )?;
        let indent = |level| Style {
            font: Some(font(false)),
            alignment: Some(Alignment {
                indent: Some(level),
                ..Alignment::default()
            }),
            ..Style::default()
        };
        let one = style(&mut p, indent(1))?;
        let three = style(&mut p, indent(3))?;
        styled(
            &mut p,
            t,
            &format!("{col}1"),
            Value::Text(SHORT.into()),
            plain,
        )?;
        styled(
            &mut p,
            t,
            &format!("{col}2"),
            Value::Text(LONG.into()),
            plain,
        )?;
        styled(
            &mut p,
            t,
            &format!("{col}3"),
            Value::Text(LONG.into()),
            bold,
        )?;
        styled(&mut p, t, &format!("{col}4"), Value::Text(LONG.into()), one)?;
        styled(
            &mut p,
            t,
            &format!("{col}5"),
            Value::Text(LONG.into()),
            three,
        )?;
    }
    // Case 6: General numbers, a kind to a column.
    for (at, v) in NUMBERS {
        number(&mut p, &numbers, at, v)?;
    }
    // Case 7: rendered formats, a format to a column.
    for (i, (code, v)) in FORMATS.iter().enumerate() {
        let col = ["A", "B", "C", "D", "E", "F", "G"][i];
        let s = style(
            &mut p,
            Style {
                number_format: Some(NumberFormat::Code((*code).into())),
                ..Style::default()
            },
        )?;
        styled(&mut p, &formats, &format!("{col}1"), Value::Number(*v), s)?;
    }
    // Case 8: a merged, a wrapped and a rotated cell, each with a plain one
    // in its column and a plain column beside it.
    let l = layout.as_slice();
    text(&mut p, l, "A1", LONG)?;
    p.merge_cells(l, area("A1:B1")?)?;
    text(&mut p, l, "A2", SHORT)?;
    text(&mut p, l, "B2", SHORT)?;
    let wrap = style(
        &mut p,
        Style {
            alignment: Some(Alignment {
                wrap_text: true,
                ..Alignment::default()
            }),
            ..Style::default()
        },
    )?;
    styled(&mut p, l, "C1", Value::Text(LONG.into()), wrap)?;
    text(&mut p, l, "C2", "Plain beside")?;
    text(&mut p, l, "D1", "A plain neighbour")?;
    let rotate = style(
        &mut p,
        Style {
            alignment: Some(Alignment {
                text_rotation: Some(90),
                ..Alignment::default()
            }),
            ..Style::default()
        },
    )?;
    styled(&mut p, l, "E1", Value::Text(LONG.into()), rotate)?;
    text(&mut p, l, "E2", "Plain")?;
    text(&mut p, l, "F1", "Another plain one")?;
    write(p)
}

/// Case 6's numbers, each `(cell, value)`; from F1 on, P3a's General
/// probes, one to a column (`specs/0058` rulings H 5 and I 3, 4): a
/// negative, twelve integer digits, eleven characters as an integer, below
/// 1E-9, eleven characters as a decimal below 1E-4, a value below 1E-4 whose
/// shortest text is longer, a carry, eleven digits below 1.
const NUMBERS: [(&str, f64); 18] = [
    ("A1", 7.0),
    ("A2", 12345.0),
    ("B1", 1.234567890123456),
    ("B2", 9.876543210987654),
    ("C1", 0.0000123),
    ("C2", 0.00004567),
    ("D1", -98765.4321),
    ("D2", -3.5),
    ("E1", 123456789012345.0),
    ("E2", 1234567.891),
    ("F1", -9.876543210987654),
    ("G1", 123456789012.0),
    ("H1", 99999999999.0),
    ("I1", 5e-10),
    ("J1", 1e-9),
    ("K1", 0.000012345678),
    ("L1", 9.99999999999),
    ("M1", 0.12345678901),
];

/// Case 7's formats, each `(code, value)`: fixed with separators, percent,
/// currency, a date, a time, a negative date serial, text.
const FORMATS: [(&str, f64); 7] = [
    ("#,##0.00", 1234567.891),
    ("0.00%", 0.12345),
    ("\"$\"#,##0.00", 9876.5),
    ("yyyy-mm-dd", 45000.0),
    ("h:mm:ss", 0.5123),
    ("yyyy-mm-dd", -5.0),
    ("@", 12345.0),
];

/// Case 9's input: the template with its sheet named History, one text.
fn history_input() -> Result<Vec<u8>, Error> {
    let part = substitute(&template_part(WORKBOOK)?, SHEET_FROM, HISTORY)?;
    let mut p = substituted(WORKBOOK, part)?;
    text(&mut p, SHEET1, "A1", "A fictional history sheet")?;
    write(p)
}

fn sheet_part(p: &mut Package<Cursor<Vec<u8>>>, name: &str) -> Result<Vec<u8>, Error> {
    Ok(p.workbook()?
        .sheet(name)
        .ok_or(Error::Package("no such sheet"))?
        .part
        .clone())
}

/// The output: the input opened, the edit made, written.
pub fn apply(input: &[u8], edit: &Edit) -> Result<Vec<u8>, Error> {
    let mut p = open(input)?;
    let repair = !matches!(edit, Edit::Fit | Edit::None);
    if repair {
        p.set_reference_repair(true);
    }
    match edit {
        Edit::Rename(from, to) => p.rename_sheet(from, to)?,
        Edit::Remove(name) => p.remove_sheet(name)?,
        Edit::InsertRows(s, at, n) => {
            let part = sheet_part(&mut p, s)?;
            p.insert_rows(&part, *at, *n)?
        }
        Edit::DeleteRows(s, at, n) => {
            let part = sheet_part(&mut p, s)?;
            p.delete_rows(&part, *at, *n)?
        }
        Edit::InsertColumns(s, at, n) => {
            let part = sheet_part(&mut p, s)?;
            p.insert_columns(&part, *at, *n)?
        }
        Edit::DeleteColumns(s, at, n) => {
            let part = sheet_part(&mut p, s)?;
            p.delete_columns(&part, *at, *n)?
        }
        Edit::Fit => {
            for (sheet, _) in FIT_SHEETS {
                let part = sheet_part(&mut p, sheet)?;
                p.autofit_columns(&part)?;
            }
        }
        Edit::None => {}
    }
    if repair {
        let mut out = Vec::new();
        p.write_to_reporting(&mut out)?;
        Ok(out)
    } else {
        write(p)
    }
}

fn items(list: &[(&'static str, &'static str, &str)]) -> Vec<Item> {
    list.iter()
        .map(|(s, k, i)| (*s, *k, (*i).to_string()))
        .collect()
}

/// Case 1's items, on `Main`.
fn rename_items() -> Vec<Item> {
    items(&[
        ("Main", "cell", "A2"),
        ("Main", "cell", "A3"),
        ("Main", "cell", "A4"),
        ("Main", "cell", "A5"),
        ("Main", "cell", "A6"),
        ("Main", "name", "DataRange"),
        ("Main", "name", "OldRange"),
        ("Main", "rule", "1"),
        ("Main", "link", "C2"),
        ("Main", "link", "C3"),
        ("Main", "series", "1:1"),
        ("Main", "series", "1:2"),
    ])
}

/// Case 2's items, on `Main`.
fn remove_items() -> Vec<Item> {
    items(&[
        ("Main", "cell", "A2"),
        ("Main", "cell", "A3"),
        ("Main", "cell", "A4"),
        ("Main", "cell", "A5"),
        ("Main", "cell", "A6"),
        ("Main", "cell", "A7"),
        ("Main", "cell", "A8"),
        ("Main", "cell", "A9"),
        ("Main", "cell", "A10"),
        ("Main", "cell", "A11"),
        ("Main", "cell", "A12"),
        ("Main", "rule", "1"),
        ("Main", "name", "GoneRange"),
        ("Main", "series", "1:1"),
        ("Main", "series", "1:2"),
    ])
}

/// Case 3's items: every formula on `Calc` and the two on `Grid`, read at
/// the cell the formula sits in after the edit.
fn shift_items(grid_h: [&'static str; 2]) -> Vec<Item> {
    let mut out: Vec<Item> = CALC_FORMULAS
        .iter()
        .map(|(at, _)| ("Calc", "cell", (*at).to_string()))
        .collect();
    out.push(("Grid", "cell", grid_h[0].to_string()));
    out.push(("Grid", "cell", grid_h[1].to_string()));
    out
}

/// Cases 5 to 8's items: each column's width, then each filled cell.
fn fit_items() -> Vec<Item> {
    let mut out = Vec::new();
    for (sheet, cols) in FIT_SHEETS {
        for col in cols {
            out.push((sheet, "width", (*col).to_string()));
        }
    }
    for col in ["A", "B", "C", "D", "E", "F"] {
        for row in 1..=5 {
            out.push(("Text", "cell", format!("{col}{row}")));
        }
    }
    for (at, _) in NUMBERS {
        out.push(("Numbers", "cell", at.to_string()));
    }
    for col in ["A", "B", "C", "D", "E", "F", "G"] {
        out.push(("Formats", "cell", format!("{col}1")));
    }
    for at in ["A1", "A2", "B2", "C1", "C2", "D1", "E1", "E2", "F1"] {
        out.push(("Layout", "cell", at.to_string()));
    }
    out
}

/// The whole set, deterministic.
pub fn build() -> Result<Set, Error> {
    let styles = template_part(STYLES)?;
    let arial = substitute(&styles, FONT_FROM, ARIAL)?;
    let aptos = substitute(&styles, FONT_FROM, APTOS_NARROW)?;
    let inputs = vec![
        Input {
            name: "c01-rename",
            built: Built::Calls,
            bytes: rename_input()?,
        },
        Input {
            name: "c02-remove",
            built: Built::Calls,
            bytes: remove_input()?,
        },
        Input {
            name: "c03-shift",
            built: Built::Calls,
            bytes: shift_input()?,
        },
        Input {
            name: "c04-rules",
            built: Built::Calls,
            bytes: rules_input()?,
        },
        Input {
            name: "c05-08-calibri-11",
            built: Built::Calls,
            bytes: fit_input(Package::new()?, 11.0)?,
        },
        Input {
            name: "c05-08-arial-10",
            built: Built::Substitution,
            bytes: fit_input(substituted(STYLES, arial)?, 10.0)?,
        },
        Input {
            name: "c05-08-aptos-narrow-11",
            built: Built::Substitution,
            bytes: fit_input(substituted(STYLES, aptos)?, 11.0)?,
        },
        Input {
            name: "c09-history",
            built: Built::Substitution,
            bytes: history_input()?,
        },
    ];
    let cases = vec![
        Case {
            id: "1a",
            input: "c01-rename",
            output: "c01a-rename-quoted-new",
            edit: Edit::Rename("Data", "New Data"),
            items: rename_items(),
        },
        Case {
            id: "1b",
            input: "c01-rename",
            output: "c01b-rename-bare-new",
            edit: Edit::Rename("Data", "Figures"),
            items: rename_items(),
        },
        Case {
            id: "1c",
            input: "c01-rename",
            output: "c01c-rename-quoted-old",
            edit: Edit::Rename("Old Data", "Archive"),
            items: rename_items(),
        },
        Case {
            id: "2",
            input: "c02-remove",
            output: "c02-remove",
            edit: Edit::Remove("Gone"),
            items: remove_items(),
        },
        Case {
            id: "3a",
            input: "c03-shift",
            output: "c03a-insert-rows",
            edit: Edit::InsertRows("Grid", 5, 2),
            items: shift_items(["H2", "H3"]),
        },
        Case {
            id: "3b",
            input: "c03-shift",
            output: "c03b-delete-rows",
            edit: Edit::DeleteRows("Grid", 5, 2),
            items: shift_items(["H2", "H3"]),
        },
        Case {
            id: "3c",
            input: "c03-shift",
            output: "c03c-insert-columns",
            edit: Edit::InsertColumns("Grid", 3, 1),
            items: shift_items(["I2", "I3"]),
        },
        Case {
            id: "3d",
            input: "c03-shift",
            output: "c03d-delete-columns",
            edit: Edit::DeleteColumns("Grid", 3, 1),
            items: shift_items(["G2", "G3"]),
        },
        Case {
            id: "4",
            input: "c04-rules",
            output: "c04-rules-first-cell-deleted",
            edit: Edit::DeleteRows("Rules", 2, 1),
            items: items(&[
                ("Rules", "rule", "1"),
                ("Rules", "validation", "C2"),
                ("Rules", "validation", "C9"),
            ]),
        },
        Case {
            id: "5-8 calibri",
            input: "c05-08-calibri-11",
            output: "c05-08-calibri-11-fitted",
            edit: Edit::Fit,
            items: fit_items(),
        },
        Case {
            id: "5-8 arial",
            input: "c05-08-arial-10",
            output: "c05-08-arial-10-fitted",
            edit: Edit::Fit,
            items: fit_items(),
        },
        Case {
            id: "5-8 aptos",
            input: "c05-08-aptos-narrow-11",
            output: "c05-08-aptos-narrow-11-fitted",
            edit: Edit::Fit,
            items: fit_items(),
        },
        Case {
            id: "9",
            input: "c09-history",
            output: "c09-history-unedited",
            edit: Edit::None,
            items: items(&[("History", "cell", "A1")]),
        },
    ];
    let mut outputs = Vec::new();
    for case in &cases {
        let input = inputs
            .iter()
            .find(|i| i.name == case.input)
            .ok_or(Error::Package("a case names no input"))?;
        outputs.push((case.output, apply(&input.bytes, &case.edit)?));
    }
    Ok(Set {
        inputs,
        cases,
        outputs,
    })
}

/// The manifest's text.
pub fn manifest(set: &Set) -> String {
    let mut out = String::from(MANIFEST_HEADER);
    out.push('\n');
    for case in &set.cases {
        let built = set
            .inputs
            .iter()
            .find(|i| i.name == case.input)
            .map_or("calls", |i| i.built.key());
        for (sheet, kind, item) in &case.items {
            out.push_str(&format!(
                "{}\t{}.xlsx\t{}.xlsx\t{}\t{}\t{}\t{}\t{}\n",
                case.id,
                case.input,
                case.output,
                case.edit.text(),
                built,
                sheet,
                kind,
                item
            ));
        }
    }
    out
}

/// The checklist's text (point 8): one line to fill per thing only the eye
/// sees.
pub fn checklist(set: &Set) -> String {
    let mut out = String::from(
        "emend Excel check, Milestone 10 part 5: the checklist (specs/0058, P2 point 8)\n\
         Fill each line after the colon: yes, no, or a few words. Every file is under files\\output.\n\n",
    );
    let mut line = |text: String| {
        out.push_str(&text);
        out.push_str(": \n");
    };
    for case in set.cases.iter().filter(|c| c.id.starts_with('1')) {
        for cell in ["C2", "C3"] {
            line(format!(
                "case {} {}.xlsx, Main!{cell}: the hyperlink followed reaches the sheet its text names",
                case.id, case.output
            ));
        }
        line(format!(
            "case {} {}.xlsx, Main: the chart draws both series",
            case.id, case.output
        ));
    }
    for case in set.cases.iter().filter(|c| c.id == "2") {
        line(format!(
            "case 2 {}.xlsx, Main: the chart draws",
            case.output
        ));
        line(format!(
            "case 2 {}.xlsx, Main!A2:A7: the formulas on the removed sheet show an error value",
            case.output
        ));
        line(format!(
            "case 2 {}.xlsx, Main: Conditional Formatting, Manage Rules (This Worksheet) shows the rule's formula as",
            case.output
        ));
    }
    for case in set.cases.iter().filter(|c| c.id.starts_with("5-8")) {
        for (sheet, _) in FIT_SHEETS {
            let except = if sheet == "Formats" {
                " but F1, the negative date"
            } else {
                ""
            };
            line(format!(
                "case {} {}.xlsx, {sheet}: no cell{except} shows a run of number signs",
                case.id, case.output
            ));
        }
    }
    line("any file: Excel offered a repair or showed a recovery notice (name the file)".into());
    out
}

fn run(out: &Path) -> Result<String, String> {
    if out.exists() {
        return Err("the output directory exists".into());
    }
    let set = build().map_err(|e| format!("a case cannot be built through emend's calls: {e}"))?;
    let inputs = out.join("files").join("input");
    let outputs = out.join("files").join("output");
    let io = |e: std::io::Error| format!("cannot write the set ({})", e.kind());
    std::fs::create_dir_all(&inputs).map_err(io)?;
    std::fs::create_dir_all(&outputs).map_err(io)?;
    for input in &set.inputs {
        std::fs::write(inputs.join(format!("{}.xlsx", input.name)), &input.bytes).map_err(io)?;
    }
    for (name, bytes) in &set.outputs {
        std::fs::write(outputs.join(format!("{name}.xlsx")), bytes).map_err(io)?;
    }
    let manifest = manifest(&set);
    std::fs::write(out.join("manifest.tsv"), &manifest).map_err(io)?;
    std::fs::write(out.join("checklist.txt"), checklist(&set)).map_err(io)?;
    let substituted = set
        .inputs
        .iter()
        .filter(|i| i.built == Built::Substitution)
        .count();
    Ok(format!(
        "inputs {} ({} by substitution); cases {}; outputs {}; manifest items {}",
        set.inputs.len(),
        substituted,
        set.cases.len(),
        set.outputs.len(),
        manifest.lines().count() - 1
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let result = match args.len() {
        2 => run(&PathBuf::from(&args[1])),
        3 if args[1] == "m11" => m11::run(&PathBuf::from(&args[2])),
        _ => {
            eprintln!("usage: excel-set [m11] <out dir>");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
