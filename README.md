# emend

emend edits existing Excel workbooks (.xlsx files) from Rust. Open
a workbook, change the cells, styles or sheets you need, and write
it back. Every zip entry the edit did not touch comes back byte
for byte, so the charts, pivot tables, macros and formatting you
never looked at are still there.

## When to use it

Use emend when the workbook already exists and has to survive the
edit: a template someone built in Excel, a report with charts and
pivot tables, a file whose formatting you do not own. emend parses
only the parts an edit touches and copies the rest unchanged. On a
round trip of 27 real workbooks it left 870 zip entries
byte-identical and dropped none
(`records/compare-m6p6-2026-10-24-d88f735.md`).

The other Rust crates do different jobs:

- `calamine` reads workbooks.
- `rust_xlsxwriter` writes new workbooks.
- `umya-spreadsheet` reads a workbook into its own model and
  writes a new file from it
  (`records/decision-architecture.md`, a reading of its 3.1.0
  source; emend has not measured it).

The core depends on `zip` and `quick-xml` and nothing else, and
measures 456360 section bytes over a static 32-bit binary that
already links those two (`records/logs/m10p5-p4/gate.log`). It
streams: a round trip of a 1159829654-byte workbook peaked at
7872 kB of memory
(`records/compare-m6p6-2026-10-24-d88f735.md`).

emend's core has the scope of Python's openpyxl and the same
limits: it does not evaluate formulas, render, or autofit.
Reference repair and column autofit are features built on top of
it. See "What the core leaves out" and "What the features add"
below, and "What has been measured" for the comparison.

## Example

```rust
use emend::{CellRef, Value, package::Package};
use std::io::{Read, Seek, Write};

fn edit<R, W>(input: R, output: W) -> Result<(), Box<dyn std::error::Error>>
where
    R: Read + Seek + 'static,
    W: Write,
{
    let mut book = Package::open(input)?;
    let sheet = book.workbook()?.sheets.first().ok_or("no sheet")?.part.clone();
    let cell = CellRef::parse(b"B2").ok_or("not an A1 reference")?;
    book.set_cell(&sheet, cell, Value::Text("checked".into()));
    book.write_to(output)?;
    Ok(())
}
```

The same edit as a program, with a second one that starts a new
workbook, is in `crates/emend/examples/`; run it with
`cargo run -p emend --example edit_cell -- <input> <output>`.

## Dependencies and features

The core (open, read, edit, write back) depends on `zip` and `quick-xml`
and nothing else. Everything heavier is a Cargo feature, off by default,
with no dependency of its own. Each feature below is named with the spec
that added it and with its size cost, in section bytes over the core
probe it is measured against, from the size record.

The crate builds and passes its tests with Rust 1.89 and later
(`records/logs/m9p1-p1/README.md`). The repository's own gate
and tools use the pinned 1.98.1.

