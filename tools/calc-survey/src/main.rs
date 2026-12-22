//! calc-survey: what each corpus formula needs to be evaluated, and whether
//! Excel stored a value beside it to compare with
//! (`specs/0061-calc-survey-and-parser.md`, "The survey (P1)").
//!
//! It reads every file of the directory named `<id>.xlsx`, `<id>.xlsm` or
//! `<id>.xltx`, `<id>` twelve lower-case hexadecimal digits, in the order of
//! the ids, and counts any other file without naming it. Each worksheet's
//! cells are read through emend's cell reader; each formula's text is split
//! by `emend::refs::spans` and read by `analyse`.
//!
//! Printing rule (`specs/0054`, the survey's rule, carried by
//! `tools/ref-survey`): workbook ids, fixed keys, counts, booleans and the
//! names of the standard's listed functions alone. No formula text, sheet
//! name, table name, defined name, cell value, number format code or file
//! name is printed, on any path: errors print fixed text, and a panic prints
//! a fixed line and nothing of its payload.
//!
//! Output: the counting rules, one line each, `rule\t<n>\t<text>`; then one
//! line per count, `<id>\t<key>\t<count>`, for each count of a workbook that
//! is not 0; then `total\t<key>\t<count>` for every key the tool knows, 0
//! included (a `max.` key is the largest of the workbooks', not their sum);
//! then the summary lines. With `--rules`, the rule lines alone. Exit status
//! 0 when every workbook was read and the plan accounts for every formula
//! cell; 1 when not; 2 on a usage or directory error.
//!
//! With `--proof <corpus directory>`, the parser's corpus proof
//! (`specs/0061`, "The parser (P2)", ruling B 3; `proof`): the same
//! workbooks and formula texts, each parsed by `emend-calc`, printed back
//! and compared byte for byte. It prints, under the same rule, one line per
//! count of a workbook that is not 0, then `total` for every proof key, 0
//! included (formulas read, parsed, printed back equal and unequal,
//! refused, and refused by class), then the summary lines. Exit status 0
//! when every workbook was read, read = parsed + refused and none printed
//! back unequal; 1 when not; 2 on a usage or directory error.
//!
//! With `--compare <corpus directory>`, the comparison (`specs/0062`, "The
//! comparison (P3)", ruling K; `compare`): each formula cell the plan puts
//! under `plan.part2`, evaluated by `emend-calc` from its precedents'
//! cached values and compared with its own cached value. It prints, under
//! the same rule, one line per count of a workbook that is not 0, then
//! `total` for every comparison key, 0 included, then the summary lines.
//! Exit status 0 when every workbook was read and read = evaluated +
//! refused + unparsed; 1 when not; 2 on a usage or directory error. A
//! difference does not change the exit status. From `specs/0063` P4 it
//! also takes the first-set formula cells (`first.` keys; `compare`), and
//! its summary gives both sets: the first set's read is evaluated +
//! refused + unparsed + moved off the sheet, and both sets must account for
//! every cell for the exit status 0.
//!
//! With `--functions <corpus directory>`, the count by producer and
//! function (`specs/0063`, "The count by producer (P1)"; `byfunction`).
//! It prints, under the same rule, one line per count of a workbook that
//! is not 0, then `total` for every key seen and every fixed key, 0
//! included (each function seen with each producer's `cells`), then the
//! summary lines: per producer the count of the corpus's 52 functions
//! that no cell of that producer's workbooks calls, then one line
//! `excel_function\t<NAME>\t<cells>` per function the cells of
//! Excel-written workbooks call. Exit status 0 when every workbook was
//! read, each has one producer and every function a cell calls is one of
//! the 52; 1 when not; 2 on a usage or directory error. The plain
//! survey's output does not change.
//!
//! From `specs/0064` P3 (planning's ruling K 3), `--compare` also takes the
//! second-set cells (`second.` keys and `second_` summary lines;
//! `compare`): a cell whose functions are all among the 52, one of them of
//! part 4's, holding no name and no table reference. Its other lines are
//! unchanged.
//!
//! From `specs/0065` P2 (planning's ruling D 6), `--compare` also takes the
//! third-set cells (`third.` keys and `third_` summary lines; `compare`): a
//! cell whose formula holds a name or a table reference and whose
//! functions, if any, are all among the 52. The caller now gives every
//! set's cells the workbook's names and tables, which no earlier set's cell
//! holds; the criteria operands' count reads them too. The earlier sets'
//! lines are unchanged.
//!
//! With `--criteria <corpus directory>` (ruling K 4), the criteria
//! operands' count (`compare::criteria`): each criterion argument of a call
//! of a function by criteria, by the workbook's producer and the kind of
//! its value; a text by what its operand reads as. It prints, under the
//! same rule, one line per count of a workbook that is not 0, then `total`
//! for every fixed key, 0 included, then the summary lines. Exit status 0
//! when every workbook was read; 1 when not; 2 on a usage or directory
//! error.
//!
//! With `--graph <corpus directory>` (`specs/0065`, "The survey for part 5
//! (P1)", planning's ruling A; `graph`): the defined names by kind and
//! scope and their use, the table spans by form and place, the tool's own
//! graph over every formula cell, and the once-volatile cells by what
//! `--compare` now does with them. It prints, under the same rule, one
//! line per count of a workbook that is not 0, then `total` for every key
//! seen and every fixed key, 0 included, then the summary lines, each part
//! that must add up said so. Exit status 0 when every workbook was read and
//! every part adds up; 1 when not; 2 on a usage or directory error.
//!
//! With `--whole <corpus directory>` (`specs/0065`, "The graph and the
//! whole workbook (P3)", planning's ruling I; `compare::whole`): every
//! formula cell of each workbook evaluated in the order of
//! `emend_calc::graph`, each precedent's value taken from what was
//! computed, and compared with its cached value: one outcome per cell. It
//! prints, under the same rule, one line per count of a workbook that is
//! not 0, then `total` for every key seen and every fixed key, 0 included,
//! then the summary lines, then one line `function\t<NAME>\t<proven|
//! unproven>` for each of the 52: proven when a cell of an Excel-written
//! workbook calls it and agrees (ruling I 11). Exit status 0 when every
//! workbook was read, every graph was built and the outcomes add up to the
//! cells read; 1 when not; 2 on a usage or directory error.
//!
//! With the environment variable `CALC_SURVEY_CELLS` naming a file,
//! `--compare` and `--whole` also write each cell's outcome to it, for a
//! join of two runs (`cells`; `specs/0066` ruling G 10). Nothing more is
//! printed. With `CALC_SURVEY_VALUES` naming a directory, `--whole` also
//! writes there each workbook's computed values in the form of a values
//! file (`compare::values`; `specs/0067` ruling A 3). Nothing more is
//! printed.
//!
//! With `--values <corpus directory> <values directory>` (`specs/0067`,
//! "The values"; `compare::values`): `--whole`'s formula cells, each classed
//! by the value its workbook's values file gives against its cached value,
//! by `--whole`'s rule. It prints, under the same rule, one line per count
//! of a workbook that is not 0, then `total` for every fixed key, 0
//! included, then the summary lines. Exit status 0 when every workbook was
//! read and the classes add up to the cells read; 1 when not; 2 on a usage
//! or directory error.
//!
//! With `--cases-write <case file> <out.xlsx> [excel]`, `--cases-plant <case file>
//! <copy.xlsx> <id> <out.xlsx>` and `--cases-compare <case file>
//! <generated.xlsx> <copy.xlsx>` (`specs/0068`, "The reference run and the
//! size (P3)"; [`cases`]): the reference cases' workbook, a copy with one
//! case's value changed, and the comparison of emend-calc's values with a
//! LibreOffice copy's. No corpus is read.
//!
//! With `--cases-manifest <case file> <workbook name>`, `--cases-excel
//! <case file> <generated.xlsx> <workbook name> <results file>` and
//! `--cases-results <case file> <generated.xlsx> <workbook name> [<id>]`
//! (`specs/0071`, "The tool and the set (P1)", ruling A 2): the manifest
//! lines the Excel opener reads, the comparison of emend-calc's values
//! with Excel's results, and, for the dry run alone, results made from
//! emend-calc's own values with one case's value changed.

