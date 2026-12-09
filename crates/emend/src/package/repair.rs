//! The reference repair of the write (`specs/0055-reference-repair-rows-columns.md`,
//! "Design", with planning's rulings B, C and D): with the switch on, the one
//! insertion or deletion of a write rewrites the references that name the
//! cells it moves, in the cell, rule and data-validation formulas of every
//! worksheet and in the defined names.
//!
//! The rule on one formula is [`crate::refs::repair`]'s. This module holds
//! what the worksheet passes call: [`RepairPass`], the state one pass over
//! one worksheet carries; the first read that decides each shared group
//! ([`shared_groups`]); and the counts [`RepairReport`] gives back. Without
//! the feature `refs` the pass is a type with no value, so the passes'
//! calls compile and are never made.

use super::*;

#[cfg(feature = "refs")]
use crate::refs::Axis;
#[cfg(feature = "refs")]
use crate::refs::repair::{self as rule, Repaired};

/// "reference repair takes one insertion or deletion and no other edit per
/// write" (ruling C 1).
#[cfg(feature = "refs")]
pub(super) const REPAIR_ALONE: Error =
    Error::Package("reference repair takes one insertion or deletion and no other edit per write");
/// "a cell formula could not be read for reference repair" (ruling D 1): a
/// cell's formula, a shared master's, or a data table's `r1` or `r2`.
#[cfg(feature = "refs")]
pub(super) const CELL_UNREADABLE: Error =
    Error::Package("a cell formula could not be read for reference repair");
/// "a defined name could not be read for reference repair" (ruling D 1).
#[cfg(feature = "refs")]
pub(super) const NAME_UNREADABLE: Error =
    Error::Package("a defined name could not be read for reference repair");
/// "a rule formula could not be read for reference repair" (ruling D 1): a
/// conditional format's or a data validation's formula.
#[cfg(feature = "refs")]
pub(super) const RULE_UNREADABLE: Error =
    Error::Package("a rule formula could not be read for reference repair");
/// "an insertion or deletion removes a data table's input cell" ("Where
/// references are read").
#[cfg(feature = "refs")]
pub(super) const DATA_TABLE_INPUT: Error =
    Error::Package("an insertion or deletion removes a data table's input cell");

/// What a write with reference repair changed and what it left as written
/// (`specs/0055-reference-repair-rows-columns.md`, "The report", ruling C
/// 4). Counts only, never a name or a text. The Cargo features `rowcol`
/// and `refs`.
#[cfg(feature = "refs")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RepairReport {
    /// Formula texts the repair changed: cell, rule and data-validation
    /// formulas and defined names.
    pub formulas_changed: u64,
    /// References moved, grown or cut and written anew.
    pub references_changed: u64,
    /// References written as `#REF!`.
    pub references_removed: u64,
    /// Shared formula groups written unshared.
    pub groups_unshared: u64,
    /// Chart parts with at least one series formula naming the shifted
    /// sheet, left as written; counted by
    /// [`Package::write_to_reporting`] alone.
    pub chart_parts: u64,
    /// Pivot cache definitions whose `worksheetSource` names the shifted
    /// sheet, left as written; counted by [`Package::write_to_reporting`]
    /// alone.
    pub pivot_caches: u64,
    /// `x14` conditional formatting and data validation elements in the
    /// shifted sheet's `extLst`, left as written.
    pub extlst_rules: u64,
    /// References qualified with a sheet range in the formulas the repair
    /// read, left as written.
    pub sheet_range_references: u64,
}

/// The state of one worksheet pass with the repair on: the shift, the
/// shifted sheet's name, whether this worksheet is that sheet, the shared
/// groups the first read unshares, and the counts.
#[cfg(feature = "refs")]
pub(super) struct RepairPass<'a> {
    pub(super) shift: rule::Shift,
    pub(super) sheet: &'a str,
    pub(super) in_sheet: bool,
    pub(super) unshare: BTreeSet<u32>,
    pub(super) report: &'a mut RepairReport,
    /// Whether a formula text of this part changed.
    pub(super) changed: bool,
}

/// Without the feature `refs` there is no repair: a pass is never made.
#[cfg(not(feature = "refs"))]
#[allow(dead_code)]
pub(super) enum RepairPass<'a> {
    #[doc(hidden)]
    Never(std::convert::Infallible, std::marker::PhantomData<&'a ()>),
}

