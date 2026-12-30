//! A workbook as the recalculation reads it: each worksheet's cached
//! values and formula cells, the defined names, the tables, the hidden
//! rows, and the date system. The reading is the comparison
//! tool's (`tools/calc-survey`, `--whole`, planning's rulings I 7 and I 8),
//! the caller's choices of today aside: the date is the caller's
//! (ruling M 4).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::{Read, Seek};

use emend::cells::{CellKind, CellRef, FormulaKind, SharedStrings};
use emend::package::{Package, SheetKind};
use emend::refs::{Axis, Kind, Sheets};

use crate::eval::area::{MAX_COLUMN, MAX_ROW};
use crate::eval::{self, Cell, Cells, Epoch, RowState, Sheet};
use crate::value::{ErrorValue, Value};

/// A cell's cached value, or why it cannot be read.
pub(super) type Cached = Result<Value, &'static str>;

/// One worksheet.
pub(super) struct Worksheet {
    /// The name as the workbook writes it.
    pub name: String,
    /// Its index in the workbook's sheets, which a name's scope names.
    pub index: usize,
    /// Its part.
    pub part: Vec<u8>,
    /// Its cells' values by (row, column).
    pub cells: HashMap<(u32, u32), Cached>,
    /// The last row and column in use.
    pub used: (u32, u32),
    /// The rows marked hidden.
    pub hidden: BTreeSet<u32>,
    /// The first and last row of the first `autoFilter`, when it holds a
    /// `filterColumn`.
    pub filter_rows: Option<(u32, u32)>,
}

/// One formula cell.
pub(super) struct FormulaCell {
    /// The worksheet, by its place in [`Book::sheets`].
    pub sheet: usize,
    /// Row and column.
    pub at: (u32, u32),
    /// The text to read, a member's moved from its master's; else why
    /// there is none.
    pub text: Result<String, &'static str>,
    /// Why the formula is kept, when its shape says so.
    pub kept: Option<&'static str>,
    /// What its `t` said.
    pub kind: FormulaKind,
    /// For an array formula or a data table, the range it fills as its
    /// `ref` writes it: first row, first column, last row, last column; an
    /// error when there is none, it does not read as a range, or it would
    /// take the cells filled in the workbook past [`MAX_FILLED`] (rulings
    /// O 4 and P 3).
    pub fills: Option<Result<(u32, u32, u32, u32), ()>>,
}

/// The most cells the ranges of the workbook's array formulas and data
/// tables may hold together, in reading order, for their cells to be read
/// one by one (rulings O 4 and P 3): the range that would take the total
/// past it, and each after it that would, is read as a range that cannot
/// be read.
pub(super) const MAX_FILLED: u64 = 1 << 20;

/// A table on a worksheet.
struct TableOf {
    sheet: usize,
    /// The table's name and display name, in upper case.
    names: [String; 2],
    table: eval::Table,
}

/// A workbook as read.
pub(super) struct Book {
    pub sheets: Vec<Worksheet>,
    /// Each worksheet's place in `sheets`, by name in lower case.
    pub by_name: HashMap<String, usize>,
    /// The names, in lower case, of the workbook's sheets that are not
    /// worksheets, whose cells are not read.
    others: HashSet<String>,
    pub formulas: Vec<FormulaCell>,
    /// Each defined name's text by its scope (an index into the workbook's
    /// sheets, `None` for the workbook) and its name in upper case.
    names: HashMap<(Option<usize>, String), String>,
    tables: Vec<TableOf>,
    pub epoch: Epoch,
    /// The cells whose formula calls `SUBTOTAL`, by (sheet, row, column).
    pub subtotals: HashSet<(usize, u32, u32)>,
    /// The cells that hold a formula after the edits, those an array formula
    /// or a data table fills included, by (sheet, row, column).
    pub holding: HashSet<(usize, u32, u32)>,
    /// The worksheets with an array formula or a data table whose range
    /// cannot be read.
    pub unread_fill: HashSet<usize>,
}

