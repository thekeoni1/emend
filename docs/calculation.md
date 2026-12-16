# Formula calculation

The crate `emend-calc` recalculates the formulas of a workbook that
an edit feeds. It reads the workbook through `emend`, applies your
edits, computes every formula cell they reach, and records each new
value beside its formula, so the file opens with current results.

```toml
[dependencies]
emend = "0.3"
emend-calc = "0.3"
```

`emend-calc` builds with Rust 1.89 and later. It turns on the
`emend` features it needs: `refs`, `dates`, `numfmt`,
`metadata`, `tables` and `cache`.

Its interface shows types of `emend`, such as `Package`,
`CellRef` and `DateTime`. Before 1.0, a minor release of either
crate may change the interface.

## The call

`recalc::recalculate(&mut package, &edits, today)` takes the opened
package, a list of edits and the date `TODAY` returns. Each `Edit`
names a worksheet, a cell, and a number, text, boolean or new
formula for it; the last edit for a cell wins. The example program
`crates/emend-calc/examples/recalculate.rs` shows one edit.

The call records; `Package::write_to` writes. It records:

- the edits;
- each formula cell the edits feed, with its new value as the cached
  value beside the formula (the `emend` feature `cache`);
- nothing for a cell the edits do not feed, which keeps its bytes.

It returns a `Report`: the count of formula cells fed, each cell
written with its value, how many written values equal the value the
cell already cached, each cell fed and not written with its class,
and the flag.

A cell fed and not written keeps its cached value. Its class says
why: `Refused` (the evaluator refused it, by an `eval::Class`),
`Kept` (a formula the crate does not evaluate), `Stale` (it reads,
or has an edge to, a cell not written) or `Unwritable` (a value the
file format cannot carry). When any cell fed is not written, the
call sets `fullCalcOnLoad`, so Excel recalculates the workbook on
open, and the report's flag is `Set` with the count. When every
cell fed is written, the call leaves the flag as it was and the
report's flag is `Untouched`.

The call returns an error, and records nothing, when emend cannot
read the workbook, an edit names no worksheet, an edit names a cell
of a shared, array or data table formula, or the workbook's graph of
references passes 1 << 22 edges.

## The functions

`emend-calc` evaluates 52 functions, the ones a test corpus of real
workbooks uses. Each is proved one of two ways:

- Corpus: a cell of a workbook Excel wrote calls the function, and
  `emend-calc`'s value equals Excel's cached value [1]. 24
  functions.
- Excel check: desktop Excel calculated every case of the function's
  item in a generated set, and each case agrees with `emend-calc` or
  is refused under a limit below [2]. 28 functions. Five cases of
  these items are formulas Excel does not load (F06t024, F12t010,
  F14t044, F18t029 and F18t030); they prove nothing, and their shapes
  are in "Formulas Excel does not load".

| Function | Proved by | Excel check item |
|---|---|---|
| `IF` | corpus |  |
| `IFERROR` | corpus |  |
| `AND` | corpus |  |
| `NOT` | Excel check | F01 |
| `TRUE` | Excel check | F02 |
| `FALSE` | Excel check | F03 |
| `NA` | corpus |  |
| `ISNUMBER` | corpus |  |
| `CHOOSE` | corpus |  |
| `ABS` | Excel check | F04 |
| `MOD` | Excel check | F05 |
| `ROUND` | Excel check | F06 |
| `SUM` | corpus |  |
| `AVERAGE` | Excel check | F07 |
| `MIN` | Excel check | F08 |
| `MAX` | Excel check | F09 |
| `COUNTA` | Excel check | F10 |
| `LARGE` | Excel check | F11 |
| `RANK` | Excel check | F12 |
| `SUBTOTAL` | corpus |  |
| `SUMPRODUCT` | Excel check | F13 |
| `SUMIF` | corpus |  |
| `SUMIFS` | corpus |  |
| `COUNTIF` | Excel check | F14 |
| `COUNTIFS` | Excel check | F15 |
| `AVERAGEIF` | Excel check | F16 |
| `INDEX` | corpus |  |
| `MATCH` | corpus |  |
| `VLOOKUP` | corpus |  |
| `ROW` | corpus |  |
| `ROWS` | Excel check | F17 |
| `COLUMN` | corpus |  |
| `OFFSET` | Excel check | F18 |
| `DATE` | corpus |  |
| `DAY` | corpus |  |
| `MONTH` | corpus |  |
| `YEAR` | corpus |  |
| `WEEKDAY` | corpus |  |
| `EDATE` | Excel check | F19 |
| `EOMONTH` | Excel check | F20 |
| `NETWORKDAYS` | Excel check | F21 |
| `TODAY` | corpus |  |
| `DATEVALUE` | Excel check | F22 |
| `LEFT` | Excel check | F23 |
| `LEN` | Excel check | F24 |
| `LOWER` | corpus |  |
| `UPPER` | Excel check | F25 |
| `TRIM` | Excel check | F26 |
| `VALUE` | corpus |  |
| `TEXT` | corpus |  |
| `PMT` | Excel check | F27 |
| `SLOPE` | Excel check | F28 |

