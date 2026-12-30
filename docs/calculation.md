# Formula calculation

The crate `emend-calc` recalculates the formulas of a workbook that
an edit feeds. It reads the workbook through `emend`, applies your
edits, computes every formula cell they reach, and records each new
value beside its formula, so the file opens with current results.

```toml
[dependencies]
emend = "0.4"
emend-calc = "0.4"
```

`emend-calc` builds with Rust 1.89 and later. It turns on the
`emend` features it needs: `refs`, `dates`, `numfmt`,
`metadata`, `tables` and `cache`.

Its interface shows types of `emend`, such as `Package`,
`CellRef` and `DateTime`. Before 1.0, a minor release of either
crate may change the interface.

## The call

`recalc::recalculate(&mut package, &edits, today)` takes the opened
package, a list of edits and `today`, the caller's date and time.
`NOW` returns it whole, to the millisecond, and `TODAY` its date
alone. Each `Edit` names a worksheet, a cell, and a number, text,
boolean or new formula for it; the last edit for a cell wins. The
example program `crates/emend-calc/examples/recalculate.rs` shows one
edit.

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

`emend-calc` evaluates 141 functions [4] [5] [6]. 52 are the ones a
test corpus of real workbooks uses; they came in 0.3.0. The other 89,
of 0.4.0, the maintainer chose by name; no workbook of the corpus
calls one of them, so the corpus proves none of them. Each function is
proved in one of these ways:

- Corpus: a cell of a workbook Excel wrote calls the function, and
  `emend-calc`'s value equals Excel's cached value [1]. 24 functions.
- Excel check of 0.3.0: desktop Excel calculated every case of the
  function's item in a generated set, and each case agrees with
  `emend-calc` or is refused under a limit below [2]. 28 functions. Five
  cases of these items are formulas Excel does not load (F06t024,
  F12t010, F14t044, F18t029 and F18t030); they prove nothing, and their
  shapes are in "Formulas Excel does not load".
- Excel check of 0.4.0: desktop Excel calculated every case of the
  function in a generated set, and each case agrees with `emend-calc`
  [7] [8]. 72 functions.

The other 17 of 0.4.0 are not named as proved. Excel was given their
cases too, but at least one case differs or is refused. Each row names
the limit, and "Limits the 0.4.0 Excel check leaves" describes it.

The last column gives the item of the 0.3.0 check, or for 0.4.0 the
cases that agree of the cases read [10].

### Logic (8)

| Function | Since | Proved by | Item or cases |
|---|---|---|---|
| `IF` | 0.3.0 | corpus | |
| `IFERROR` | 0.3.0 | corpus | |
| `AND` | 0.3.0 | corpus | |
| `OR` | 0.4.0 | Excel check | 8 of 8 |
| `NOT` | 0.3.0 | Excel check | F01 |
| `TRUE` | 0.3.0 | Excel check | F02 |
| `FALSE` | 0.3.0 | Excel check | F03 |
| `CHOOSE` | 0.3.0 | corpus | |

### Information (12)

| Function | Since | Proved by | Item or cases |
|---|---|---|---|
| `NA` | 0.3.0 | corpus | |
| `ISNUMBER` | 0.3.0 | corpus | |
| `ISBLANK` | 0.4.0 | Excel check | 9 of 9 |
| `ISTEXT` | 0.4.0 | Excel check | 8 of 8 |
| `ISERROR` | 0.4.0 | Excel check | 7 of 7 |
| `ISERR` | 0.4.0 | Excel check | 8 of 8 |
| `ISNA` | 0.4.0 | Excel check | 8 of 8 |
| `ISLOGICAL` | 0.4.0 | Excel check | 7 of 7 |
| `ISNONTEXT` | 0.4.0 | Excel check | 7 of 7 |
| `ISEVEN` | 0.4.0 | Excel check | 12 of 12 |
| `ISODD` | 0.4.0 | Excel check | 12 of 12 |
| `N` | 0.4.0 | Excel check | 10 of 10 |

### Arithmetic and rounding (19)

