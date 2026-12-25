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
and dropped 321 in the 24 it wrote [2]. `office_oxide` 0.1.17 also
edits in place and dropped none: it writes a new zip, in which 625
entries hold the same content under new compression [13].

How it compares with the other Rust crates:

| Crate | Use it to | An existing workbook |
|---|---|---|
| `calamine` | read data out of workbooks | is read and never written |
| `rust_xlsxwriter` | build new workbooks | cannot be opened |
| `umya-spreadsheet` | load, change and save workbooks through its own model | is written again from the model |
| `office_oxide` | read many Office formats and set cells in an existing file | is written as a new zip that keeps the content of every part but the content types and relationships parts |
| `ironcalc` | calculate: a spreadsheet engine with import and export | is imported into its model and exported from it |
| `emend` | edit workbooks surgically | keeps every untouched part byte for byte |

`rust_xlsxwriter` builds spreadsheets and `umya-spreadsheet`
manipulates them. emend edits them surgically: change one cell,
and the rest of that sheet and every other part of the workbook
stay as they were. If you are generating a workbook from nothing,
`rust_xlsxwriter` is the better fit. If you only need the data,
use `calamine`. `office_oxide` also sets cells in an existing
workbook: in the same measurement it wrote a new zip and kept the
content of every part but the content types part and the
relationships parts, which it wrote again. emend leaves all of
those bytes as they were [13]. If you need a full calculation
engine, use `ironcalc`: it supports far more functions than
`emend-calc`, and it writes a new file from its own model [12].

The core has the scope of Python's openpyxl and the same limits:
it does not evaluate formulas, render, autofit, or repair
references when rows, columns or sheets change. Reference repair
and column autofit are features you turn on. See "Limits" before
you rely on either. Formula calculation is a separate crate,
`emend-calc`, which recalculates the formulas an edit feeds and writes
their values into the file.

## Install

emend and emend-calc build with Rust 1.89 and later [3] [11].

```toml
[dependencies]
emend = "0.4"
```

The core depends on `zip` and `quick-xml` and nothing else. Every
feature is off by default and adds no dependency. To turn features
on, name them:

