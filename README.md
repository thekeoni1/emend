# emend

emend is a Rust library for changing existing Excel workbooks
(.xlsx files) while keeping everything you did not change. Open a
workbook, edit the cells, styles or sheets you need, and write it
back. Every zip entry the edit did not touch comes back byte for
byte, so the charts, pivot tables, macros and formatting you never
looked at are still there.

## When to use it

Use emend when the workbook already exists and has to survive the
edit:

- A financial model built in Excel, where you fill in inputs and
  the charts, pivot tables and macros must keep working.
- A template someone else designed, which you stamp with data for
  each customer or each month.
- A report pipeline that updates a few cells in a workbook whose
  formatting you do not own.

Most spreadsheet libraries read a workbook into their own model
and write a new file from that model. Anything the model does not
cover is lost or rewritten on the way out. emend parses only the
parts an edit touches and copies the rest unchanged. On a round
trip of 27 real workbooks it left 870 zip entries byte-identical
and dropped none. On the same workbooks openpyxl left 28 identical
and dropped 533 [1], and `umya-spreadsheet` 3.1.1 left 2 identical
and dropped 321 in the 24 it wrote [2].

How it compares with the other Rust crates:

| Crate | Use it to | An existing workbook |
|---|---|---|
| `calamine` | read data out of workbooks | is read and never written |
| `rust_xlsxwriter` | build new workbooks | cannot be opened |
| `umya-spreadsheet` | load, change and save workbooks through its own model | is written again from the model |
| `emend` | edit workbooks surgically | keeps every untouched part byte for byte |

`rust_xlsxwriter` builds spreadsheets and `umya-spreadsheet`
manipulates them. emend edits them surgically: change one cell,
and the rest of that sheet and every other part of the workbook
stay as they were. If you are generating a workbook from nothing,
`rust_xlsxwriter` is the better fit. If you only need the data,
use `calamine`.

The core has the scope of Python's openpyxl and the same limits:
it does not evaluate formulas, render, autofit, or repair
references when rows, columns or sheets change. Reference repair
and column autofit are features you turn on. See "Limits" before
you rely on either.

## Install

emend builds with Rust 1.89 and later [3].

```toml
[dependencies]
emend = "0.2"
```

The core depends on `zip` and `quick-xml` and nothing else. Every
feature is off by default and adds no dependency. To turn features
on, name them:

```toml
[dependencies]
emend = { version = "0.2", features = ["rowcol", "refs", "autofit"] }
```

## Edit a cell

```rust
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
```

The same edit as a program, with a second one that starts a new
workbook, is in `crates/emend/examples/`. Run it from a clone of
the repository, with your own paths for `<input>` and `<output>`:

```sh
cargo run -p emend --example edit_cell -- <input> <output>
```

## Repair references when rows, columns or sheets change

Reference repair needs the features `rowcol` and `refs`. It is off
until you call `set_reference_repair(true)`.

With the repair on, a write takes one insertion, deletion, rename
or removal and no other edit. To make a second change, write the
result and open it again.

This inserts two rows at row 3 of the first sheet. Formulas,
defined names, conditional formats and data validations that
point at the moved cells are rewritten:

```rust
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
```

`delete_rows`, `insert_columns` and `delete_columns` take the same
arguments. `rename_sheet(name, to)` rewrites every reference that
names the sheet. `remove_sheet(name)` writes `#REF!` where a
reference named the removed sheet, as Excel does.

The returned `RepairReport` counts what the repair changed and
what it left as written. What is repaired, what is left and what
is refused is listed in [Reference repair][repair].

## Fit column widths

Column autofit needs the feature `autofit`, which turns on `dates`
and `read`.

Autofit reads the workbook as it was opened. It does not see an
edit you have not written yet, so write your edits first, then
open the result and fit.

```rust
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
```

`autofit_column` fits one column and `fitted_column_width` returns
the width without setting it. Widths are measured from a table of
advance widths of openly licensed fonts, so a fitted width can
differ from Excel's AutoFit. The fonts, the substitutions and the
limits are in [Column autofit][autofit].

## Features

Each cost is in section bytes of a static 32-bit binary, over the
core unless the row says otherwise [4].

| Feature | What it adds | Cost |
|---|---|---|
| `dates` | date arithmetic to and from a cell's serial number | 4840 |
| `rowcol` | row and column insertions and deletions | 76872 |
| `metadata` | defined names, hyperlinks, document properties, protection | 49748 |
| `rules` | data validations and conditional formats | 48888 |
| `tables` | tables | 46196 |
| `comments` | cell comments | 66388 |
| `images` | images | 56956 |
| `richtext` | rich text runs | 13704 |
| `sheetprops` | sheet and print settings | 27092 |
| `read` | typed reads of formats and settings | 113528 |
| `copy` | worksheet copy | 13452 |
| `charts` | charts read, added, formatted and removed; chartsheets | 166680 |
| `refs` | the reference lexer; with `rowcol`, reference repair | 58332 over a build that has `rowcol` |
| `autofit` | column autofit; turns on `dates` and `read` | 104040, or 54000 over a build that has `read` |

