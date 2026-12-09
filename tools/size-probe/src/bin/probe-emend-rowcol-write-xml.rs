//! probe-emend-rowcol-write-xml: the feature `rowcol`'s consumer, built
//! alone with its own feature set, measured beside the core probe as the
//! `dates` probe is (`specs/0018-rows-and-columns.md`, "Size", under
//! decision 7 A).
//!
//! `probe-emend-format-write-xml`'s work, unchanged, then the second output
//! opened and written to the group output with M3 part 4's calls
//! (`specs/0026-grouping-and-line-styles.md`, "Size"): two rows from the
//! group row grouped at level 1 hidden, the row after them collapsed, two
//! columns from the group column grouped at level 1, the summary rows
//! above, and a style the probe adds on the row after the collapsed one and
//! on the column after the group; the rows and columns carrying a level,
//! `collapsed` and a style read back through the probe's own `quick-xml`
//! walk, five more lines, `level_rows`, `collapsed_rows`, `styled_rows`,
//! `level_cols` and `styled_cols`. That output is then opened and written to
//! the fourth output with `insert_rows` of one row at a row from the command
//! line, which moves the groups, then that opened and written to the fifth
//! output with `delete_columns` of one column at a column from the command
//! line. After each, the sheet's cell count and the number cell, found by its
//! value (P4 ruling 3), read back: four more lines, `cells_inserted`,
//! `moved_row`, `cells_deleted` and `moved_col`, so both axes and both
//! directions of the rule are linked and nothing is dead.
//!
//! Every name, part, reference, code, formula text, font name, index and
//! area comes from the command line, so the compiler cannot prove an edit
//! or a read path dead and drop it.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

use emend::cells::{Area, CellRef, FormulaKind, Value};
use emend::package::{CALC_CHAIN, Package, THEME};
use emend::styles::{
    Alignment, Border, BorderStyle, Color, Fill, Font, Gradient, GradientKind, Horizontal,
    NumberFormat, Pattern, Protection, Side, Stop, Style, Vertical,
};
use emend::{BYTE_ORDER_MARK, Replacement, Stream};
use quick_xml::Reader;
use quick_xml::events::Event;

