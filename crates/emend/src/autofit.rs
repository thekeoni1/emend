//! A column's width fitted to what its cells show (`specs/0057-autofit.md`).
//! The Cargo feature `autofit`, off by default, which turns on `dates` and
//! `read`.
//!
//! Excel fits a column by measuring each cell's text in the cell's font. The
//! fit here does the same from a table of advance widths the crate embeds:
//! the regular and bold faces of five openly licensed families, printed by
//! `tools/width-table`. Each font name maps to one of them, ASCII case
//! ignored:
//!
//! | Family | Names measured with it | Names substituted |
//! |---|---|---|
//! | Carlito | Calibri, Carlito | Calibri Light, Aptos, Aptos Narrow |
//! | Liberation Sans | Arial, Helvetica, Liberation Sans | Helvetica Neue, Arial Narrow |
//! | Liberation Serif | Times New Roman, Times, Liberation Serif | Cambria, Georgia |
//! | Liberation Mono | Courier New, Courier, Liberation Mono | Consolas |
//! | DejaVu Sans | DejaVu Sans, Bitstream Vera Sans | Verdana, Tahoma |
//!
//! Any other name, and a font with none, is measured with Liberation Sans
//! and counted as substituted. An italic font is measured with the face of
//! its weight.
//!
//! Carlito and the three Liberation families are under the SIL Open Font
//! License 1.1; DejaVu Sans is under the Bitstream Vera licence, its own
//! changes in the public domain. The table holds advance widths and no font
//! software (`records/logs/m10p4-p1/README.md`).
//!
//! # What is measured
//!
//! A cell's text is what it shows: a string's longest line, `TRUE` or
//! `FALSE`, an error's text, and a number by its number format. General,
//! the fixed, thousands, percent and date and time formats are rendered; any
//! other format is estimated as the wider of the number's General text and
//! the format code's first section counted as that many digits. Month and
//! day names are English. A character outside the table counts one em when
//! it is East Asian wide and the face's mean advance otherwise; a control
//! character below U+0020 counts nothing. Wide is U+1100 to U+115F, U+2E80
//! to U+303E, U+3041 to U+33FF, U+3400 to U+4DBF, U+4E00 to U+9FFF, U+A000
//! to U+A4CF, U+AC00 to U+D7A3, U+F900 to U+FAFF, U+FE10 to U+FE19, U+FE30
//! to U+FE6F, U+FF00 to U+FF60, U+FFE0 to U+FFE6 and U+20000 to U+3FFFD.
//!
//! A text's width in pixels is the sum of its advances at the font's size at
//! 96 dots per inch, rounded up. A column's width is the widest cell's pixels
//! plus 5, divided by the maximum digit width of the workbook's default font
//! and truncated to 1/256, as ECMA-376 Part 1, 18.3.1.13 gives it; an indent
//! adds three digit widths per level, and a width above 255 is written as
//! 255.
//!
//! Not measured, and counted in the [`AutofitReport`]: a cell merged across
//! more than one column, a cell whose format wraps or rotates its text, and
//! a value that does not read as its type. A formula with no cached value,
//! a cell with no value and a cell whose value is empty show nothing and are
//! passed over, neither measured nor counted. Row heights
//! are not fitted.
//!
//! # Measured
//!
//! Over the 39 workbooks of the private test corpus, `autofit_columns` ran
//! on all 112 worksheets and refused none. The corpus holds 12 columns
//! whose stored width carries `bestFit`; fitted and compared with that
//! width, 6 came within 1 digit width, 4 more within 5, and 2 were more
//! than 5 apart, each fitted to a long string in a substituted font. Of the
//! 153 cells measured in them, 101 are in a substituted font. A stored
//! width may be older than the cells beside it. On part 2's sample of 37 workbooks, one sheet each, LibreOffice
//! opened every output of `autofit_columns`, and each output's other
//! entries were byte-identical to its input's
//! (`records/logs/m10p4-p3/README.md`).
//!
//! In desktop Excel's check (`records/excel-check-m10-2026-12-11.md`) a
//! fitted column could be narrower than Excel's own AutoFit, within about
//! one digit width apart from two cases, and a General number may then
//! show shortened, so a very small number can show as `0`. The two cases:
//! a negative date's column is fitted narrow, and Excel shows number signs
//! for it at either width; an indented column was 1.14 digit widths
//! narrower than Excel's fit in Calibri.
//!
//! The feature costs 104040 section bytes over the core probe, `read` and
//! `dates` coming with it, and 54000 over a build that has `read`
//! (`records/logs/m10p5-p4/gate.log`).
//!
//! # Pending edits
//!
//! The fit reads the worksheet as the input holds it. A cell or style edit
//! recorded and not yet written is not seen: to fit a column to values just
//! set, write the package, open the result and fit it; or fit as the values
//! are set, with [`text_width`].
//!
//! # Errors
//!
//! The calls refuse a column outside `1..=16384` with the core's
//! [`Error::Package`] "a row or column index or count is out of range", a
//! part the input does not hold with "no such part", and otherwise what
//! [`Package::sheet_settings`], [`Package::workbook`],
//! [`Package::styles`], [`Package::shared_strings`] and
//! [`Package::cells`] refuse. The merged areas are read first: a worksheet
//! whose bytes are not well-formed XML is [`Error::Xml`] from
//! [`Package::sheet_settings`], and a well-formed worksheet whose cells the
//! cell reader refuses is the error [`crate::cells::Cells`] gives.

use crate::numfmt::format;
mod table;

use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Seek};

use crate::Error;
use crate::cells::{Area, Cell, CellKind};
use crate::dates::Epoch;
use crate::package::{INDEX_OUT_OF_RANGE, Package};
use crate::styles::{Font, NumberFormat, Styles};
use format::Shown;

/// One face's advance widths, in font units.
pub(crate) struct Face {
    /// The face's units per em.
    pub(crate) units_per_em: u16,
    /// The mean advance over the table's characters, rounded to the nearest
    /// unit, a half up.
    pub(crate) mean_advance: u16,
    /// The advance of each character U+0020 to U+007E, then U+00A0 to
    /// U+00FF.
    pub(crate) advances: [u16; 191],
}

