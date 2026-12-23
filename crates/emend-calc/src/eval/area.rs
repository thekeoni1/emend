//! Areas: a value that holds many (`specs/0063-calc-functions-first-set.md`,
//! "Areas and calls (P2)").
//!
//! An [`Area`] is a rectangle of cells on one sheet, read through the
//! caller's [`Cells`] one cell at a time and never copied whole, or an array
//! of values held in memory. A reference evaluates to an area of cells, one
//! cell included; a function that gives a reference (part 3 P4's `INDEX` and
//! `OFFSET`) gives an area of cells made from another by
//! [`Area::sub_area`].
//!
//! # Implicit intersection
//!
//! Where one value is needed, an area gives one cell:
//!
//! - an area of one cell gives that cell, wherever the formula is;
//! - an area of one column gives the cell on the formula's own row, and
//!   `#VALUE!` when the row is outside it;
//! - an area of one row gives the cell in the formula's own column, and
//!   `#VALUE!` when the column is outside it;
//! - any other area of cells is `#VALUE!`;
//! - an array in memory gives its first value (the top left);
//! - a merged range is an area as any other: Excel gave `#VALUE!` for
//!   one read from outside its rows and columns (`specs/0066` ruling G 3,
//!   which removes the top-left rule of `specs/0063` ruling O 2).
//!
//! The own row and column are compared with the area's whatever sheet the
//! area is on, as Excel does.
//!
//! # The cells in use
//!
//! A function that reads every cell of an area (an aggregate, `AND`) reads
//! only the part of it that may hold a value ([`Area::extent`]): the caller
//! gives a sheet's last row and column in use ([`Cells::used`]) and the cells
//! past them are empty. When the caller does not know them (the default), an
//! area of more than [`MAX_UNBOUNDED`] cells is not read and its formula is
//! refused as [`super::Class::UnboundedArea`], so a whole column is never read
//! as a million empty cells one by one.

use emend::refs::Sheets;

use super::{Cell, Cells, Sheet};
use crate::value::{ErrorValue, Value};

/// The last row of a sheet.
pub const MAX_ROW: u32 = 1_048_576;

/// The last column of a sheet (`XFD`).
pub const MAX_COLUMN: u32 = 16_384;

/// The most cells of an area read one by one when the caller does not give
/// the cells in use: 100000.
pub const MAX_UNBOUNDED: u64 = 100_000;

/// An area whose cells in use are not known and that holds more than
/// [`MAX_UNBOUNDED`] cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unbounded;

/// A value that holds many: cells on one sheet or values in memory.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    source: Source,
    /// Whether the area is inside a defined name's text and has not left
    /// it: there, one reduced to one value is refused (`specs/0066` ruling
    /// G 5).
    in_name: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Source {
    /// A rectangle of cells, its corners from 1, `top <= bottom` and
    /// `left <= right`.
    Cells {
        sheet: Option<Sheet>,
        top: u32,
        left: u32,
        bottom: u32,
        right: u32,
    },
    /// Values in memory, row by row.
    Values {
        rows: u32,
        columns: u32,
        values: Vec<Value>,
    },
}

/// A cell of an area that a read could not give: the caller refused it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

impl Area {
    /// An area of cells' sheet (`None` for the formula's own) and its top,
    /// left, bottom and right; `None` for values in memory.
    pub(crate) fn corners(&self) -> Option<(Option<&Sheet>, u32, u32, u32, u32)> {
        match &self.source {
            Source::Cells {
                sheet,
                top,
                left,
                bottom,
                right,
            } => Some((sheet.as_ref(), *top, *left, *bottom, *right)),
            Source::Values { .. } => None,
        }
    }

    /// The rectangle between two corners on a sheet (`None` for the
    /// formula's own), in either order; each row and column from 1.
    pub(crate) fn cells(sheet: Option<Sheet>, corner: (u32, u32), other: (u32, u32)) -> Area {
        Area {
            in_name: false,
            source: Source::Cells {
                sheet,
                top: corner.0.min(other.0),
                left: corner.1.min(other.1),
                bottom: corner.0.max(other.0),
                right: corner.1.max(other.1),
            },
        }
    }

