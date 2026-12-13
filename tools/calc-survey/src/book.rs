//! One workbook's counts: every worksheet's formula cells, read through
//! emend's cell reader, each text read by `analyse`, each cell put under one
//! plan key (`RULES` in `main` states each rule).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek};

use emend::cells::{CellKind, Formula, FormulaKind};
use emend::package::{Package, SheetKind};

use crate::analyse::{self, Context, Counts, Facts, Flags, add};

/// The cached value's class.
pub(crate) fn cached_key(kind: CellKind, value: Option<&str>) -> &'static str {
    let Some(value) = value else {
        return "cached.none";
    };
    match kind {
        CellKind::SharedString | CellKind::InlineString | CellKind::FormulaString => "cached.text",
        _ if value.is_empty() => "cached.empty",
        CellKind::Number => "cached.number",
        CellKind::Boolean => "cached.boolean",
        CellKind::Error => "cached.error",
        CellKind::Date => "cached.date",
    }
}

/// What kind of formula cell, for the plan.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Plain,
    Array,
    DataTable,
    Member,
}

/// What the survey reads of one formula cell before its plan key: a shared
/// formula's member (its `si`), an empty text, or a text with its shape and
/// facts. The survey and the comparison (`compare`) both take a cell's plan
/// through this and [`plan_key`], so they put the same cells under
/// `plan.part2`.
pub(crate) enum Step {
    /// A shared formula's member, by its master's `si`.
    Member(u32),
    /// A formula whose text is empty.
    EmptyText,
    /// A formula text, its shape and what `analyse` read of it.
    Text(Shape, Facts),
}

/// The step of one formula cell.
pub(crate) fn step(formula: &Formula, ctx: &Context<'_>) -> Step {
    let shape = match formula.kind {
        FormulaKind::Normal | FormulaKind::Shared { master: true, .. } => Shape::Plain,
        FormulaKind::Shared {
            index,
            master: false,
        } => return Step::Member(index),
        FormulaKind::Array => Shape::Array,
        FormulaKind::DataTable => Shape::DataTable,
    };
    if formula.text.is_empty() {
        return Step::EmptyText;
    }
    Step::Text(shape, analyse::analyse(&formula.text, ctx))
}

/// The one plan key a formula cell is counted under.
pub(crate) fn plan_key(flags: Option<Flags>, shape: Shape, cached: &str) -> &'static str {
    let Some(f) = flags else {
        return "plan.kept.member_without_master";
    };
    if f.unlexed {
        "plan.kept.unlexed"
    } else if cached == "cached.none" {
        "plan.kept.no_cached"
    } else if shape == Shape::Array {
        "plan.kept.array"
    } else if shape == Shape::DataTable {
        "plan.kept.data_table"
    } else if f.other_workbook {
        "plan.kept.other_workbook"
    } else if f.other_function {
        "plan.kept.other_function"
    } else if f.volatile {
        "plan.kept.volatile"
    } else if f.other_token {
        "plan.kept.unread_token"
    } else if f.deleted_sheet {
        "plan.kept.deleted_sheet"
    } else if f.unresolved_name {
        "plan.kept.unresolved_name"
    } else if shape == Shape::Member || f.defined_name || f.table {
        "plan.part5"
    } else if f.listed_function {
        "plan.part3_4"
    } else {
        "plan.part2"
    }
}

fn max(counts: &mut Counts, key: &str, n: u64) {
    let entry = counts.entry(key.to_string()).or_insert(0);
    *entry = (*entry).max(n);
}

/// The holds keys of one formula text.
fn holds(counts: &mut Counts, f: &Flags) {
    let pairs = [
        (!f.function && !f.unlexed, "holds.no_function"),
        (f.listed_function, "holds.listed_function"),
        (f.other_function, "holds.other_function"),
        (f.name, "holds.name"),
        (f.defined_name, "holds.defined_name"),
        (f.unresolved_name, "holds.unresolved_name"),
        (f.table, "holds.table"),
        (f.other_sheet, "holds.other_sheet"),
        (f.own_sheet_qualified, "holds.own_sheet_qualified"),
        (f.deleted_sheet, "holds.deleted_sheet"),
        (f.other_workbook, "holds.other_workbook"),
        (f.volatile, "holds.volatile"),
        (f.unlexed, "holds.unlexed"),
        (f.other_token, "holds.unread_token"),
    ];
    for (on, key) in pairs {
        if on {
            add(counts, key, 1);
        }
    }
}