/// A shared master: its text, its cell, and why it is kept.
type Master = (String, (u32, u32), Option<&'static str>);

impl Book {
    /// Reads every worksheet of `package`, the cells filled by array
    /// formulas and data tables bounded at `filled_cap` in all.
    pub fn read<R: Read + Seek>(
        package: &mut Package<R>,
        filled_cap: u64,
    ) -> Result<Book, emend::Error> {
        let mut filled_total: u64 = 0;
        let workbook = package.workbook()?.clone();
        let sst = package.shared_strings()?;
        let mut book = Book {
            sheets: Vec::new(),
            by_name: HashMap::new(),
            others: workbook
                .sheets
                .iter()
                .filter(|s| s.kind != SheetKind::Worksheet)
                .map(|s| s.name.to_lowercase())
                .collect(),
            formulas: Vec::new(),
            names: workbook
                .defined_names()
                .iter()
                .map(|d| {
                    (
                        (d.sheet.map(|s| s as usize), d.name.to_uppercase()),
                        d.text.clone(),
                    )
                })
                .collect(),
            tables: Vec::new(),
            epoch: Epoch::of(&workbook),
            subtotals: HashSet::new(),
            holding: HashSet::new(),
            unread_fill: HashSet::new(),
        };
        for (index, sheet) in workbook
            .sheets
            .iter()
            .enumerate()
            .filter(|(_, s)| s.kind == SheetKind::Worksheet)
        {
            let place = book.sheets.len();
            book.by_name
                .entry(sheet.name.to_lowercase())
                .or_insert(place);
            for t in package.tables(&sheet.part).unwrap_or_default() {
                book.tables.push(TableOf {
                    sheet: place,
                    names: [t.name.to_uppercase(), t.display_name.to_uppercase()],
                    table: eval::Table::new(
                        None,
                        (t.area.first.row, t.area.first.col),
                        (t.area.last.row, t.area.last.col),
                        t.header_row,
                        t.totals_row,
                        t.columns.clone(),
                    ),
                });
            }
            let mut cells: HashMap<(u32, u32), Cached> = HashMap::new();
            let mut masters: HashMap<u32, Master> = HashMap::new();
            let mut members: Vec<(u32, usize)> = Vec::new();
            for cell in package.cells(&sheet.part)? {
                let cell = cell?;
                let at = (cell.reference.row, cell.reference.col);
                cells.insert(at, cached(cell.kind, cell.value.as_deref(), &sst));
                let Some(formula) = &cell.formula else {
                    continue;
                };
                let kept = match formula.kind {
                    FormulaKind::Array => Some("array"),
                    FormulaKind::DataTable => Some("data_table"),
                    _ => None,
                };
                let text = match formula.kind {
                    FormulaKind::Shared {
                        index,
                        master: false,
                    } => {
                        members.push((index, book.formulas.len()));
                        Err("member_without_master")
                    }
                    _ if formula.text.is_empty() => Err("empty_text"),
                    _ => Ok(formula.text.clone()),
                };
                if let FormulaKind::Shared {
                    index,
                    master: true,
                } = formula.kind
                {
                    masters.insert(index, (formula.text.clone(), at, kept));
                }
                let fills = match formula.kind {
                    FormulaKind::Array | FormulaKind::DataTable => Some(
                        formula
                            .reference
                            .as_deref()
                            .and_then(|r| range_ref(r.as_bytes()))
                            .filter(|(r1, c1, r2, c2)| {
                                let cells = u64::from(r2 - r1 + 1) * u64::from(c2 - c1 + 1);
                                let fits = filled_total + cells <= filled_cap;
                                if fits {
                                    filled_total += cells;
                                }
                                fits
                            })
                            .ok_or(()),
                    ),
                    _ => None,
                };
                book.formulas.push(FormulaCell {
                    sheet: place,
                    at,
                    text,
                    kept,
                    kind: formula.kind,
                    fills,
                });
            }
            // A member's text is its master's moved to the member's cell.
            for (index, slot) in members {
                let Some((text, from, _)) = masters.get(&index) else {
                    continue;
                };
                let at = book.formulas[slot].at;
                book.formulas[slot].text = translate(
                    text,
                    i64::from(at.0) - i64::from(from.0),
                    i64::from(at.1) - i64::from(from.1),
                )
                .ok_or("member_out_of_grid");
            }
            let used = cells.keys().fold((0, 0), |(r, c), (row, column)| {
                (r.max(*row), c.max(*column))
            });
            let mut raw = Raw::default();
            if let Some(entry) = package.part(&sheet.part) {
                let mut bytes = Vec::new();
                if let Ok(mut part) = package.read_part(entry)
                    && part.read_to_end(&mut bytes).is_ok()
                {
                    raw = Raw::read(&bytes);
                }
            }
            book.sheets.push(Worksheet {
                name: sheet.name.clone(),
                index,
                part: sheet.part.clone(),
                cells,
                used,
                hidden: raw.hidden,
                filter_rows: raw.filter_rows.filter(|_| raw.filter_criterion),
            });
        }
        Ok(book)
    }

    /// The worksheet a reference names from the sheet `own`, or why it
    /// cannot be read.
    pub fn sheet_of(&self, own: usize, sheet: Option<&Sheet>) -> Result<usize, &'static str> {
        match sheet {
            None => Ok(own),
            Some(s) if s.workbook.is_some() => Err("other_workbook"),
            Some(s) if s.sheets == Sheets::Range => Err("sheet_range"),
            Some(s) if s.sheets != Sheets::One => Err("no_sheet"),
            Some(s) => self
                .by_name
                .get(&s.name.to_lowercase())
                .copied()
                .ok_or("unknown_sheet"),
        }
    }

    /// Whether the workbook holds a sheet; `None` for one that is not a
    /// worksheet.
    pub fn holds_sheet(&self, sheet: &Sheet) -> Option<bool> {
        let name = sheet.name.to_lowercase();
        if self.others.contains(&name) {
            return None;
        }
        Some(self.by_name.contains_key(&name))
    }

    /// A name's text from a cell on the sheet `own`: the sheet's name
    /// before the workbook's.
    pub fn name(&self, own: usize, sheet: Option<&Sheet>, name: &str) -> Option<String> {
        let scope = self.sheet_of(own, sheet).ok()?;
        let index = self.sheets.get(scope)?.index;
        let upper = name.to_uppercase();
        self.names
            .get(&(Some(index), upper.clone()))
            .or_else(|| self.names.get(&(None, upper)))
            .cloned()
    }

    /// A workbook name's text (`specs/0066` ruling G 4).
    pub fn workbook_name(&self, name: &str) -> Option<String> {
        self.names.get(&(None, name.to_uppercase())).cloned()
    }

    /// A table by its name, or with none the table holding the cell `at`
    /// of the sheet `own`.
    pub fn table(&self, own: usize, at: (u32, u32), name: Option<&str>) -> Option<eval::Table> {
        let found = match name {
            Some(n) => {
                let upper = n.to_uppercase();
                self.tables.iter().find(|t| t.names.contains(&upper))
            }
            None => self.tables.iter().find(|t| {
                let a = &t.table;
                t.sheet == own
                    && (a.top..=a.bottom).contains(&at.0)
                    && (a.left..=a.right).contains(&at.1)
            }),
        }?;
        let mut table = found.table.clone();
        if found.sheet != own {
            table.sheet = Some(Sheet::named(&self.sheets[found.sheet].name));
        }
        Some(table)
    }
}