const USAGE: &str = "usage: probe-emend-rowcol-write-xml <archive> <output> \
<part to replace> <override part name> <content type> <sheet part> \
<number at> <text at> <boolean at> <clear at> <second output> <format code> \
<formula at> <formula text> <sheet name> <new sheet name> <third output> <font name> \
<column> <row> <freeze at> <merge area> <fourth output> <insert row> <fifth output> \
<delete column> <group output> <group row> <group column> <style name>";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [
        input,
        output,
        replace,
        over,
        content_type,
        sheet,
        number_at,
        text_at,
        boolean_at,
        clear_at,
        second,
        code,
        formula_at,
        formula,
        added,
        renamed,
        third,
        font_name,
        column,
        row,
        freeze_at,
        merge_area,
        fourth,
        insert_row,
        fifth,
        delete_column,
        grouped,
        group_row,
        group_column,
        style_name,
    ] = args.as_slice()
    else {
        let _ = writeln!(io::stderr(), "error: {USAGE}");
        return ExitCode::from(2);
    };
    let names = Names {
        replace: replace.as_bytes(),
        over: over.as_bytes(),
        content_type: content_type.as_bytes(),
        sheet: sheet.as_bytes(),
    };
    let at = [number_at, text_at, boolean_at, clear_at, formula_at]
        .map(|a| CellRef::parse(a.as_bytes()));
    let [
        Some(number_at),
        Some(text_at),
        Some(boolean_at),
        Some(clear_at),
        Some(formula_at),
    ] = at
    else {
        let _ = writeln!(io::stderr(), "error: a reference is not of the form A1");
        return ExitCode::from(2);
    };
    let Some(code) = code.to_str() else {
        let _ = writeln!(io::stderr(), "error: the format code is not UTF-8");
        return ExitCode::from(2);
    };
    let Some(formula) = formula.to_str() else {
        let _ = writeln!(io::stderr(), "error: the formula text is not UTF-8");
        return ExitCode::from(2);
    };
    let Some(font_name) = font_name.to_str() else {
        let _ = writeln!(io::stderr(), "error: the font name is not UTF-8");
        return ExitCode::from(2);
    };
    let Some(style_name) = style_name.to_str() else {
        let _ = writeln!(io::stderr(), "error: the style name is not UTF-8");
        return ExitCode::from(2);
    };
    let (Some(column), Some(row)) = (
        column.to_str().and_then(|c| c.parse::<u32>().ok()),
        row.to_str().and_then(|r| r.parse::<u32>().ok()),
    ) else {
        let _ = writeln!(io::stderr(), "error: a column or row is not a decimal u32");
        return ExitCode::from(2);
    };
    let (Some(insert_row), Some(delete_column)) = (
        insert_row.to_str().and_then(|r| r.parse::<u32>().ok()),
        delete_column.to_str().and_then(|c| c.parse::<u32>().ok()),
    ) else {
        let _ = writeln!(
            io::stderr(),
            "error: the shift row or column is not a decimal u32"
        );
        return ExitCode::from(2);
    };
    let (Some(group_row), Some(group_column)) = (
        group_row.to_str().and_then(|r| r.parse::<u32>().ok()),
        group_column.to_str().and_then(|c| c.parse::<u32>().ok()),
    ) else {
        let _ = writeln!(
            io::stderr(),
            "error: the group row or column is not a decimal u32"
        );
        return ExitCode::from(2);
    };
    let (Some(freeze_at), Some(merge_area)) = (
        CellRef::parse(freeze_at.as_bytes()),
        Area::parse(merge_area.as_bytes()),
    ) else {
        let _ = writeln!(
            io::stderr(),
            "error: the freeze cell or the merge area does not parse"
        );
        return ExitCode::from(2);
    };
    let (Some(added), Some(renamed)) = (added.to_str(), renamed.to_str()) else {
        let _ = writeln!(io::stderr(), "error: a sheet name is not UTF-8");
        return ExitCode::from(2);
    };
    let edits = CellEdits {
        number_at,
        text_at,
        boolean_at,
        clear_at,
        code: code.to_string(),
        formula_at,
        formula: formula.to_string(),
        added: added.to_string(),
        renamed: renamed.to_string(),
        font_name: font_name.to_string(),
        style_name: style_name.to_string(),
        column,
        row,
        freeze_at,
        merge_area,
    };
    let result = run(input, output, &names).and_then(|counts| {
        let written = edit(input, second, names.sheet, &edits)?;
        let new_bytes = new_workbook(third)?;
        let outline = outline(second, grouped, names.sheet, group_row, group_column)?;
        let shifted = shifts(
            grouped,
            fourth,
            fifth,
            names.sheet,
            insert_row,
            delete_column,
        )?;
        Ok((counts, written, new_bytes, outline, shifted))
    });
    match result {
        Ok((counts, written, new_bytes, outline, shifted)) => {
            let _ = writeln!(
                io::stdout(),
                "sheets {}\nelements {}\nitems {}\ncells {}\nsum {}\ntext {}\nwritten {}\n\
                 xfs_before {}\nnumfmts_before {}\nxfs_after {}\nnumfmts_after {}\n\
                 number_style {}\ntext_style {}\nfull_calc {}\nchain {}\nformula_read_back {}\n\
                 sheets {}\nfirst_name {}\nfirst_part {}\nnew_bytes {}\n\
                 fonts {}\nfills {}\nborders {}\nfull_style {}\nfull_font {}\nfull_fill {}\n\
                 full_border {}\nnamed_xfs {}\ngradient_fill {}\nnamed_fill {}\nnamed_xf {}\nmerges {}\nlevel_rows {}\ncollapsed_rows {}\n\
                 styled_rows {}\nlevel_cols {}\nstyled_cols {}\ncells_inserted {}\n\
                 moved_row {}\ncells_deleted {}\nmoved_col {}",
                counts.sheets,
                counts.elements,
                counts.items,
                counts.cells,
                counts.sum,
                counts.text,
                written.cells,
                written.xfs_before,
                written.numfmts_before,
                written.xfs_after,
                written.numfmts_after,
                style(written.number_style),
                style(written.text_style),
                u64::from(written.full_calc),
                u64::from(written.chain),
                u64::from(written.formula_read_back),
                written.sheets,
                written.first_name,
                written.first_part,
                new_bytes,
                style(written.fonts),
                style(written.fills),
                style(written.borders),
                style(written.number_style),
                style(written.full_ids.0),
                style(written.full_ids.1),
                style(written.full_ids.2),
                written.named_xfs,
                style(written.gradient_fill),
                style(written.named_fill),
                style(written.named_xf),
                written.merges,
                outline.level_rows,
                outline.collapsed_rows,
                outline.styled_rows,
                outline.level_cols,
                outline.styled_cols,
                shifted.cells_inserted,
                shifted.moved_row,
                shifted.cells_deleted,
                shifted.moved_col,
            );
            ExitCode::SUCCESS
        }
        Err(message) => {
            let _ = writeln!(io::stderr(), "error: {message}");
            ExitCode::from(2)
        }
    }
}