/// Carlito's regular face.
pub(crate) const CARLITO_REGULAR: &Face = &table::CARLITO_REGULAR;
/// Carlito's bold face.
pub(crate) const CARLITO_BOLD: &Face = &table::CARLITO_BOLD;
/// Liberation Sans's regular face.
pub(crate) const LIBERATION_SANS_REGULAR: &Face = &table::LIBERATION_SANS_REGULAR;
/// Liberation Sans's bold face.
pub(crate) const LIBERATION_SANS_BOLD: &Face = &table::LIBERATION_SANS_BOLD;
/// Liberation Serif's regular face.
pub(crate) const LIBERATION_SERIF_REGULAR: &Face = &table::LIBERATION_SERIF_REGULAR;
/// Liberation Serif's bold face.
pub(crate) const LIBERATION_SERIF_BOLD: &Face = &table::LIBERATION_SERIF_BOLD;
/// Liberation Mono's regular face.
pub(crate) const LIBERATION_MONO_REGULAR: &Face = &table::LIBERATION_MONO_REGULAR;
/// Liberation Mono's bold face.
pub(crate) const LIBERATION_MONO_BOLD: &Face = &table::LIBERATION_MONO_BOLD;
/// DejaVu Sans's regular face (its subfamily is named Book).
pub(crate) const DEJAVU_SANS_REGULAR: &Face = &table::DEJAVU_SANS_REGULAR;
/// DejaVu Sans's bold face.
pub(crate) const DEJAVU_SANS_BOLD: &Face = &table::DEJAVU_SANS_BOLD;

/// The five families of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Carlito,
    LiberationSans,
    LiberationSerif,
    LiberationMono,
    DejaVuSans,
}

/// The family a font name is measured with, and whether that is a
/// substitution (ruling C). ASCII case is ignored; no name, or a name the
/// map does not hold, is Liberation Sans, substituted.
fn family(name: Option<&str>) -> (Family, bool) {
    const MAP: [(&str, Family, bool); 23] = [
        ("Calibri", Family::Carlito, false),
        ("Carlito", Family::Carlito, false),
        ("Calibri Light", Family::Carlito, true),
        ("Aptos", Family::Carlito, true),
        ("Aptos Narrow", Family::Carlito, true),
        ("Arial", Family::LiberationSans, false),
        ("Helvetica", Family::LiberationSans, false),
        ("Liberation Sans", Family::LiberationSans, false),
        ("Helvetica Neue", Family::LiberationSans, true),
        ("Arial Narrow", Family::LiberationSans, true),
        ("Times New Roman", Family::LiberationSerif, false),
        ("Times", Family::LiberationSerif, false),
        ("Liberation Serif", Family::LiberationSerif, false),
        ("Cambria", Family::LiberationSerif, true),
        ("Georgia", Family::LiberationSerif, true),
        ("Courier New", Family::LiberationMono, false),
        ("Courier", Family::LiberationMono, false),
        ("Liberation Mono", Family::LiberationMono, false),
        ("Consolas", Family::LiberationMono, true),
        ("DejaVu Sans", Family::DejaVuSans, false),
        ("Bitstream Vera Sans", Family::DejaVuSans, false),
        ("Verdana", Family::DejaVuSans, true),
        ("Tahoma", Family::DejaVuSans, true),
    ];
    name.and_then(|name| {
        MAP.iter()
            .find(|(known, ..)| known.eq_ignore_ascii_case(name))
            .map(|&(_, family, substituted)| (family, substituted))
    })
    .unwrap_or((Family::LiberationSans, true))
}

/// The face of a family at a weight.
fn face(family: Family, bold: bool) -> &'static Face {
    match (family, bold) {
        (Family::Carlito, false) => CARLITO_REGULAR,
        (Family::Carlito, true) => CARLITO_BOLD,
        (Family::LiberationSans, false) => LIBERATION_SANS_REGULAR,
        (Family::LiberationSans, true) => LIBERATION_SANS_BOLD,
        (Family::LiberationSerif, false) => LIBERATION_SERIF_REGULAR,
        (Family::LiberationSerif, true) => LIBERATION_SERIF_BOLD,
        (Family::LiberationMono, false) => LIBERATION_MONO_REGULAR,
        (Family::LiberationMono, true) => LIBERATION_MONO_BOLD,
        (Family::DejaVuSans, false) => DEJAVU_SANS_REGULAR,
        (Family::DejaVuSans, true) => DEJAVU_SANS_BOLD,
    }
}

/// Whether `c` is East Asian wide or fullwidth and counts one em: Hangul
/// Jamo U+1100 to U+115F; the CJK radicals, symbols and punctuation U+2E80
/// to U+303E; kana, Bopomofo, Hangul compatibility Jamo and the enclosed
/// and compatibility forms U+3041 to U+33FF; CJK ideographs U+3400 to
/// U+4DBF and U+4E00 to U+9FFF; Yi U+A000 to U+A4CF; Hangul syllables
/// U+AC00 to U+D7A3; CJK compatibility ideographs U+F900 to U+FAFF; the
/// vertical and compatibility forms U+FE10 to U+FE19 and U+FE30 to U+FE6F;
/// the fullwidth forms U+FF00 to U+FF60 and U+FFE0 to U+FFE6; and the
/// ideographs of planes 2 and 3, U+20000 to U+3FFFD.
pub(crate) fn is_wide(c: char) -> bool {
    matches!(
        u32::from(c),
        0x1100..=0x115F
            | 0x2E80..=0x303E
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE19
            | 0xFE30..=0xFE6F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x2_0000..=0x3_FFFD
    )
}

impl Face {
    /// The advance of `c` in font units: the table's for U+0020 to U+007E
    /// and U+00A0 to U+00FF, one em for a wide character, nothing for a
    /// control character below U+0020, and the face's mean otherwise.
    fn advance(&self, c: char) -> u32 {
        let code = u32::from(c);
        let at = match code {
            0x20..=0x7E => Some(code - 0x20),
            0xA0..=0xFF => Some(95 + code - 0xA0),
            _ => None,
        };
        match at {
            Some(at) => u32::from(self.advances[at as usize]),
            None if code < 0x20 => 0,
            None if is_wide(c) => u32::from(self.units_per_em),
            None => u32::from(self.mean_advance),
        }
    }

    /// `units` font units in pixels at `size` points and 96 dots per inch.
    fn pixels(&self, units: u64, size: f64) -> f64 {
        units as f64 * size * 96.0 / 72.0 / f64::from(self.units_per_em)
    }
}

/// A font as the fit measures it: its face, its size in points, and whether
/// its name was substituted.
#[derive(Clone, Copy)]
struct Measure {
    face: &'static Face,
    size: f64,
    substituted: bool,
}

impl Measure {
    /// `font` measured, its size the default font's when it has none, and 11
    /// when that has none either (point 3).
    fn of(font: &Font, default_font: &Font) -> Measure {
        let (family, substituted) = family(font.name.as_deref());
        Measure {
            face: face(family, font.bold),
            size: font.size.or(default_font.size).unwrap_or(11.0),
            substituted,
        }
    }

    /// A pixel count rounded up, a float error of a billionth of a pixel
    /// below a whole number not counting as a pixel.
    fn ceil(pixels: f64) -> u64 {
        (pixels - 1e-9).ceil().max(0.0) as u64
    }