/// The answers of [`Cells`] that do not depend on what was computed, for
/// the cell `at` of the sheet `own`.
pub(super) struct Caller<'a> {
    pub book: &'a Book,
    pub own: usize,
    pub at: (u32, u32),
    /// The caller's today, as a serial of the workbook's date system.
    pub today: Option<f64>,
    /// The caller's date and time, whole, as a serial of that system.
    pub now: Option<f64>,
    /// Why a cell read was refused.
    pub refused: Option<&'static str>,
}

impl Cells for Caller<'_> {
    fn value(&mut self, cell: &Cell) -> Option<Value> {
        let sheet = match self.book.sheet_of(self.own, cell.sheet.as_ref()) {
            Ok(sheet) => sheet,
            Err(why) => return self.refuse(why),
        };
        match self.book.sheets[sheet].cells.get(&(cell.row, cell.column)) {
            None => Some(Value::Empty),
            Some(Ok(v)) => Some(v.clone()),
            Some(Err(why)) => self.refuse(why),
        }
    }

    fn own_cell(&self) -> Option<(u32, u32)> {
        Some(self.at)
    }

    fn used(&mut self, sheet: Option<&Sheet>) -> Option<(u32, u32)> {
        let sheet = self.book.sheet_of(self.own, sheet).ok()?;
        Some(self.book.sheets[sheet].used)
    }

    fn holds_subtotal(&mut self, cell: &Cell) -> bool {
        self.book
            .sheet_of(self.own, cell.sheet.as_ref())
            .is_ok_and(|s| self.book.subtotals.contains(&(s, cell.row, cell.column)))
    }

    /// Not known for a sheet the workbook does not hold, nor for a cell with
    /// no formula of its own on a sheet with an array formula or a data
    /// table whose range cannot be read, which may fill it.
    fn holds_formula(&mut self, cell: &Cell) -> Option<bool> {
        let sheet = self.book.sheet_of(self.own, cell.sheet.as_ref()).ok()?;
        if self.book.holding.contains(&(sheet, cell.row, cell.column)) {
            return Some(true);
        }
        (!self.book.unread_fill.contains(&sheet)).then_some(false)
    }

    fn holds_sheet(&mut self, sheet: &Sheet) -> Option<bool> {
        self.book.holds_sheet(sheet)
    }

    /// A hidden row is hidden by a filter when the sheet's first
    /// `autoFilter` holds a `filterColumn` and the row is inside the
    /// filter's rows below its first; any other hidden row is hidden by
    /// hand (`specs/0064` rulings N 4 and O 1).
    fn row_state(&mut self, sheet: Option<&Sheet>, row: u32) -> RowState {
        let Ok(sheet) = self.book.sheet_of(self.own, sheet) else {
            return RowState::Shown;
        };
        let sheet = &self.book.sheets[sheet];
        if !sheet.hidden.contains(&row) {
            RowState::Shown
        } else if sheet
            .filter_rows
            .is_some_and(|(first, last)| row > first && row <= last)
        {
            RowState::Filtered
        } else {
            RowState::HiddenByHand
        }
    }

    fn date_system(&self) -> Epoch {
        self.book.epoch
    }

    fn today(&self) -> Option<f64> {
        self.today
    }

    fn now(&self) -> Option<f64> {
        self.now
    }

    fn name(&mut self, sheet: Option<&Sheet>, name: &str) -> Option<String> {
        self.book.name(self.own, sheet, name)
    }

    fn workbook_name(&mut self, name: &str) -> Option<String> {
        self.book.workbook_name(name)
    }

    fn table(&mut self, name: Option<&str>) -> Option<eval::Table> {
        self.book.table(self.own, self.at, name)
    }
}