    /// An array of `rows` by `columns` values, given row by row; `None`
    /// when either is 0 or the values are not `rows * columns`.
    pub fn from_values(rows: u32, columns: u32, values: Vec<Value>) -> Option<Area> {
        let count = u64::from(rows) * u64::from(columns);
        if rows == 0 || columns == 0 || values.len() as u64 != count {
            return None;
        }
        Some(Area {
            in_name: false,
            source: Source::Values {
                rows,
                columns,
                values,
            },
        })
    }

    /// Its number of rows.
    pub fn rows(&self) -> u32 {
        match &self.source {
            Source::Cells { top, bottom, .. } => bottom - top + 1,
            Source::Values { rows, .. } => *rows,
        }
    }

    /// Its number of columns.
    pub fn columns(&self) -> u32 {
        match &self.source {
            Source::Cells { left, right, .. } => right - left + 1,
            Source::Values { columns, .. } => *columns,
        }
    }

    /// The sheet's row and column of the area's top left cell, each from 1;
    /// `None` for an array in memory.
    pub fn top_left(&self) -> Option<(u32, u32)> {
        match &self.source {
            Source::Cells { top, left, .. } => Some((*top, *left)),
            Source::Values { .. } => None,
        }
    }

    /// Whether the area is inside a defined name's text (`specs/0066`
    /// ruling G 5).
    pub(crate) fn in_name(&self) -> bool {
        self.in_name
    }

    /// The area, marked inside a defined name's text or not.
    pub(crate) fn within_name(mut self, in_name: bool) -> Area {
        self.in_name = in_name;
        self
    }

    /// Whether the area is an array of values in memory, not cells.
    pub fn is_array(&self) -> bool {
        matches!(self.source, Source::Values { .. })
    }

    /// The value at a row and column of the area, each from 1; a cell's
    /// is asked of the caller. A position outside the area is `#REF!`.
    ///
    /// # Errors
    ///
    /// [`Refused`] when the caller refused the cell.
    pub fn value<C: Cells + ?Sized>(
        &self,
        row: u32,
        column: u32,
        cells: &mut C,
    ) -> Result<Value, Refused> {
        if row == 0 || column == 0 || row > self.rows() || column > self.columns() {
            return Ok(Value::Error(ErrorValue::Ref));
        }
        match &self.source {
            Source::Cells {
                sheet, top, left, ..
            } => {
                let cell = Cell {
                    sheet: sheet.clone(),
                    row: top + row - 1,
                    column: left + column - 1,
                };
                match cells.value(&cell) {
                    Some(Value::Number(n)) => Ok(Value::number(n)),
                    Some(v) => Ok(v),
                    None => Err(Refused),
                }
            }
            Source::Values {
                columns, values, ..
            } => {
                let at = (row - 1) as usize * *columns as usize + (column - 1) as usize;
                Ok(values
                    .get(at)
                    .cloned()
                    .unwrap_or(Value::Error(ErrorValue::Ref)))
            }
        }
    }

    /// The rows and columns, counted from the area's top left, that hold
    /// every cell of the area that may be in use; the cells past them are
    /// empty. `(0, 0)` when none may be. An array in memory is whole.
    ///
    /// # Errors
    ///
    /// [`Unbounded`] when the caller does not give the sheet's cells in use
    /// and the area holds more than [`MAX_UNBOUNDED`] cells.
    pub fn extent<C: Cells + ?Sized>(&self, cells: &mut C) -> Result<(u32, u32), Unbounded> {
        let Source::Cells {
            sheet,
            top,
            left,
            bottom,
            right,
        } = &self.source
        else {
            return Ok((self.rows(), self.columns()));
        };
        match cells.used(sheet.as_ref()) {
            Some((last_row, last_column)) => {
                if last_row < *top || last_column < *left {
                    return Ok((0, 0));
                }
                Ok((
                    last_row.min(*bottom) - top + 1,
                    last_column.min(*right) - left + 1,
                ))
            }
            None => {
                if u64::from(self.rows()) * u64::from(self.columns()) > MAX_UNBOUNDED {
                    Err(Unbounded)
                } else {
                    Ok((self.rows(), self.columns()))
                }
            }
        }
    }

    /// The area's rows down to the last row in use of its sheet, whatever
    /// column that row's cells are in; `None` when the caller does not give
    /// it, or for an array in memory.
    pub(crate) fn rows_in_use<C: Cells + ?Sized>(&self, cells: &mut C) -> Option<u32> {
        let (sheet, top, _, bottom, _) = self.corners()?;
        let (last_row, _) = cells.used(sheet)?;
        Some((last_row.min(bottom) + 1).saturating_sub(top))
    }