/// What the edits and the reads are made from, all of it from the command
/// line.
struct Names<'a> {
    replace: &'a [u8],
    over: &'a [u8],
    content_type: &'a [u8],
    sheet: &'a [u8],
}

/// Where the part 4 edits go, the code the part 5 addition takes, where the
/// part 6 formula goes and its text, and the two sheet names M2 part 1's
/// edits use, all of it from the command line.
struct CellEdits {
    number_at: CellRef,
    text_at: CellRef,
    boolean_at: CellRef,
    clear_at: CellRef,
    code: String,
    formula_at: CellRef,
    formula: String,
    added: String,
    renamed: String,
    font_name: String,
    style_name: String,
    column: u32,
    row: u32,
    freeze_at: CellRef,
    merge_area: Area,
}

/// What the second write is checked by: the cells read back, the styles
/// counts before the edits and after the write, and the two styled cells'
/// `style` read back.
struct Written {
    cells: u64,
    xfs_before: u64,
    numfmts_before: u64,
    xfs_after: u64,
    numfmts_after: u64,
    number_style: Option<u32>,
    text_style: Option<u32>,
    full_calc: bool,
    chain: bool,
    formula_read_back: bool,
    sheets: u64,
    first_name: u64,
    first_part: u64,
    fonts: Option<u32>,
    fills: Option<u32>,
    borders: Option<u32>,
    full_ids: (Option<u32>, Option<u32>, Option<u32>),
    named_xfs: u64,
    gradient_fill: Option<u32>,
    named_fill: Option<u32>,
    named_xf: Option<u32>,
    merges: u64,
}

/// A cell's `style` as printed: the index, or `none`.
fn style(style: Option<u32>) -> String {
    style.map_or_else(|| "none".to_string(), |s| s.to_string())
}