impl Caller<'_> {
    /// Records why a cell read was refused, and refuses it.
    pub fn refuse(&mut self, why: &'static str) -> Option<Value> {
        self.refused = Some(why);
        None
    }
}

/// A cell's cached value from its kind and stored text.
pub(super) fn cached(kind: CellKind, value: Option<&str>, sst: &SharedStrings) -> Cached {
    let Some(v) = value else {
        return Ok(Value::Empty);
    };
    match kind {
        CellKind::SharedString => v
            .parse::<u32>()
            .ok()
            .and_then(|i| sst.get(i))
            .map(|t| Value::Text(t.to_string()))
            .ok_or("unreadable"),
        CellKind::InlineString | CellKind::FormulaString => Ok(Value::Text(v.to_string())),
        _ if v.is_empty() => Ok(Value::Empty),
        CellKind::Number => v
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map(Value::Number)
            .ok_or("unreadable"),
        CellKind::Boolean => match v {
            "1" => Ok(Value::Boolean(true)),
            "0" => Ok(Value::Boolean(false)),
            _ => Err("unreadable"),
        },
        CellKind::Error => ErrorValue::from_text(v)
            .map(Value::Error)
            .ok_or("unreadable"),
        CellKind::Date => Err("date"),
    }
}

/// A shared master's text moved by `rows` and `columns`, each relative
/// component of each reference moved; `None` when one leaves the grid or
/// the text does not split.
pub(super) fn translate(text: &str, rows: i64, columns: i64) -> Option<String> {
    let spans = emend::refs::spans(text).ok()?;
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for span in &spans {
        let Kind::Reference(reference) = &span.kind else {
            continue;
        };
        for component in &reference.components {
            let row = component.axis == Axis::Row;
            let (by, max) = if row {
                (rows, MAX_ROW)
            } else {
                (columns, MAX_COLUMN)
            };
            if component.absolute || by == 0 {
                continue;
            }
            let moved = i64::from(component.index) + by;
            if moved < 1 || moved > i64::from(max) {
                return None;
            }
            out.push_str(text.get(last..component.range.start)?);
            if row {
                out.push_str(&moved.to_string());
            } else {
                let column = u32::try_from(moved).ok()?;
                let a1 = CellRef {
                    row: 1,
                    col: column,
                }
                .a1();
                out.push_str(a1.trim_end_matches(|c: char| c.is_ascii_digit()));
            }
            last = component.range.end;
        }
    }
    out.push_str(text.get(last..)?);
    Some(out)
}