- `dates`, the date arithmetic of `specs/0012-styles.md`: 4840 over the styles probe (`records/size-m6p6-2026-10-24-7ac8b74.md`).
- `rowcol`, the row and column insertions and deletions of `specs/0018-rows-and-columns.md`: 76872 (`records/size-m8p2-2026-11-10-8065795.md`).
- `metadata`, the defined names, hyperlinks, document properties and protection of `specs/0019-names-links-properties-protection.md`: 49748 (`records/size-m6p6-2026-10-24-7ac8b74.md`).
- `rules`, the data validations and conditional formats of `specs/0020-validation-and-conditional-formatting.md`: 48888 (`records/size-m6p6-2026-10-24-7ac8b74.md`).
- `tables`, the tables of `specs/0021-tables.md`: 46196 (`records/size-m6p6-2026-10-24-7ac8b74.md`).
- `comments`, the cell comments of `specs/0022-comments-and-images.md`: 66388 (`records/size-m8p2-2026-11-10-8065795.md`).
- `images`, the images of `specs/0022-comments-and-images.md`: 56956 (`records/size-m6p6-2026-10-24-7ac8b74.md`).
- `richtext`, the rich text runs of `specs/0024-rich-text.md`: 13704 (`records/size-m6p6-2026-10-24-7ac8b74.md`).
- `sheetprops`, the sheet and print settings of `specs/0025-sheet-and-print-settings.md`: 27092 (`records/size-m6p6-2026-10-24-7ac8b74.md`).
- `read`, the typed reads of `specs/0027-read-back.md`, widened by `specs/0032-read-breadth-styles.md` and `specs/0033-read-breadth-survey.md`: 113528 (`records/size-m6p6-2026-10-24-7ac8b74.md`).
- `copy`, the worksheet copy of `specs/0028-images-and-comments-second-half.md`: 13452 (`records/size-m6p6-2026-10-24-7ac8b74.md`).
- `charts`, the chart reads and writes of `specs/0034-charts-read.md`, `specs/0035-charts-write-first-set.md` and `specs/0036-charts-write-second-set.md`, with the chartsheets, chart kinds and formatting, analytic chart elements and chart text and in-place edits of `specs/0038-chartsheets.md`, `specs/0039-chart-kinds-and-formatting.md`, `specs/0040-analytic-chart-elements.md` and `specs/0041-chart-text-and-edits.md`: 166680 (`records/size-m6p6-2026-10-24-7ac8b74.md`).
- `refs`, the reference lexer of `specs/0054-reference-lexer.md`, which with `rowcol` gives the reference repair of `specs/0055-reference-repair-rows-columns.md` and `specs/0056-reference-repair-sheets.md`: 58332 over a build that has `rowcol` (`records/logs/m10p5-p4/gate.log`).
- `autofit`, the column autofit of `specs/0057-autofit.md`, which turns on `dates` and `read`: 104040 over the core probe, and 54000 over a build that has `read` (`records/logs/m10p5-p4/gate.log`).

The core itself writes and reads gradient fills and named styles, `specs/0042-gradient-fills-and-named-styles.md`, with no feature; the size record's `probe-emend-fullstyles-write-xml` adds a gradient fill and a named style among its styles (`records/size-m6p6-2026-10-24-7ac8b74.md`).

## Building and testing

The toolchain is pinned in `rust-toolchain.toml`, and every change is
built and tested for the host and for the static target that file names,
since the core is meant to be embedded in small, static binaries
(`records/toolchain-2026-09-15.md`). The gate, `scripts/check.sh`, runs
every step, both targets included:

```sh
# the toolchain and the targets: records/toolchain-2026-09-15.md
cargo build --workspace --all-targets
cargo test --workspace
cargo test --workspace --target i686-unknown-linux-musl
cargo test -p emend --all-features
cargo test -p emend --all-features --target i686-unknown-linux-musl
scripts/check.sh
```

## What has been measured

Each sentence here cites the record that holds its figures.