| Function | Since | Proved by | Item or cases |
|---|---|---|---|
| `ABS` | 0.3.0 | Excel check | F04 |
| `MOD` | 0.3.0 | Excel check | F05 |
| `ROUND` | 0.3.0 | Excel check | F06 |
| `ROUNDUP` | 0.4.0 | Excel check | 12 of 12 |
| `ROUNDDOWN` | 0.4.0 | Excel check | 10 of 10 |
| `INT` | 0.4.0 | Excel check | 19 of 19 |
| `TRUNC` | 0.4.0 | Excel check | 11 of 11 |
| `CEILING` | 0.4.0 | Excel check | 15 of 15 |
| `FLOOR` | 0.4.0 | Excel check | 15 of 15 |
| `MROUND` | 0.4.0 | Excel check | 34 of 34 |
| `SIGN` | 0.4.0 | Excel check | 9 of 9 |
| `SQRT` | 0.4.0 | Excel check | 9 of 9 |
| `POWER` | 0.4.0 | Excel check | 11 of 11 |
| `EXP` | 0.4.0 | Excel check | 9 of 9 |
| `LN` | 0.4.0 | Excel check | 9 of 9 |
| `LOG` | 0.4.0 | Excel check | 13 of 13 |
| `LOG10` | 0.4.0 | Excel check | 9 of 9 |
| `PI` | 0.4.0 | Excel check | 5 of 5 |
| `SUMSQ` | 0.4.0 | Excel check | 7 of 7 |

### Aggregates and statistics (27)

| Function | Since | Proved by | Item or cases |
|---|---|---|---|
| `SUM` | 0.3.0 | corpus | |
| `AVERAGE` | 0.3.0 | Excel check | F07 |
| `AVERAGEA` | 0.4.0 | Excel check | 7 of 7 |
| `MIN` | 0.3.0 | Excel check | F08 |
| `MINA` | 0.4.0 | Excel check | 7 of 7 |
| `MAX` | 0.3.0 | Excel check | F09 |
| `MAXA` | 0.4.0 | Excel check | 7 of 7 |
| `COUNT` | 0.4.0 | Excel check | 7 of 7 |
| `COUNTA` | 0.3.0 | Excel check | F10 |
| `COUNTBLANK` | 0.4.0 | Excel check | 6 of 6 |
| `PRODUCT` | 0.4.0 | Excel check | 7 of 7 |
| `LARGE` | 0.3.0 | Excel check | F11 |
| `SMALL` | 0.4.0 | Excel check | 11 of 11 |
| `RANK` | 0.3.0 | Excel check | F12 |
| `MEDIAN` | 0.4.0 | Excel check | 7 of 7 |
| `MODE` | 0.4.0 | Excel check | 9 of 9 |
| `PERCENTILE` | 0.4.0 | Excel check | 9 of 9 |
| `QUARTILE` | 0.4.0 | Excel check | 9 of 9 |
| `STDEV` | 0.4.0 | Excel check | 7 of 7 |
| `STDEVP` | 0.4.0 | Excel check | 7 of 7 |
| `VAR` | 0.4.0 | Excel check | 7 of 7 |
| `VARP` | 0.4.0 | Excel check | 7 of 7 |
| `SUBTOTAL` | 0.3.0 | corpus | |
| `SUMPRODUCT` | 0.3.0 | Excel check | F13 |
| `SLOPE` | 0.3.0 | Excel check | F28 |
| `INTERCEPT` | 0.4.0 | Excel check | 6 of 6 |
| `CORREL` | 0.4.0 | Excel check | 6 of 6 |

### By criteria (6)

| Function | Since | Proved by | Item or cases |
|---|---|---|---|
| `SUMIF` | 0.3.0 | corpus | |
| `SUMIFS` | 0.3.0 | corpus | |
| `COUNTIF` | 0.3.0 | Excel check | F14 |
| `COUNTIFS` | 0.3.0 | Excel check | F15 |
| `AVERAGEIF` | 0.3.0 | Excel check | F16 |
| `AVERAGEIFS` | 0.4.0 | Excel check | 8 of 8 |

### Lookup and reference (13)