/// Part 4's own work: the input opened again, the four cell edits and the
/// recipe recorded, the write to `second`, and the cell count of `sheet` read
/// back from it. Part 5's own work on the same package: the styles counts,
/// the two additions and the two style edits before the write, and the
/// counts and the two cells' styles read back after it. Part 6's own work:
/// the formula set before the write, and the workbook's two flags and the
/// formula read back after it. M2 part 1's own work: the four sheet edits
/// before the write, and the sheet count and the first sheet's name and part
/// read back after it.
fn edit(
    input: &std::ffi::OsStr,
    second: &std::ffi::OsStr,
    sheet: &[u8],
    edits: &CellEdits,
) -> Result<Written, String> {
    let file = File::open(input).map_err(|e| e.kind().to_string())?;
    let mut package = Package::open(BufReader::new(file)).map_err(|e| e.to_string())?;
    package.set_cell(sheet, edits.number_at, Value::Number(2.5));
    package.set_cell(sheet, edits.text_at, Value::Text("probe".to_string()));
    package.set_cell(sheet, edits.boolean_at, Value::Boolean(true));
    package.clear_cell(sheet, edits.clear_at);
    package.drop_calc_chain().map_err(|e| e.to_string())?;

    let styles = package.styles().map_err(|e| e.to_string())?;
    let xfs_before = styles.cell_xfs.len() as u64;
    let numfmts_before = styles.num_fmts.len() as u64;
    let coded = package
        .add_cell_style(Some(0), NumberFormat::Code(edits.code.clone()))
        .map_err(|e| e.to_string())?;
    let built_in = package
        .add_cell_style(None, NumberFormat::BuiltIn(14))
        .map_err(|e| e.to_string())?;
    package.set_cell_style(sheet, edits.number_at, Some(coded));
    package.set_cell_style(sheet, edits.text_at, Some(built_in));
    package.set_cell(
        sheet,
        edits.formula_at,
        Value::Formula(edits.formula.clone()),
    );
    let first = package
        .sheets()
        .map_err(|e| e.to_string())?
        .first()
        .map(|sheet| sheet.name.clone())
        .ok_or("the workbook has no sheet")?;
    package.add_sheet(&edits.added).map_err(|e| e.to_string())?;
    package
        .move_sheet(&edits.added, 0)
        .map_err(|e| e.to_string())?;
    package
        .rename_sheet(&edits.added, &edits.renamed)
        .map_err(|e| e.to_string())?;
    package.remove_sheet(&first).map_err(|e| e.to_string())?;
    let full = package
        .add_style(Some(0), &full_style(&edits.font_name))
        .map_err(|e| e.to_string())?;
    package.set_cell_style(sheet, edits.number_at, Some(full));
    let gradient_at = package
        .add_style(None, &gradient_style())
        .map_err(|e| e.to_string())?;
    package.set_cell_style(sheet, edits.text_at, Some(gradient_at));
    let named_at = package
        .add_named_style(
            &edits.style_name,
            &Style {
                font: full_style(&edits.font_name).font,
                ..Style::default()
            },
        )
        .map_err(|e| e.to_string())?;
    let naming_at = package
        .add_style(
            None,
            &Style {
                named: Some(named_at),
                ..Style::default()
            },
        )
        .map_err(|e| e.to_string())?;
    package.set_cell_style(sheet, edits.boolean_at, Some(naming_at));
    let next_column = edits
        .column
        .checked_add(1)
        .ok_or("the column is the last u32")?;
    let next_row = edits.row.checked_add(1).ok_or("the row is the last u32")?;
    package
        .set_column_width(sheet, edits.column, Some(20.5))
        .map_err(|e| e.to_string())?;
    package
        .set_column_hidden(sheet, next_column, true)
        .map_err(|e| e.to_string())?;
    package
        .set_row_height(sheet, edits.row, Some(30.0))
        .map_err(|e| e.to_string())?;
    package
        .set_row_hidden(sheet, next_row, true)
        .map_err(|e| e.to_string())?;
    package
        .freeze_panes(sheet, Some(edits.freeze_at))
        .map_err(|e| e.to_string())?;
    package
        .merge_cells(sheet, edits.merge_area)
        .map_err(|e| e.to_string())?;

    let out = File::create(second).map_err(|e| e.kind().to_string())?;
    let mut writer = BufWriter::new(out);
    package.write_to(&mut writer).map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.kind().to_string())?;
    drop(writer);

    let file = File::open(second).map_err(|e| e.kind().to_string())?;
    let mut written = Package::open(BufReader::new(file)).map_err(|e| e.to_string())?;
    let styles = written.styles().map_err(|e| e.to_string())?;
    let xfs_after = styles.cell_xfs.len() as u64;
    let numfmts_after = styles.num_fmts.len() as u64;
    let (fonts, fills, borders) = (styles.fonts(), styles.fills(), styles.borders());
    let full_ids = styles
        .cell_xfs
        .get(full as usize)
        .map_or((None, None, None), |xf| {
            (xf.font_id, xf.fill_id, xf.border_id)
        });
    let named_xfs = styles.cell_style_xfs.len() as u64;
    let gradient_fill = styles
        .cell_xfs
        .get(gradient_at as usize)
        .and_then(|xf| xf.fill_id);
    let (named_fill, named_xf) = styles
        .cell_xfs
        .get(naming_at as usize)
        .map_or((None, None), |xf| (xf.fill_id, xf.xf_id));
    let workbook = written.workbook().map_err(|e| e.to_string())?;
    let full_calc = workbook.full_calc_on_load;
    let chain = workbook.calc_chain.is_some();
    let sheets = workbook.sheets.len() as u64;
    let (first_name, first_part) = workbook
        .sheets
        .first()
        .map(|sheet| (sheet.name.len() as u64, sheet.part.len() as u64))
        .ok_or("the output has no sheet")?;
    let mut formula_read_back = false;
    let mut count = 0u64;
    let mut number_style = None;
    let mut text_style = None;
    for cell in written.cells(sheet).map_err(|e| e.to_string())? {
        let cell = cell.map_err(|e| e.to_string())?;
        count += 1;
        if cell.reference == edits.number_at {
            number_style = cell.style;
        } else if cell.reference == edits.text_at {
            text_style = cell.style;
        } else if cell.reference == edits.formula_at {
            formula_read_back = cell.value.is_none()
                && cell.formula.as_ref().is_some_and(|formula| {
                    formula.kind == FormulaKind::Normal && formula.text == edits.formula
                });
        }
    }
    let index = written
        .part(sheet)
        .ok_or("the output has no such sheet part")?;
    let merges = count_named(&mut written, index, b"mergeCell")?;
    Ok(Written {
        cells: count,
        xfs_before,
        numfmts_before,
        xfs_after,
        numfmts_after,
        number_style,
        text_style,
        full_calc,
        chain,
        formula_read_back,
        sheets,
        first_name,
        first_part,
        fonts,
        fills,
        borders,
        full_ids,
        named_xfs,
        gradient_fill,
        named_fill,
        named_xf,
        merges,
    })
}