`dates` is measured over the styles probe. The core writes and
reads gradient fills and named styles with no feature.

The core itself measures 456360 section bytes over a static 32-bit
binary that already links `zip` and `quick-xml`, 2392 under its
ceiling of 458752 [5].

## Limits

The core:

- It does not evaluate formulas or render.
- An edit to a table's header cell does not change the table's
  column name. Keep the two in step, or Excel repairs the file.
- A sheet that a pivot cache sources is not removed. The write
  refuses it.
- A style edit assumes the styles part carries the font, fill,
  border and cell-style collections and the `cellXfs` entries
  that name them.
- With the repair off, an insertion, deletion or sheet removal
  leaves every reference as it was.
- A removal does not undo a namespace declaration, or an emptied
  relationships part, that an earlier addition wrote. The result
  is valid.

The specs behind these limits are listed in [8].

Reference repair:

- A write takes one shift, rename or removal and no other edit.
- A row or column shift does not move table ranges or drawing and
  chart anchors.
- A shift leaves chart series ranges and pivot cache sources as
  written, and counts them in the report.
- References to a removed sheet's tables are left as written.
- Hyperlink locations that name a removed sheet are left as
  written and counted.
- Text-built references (`INDIRECT`) and references from other
  workbooks are not repaired.
- Sheet names compare without regard to ASCII case only.

Column autofit:

- It does not see edits not yet written.
- Merged, wrapped and rotated cells are not measured. The report
  counts them.
- Row heights are not fitted.
- Widths are measured on substitute fonts. In the Excel check a
  fitted column was within about one digit of Excel's AutoFit,
  with two exceptions described in [Column autofit][autofit] [6].
- A General number in a narrow fitted column may show shortened,
  so a very small number can show as `0`.

The full lists are in [Reference repair][repair] and
[Column autofit][autofit].

## What has been measured

The records behind each figure, and the full results, are in
[Measurements][measurements].

- Fidelity: a round trip of 27 real workbooks, each tool's output
  compared with its own input [1] [2]:

  | Tool | Workbooks written | Entries identical | Entries dropped |
  |---|---|---|---|
  | emend | 27 | 870 | 0 |
  | openpyxl | 27 | 28 | 533 |
  | `umya-spreadsheet` 3.1.1 | 24 | 2 | 321 |

  `umya-spreadsheet` panicked on the other 3 workbooks. It wrote
  26 more entries with the same content under new compression.
- Memory: a round trip of a 1159829654-byte workbook took 2.30 s
  at a peak of 7872 kB. openpyxl ended at its memory cap on the
  same workbook [1].
- Speed: the median wall time per workbook was 0.10 s for emend
  and 0.81 s for openpyxl, openpyxl's including its container's
  start [1].
- LibreOffice opened every output of every editing sample over
  the test corpus [7].
- Excel: in the 0.2.0 check, on a generated set, desktop Excel
  offered no repair on any output of reference repair or autofit.
  The record documents five differences from Excel [6].

The real workbooks used for testing are private. The records name
them by counts and hashes only.

To report a bug or propose a change, see `CONTRIBUTING.md`.

## Licence

Licensed under either the MIT licence (`LICENSE-MIT`) or the Apache
licence (`LICENSE-APACHE`), at your option.

## Sources

1. `records/compare-m6p6-2026-10-24-d88f735.md`
2. `records/compare-umya-2026-12-12-55269ed.md`
3. `records/logs/m9p1-p1/README.md`
4. `records/size-m6p6-2026-10-24-7ac8b74.md`;
   `records/size-m8p2-2026-11-10-8065795.md` for `rowcol` and
   `comments`; `records/logs/m10p5-p4/gate.log` for `refs` and
   `autofit`
5. `records/logs/m10p5-p4/gate.log`
6. `records/excel-check-m10-2026-12-11.md`
7. [Measurements][measurements], "Fidelity", which lists each
   sample's record
8. `specs/0012-styles.md`; `specs/0015-open-checks.md`, Excel-check
   ruling 4; `specs/0045-publish.md`;
   `specs/0048-the-two-refusals.md`, "The pivot cache source", and
   Amendment 1; `specs/0049-excel-check-and-release.md`, ruling F

[repair]: https://github.com/thekeoni1/emend/blob/main/docs/reference-repair.md
[autofit]: https://github.com/thekeoni1/emend/blob/main/docs/autofit.md
[measurements]: https://github.com/thekeoni1/emend/blob/main/docs/measurements.md