| Function | Since | Proved by | Item or cases |
|---|---|---|---|
| `INDEX` | 0.3.0 | corpus | |
| `MATCH` | 0.3.0 | corpus | |
| `VLOOKUP` | 0.3.0 | corpus | |
| `HLOOKUP` | 0.4.0 | Excel check | 9 of 9 |
| `LOOKUP` | 0.4.0 | Excel check | 12 of 12 |
| `ROW` | 0.3.0 | corpus | |
| `ROWS` | 0.3.0 | Excel check | F17 |
| `COLUMN` | 0.3.0 | corpus | |
| `COLUMNS` | 0.4.0 | Excel check | 6 of 6 |
| `OFFSET` | 0.3.0 | Excel check | F18 |
| `INDIRECT` | 0.4.0 | not proved: references not read | 8 of 14 |
| `ADDRESS` | 0.4.0 | Excel check | 15 of 15 |
| `HYPERLINK` | 0.4.0 | Excel check | 6 of 6 |

### Date and time (21)

| Function | Since | Proved by | Item or cases |
|---|---|---|---|
| `DATE` | 0.3.0 | corpus | |
| `DAY` | 0.3.0 | corpus | |
| `MONTH` | 0.3.0 | corpus | |
| `YEAR` | 0.3.0 | corpus | |
| `WEEKDAY` | 0.3.0 | corpus | |
| `WEEKNUM` | 0.4.0 | Excel check | 17 of 17 |
| `EDATE` | 0.3.0 | Excel check | F19 |
| `EOMONTH` | 0.3.0 | Excel check | F20 |
| `NETWORKDAYS` | 0.3.0 | Excel check | F21 |
| `WORKDAY` | 0.4.0 | Excel check | 13 of 13 |
| `DAYS360` | 0.4.0 | Excel check | 9 of 9 |
| `YEARFRAC` | 0.4.0 | Excel check | 16 of 16 |
| `DATEDIF` | 0.4.0 | Excel check | 12 of 12 |
| `DATEVALUE` | 0.3.0 | Excel check | F22 |
| `TODAY` | 0.3.0 | corpus | |
| `NOW` | 0.4.0 | not proved: no date given | 5 of 6 |
| `TIME` | 0.4.0 | Excel check | 8 of 8 |
| `HOUR` | 0.4.0 | not proved: time text | 7 of 8 |
| `MINUTE` | 0.4.0 | Excel check | 7 of 7 |
| `SECOND` | 0.4.0 | Excel check | 8 of 8 |
| `TIMEVALUE` | 0.4.0 | not proved: time text | 8 of 10 |

### Text (21)

| Function | Since | Proved by | Item or cases |
|---|---|---|---|
| `LEFT` | 0.3.0 | Excel check | F23 |
| `RIGHT` | 0.4.0 | Excel check | 8 of 8 |
| `MID` | 0.4.0 | not proved: half of a pair | 8 of 9 |
| `LEN` | 0.3.0 | Excel check | F24 |
| `LOWER` | 0.3.0 | corpus | |
| `UPPER` | 0.3.0 | Excel check | F25 |
| `PROPER` | 0.4.0 | Excel check | 7 of 7 |
| `TRIM` | 0.3.0 | Excel check | F26 |
| `CLEAN` | 0.4.0 | Excel check | 6 of 6 |
| `CONCATENATE` | 0.4.0 | Excel check | 7 of 7 |
| `FIND` | 0.4.0 | Excel check | 11 of 11 |
| `SEARCH` | 0.4.0 | Excel check | 14 of 14 |
| `SUBSTITUTE` | 0.4.0 | Excel check | 10 of 10 |
| `REPLACE` | 0.4.0 | not proved: half of a pair | 9 of 10 |
| `REPT` | 0.4.0 | Excel check | 12 of 12 |
| `EXACT` | 0.4.0 | Excel check | 7 of 7 |
| `CHAR` | 0.4.0 | not proved: code page | 6 of 7 |
| `CODE` | 0.4.0 | not proved: code page | 6 of 7 |
| `T` | 0.4.0 | Excel check | 7 of 7 |
| `VALUE` | 0.3.0 | corpus | |
| `TEXT` | 0.3.0 | corpus | |