/// What the group write is checked by: the rows carrying a level above 0,
/// `collapsed="1"` and the probe's style with `customFormat="1"`, and the
/// columns carrying a level above 0 and the probe's style.
struct Outline {
    level_rows: u64,
    collapsed_rows: u64,
    styled_rows: u64,
    level_cols: u64,
    styled_cols: u64,
}

/// M3 part 4's own work: `second` opened and written to `grouped` with the
/// groups, the collapsed row, the summary and the two line styles, then the
/// sheet part read back.
fn outline(
    second: &std::ffi::OsStr,
    grouped: &std::ffi::OsStr,
    sheet: &[u8],
    row: u32,
    column: u32,
) -> Result<Outline, String> {
    let file = File::open(second).map_err(|e| e.kind().to_string())?;
    let mut package = Package::open(BufReader::new(file)).map_err(|e| e.to_string())?;
    let last_row = row
        .checked_add(1)
        .ok_or("the group row is near the last u32")?;
    let last_column = column
        .checked_add(1)
        .ok_or("the group column is near the last u32")?;
    let bold = Style {
        font: Some(Font {
            bold: true,
            ..Font::default()
        }),
        ..Style::default()
    };
    let added = package
        .add_style(Some(0), &bold)
        .map_err(|e| e.to_string())?;
    package
        .group_rows(sheet, row, last_row, 1, true)
        .map_err(|e| e.to_string())?;
    package
        .set_row_collapsed(sheet, last_row + 1, true)
        .map_err(|e| e.to_string())?;
    package
        .group_columns(sheet, column, last_column, 1, false)
        .map_err(|e| e.to_string())?;
    package.set_outline_summary(sheet, Some(false), None);
    package
        .set_row_style(sheet, last_row + 2, Some(added))
        .map_err(|e| e.to_string())?;
    package
        .set_column_style(sheet, last_column + 1, Some(added))
        .map_err(|e| e.to_string())?;
    write_package(package, grouped)?;

    let file = File::open(grouped).map_err(|e| e.kind().to_string())?;
    let mut written = Package::open(BufReader::new(file)).map_err(|e| e.to_string())?;
    let index = written
        .part(sheet)
        .ok_or("the output has no such sheet part")?;
    let mut part = written.read_part(index).map_err(|e| e.to_string())?;
    let mut xml = Vec::new();
    part.read_to_end(&mut xml)
        .map_err(|e| e.kind().to_string())?;
    let style = added.to_string().into_bytes();
    let mut reader = Reader::from_reader(xml.as_slice());
    let mut buf = Vec::new();
    let mut counts = Outline {
        level_rows: 0,
        collapsed_rows: 0,
        styled_rows: 0,
        level_cols: 0,
        styled_cols: 0,
    };
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(start) | Event::Empty(start)) => {
                let local = start.local_name().into_inner().as_bytes().to_vec();
                let value = |name: &[u8]| -> Option<Vec<u8>> {
                    start
                        .attributes()
                        .flatten()
                        .find(|attribute| attribute.key.into_inner().as_bytes() == name)
                        .map(|attribute| attribute.value.as_bytes().to_vec())
                };
                let leveled = value(b"outlineLevel").is_some_and(|level| level != b"0");
                let styled = |name: &[u8]| value(name).as_deref() == Some(style.as_slice());
                if local == b"row" {
                    counts.level_rows += u64::from(leveled);
                    counts.collapsed_rows +=
                        u64::from(value(b"collapsed").as_deref() == Some(b"1".as_slice()));
                    counts.styled_rows += u64::from(
                        styled(b"s") && value(b"customFormat").as_deref() == Some(b"1".as_slice()),
                    );
                } else if local == b"col" {
                    counts.level_cols += u64::from(leveled);
                    counts.styled_cols += u64::from(styled(b"style"));
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return Err("the sheet part is not well-formed XML".into()),
        }
        buf.clear();
    }
    Ok(counts)
}