/// What a sheet's part says that the cell reader does not give.
#[derive(Default)]
struct Raw {
    hidden: BTreeSet<u32>,
    filter_rows: Option<(u32, u32)>,
    filter_criterion: bool,
}

impl Raw {
    /// Reads a sheet part's `row` start tags and its first
    /// `autoFilter` element, by local name; comments are skipped whole.
    fn read(xml: &[u8]) -> Raw {
        let mut out = Raw::default();
        let mut i = 0;
        // Inside the first autoFilter element, which is not empty.
        let (mut in_filter, mut filters) = (false, 0u32);
        while let Some(at) = xml[i..].iter().position(|b| *b == b'<') {
            let start = i + at + 1;
            if xml[start..].starts_with(b"!--") {
                match find(&xml[start..], b"-->") {
                    Some(end) => {
                        i = start + end + 3;
                        continue;
                    }
                    None => break,
                }
            }
            if xml.get(start) == Some(&b'/') {
                let close = &xml[start + 1..];
                let len = close.iter().position(|b| *b == b'>').unwrap_or(close.len());
                let name = &close[..len];
                if name.rsplit(|b| *b == b':').next() == Some(b"autoFilter".as_slice()) {
                    in_filter = false;
                }
                i = start;
                continue;
            }
            if matches!(xml.get(start), Some(b'?' | b'!') | None) {
                i = start;
                continue;
            }
            let name_end = xml[start..]
                .iter()
                .position(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/')
                .map_or(xml.len(), |p| start + p);
            let name = &xml[start..name_end];
            let local = name.rsplit(|b| *b == b':').next().unwrap_or(name);
            let mut j = name_end;
            let mut quote = None;
            while j < xml.len() {
                let b = xml[j];
                match quote {
                    Some(q) if b == q => quote = None,
                    Some(_) => {}
                    None if b == b'"' || b == b'\'' => quote = Some(b),
                    None if b == b'>' => break,
                    None => {}
                }
                j += 1;
            }
            let attrs = &xml[name_end..j];
            match local {
                b"row" => {
                    let row =
                        attr(attrs, b"r").and_then(|r| std::str::from_utf8(r).ok()?.parse().ok());
                    if let Some(row) = row
                        && matches!(attr(attrs, b"hidden"), Some(b"1" | b"true"))
                    {
                        out.hidden.insert(row);
                    }
                }
                b"filterColumn" if in_filter => out.filter_criterion = true,
                b"autoFilter" => {
                    filters += 1;
                    in_filter = filters == 1 && attrs.last() != Some(&b'/');
                    if out.filter_rows.is_none()
                        && let Some((r1, _, r2, _)) = attr(attrs, b"ref").and_then(range_ref)
                    {
                        out.filter_rows = Some((r1, r2));
                    }
                }
                _ => {}
            }
            i = j;
        }
        out
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// An attribute's value in a start tag's attribute text, by its exact name
/// (a prefixed name does not match).
fn attr<'a>(attrs: &'a [u8], name: &[u8]) -> Option<&'a [u8]> {
    let mut from = 0;
    while let Some(p) = find(&attrs[from..], name) {
        let at = from + p;
        from = at + 1;
        if at == 0 || !attrs[at - 1].is_ascii_whitespace() {
            continue;
        }
        let mut k = at + name.len();
        while attrs.get(k).is_some_and(u8::is_ascii_whitespace) {
            k += 1;
        }
        if attrs.get(k) != Some(&b'=') {
            continue;
        }
        k += 1;
        while attrs.get(k).is_some_and(u8::is_ascii_whitespace) {
            k += 1;
        }
        let q = *attrs.get(k)?;
        if q != b'"' && q != b'\'' {
            continue;
        }
        let len = attrs[k + 1..].iter().position(|b| *b == q)?;
        return Some(&attrs[k + 1..k + 1 + len]);
    }
    None
}

/// A range's first row, first column, last row and last column, as `B2:C5`
/// gives (2, 2, 5, 3); one cell is a range of one.
fn range_ref(r: &[u8]) -> Option<(u32, u32, u32, u32)> {
    let mut parts = r.splitn(2, |b| *b == b':');
    let a = CellRef::parse(parts.next()?)?;
    let b = match parts.next() {
        Some(p) => CellRef::parse(p)?,
        None => a,
    };
    Some((
        a.row.min(b.row),
        a.col.min(b.col),
        a.row.max(b.row),
        a.col.max(b.col),
    ))
}
