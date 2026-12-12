//! Opens a workbook, sets B2 of its first sheet to a text, and writes the
//! result to a new file. Every other part of the input is copied unchanged.
//!
//! Run it from the repository's root:
//!
//!     cargo run -p emend --example edit_cell -- <input> <output>

use emend::{CellRef, Value, package::Package};
use std::io::{Read, Seek, Write};

fn edit<R, W>(input: R, output: W) -> Result<(), Box<dyn std::error::Error>>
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
    let cell = CellRef::parse(b"B2").ok_or("not an A1 reference")?;
    book.set_cell(&sheet, cell, Value::Text("checked".into()));
    book.write_to(output)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let [_, input, output] = args.as_slice() else {
        eprintln!("usage: edit_cell <input> <output>");
        std::process::exit(2);
    };
    let input = std::fs::File::open(input)?;
    let output = std::io::BufWriter::new(std::fs::File::create(output)?);
    edit(input, output)
}