    /// The pixel width of the longest line of `text`, lines broken at a line
    /// feed, a carriage return, or the two together.
    fn text_pixels(&self, text: &str) -> u64 {
        text.split(['\n', '\r'])
            .map(|line| {
                let units: u64 = line.chars().map(|c| u64::from(self.face.advance(c))).sum();
                Measure::ceil(self.face.pixels(units, self.size))
            })
            .max()
            .unwrap_or(0)
    }

    /// The pixel width of `count` digits.
    fn digits_pixels(&self, count: usize) -> u64 {
        let units = u64::from(self.face.advance('0')) * count as u64;
        Measure::ceil(self.face.pixels(units, self.size))
    }

    /// The maximum digit width, this being the default font: the digit's
    /// advance in pixels rounded to the nearest pixel, a half up, and at
    /// least 1 (point 2).
    fn max_digit_width(&self) -> u64 {
        let pixels = self
            .face
            .pixels(u64::from(self.face.advance('0')), self.size);
        ((pixels + 0.5).floor() as u64).max(1)
    }
}

/// A column's width for a widest cell of `pixels`: `(pixels + 5)` over the
/// maximum digit width, truncated to 1/256, and 255 at most.
fn column_width(pixels: u64, max_digit_width: u64) -> f64 {
    let in_256ths = (pixels + 5).saturating_mul(256) / max_digit_width;
    (in_256ths as f64 / 256.0).min(255.0)
}

/// The column width `text` needs in `font`, in a workbook whose default
/// font is `default_font`: its longest line measured as the fit measures a
/// cell's text, plus 5 pixels, over the default font's maximum digit width,
/// truncated to 1/256 and 255 at most. A caller fitting a column to text it
/// is about to write takes the widest of its texts' widths.
///
/// A font with no size takes `default_font`'s, and 11 points when that has
/// none; the font names map to the table's families as the module header
/// says.
#[must_use]
pub fn text_width(text: &str, font: &Font, default_font: &Font) -> f64 {
    let measure = Measure::of(font, default_font);
    let digit = Measure::of(default_font, default_font).max_digit_width();
    column_width(measure.text_pixels(text), digit)
}

/// What [`Package::autofit_columns`] did: the columns given a width, the
/// cells measured, and the cells counted apart. Each cell is counted once,
/// in the first of these that holds for it, in this order: merged, wrapped,
/// rotated, unread, measured; a measured cell may also be counted as
/// estimated and as substituted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AutofitReport {
    /// The columns given a width: those holding a measured cell.
    pub columns_set: u64,
    /// The cells measured.
    pub cells_measured: u64,
    /// The cells not measured for lying in a merged area that spans more
    /// than one column.
    pub merged: u64,
    /// The cells not measured for a format that wraps their text.
    pub wrapped: u64,
    /// The cells not measured for a format that rotates their text.
    pub rotated: u64,
    /// The measured cells whose number format is not rendered, estimated.
    pub estimated: u64,
    /// The measured cells whose font name maps to a family by substitution,
    /// or names none.
    pub substituted: u64,
    /// The cells whose value does not read as its type: a number that does
    /// not parse, a shared string index outside the table, a boolean other
    /// than `0` or `1`.
    pub unread: u64,
}

/// What the fit takes from a cell format.
#[derive(Clone)]
struct Format {
    measure: Measure,
    number_format: NumberFormat,
    wrap: bool,
    rotate: bool,
    indent: u32,
}

/// The fit of one pass over a part.
struct Fit {
    /// The widest cell of each column, in pixels, indent included.
    widest: BTreeMap<u32, u64>,
    report: AutofitReport,
    /// The maximum digit width of the default font.
    digit: u64,
}

impl<R: Read + Seek> Package<R> {
    /// The width that fits the column `column` (1-based) of the worksheet
    /// part `part` to what its cells show, or `None` when it holds no
    /// measured cell. The Cargo feature `autofit`.
    ///
    /// `specs/0057-autofit.md`; the module [`crate::autofit`] says what is
    /// measured. Records no edit. The input's cells are read: an edit
    /// recorded and not yet written is not seen.
    ///
    /// # Errors
    ///
    /// [`Error::Package`] "a row or column index or count is out of range"
    /// for a column outside `1..=16384`; otherwise as
    /// [`Package::autofit_columns`].
    pub fn fitted_column_width(&mut self, part: &[u8], column: u32) -> Result<Option<f64>, Error> {
        if !(1..=16384).contains(&column) {
            return Err(INDEX_OUT_OF_RANGE);
        }
        let fit = self.fit(part, Some(column))?;
        Ok(fit
            .widest
            .get(&column)
            .map(|&pixels| column_width(pixels, fit.digit)))
    }

    /// Fits the column `column` of the worksheet part `part` as
    /// [`Package::fitted_column_width`] does, records the width as
    /// [`Package::set_column_width`] records one, and returns it; records
    /// nothing and returns `None` when the column holds no measured cell.
    /// The Cargo feature `autofit`.
    ///
    /// An edit like [`Package::set_column_width`], under the one-edit rule
    /// of the reference repair as it is.
    ///
    /// # Errors
    ///
    /// As [`Package::fitted_column_width`].
    pub fn autofit_column(&mut self, part: &[u8], column: u32) -> Result<Option<f64>, Error> {
        let width = self.fitted_column_width(part, column)?;
        if let Some(width) = width {
            self.set_column_width(part, column, Some(width))?;
        }
        Ok(width)
    }

    /// Fits every column of the worksheet part `part` that holds a measured
    /// cell, in one pass over the part, records each width as
    /// [`Package::set_column_width`] records one, and reports what it did.
    /// The Cargo feature `autofit`.
    ///
    /// A column holding no measured cell keeps the width it has.
    ///
    /// # Errors
    ///
    /// [`Error::Package`] "no such part" for a part the input does not hold,
    /// and whatever [`Package::sheet_settings`] (read for the merged
    /// areas), [`Package::workbook`], [`Package::styles`],
    /// [`Package::shared_strings`] and [`Package::cells`] refuse. A worksheet
    /// whose bytes are not well-formed XML is [`Error::Xml`], from
    /// [`Package::sheet_settings`], which reads the whole part first; a
    /// well-formed worksheet whose cells the cell reader refuses is the error
    /// [`crate::cells::Cells`] gives.
    pub fn autofit_columns(&mut self, part: &[u8]) -> Result<AutofitReport, Error> {
        let fit = self.fit(part, None)?;
        let mut report = fit.report;
        for (&column, &pixels) in &fit.widest {
            self.set_column_width(part, column, Some(column_width(pixels, fit.digit)))?;
            report.columns_set += 1;
        }
        Ok(report)
    }