/// The counts of one workbook. Any refusal of emend's makes the whole
/// workbook unreadable; nothing of the refusal is kept.
pub fn survey<R: Read + Seek + 'static>(reader: R) -> Result<Counts, ()> {
    let mut package = Package::open(reader).map_err(|_| ())?;
    let workbook = package.workbook().map_err(|_| ())?.clone();
    let defined: BTreeSet<String> = workbook
        .defined_names()
        .iter()
        .map(|d| d.name.to_ascii_uppercase())
        .collect();
    let mut counts = Counts::new();
    for sheet in workbook
        .sheets
        .iter()
        .filter(|s| s.kind == SheetKind::Worksheet)
    {
        add(&mut counts, "sheet.worksheets", 1);
        let own = sheet.name.to_ascii_uppercase();
        let ctx = Context {
            own_sheet: &own,
            defined: &defined,
        };
        // Masters' holds by si, and members' (si, cached key), resolved
        // after the sheet is read.
        let mut masters: BTreeMap<u32, Flags> = BTreeMap::new();
        let mut members: Vec<(u32, &'static str)> = Vec::new();
        let cells = package.cells(&sheet.part).map_err(|_| ())?;
        for cell in cells {
            let cell = cell.map_err(|_| ())?;
            let Some(formula) = &cell.formula else {
                continue;
            };
            add(&mut counts, "formula.cells", 1);
            let cached = cached_key(cell.kind, cell.value.as_deref());
            add(&mut counts, cached, 1);
            add(
                &mut counts,
                match formula.kind {
                    FormulaKind::Normal => "formula.normal",
                    FormulaKind::Shared { master: true, .. } => "formula.shared_master",
                    FormulaKind::Shared { master: false, .. } => "formula.shared_member",
                    FormulaKind::Array => "formula.array",
                    FormulaKind::DataTable => "formula.data_table",
                },
                1,
            );
            let (shape, facts) = match step(formula, &ctx) {
                Step::Member(index) => {
                    members.push((index, cached));
                    continue;
                }
                Step::EmptyText => {
                    add(&mut counts, "formula.empty_text", 1);
                    add(&mut counts, "plan.kept.unlexed", 1);
                    continue;
                }
                Step::Text(shape, facts) => (shape, facts),
            };
            add(&mut counts, "formula.texts", 1);
            holds(&mut counts, &facts.flags);
            for (key, n) in &facts.counts {
                add(&mut counts, key, *n);
            }
            if !facts.flags.unlexed {
                add(&mut counts, analyse::depth_band(facts.depth), 1);
                max(&mut counts, "max.depth", facts.depth);
                if let Some(a) = facts.max_args {
                    max(&mut counts, "max.args", a);
                }
                add(&mut counts, "refs.total", facts.refs);
                add(&mut counts, analyse::refs_band(facts.refs), 1);
                max(&mut counts, "max.refs", facts.refs);
                add(&mut counts, analyse::area_band(facts.max_area), 1);
                if let Some(a) = facts.max_area {
                    max(&mut counts, "max.area", a);
                }
            }
            if let FormulaKind::Shared {
                index,
                master: true,
            } = formula.kind
            {
                masters.insert(index, facts.flags);
            }
            add(&mut counts, plan_key(Some(facts.flags), shape, cached), 1);
        }
        for (index, cached) in members {
            let flags = masters.get(&index).copied();
            add(&mut counts, plan_key(flags, Shape::Member, cached), 1);
        }
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    use zip::write::SimpleFileOptions;

    /// A fictional workbook: one worksheet named Home holding `cells` (the
    /// `<c>` elements of row 1, written as given), and the defined name
    /// Rate.
    fn book(cells: &str) -> Cursor<Vec<u8>> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts = SimpleFileOptions::default();
        let parts: [(&str, String); 5] = [
            (
                "[Content_Types].xml",
                r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#.to_string(),
            ),
            (
                "_rels/.rels",
                r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#.to_string(),
            ),
            (
                "xl/workbook.xml",
                r#"<?xml version="1.0" encoding="UTF-8"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Home" sheetId="1" r:id="rId1"/></sheets><definedNames><definedName name="Rate">Home!$A$1</definedName></definedNames></workbook>"#.to_string(),
            ),
            (
                "xl/_rels/workbook.xml.rels",
                r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#.to_string(),
            ),
            (
                "xl/worksheets/sheet1.xml",
                format!(
                    r#"<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1">{cells}</row></sheetData></worksheet>"#
                ),
            ),
        ];
        for (name, data) in parts {
            zip.start_file(name, opts).expect("start");
            zip.write_all(data.as_bytes()).expect("write");
        }
        let mut cursor = zip.finish().expect("finish");
        cursor.set_position(0);
        cursor
    }

    fn counts(cells: &str) -> Counts {
        survey(book(cells)).expect("the fictional workbook reads")
    }

    fn n(c: &Counts, key: &str) -> u64 {
        c.get(key).copied().unwrap_or(0)
    }

    #[test]
    fn operators_alone_with_a_number_cached_is_part_2() {
        let c = counts(r#"<c r="A1"><v>1</v></c><c r="B1"><f>A1*2+1</f><v>3</v></c>"#);
        assert_eq!(n(&c, "formula.cells"), 1);
        assert_eq!(n(&c, "formula.texts"), 1);
        assert_eq!(n(&c, "holds.no_function"), 1);
        assert_eq!(n(&c, "cached.number"), 1);
        assert_eq!(n(&c, "plan.part2"), 1);
    }

    #[test]
    fn a_listed_function_with_a_text_cached_is_part_3_4() {
        let c = counts(r#"<c r="A1" t="str"><f>CONCATENATE("a","b")</f><v>ab</v></c>"#);
        assert_eq!(n(&c, "holds.listed_function"), 1);
        assert_eq!(n(&c, "function.CONCATENATE"), 1);
        assert_eq!(n(&c, "cached.text"), 1);
        assert_eq!(n(&c, "plan.part3_4"), 1);
    }

    #[test]
    fn a_name_outside_the_list_is_kept_counted_as_other_and_never_printed() {
        let c = counts(r#"<c r="A1"><f>MYSECRETMACRO(1)</f><v>2</v></c>"#);
        assert_eq!(n(&c, "holds.other_function"), 1);
        assert_eq!(n(&c, "function.other"), 1);
        assert_eq!(n(&c, "plan.kept.other_function"), 1);
        let mut out = Vec::new();
        crate::print(&[("000000000001".to_string(), Ok(c))], 0, &mut out);
        let out = String::from_utf8(out).expect("utf-8");
        assert!(!out.to_ascii_uppercase().contains("MYSECRETMACRO"));
        assert!(out.contains("000000000001\tfunction.other\t1\n"));
    }

    #[test]
    fn a_defined_name_and_a_table_reference_are_part_5() {
        let c = counts(
            r#"<c r="A1"><f>Rate*2</f><v>2</v></c><c r="B1"><f>SUM(Sales[Total])</f><v>5</v></c>"#,
        );
        assert_eq!(n(&c, "holds.defined_name"), 1);
        assert_eq!(n(&c, "name.defined"), 1);
        assert_eq!(n(&c, "holds.table"), 1);
        assert_eq!(n(&c, "plan.part5"), 2);
    }

    #[test]
    fn an_unresolved_name_is_kept() {
        let c = counts(r#"<c r="A1"><f>Nowhere+1</f><v>2</v></c>"#);
        assert_eq!(n(&c, "holds.unresolved_name"), 1);
        assert_eq!(n(&c, "plan.kept.unresolved_name"), 1);
    }

    #[test]
    fn another_sheet_is_counted_and_compared_and_another_workbook_kept() {
        let c = counts(
            r#"<c r="A1"><f>Data!A1+Home!B1</f><v>1</v></c><c r="B1"><f>[1]Ext!A1</f><v>1</v></c>"#,
        );
        assert_eq!(n(&c, "holds.other_sheet"), 1);
        assert_eq!(n(&c, "holds.own_sheet_qualified"), 1);
        assert_eq!(n(&c, "holds.other_workbook"), 1);
        assert_eq!(n(&c, "plan.part2"), 1);
        assert_eq!(n(&c, "plan.kept.other_workbook"), 1);
    }

    #[test]
    fn an_array_formula_with_a_boolean_cached_is_kept() {
        let c = counts(r#"<c r="A1" t="b"><f t="array" ref="A1">AND(B1:B2)</f><v>1</v></c>"#);
        assert_eq!(n(&c, "formula.array"), 1);
        assert_eq!(n(&c, "cached.boolean"), 1);
        assert_eq!(n(&c, "plan.kept.array"), 1);
    }

    #[test]
    fn shared_members_take_their_masters_holds() {
        let c = counts(
            r#"<c r="A1"><f t="shared" ref="A1:C1" si="0">ROUND(D1,0)</f><v>1</v></c><c r="B1"><f t="shared" si="0"/><v>2</v></c><c r="C1" t="e"><f t="shared" si="0"/><v>#DIV/0!</v></c><c r="D1"><f t="shared" si="7"/><v>2</v></c>"#,
        );
        assert_eq!(n(&c, "formula.cells"), 4);
        assert_eq!(n(&c, "formula.texts"), 1);
        assert_eq!(n(&c, "formula.shared_master"), 1);
        assert_eq!(n(&c, "formula.shared_member"), 3);
        assert_eq!(n(&c, "function.ROUND"), 1);
        assert_eq!(n(&c, "cached.error"), 1);
        assert_eq!(n(&c, "plan.part3_4"), 1);
        assert_eq!(n(&c, "plan.part5"), 2);
        assert_eq!(n(&c, "plan.kept.member_without_master"), 1);
    }

    #[test]
    fn no_cached_value_and_a_volatile_function_are_kept() {
        let c = counts(r#"<c r="A1"><f>1+1</f></c><c r="B1"><f>TODAY()</f><v>46000</v></c>"#);
        assert_eq!(n(&c, "cached.none"), 1);
        assert_eq!(n(&c, "plan.kept.no_cached"), 1);
        assert_eq!(n(&c, "holds.volatile"), 1);
        assert_eq!(n(&c, "volatile.TODAY"), 1);
        assert_eq!(n(&c, "plan.kept.volatile"), 1);
    }

    #[test]
    fn an_unlexed_text_is_kept() {
        let c = counts(r#"<c r="A1"><f>"open</f><v>1</v></c>"#);
        assert_eq!(n(&c, "holds.unlexed"), 1);
        assert_eq!(n(&c, "plan.kept.unlexed"), 1);
    }

    #[test]
    fn the_bands_and_maxima_are_counted() {
        let c = counts(r#"<c r="A1"><f>SUM(B:B)+IF(1,2,3)</f><v>1</v></c>"#);
        assert_eq!(n(&c, "depth.1"), 1);
        assert_eq!(n(&c, "max.depth"), 1);
        assert_eq!(n(&c, "max.args"), 3);
        assert_eq!(n(&c, "refcount.1"), 1);
        assert_eq!(n(&c, "area.1000001_plus"), 1);
        assert_eq!(n(&c, "max.area"), 1_048_576);
    }

    #[test]
    fn every_formula_cell_is_planned_once() {
        let c = counts(
            r#"<c r="A1"><f>1</f><v>1</v></c><c r="B1"><f>X(</f></c><c r="C1"><f t="shared" si="3"/><v>1</v></c>"#,
        );
        let planned: u64 = c
            .iter()
            .filter(|(k, _)| k.starts_with("plan."))
            .map(|(_, v)| *v)
            .sum();
        assert_eq!(planned, n(&c, "formula.cells"));
    }

    #[test]
    fn a_package_that_is_not_a_workbook_is_unreadable() {
        assert!(survey(Cursor::new(b"not a zip".to_vec())).is_err());
    }
}
