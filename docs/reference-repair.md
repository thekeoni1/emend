# Reference repair

Reference repair rewrites the references that an edit would
otherwise break. When you insert or delete rows or columns, rename
a sheet or remove one, the formulas, defined names and rules that
point at what moved are rewritten to match.

It needs the features `rowcol` and `refs` together. With `refs`
alone the repair does nothing. It is off until you call
`Package::set_reference_repair(true)`.

```toml
[dependencies]
emend = { version = "0.2", features = ["rowcol", "refs"] }
```

## One edit per write

With the repair on, a write takes one insertion, deletion, rename
or removal and no other edit. Anything else is refused with
"reference repair takes one insertion, deletion, rename or removal
and no other edit per write". To make a second change, write the
result, open it and edit again.

A formula the repair cannot read stops the write. The error is one
of:

- "a cell formula could not be read for reference repair"
- "a defined name could not be read for reference repair"
- "a rule formula could not be read for reference repair"

## Inserting and deleting rows and columns

`insert_rows`, `delete_rows`, `insert_columns` and
`delete_columns` each take the sheet's part, the position and a
count:

```rust
book.set_reference_repair(true);
book.insert_rows(&sheet, 3, 2)?;
let report = book.write_to_reporting(output)?;
```

The shift rewrites the references that point at the cells it
moves [1]:

- in the cell formulas of every worksheet,
- in conditional format and data validation formulas,
- in defined names,
- in a data table's `r1` and `r2`.

These rules apply:

- A reference wholly inside deleted rows or columns becomes
  `#REF!`.
- An area partly inside deleted rows or columns is cut to what
  survives.
- A reference covering the whole axis of the edit (rows 1 to
  1048576, or columns A to XFD) is left as written.
- A changed formula sets `fullCalcOnLoad`, so Excel recalculates
  when it opens the file.
- A conditional format or data validation whose first cell is
  deleted while its range survives has its formula moved to the
  new first cell. In the Excel check, Excel's own deletion of that
  first row gave the rule and the validations the same formulas
  and ranges as emend's output [2].

A shift leaves these as written:

- chart series ranges,
- pivot cache sources,
- the `extLst` forms of conditional formats, data validations and
  sparklines,
- references qualified with a sheet range or an external workbook,
- the formulas of macro sheets,
- references inside text that a function turns into a reference,
  such as the argument of `INDIRECT` [1].

A shift does not move table ranges or drawing and chart
anchors [3].

## Renaming a sheet

With the repair on, `Package::rename_sheet(name, to)` rewrites
each qualifier that names the sheet to the new name [4]:

- in the cell, conditional format and data validation formulas of
  every worksheet,
- in defined names,
- in each hyperlink location that reads as one reference,
- in chart series formulas (`c:f`),
- in the `sheet` of a pivot cache's `worksheetSource`.

A rename sets no `fullCalcOnLoad`. A reference qualified with a
sheet range (`Jan:Mar!A1`) is left as written and counted. The new
name is quoted by the rule of `specs/0056`, ruling A 1, which may
differ from Excel's in style.

## Removing a sheet

`Package::remove_sheet(name)` writes Excel's own forms, in the
formulas and defined names that remain and in chart series
formulas [5]:

- A reference qualified with the removed sheet becomes `#REF!`
  whole. `Data!A1` reads `#REF!` and `SUM(Data!B2:B4)` reads
  `SUM(#REF!)`.
- A sheet range with the removed sheet at one end has that end
  moved to the neighbouring worksheet toward the other end.
  `SUM(First:Data!B2)` reads `SUM(First!B2)` when `Data` is the
  worksheet next after `First`.
- A sheet range with the removed sheet at both ends becomes
  `#REF!` whole.
- A sheet range with the removed sheet strictly between its ends
  is left.

A removal sets `fullCalcOnLoad` when a cell, rule or name text
changed. A chart series formula's rewrite alone sets nothing, and
the chart's cached values are left.

A sheet that a pivot cache sources is not removed. The core
refuses a sheet a cache names by its `sheet` attribute, the
feature `tables` a sheet holding a table a cache names, and the
feature `metadata` a sheet a cache's defined name is qualified
with [6].

A move repairs nothing.

## The report

`Package::write_to_reporting` writes the workbook and returns a
`RepairReport`, which counts what the repair changed and what it
left as written. For a shift, the report counts:

- the chart parts and pivot caches that name the shifted sheet,
  found by the content types' `Override` elements alone,
- the `extLst` rules of the shifted sheet,
- the references qualified with a sheet range.

## Limits

- A write takes one shift, rename or removal and no other edit.
- A row or column shift does not move table ranges or drawing and
  chart anchors [3].
- Sheet names compare without regard to ASCII case only.
- On a rename, a reference qualified with a sheet range is left
  as written and counted.
- On a removal, hyperlink locations that name the sheet are left
  as written and counted.
- The repair rewrites sheet qualifiers alone, so a reference to a
  removed sheet's tables is left.
- A cached copy of a sheet's name in a chart part, outside its
  series formulas, is left.
- The `extLst` forms of rules and chartex parts are left.
- With the repair off, an insertion, a deletion or a sheet
  removal leaves every reference as it was [7].

Two differences from Excel's own edits came out of the 0.2.0
Excel check [8]:

- A rename rewrites hyperlink locations to the new name, where
  Excel's own rename can leave the old one.
- A chart series on a removed sheet is written `#REF!`, and Excel
  appears to drop that series when it opens the file.

## What has been measured

The figures for the sheet repair over the test corpus, and the
comparison with LibreOffice's own renames and removals, are in
[Measurements](measurements.md#reference-repair).

## Sources

1. `specs/0055-reference-repair-rows-columns.md`
2. `records/logs/m10p5-p3/compare-round2.txt`, case 4
3. `specs/0058-excel-check-and-release-0-2-0.md`, decision 3
4. `specs/0056-reference-repair-sheets.md`
5. `specs/0058-excel-check-and-release-0-2-0.md`, rulings H 3 and
   I; `records/logs/m10p5-p3a/README.md`
6. `specs/0048-the-two-refusals.md`, "The pivot cache source", and
   Amendment 1
7. `specs/0045-publish.md`
8. `records/excel-check-m10-2026-12-11.md`
