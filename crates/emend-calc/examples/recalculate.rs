//! Opens a workbook, sets one cell to a number, recalculates the formulas
//! that cell feeds, and writes the result to a new file. The counts of the
//! report are printed. Every part the edit does not touch is copied
//! unchanged.
//!
//! Run it from the repository's root:
//!
//!     cargo run -p emend-calc --example recalculate -- <input> <output> <sheet> <cell> <number>

use emend::CellRef;
use emend::package::Package;
use emend_calc::recalc::{self, Edit, Flag, To};
use std::io::{Read, Seek, Write};

fn edit_and_recalculate<R, W>(
    input: R,
    output: W,
    sheet: &str,
    cell: &str,
    number: f64,
) -> Result<(), Box<dyn std::error::Error>>
where
    R: Read + Seek + 'static,
    W: Write,
{
    let mut book = Package::open(input)?;
    let edit = Edit {
        sheet: sheet.to_string(),
        cell: CellRef::parse(cell.as_bytes()).ok_or("not a cell reference")?,
        to: To::Number(number),
    };
    // No date is given, so a formula fed that calls TODAY is refused and
    // keeps its cached value.
    let report = recalc::recalculate(&mut book, &[edit], None)?;
    let (written, kept) = (report.written.len(), report.kept.len());
    println!("{written} written, {kept} kept");
    if let Flag::Set { not_computed } = report.flag {
        println!("{not_computed} not computed: Excel recalculates on open");
    }
    book.write_to(output)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let [_, input, output, sheet, cell, number] = args.as_slice() else {
        eprintln!("usage: recalculate <input> <output> <sheet> <cell> <number>");
        std::process::exit(2);
    };
    let number: f64 = number.parse()?;
    let input = std::fs::File::open(input)?;
    let output = std::io::BufWriter::new(std::fs::File::create(output)?);
    edit_and_recalculate(input, output, sheet, cell, number)
}
