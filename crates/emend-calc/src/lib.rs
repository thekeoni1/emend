//! emend-calc: formula calculation for emend.
//!
//! [`recalc::recalculate`] takes a workbook opened with
//! `emend::package::Package`, a list of edits and the date and time `NOW`
//! returns (`TODAY` takes its date). It applies the edits, computes every
//! formula cell they feed, and records each value beside its formula;
//! `Package::write_to` writes the result. A formula it does not compute
//! keeps its cached value, is listed in the [`recalc::Report`], and makes
//! the workbook ask Excel to recalculate on open.
//!
//! The crate evaluates the 141 functions of [`eval::functions::FUNCTIONS`]:
//! the 52 a test corpus of real workbooks uses and 89 more. Each of the 52
//! is proved by that corpus or by a check in desktop Excel. Each of the 89
//! was checked in desktop Excel, and 72 agree in every case; the other 17
//! have a stated limit. The repository's `docs/calculation.md` lists each
//! function with what proves it and the limits.
//!
//! The modules, in the order a formula meets them: [`parser::parse`] reads
//! a formula's text, as a cell's `f` element holds it, into a tree on
//! `emend::refs::spans`, and [`parser::print_back`] writes a tree back to
//! the same bytes (`specs/0061-calc-survey-and-parser.md`).
//! [`eval::evaluate`] gives the value of a tree from its cells' values
//! (`specs/0062-calc-values-and-operators.md`), with areas and the
//! functions of [`eval::functions`] (`specs/0063-calc-functions-first-set.md`,
//! `specs/0064-calc-functions-second-set.md`); [`value`] holds the values
//! and Excel's coercion rules. [`graph`] orders a workbook's formula cells
//! by what they read, and [`recalc`] recalculates
//! (`specs/0065-calc-recalculation.md`).
//!
//! The interface shows types of `emend`, such as `Package` and `CellRef`.
//! Before 1.0, a minor release of either crate may change the interface.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod eval;
pub mod graph;
pub mod parser;
pub mod recalc;
pub mod value;