    /// One pass over the part, for the column `only` or every column.
    fn fit(&mut self, part: &[u8], only: Option<u32>) -> Result<Fit, Error> {
        // Read first, so a part the input lacks is "no such part".
        let merges: Vec<Area> = self
            .sheet_settings(part)?
            .merges
            .into_iter()
            .map(Area::normalised)
            .filter(|area| area.first.col != area.last.col)
            .filter(|area| only.is_none_or(|c| (area.first.col..=area.last.col).contains(&c)))
            .collect();
        let workbook = self.workbook()?;
        let epoch = Epoch::of(workbook);
        let has_styles = workbook.styles.is_some();
        let styles: Option<Styles> = match has_styles {
            true => Some(self.styles()?.clone()),
            false => None,
        };
        // A workbook with no styles part is measured as Calibri 11, the font
        // Excel gives such a file (ruling F 3).
        let default_font = match &styles {
            Some(styles) => styles.default_font()?,
            None => Font {
                name: Some("Calibri".to_owned()),
                size: Some(11.0),
                ..Font::default()
            },
        };
        let strings = self.shared_strings()?;
        let digit = Measure::of(&default_font, &default_font).max_digit_width();
        let mut formats: HashMap<u32, Format> = HashMap::new();
        let mut fit = Fit {
            widest: BTreeMap::new(),
            report: AutofitReport::default(),
            digit,
        };
        for cell in self.cells(part)? {
            let cell = cell?;
            let column = cell.reference.col;
            if only.is_some_and(|c| c != column) {
                continue;
            }
            let Some(shown) = shows(&cell) else {
                continue;
            };
            let at = cell.reference;
            if merges.iter().any(|area| {
                (area.first.row..=area.last.row).contains(&at.row)
                    && (area.first.col..=area.last.col).contains(&at.col)
            }) {
                fit.report.merged += 1;
                continue;
            }
            let index = cell.style.unwrap_or(0);
            let format = match formats.get(&index) {
                Some(format) => format.clone(),
                None => {
                    let format = resolve(styles.as_ref(), index, cell.style, &default_font)?;
                    formats.insert(index, format.clone());
                    format
                }
            };
            if format.wrap {
                fit.report.wrapped += 1;
                continue;
            }
            if format.rotate {
                fit.report.rotated += 1;
                continue;
            }
            let pixels = match shown {
                Value::Text(text) => format.measure.text_pixels(text),
                Value::SharedString(text) => match text
                    .parse::<u32>()
                    .ok()
                    .and_then(|index| strings.get(index))
                {
                    Some(text) => format.measure.text_pixels(text),
                    None => {
                        fit.report.unread += 1;
                        continue;
                    }
                },
                Value::Boolean(text) => match text {
                    "1" => format.measure.text_pixels("TRUE"),
                    "0" => format.measure.text_pixels("FALSE"),
                    _ => {
                        fit.report.unread += 1;
                        continue;
                    }
                },
                Value::Number(text) => {
                    let Ok(number) = text.parse::<f64>() else {
                        fit.report.unread += 1;
                        continue;
                    };
                    match format::shown(number, &format.number_format, epoch) {
                        Shown::Text(text) => format.measure.text_pixels(&text),
                        Shown::Estimated { general, digits } => {
                            fit.report.estimated += 1;
                            format
                                .measure
                                .text_pixels(&general)
                                .max(format.measure.digits_pixels(digits))
                        }
                    }
                }
            };
            fit.report.cells_measured += 1;
            if format.measure.substituted {
                fit.report.substituted += 1;
            }
            let pixels = pixels + 3 * u64::from(format.indent) * digit;
            let widest = fit.widest.entry(column).or_insert(0);
            *widest = (*widest).max(pixels);
        }
        Ok(fit)
    }
}