```toml
[dependencies]
emend = { version = "0.4", features = ["rowcol", "refs", "autofit"] }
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

Column autofit needs the feature `autofit`, which turns on `dates`,
`read` and `numfmt`.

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

## Recalculate formulas after an edit

Add `emend-calc` beside `emend`:

```toml
[dependencies]
emend = "0.4"
emend-calc = "0.4"
```

This sets one cell to a number and recalculates the formulas it
feeds:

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

The same function is in `crates/emend-calc/examples/recalculate.rs`,
where it also prints the flag when `recalculate` sets it:

```sh
cargo run -p emend-calc --example recalculate -- <input> <output> <sheet> <cell> <number>
```

`recalculate` writes each formula it computes with its new value
beside it. A formula it does not compute keeps its cached value and
is listed in the report; then the workbook asks Excel to recalculate
on open. The last argument is the date and time `NOW` returns; `TODAY`
takes its date. With `None`, a formula that calls either is not
computed.

`emend-calc` evaluates 141 functions: the 52 a test corpus of real
workbooks uses, and 89 more the corpus does not call, each checked in
desktop Excel [14]. In the corpus's workbooks that Excel wrote, its
value agreed with Excel's cached value in 1633 of 1640 formula cells.
3 differ, each an area that is exactly a merged range, which
`emend-calc` reads as Excel does when it calculates (see "Limits"); 2
keep their cached value; and 2 are refused as `name_area`, a name over
an area of more than one cell where one value is wanted [11] [15].
Desktop Excel checked each release's functions on a generated set. For
0.3.0 the comparison leaves no difference outside the stated limits
[10]. For 0.4.0 every case Excel read agrees but 21 that differ and 23
that are refused, each a stated limit [14]. Each function, what proves
it, and the full limits are in [Formula calculation][calculation]; 17
of the 89 have such a case and are not named there as proved.

`emend-calc` shows types of `emend` in its interface, such as
`Package` and `CellRef`. Before 1.0, a minor release of either crate
may change the interface.

## Features

Each cost is in section bytes of a static 32-bit binary, over the
core unless the row says otherwise [4].

| Feature | What it adds | Cost |
|---|---|---|
| `dates` | date arithmetic to and from a cell's serial number | 4824 |
| `rowcol` | row and column insertions and deletions | 76792 |
| `metadata` | defined names, hyperlinks, document properties, protection | 52048 |
| `rules` | data validations and conditional formats | 48872 |
| `tables` | tables | 48608 |
| `comments` | cell comments | 66516 |
| `images` | images | 58056 |
| `richtext` | rich text runs | 13640 |
| `sheetprops` | sheet and print settings | 27204 |
| `read` | typed reads of formats and settings | 113224 |
| `copy` | worksheet copy | 13508 |
| `charts` | charts read, added, formatted and removed; chartsheets | 168160 |
| `refs` | the reference lexer; with `rowcol`, reference repair | 7236 alone; 58780 over a build that has `rowcol` [9] |
| `numfmt` | the text a number shows under a format code; turns on `dates` | 52528 over a build that has `dates` [16] |
| `autofit` | column autofit; turns on `dates`, `read` and `numfmt` | 103960, or 53856 over a build that has `read` [16] |
| `cache` | a formula's cached value written beside it, for `emend-calc` | 11420 [11] |

`dates` is measured over the styles probe. The core writes and
reads gradient fills and named styles with no feature.

At the 0.4.0 manifests the core itself measures 456360 section bytes
over a static 32-bit binary that already links `zip` and `quick-xml`,
2392 under its ceiling of 458752, and the `numfmt` and `autofit` rows
are at the same manifests [16]. At 998594b, with the 0.3.0 manifest,
the core measured 456344 [15]; the manifests' change alone moves it by
16 bytes [16]. At 0.2.0 it measured 456360 [5]. Each row's commit is in
[Measurements][measurements].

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

Formula calculation (`emend-calc`):

- Array formulas, references into other workbooks, names outside the
  standard's list and functions beyond the 141 keep their cached value
  and are reported.
- There is no iterative calculation: a cell left on a cycle keeps its
  cached value, and so do the cells that read it.
- `NOW` takes the date and time you pass and `TODAY` its date. Without
  one, a formula that calls either keeps its cached value.
- Near 0: where a formula's outermost operation is `+` or `-`, a
  result whose magnitude is at most 4 times 2^-52 times the larger
  operand's is 0, as Excel gave, and from 8 times it is kept.
  Between 4 and 8 times, and other operations near 0, were not read
  in Excel.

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

The full lists are in [Reference repair][repair],
[Column autofit][autofit] and [Formula calculation][calculation].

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
  | `office_oxide` 0.1.17 | 27 | 2 | 0 |
  | `ironcalc` 0.9.1 | 26 | 0 | 531 |

  `umya-spreadsheet` panicked on the other 3 workbooks. It wrote
  26 more entries with the same content under new compression.
  `office_oxide` wrote 625 more entries with the same content
  under new compression; the 243 it changed are the content types
  part and the relationships parts, and no other part [13].
  `ironcalc` did not import 1 workbook [12].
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
- Excel, formula calculation: in the 0.3.0 check, desktop Excel
  calculated generated cases in two rounds, 1045 in the second. Each
  difference from `emend-calc` was fixed or is a stated limit, and
  the fixed code leaves none against Excel's values of the second
  round [10].
- Excel, formula calculation: in the 0.4.0 check, desktop Excel
  calculated generated cases of the 89 new functions in three rounds.
  With the final code, 21 cases differ from Excel's values and 23 are
  refused, each a stated limit; every other case agrees [14].
- Formula calculation over the test corpus: in the workbooks Excel
  wrote, 1633 of 1640 formula cells agree
  with Excel's cached value [11].
- Formula calculation beside `ironcalc` 0.9.1: of the 263528
  formula cells read in the 39 workbooks, `ironcalc`'s value agreed
  with the cached value in 262042 and `emend-calc`'s in 263043.
  These figures favour `emend-calc`: the test corpus chose 52 of its
  141 functions, and calls none of the other 89, `ironcalc` read
  `TODAY` from the clock on the run day, and 215 of the cells are in a
  workbook `ironcalc` did not import. [Measurements][measurements]
  splits the cells that differ into root and dependent cells [12].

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
4. `records/size-0060-2026-12-12-e629446.md`
5. `records/logs/m10p5-p4/gate.log`
6. `records/excel-check-m10-2026-12-11.md`
7. [Measurements][measurements], "Fidelity", which lists each
   sample's record
8. `specs/0012-styles.md`; `specs/0015-open-checks.md`, Excel-check
   ruling 4; `specs/0045-publish.md`;
   `specs/0048-the-two-refusals.md`, "The pivot cache source", and
   Amendment 1; `specs/0049-excel-check-and-release.md`, ruling F
9. `records/size-m11p2-p1a-2026-12-12-9cda41d.md`
10. `records/excel-check-m11-2026-12-16.md`
11. `records/logs/m11p6-p4/README.md`
12. `records/compare-ironcalc-2026-12-25-299ff15.md`
13. `records/compare-office-oxide-2026-12-17-df82441.md`
14. `records/excel-check-m12-2026-12-24.md`
15. `records/logs/m12p4-p3/README.md`
16. `records/logs/m12p4-p4/README.md`

[repair]: https://github.com/thekeoni1/emend/blob/main/docs/reference-repair.md
[autofit]: https://github.com/thekeoni1/emend/blob/main/docs/autofit.md
[measurements]: https://github.com/thekeoni1/emend/blob/main/docs/measurements.md
[calculation]: https://github.com/thekeoni1/emend/blob/main/docs/calculation.md