Fidelity: each of the four editing samples (copy a sheet, move an image's anchor, remove an image, size a comment box) ran over the 27 workbooks of the private test corpus, and on the host all 27 outputs were written and opened in LibreOffice, as were all 27 inputs (`records/m3p6-p4-copy-2026-10-08-9cfd92e.md`, `records/m3p6-p4-anchor-2026-10-08-9cfd92e.md`, `records/m3p6-p4-removeimage-2026-10-08-9cfd92e.md`, `records/m3p6-p4-commentbox-2026-10-08-9cfd92e.md`).

Each of Milestone 5 part 5's five chart samples (read the charts, add more chart kinds, add the 3D kinds, add coloured and labelled charts, remove a chart) ran over the same 27 workbooks, and on the host and on the static target all 27 outputs were written and opened in LibreOffice, as were all 27 inputs (`records/m5p5-p4-charts-2026-10-15-a8bfe71.md`, `records/m5p5-p4-chartmore-2026-10-15-a8bfe71.md`, `records/m5p5-p4-chart3d-2026-10-15-a8bfe71.md`, `records/m5p5-p4-chartlabels-2026-10-15-a8bfe71.md`, `records/m5p5-p4-removechart-2026-10-15-a8bfe71.md`).

Each of Milestone 6's six samples (add a chartsheet, format chart series, set chart axes, give chart text its properties, give cells gradient fills, add a named style) ran over the same 27 workbooks, and on the host and on the static target all 27 outputs were written and opened in LibreOffice, as were all 27 inputs (`records/m6p1-p3-chartsheet-2026-10-19-4cc4f2e.md`, `records/m6p2-p3-chartformat-2026-10-20-50a3989.md`, `records/m6p3-p3-chartaxis-2026-10-21-0707236.md`, `records/m6p4-p3-charttext-2026-10-22-1cc0de4.md`, `records/m6p5-p3-gradient-2026-10-23-fe280ff.md`, `records/m6p5-p3-namedstyle-2026-10-23-fe280ff.md`).

In the copy sample, 784 of the 917 zip entries on the host came back byte for byte: the entries the copy did not touch (`records/m3p6-p4-copy-2026-10-08-9cfd92e.md`).

Of the 1093 output files the crate's and the copy tool's tests keep, LibreOffice opened 1082; the record's own sections explain the eleven it did not (`records/m3p6-open-2026-10-08-9cfd92e.md`).

Size: the core's budget figure, the core probe over a binary that links only `zip` and `quick-xml`, is 456360 section bytes, 2392 under the ceiling of 458752, at the 0.2.0 manifest (`records/logs/m10p5-p4/gate.log`); the 0.1.2 manifest measured 456264 (`records/logs/m9p3-p1/gate.log`).

Speed and memory: on generated workbooks up to a 5025024826-byte sheet entry, the streaming samples peaked between 7400 and 8004 kB on every tier they completed, and throughput ran from 2.9 to 4.8 MB/s on the host and from 1.9 to 3.2 MB/s on the static target, the largest tier's figures including the raw-copy samples, whose rewriting samples ran at 1.8 to 3.7 MB/s (`records/scale-m3p1-2026-10-02-6578925.md`). In Milestone 6's rerun of the tiers, emend's roundtrip of the tier c workbook, 1159829654 bytes, took 2.30 s at a peak of 7872 kB on the host and 3.60 s at a peak of 7560 kB on the static target, and of the tier d workbook, 201769244 bytes, 0.40 s on each (`records/compare-m6p6-2026-10-24-d88f735.md`).

Comparison with openpyxl: over the 27 workbooks and the sixteen ops of the comparison, each tool's output compared with its input, emend on the host and on the static target and openpyxl each wrote 27 of 27 outputs for every op, and LibreOffice opened every one (`records/compare-m6p6-2026-10-24-d88f735.md`). On the roundtrip emend left 870 zip entries byte-identical and dropped none, where openpyxl left 28 identical and dropped 533 (`records/compare-m6p6-2026-10-24-d88f735.md`). The median wall time per workbook was 0.10 s for emend on the host and 0.81 s for openpyxl on every op, openpyxl's including its container's start, and the roundtrip's largest peak RSS was 7992 kB for emend on the host and 674516 kB for openpyxl (`records/compare-m6p6-2026-10-24-d88f735.md`). On the scale tiers emend completed every run, and openpyxl ended at its memory cap on the tier c roundtrip, exit 137 after 290.83 s at a peak of 16554684 kB (`records/compare-m6p6-2026-10-24-d88f735.md`).

Excel: Microsoft Excel was asked to open the 6018 files of Milestone 7 part 1's check, every sample's outputs on the private test corpus and the outputs the crate's tests keep with their inputs: on the corpus 1528 passed and 32 needed a repair, of the kept outputs 1864 passed and 365 were refused, and of their inputs 1874 passed and 355 were refused; Milestone 7 part 2 fixed five of the causes and documented the rest as limits (`records/excel-check-m7-2026-10-26.md`).

After the fixes, Microsoft Excel was asked to open the 4640 files of Milestone 7 part 2's check, six samples' outputs over the 27 workbooks and the outputs the crate's tests keep with their inputs: on the corpus 159 passed and 3 needed a repair, the two documented limits' three outputs, opened by hand with a repair offered; of the kept outputs 1878 passed and 361 were refused, and of their inputs 1881 passed and 358 were refused (`records/excel-check-m7p2-2026-10-28.md`).

After Milestone 8's changes, Microsoft Excel was asked to open the 4848 files of Milestone 8 part 3's check, eight samples' outputs over the 39 workbooks and the outputs the crate's tests keep with their inputs: on the corpus 311 passed and 1 needed a repair, the documented limit of a removed sheet's references, opened by hand with a repair offered; of the kept outputs 1905 passed and 363 were refused, and of their inputs 1907 passed and 361 were refused (`records/excel-check-m8-2026-11-12.md`).

Milestone 10's check ran in desktop Excel on a generated, fictional set, in two rounds, and compared emend's outputs with Excel's own edits of the same inputs. In round 2, after two fixes that round 1 led to, Excel offered no repair on any output (`records/excel-check-m10-2026-12-11.md`). The record documents five differences. A rename rewrites hyperlink locations to the new name, where Excel's own rename can leave the old one. A chart series on a removed sheet is written `#REF!`, and Excel appears to drop that series when it opens the file. A fitted column can be narrower than Excel's AutoFit, within about one digit in this check apart from the next two cases, and a General number may then show shortened, so a very small number can show as `0`. A negative date's column is fitted narrow, and Excel shows number signs for it at either width. An indented column was 1.14 digits narrower than Excel's fit in Calibri.

## What the core leaves out

The core does not evaluate formulas, render, autofit, or fix up references
when rows or columns are inserted or deleted. These are openpyxl's limits
too, and the core keeps them on purpose.

A cell edit on a table's header row changes the cell and not the table's
column name; the two must be kept in step by the caller, or Excel repairs
the file. With the reference repair off, a sheet removed leaves every
reference to it, and to its tables, in other sheets' formulas and defined
names as they were, as insertions and deletions then leave references
(`specs/0045-publish.md`). With it on, the repair rewrites sheet
qualifiers alone, so a reference to the removed sheet's tables is still
left. A sheet a pivot cache
sources is not removed: the core refuses a sheet a cache names by its
`sheet` attribute, the feature `tables` a sheet holding a table a cache
names, and the feature `metadata` a sheet a cache's defined name is
qualified with (`specs/0048-the-two-refusals.md`, "The pivot cache source",
and Amendment 1). A style edit assumes
the styles part carries the font, fill, border and cell-style collections
and the `cellXfs` entries that name them (`specs/0012-styles.md`;
`specs/0015-open-checks.md`, Excel-check ruling 4). A removal does not
undo a namespace declaration, or an emptied relationships part, that an
earlier addition wrote; the result is valid
(`specs/0049-excel-check-and-release.md`, ruling F).

## What the features add

The features `rowcol`, `refs` and `autofit` add reference repair and
column autofit on top of the core. Each is off by default.

Reference repair needs `rowcol` and `refs` together. With both,
`Package::set_reference_repair(true)` makes a row or column
insertion or deletion rewrite the references that point at the cells it
moves: in the cell formulas of every worksheet, in conditional format and
data validation formulas, and in defined names. It is off until called. A
write with it on takes one insertion, deletion, rename or removal and no
other edit, and refuses anything else with "reference repair takes one
insertion, deletion, rename or removal and no other edit per write"; a
caller that wants more writes again. A formula it cannot read stops the
write with "a cell formula could not be read for reference repair", "a
defined name could not be read for reference repair" or "a rule formula
could not be read for reference repair". Sheet names compare without
regard to ASCII case only. A reference wholly inside deleted rows or
columns becomes `#REF!` and an area partly inside is cut to what survives,
a reference covering the whole axis of the edit (rows 1 to
1048576, or columns A to XFD) is left as written, and a changed formula sets
`fullCalcOnLoad`. A conditional format or data validation whose first cell
is deleted while its range survives has its formula moved to the new first
cell. In the Excel check, Excel's own deletion of that first row gave the
rule and the validations the same formulas and ranges as emend's output
(`records/logs/m10p5-p3/compare-round2.txt`, case 4). A shift
leaves as written chart series ranges, pivot cache sources, the `extLst`
forms of conditional formats, data validations and sparklines, references
qualified with a sheet range or an external workbook, and the formulas of
macro sheets. `Package::write_to_reporting` counts the chart parts and
pivot caches that name the shifted sheet, finding them by the content
types' `Override` elements alone, the `extLst` rules of the shifted sheet,
and the references qualified with a sheet range. A data
table's `r1` and `r2` are repaired as references
(`specs/0055-reference-repair-rows-columns.md`).

With the repair on, `Package::rename_sheet` rewrites each qualifier that
names the sheet to the new name: in the cell, conditional format and
data validation formulas of every worksheet, in defined names, in each
hyperlink location that reads as one reference, in chart series formulas
(`c:f`) and in the `sheet` of a pivot cache's `worksheetSource`. A rename
sets no `fullCalcOnLoad` (`specs/0056-reference-repair-sheets.md`).

`Package::remove_sheet` writes Excel's own forms, in the formulas and
defined names that remain and in chart series formulas. A reference
qualified with the removed sheet becomes `#REF!` whole, so `Data!A1`
reads `#REF!` and `SUM(Data!B2:B4)` reads `SUM(#REF!)`. A sheet range
with the removed sheet at one end has that end moved to the neighbouring
worksheet toward the other end, so `SUM(First:Data!B2)` reads
`SUM(First!B2)` when `Data` is the worksheet next after `First`.
A sheet range with the
removed sheet at both ends becomes `#REF!` whole, and one with the
removed sheet strictly between its ends is left. A removal sets
`fullCalcOnLoad` when a cell, rule or name text changed; a chart
series formula's rewrite alone sets nothing, and the chart's cached
values are left (`specs/0058-excel-check-and-release-0-2-0.md`, rulings
H 3 and I; `records/logs/m10p5-p3a/README.md`). A move repairs nothing. The
`RepairReport` that `Package::write_to_reporting` returns counts what
the repair changed and what it left as written.

Over the 39 workbooks of the
private test corpus, each sheet was renamed to a name that needs quotes
and holds an apostrophe, then back: of 112 tried, 111 were written and 1
was refused on the way back. Of 277379 texts compared (cell, conditional
format and data validation formulas, defined names, hyperlink locations,
chart series formulas and pivot cache sources), 277371 came back equal
and 8 differed only in the ASCII case of the sheet's name. Each sheet
was also removed: of 112 tried, 99 were written and 13 refused, and
LibreOffice opened all 99 outputs
(`records/logs/m10p3-p2/README.md`). With Excel's forms, the same
removals wrote the same 99, rewrote 11 chart series formulas, and
LibreOffice opened all 99 outputs (`records/logs/m10p5-p3a/README.md`).

LibreOffice made the same edits for comparison, on part 2's sample of
37 corpus workbooks and 5 generated ones, one sheet each. Of the 84
renames and removals, emend wrote 69 and refused 15 removals, which
LibreOffice was not asked to make, and LibreOffice opened all 69 of
emend's outputs. On the corpus renames, 263757 of 263773 texts compared
were equal. The other 16 are hyperlink locations: emend writes the new
name, and LibreOffice keeps a sheet name its workbook does not hold.
LibreOffice does not write back 21 other locations at all. On the corpus
removals, 2232 of 2403 texts were equal, and all 171 others differed the
same way: LibreOffice writes `#REF!` for the whole reference, where
emend then kept the cell after `#REF!` (`records/logs/m10p3-p3/README.md`).
emend now writes `#REF!` whole, as Excel's own saved removal did in the
cells read (`records/excel-check-m10-2026-12-11.md`); this comparison
was not made again.

The sheet repair has these limits. As above, sheet names compare without
regard to ASCII case only. On a rename, a reference qualified with a
sheet range (`Jan:Mar!A1`) is left as written and counted. On a removal,
hyperlink locations that name the sheet are left as written and counted.
A cached copy of a sheet's name in a chart part, outside its series
formulas, is left. The new name is quoted by the rule of `specs/0056`,
ruling A 1, which may differ from Excel's in style. The `extLst` forms of
rules and chartex parts are left. With `refs` alone the repair does
nothing.

Column autofit needs the feature `autofit`. With it,
`Package::fitted_column_width` returns the width that fits a
column to what its cells show, `Package::autofit_column` sets it, and
`Package::autofit_columns` sets every column that holds a measured cell
and returns an `AutofitReport` of what it counted. `autofit::text_width`
measures one text. Each cell's text is measured from a table of advance
widths in the crate, taken from the regular and bold faces of five
families: Carlito and Liberation Sans, Serif and Mono, under the SIL Open
Font License 1.1, and DejaVu Sans, under the Bitstream Vera licence with
its changes in the public domain. The table holds widths and no font
software. Calibri and Carlito are measured with Carlito; Arial, Helvetica
and Liberation Sans with Liberation Sans; Times New Roman, Times and
Liberation Serif with Liberation Serif; Courier New, Courier and
Liberation Mono with Liberation Mono; DejaVu Sans and Bitstream Vera Sans
with DejaVu Sans. Calibri Light, Aptos and Aptos Narrow are measured with
Carlito's widths, Helvetica Neue and Arial Narrow with Liberation Sans's,
Cambria and Georgia with Liberation Serif's, Consolas with Liberation
Mono's, and Verdana and Tahoma with DejaVu Sans's; these, and any other
name, which is measured with Liberation Sans, are counted as substituted.
A column's width is the widest cell's pixels plus 5 over the default
font's maximum digit width, truncated to 1/256, as ECMA-376 gives it
(`specs/0057-autofit.md`).

The fit has these limits. It reads the worksheet as the input holds it,
so a cell or style edit not yet written is not seen: write, open and fit,
or use `text_width`. A cell merged across columns, a wrapped cell and a
rotated one are not measured; the report counts them. Row heights are not
fitted. General and the fixed, thousands, percent, currency, date and time
formats are rendered; any other format is estimated from the length of
its code. Month and day names are English.

Over the 39 workbooks of the private test corpus, `autofit_columns` ran
on all 112 worksheets and refused none. The corpus holds 12 columns whose
stored width carries `bestFit`. Each was fitted and compared with that
width, in digit widths: 6 came within 1, 4 more within 5, and 2 were more
than 5 apart; 5 fitted wider and 7 narrower. The 2 far apart are each
fitted to a long string in a substituted font, and fitted wider. A stored
width may be older than the cells beside it. Of those columns' 155 cells
with a value, 2 are merged; of the 153 measured, 101 are in a substituted
font and 31 in an estimated format. On part 2's
sample of 37 corpus workbooks, one sheet each, `autofit_columns` was
written and LibreOffice opened every output. In 35 the fitted sheet
differed from its input in its `<cols>` element alone, every other entry
byte-identical; in the other 2 no column was set and the output was
identical (`records/logs/m10p4-p3/README.md`). Excel's own AutoFit is
compared in "What has been measured" above.

### Limits of 0.2.0

- A row or column shift does not move table ranges or drawing and chart
  anchors (`specs/0058-excel-check-and-release-0-2-0.md`, decision 3).
- With the repair on, a write takes one shift, rename or removal and no
  other edit.
- Autofit does not see edits not yet written. Write, open and fit.
- Widths are measured on substitute fonts, so a fitted width can differ
  from Excel's (`records/excel-check-m10-2026-12-11.md`).
- Hyperlink locations that name a removed sheet are left as written.

To report a bug or propose a change, see `CONTRIBUTING.md`.

## Licence

Licensed under either the MIT licence (`LICENSE-MIT`) or the Apache
licence (`LICENSE-APACHE`), at your option.