### Financial (9)

| Function | Since | Proved by | Item or cases |
|---|---|---|---|
| `PMT` | 0.3.0 | Excel check | F27 |
| `PV` | 0.4.0 | not proved: last digits | 9 of 10 |
| `FV` | 0.4.0 | not proved: last digits | 8 of 9 |
| `NPV` | 0.4.0 | not proved: last digits | 9 of 11 |
| `NPER` | 0.4.0 | not proved: last digits | 7 of 9 |
| `RATE` | 0.4.0 | not proved: iteration | 6 of 18 |
| `IRR` | 0.4.0 | not proved: iteration | 14 of 21 |
| `IPMT` | 0.4.0 | not proved: last digits | 6 of 8 |
| `PPMT` | 0.4.0 | not proved: last digits | 7 of 8 |

### Database (5)

| Function | Since | Proved by | Item or cases |
|---|---|---|---|
| `DSUM` | 0.4.0 | Excel check | 13 of 13 |
| `DAVERAGE` | 0.4.0 | Excel check | 8 of 8 |
| `DCOUNT` | 0.4.0 | not proved: computed criterion | 12 of 14 |
| `DMAX` | 0.4.0 | Excel check | 7 of 7 |
| `DMIN` | 0.4.0 | Excel check | 7 of 7 |

A function outside the 141 keeps its cached value and is reported.

## What keeps its cached value

Each of these is reported in the `Report` and keeps the value the
workbook cached:

- Array formulas, references into other workbooks, names outside the
  standard's list and functions beyond the 141.
- A cell left on a cycle. There is no iterative calculation: the cell
  is refused (`cycle`) and the cells that read it are stale.
- `TODAY` and `NOW`, when the call is given no date and time, and a
  text of a day and a month name with no year, which needs that date
  (`today_not_given`) [5].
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
- A formula that calls `OFFSET`, `INDIRECT`, `TODAY` or `NOW` is fed
  by every edit [5]. In a workbook holding a kept formula that calls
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

Excel does not store these two either [7]. `emend-calc` computes both:

- A constant above 9.99999999999999E+307.
- A number where a database function's database goes.

## Refusal classes

A formula `emend-calc` does not evaluate is refused under one of 22
classes [9]; `eval::Class` lists each with its key. Five are new in
0.4.0:

- `code_page_not_read`: `CHAR` with a code from 128 to 255, or `CODE`
  of a text that begins with a character above U+007F. The character
  set those codes name is the machine's [5].
- `reference_style_not_read`: `INDIRECT` whose second argument is
  `FALSE`. Its text is in the R1C1 style, which Excel reads and
  `emend-calc` does not [5].
- `iteration_not_settled`: `IRR` or `RATE` whose iteration does not
  settle within its steps, or settles at no root. Excel's method is
  not documented, so its result is not known [6].
- `computed_criterion`: a database function's criteria column whose
  header is no field name, or is empty, with a condition under it.
  Excel evaluates such a criterion as a formula for each record [6].
- `split_character`: `MID` or `REPLACE` whose piece begins or ends
  inside a character that takes two UTF-16 units. Excel gives half of
  it, which no text of `emend-calc` can hold [7].

## Limits the 0.4.0 Excel check leaves

Of the cases Excel was given, 21 differ from `emend-calc` and 23 are
refused [7]. This section describes them all.

Values that differ:

- Last digits. `PV`, `FV`, `NPV`, `NPER`, `IPMT` and `PPMT` differ from
  Excel in the last digits in nine cases. The largest relative
  difference is 4.0e-14, in `FV(0.005,120,-200)`; there the exact value,
  computed to 50 digits, rounds to `emend-calc`'s double.
- `IRR` and `RATE` find their result by iteration, and Excel stops at
  its own tolerance. Twelve cases differ; the largest relative
  difference is 1.0e-10.

Formulas refused where Excel gives a value or an error:

- `IRR` and `RATE`, not settled (`iteration_not_settled`). In four
  cases of long flows Excel gave a value. In three other cases it gave
  `#NUM!`.
- `MID` and `REPLACE` inside a two-unit character (`split_character`):
  Excel gave half of the character.
