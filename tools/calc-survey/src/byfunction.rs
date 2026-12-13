//! The count by producer and function (`specs/0063`, "The count by
//! producer (P1)"): for each listed function, the formula cells that call
//! it, by plan key and by the workbook's producer; and the formula cells
//! whose functions are all in the first set and that hold no name and no
//! table reference, by plan key and producer.
//!
//! A formula cell calls a function when its text, or for a shared
//! formula's member its master's text, holds a call of it; a cell is
//! counted once per function it calls, however many times it calls it.
//! A member whose master is not found calls no function here. The plan
//! key is the survey's (`book::plan_key`), so `plan.` keys here sum to
//! the survey's over the cells that call a listed function.
//!
//! Keys of one workbook:
//! - `producer.<excel|other|absent>`, once ([`compare::producer`]);
//! - `formula.cells`, every formula cell;
//! - `fn.<producer>.cells.<NAME>` and `fn.<producer>.<plan>.<NAME>`,
//!   `<plan>` the plan key without its `plan.` prefix and with its other
//!   dots written `_` (`kept_volatile`), so the name, which may hold a
//!   dot, is the key's last part;
//! - `first_set.<producer>.cells` and `first_set.<producer>.<plan>`: the
//!   cells that call at least one function, every one of them in
//!   [`FIRST_SET`], and hold no other function, no name (defined or not)
//!   and no table reference.
//!
//! The printout (`main::print_functions`) adds, from the totals, per
//! producer the count of the 52 functions of the corpus ([`FIRST_SET`]
//! and [`PART_4`], `specs/0063`) that no cell of that producer calls, and
//! the names of the functions the cells of Excel-written workbooks call.
//! Names of listed functions are allowed output (the survey's rule).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek};

use emend::cells::FormulaKind;
use emend::package::{Package, SheetKind};

use crate::analyse::{Context, Counts, Flags, add};
use crate::book::{self, Shape, Step};
use crate::compare;

/// The first set of functions, part 3 (`specs/0063`, "The first set").
pub const FIRST_SET: [&str; 33] = [
    "IF",
    "IFERROR",
    "AND",
    "NOT",
    "TRUE",
    "FALSE",
    "NA",
    "ISNUMBER",
    "CHOOSE",
    "ABS",
    "MOD",
    "ROUND",
    "SUM",
    "AVERAGE",
    "MIN",
    "MAX",
    "COUNTA",
    "LARGE",
    "RANK",
    "SUBTOTAL",
    "SUMPRODUCT",
    "SUMIF",
    "SUMIFS",
    "COUNTIF",
    "COUNTIFS",
    "AVERAGEIF",
    "INDEX",
    "MATCH",
    "VLOOKUP",
    "ROW",
    "ROWS",
    "COLUMN",
    "OFFSET",
];

/// The other 19 functions the corpus uses, part 4 (`specs/0063`, "The
/// first set"). With [`FIRST_SET`], the 52 listed functions of
/// `records/logs/m10p1-p2/survey.txt`.
pub const PART_4: [&str; 19] = [
    "DATE",
    "DATEVALUE",
    "DAY",
    "EDATE",
    "EOMONTH",
    "MONTH",
    "NETWORKDAYS",
    "TODAY",
    "WEEKDAY",
    "YEAR",
    "LEFT",
    "LEN",
    "LOWER",
    "TEXT",
    "TRIM",
    "UPPER",
    "VALUE",
    "PMT",
    "SLOPE",
];

/// The 52 functions of the corpus, in [`FIRST_SET`] then [`PART_4`] order.
pub fn corpus_functions() -> impl Iterator<Item = &'static str> {
    FIRST_SET.iter().chain(PART_4.iter()).copied()
}

/// The producers, in the order they are printed.
pub const PRODUCERS: [&str; 3] = ["excel", "other", "absent"];

/// What a formula text holds for this count: its listed functions and
/// whether it is a first-set cell's text or a second-set cell's text.
#[derive(Clone, Default)]
pub(crate) struct Holds {
    pub(crate) functions: BTreeSet<String>,
    pub(crate) first_set: bool,
    /// At least one function, all among the 52, one of them in [`PART_4`],
    /// no other function, no name and no table reference (`specs/0064`,
    /// "The comparison and the size (P3)"); never with `first_set`.
    pub(crate) second_set: bool,
    /// A name or a table reference, and every function, if any, among the
    /// 52 (`specs/0065` ruling D 6); never with the others.
    pub(crate) third_set: bool,
}