/// What the fourth and fifth writes are checked by: the sheet's cell count
/// after each, and the number cell's row after the insertion and its column
/// after the deletion, found by its value.
struct Shifted {
    cells_inserted: u64,
    moved_row: u32,
    cells_deleted: u64,
    moved_col: u32,
}

/// The feature's own work: the group output opened and written to `fourth`
/// with one row inserted at `row`, that opened and written to `fifth` with one column
/// deleted at `column`, each read back.
fn shifts(
    second: &std::ffi::OsStr,
    fourth: &std::ffi::OsStr,
    fifth: &std::ffi::OsStr,
    sheet: &[u8],
    row: u32,
    column: u32,
) -> Result<Shifted, String> {
    let file = File::open(second).map_err(|e| e.kind().to_string())?;
    let mut package = Package::open(BufReader::new(file)).map_err(|e| e.to_string())?;
    // Built with `refs` as well, the reference repair's cost (specs/0055,
    // ruling B 6): the same shifts with the switch on.
    #[cfg(feature = "refs")]
    package.set_reference_repair(true);
    package
        .insert_rows(sheet, row, 1)
        .map_err(|e| e.to_string())?;
    write_package(package, fourth)?;
    let (cells_inserted, at) = number_cell(fourth, sheet)?;

    let file = File::open(fourth).map_err(|e| e.kind().to_string())?;
    let mut package = Package::open(BufReader::new(file)).map_err(|e| e.to_string())?;
    #[cfg(feature = "refs")]
    package.set_reference_repair(true);
    package
        .delete_columns(sheet, column, 1)
        .map_err(|e| e.to_string())?;
    write_package(package, fifth)?;
    let (cells_deleted, after) = number_cell(fifth, sheet)?;
    Ok(Shifted {
        cells_inserted,
        moved_row: at.row,
        cells_deleted,
        moved_col: after.col,
    })
}

/// A package written to `path`.
fn write_package<R: io::Read + io::Seek>(
    package: Package<R>,
    path: &std::ffi::OsStr,
) -> Result<(), String> {
    let out = File::create(path).map_err(|e| e.kind().to_string())?;
    let mut writer = BufWriter::new(out);
    package.write_to(&mut writer).map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.kind().to_string())
}

/// The cell count of `sheet` in the package at `path`, and the reference of
/// the cell holding the probe's number, 2.5.
fn number_cell(path: &std::ffi::OsStr, sheet: &[u8]) -> Result<(u64, CellRef), String> {
    let file = File::open(path).map_err(|e| e.kind().to_string())?;
    let mut package = Package::open(BufReader::new(file)).map_err(|e| e.to_string())?;
    let mut count = 0u64;
    let mut found = None;
    for cell in package.cells(sheet).map_err(|e| e.to_string())? {
        let cell = cell.map_err(|e| e.to_string())?;
        count += 1;
        if cell.number() == Some(2.5) {
            found = Some(cell.reference);
        }
    }
    Ok((count, found.ok_or("the number cell is not in the output")?))
}

/// The elements named `name` (local name) in one part, through the crate's
/// own `Stream`.
fn count_named<R: io::Read + io::Seek>(
    package: &mut Package<R>,
    index: usize,
    name: &[u8],
) -> Result<u64, String> {
    let part = package.read_part(index).map_err(|e| e.to_string())?;
    let mut stream = Stream::new(part, index).map_err(|e| e.to_string())?;
    let mut count = 0u64;
    while let Some(token) = stream.next().map_err(|e| e.to_string())? {
        if let Event::Start(start) | Event::Empty(start) = &token.event
            && start.local_name().into_inner().as_bytes() == name
        {
            count += 1;
        }
    }
    Ok(count)
}