#[path = "../../ref-survey/src/functions.rs"]
#[allow(dead_code)]
mod functions;

mod analyse;
mod book;
mod byfunction;
mod cases;
mod cells;
mod compare;
mod graph;
mod harness;
mod proof;

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, BufReader, Write};
use std::process::ExitCode;

use analyse::Counts;

const USAGE: &str = "usage: calc-survey <corpus directory> | --rules | --proof <corpus directory> | --compare <corpus directory> | --functions <corpus directory> | --criteria <corpus directory> | --graph <corpus directory> | --whole <corpus directory> | --values <corpus directory> <values directory> | --recalc-harness <corpus directory> <scratch directory> | --recalc-compare <scratch directory> | --recalc-controls <directory> | --cases-write <case file> <out.xlsx> [excel] | --cases-plant <case file> <copy.xlsx> <id> <out.xlsx> | --cases-compare <case file> <generated.xlsx> <copy.xlsx> | --cases-manifest <case file> <workbook name> | --cases-excel <case file> <generated.xlsx> <workbook name> <results file> | --cases-results <case file> <generated.xlsx> <workbook name> [<id>]";

/// The counting rules, printed first so the output states them.
pub const RULES: &[&str] = &[
    "a formula cell is a worksheet cell with an f element; a formula text is a formula cell's text when it is not empty, so a shared formula's members are formula cells and not formula texts",
    "the holds, operator, literal, function, depth, argument, reference and area counts are over formula texts; a member's own text is empty and is counted under formula.shared_member alone",
    "for the plan, a member takes its master's holds, found by si within its sheet; a member whose master is not found is plan.kept.member_without_master",
    "the cached value is the cell's: number (t absent or n), text (s, inlineStr, str), boolean (b), error (e), date (d), none when the cell has no v, empty when a v is empty on a cell that is not text",
    "a defined name is a name span whose text, upper-cased, is a defined name of the workbook at any scope; any other name span is name.unresolved",
    "another sheet is a qualifier naming one sheet other than the formula's own, or a sheet range; another workbook is a qualifier with a workbook index or naming no sheet",
    "a volatile function is one of CELL INDIRECT INFO NOW OFFSET RAND RANDBETWEEN TODAY",
    "depth is the deepest nesting of parentheses, calls and groups, braces not counted; bands 0, 1, 2, 3_4, 5_8, 9_16, 17_plus",
    "an argument count is per call: 0 for an empty call, else the commas at its level plus one, empty arguments included; bands 0, 1, 2, 3, 4_8, 9_16, 17_plus",
    "a reference is an A1 span (cell, area, whole columns, whole rows); its area is its cells, a whole column 1048576 rows and a whole row 16384 columns; structured references and names have no area; refcount bands 0, 1, 2, 3_4, 5_16, 17_plus",
    "a comma is an argument separator in a call, a column separator in braces, and the union operator elsewhere; whitespace between two operands is the intersection operator",
    "the plan puts each formula cell under one key, the first that holds of: kept.unlexed, kept.no_cached, kept.array, kept.data_table, kept.other_workbook, kept.other_function, kept.volatile, kept.unread_token, kept.deleted_sheet, kept.unresolved_name, kept.member_without_master, part5 (a member, a defined name or a table reference), part3_4 (a listed function), part2 (the rest)",
];

/// Every fixed key, so the totals print each one, 0 included.
pub const KEYS: &[&str] = &[
    "workbook.read",
    "workbook.unreadable",
    "sheet.worksheets",
    "formula.cells",
    "formula.texts",
    "formula.normal",
    "formula.shared_master",
    "formula.shared_member",
    "formula.array",
    "formula.data_table",
    "formula.empty_text",
    "holds.no_function",
    "holds.listed_function",
    "holds.other_function",
    "holds.name",
    "holds.defined_name",
    "holds.unresolved_name",
    "holds.table",
    "holds.other_sheet",
    "holds.own_sheet_qualified",
    "holds.deleted_sheet",
    "holds.other_workbook",
    "holds.volatile",
    "holds.unlexed",
    "holds.unread_token",
    "cached.number",
    "cached.text",
    "cached.boolean",
    "cached.error",
    "cached.date",
    "cached.none",
    "cached.empty",
    "calls.function",
    "function.other",
    "function.prefixed",
    "name.defined",
    "name.unresolved",
    "span.table",
    "op.add",
    "op.subtract",
    "op.multiply",
    "op.divide",
    "op.power",
    "op.concatenate",
    "op.equal",
    "op.not_equal",
    "op.less",
    "op.less_or_equal",
    "op.greater",
    "op.greater_or_equal",
    "op.percent",
    "op.unary_plus",
    "op.unary_minus",
    "op.range",
    "op.union",
    "op.intersection",
    "op.implicit_intersection",
    "lit.number",
    "lit.text",
    "lit.boolean",
    "lit.error",
    "lit.array",
    "lit.empty_argument",
    "token.other",
    "token.other_span",
    "token.unterminated_text",
    "token.unbalanced",
    "depth.0",
    "depth.1",
    "depth.2",
    "depth.3_4",
    "depth.5_8",
    "depth.9_16",
    "depth.17_plus",
    "args.0",
    "args.1",
    "args.2",
    "args.3",
    "args.4_8",
    "args.9_16",
    "args.17_plus",
    "refs.total",
    "refcount.0",
    "refcount.1",
    "refcount.2",
    "refcount.3_4",
    "refcount.5_16",
    "refcount.17_plus",
    "area.none",
    "area.1",
    "area.2_100",
    "area.101_10000",
    "area.10001_1000000",
    "area.1000001_plus",
    "max.depth",
    "max.args",
    "max.refs",
    "max.area",
    "plan.part2",
    "plan.part3_4",
    "plan.part5",
    "plan.kept.unlexed",
    "plan.kept.no_cached",
    "plan.kept.array",
    "plan.kept.data_table",
    "plan.kept.other_workbook",
    "plan.kept.other_function",
    "plan.kept.volatile",
    "plan.kept.unread_token",
    "plan.kept.deleted_sheet",
    "plan.kept.unresolved_name",
    "plan.kept.member_without_master",
];