- `CHAR(200)`, and `CODE` of a text that begins with U+00E9
  (`code_page_not_read`): Excel gave its machine's character and code.
- `NOW` when the call is given no date (`today_not_given`): Excel gave
  its clock.
- A text that is a time (`date_text_not_read`): `HOUR` of the text
  `10:30`, and `TIMEVALUE` of `24:00` and of `10:60`. Excel gave 10, 0
  and the time 11:00.
- `INDIRECT` to a sheet the workbook does not have, or to another
  workbook (`cell_refused`), and to two references joined by a comma
  (`union_operator`): Excel gave `#REF!`. With a second argument that is
  `FALSE` or an empty cell (`reference_style_not_read`), Excel gave 0.
  `INDIRECT` to the formula's own cell is a cycle for both.
- `DCOUNT` with a computed criterion (`computed_criterion`), in two
  cases: Excel gave 0.

Rules that reach past what Excel was asked:

- `MROUND` rounds up a quotient that falls short of a half by no more
  than 2^-48. Excel was asked with the multiple 0.1 alone, and no answer
  lies between a shortfall of 2^-48 and one of 2^-47. The rule is
  applied to every multiple.
- A database function's records end at the sheet's last row in use. A
  row whose cells hold a style and no value counts as in use; Excel was
  not asked. When the caller of the evaluator does not give the rows in
  use, the records run to the end of the area.
- In `SEARCH` a question mark is one UTF-16 unit, so it or a star may
  begin inside a two-unit character. The other functions that take
  wildcards were not asked, and there a question mark is one whole
  character.
- `ADDRESS` quotes a sheet name that begins with a full stop. A full
  stop at the end, or after a workbook's name, stays without quotes;
  Excel was not asked.
- `RATE` gives `#VALUE!` for a guess of -1 or less; Excel was asked -1
  alone. `FALSE` in a cell as a database function's field is `#VALUE!`;
  Excel was asked a written `FALSE` alone. `FV` where its power is no
  real number, or where it divides by 0, is `#NUM!`; Excel was not
  asked.
- `SMALL` drops the fraction of `k`, as Excel gave in this check.
  `LARGE` rounds `k` up, as Excel gave in the check of 0.3.0; it was not
  asked again [2] [7].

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
- A defined name in an array place of a database function names its
  sheet. A unit test covers it [6], and Excel gave the same value for a
  name typed by hand [7].
- `CODE` of a text that begins with U+0000 gives 0. No case can plant
  the character, and Excel was not asked [5].
- A fault of 0.3.0 and 0.4.0: an edit that a formula reads only
  through a call inside `ROW`, `COLUMN`, `ROWS` or `COLUMNS` is
  missed. With `ROW(INDEX(D1:D4,A1))`, an edit of A1 leaves the
  formula's cached value, reports nothing and does not ask for a
  recalculation. A formula that also reads the edited cell elsewhere is
  computed. The fix is on main and ships with 0.5.0 [11].
- Two faults of 0.4.0 in statistics. `VAR`, `VARP`, `STDEV`, `STDEVP`
  and their `SUBTOTAL` forms lose digits when the numbers are far
  from 0 and close together: `VAR` of 100000000.1, 100000000.2 and
  100000000.4 gives 0.023333334028720842, where the value is
  0.02333333502213164. `CORREL` gives a wrong value for very large and
  very small numbers, and `SLOPE` and `INTERCEPT` give a value over
  equal xs that do not sum exactly. The fixes are on main and ship
  with 0.5.0. With them these functions and the two covariances can
  differ from 0.4.0 in their last digits, for ordinary numbers too
  [12].
- Two faults of 0.4.0 in `RATE`, both for a guess close to -1. From
  the double next above -1 it can give -1, as
  `RATE(0.01,100,-1000,100,0,-0.9999999999999999)`. Where the
  payment is the future value with its sign turned and the type is 0,
  it can give a rate close to -1 that is no root. Both fixes are on
  main and ship with 0.5.0: the formula is refused [13] [14]. One
  case is left, among the faults below: where one amount is very
  small beside the others, a rate at -0.5 or below that is no root
  can still be given.