/// The listed functions of a text's counts, and whether it is a first-set
/// text: at least one function, all in [`FIRST_SET`], no other function,
/// no name and no table reference.
pub(crate) fn holds(counts: &Counts, flags: &Flags) -> Holds {
    let functions: BTreeSet<String> = counts
        .keys()
        .filter_map(|k| k.strip_prefix("function."))
        .filter(|name| *name != "other" && *name != "prefixed")
        .map(str::to_string)
        .collect();
    let plain = !flags.unlexed
        && !functions.is_empty()
        && !flags.other_function
        && !flags.name
        && !flags.table;
    let first_set = plain && functions.iter().all(|f| FIRST_SET.contains(&f.as_str()));
    let second_set = plain
        && functions.iter().all(|f| corpus_functions().any(|g| g == f))
        && functions.iter().any(|f| PART_4.contains(&f.as_str()));
    let third_set = !flags.unlexed
        && !flags.other_function
        && (flags.name || flags.table)
        && functions.iter().all(|f| corpus_functions().any(|g| g == f));
    Holds {
        functions,
        first_set,
        second_set,
        third_set,
    }
}

/// Counts one formula cell.
fn count(counts: &mut Counts, producer: &str, plan: &str, holds: &Holds) {
    let plan = plan.strip_prefix("plan.").unwrap_or(plan).replace('.', "_");
    for name in &holds.functions {
        add(counts, &format!("fn.{producer}.cells.{name}"), 1);
        add(counts, &format!("fn.{producer}.{plan}.{name}"), 1);
    }
    if holds.first_set {
        add(counts, &format!("first_set.{producer}.cells"), 1);
        add(counts, &format!("first_set.{producer}.{plan}"), 1);
    }
}

/// The counts of one workbook. Any refusal of emend's reader makes the
/// whole workbook unreadable; nothing of the refusal is kept.
pub fn book<R: Read + Seek + 'static>(reader: R) -> Result<Counts, ()> {
    let mut package = Package::open(reader).map_err(|_| ())?;
    let workbook = package.workbook().map_err(|_| ())?.clone();
    let producer_key = compare::producer(&mut package);
    let producer = producer_key
        .strip_prefix("producer.")
        .unwrap_or(producer_key);
    let defined: BTreeSet<String> = workbook
        .defined_names()
        .iter()
        .map(|d| d.name.to_ascii_uppercase())
        .collect();
    let mut counts = Counts::new();
    add(&mut counts, producer_key, 1);
    for sheet in workbook
        .sheets
        .iter()
        .filter(|s| s.kind == SheetKind::Worksheet)
    {
        let own = sheet.name.to_ascii_uppercase();
        let ctx = Context {
            own_sheet: &own,
            defined: &defined,
        };
        let mut masters: BTreeMap<u32, (Flags, Holds)> = BTreeMap::new();
        let mut members: Vec<(u32, &'static str)> = Vec::new();
        let cells = package.cells(&sheet.part).map_err(|_| ())?;
        for cell in cells {
            let cell = cell.map_err(|_| ())?;
            let Some(formula) = &cell.formula else {
                continue;
            };
            add(&mut counts, "formula.cells", 1);
            let cached = book::cached_key(cell.kind, cell.value.as_deref());
            let (shape, facts) = match book::step(formula, &ctx) {
                Step::Member(index) => {
                    members.push((index, cached));
                    continue;
                }
                Step::EmptyText => continue,
                Step::Text(shape, facts) => (shape, facts),
            };
            let h = holds(&facts.counts, &facts.flags);
            let plan = book::plan_key(Some(facts.flags), shape, cached);
            count(&mut counts, producer, plan, &h);
            if let FormulaKind::Shared {
                index,
                master: true,
            } = formula.kind
            {
                masters.insert(index, (facts.flags, h));
            }
        }
        for (index, cached) in members {
            if let Some((flags, h)) = masters.get(&index) {
                let plan = book::plan_key(Some(*flags), Shape::Member, cached);
                count(&mut counts, producer, plan, h);
            }
        }
    }
    Ok(counts)
}

/// The fixed keys every printout holds, 0 included: the producers, the
/// first-set cells by producer, and each of the 52 functions' cells by
/// producer.
pub fn keys() -> Vec<String> {
    let mut keys = vec!["formula.cells".to_string()];
    for p in PRODUCERS {
        keys.push(format!("producer.{p}"));
        keys.push(format!("first_set.{p}.cells"));
        keys.extend(corpus_functions().map(|f| format!("fn.{p}.cells.{f}")));
    }
    keys
}

#[cfg(test)]
#[path = "byfunction/tests.rs"]
mod tests;
