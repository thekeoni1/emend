# Column autofit

Column autofit sets a column's width to fit what its cells show.
It needs the feature `autofit`, which turns on `dates`, `read` and
`numfmt`. A number's text comes from the `numfmt` renderer, the one
`emend-calc`'s `TEXT` uses.

```toml
[dependencies]
emend = { version = "0.3", features = ["autofit"] }
```

The fit reads the worksheet as the input holds it. A cell or style
edit you have not written yet is not seen. Write your edits, open
the result and fit, or measure a text yourself with
`autofit::text_width`.

## The calls

- `Package::autofit_columns(&sheet)` sets every column that holds
  a measured cell and returns an `AutofitReport` of what it
  counted.
- `Package::autofit_column` sets one column.
- `Package::fitted_column_width` returns the width that fits a
  column, and sets nothing.
- `autofit::text_width` measures one text.

```rust
let report = book.autofit_columns(&sheet)?;
println!("{} columns set", report.columns_set);
book.write_to(output)?;
```

The report counts the columns set and the cells measured. It also
counts the cells that were merged, wrapped or rotated, the cells
in an estimated format and the cells in a substituted font.

## How a width is measured

Each cell's text is measured from a table of advance widths in the
crate. A column's width is the widest cell's pixels plus 5 over
the default font's maximum digit width, truncated to 1/256, as
ECMA-376 gives it [1].

The table holds widths and no font software. The widths come from
the regular and bold faces of five families:

- Carlito and Liberation Sans, Serif and Mono, under the SIL Open
  Font License 1.1,
- DejaVu Sans, under the Bitstream Vera licence with its changes
  in the public domain.

Each of these fonts is measured with the family beside it:

| Font in the workbook | Measured with |
|---|---|
| Calibri, Carlito | Carlito |
| Arial, Helvetica, Liberation Sans | Liberation Sans |
| Times New Roman, Times, Liberation Serif | Liberation Serif |
| Courier New, Courier, Liberation Mono | Liberation Mono |
| DejaVu Sans, Bitstream Vera Sans | DejaVu Sans |

These fonts are measured with another family's widths and counted
as substituted:

| Font in the workbook | Measured with |
|---|---|
| Calibri Light, Aptos, Aptos Narrow | Carlito |
| Helvetica Neue, Arial Narrow | Liberation Sans |
| Cambria, Georgia | Liberation Serif |
| Consolas | Liberation Mono |
| Verdana, Tahoma | DejaVu Sans |
| any other name | Liberation Sans |

General and the fixed, thousands, percent, currency, date and time
formats are rendered. Any other format is estimated from the
length of its code. Month and day names are English.

## Limits

- The fit does not see edits not yet written. Write, open and fit.
- A cell merged across columns, a wrapped cell and a rotated one
  are not measured. The report counts them.
- Row heights are not fitted.
- Widths are measured on substitute fonts, so a fitted width can
  differ from Excel's [2].
- A format code with a comma after the decimal point, which Excel
  reads as scaling by 1000, is rendered with the comma written out,
  so such a cell is measured on a text Excel does not show [3].

The 0.2.0 Excel check compared fitted widths with Excel's own
AutoFit and documents these differences [2]:

- A fitted column can be narrower than Excel's AutoFit, within
  about one digit in this check apart from the next two cases. A
  General number may then show shortened, so a very small number
  can show as `0`.
- A negative date's column is fitted narrow, and Excel shows
  number signs for it at either width.
- An indented column was 1.14 digits narrower than Excel's fit in
  Calibri.

## What has been measured

The figures for autofit over the test corpus are in
[Measurements](measurements.md#column-autofit).

## Sources

1. `specs/0057-autofit.md`
2. `records/excel-check-m10-2026-12-11.md`
3. `specs/0064-calc-functions-second-set.md`, planning's ruling H 2
