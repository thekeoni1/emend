//! Opens a workbook, fits the width of every column of its first sheet to
//! the cells it holds, and writes the result to a new file. The count of
//! columns set is printed. Every part the fit does not touch is copied
//! unchanged.
//!
//! It needs the feature `autofit`. Run it from the repository's root:
//!
//!     cargo run -p emend --features autofit --example autofit_columns -- <input> <output>

use emend::package::Package;
use std::io::{Read, Seek, Write};

fn fit<R, W>(input: R, output: W) -> Result<(), Box<dyn std::error::Error>>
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
    let report = book.autofit_columns(&sheet)?;
    println!("{} columns set", report.columns_set);
    book.write_to(output)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let [_, input, output] = args.as_slice() else {
        eprintln!("usage: autofit_columns <input> <output>");
        std::process::exit(2);
    };
    let input = std::fs::File::open(input)?;
    let output = std::io::BufWriter::new(std::fs::File::create(output)?);
    fit(input, output)
}
