//! emend-calc: formulas for emend (`specs/0061-calc-survey-and-parser.md`).
//!
//! In this part the crate holds the parser alone: [`parser::parse`] reads a
//! formula's text, as a cell's `f` element holds it, into a tree on
//! `emend::refs::spans`, and [`parser::print_back`] writes a tree back to the
//! same bytes. Nothing evaluates.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod parser;