/// What a cell holds to show, before it is read as its type.
enum Value<'c> {
    /// A text shown as it is: an inline string, a formula's string, an
    /// error, a `t="d"` cell's ISO 8601 text.
    Text(&'c str),
    /// A shared string's index.
    SharedString(&'c str),
    /// A boolean's `0` or `1`.
    Boolean(&'c str),
    /// A number's text.
    Number(&'c str),
}

/// What `cell` holds to show; `None` for a cell with no value, a formula
/// with no cached value among them.
fn shows(cell: &Cell) -> Option<Value<'_>> {
    // An empty value, `<v></v>` or `<v/>`, shows nothing (ruling H 2).
    let value = cell.value.as_deref().filter(|value| !value.is_empty())?;
    Some(match cell.kind {
        CellKind::Number => Value::Number(value),
        CellKind::SharedString => Value::SharedString(value),
        CellKind::Boolean => Value::Boolean(value),
        CellKind::InlineString | CellKind::FormulaString | CellKind::Error | CellKind::Date => {
            Value::Text(value)
        }
    })
}

/// The format a cell with style `index` is measured in: cell format
/// `index`'s font, number format and alignment; for a cell with no style in
/// a part with no cell format, and in a workbook with no styles part, the
/// default font (Calibri 11 for the latter, ruling F 3), General and no
/// alignment.
fn resolve(
    styles: Option<&Styles>,
    index: u32,
    style: Option<u32>,
    default_font: &Font,
) -> Result<Format, Error> {
    let plain = Format {
        measure: Measure::of(default_font, default_font),
        number_format: NumberFormat::BuiltIn(0),
        wrap: false,
        rotate: false,
        indent: 0,
    };
    let Some(styles) = styles else {
        return Ok(plain);
    };
    if style.is_none() && styles.cell_xfs.is_empty() {
        return Ok(plain);
    }
    let cell_style = styles.cell_style(index)?;
    let alignment = cell_style.alignment.unwrap_or_default();
    Ok(Format {
        measure: Measure::of(&cell_style.font, default_font),
        number_format: cell_style.number_format,
        wrap: alignment.wrap_text,
        rotate: alignment.text_rotation.is_some_and(|r| r != 0),
        indent: alignment.indent.unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FACES: [&Face; 10] = [
        CARLITO_REGULAR,
        CARLITO_BOLD,
        LIBERATION_SANS_REGULAR,
        LIBERATION_SANS_BOLD,
        LIBERATION_SERIF_REGULAR,
        LIBERATION_SERIF_BOLD,
        LIBERATION_MONO_REGULAR,
        LIBERATION_MONO_BOLD,
        DEJAVU_SANS_REGULAR,
        DEJAVU_SANS_BOLD,
    ];

    #[test]
    fn every_face_has_units_and_no_zero_advance() {
        for face in FACES {
            assert!(face.units_per_em > 0);
            assert!(face.advances.iter().all(|&a| a > 0));
            let sum: u32 = face.advances.iter().map(|&a| u32::from(a)).sum();
            let mean = (2 * sum + 191) / (2 * 191);
            assert_eq!(u32::from(face.mean_advance), mean);
        }
    }

    #[test]
    fn the_monospace_faces_give_every_character_one_advance() {
        for face in [LIBERATION_MONO_REGULAR, LIBERATION_MONO_BOLD] {
            assert!(face.advances.iter().all(|&a| a == face.advances[0]));
            assert_eq!(face.mean_advance, face.advances[0]);
        }
    }

    #[test]
    fn the_digits_of_every_face_share_one_advance() {
        for face in FACES {
            let digits = &face.advances[(0x30 - 0x20)..=(0x39 - 0x20)];
            assert!(digits.iter().all(|&a| a == digits[0]));
        }
    }

    // ------------------------------------------------ the measure, by unit

    fn font(name: Option<&str>, size: Option<f64>, bold: bool) -> Font {
        Font {
            name: name.map(str::to_owned),
            size,
            bold,
            ..Font::default()
        }
    }

    fn calibri() -> Font {
        font(Some("Calibri"), Some(11.0), false)
    }

    #[test]
    fn the_names_map_to_families_ignoring_ascii_case() {
        for (name, expected) in [
            (Some("Calibri"), (Family::Carlito, false)),
            (Some("CALIBRI"), (Family::Carlito, false)),
            (Some("carlito"), (Family::Carlito, false)),
            (Some("Calibri Light"), (Family::Carlito, true)),
            (Some("Aptos"), (Family::Carlito, true)),
            (Some("Aptos Narrow"), (Family::Carlito, true)),
            (Some("arial"), (Family::LiberationSans, false)),
            (Some("Helvetica"), (Family::LiberationSans, false)),
            (Some("Liberation Sans"), (Family::LiberationSans, false)),
            (Some("Helvetica Neue"), (Family::LiberationSans, true)),
            (Some("Arial Narrow"), (Family::LiberationSans, true)),
            (Some("Times New Roman"), (Family::LiberationSerif, false)),
            (Some("Times"), (Family::LiberationSerif, false)),
            (Some("Liberation Serif"), (Family::LiberationSerif, false)),
            (Some("Cambria"), (Family::LiberationSerif, true)),
            (Some("Georgia"), (Family::LiberationSerif, true)),
            (Some("Courier New"), (Family::LiberationMono, false)),
            (Some("Courier"), (Family::LiberationMono, false)),
            (Some("Liberation Mono"), (Family::LiberationMono, false)),
            (Some("Consolas"), (Family::LiberationMono, true)),
            (Some("DejaVu Sans"), (Family::DejaVuSans, false)),
            (Some("Bitstream Vera Sans"), (Family::DejaVuSans, false)),
            (Some("Verdana"), (Family::DejaVuSans, true)),
            (Some("Tahoma"), (Family::DejaVuSans, true)),
            (Some("Wingdings"), (Family::LiberationSans, true)),
            (Some("Calibri "), (Family::LiberationSans, true)),
            (None, (Family::LiberationSans, true)),
        ] {
            assert_eq!(family(name), expected, "{name:?}");
        }
    }

    #[test]
    fn bold_takes_the_bold_face_and_italic_its_weights() {
        let measure = |bold, italic| {
            let mut font = calibri();
            font.bold = bold;
            font.italic = italic;
            Measure::of(&font, &calibri()).face.advances
        };
        assert_ne!(CARLITO_REGULAR.advances, CARLITO_BOLD.advances);
        assert_eq!(measure(false, false), CARLITO_REGULAR.advances);
        assert_eq!(measure(false, true), CARLITO_REGULAR.advances);
        assert_eq!(measure(true, false), CARLITO_BOLD.advances);
        assert_eq!(measure(true, true), CARLITO_BOLD.advances);
    }

    #[test]
    fn a_character_outside_the_table_counts_an_em_when_wide_and_the_mean_else() {
        let face = CARLITO_REGULAR;
        assert_eq!(face.advance('0'), 1038);
        assert_eq!(
            face.advance('\u{e9}'),
            u32::from(face.advances[95 + 0xE9 - 0xA0])
        );
        assert_eq!(face.advance('\t'), 0);
        assert_eq!(face.advance('\u{1f}'), 0);
        assert_eq!(face.advance('\u{4e2d}'), 2048);
        assert_eq!(face.advance('\u{ff21}'), 2048);
        assert_eq!(face.advance('\u{ac00}'), 2048);
        assert_eq!(face.advance('\u{100}'), u32::from(face.mean_advance));
        assert_eq!(face.advance('\u{7f}'), u32::from(face.mean_advance));
        assert!(!is_wide('\u{ff61}'));
        assert!(is_wide('\u{2_0000}'));
    }

    #[test]
    fn the_maximum_digit_width_is_7_for_calibri_11_and_arial_10() {
        assert_eq!(Measure::of(&calibri(), &calibri()).max_digit_width(), 7);
        let arial = font(Some("Arial"), Some(10.0), false);
        assert_eq!(Measure::of(&arial, &arial).max_digit_width(), 7);
        // 1038 x 11 x 96 / 72 / 2048 = 7.43; at 15 points 10.14, at 16 10.81.
        // A font with no size takes the default font's.
        let at = |size| {
            Measure::of(
                &font(Some("Calibri"), None, false),
                &font(Some("Calibri"), Some(size), false),
            )
        };
        assert_eq!(at(15.0).max_digit_width(), 10);
        let big = font(Some("Calibri"), Some(16.0), false);
        assert_eq!(Measure::of(&big, &big).max_digit_width(), 11);
    }

    #[test]
    fn a_size_falls_back_to_the_default_fonts_then_to_11() {
        let none = font(Some("Calibri"), None, false);
        let default = font(Some("Calibri"), Some(20.0), false);
        assert!((Measure::of(&none, &default).size - 20.0).abs() < f64::EPSILON);
        assert!((Measure::of(&none, &none).size - 11.0).abs() < f64::EPSILON);
    }

    #[test]
    fn a_text_is_its_longest_line_its_advances_summed_and_rounded_up() {
        let measure = Measure::of(&calibri(), &calibri());
        // Ten digits: 10380 units, 74.34 pixels, 75.
        assert_eq!(measure.text_pixels("0000000000"), 75);
        assert_eq!(measure.text_pixels("00\n0000000000\r\n000"), 75);
        assert_eq!(measure.text_pixels("00\r0000000000"), 75);
        assert_eq!(measure.text_pixels("00000\t00000"), 75);
        assert_eq!(measure.text_pixels(""), 0);
        assert_eq!(measure.digits_pixels(10), 75);
        // One digit is 7.43 pixels: 8, rounded up.
        assert_eq!(measure.text_pixels("0"), 8);
    }

    #[test]
    fn the_width_is_pixels_and_padding_over_the_digit_truncated_to_a_256th() {
        assert!((column_width(75, 7) - 2925.0 / 256.0).abs() < f64::EPSILON);
        assert!((column_width(0, 7) - 182.0 / 256.0).abs() < f64::EPSILON);
        assert!((column_width(2000, 7) - 255.0).abs() < f64::EPSILON);
        let w = text_width("0000000000", &calibri(), &calibri());
        assert!((w - 11.425_781_25).abs() < f64::EPSILON);
    }

    // ------------------------------------------- the calls, on fixtures

    use crate::cells::{CellRef, Value as CellValue};
    use crate::styles::{Alignment, Style};
    use crate::testing::TEMPORARY_LOCK;
    use std::io::Cursor;

    const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";

    fn at(row: u32, col: u32) -> CellRef {
        CellRef { row, col }
    }

    /// A generated workbook: `build` records its cells and styles, and the
    /// result is written and opened, so the fit reads it as an input.
    /// Its caller holds [`TEMPORARY_LOCK`]: the write makes temporaries of
    /// the layers' own form.
    fn fixture(build: impl FnOnce(&mut Package<Cursor<Vec<u8>>>)) -> Package<Cursor<Vec<u8>>> {
        let mut package = Package::new().expect("Package::new");
        build(&mut package);
        let mut written = Vec::new();
        package.write_to(&mut written).expect("write");
        Package::open(Cursor::new(written)).expect("open")
    }

    fn styled(package: &mut Package<Cursor<Vec<u8>>>, style: &Style) -> u32 {
        package.add_style(None, style).expect("add_style")
    }

    #[test]
    fn a_string_column_is_fitted_to_its_longest_string() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            p.set_cell(SHEET, at(1, 1), CellValue::Text("00".into()));
            p.set_cell(SHEET, at(2, 1), CellValue::Text("0000000000".into()));
            p.set_cell(SHEET, at(3, 1), CellValue::Text("0000".into()));
        });
        let width = package.fitted_column_width(SHEET, 1).expect("fit");
        assert_eq!(width, Some(11.425_781_25));
        let report = package.autofit_columns(SHEET).expect("autofit");
        assert_eq!(
            report,
            AutofitReport {
                columns_set: 1,
                cells_measured: 3,
                ..AutofitReport::default()
            }
        );
    }

    #[test]
    fn a_number_column_in_each_rendered_format() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let cases: [(NumberFormat, f64, &str); 14] = [
            (NumberFormat::BuiltIn(0), 1.0 / 3.0, "0.333333333"),
            (NumberFormat::BuiltIn(1), 2.5, "3"),
            (NumberFormat::BuiltIn(2), 1.005, "1.01"),
            (NumberFormat::BuiltIn(3), 1_234_567.0, "1,234,567"),
            (NumberFormat::BuiltIn(4), -1234.5, "-1,234.50"),
            (NumberFormat::BuiltIn(9), 0.125, "13%"),
            (NumberFormat::BuiltIn(10), 0.5, "50.00%"),
            (NumberFormat::BuiltIn(14), 45000.0, "3/15/2023"),
            (NumberFormat::BuiltIn(15), 45000.0, "15-Mar-23"),
            (NumberFormat::BuiltIn(18), 0.75, "6:00 PM"),
            (NumberFormat::BuiltIn(22), 45000.5, "3/15/2023 12:00"),
            (NumberFormat::BuiltIn(38), -1234.0, "(1,234)"),
            (NumberFormat::BuiltIn(46), 1.5, "36:00:00"),
            (
                NumberFormat::Code("dddd, mmmm d".into()),
                45000.0,
                "Wednesday, March 15",
            ),
        ];
        let mut package = fixture(|p| {
            for (i, (format, value, _)) in cases.iter().enumerate() {
                let style = styled(
                    p,
                    &Style {
                        number_format: Some(format.clone()),
                        ..Style::default()
                    },
                );
                let column = u32::try_from(i).expect("small") + 1;
                p.set_cell(SHEET, at(1, column), CellValue::Number(*value));
                p.set_cell_style(SHEET, at(1, column), Some(style));
            }
        });
        for (i, (_, _, shown)) in cases.iter().enumerate() {
            let column = u32::try_from(i).expect("small") + 1;
            let width = package.fitted_column_width(SHEET, column).expect("fit");
            assert_eq!(
                width,
                Some(text_width(shown, &calibri(), &calibri())),
                "{shown}"
            );
        }
        let report = package.autofit_columns(SHEET).expect("autofit");
        assert_eq!(report.columns_set, 14);
        assert_eq!(report.cells_measured, 14);
        assert_eq!(report.estimated, 0);
    }

    #[test]
    fn an_estimated_format_is_counted_and_takes_the_wider_text() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            let style = styled(
                p,
                &Style {
                    number_format: Some(NumberFormat::BuiltIn(11)),
                    ..Style::default()
                },
            );
            p.set_cell(SHEET, at(1, 1), CellValue::Number(5.0));
            p.set_cell_style(SHEET, at(1, 1), Some(style));
        });
        // "0.00E+00" counted as 8 digits is wider than "5".
        let width = package.fitted_column_width(SHEET, 1).expect("fit");
        assert_eq!(width, Some(text_width("00000000", &calibri(), &calibri())));
        let report = package.autofit_columns(SHEET).expect("autofit");
        assert_eq!((report.cells_measured, report.estimated), (1, 1));
    }

    #[test]
    fn a_bold_header_is_measured_in_the_bold_face() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let bold = font(Some("Calibri"), Some(11.0), true);
        let mut package = fixture(|p| {
            let style = styled(
                p,
                &Style {
                    font: Some(bold.clone()),
                    ..Style::default()
                },
            );
            p.set_cell(SHEET, at(1, 1), CellValue::Text("WWWWWWWWWW".into()));
            p.set_cell_style(SHEET, at(1, 1), Some(style));
            p.set_cell(SHEET, at(2, 1), CellValue::Text("WWWWWWWWW".into()));
        });
        let width = package.fitted_column_width(SHEET, 1).expect("fit");
        let expected = text_width("WWWWWWWWWW", &bold, &calibri());
        assert_eq!(width, Some(expected));
        assert!(expected > text_width("WWWWWWWWWW", &calibri(), &calibri()));
    }

    #[test]
    fn a_merged_cell_and_a_wrapped_cell_are_counted_and_not_measured() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            let wrap = styled(
                p,
                &Style {
                    alignment: Some(Alignment {
                        wrap_text: true,
                        ..Alignment::default()
                    }),
                    ..Style::default()
                },
            );
            let rotate = styled(
                p,
                &Style {
                    alignment: Some(Alignment {
                        text_rotation: Some(90),
                        ..Alignment::default()
                    }),
                    ..Style::default()
                },
            );
            p.set_cell(SHEET, at(1, 1), CellValue::Text("0".repeat(40)));
            p.merge_cells(
                SHEET,
                Area {
                    first: at(1, 1),
                    last: at(1, 3),
                },
            )
            .expect("merge");
            // A merge down one column is measured.
            p.set_cell(SHEET, at(3, 1), CellValue::Text("00".into()));
            p.merge_cells(
                SHEET,
                Area {
                    first: at(3, 1),
                    last: at(4, 1),
                },
            )
            .expect("merge");
            p.set_cell(SHEET, at(5, 1), CellValue::Text("0".repeat(30)));
            p.set_cell_style(SHEET, at(5, 1), Some(wrap));
            p.set_cell(SHEET, at(6, 1), CellValue::Text("0".repeat(30)));
            p.set_cell_style(SHEET, at(6, 1), Some(rotate));
        });
        let width = package.fitted_column_width(SHEET, 1).expect("fit");
        assert_eq!(width, Some(text_width("00", &calibri(), &calibri())));
        let report = package.autofit_columns(SHEET).expect("autofit");
        assert_eq!(
            report,
            AutofitReport {
                columns_set: 1,
                cells_measured: 1,
                merged: 1,
                wrapped: 1,
                rotated: 1,
                ..AutofitReport::default()
            }
        );
    }

    #[test]
    fn an_indent_adds_three_digit_widths_a_level() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            let indent = styled(
                p,
                &Style {
                    alignment: Some(Alignment {
                        indent: Some(2),
                        ..Alignment::default()
                    }),
                    ..Style::default()
                },
            );
            p.set_cell(SHEET, at(1, 1), CellValue::Text("0000000000".into()));
            p.set_cell_style(SHEET, at(1, 1), Some(indent));
        });
        // 75 pixels and 2 x 3 x 7: 117, then (117 + 5) / 7.
        let width = package.fitted_column_width(SHEET, 1).expect("fit");
        assert_eq!(width, Some(f64::from(122 * 256 / 7) / 256.0));
    }

    #[test]
    fn booleans_and_a_formula_without_a_value() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            p.set_cell(SHEET, at(1, 1), CellValue::Boolean(false));
            p.set_cell(SHEET, at(2, 1), CellValue::Boolean(true));
            p.set_cell(SHEET, at(1, 2), CellValue::Formula("1+1".into()));
        });
        let width = package.fitted_column_width(SHEET, 1).expect("fit");
        assert_eq!(width, Some(text_width("FALSE", &calibri(), &calibri())));
        assert_eq!(package.fitted_column_width(SHEET, 2).expect("fit"), None);
        let report = package.autofit_columns(SHEET).expect("autofit");
        assert_eq!((report.columns_set, report.cells_measured), (1, 2));
    }

    #[test]
    fn a_substituted_font_is_counted() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            let style = styled(
                p,
                &Style {
                    font: Some(font(Some("Wingdings"), Some(11.0), false)),
                    ..Style::default()
                },
            );
            p.set_cell(SHEET, at(1, 1), CellValue::Text("0".into()));
            p.set_cell_style(SHEET, at(1, 1), Some(style));
            p.set_cell(SHEET, at(2, 1), CellValue::Text("0".into()));
        });
        let report = package.autofit_columns(SHEET).expect("autofit");
        assert_eq!((report.cells_measured, report.substituted), (2, 1));
    }

    #[test]
    fn an_empty_column_gets_no_width_and_no_edit() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            p.set_cell(SHEET, at(1, 1), CellValue::Text("0".into()));
        });
        assert_eq!(package.fitted_column_width(SHEET, 5).expect("fit"), None);
        assert_eq!(package.autofit_column(SHEET, 5).expect("autofit"), None);
        let input = package_bytes(fixture(|p| {
            p.set_cell(SHEET, at(1, 1), CellValue::Text("0".into()));
        }));
        assert_eq!(package_bytes(package), input);
    }

    fn package_bytes(package: Package<Cursor<Vec<u8>>>) -> Vec<u8> {
        let mut out = Vec::new();
        package.write_to(&mut out).expect("write");
        out
    }

    #[test]
    fn a_width_above_255_is_written_as_255() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            p.set_cell(SHEET, at(1, 2), CellValue::Text("0".repeat(300)));
        });
        assert_eq!(
            package.autofit_column(SHEET, 2).expect("autofit"),
            Some(255.0)
        );
        let mut reopened = Package::open(Cursor::new(package_bytes(package))).expect("open");
        let columns = reopened.columns(SHEET).expect("columns");
        assert_eq!(columns.len(), 1);
        assert_eq!((columns[0].first, columns[0].last), (2, 2));
        assert_eq!(columns[0].width, Some(255.0));
    }

    #[test]
    fn the_widths_set_are_written_as_set_column_width_writes_them() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            p.set_cell(SHEET, at(1, 1), CellValue::Text("0000000000".into()));
            p.set_cell(SHEET, at(1, 3), CellValue::Text("0".into()));
        });
        package.autofit_columns(SHEET).expect("autofit");
        let mut reopened = Package::open(Cursor::new(package_bytes(package))).expect("open");
        let columns = reopened.columns(SHEET).expect("columns");
        let widths: Vec<(u32, Option<f64>, bool)> = columns
            .iter()
            .map(|c| (c.first, c.width, c.custom_width))
            .collect();
        let one = text_width("0", &calibri(), &calibri());
        assert_eq!(
            widths,
            vec![(1, Some(11.425_781_25), true), (3, Some(one), true)]
        );
    }

    #[test]
    fn a_column_outside_the_grid_and_a_part_not_in_the_input_are_refused() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|_| {});
        for column in [0, 16385] {
            let refused = package
                .fitted_column_width(SHEET, column)
                .expect_err("refused");
            assert!(matches!(
                refused,
                Error::Package("a row or column index or count is out of range")
            ));
            let refused = package.autofit_column(SHEET, column).expect_err("refused");
            assert!(matches!(
                refused,
                Error::Package("a row or column index or count is out of range")
            ));
        }
        let refused = package
            .autofit_columns(b"xl/worksheets/sheet9.xml")
            .expect_err("refused");
        assert!(matches!(refused, Error::Package("no such part")));
        let refused = package
            .fitted_column_width(b"xl/worksheets/sheet9.xml", 1)
            .expect_err("refused");
        assert!(matches!(refused, Error::Package("no such part")));
    }

    #[test]
    fn a_malformed_worksheet_is_refused_by_the_read_that_finds_it() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let sheet = |body: &'static str| {
            fixture(move |p| {
                p.replace_part(
                    SHEET,
                    Box::new(move |out: &mut dyn std::io::Write| {
                        out.write_all(
                            format!(
                                "<worksheet xmlns=\"http://schemas.openxmlformats.org/\
                                 spreadsheetml/2006/main\">{body}</worksheet>"
                            )
                            .as_bytes(),
                        )
                    }),
                );
            })
        };
        // Not well-formed: sheet_settings, which reads the whole part
        // first, refuses it.
        let mut package = sheet("<sheetData><row r=\"1\"></sheetData>");
        assert!(package.sheet_settings(SHEET).is_err());
        let refused = package.autofit_columns(SHEET).expect_err("refused");
        assert!(matches!(refused, Error::Xml(_)), "{refused:?}");
        let refused = package.fitted_column_width(SHEET, 1).expect_err("refused");
        assert!(matches!(refused, Error::Xml(_)), "{refused:?}");
        // Well-formed, with a cell reference the cell reader refuses:
        // sheet_settings reads it, the cells refuse it.
        let mut package =
            sheet("<sheetData><row r=\"1\"><c r=\"1A\"><v>1</v></c></row></sheetData>");
        assert!(package.sheet_settings(SHEET).is_ok());
        let refused = package.autofit_columns(SHEET).expect_err("refused");
        assert!(
            matches!(
                refused,
                Error::Package("a cell reference is not of the form A1")
            ),
            "{refused:?}"
        );
    }

    #[test]
    fn a_cell_whose_value_is_empty_is_passed_over_and_not_counted() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            p.replace_part(
                SHEET,
                Box::new(|out: &mut dyn std::io::Write| {
                    out.write_all(
                        b"<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
                          <sheetData><row r=\"1\"><c r=\"A1\"><v></v></c><c r=\"B1\" t=\"str\"><f>C1</f><v/></c>\
                          <c r=\"C1\"><v>1</v></c><c r=\"D1\" t=\"s\"><v></v></c></row></sheetData></worksheet>",
                    )
                }),
            );
        });
        for column in [1, 2, 4] {
            assert_eq!(
                package.fitted_column_width(SHEET, column).expect("fit"),
                None
            );
        }
        let report = package.autofit_columns(SHEET).expect("autofit");
        assert_eq!(
            report,
            AutofitReport {
                columns_set: 1,
                cells_measured: 1,
                ..AutofitReport::default()
            }
        );
    }

    #[cfg(all(feature = "rowcol", feature = "refs"))]
    #[test]
    fn autofit_column_is_refused_under_the_one_edit_rule_as_set_column_width_is() {
        const ALONE: &str = "reference repair takes one insertion, deletion, rename or removal \
                             and no other edit per write";
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let built = |p: &mut Package<Cursor<Vec<u8>>>| {
            p.set_cell(SHEET, at(1, 1), CellValue::Text("0000000000".into()));
        };
        // A shift, then the width: recorded, and the write refuses it.
        for fitted in [true, false] {
            let mut package = fixture(built);
            package.set_reference_repair(true);
            package.insert_rows(SHEET, 2, 1).expect("recorded");
            if fitted {
                assert_eq!(
                    package.autofit_column(SHEET, 1).expect("recorded"),
                    Some(11.425_781_25)
                );
            } else {
                package
                    .set_column_width(SHEET, 1, Some(11.425_781_25))
                    .expect("recorded");
            }
            let refused = package.write_to(Vec::new()).expect_err("refused");
            assert!(
                matches!(refused, Error::Package(m) if m == ALONE),
                "{refused:?}"
            );
        }
        // The width, then a shift: the shift is refused at the record.
        for fitted in [true, false] {
            let mut package = fixture(built);
            package.set_reference_repair(true);
            if fitted {
                package.autofit_column(SHEET, 1).expect("recorded");
            } else {
                package
                    .set_column_width(SHEET, 1, Some(11.425_781_25))
                    .expect("recorded");
            }
            let refused = package.insert_rows(SHEET, 2, 1).expect_err("refused");
            assert!(
                matches!(refused, Error::Package(m) if m == ALONE),
                "{refused:?}"
            );
        }
        // The fit itself records nothing.
        let mut package = fixture(built);
        package.set_reference_repair(true);
        package.fitted_column_width(SHEET, 1).expect("fit");
        package.insert_rows(SHEET, 2, 1).expect("recorded");
    }

    #[test]
    fn a_workbook_with_no_styles_part_is_measured_as_calibri_11() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            p.remove_relationship(b"xl/workbook.xml", b"rId2");
            p.remove_override(b"/xl/styles.xml");
            p.remove_part(b"xl/styles.xml");
            p.set_cell(SHEET, at(1, 1), CellValue::Text("0000000000".into()));
        });
        assert!(package.workbook().expect("workbook").styles.is_none());
        // Ten digits of Carlito 11 over a maximum digit width of 7: the
        // string column's width (ruling F 3).
        let width = package.fitted_column_width(SHEET, 1).expect("fit");
        assert_eq!(width, Some(11.425_781_25));
        let report = package.autofit_columns(SHEET).expect("autofit");
        assert_eq!(
            report,
            AutofitReport {
                columns_set: 1,
                cells_measured: 1,
                substituted: 0,
                ..AutofitReport::default()
            }
        );
    }

    #[test]
    fn a_currency_code_is_rendered_and_not_estimated() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            let style = styled(
                p,
                &Style {
                    number_format: Some(NumberFormat::Code("$#,##0.00".into())),
                    ..Style::default()
                },
            );
            p.set_cell(SHEET, at(1, 1), CellValue::Number(1234.5));
            p.set_cell_style(SHEET, at(1, 1), Some(style));
        });
        let width = package.fitted_column_width(SHEET, 1).expect("fit");
        assert_eq!(width, Some(text_width("$1,234.50", &calibri(), &calibri())));
        let report = package.autofit_columns(SHEET).expect("autofit");
        assert_eq!((report.cells_measured, report.estimated), (1, 0));
    }

    #[test]
    fn a_date_is_rendered_in_the_workbooks_date_system() {
        let _guard = TEMPORARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut package = fixture(|p| {
            let style = styled(
                p,
                &Style {
                    number_format: Some(NumberFormat::Code("yyyy-mm-dd".into())),
                    ..Style::default()
                },
            );
            p.set_cell(SHEET, at(1, 1), CellValue::Number(45000.0));
            p.set_cell_style(SHEET, at(1, 1), Some(style));
        });
        let width = package.fitted_column_width(SHEET, 1).expect("fit");
        assert_eq!(
            width,
            Some(text_width("2023-03-15", &calibri(), &calibri()))
        );
    }
}