/// A formula's text as an `<f>` or a rule's formula element holds it.
pub(super) fn escaped_text(text: &str) -> Vec<u8> {
    escape(text).replace('\r', "&#13;").into_bytes()
}

/// A text the repair changed, as an element holds it: only `&`, `<` and `>`
/// escaped, so the quotes and apostrophes of a formula stay as the input
/// most likely wrote them.
pub(super) fn repaired_text(text: &str) -> Vec<u8> {
    quick_xml::escape::partial_escape(text)
        .replace('\r', "&#13;")
        .into_bytes()
}

#[cfg(feature = "refs")]
impl RepairPass<'_> {
    /// The rule on one text, counted: the new text, or `None` when it stays.
    fn text(&mut self, text: &str, unreadable: Error) -> Result<Option<String>, Error> {
        let repaired = rule::repair_counting(
            text,
            &self.shift,
            self.sheet,
            self.in_sheet,
            &mut self.report.sheet_range_references,
        )
        .map_err(|_| unreadable)?;
        match repaired {
            Repaired::Unchanged => Ok(None),
            Repaired::Changed {
                text,
                changed,
                removed,
            } => {
                self.report.formulas_changed += 1;
                self.report.references_changed += u64::from(changed);
                self.report.references_removed += u64::from(removed);
                self.changed = true;
                Ok(Some(text))
            }
        }
    }

    /// A cell's formula text through the rule.
    pub(super) fn cell(&mut self, text: &str) -> Result<Option<String>, Error> {
        self.text(text, CELL_UNREADABLE)
    }

    /// A conditional format's or data validation's formula: first moved by
    /// `reanchor` (rows, columns) when its first cell changes (ruling B 1),
    /// then through the rule.
    pub(super) fn rule(
        &mut self,
        text: &str,
        reanchor: Option<(i64, i64)>,
    ) -> Result<Option<String>, Error> {
        let Some((dr, dc)) = reanchor else {
            return self.text(text, RULE_UNREADABLE);
        };
        let moved = translated_formula(text, dr, dc)?;
        match self.text(&moved, RULE_UNREADABLE)? {
            Some(repaired) => Ok(Some(repaired)),
            None if moved != text => {
                self.report.formulas_changed += 1;
                self.changed = true;
                Ok(Some(moved))
            }
            None => Ok(None),
        }
    }

    /// A data table formula's start tag with its `r1` and `r2` through the
    /// rule as cell references; one the rule removes is refused.
    pub(super) fn data_table(&mut self, raw: &[u8], index: usize) -> Result<Vec<u8>, Error> {
        if attribute_value(raw, b"t", index)? != Some(b"dataTable") {
            return Ok(raw.to_vec());
        }
        let mut tag = raw.to_vec();
        for name in [b"r1".as_slice(), b"r2"] {
            let Some(value) = attribute_value(&tag, name, index)? else {
                continue;
            };
            let value = str::from_utf8(value)
                .map_err(|_| CELL_UNREADABLE)?
                .to_string();
            match rule::repair(&value, &self.shift, self.sheet, self.in_sheet) {
                Err(_) => return Err(CELL_UNREADABLE),
                Ok(Repaired::Unchanged) => {}
                Ok(Repaired::Changed { removed, .. }) if removed > 0 => {
                    return Err(DATA_TABLE_INPUT);
                }
                Ok(Repaired::Changed { text, changed, .. }) => {
                    self.report.references_changed += u64::from(changed);
                    self.changed = true;
                    tag = with_attribute(&tag, name, text.as_bytes(), index)?;
                }
            }
        }
        Ok(tag)
    }

    /// Whether the first read decided to unshare the group `si`.
    pub(super) fn unshares(&self, si: u32) -> bool {
        self.unshare.contains(&si)
    }

    /// Counts a group the pass writes unshared.
    pub(super) fn count_unshared(&mut self) {
        self.report.groups_unshared += 1;
    }

    /// Counts an `x14` conditional format or data validation of the shifted
    /// sheet, left as written (ruling C 4).
    pub(super) fn count_x14(&mut self, namespace: Option<&[u8]>, local: &[u8]) {
        if self.in_sheet
            && namespace == Some(X14)
            && (local == b"conditionalFormatting" || local == b"dataValidation")
        {
            self.report.extlst_rules += 1;
        }
    }

    /// The re-anchoring of a rule whose start tag `old` the shift wrote as
    /// `new` ([`reanchor`]), reading `sqref` from both.
    pub(super) fn reanchor(
        &self,
        moved: &AxisShift,
        old: &[u8],
        new: &[u8],
        index: usize,
    ) -> Result<Option<(i64, i64)>, Error> {
        match (
            attribute_value(old, b"sqref", index)?,
            attribute_value(new, b"sqref", index)?,
        ) {
            (Some(old), Some(new)) => reanchor(moved, old, new),
            _ => Ok(None),
        }
    }
}