/// Adds a book's counts into the totals: a `max.` key takes the larger.
fn merge(totals: &mut Counts, key: &str, n: u64) {
    let entry = totals.entry(key.to_string()).or_insert(0);
    if key.starts_with("max.") {
        *entry = (*entry).max(n);
    } else {
        *entry += n;
    }
}

/// The id of a corpus file's name, `<id>.<ext>`, when it has that form.
fn corpus_id(name: &str) -> Option<String> {
    let (stem, ext) = name.rsplit_once('.')?;
    let ok = stem.len() == 12
        && stem
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && matches!(ext, "xlsx" | "xlsm" | "xltx");
    ok.then(|| stem.to_string())
}

fn print_rules(out: &mut impl Write) {
    for (i, rule) in RULES.iter().enumerate() {
        let _ = writeln!(out, "rule\t{}\t{rule}", i + 1);
    }
}

/// Prints the books' counts, the totals and the summary; returns whether
/// the survey is whole.
fn print(books: &[(String, Result<Counts, ()>)], other_files: u64, out: &mut impl Write) -> bool {
    print_rules(out);
    let mut totals = Counts::new();
    for (id, result) in books {
        let mut counts = match result {
            Ok(counts) => counts.clone(),
            Err(()) => Counts::new(),
        };
        let key = if result.is_ok() {
            "workbook.read"
        } else {
            "workbook.unreadable"
        };
        *counts.entry(key.to_string()).or_insert(0) += 1;
        for (key, n) in &counts {
            if *n != 0 {
                let _ = writeln!(out, "{id}\t{key}\t{n}");
            }
            merge(&mut totals, key, *n);
        }
    }
    let mut keys: BTreeSet<String> = totals.keys().cloned().collect();
    for key in KEYS {
        keys.insert((*key).to_string());
    }
    for key in &keys {
        let _ = writeln!(
            out,
            "total\t{key}\t{}",
            totals.get(key).copied().unwrap_or(0)
        );
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    let planned: u64 = totals
        .iter()
        .filter(|(k, _)| k.starts_with("plan."))
        .map(|(_, n)| *n)
        .sum();
    let cells = get("formula.cells");
    let accounted = planned == cells;
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let _ = writeln!(out, "summary\tformula_cells\t{cells}");
    let _ = writeln!(out, "summary\tformula_texts\t{}", get("formula.texts"));
    let _ = writeln!(out, "summary\tplanned\t{planned}");
    let _ = writeln!(
        out,
        "summary\tplan_accounts_for_every_formula_cell\t{}",
        if accounted { "yes" } else { "no" }
    );
    let whole = accounted && get("workbook.unreadable") == 0 && !books.is_empty();
    let _ = writeln!(out, "summary\twhole\t{}", if whole { "yes" } else { "no" });
    whole
}

/// What a run does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Survey,
    Proof,
    Compare,
    Functions,
    Criteria,
    Graph,
    Whole,
    Values,
}

