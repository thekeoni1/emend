# emend-calc

emend-calc recalculates the formulas of an .xlsx workbook that an edit
feeds. It reads the workbook through `emend`, applies your edits, works
out the value of every formula cell they reach, and records each value
beside its formula, so the file opens with the new results.

It evaluates 141 functions: the 52 a test corpus of real workbooks
uses, and 89 more checked in desktop Excel. A formula it cannot evaluate
keeps its cached value and is named in the report. The full description,
the list of functions with what proves each one, and the limits are in
`docs/calculation.md` in the repository:
<https://github.com/thekeoni1/emend/blob/main/docs/calculation.md>.

## Recalculate after an edit

This sets one cell to a number and recalculates the formulas it feeds.
It is the function of `examples/recalculate.rs` without the comment and
the lines that print the flag:

```rust
use emend::CellRef;
use emend::package::Package;
use emend_calc::recalc::{self, Edit, To};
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
    let report = recalc::recalculate(&mut book, &[edit], None)?;
    let (written, kept) = (report.written.len(), report.kept.len());
    println!("{written} written, {kept} kept");
    book.write_to(output)?;
    Ok(())
}
```

Run the program from a clone of the repository, with your own paths:

```sh
cargo run -p emend-calc --example recalculate -- <input> <output> <sheet> <cell> <number>
```

`recalculate` records the edit and the new values; `write_to` writes
them. A formula it does not compute keeps its cached value and is listed
in `report.kept`. When any formula fed was not computed, the report's
`flag` is `Set` and the workbook asks Excel to recalculate on open. The
last argument is the date and time `NOW` returns; `TODAY` takes its
date. With `None`, a formula that calls either is not computed.

## Install

```toml
[dependencies]
emend = "0.4"
emend-calc = "0.4"
```

emend-calc builds with Rust 1.89 and later. It depends on `emend` and
nothing else, and turns on the `emend` features it needs (`refs`,
`dates`, `numfmt`, `metadata`, `tables`, `cache`).

emend-calc's interface uses types of `emend`, such as `Package` and
`CellRef`. Before 1.0, a minor release of either crate may change the
interface.

## Licence

Licensed under either the MIT licence (`LICENSE-MIT`) or the Apache
licence (`LICENSE-APACHE`), at your option.