/// The `x14` namespace of the `extLst` rule forms.
#[cfg(feature = "refs")]
const X14: &[u8] = b"http://schemas.microsoft.com/office/spreadsheetml/2009/9/main";

#[cfg(not(feature = "refs"))]
#[allow(clippy::unused_self)]
impl RepairPass<'_> {
    pub(super) fn cell(&mut self, _: &str) -> Result<Option<String>, Error> {
        let RepairPass::Never(never, _) = self;
        match *never {}
    }
    pub(super) fn rule(&mut self, _: &str, _: Option<(i64, i64)>) -> Result<Option<String>, Error> {
        let RepairPass::Never(never, _) = self;
        match *never {}
    }
    pub(super) fn data_table(&mut self, _: &[u8], _: usize) -> Result<Vec<u8>, Error> {
        let RepairPass::Never(never, _) = self;
        match *never {}
    }
    pub(super) fn unshares(&self, _: u32) -> bool {
        let RepairPass::Never(never, _) = self;
        match *never {}
    }
    pub(super) fn count_unshared(&mut self) {
        let RepairPass::Never(never, _) = self;
        match *never {}
    }
    pub(super) fn count_x14(&mut self, _: Option<&[u8]>, _: &[u8]) {
        let RepairPass::Never(never, _) = self;
        match *never {}
    }
    pub(super) fn reanchor(
        &self,
        _: &AxisShift,
        _: &[u8],
        _: &[u8],
        _: usize,
    ) -> Result<Option<(i64, i64)>, Error> {
        let RepairPass::Never(never, _) = self;
        match *never {}
    }
}

/// The repair's form of a shift recorded by the write.
#[cfg(feature = "refs")]
pub(super) fn rule_shift(shift: &AxisShift) -> rule::Shift {
    rule::Shift {
        axis: if shift.columns {
            Axis::Column
        } else {
            Axis::Row
        },
        at: shift.shift.at,
        count: shift.shift.count,
        insert: shift.shift.insert,
    }
}

/// The shift that moves nothing, for the repair-only pass over a worksheet
/// the edit does not shift: an insertion past the grid's last row.
#[cfg(feature = "refs")]
pub(super) fn identity_shift() -> AxisShift {
    AxisShift {
        shift: Shift {
            insert: true,
            at: GRID_ROWS + 1,
            count: 1,
            limit: GRID_ROWS,
        },
        columns: false,
    }
}

/// Where a cell goes under `moved`, `None` when it is deleted.
#[cfg(feature = "refs")]
fn moved_cell(moved: &AxisShift, cell: CellRef) -> Option<CellRef> {
    let to = moved.index(moved.of(cell))?;
    Some(moved.moved(cell, u32::try_from(to).ok()?))
}

/// The cell of the input whose image under `moved` is `cell`, on the axis:
/// the inverse of the shift for a cell that survives it (ruling B 1).
#[cfg(feature = "refs")]
pub(super) fn before_shift(moved: &AxisShift, cell: CellRef) -> CellRef {
    let j = moved.of(cell);
    let (k, n) = (moved.shift.at, moved.shift.count);
    let back = if moved.shift.insert {
        if j >= k.saturating_add(n) { j - n } else { j }
    } else if j >= k {
        j.saturating_add(n)
    } else {
        j
    };
    moved.moved(cell, back)
}