A function outside the 52 keeps its cached value and is reported.

## What keeps its cached value

Each of these is reported in the `Report` and keeps the value the
workbook cached:

- Array formulas, references into other workbooks, names outside the
  standard's list and functions beyond the 52.
- A cell left on a cycle. There is no iterative calculation: the cell
  is refused (`cycle`) and the cells that read it are stale.
- `TODAY`, when the call is given no date, and a text of a day and a
  month name with no year, which needs that date
  (`today_not_given`).
- A cell the edits do not feed: it is read as its cached value.
- A cell with an edge to a refused or stale cell of an earlier part of
  the graph is stale even when evaluating it would not read that cell.
- A name over an area of more than one cell, inside a name's text,
  where one value is wanted, is refused (`name_area`). In the test
  corpus 2 cells that agreed before this rule are refused so [3].

## What the write refuses or flags

- An edit to a sheet that holds an array formula or data table whose
  range emend cannot read is refused when the package is written.
- With such a formula on one sheet, a formula on another sheet that
  reads a cell it fills, with no formula between, is not made stale.
- An edit inside an array formula's range, other than its anchor, is
  refused by emend when the package is written, after the call has
  returned.
- A formula that calls `OFFSET` or `TODAY` is fed by every edit. In
  a workbook holding a kept formula that calls `INDIRECT`, `NOW`,
  `RAND`, `RANDBETWEEN`, `RANDARRAY`, `CELL` or `INFO`, every edit
  sets the flag.
- A data table or array formula with no formula text is kept by its
  kind and fed by every edit; a workbook with a data table has the
  flag set by every edit.
- A computed value the file format cannot carry is not written; the
  flag is set and the cells that read it are stale.

## Rules read in Excel

The 0.3.0 Excel check [2] settled these rules. Where the boundary
was not read, the rule says so.

- Results near 0. Where a formula's outermost operation is `+` or
  `-`, a result whose magnitude is at most 4 times 2^-52 times the
  operand larger in magnitude is 0; from 8 times the result is kept.
  Between 4 and 8 was not read. The same holds for `SUM` with
  exactly two arguments that are each one number, and as equality for
  `=` of two numbers; `<>` follows from `=`. The order operators,
  any other `SUM` and an operation that is not outermost keep the
  IEEE result, and Excel's result for them was not read.
- `MOD` is `#NUM!` from a quotient of magnitude 1E15 / 7. The
  boundary was not read.
- A negative number to a power whose reciprocal is an odd whole number
  is computed, as Excel gave for `(-8)^(1/3)`. Other fractional
  powers of a negative number stay `#NUM!`; they were not read.
- A number written as text is in fixed notation through decimal
  exponent 15. Excel was read for 1E15 alone; the rest of exponent 15,
  and exponent 16 and up, were not read.
- In a criterion, `<>` never reads a text cell as a date; `=` does.
  `<>` with a date criterion over a text that reads as the same date
  was not read.
- A text read as a number in arithmetic takes parentheses for a
  negative number and a leading `$`, as an English (United States)
  Excel gave `"(1)"+0` and `"$1"+0`. Criteria were not read with
  these forms, nor a function's number argument given as text in
  them. Thousands separators are not read: a text with them is
  refused.