    /// Implicit intersection: where in the area is the one cell it gives
    /// where one value is needed, for a formula at `own` (row, column) or
    /// at no known cell.
    pub(crate) fn locate(&self, own: Option<(u32, u32)>) -> Located {
        if self.rows() == 1 && self.columns() == 1 {
            return Located::At(1, 1);
        }
        let Source::Cells {
            top,
            left,
            bottom,
            right,
            ..
        } = &self.source
        else {
            return Located::At(1, 1);
        };
        let Some((row, column)) = own else {
            return Located::Unknown;
        };
        if left == right && (*top..=*bottom).contains(&row) {
            Located::At(row - top + 1, 1)
        } else if top == bottom && (*left..=*right).contains(&column) {
            Located::At(1, column - left + 1)
        } else {
            Located::None
        }
    }

    /// Whether one of two areas of cells names its sheet and the other is
    /// the formula's own sheet unnamed: the range operator cannot tell
    /// whether they are on the same sheet (specs/0065 ruling H 1).
    pub(crate) fn sheet_unknown(&self, other: &Area) -> bool {
        match (&self.source, &other.source) {
            (Source::Cells { sheet: a, .. }, Source::Cells { sheet: b, .. }) => {
                a.is_some() != b.is_some()
            }
            _ => false,
        }
    }

    /// The smallest area of cells holding both, when both are areas of
    /// cells on the same sheet (the range operator).
    pub(crate) fn span(&self, other: &Area) -> Option<Area> {
        match (&self.source, &other.source) {
            (
                Source::Cells {
                    sheet,
                    top,
                    left,
                    bottom,
                    right,
                },
                Source::Cells {
                    sheet: other_sheet,
                    top: t,
                    left: l,
                    bottom: b,
                    right: r,
                },
            ) if same_sheet(sheet.as_ref(), other_sheet.as_ref()) => Some(Area {
                in_name: self.in_name || other.in_name,
                source: Source::Cells {
                    sheet: sheet.clone(),
                    top: *top.min(t),
                    left: *left.min(l),
                    bottom: *bottom.max(b),
                    right: *right.max(r),
                },
            }),
            _ => None,
        }
    }

    /// The area of cells `rows` by `columns` whose top left is at `row`
    /// and `column` of this one (each from 1, and may be outside it), as a
    /// function that gives a reference makes one; `None` when this is not
    /// an area of cells, `rows` or `columns` is 0, or the result leaves the
    /// sheet.
    pub fn sub_area(&self, row: i64, column: i64, rows: u32, columns: u32) -> Option<Area> {
        let Source::Cells {
            sheet, top, left, ..
        } = &self.source
        else {
            return None;
        };
        if rows == 0 || columns == 0 {
            return None;
        }
        let first_row = i64::from(*top) + row - 1;
        let first_column = i64::from(*left) + column - 1;
        let last_row = first_row + i64::from(rows) - 1;
        let last_column = first_column + i64::from(columns) - 1;
        let fits = |first: i64, last: i64, max: u32| first >= 1 && last <= i64::from(max);
        if !fits(first_row, last_row, MAX_ROW) || !fits(first_column, last_column, MAX_COLUMN) {
            return None;
        }
        Some(Area {
            in_name: self.in_name,
            source: Source::Cells {
                sheet: sheet.clone(),
                top: u32::try_from(first_row).ok()?,
                left: u32::try_from(first_column).ok()?,
                bottom: u32::try_from(last_row).ok()?,
                right: u32::try_from(last_column).ok()?,
            },
        })
    }
}

/// Where implicit intersection puts a formula in an area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Located {
    /// The cell at this row and column of the area, each from 1.
    At(u32, u32),
    /// No cell: `#VALUE!`.
    None,
    /// The formula's own cell is not known and the area holds more than
    /// one cell.
    Unknown,
}

/// Whether two references name the same sheet: both the formula's own, or
/// the same workbook, kind and name (case ignored). The own sheet named and
/// unnamed are not known to be the same.
fn same_sheet(a: Option<&Sheet>, b: Option<&Sheet>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            a.workbook == b.workbook
                && a.sheets == b.sheets
                && a.sheets != Sheets::Deleted
                && a.name.to_lowercase() == b.name.to_lowercase()
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests;