fn main() -> ExitCode {
    // A panic's payload or location could carry nothing private today, but
    // the rule is that no path prints anything but fixed text.
    std::panic::set_hook(Box::new(|_| {
        let _ = writeln!(
            io::stderr(),
            "error: the survey stopped (a panic; no detail is printed)"
        );
    }));
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mut out = io::stdout().lock();
    if args.len() == 1 && args[0] == "--rules" {
        print_rules(&mut out);
        return ExitCode::SUCCESS;
    }
    // The reference cases (specs/0068, P3).
    if let Some(code) = cases_mode(&args, &mut out) {
        return code;
    }
    // The recalculation harness (specs/0065, P4b).
    match args.as_slice() {
        [flag, dir, scratch] if flag == "--recalc-harness" => {
            return recalc_harness(dir, std::path::Path::new(scratch), &mut out);
        }
        [flag, scratch] if flag == "--recalc-compare" => {
            return if harness::compare_pass(std::path::Path::new(scratch), &mut out) {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            };
        }
        [flag, dir] if flag == "--recalc-controls" => {
            let dir = std::path::Path::new(dir);
            let written = harness::controls().ok().is_some_and(|[a, b]| {
                fs::write(dir.join("control-1.xlsx"), a).is_ok()
                    && fs::write(dir.join("control-2.xlsx"), b).is_ok()
            }) && harness::control_3().ok().is_some_and(|c| {
                fs::write(dir.join("control-3.xlsx"), &c).is_ok()
                    && harness::control_3_run(&c).ok().is_some_and(|(o, m)| {
                        fs::write(dir.join("control-3-out.xlsx"), o).is_ok()
                            && fs::write(dir.join("control-3.tsv"), m).is_ok()
                    })
            });
            let _ = writeln!(
                out,
                "controls\twritten\t{}",
                if written { "yes" } else { "no" }
            );
            return if written {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            };
        }
        _ => {}
    }
    let mut values_dir = std::path::PathBuf::new();
    let (mode, dir) = match args.as_slice() {
        [flag, dir, values] if flag == "--values" => {
            values_dir = std::path::PathBuf::from(values);
            (Mode::Values, dir)
        }
        [flag, dir] if flag == "--proof" => (Mode::Proof, dir),
        [flag, dir] if flag == "--compare" => (Mode::Compare, dir),
        [flag, dir] if flag == "--functions" => (Mode::Functions, dir),
        [flag, dir] if flag == "--criteria" => (Mode::Criteria, dir),
        [flag, dir] if flag == "--graph" => (Mode::Graph, dir),
        [flag, dir] if flag == "--whole" => (Mode::Whole, dir),
        [dir]
            if dir != "--proof"
                && dir != "--compare"
                && dir != "--functions"
                && dir != "--criteria"
                && dir != "--graph"
                && dir != "--whole" =>
        {
            (Mode::Survey, dir)
        }
        _ => {
            let _ = writeln!(io::stderr(), "error: {USAGE}");
            return ExitCode::from(2);
        }
    };
    let Some((paths, other_files)) = corpus(dir) else {
        return ExitCode::from(2);
    };
    let whole = if mode == Mode::Proof {
        let books: Vec<_> = paths
            .into_iter()
            .map(|(id, path)| {
                let result = File::open(&path)
                    .map_err(|_| ())
                    .and_then(|f| proof::book(BufReader::new(f)));
                (id, result)
            })
            .collect();
        print_proof(&books, other_files, &mut out)
    } else if mode == Mode::Compare {
        let books: Vec<_> = paths
            .into_iter()
            .map(|(id, path)| {
                cells::begin(&id);
                let result = File::open(&path)
                    .map_err(|_| ())
                    .and_then(|f| compare::book(BufReader::new(f)));
                (id, result)
            })
            .collect();
        print_compare(&books, other_files, &mut out)
    } else if mode == Mode::Functions {
        let books: Vec<_> = paths
            .into_iter()
            .map(|(id, path)| {
                let result = File::open(&path)
                    .map_err(|_| ())
                    .and_then(|f| byfunction::book(BufReader::new(f)));
                (id, result)
            })
            .collect();
        print_functions(&books, other_files, &mut out)
    } else if mode == Mode::Criteria {
        let books: Vec<_> = paths
            .into_iter()
            .map(|(id, path)| {
                let result = File::open(&path)
                    .map_err(|_| ())
                    .and_then(|f| compare::criteria_book(BufReader::new(f)));
                (id, result)
            })
            .collect();
        print_criteria(&books, other_files, &mut out)
    } else if mode == Mode::Graph {
        let books: Vec<_> = paths
            .into_iter()
            .map(|(id, path)| {
                let result = fs::read(&path)
                    .map_err(|_| ())
                    .and_then(|bytes| graph::book(&bytes));
                (id, result)
            })
            .collect();
        print_graph(&books, other_files, &mut out)
    } else if mode == Mode::Whole {
        let books: Vec<_> = paths
            .into_iter()
            .map(|(id, path)| {
                cells::begin(&id);
                compare::values::begin(&id);
                let result = File::open(&path)
                    .map_err(|_| ())
                    .and_then(|f| compare::whole::book(BufReader::new(f)));
                (id, result)
            })
            .collect();
        print_whole(&books, other_files, &mut out)
    } else if mode == Mode::Values {
        let books: Vec<_> = paths
            .into_iter()
            .map(|(id, path)| {
                let result = File::open(&path)
                    .map_err(|_| ())
                    .and_then(|f| compare::values::book(BufReader::new(f), &values_dir, &id));
                (id, result)
            })
            .collect();
        print_values(&books, other_files, &mut out)
    } else {
        let books: Vec<_> = paths
            .into_iter()
            .map(|(id, path)| {
                let result = File::open(&path)
                    .map_err(|_| ())
                    .and_then(|f| book::survey(BufReader::new(f)));
                (id, result)
            })
            .collect();
        print(&books, other_files, &mut out)
    };
    cells::flush();
    if whole {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// `--recalc-harness`: the first pass over every corpus workbook, its
/// outputs and manifest in `scratch`.
fn recalc_harness(
    dir: &std::ffi::OsStr,
    scratch: &std::path::Path,
    out: &mut impl Write,
) -> ExitCode {
    let Some((paths, other_files)) = corpus(dir) else {
        return ExitCode::from(2);
    };
    let books: Vec<_> = paths
        .into_iter()
        .map(|(id, path)| {
            let result = fs::read(&path)
                .map_err(|_| ())
                .and_then(|bytes| harness::book(&id, &bytes, scratch));
            (id, result)
        })
        .collect();
    let mut manifest = String::new();
    for (_, b) in &books {
        if let Ok(b) = b {
            for line in &b.manifest {
                manifest.push_str(line);
                manifest.push('\n');
            }
        }
    }
    let written = fs::write(scratch.join("manifest.tsv"), manifest).is_ok();
    if harness::print_harness(&books, other_files, written, out) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// The corpus workbooks by id, and the count of other files. `None`, after
/// a fixed message, when the directory cannot be read.
fn corpus(dir: &std::ffi::OsStr) -> Option<(BTreeMap<String, std::path::PathBuf>, u64)> {
    let Ok(entries) = fs::read_dir(dir) else {
        let _ = writeln!(io::stderr(), "error: the corpus directory cannot be read");
        return None;
    };
    let mut paths = BTreeMap::new();
    let mut other_files = 0u64;
    for entry in entries {
        let Ok(entry) = entry else {
            let _ = writeln!(io::stderr(), "error: the corpus directory cannot be listed");
            return None;
        };
        match entry.file_name().to_str().and_then(corpus_id) {
            Some(id) => {
                paths.insert(id, entry.path());
            }
            None => other_files += 1,
        }
    }
    Some((paths, other_files))
}

/// Prints the proof: one line per count of a workbook that is not 0, then
/// `total` for every proof key, 0 included, then the summary. Whether the
/// proof is whole: every workbook read, read = parsed + refused, and no text
/// printed back unequal.
fn print_proof(
    books: &[(String, Result<Counts, ()>)],
    other_files: u64,
    out: &mut impl Write,
) -> bool {
    let mut totals = Counts::new();
    for (id, result) in books {
        let mut counts = match result {
            Ok(counts) => counts.clone(),
            Err(()) => Counts::new(),
        };
        let key = if result.is_ok() {
            "workbook.read"
        } else {
            "workbook.unreadable"
        };
        *counts.entry(key.to_string()).or_insert(0) += 1;
        for (key, n) in &counts {
            if *n != 0 {
                let _ = writeln!(out, "{id}\t{key}\t{n}");
            }
            merge(&mut totals, key, *n);
        }
    }
    let mut keys: std::collections::BTreeSet<String> = totals.keys().cloned().collect();
    keys.extend(proof::keys());
    for key in &keys {
        let _ = writeln!(
            out,
            "total\t{key}\t{}",
            totals.get(key).copied().unwrap_or(0)
        );
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    let accounted = get("proof.read") == get("proof.parsed") + get("proof.refused");
    let yes = |b: bool| if b { "yes" } else { "no" };
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let _ = writeln!(out, "summary\tformulas_read\t{}", get("proof.read"));
    let _ = writeln!(out, "summary\tparsed\t{}", get("proof.parsed"));
    let _ = writeln!(out, "summary\tprinted_back_equal\t{}", get("proof.equal"));
    let _ = writeln!(
        out,
        "summary\tprinted_back_unequal\t{}",
        get("proof.unequal")
    );
    let _ = writeln!(out, "summary\trefused\t{}", get("proof.refused"));
    let _ = writeln!(
        out,
        "summary\tread_is_parsed_plus_refused\t{}",
        yes(accounted)
    );
    let whole = accounted
        && get("proof.unequal") == 0
        && get("workbook.unreadable") == 0
        && !books.is_empty();
    let _ = writeln!(out, "summary\twhole\t{}", yes(whole));
    whole
}

/// Prints the comparison: one line per count of a workbook that is not 0,
/// then `total` for every comparison key, 0 included, then the summary.
/// Whether it is whole: every workbook read, and read = evaluated + refused
/// + unparsed.
fn print_compare(
    books: &[(String, Result<Counts, ()>)],
    other_files: u64,
    out: &mut impl Write,
) -> bool {
    let mut totals = Counts::new();
    for (id, result) in books {
        let mut counts = match result {
            Ok(counts) => counts.clone(),
            Err(()) => Counts::new(),
        };
        let key = if result.is_ok() {
            "workbook.read"
        } else {
            "workbook.unreadable"
        };
        *counts.entry(key.to_string()).or_insert(0) += 1;
        for (key, n) in &counts {
            if *n != 0 {
                let _ = writeln!(out, "{id}\t{key}\t{n}");
            }
            merge(&mut totals, key, *n);
        }
    }
    let mut keys: BTreeSet<String> = totals.keys().cloned().collect();
    keys.extend(compare::keys());
    for key in &keys {
        let _ = writeln!(
            out,
            "total\t{key}\t{}",
            totals.get(key).copied().unwrap_or(0)
        );
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    let yes = |b: bool| if b { "yes" } else { "no" };
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    // Part 2's set, then the first set (`first_` lines), the second set
    // (`second_` lines) and the third (`third_` lines).
    let mut both = true;
    for prefix in ["", "first.", "second.", "third."] {
        let line = prefix.replace('.', "_");
        let line = line.as_str();
        let agree: u64 = totals
            .iter()
            .filter(|(k, _)| {
                k.strip_prefix(prefix)
                    .is_some_and(|rest| rest.starts_with("agree."))
            })
            .map(|(_, n)| *n)
            .sum();
        let differ = ["number", "text", "boolean", "error", "kind", "error_value"]
            .iter()
            .map(|k| get(&format!("{prefix}differ.{k}")))
            .sum::<u64>();
        let read = get(&format!("{prefix}compare.read"));
        let evaluated = get(&format!("{prefix}compare.evaluated"));
        let refused = get(&format!("{prefix}compare.refused"));
        let unparsed = get(&format!("{prefix}compare.unparsed"));
        let moved = get(&format!("{prefix}compare.member_out_of_grid"));
        let accounted = read == evaluated + refused + unparsed + moved;
        let compared = evaluated == agree + differ;
        let _ = writeln!(out, "summary\t{line}formulas_read\t{read}");
        let _ = writeln!(out, "summary\t{line}evaluated\t{evaluated}");
        let _ = writeln!(out, "summary\t{line}refused\t{refused}");
        let _ = writeln!(out, "summary\t{line}unparsed\t{unparsed}");
        if !prefix.is_empty() {
            let _ = writeln!(out, "summary\t{line}member_out_of_grid\t{moved}");
        }
        let _ = writeln!(out, "summary\t{line}agree\t{agree}");
        let _ = writeln!(out, "summary\t{line}differ\t{differ}");
        let _ = writeln!(
            out,
            "summary\t{line}read_is_evaluated_plus_refused_plus_unparsed{}\t{}",
            if prefix.is_empty() { "" } else { "_plus_moved" },
            yes(accounted)
        );
        let _ = writeln!(
            out,
            "summary\t{line}evaluated_is_agree_plus_differ\t{}",
            yes(compared)
        );
        both &= accounted && compared;
    }
    let whole = both && get("workbook.unreadable") == 0 && !books.is_empty();
    let _ = writeln!(out, "summary\twhole\t{}", yes(whole));
    whole
}

/// Prints the criteria operands' count: one line per count of a workbook
/// that is not 0, then `total` for every fixed key, 0 included, then the
/// summary. Whether it is whole: every workbook read.
fn print_criteria(
    books: &[(String, Result<Counts, ()>)],
    other_files: u64,
    out: &mut impl Write,
) -> bool {
    let mut totals = Counts::new();
    for (id, result) in books {
        let mut counts = match result {
            Ok(counts) => counts.clone(),
            Err(()) => Counts::new(),
        };
        let key = if result.is_ok() {
            "workbook.read"
        } else {
            "workbook.unreadable"
        };
        *counts.entry(key.to_string()).or_insert(0) += 1;
        for (key, n) in &counts {
            if *n != 0 {
                let _ = writeln!(out, "{id}\t{key}\t{n}");
            }
            merge(&mut totals, key, *n);
        }
    }
    let mut keys: BTreeSet<String> = totals.keys().cloned().collect();
    keys.extend(compare::criteria_keys());
    keys.insert("workbook.read".to_string());
    keys.insert("workbook.unreadable".to_string());
    for key in &keys {
        let _ = writeln!(
            out,
            "total\t{key}\t{}",
            totals.get(key).copied().unwrap_or(0)
        );
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    let operands: u64 = totals
        .iter()
        .filter(|(k, _)| k.starts_with("criteria.operand."))
        .map(|(_, n)| *n)
        .sum();
    let whole = get("workbook.unreadable") == 0 && !books.is_empty();
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let _ = writeln!(out, "summary\toperands\t{operands}");
    let _ = writeln!(out, "summary\twhole\t{}", if whole { "yes" } else { "no" });
    whole
}

/// Prints the `--graph` counts: one line per count of a workbook that is
/// not 0, then `total` for every key seen and every fixed key, 0 included,
/// then the summary, a line for each part that must add up. Whether it is
/// whole: every workbook read and every part adds up.
fn print_graph(
    books: &[(String, Result<Counts, ()>)],
    other_files: u64,
    out: &mut impl Write,
) -> bool {
    let mut totals = Counts::new();
    for (id, result) in books {
        let mut counts = match result {
            Ok(counts) => counts.clone(),
            Err(()) => Counts::new(),
        };
        let key = if result.is_ok() {
            "workbook.read"
        } else {
            "workbook.unreadable"
        };
        *counts.entry(key.to_string()).or_insert(0) += 1;
        for (key, n) in &counts {
            if *n != 0 {
                let _ = writeln!(out, "{id}\t{key}\t{n}");
            }
            merge(&mut totals, key, *n);
        }
    }
    let mut keys: BTreeSet<String> = totals.keys().cloned().collect();
    keys.extend(graph::keys());
    keys.insert("workbook.read".to_string());
    keys.insert("workbook.unreadable".to_string());
    for key in &keys {
        let _ = writeln!(
            out,
            "total\t{key}\t{}",
            totals.get(key).copied().unwrap_or(0)
        );
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    let sum = |prefix: &str| -> u64 {
        totals
            .iter()
            .filter(|(k, _)| k.starts_with(prefix))
            .map(|(_, n)| *n)
            .sum()
    };
    let yes = |b: bool| if b { "yes" } else { "no" };
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let names = get("name.defined");
    let cells = get("graph.cells");
    let spans = get("table.spans");
    let volatile = get("volatile.cells");
    let checks = [
        ("names_are_the_kinds", names, sum("name.kind.")),
        (
            "names_are_the_scopes",
            names,
            get("name.scope.workbook") + get("name.scope.sheet"),
        ),
        ("table_spans_are_the_forms", spans, sum("table.form.")),
        ("table_spans_are_the_places", spans, sum("table.sheet.")),
        (
            "graph_cells_are_read_plus_not_read",
            cells,
            [
                "read",
                "unlexed",
                "member_out_of_grid",
                "member_without_master",
                "empty_text",
            ]
            .iter()
            .map(|k| get(&format!("graph.cells.{k}")))
            .sum(),
        ),
        (
            "graph_cells_are_with_plus_no_formula_precedent",
            cells,
            get("graph.cells.with_formula_precedent") + get("graph.cells.no_formula_precedent"),
        ),
        (
            "volatile_cells_are_their_outcomes",
            volatile,
            compare::SETS
                .iter()
                .map(|set| sum(&format!("volatile.{set}.")))
                .sum::<u64>()
                + sum("volatile.not_compared."),
        ),
    ];
    let _ = writeln!(out, "summary\tdefined_names\t{names}");
    let _ = writeln!(out, "summary\ttable_spans\t{spans}");
    let _ = writeln!(out, "summary\tgraph_cells\t{cells}");
    let _ = writeln!(out, "summary\tgraph_edges\t{}", get("graph.edges"));
    let _ = writeln!(out, "summary\tvolatile_cells\t{volatile}");
    let mut add_up = true;
    for (line, whole, parts) in checks {
        let _ = writeln!(out, "summary\t{line}\t{}", yes(whole == parts));
        add_up &= whole == parts;
    }
    let whole = add_up && get("workbook.unreadable") == 0 && !books.is_empty();
    let _ = writeln!(out, "summary\twhole\t{}", yes(whole));
    whole
}

/// Prints the `--whole` counts: one line per count of a workbook that is
/// not 0, then `total` for every key seen and every fixed key, 0 included,
/// then the summary, then each of the 52 functions proven or unproven.
/// Whether it is whole: every workbook read, every graph built, and the
/// outcomes add up to the cells read, in total and for each producer.
/// `--values`: the books' counts, the totals and the summary; returns
/// whether every workbook was read and the classes add up.
fn print_values(
    books: &[(String, Result<Counts, ()>)],
    other_files: u64,
    out: &mut impl Write,
) -> bool {
    let mut totals = Counts::new();
    for (id, result) in books {
        let mut counts = match result {
            Ok(counts) => counts.clone(),
            Err(()) => Counts::new(),
        };
        let key = if result.is_ok() {
            "workbook.read"
        } else {
            "workbook.unreadable"
        };
        *counts.entry(key.to_string()).or_insert(0) += 1;
        for (key, n) in &counts {
            if *n != 0 {
                let _ = writeln!(out, "{id}\t{key}\t{n}");
            }
            merge(&mut totals, key, *n);
        }
    }
    let mut keys: BTreeSet<String> = totals.keys().cloned().collect();
    keys.extend(compare::values::keys());
    for p in byfunction::PRODUCERS {
        keys.insert(format!("producer.{p}"));
    }
    keys.insert("workbook.read".to_string());
    keys.insert("workbook.unreadable".to_string());
    for key in &keys {
        let _ = writeln!(
            out,
            "total\t{key}\t{}",
            totals.get(key).copied().unwrap_or(0)
        );
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    // The classes under `prefix` (`values.` or `by.values.<producer>.`).
    let classes = |prefix: &str| -> u64 {
        totals
            .iter()
            .filter_map(|(k, n)| {
                let rest = k.strip_prefix(prefix)?;
                let class = rest.starts_with("agree.")
                    || rest.starts_with("unread.")
                    || ["differ", "absent"].contains(&rest);
                class.then_some(*n)
            })
            .sum()
    };
    let yes = |b: bool| if b { "yes" } else { "no" };
    let read = get("values.read");
    let mut checks = vec![(
        "cells_are_the_classes".to_string(),
        read == classes("values."),
    )];
    let mut producers = 0;
    for p in byfunction::PRODUCERS {
        let r = get(&format!("by.values.{p}.read"));
        producers += r;
        checks.push((
            format!("{p}_cells_are_the_classes"),
            r == classes(&format!("by.values.{p}.")),
        ));
    }
    checks.push(("producers_are_the_cells".to_string(), producers == read));
    // The splits of differ add up (ruling B 2), in total and by producer.
    let sum = |prefix: &str| -> u64 {
        totals
            .iter()
            .filter(|(k, _)| k.starts_with(prefix))
            .map(|(_, n)| *n)
            .sum()
    };
    let mut prefixes = vec!["values.".to_string()];
    prefixes.extend(
        byfunction::PRODUCERS
            .iter()
            .map(|p| format!("by.values.{p}.")),
    );
    let mut splits_add_up = true;
    for pre in &prefixes {
        let differ = get(&format!("{pre}differ"));
        splits_add_up &= sum(&format!("{pre}differ.types.")) == differ
            && get(&format!("{pre}differ.number.near")) + get(&format!("{pre}differ.number.far"))
                == get(&format!("{pre}differ.types.number_number"))
            && get(&format!("{pre}differ.root"))
                + get(&format!("{pre}differ.dependent"))
                + get(&format!("{pre}differ.graph_not_built"))
                == differ;
    }
    checks.push(("differ_splits_add_up".to_string(), splits_add_up));
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let _ = writeln!(out, "summary\tvalues_cells\t{read}");
    let mut add_up = true;
    for (line, holds) in &checks {
        let _ = writeln!(out, "summary\t{line}\t{}", yes(*holds));
        add_up &= *holds;
    }
    let whole = add_up && get("workbook.unreadable") == 0 && !books.is_empty();
    let _ = writeln!(out, "summary\twhole\t{}", yes(whole));
    whole
}

fn print_whole(
    books: &[(String, Result<Counts, ()>)],
    other_files: u64,
    out: &mut impl Write,
) -> bool {
    let mut totals = Counts::new();
    for (id, result) in books {
        let mut counts = match result {
            Ok(counts) => counts.clone(),
            Err(()) => Counts::new(),
        };
        let key = if result.is_ok() {
            "workbook.read"
        } else {
            "workbook.unreadable"
        };
        *counts.entry(key.to_string()).or_insert(0) += 1;
        for (key, n) in &counts {
            if *n != 0 {
                let _ = writeln!(out, "{id}\t{key}\t{n}");
            }
            merge(&mut totals, key, *n);
        }
    }
    // The most tries of one component is the most of any workbook.
    let most = books
        .iter()
        .filter_map(|(_, r)| r.as_ref().ok())
        .filter_map(|c| c.get("whole.cycle.most_tries").copied())
        .max()
        .unwrap_or(0);
    totals.insert("whole.cycle.most_tries".to_string(), most);
    let mut keys: BTreeSet<String> = totals.keys().cloned().collect();
    keys.extend(compare::whole::keys());
    for p in byfunction::PRODUCERS {
        keys.insert(format!("producer.{p}"));
    }
    keys.insert("workbook.read".to_string());
    keys.insert("workbook.unreadable".to_string());
    for key in &keys {
        let _ = writeln!(
            out,
            "total\t{key}\t{}",
            totals.get(key).copied().unwrap_or(0)
        );
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    // The outcomes of `prefix` (`whole.` or `by.whole.<producer>.`): each
    // key under it but its read, its kept reasons and its findings.
    let outcomes = |prefix: &str| -> u64 {
        totals
            .iter()
            .filter_map(|(k, n)| {
                let rest = k.strip_prefix(prefix)?;
                let outcome = rest.starts_with("agree.")
                    || rest.starts_with("refused.")
                    || ["differ", "kept", "stale", "not_built"].contains(&rest);
                outcome.then_some(*n)
            })
            .sum()
    };
    let yes = |b: bool| if b { "yes" } else { "no" };
    let read = get("whole.read");
    let mut checks = vec![(
        "cells_are_the_outcomes".to_string(),
        read == outcomes("whole."),
    )];
    let mut producers = 0;
    for p in byfunction::PRODUCERS {
        let read = get(&format!("by.whole.{p}.read"));
        producers += read;
        checks.push((
            format!("{p}_cells_are_the_outcomes"),
            read == outcomes(&format!("by.whole.{p}.")),
        ));
    }
    checks.push(("producers_are_the_cells".to_string(), producers == read));
    // Every differ is accounted for, and every cell of a component on a
    // cycle is done or left (ruling J 4).
    checks.push((
        "differ_is_the_sets".to_string(),
        get("whole.differ")
            == ["set_agree", "set_differ", "set_other", "no_set"]
                .iter()
                .map(|p| get(&format!("whole.differ.{p}")))
                .sum::<u64>()
            && get("whole.changed") == get("whole.differ.set_agree")
            && get("whole.differ")
                == totals
                    .iter()
                    .filter(|(k, _)| k.starts_with("whole.differ.digits."))
                    .map(|(_, n)| *n)
                    .sum::<u64>(),
    ));
    let cycle = |prefix: &str| {
        get(&format!("{prefix}cycle.cells"))
            == ["computed", "other", "left"]
                .iter()
                .map(|p| get(&format!("{prefix}cycle.{p}")))
                .sum::<u64>()
    };
    checks.push(("cycle_cells_are_done_or_left".to_string(), cycle("whole.")));
    for p in byfunction::PRODUCERS {
        checks.push((
            format!("{p}_cycle_cells_are_done_or_left"),
            cycle(&format!("by.whole.{p}.")),
        ));
    }
    checks.push((
        "cycle_left_is_refused_cycle".to_string(),
        get("whole.cycle.left") == get("whole.refused.cycle"),
    ));
    checks.push((
        "kept_are_the_reasons".to_string(),
        get("whole.kept")
            == totals
                .iter()
                .filter(|(k, _)| k.starts_with("whole.kept."))
                .map(|(_, n)| *n)
                .sum::<u64>(),
    ));
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let _ = writeln!(out, "summary\twhole_cells\t{read}");
    let _ = writeln!(out, "summary\twhole_edges\t{}", get("whole.graph.edges"));
    let mut add_up = true;
    for (line, holds) in &checks {
        let _ = writeln!(out, "summary\t{line}\t{}", yes(*holds));
        add_up &= *holds;
    }
    let whole = add_up
        && get("workbook.unreadable") == 0
        && get("whole.graph.too_many_edges") == 0
        && !books.is_empty();
    let _ = writeln!(out, "summary\twhole\t{}", yes(whole));
    for (name, ..) in emend_calc::eval::functions::FUNCTIONS {
        let proven = get(&format!("whole.fn.{name}.excel_agree")) > 0;
        let _ = writeln!(
            out,
            "function\t{name}\t{}",
            if proven { "proven" } else { "unproven" }
        );
    }
    whole
}

/// Prints the count by producer and function: one line per count of a
/// workbook that is not 0, then `total` for every key seen and every fixed
/// key, 0 included, then the summary. Whether it is whole: every workbook
/// read, the producers' workbooks add up to the workbooks read, and every
/// function a cell calls is one of the 52.
fn print_functions(
    books: &[(String, Result<Counts, ()>)],
    other_files: u64,
    out: &mut impl Write,
) -> bool {
    let mut totals = Counts::new();
    for (id, result) in books {
        let mut counts = match result {
            Ok(counts) => counts.clone(),
            Err(()) => Counts::new(),
        };
        let key = if result.is_ok() {
            "workbook.read"
        } else {
            "workbook.unreadable"
        };
        *counts.entry(key.to_string()).or_insert(0) += 1;
        for (key, n) in &counts {
            if *n != 0 {
                let _ = writeln!(out, "{id}\t{key}\t{n}");
            }
            merge(&mut totals, key, *n);
        }
    }
    let mut keys: BTreeSet<String> = totals.keys().cloned().collect();
    keys.extend(byfunction::keys());
    keys.insert("workbook.read".to_string());
    keys.insert("workbook.unreadable".to_string());
    for key in &keys {
        let _ = writeln!(
            out,
            "total\t{key}\t{}",
            totals.get(key).copied().unwrap_or(0)
        );
    }
    let get = |key: &str| totals.get(key).copied().unwrap_or(0);
    let cells = |p: &str, f: &str| get(&format!("fn.{p}.cells.{f}"));
    // The functions the cells call: every NAME of a `fn.<p>.cells.NAME` key.
    let called: BTreeSet<String> = totals
        .iter()
        .filter(|(_, n)| **n != 0)
        .filter_map(|(k, _)| {
            byfunction::PRODUCERS
                .iter()
                .find_map(|p| k.strip_prefix(&format!("fn.{p}.cells.")))
                .map(str::to_string)
        })
        .collect();
    let outside = called
        .iter()
        .filter(|n| !byfunction::corpus_functions().any(|f| f == n.as_str()))
        .count();
    let yes = |b: bool| if b { "yes" } else { "no" };
    let _ = writeln!(out, "summary\tworkbooks\t{}", books.len());
    let _ = writeln!(out, "summary\tother_files\t{other_files}");
    let _ = writeln!(out, "summary\tformula_cells\t{}", get("formula.cells"));
    let _ = writeln!(
        out,
        "summary\tcorpus_functions\t{}",
        byfunction::corpus_functions().count()
    );
    let _ = writeln!(out, "summary\tfirst_set\t{}", byfunction::FIRST_SET.len());
    let _ = writeln!(out, "summary\tfunctions_called\t{}", called.len());
    let _ = writeln!(out, "summary\tfunctions_called_outside_the_52\t{outside}");
    let uncalled_all = byfunction::corpus_functions()
        .filter(|f| byfunction::PRODUCERS.iter().all(|p| cells(p, f) == 0))
        .count();
    let _ = writeln!(out, "summary\tfunctions_uncalled.all\t{uncalled_all}");
    for p in byfunction::PRODUCERS {
        let _ = writeln!(
            out,
            "summary\tworkbooks.{p}\t{}",
            get(&format!("producer.{p}"))
        );
        let uncalled = byfunction::corpus_functions()
            .filter(|f| cells(p, f) == 0)
            .count();
        let _ = writeln!(out, "summary\tfunctions_uncalled.{p}\t{uncalled}");
        let first = byfunction::FIRST_SET
            .iter()
            .filter(|f| cells(p, f) == 0)
            .count();
        let _ = writeln!(out, "summary\tfirst_set_uncalled.{p}\t{first}");
    }
    for name in byfunction::corpus_functions() {
        let n = cells("excel", name);
        if n != 0 {
            let _ = writeln!(out, "excel_function\t{name}\t{n}");
        }
    }
    let read = get("workbook.read");
    let producers: u64 = byfunction::PRODUCERS
        .iter()
        .map(|p| get(&format!("producer.{p}")))
        .sum();
    let _ = writeln!(
        out,
        "summary\tproducers_cover_every_workbook\t{}",
        yes(producers == read)
    );
    let whole =
        !books.is_empty() && get("workbook.unreadable") == 0 && producers == read && outside == 0;
    let _ = writeln!(out, "summary\twhole\t{}", yes(whole));
    whole
}

/// The modes of the reference cases (specs/0068 P3, [`cases`]), or `None`
/// for any other arguments. Exit 0 when the mode did its work (for
/// `--cases-compare`, when the comparison is whole), 1 when it did not,
/// 2 when an input does not read.
fn cases_mode(args: &[std::ffi::OsString], out: &mut impl Write) -> Option<ExitCode> {
    let read_file = |p: &std::ffi::OsString| {
        fs::read_to_string(p)
            .map_err(|_| "the case file does not read".to_string())
            .and_then(|t| cases::parse(&t))
    };
    let fail = |code: u8, why: &str| {
        let _ = writeln!(io::stderr(), "error: {why}");
        ExitCode::from(code)
    };
    Some(match args {
        // With `excel`, the workbook Excel is sent (specs/0071 ruling F 4).
        [flag, file, target, rest @ ..]
            if flag == "--cases-write"
                && (rest.is_empty() || (rest.len() == 1 && rest[0] == "excel")) =>
        {
            match read_file(file).map(|f| if rest.is_empty() { f } else { f.for_excel().0 }) {
                Err(e) => fail(2, &e),
                Ok(f) => match cases::write(&f) {
                    Ok(bytes) if fs::write(target, &bytes).is_ok() => {
                        let _ = writeln!(out, "cases\twritten\t{}", f.cases.len());
                        ExitCode::SUCCESS
                    }
                    _ => fail(1, "the workbook was not written"),
                },
            }
        }
        [flag, file, copy, id, target] if flag == "--cases-plant" => {
            match (read_file(file), fs::read(copy)) {
                (Ok(f), Ok(bytes)) => match cases::plant(&f, &bytes, &id.to_string_lossy()) {
                    Ok(planted) if fs::write(target, &planted).is_ok() => {
                        let _ = writeln!(out, "cases\tplanted\t{}", id.to_string_lossy());
                        ExitCode::SUCCESS
                    }
                    Ok(_) => fail(1, "the planted copy was not written"),
                    Err(e) => fail(1, &e),
                },
                (Err(e), _) => fail(2, &e),
                (_, Err(_)) => fail(2, "the copy does not read"),
            }
        }
        [flag, file, generated, copy] if flag == "--cases-compare" => {
            match (read_file(file), fs::read(generated), fs::read(copy)) {
                (Ok(f), Ok(g), Ok(c)) => match cases::compare(&f, &g, &c, out) {
                    Ok(true) => ExitCode::SUCCESS,
                    Ok(false) => ExitCode::from(1),
                    Err(e) => fail(1, &e),
                },
                (Err(e), _, _) => fail(2, &e),
                _ => fail(2, "a workbook does not read"),
            }
        }
        // specs/0071 ruling A 2: the manifest, Excel's comparison and the
        // dry run's results.
        [flag, file, name] if flag == "--cases-manifest" => match read_file(file) {
            Err(e) => fail(2, &e),
            Ok(f) => {
                for l in cases::manifest(&f, &name.to_string_lossy()) {
                    let _ = writeln!(out, "{l}");
                }
                ExitCode::SUCCESS
            }
        },
        [flag, file, generated, name, results] if flag == "--cases-excel" => {
            match (
                read_file(file),
                fs::read(generated),
                fs::read_to_string(results),
            ) {
                (Ok(f), Ok(g), Ok(r)) => {
                    match cases::compare_excel(&f, &g, &name.to_string_lossy(), &r, out) {
                        Ok(true) => ExitCode::SUCCESS,
                        Ok(false) => ExitCode::from(1),
                        Err(e) => fail(1, &e),
                    }
                }
                (Err(e), _, _) => fail(2, &e),
                (_, Err(_), _) => fail(2, "a workbook does not read"),
                _ => fail(2, "the results file does not read"),
            }
        }
        [flag, file, generated, name, rest @ ..]
            if flag == "--cases-results" && rest.len() <= 1 =>
        {
            match (read_file(file), fs::read(generated)) {
                (Ok(f), Ok(g)) => {
                    let id = rest.first().map(|i| i.to_string_lossy().into_owned());
                    match cases::results(&f, &g, &name.to_string_lossy(), id.as_deref()) {
                        Ok(lines) => {
                            for l in lines {
                                let _ = writeln!(out, "{l}");
                            }
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(1, &e),
                    }
                }
                (Err(e), _) => fail(2, &e),
                _ => fail(2, "a workbook does not read"),
            }
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corpus_name_gives_its_id_and_any_other_name_none() {
        assert_eq!(
            corpus_id("0123456789ab.xlsx").as_deref(),
            Some("0123456789ab")
        );
        assert_eq!(
            corpus_id("0123456789ab.xlsm").as_deref(),
            Some("0123456789ab")
        );
        assert_eq!(corpus_id("0123456789AB.xlsx"), None);
        assert_eq!(corpus_id("0123456789a.xlsx"), None);
        assert_eq!(corpus_id("notes.txt"), None);
    }

    #[test]
    fn the_totals_print_every_key_and_take_the_largest_max() {
        let mut a = Counts::new();
        a.insert("formula.cells".into(), 2);
        a.insert("plan.part2".into(), 2);
        a.insert("max.depth".into(), 3);
        let mut b = Counts::new();
        b.insert("formula.cells".into(), 1);
        b.insert("plan.kept.no_cached".into(), 1);
        b.insert("max.depth".into(), 5);
        let books = vec![
            ("000000000001".to_string(), Ok(a)),
            ("000000000002".to_string(), Ok(b)),
        ];
        let mut out = Vec::new();
        assert!(print(&books, 0, &mut out));
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains("total\tmax.depth\t5\n"));
        assert!(out.contains("total\tformula.cells\t3\n"));
        assert!(out.contains("total\top.intersection\t0\n"));
        assert!(out.contains("summary\tplan_accounts_for_every_formula_cell\tyes\n"));
        assert!(out.starts_with("rule\t1\t"));
    }

    #[test]
    fn the_proof_prints_every_key_and_is_whole_only_with_no_unequal() {
        let mut a = Counts::new();
        proof::prove("1+1", &mut a);
        proof::prove("1+", &mut a);
        let books = vec![("000000000001".to_string(), Ok(a.clone()))];
        let mut out = Vec::new();
        assert!(print_proof(&books, 0, &mut out));
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains("total\trefused.too_deep\t0\n"));
        assert!(out.contains("000000000001\trefused.expected_operand\t1\n"));
        assert!(out.contains("summary\tread_is_parsed_plus_refused\tyes\n"));
        assert!(!out.contains("1+"));
        a.insert("proof.unequal".into(), 1);
        let books = vec![("000000000001".to_string(), Ok(a))];
        assert!(!print_proof(&books, 0, &mut Vec::new()));
        assert!(!print_proof(
            &[("000000000002".to_string(), Err(()))],
            0,
            &mut Vec::new()
        ));
    }

    #[test]
    fn an_unreadable_book_makes_the_survey_not_whole() {
        let books = vec![("000000000001".to_string(), Err(()))];
        let mut out = Vec::new();
        assert!(!print(&books, 0, &mut out));
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains("000000000001\tworkbook.unreadable\t1\n"));
    }
}