- A text result is cut at 32767 UTF-16 units. A cut inside a
  surrogate pair was not read.
- An empty value given as an argument, not as a cell of an area, is 0
  to the aggregates read. `SUM`, `MIN` and `MAX` share that rule
  and were not read with it. `AVERAGEIF`'s area is cut at the sheet's
  edge as `SUMIF`'s is; that was not read.
- A cached text with white space at either end is written with
  `xml:space="preserve"`, the form Excel uses for a space. A tab was
  not read back in Excel.
- An area that is exactly a merged range, where one value is needed,
  is `#VALUE!`, as Excel gives. In the test corpus 3 cells differ
  from their cached values by this rule [3].
- A table's "this row" is the calling cell's row, on any sheet.

## Formulas Excel does not load

Excel removes these formulas when it opens a file that holds them, or
opens the file only by repair [2]. `emend-calc` gives each of these
thirteen an error value [3]:

- `=ROUND(` the largest double `,-308)`, `=RANK(3,7)`,
  `=RANK(3,5)`, `=COUNTIF("a","a")`, `=OFFSET(5,1,1)`,
  `=OFFSET(5,0,0)`, `=OFFSET(#N/A,1,1)`,
  `=SUBTOTAL(9,IFERROR(A4,0))`, `=SUBTOTAL(9,5)`,
  `=SUMIF(5,">0")`, `=#REF!A1`, `=ROW(5)`, `=1E999`.

Two more are not computed [3]. `=ABS(1,2)` is refused
(`argument_count`), and `=#FOO!` keeps its cached value because it
does not parse.

## Other limits

- A date text is read by one reader. A text it does not read but
  Excel may read as a date or a time is refused
  (`date_text_not_read`); a text that names no day is `#VALUE!`.
- `TEXT` refuses each format code, and each value under a code,
  where emend's renderer would not give Excel's text
  (`format_code_not_read`).
- A criterion follows Microsoft's documentation of `COUNTIF` and
  `SUMIF`, with the choices the crate's `criteria` rules state;
  the other four functions by criteria share `COUNTIF`'s rules,
  which were read for `COUNTIF` alone.
- A range between an area of the formula's own sheet with no sheet
  name and one that names a sheet is refused (`range_operator`).
- These are refused: the union and intersection operators
  (`union_operator`, `intersection_operator`); an array constant
  (`array`); an argument Excel reads as an array that is computed
  from a reference, a name or a call, since the evaluator has no
  array arithmetic (`array_argument`); an area read cell by cell
  whose cells in use are not known and that holds more than 100000
  cells (`unbounded_area`); a function given too few or too many
  arguments (`argument_count`). `eval::Class` lists every class with
  its key.
- Bounds: a formula nested past 64 levels, a name nested past 16
  levels or past 4096 name texts entered, and an array formula or data
  table filling past 1048576 cells are refused. A graph past 1 << 22
  edges is an error of the call. A part of the graph that holds a
  cycle, of n cells, is tried at most 8n times.

## What has been measured

- The Excel check of 0.3.0 [2]. Round 1 read 389 of 1003 cases and
  found six differences; four were fixed before round 2. Round 2 read
  all 1045 cases with Excel 16.0 (build 17932, en-US) and left 85
  compared values that differ, each fixed in `emend-calc` to follow
  Excel or stated above as a limit. The fixed code against round 2's Excel values:
  gate 0.
- The test corpus [1] [3]: in the workbooks Excel wrote,
  @P4:excel_agree@ of @P4:excel_read@ formula cells agree with
  Excel's cached value, @P4:excel_differ@ differ by the merged-range
  rule, @P4:excel_kept@ keep their cached value, and
  @P4:excel_refused@ are refused as `name_area`. The other
  figures are in [Measurements](measurements.md#calculation).

## Sources

1. `records/logs/m11p5-p3/README.md`, item 11, and
   `records/logs/m11p6-p4/README.md`
2. `records/excel-check-m11-2026-12-16.md`
3. `records/logs/m11p6-p3a/README.md` and
   `records/logs/m11p6-p3b/README.md`