/// The `Style` the second addition takes: a linear gradient of two stops,
/// its degree and colours the probe's constants
/// (`specs/0042-gradient-fills-and-named-styles.md`, "The probe").
fn gradient_style() -> Style {
    Style {
        fill: Some(Fill {
            pattern: Pattern::None,
            foreground: None,
            background: None,
            gradient: Some(Gradient {
                kind: GradientKind::Linear { degree: 90.0 },
                stops: vec![
                    Stop {
                        position: 0.0,
                        color: Color::Rgb(0xFF33_6699),
                    },
                    Stop {
                        position: 1.0,
                        color: Color::Rgb(0xFFDD_EEFF),
                    },
                ],
            }),
        }),
        ..Style::default()
    }
}

/// The `Style` the part's edit adds: every element this part composes.
fn full_style(name: &str) -> Style {
    let side = Some(Side {
        style: BorderStyle::Thin,
        color: Some(Color::Theme {
            index: 1,
            tint: Some(-0.25),
        }),
    });
    Style {
        number_format: None,
        font: Some(Font {
            name: Some(name.to_string()),
            size: Some(11.5),
            bold: true,
            color: Some(Color::Rgb(0xFF33_6699)),
            ..Font::default()
        }),
        fill: Some(Fill {
            pattern: Pattern::Solid,
            foreground: Some(Color::Rgb(0xFFDD_EEFF)),
            background: Some(Color::Indexed(64)),
            gradient: None,
        }),
        border: Some(Border {
            left: side,
            right: side,
            top: side,
            bottom: side,
            diagonal: side,
            diagonal_up: true,
            diagonal_down: true,
        }),
        alignment: Some(Alignment {
            horizontal: Some(Horizontal::Center),
            vertical: Some(Vertical::Top),
            wrap_text: true,
            shrink_to_fit: true,
            indent: Some(1),
            text_rotation: Some(90),
        }),
        protection: Some(Protection {
            locked: Some(false),
            hidden: Some(true),
        }),
        named: None,
    }
}

/// `Package::new()` written to `third`, and the bytes written.
fn new_workbook(third: &std::ffi::OsStr) -> Result<u64, String> {
    let package = Package::new().map_err(|e| e.to_string())?;
    let out = File::create(third).map_err(|e| e.kind().to_string())?;
    let mut writer = BufWriter::new(out);
    package.write_to(&mut writer).map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.kind().to_string())?;
    drop(writer);
    let bytes = std::fs::metadata(third)
        .map_err(|e| e.kind().to_string())?
        .len();
    Ok(bytes)
}

/// What the probe prints. A struct rather than a tuple because six numbers in
/// a row are easy to print in the wrong order.
struct Counts {
    sheets: u64,
    elements: u64,
    items: u64,
    cells: u64,
    sum: f64,
    text: u64,
}

