//! emend-calc: formulas for emend (`specs/0061-calc-survey-and-parser.md`).
//!
//! [`parser::parse`] reads a formula's text, as a cell's `f` element holds
//! it, into a tree on `emend::refs::spans`, and [`parser::print_back`] writes
//! a tree back to the same bytes. [`eval::evaluate`] gives the value of a
//! tree from its cells' values (`specs/0062-calc-values-and-operators.md`),
//! with areas and the functions of [`eval::functions`]
//! (`specs/0063-calc-functions-first-set.md`); [`value`] holds the values
//! and Excel's coercion rules. [`graph`] orders a workbook's formula cells
//! by what they read (`specs/0065-calc-recalculation.md`), and
//! [`recalc::recalculate`] recalculates the formulas an edit feeds and
//! records their values beside their formulas.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod eval;
pub mod graph;
pub mod parser;
pub mod recalc;
pub mod value;