/// The re-anchoring a rule formula takes (ruling B 1): `None` when the first
/// cell of its old `sqref` goes where the new `sqref` begins, else the move
/// from the old first cell to the new one's cell before the shift.
#[cfg(feature = "refs")]
pub(super) fn reanchor(
    moved: &AxisShift,
    old: &[u8],
    new: &[u8],
) -> Result<Option<(i64, i64)>, Error> {
    let first = |list: &[u8]| -> Result<Option<CellRef>, Error> {
        match list
            .split(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'))
            .find(|range| !range.is_empty())
        {
            Some(range) => Ok(Some(shift_area(range)?.normalised().first)),
            None => Ok(None),
        }
    };
    let (Some(old), Some(new)) = (first(old)?, first(new)?) else {
        return Ok(None);
    };
    if moved_cell(moved, old) == Some(new) {
        return Ok(None);
    }
    let lead = before_shift(moved, new);
    Ok(Some((
        i64::from(lead.row) - i64::from(old.row),
        i64::from(lead.col) - i64::from(old.col),
    )))
}

/// The first read of a worksheet with the repair on (ruling C 3): the
/// shared groups whose members would not all agree, after the repair, with
/// the repaired master's text moved by each member's new offset
/// ("Shared formulas"). Those are written unshared.
#[cfg(feature = "refs")]
pub(super) fn shared_groups(
    input: impl Read,
    index: usize,
    moved: &AxisShift,
    pass: &RepairPass<'_>,
) -> Result<BTreeSet<u32>, Error> {
    let mut stream = Stream::new(input, index)?;
    let mut scope = Scope::new(index);
    let mut depth = 0usize;
    let mut data: Option<usize> = None;
    let mut cell: Option<(usize, CellRef)> = None;
    let mut masters: BTreeMap<u32, (CellRef, String)> = BTreeMap::new();
    let mut members: BTreeMap<u32, Vec<(CellRef, String)>> = BTreeMap::new();
    while let Some(token) = stream.next()? {
        match token.event {
            Event::Start(ref start) | Event::Empty(ref start) => {
                let empty = matches!(token.event, Event::Empty(_));
                depth += 1;
                scope.start(start)?;
                let (namespace, local) = scope.resolve_element(start.name())?;
                let ours = is_main(namespace);
                if depth == 2 && ours && local == b"sheetData" && !empty && data.is_none() {
                    data = Some(depth);
                } else if data.is_some_and(|at| depth == at + 2) && ours && local == b"c" {
                    let tag = cell_tag(start, &scope, index)?;
                    if let (Some(reference), false) = (tag.reference, empty) {
                        cell = Some((depth, reference));
                    }
                } else if let Some((at, reference)) = cell
                    && depth == at + 1
                    && ours
                    && local == b"f"
                    && let Some((si, master)) = shared_index(token.raw, index)?
                {
                    let text = if empty {
                        scope.end();
                        String::new()
                    } else {
                        formula_body(&mut stream, &mut scope, index)?.2
                    };
                    depth -= 1;
                    if master {
                        masters.insert(si, (reference, text));
                    } else {
                        members.entry(si).or_default().push((reference, text));
                    }
                    continue;
                }
                if empty {
                    scope.end();
                    depth -= 1;
                }
            }
            Event::End(_) => {
                if cell.is_some_and(|(at, _)| at == depth) {
                    cell = None;
                } else if data == Some(depth) {
                    data = None;
                }
                scope.end();
                depth -= 1;
            }
            _ => {}
        }
    }
    let repaired = |text: &str| -> Option<String> {
        match rule::repair(text, &pass.shift, pass.sheet, pass.in_sheet) {
            Ok(Repaired::Unchanged) => Some(text.to_string()),
            Ok(Repaired::Changed { text, .. }) => Some(text),
            Err(_) => None,
        }
    };
    let offset = |from: CellRef, to: CellRef| {
        (
            i64::from(to.row) - i64::from(from.row),
            i64::from(to.col) - i64::from(from.col),
        )
    };
    let mut unshare = BTreeSet::new();
    for (si, (master, text)) in &masters {
        let Some(master_to) = moved_cell(moved, *master) else {
            // A deleted master: the shift's own unshare takes the group.
            continue;
        };
        let Some(new_master) = repaired(text) else {
            // Unreadable: the pass that writes the master refuses it.
            continue;
        };
        let agrees = |(cell, own): &(CellRef, String)| -> bool {
            let Some(cell_to) = moved_cell(moved, *cell) else {
                return true;
            };
            let before = if own.is_empty() {
                let (dr, dc) = offset(*master, *cell);
                match translated_formula(text, dr, dc) {
                    Ok(before) => before,
                    Err(_) => return false,
                }
            } else {
                own.clone()
            };
            let Some(after) = repaired(&before) else {
                return false;
            };
            let (dr, dc) = offset(master_to, cell_to);
            translated_formula(&new_master, dr, dc).is_ok_and(|expected| expected == after)
        };
        if !members.get(si).is_none_or(|list| list.iter().all(agrees)) {
            unshare.insert(*si);
        }
    }
    Ok(unshare)
}

#[cfg(all(test, feature = "refs"))]
mod tests {
    use super::*;

    fn rows(insert: bool, at: u32, count: u32) -> AxisShift {
        AxisShift {
            shift: Shift {
                insert,
                at,
                count,
                limit: GRID_ROWS,
            },
            columns: false,
        }
    }

    fn cell(row: u32, col: u32) -> CellRef {
        CellRef { row, col }
    }

    #[test]
    fn the_cell_before_the_shift_is_the_inverse_of_the_move() {
        // Two rows deleted at 5: row 5 after it was row 7.
        assert_eq!(before_shift(&rows(false, 5, 2), cell(5, 1)), cell(7, 1));
        assert_eq!(before_shift(&rows(false, 5, 2), cell(4, 1)), cell(4, 1));
        // Two inserted at 5: row 7 after it was row 5.
        assert_eq!(before_shift(&rows(true, 5, 2), cell(7, 1)), cell(5, 1));
        assert_eq!(before_shift(&rows(true, 5, 2), cell(4, 1)), cell(4, 1));
    }

    #[test]
    fn a_rule_is_re_anchored_only_when_its_first_cell_does_not_lead() {
        let delete = rows(false, 5, 1);
        // A5:A10 loses A5: the new first cell A5 was A6, one row down.
        assert_eq!(
            reanchor(&delete, b"A5:A10", b"A5:A9").unwrap(),
            Some((1, 0))
        );
        // A6:A10 moves whole: no re-anchoring.
        assert_eq!(reanchor(&delete, b"A6:A10", b"A5:A9").unwrap(), None);
        // The first range goes and a later one leads: C5 was C5, B5 was B5.
        assert_eq!(reanchor(&delete, b"B5 C7", b"C6").unwrap(), Some((2, 1)));
        // Nothing before the point.
        assert_eq!(reanchor(&delete, b"A1:A3", b"A1:A3").unwrap(), None);
    }

    #[test]
    fn the_identity_shift_moves_nothing() {
        let same = identity_shift();
        assert_eq!(same.index(1), Some(1));
        assert_eq!(same.index(GRID_ROWS), Some(u64::from(GRID_ROWS)));
        assert!(!same.reaches(GRID_ROWS));
    }
}

/// The chart part content type whose series formulas the report reads.
#[cfg(feature = "refs")]
const CHART_TYPE: &[u8] = b"application/vnd.openxmlformats-officedocument.drawingml.chart+xml";
/// The pivot cache definition content type whose source the report reads.
#[cfg(feature = "refs")]
const PIVOT_CACHE_TYPE: &[u8] =
    b"application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheDefinition+xml";
/// The namespace of a chart part's `c:f`.
#[cfg(feature = "refs")]
const CHART_NS: &[u8] = b"http://schemas.openxmlformats.org/drawingml/2006/chart";

#[cfg(feature = "refs")]
impl Parts<'_> {
    /// Refuses a write with the repair on that holds more than the one
    /// shift (ruling C 1 and C 2, at the write).
    pub(super) fn repair_alone(&self) -> Result<(), Error> {
        if self.edits.repair
            && !self.edits.shifts.is_empty()
            && (self.edits.shifts.len() > 1 || !self.edits.nothing_but_shifts())
        {
            return Err(REPAIR_ALONE);
        }
        Ok(())
    }

    /// The shifted sheet's name, as the workbook part holds it.
    fn shifted_name(&mut self, part: &[u8]) -> Result<String, Error> {
        self.workbook()?
            .sheets
            .iter()
            .find(|sheet| sheet.part == part)
            .map(|sheet| sheet.name.clone())
            .ok_or(NO_SUCH_PART)
    }

    /// The shifted worksheet's pass, with the repair when it is on: the
    /// pass's output and whether the repair changed a formula text.
    pub(super) fn shift_part(
        &mut self,
        index: usize,
        shift: &AxisShift,
        part: &[u8],
    ) -> Result<((TempFile, Replacement, bool), bool), Error> {
        if !self.edits.repair {
            return Ok((shift_worksheet(self.archive, index, shift, None)?, false));
        }
        let sheet = self.shifted_name(part)?;
        let mut report = std::mem::take(&mut self.edits.report);
        let mut pass = RepairPass {
            shift: rule_shift(shift),
            sheet: &sheet,
            in_sheet: true,
            unshare: BTreeSet::new(),
            report: &mut report,
            changed: false,
        };
        pass.unshare = shared_groups(self.archive.read(index)?, index, shift, &pass)?;
        let written = shift_worksheet(self.archive, index, shift, Some(&mut pass))?;
        let changed = pass.changed;
        self.edits.report = report;
        Ok((written, changed))
    }

    /// The repair beyond the shifted sheet (ruling C 3): every other
    /// worksheet through the repair-only pass, its entry replaced only when
    /// a formula text changed, and the defined names' new texts, returned
    /// for the workbook part's rewrite. With [`Package::write_to_reporting`],
    /// the chart parts and pivot caches left as written are counted too.
    /// Sets `changed` when any text changed.
    pub(super) fn repair_beyond(
        &mut self,
        edits: &mut Edits,
        temporaries: &mut Vec<TempFile>,
        changed: &mut bool,
    ) -> Result<Vec<(usize, String)>, Error> {
        if !self.edits.repair {
            return Ok(Vec::new());
        }
        let Some((part, shift)) = self.edits.shifts.first().cloned() else {
            return Ok(Vec::new());
        };
        let sheet = self.shifted_name(&part)?;
        let rule = rule_shift(&shift);
        let identity = identity_shift();
        let others: Vec<Vec<u8>> = self
            .workbook()?
            .sheets
            .iter()
            .filter(|other| other.kind == SheetKind::Worksheet && other.part != part)
            .map(|other| other.part.clone())
            .collect();
        let book = self.workbook()?.part.clone();
        let names = match self.archive.index_of(&book) {
            Some(index) => name_texts(self.archive.read(index)?, index)?,
            None => Vec::new(),
        };
        let mut report = std::mem::take(&mut self.edits.report);
        for other in others {
            let Some(index) = self.archive.index_of(&other) else {
                continue;
            };
            let mut pass = RepairPass {
                shift: rule,
                sheet: &sheet,
                in_sheet: false,
                unshare: BTreeSet::new(),
                report: &mut report,
                changed: false,
            };
            pass.unshare = shared_groups(self.archive.read(index)?, index, &identity, &pass)?;
            let (temp, replacement, _) =
                shift_worksheet(self.archive, index, &identity, Some(&mut pass))?;
            if pass.changed {
                *changed = true;
                temporaries.push(temp);
                edits.replace(index, replacement);
            }
        }
        let mut repaired = Vec::new();
        for (ordinal, text) in names.iter().enumerate() {
            match rule::repair_counting(
                text,
                &rule,
                &sheet,
                false,
                &mut report.sheet_range_references,
            ) {
                Err(_) => return Err(NAME_UNREADABLE),
                Ok(Repaired::Unchanged) => {}
                Ok(Repaired::Changed {
                    text,
                    changed: moved,
                    removed,
                }) => {
                    report.formulas_changed += 1;
                    report.references_changed += u64::from(moved);
                    report.references_removed += u64::from(removed);
                    repaired.push((ordinal, text));
                }
            }
        }
        *changed |= !repaired.is_empty();
        if self.edits.reporting {
            let (charts, pivots) = self.left_as_written(&sheet)?;
            report.chart_parts += charts;
            report.pivot_caches += pivots;
        }
        self.edits.report = report;
        Ok(repaired)
    }

    /// The chart parts with a series formula naming `sheet` (one the lexer
    /// cannot read counts), and the pivot cache definitions whose
    /// `worksheetSource` names it (ruling C 4).
    fn left_as_written(&mut self, sheet: &str) -> Result<(u64, u64), Error> {
        let mut parts: Vec<(Vec<u8>, bool)> = Vec::new();
        for item in self.content_types()?.overrides() {
            let chart = item.content_type == CHART_TYPE;
            if chart || item.content_type == PIVOT_CACHE_TYPE {
                let name = item.part_name.strip_prefix(b"/").unwrap_or(&item.part_name);
                parts.push((name.to_vec(), chart));
            }
        }
        let (mut charts, mut pivots) = (0u64, 0u64);
        for (name, chart) in parts {
            let Some(index) = self.archive.index_of(&name) else {
                continue;
            };
            if part_names_sheet(self.archive.read(index)?, index, sheet, chart)? {
                if chart {
                    charts += 1;
                } else {
                    pivots += 1;
                }
            }
        }
        Ok((charts, pivots))
    }
}