fn run(input: &std::ffi::OsStr, output: &std::ffi::OsStr, names: &Names) -> Result<Counts, String> {
    let file = File::open(input).map_err(|e| e.kind().to_string())?;
    let mut package = Package::open(BufReader::new(file)).map_err(|e| e.to_string())?;

    let workbook = package.workbook().map_err(|e| e.to_string())?;
    let sheets = workbook.sheets.len() as u64;
    let workbook_part = workbook.part.clone();

    // The recipe, when this package has a chain: the relationship, the
    // override for its target if there is one, the entry if there is one.
    let chain = {
        let rels = package
            .relationships(&workbook_part)
            .map_err(|e| e.to_string())?;
        match rels.first_of(CALC_CHAIN) {
            Some(rel) => Some((
                rel.id.clone(),
                rels.target_part(rel).map_err(|e| e.to_string())?,
            )),
            None => None,
        }
    };
    if let Some((id, part)) = chain {
        let over = package
            .content_types()
            .map_err(|e| e.to_string())?
            .overrides()
            .iter()
            .find(|over| {
                over.part_name
                    .strip_prefix(b"/".as_slice())
                    .unwrap_or(&over.part_name)
                    == part.as_slice()
            })
            .map(|over| over.part_name.clone());
        let entry = package.part(&part).is_some();
        package.remove_relationship(&workbook_part, &id);
        if let Some(over) = over {
            package.remove_override(&over);
        }
        if entry {
            package.remove_part(&part);
        }
    }

    // The two additions, and the replacement of the named part by its own
    // bytes through the token stream.
    package.add_override(names.over, names.content_type);
    package
        .add_relationship(&workbook_part, THEME[0], names.over, false)
        .map_err(|e| e.to_string())?;

    let index = package
        .part(names.replace)
        .ok_or("no part to replace by that name")?;
    let own = through_the_stream(&mut package, index)?;
    let elements = count_elements(&own)?;
    package.replace_part(names.replace, bytes(own));

    // Part 3's own work: the table, then every cell of the named sheet.
    //
    // Before the write rather than after it, which is the one place this
    // probe departs from the order `specs/0010-reading-cells.md`, "Size",
    // lists: `Package::write_to` takes the package by value, so nothing can
    // be read from it afterwards. The edits above are all recorded by then,
    // so the reads happen against a package with a replacement, an addition
    // and a removal pending, which is the harder case and not the easier
    // one.
    let table = package.shared_strings().map_err(|e| e.to_string())?;
    let items = u64::from(table.len());
    let (cells, sum, text) = read_cells(&mut package, &table, names.sheet)?;

    let out = File::create(output).map_err(|e| e.kind().to_string())?;
    let mut writer = BufWriter::new(out);
    package.write_to(&mut writer).map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.kind().to_string())?;

    Ok(Counts {
        sheets,
        elements,
        items,
        cells,
        sum,
        text,
    })
}

/// Every cell of one sheet: how many, the sum of `number()` over them, and
/// the total length in bytes of the text `resolve` answers with.
///
/// The length is over EVERY cell, not the shared ones alone, because that is
/// what `resolve` answers: the table's item for a shared string and the
/// cell's own value for every other kind. A reader of the printed `text`
/// should expect the numbers' own digits in it.
///
/// A `resolve` failure is counted as no text rather than ending the read: a
/// stale index is a fact about the workbook, as it is for the tool
/// (`specs/0010-reading-cells.md`, "Harness runs").
fn read_cells<R: io::Read + io::Seek>(
    package: &mut Package<R>,
    table: &emend::SharedStrings,
    sheet: &[u8],
) -> Result<(u64, f64, u64), String> {
    let cells = package.cells(sheet).map_err(|e| e.to_string())?;
    let mut count = 0u64;
    let mut sum = 0.0f64;
    let mut text = 0u64;
    for cell in cells {
        let cell = cell.map_err(|e| e.to_string())?;
        count += 1;
        if let Some(number) = cell.number() {
            sum += number;
        }
        if let Ok(Some(item)) = table.resolve(&cell) {
            text += item.len() as u64;
        }
    }
    Ok((count, sum, text))
}

/// One part's bytes as the stream reproduces them: the mark when the part has
/// one, then every token's own bytes.
fn through_the_stream<R: io::Read + io::Seek>(
    package: &mut Package<R>,
    index: usize,
) -> Result<Vec<u8>, String> {
    let part = package.read_part(index).map_err(|e| e.to_string())?;
    let mut stream = Stream::new(part, index).map_err(|e| e.to_string())?;
    let mut own = Vec::new();
    if stream.bom() {
        own.extend_from_slice(&BYTE_ORDER_MARK);
    }
    while let Some(token) = stream.next().map_err(|e| e.to_string())? {
        own.extend_from_slice(token.raw);
    }
    Ok(own)
}

/// The element count `probe-zip-xml` makes, streaming, over these bytes.
fn count_elements(xml: &[u8]) -> Result<u64, String> {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut elements = 0u64;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(_) | Event::Empty(_)) => elements += 1,
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return Err("the entry is not well-formed XML".into()),
        }
        buf.clear();
    }
    Ok(elements)
}

/// A replacement that writes these bytes.
fn bytes(data: Vec<u8>) -> Replacement {
    Box::new(move |out: &mut dyn Write| out.write_all(&data))
}