- A fault of 0.4.0 in `PV`, `FV` and `PMT`, and in `IPMT` and `PPMT`
  through them: digits are lost where (1 + rate)^-nper is small.
  `PV(0.1,200,0,-1000000)` is wrong from the ninth digit, and
  `PV(0.1,400,0,-1E20)` gives 0 where the value is 2772.847191210572.
  The fix is on main and ships with 0.5.0 [15].
- Faults of 0.4.0 that are not fixed on main. A wrong number and a
  `#NUM!` are written with no report; a formula that is refused
  keeps its cached value and is reported. The figures are main's,
  and 0.4.0 can give others for the same calls. Excel has not been
  asked about them [15] [16].
  - `FV`, `PV`, `IPMT` and `PPMT` can give a wrong number at long
    terms, where two large terms cancel: `FV(0.1,360,-100,1000)`
    gives -1152, where the value is -1044.233050490026. In the
    record's calls of `FV`, `IPMT` and `PPMT` with a growth
    (1 + rate)^periods below 1E4, at rates above 0 with payments at
    the end of the period, none is off by more than 1E-10 of the
    payment; 30 years at 2 percent a month is a growth of 1248. `PV`
    loses its terms at rates below 0. The nine cases of last digits above
    are not such calls.
  - `FV`, `PV`, `PMT`, `IPMT` and `PPMT` give `#NUM!` for some
    ordinary values, where a step passes the range of a double:
    `PMT(-0.99,160,1000,500)`, whose value is -495.
  - `RATE` can give a rate that is no root, or refuse a formula that
    has one: at a long term with a future value of about a million
    times the present value or more; where one amount is very small
    beside the others; and at a double root above -0.5, where it
    gives about eight digits.

## What has been measured

- The Excel check of 0.3.0 [2]. Round 1 read 389 of 1003 cases and
  found six differences; four were fixed before round 2. Round 2 read
  all 1045 cases with Excel 16.0 (build 17932, en-US) and left 85
  compared values that differ, each fixed in `emend-calc` to follow
  Excel or stated above as a limit. The fixed code against round 2's
  Excel values: gate 0.
- The Excel check of 0.4.0 [7], with Excel 16.0 (build 17932, en-US),
  in three rounds. Round 1 sent 805 cases and read 387: the two
  workbooks with the other 418 did not open under the script, each for
  one formula Excel does not store. Why the script's repair retry did
  not open them is not explained. Round 2 read all of its 462 cases,
  which held those two workbooks again without the two formulas,
  and round 3 all of its 72. After each round `emend-calc` was changed
  to follow Excel or the difference was stated as a limit. The
  final code against the values of all three rounds: every case agrees
  but the 21 that differ and the 23 refused above.
- The test corpus [1] [3] [8]: in the workbooks Excel wrote, 1633 of
  1640 formula cells agree with Excel's cached value, 3 differ by the
  merged-range rule, 2 keep their cached value, and 2 are refused as
  `name_area`. These counts are unchanged at 0.4.0's code [8]. The other
  figures are in [Measurements](measurements.md#calculation).

## Sources

1. `records/logs/m11p5-p3/README.md`, item 11, and
   `records/logs/m11p6-p4/README.md`
2. `records/excel-check-m11-2026-12-16.md`
3. `records/logs/m11p6-p3a/README.md` and
   `records/logs/m11p6-p3b/README.md`
4. `records/logs/m12p1-p3/README.md`
5. `records/logs/m12p2-p4/README.md`
6. `records/logs/m12p3-p3/README.md`
7. `records/excel-check-m12-2026-12-24.md`
8. `records/logs/m12p4-p3/README.md`
9. `records/logs/m12p4-p2-r3/run.log`
10. `records/logs/m12p4-p4/functions.txt`
11. `records/logs/m14p1-p2/README.md`
12. `records/logs/m14p2-p2/README.md`
13. `records/logs/m14p3-p1/README.md`
14. `records/logs/m14p3-p4/README.md`
15. `records/logs/m14p3-p5/README.md`
16. `records/logs/m14p3-close/README.md`