/// Whether a chart part's `c:f` (`chart`) or a pivot cache definition's
/// `worksheetSource` names `sheet`.
#[cfg(feature = "refs")]
fn part_names_sheet(
    input: impl Read,
    index: usize,
    sheet: &str,
    chart: bool,
) -> Result<bool, Error> {
    let mut stream = Stream::new(input, index)?;
    let mut scope = Scope::new(index);
    while let Some(token) = stream.next()? {
        match token.event {
            Event::Start(ref start) | Event::Empty(ref start) => {
                let empty = matches!(token.event, Event::Empty(_));
                scope.start(start)?;
                let (namespace, local) = scope.resolve_element(start.name())?;
                if chart && namespace == Some(CHART_NS) && local == b"f" && !empty {
                    let text = crate::cells::text_of(&mut stream, &mut scope, index)?;
                    if rule::names_sheet_in(&text, sheet).unwrap_or(true) {
                        return Ok(true);
                    }
                    continue;
                }
                if !chart
                    && is_main(namespace)
                    && local == b"worksheetSource"
                    && let Some(value) = written_attribute(start, b"sheet", index)?
                {
                    let value = String::from_utf8_lossy(&value);
                    let value =
                        quick_xml::escape::unescape(&value).map_err(|_| Error::Xml(index))?;
                    if value.eq_ignore_ascii_case(sheet) {
                        return Ok(true);
                    }
                }
                if empty {
                    scope.end();
                }
            }
            Event::End(_) => scope.end(),
            _ => {}
        }
    }
    Ok(false)
}

