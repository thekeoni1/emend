//! Opens a workbook, turns reference repair on, inserts two rows at row 3
//! of its first sheet, and writes the result to a new file. Formulas,
//! defined names, conditional formats and data validations that point at
//! the moved cells are rewritten; the report's count of changed formulas is
//! printed. Every part the insertion does not touch is copied unchanged.
//!
//! It needs the features `rowcol` and `refs`. Run it from the repository's
//! root:
//!
//!     cargo run -p emend --features rowcol,refs --example repair_rows -- <input> <output>

use emend::package::Package;
use std::io::{Read, Seek, Write};

fn insert<R, W>(input: R, output: W) -> Result<(), Box<dyn std::error::Error>>
where
    R: Read + Seek + 'static,
    W: Write,
{
    let mut book = Package::open(input)?;
    let sheet = book
        .workbook()?
        .sheets
        .first()
        .ok_or("no sheet")?
        .part
        .clone();
    book.set_reference_repair(true);
    book.insert_rows(&sheet, 3, 2)?;
    let report = book.write_to_reporting(output)?;
    println!("{} formulas changed", report.formulas_changed);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let [_, input, output] = args.as_slice() else {
        eprintln!("usage: repair_rows <input> <output>");
        std::process::exit(2);
    };
    let input = std::fs::File::open(input)?;
    let output = std::io::BufWriter::new(std::fs::File::create(output)?);
    insert(input, output)
}