#[cfg(not(feature = "refs"))]
impl Parts<'_> {
    /// The shifted worksheet's pass; without the feature `refs` there is no
    /// repair.
    pub(super) fn shift_part(
        &mut self,
        index: usize,
        shift: &AxisShift,
        _: &[u8],
    ) -> Result<((TempFile, Replacement, bool), bool), Error> {
        Ok((shift_worksheet(self.archive, index, shift, None)?, false))
    }
}

/// The texts of the `<definedName>` elements of the workbook root's
/// `<definedNames>`, in document order: what the workbook pass's ordinals
/// count. Read only with the repair on, so a write without it reads the
/// workbook part as before.
#[cfg(feature = "refs")]
fn name_texts(input: impl Read, index: usize) -> Result<Vec<String>, Error> {
    let mut stream = Stream::new(input, index)?;
    let mut scope = Scope::new(index);
    let mut depth = 0usize;
    let mut in_names = false;
    let mut texts = Vec::new();
    while let Some(token) = stream.next()? {
        match token.event {
            Event::Start(ref start) | Event::Empty(ref start) => {
                let empty = matches!(token.event, Event::Empty(_));
                depth += 1;
                scope.start(start)?;
                let (namespace, local) = scope.resolve_element(start.name())?;
                let ours = is_main(namespace);
                if depth == 2 && ours && local == b"definedNames" && !empty {
                    in_names = true;
                } else if depth == 3 && in_names && ours && local == b"definedName" {
                    if empty {
                        texts.push(String::new());
                    } else {
                        texts.push(
                            crate::cells::text_of(&mut stream, &mut scope, index)
                                .map_err(|_| NAME_UNREADABLE)?,
                        );
                        depth -= 1;
                        continue;
                    }
                }
                if empty {
                    scope.end();
                    depth -= 1;
                }
            }
            Event::End(_) => {
                if depth == 2 {
                    in_names = false;
                }
                scope.end();
                depth -= 1;
            }
            _ => {}
        }
    }
    Ok(texts)
}
