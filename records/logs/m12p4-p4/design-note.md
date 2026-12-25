# specs/0071 P4 design note, revised (ruling V)

Begun 2026-12-19 at 7f0ab24 (ruling D) and read under ruling E; revised
2026-12-24 by the implementing session at HEAD 59d5e63, outside the
tree. A note only: no file of the repository changed, no cargo and no
container ran. The documents have not changed since 7f0ab24, so the
line numbers below hold at 59d5e63.

Records cited, by the number this note gives them:

- R1 `records/logs/m12p1-p3/README.md` (specs/0068 P3, the 45)
- R2 `records/logs/m12p2-p4/README.md` (specs/0069 P4, the 31; its gate
  ran the tests of the formulas every edit feeds, ruling E 2)
- R3 `records/logs/m12p3-p3/README.md` (specs/0070 P3, the 13; 141
  functions)
- R4 `records/excel-check-m11-2026-12-16.md` (the 0.3.0 Excel check)
- R5 `records/logs/m11p6-p4/README.md` (the 0.3.0 release run)
- R6 `records/excel-check-m12-2026-12-24.md` (the 0.4.0 Excel check)
- R7 `records/logs/m12p4-p3/README.md` and its `run.log` (the logged
  run at 998594b: the three rounds read again, the sizes, the counts
  over the 39)
- R8 `records/logs/m12p4-p2-r3/run.log` line 1190 (141 functions and 22
  refusal classes, each declared once)
- OPEN-I the record of the `ironcalc` rerun, from P4's run

What stays OPEN: the figures of the `ironcalc` rerun and the record's
name (OPEN-I), and the date.

## The proof column (ruling V 2)

R7's log does not print a line for each function over the three rounds.
For each results file it prints the summary counts and one line for each
case that differs or is refused. The table is therefore counted from
committed files: the ids in the three results files under
`records/logs/m12p4-excel`, the function of each id from the cases files
as sent, and the differing and refused ids in R7's log (3279 to 3616). A
case counts once, by its latest round. The result was compared with the
127 function lines of the comparison outputs kept outside the tree, and
all 127 match.

- 872 cases, the controls left out: 828 agree, 21 differ, 23 are
  refused. 868 of them are of the 89; 4 are of `SUBTOTAL`, of 0.3.0,
  and agree.
- Every one of the 89 has a case Excel read.
- 72 have no case that differs or is refused, and are proved by R6.
- 17 have one, and are the 17 planning expects: `PV`, `FV`, `NPV`,
  `NPER`, `IPMT`, `PPMT`, `IRR`, `RATE`, `MID`, `REPLACE`, `CHAR`,
  `CODE`, `NOW`, `HOUR`, `TIMEVALUE`, `INDIRECT`, `DCOUNT`. No
  departure.

## (a) docs/calculation.md

### Replaces lines 24 to 28 (the call, first paragraph)

`recalc::recalculate(&mut package, &edits, today)` takes the opened
package, a list of edits and `today`, the caller's date and time. `NOW`
returns it whole, to the millisecond, and `TODAY` its date alone. Each `Edit`
names a worksheet, a cell, and a number, text, boolean or new formula
for it; the last edit for a cell wins. The example program
`crates/emend-calc/examples/recalculate.rs` shows one edit.

### Replaces lines 57 to 127 (the section on the functions)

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
cases that agree of the cases read.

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

(The group tables come from `FUNCTIONS` in
crates/emend-calc/src/eval/functions.rs and the present table of
docs/calculation.md lines 72 to 125: 141 rows, 52 marked 0.3.0 with
their proof copied unchanged, 89 marked 0.4.0 with the counts above. The
grouping is ruling E 6's.)

A function outside the 141 keeps its cached value and is reported.

### Replaces line 135 (What keeps its cached value, first bullet)

- Array formulas, references into other workbooks, names outside the
  standard's list and functions beyond the 141.

### Replaces lines 138 to 140 (the TODAY bullet)

- `TODAY` and `NOW`, when the call is given no date and time, and a
  text of a day and a month name with no year, which needs that date
  (`today_not_given`) [5].

### Replaces lines 157 to 160 (What the write refuses or flags)

- A formula that calls `OFFSET`, `INDIRECT`, `TODAY` or `NOW` is fed
  by every edit [5]. In a workbook holding a kept formula that calls
  `RAND`, `RANDBETWEEN`, `RANDARRAY`, `CELL` or `INFO`, every edit
  sets the flag.

### Two new sections after "Formulas Excel does not load", before "Other limits"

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

### Added to "Other limits"

- A defined name in an array place of a database function names its
  sheet. A unit test covers it [6], and Excel gave the same value for a
  name typed by hand [7].
- `CODE` of a text that begins with U+0000 gives 0. No case can plant
  the character, and Excel was not asked [5].

(These were two of the four choices with no case. The other two went to
the checklist and agree: two cells in a cycle through `INDIRECT` are a
cycle for Excel too, and `SUM` of a table named through `INDIRECT` is 10
in both. Neither leaves a limit; R6, "Round 1".)

### Replaces lines 256 to 269 (What has been measured)

- The Excel check of 0.3.0 [2]: unchanged text.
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

### Replaces lines 10 and 11 (the install lines, ruling E 5)

`emend = "0.4"` and `emend-calc = "0.4"`.

### Sources (add)

4. `records/logs/m12p1-p3/README.md`
5. `records/logs/m12p2-p4/README.md`
6. `records/logs/m12p3-p3/README.md`
7. `records/excel-check-m12-2026-12-24.md`
8. `records/logs/m12p4-p3/README.md`
9. `records/logs/m12p4-p2-r3/run.log`

## (b) The sentences that say 52, with replacements

README.md:

- Lines 257 to 258. Now: "The last argument is the date `TODAY`
  returns; with `None`, a formula that calls `TODAY` is not
  computed." New: "The last argument is the date and time `NOW`
  returns; `TODAY` takes its date. With `None`, a formula that calls
  either is not computed."
- Lines 260 to 261. Now: "`emend-calc` evaluates the 52 functions a
  test corpus of real workbooks uses." New: "`emend-calc` evaluates
  141 functions: the 52 a test corpus of real workbooks uses, and 89
  more the corpus does not call, each checked in desktop Excel
  [14]." The corpus sentences that follow (1633 of 1640, 3, 2, 2) stand;
  their source [11] gains R7 [15], which prints the same counts.
- Lines 268 to 272 (from "Desktop Excel checked the release" to the end
  of the paragraph). New: "Desktop Excel checked each release's
  functions on a generated set. For 0.3.0 the comparison leaves no
  difference outside the stated limits [10]. For 0.4.0 every case Excel
  read agrees but 21 that differ and 23 that are refused, each a
  stated limit [14]. Each function, what proves it, and the full limits
  are in [Formula calculation][calculation]; 17 of the 89 have such a
  case and are not named there as proved."
- Lines 346 to 348. Now: "... functions beyond the 52 keep their
  cached value and are reported." New: "... functions beyond the 141
  keep their cached value and are reported."
- Lines 350 to 351. Now: "`TODAY` takes the date you pass. Without
  one, a formula that calls it keeps its cached value." New: "`NOW`
  takes the date and time you pass and `TODAY` its date. Without one,
  a formula that calls either keeps its cached value."
- After line 411 (Excel, formula calculation), a bullet: "Excel,
  formula calculation: in the 0.4.0 check, desktop Excel calculated
  generated cases of the 89 new functions in three rounds. With the
  final code, 21 cases differ from Excel's values and 23 are refused,
  each a stated limit; every other case agrees [14]."
- Lines 415 to 422 (beside `ironcalc`). Every figure OPEN (OPEN-I).
  Now: "the test corpus chose its 52 functions". New: "the test
  corpus chose 52 of its 141 functions, and calls none of the other
  89". The rest of the bullet is the rerun's.
- Lines 71, 80, 209 and 210: "0.3" becomes "0.4" (ruling E 5).
- Sources (add): 14. `records/excel-check-m12-2026-12-24.md`;
  15. `records/logs/m12p4-p3/README.md`. Source 12 becomes the rerun's
  record (OPEN-I).

crates/emend-calc/README.md:

- Lines 8 to 9. Now: "It evaluates the 52 functions a test corpus of
  real workbooks uses." New: "It evaluates 141 functions: the 52 a
  test corpus of real workbooks uses, and 89 more checked in desktop
  Excel." (The crate README cites no record by number; it
  points to docs/calculation.md, which does.)
- Lines 61 to 62. Now: "The last argument is the date `TODAY`
  returns; with `None`, a formula that calls `TODAY` is not
  computed." New: "The last argument is the date and time `NOW`
  returns; `TODAY` takes its date. With `None`, a formula that calls
  either is not computed."
- Lines 68 and 69: "0.3" becomes "0.4" (ruling E 5).

crates/emend-calc/src/lib.rs:

- Lines 3 to 4. Now: "... a list of edits and the date `TODAY`
  returns." New: "... a list of edits and the date and time `NOW`
  returns (`TODAY` takes its date)."
- Lines 11 to 14. Now: "The crate evaluates the 52 functions of
  [`eval::functions::FUNCTIONS`], the ones a test corpus of real
  workbooks uses. Each is proved either by that corpus or by a check
  in desktop Excel; the repository's `docs/calculation.md` lists
  which, with the limits." New: "The crate evaluates the 141
  functions of [`eval::functions::FUNCTIONS`]: the 52 a test corpus
  of real workbooks uses and 89 more. Each of the 52 is proved by that
  corpus or by a check in desktop Excel. Each of the 89 was checked in
  desktop Excel, and 72 agree in every case; the other 17 have a stated
  limit. The repository's `docs/calculation.md` lists each function with
  what proves it and the limits."

docs/autofit.md line 10: "0.3" becomes "0.4" (ruling E 5).

## (c) docs/measurements.md, the two sizes

Replaces lines 81 to 84:

`emend-calc` is measured over a build of `emend` with `refs`, which
it turns on: 332940 section bytes with the evaluator linked and the
call `recalculate` not, and 481412 with `recalculate` linked, at
998594b [33]. At 0.3.0 they were 249828 and 403416 [24].

Source to add: 33. `records/logs/m12p4-p3/README.md` (its run.log lines
2592 and 2593).

The core's sentence (lines 39 to 41) says "at the 0.3.0 manifest [24]".
New: "It is 456344 section bytes, 2408 under the ceiling of 458752, at
the 0.3.0 manifest [24] and unchanged at 998594b [33]." (R7's run.log
line 2245. 998594b still has the 0.3.0 manifest, so the page does not
say "at the 0.4.0 manifest".)

Line 232 (ironcalc). Now: "which computes the 52 functions the test
corpus uses". New: "which computes 141 functions, 52 of them the ones
the test corpus uses". The section's figures and the bullet "The
corpus chose `emend-calc`'s function set" are the rerun's (OPEN-I); the
bullet becomes "The corpus chose 52 of `emend-calc`'s 141 functions and
calls none of the other 89."

## (d) CHANGELOG.md, 0.4.0

## 0.4.0 (OPEN: the date the maintainer gives)

### Changed

- `emend` and `emend-calc` read 0.4.0.
- `recalc::recalculate`'s date is now the caller's date and time:
  `NOW` takes it whole, to the millisecond, and `TODAY` its date
  alone. Its signature is unchanged
  (`specs/0069-calc-functions-fourth-set.md`, ruling D 1).
- A formula that calls `NOW` or `INDIRECT` is fed by every edit, as
  one that calls `OFFSET` or `TODAY` is; neither keeps a formula any
  longer (`specs/0069-calc-functions-fourth-set.md`, ruling D 1 and
  "Lookup (P3)").

### Added

- `emend-calc` evaluates 89 more functions, 141 in all: logic and
  information, counting and statistics, math
  (`specs/0068-calc-functions-third-set.md`); text, date and time,
  lookup (`specs/0069-calc-functions-fourth-set.md`); financial and
  database (`specs/0070-calc-functions-fifth-set.md`). Desktop Excel
  checked them before the release: 72 agree in every case, and 17 have a
  case that differs or is refused, each a stated limit
  (`specs/0071-excel-check-and-release-0-4-0.md`,
  `records/excel-check-m12-2026-12-24.md`). `docs/calculation.md` lists
  each with what proves it.
- Five refusal classes: `code_page_not_read` and
  `reference_style_not_read` (`specs/0069`), `iteration_not_settled`
  and `computed_criterion` (`specs/0070`), `split_character`
  (`specs/0071`, ruling K 5).
- OPEN: the `ironcalc` comparison rerun at the release's code
  (OPEN-I).

- (The present "Unreleased" bullet on the comparisons of specs/0067
  moves here unchanged, ruling E 6.)

### Changed to follow Excel before the release

The Excel check of 0.4.0 changed these functions, all new in 0.4.0
(`specs/0071-excel-check-and-release-0-4-0.md`, rulings G, K and O):

- `N` of an area gives `N` of its first cell.
- `INT` gives the next whole number when the number, at 15 digits, is
  that whole number.
- `PRODUCT` passes over a missing argument.
- `FLOOR(0,0)` is 0.
- `MODE` gives `#VALUE!` for a missing argument.
- `SMALL` drops the fraction of `k`, and gives `#NUM!` where `k` is
  under 1 or over the count.
- `MROUND` gives `#VALUE!` for a logical, in a cell or written. It
  rounds the quotient of the two doubles half away from 0, and takes a
  shortfall from a half of up to 2^-48 as a half.
- `REPT` gives `#VALUE!` for a count of 2147483648 or more, whatever the
  text.
- `FIND` and `SEARCH` count their start and their result in UTF-16
  units. `SEARCH` counts a question mark as one unit, and gives
  `#VALUE!` for an empty text to find where the start is one past the
  text's end.
- `MID` and `REPLACE` count in UTF-16 units, and refuse a piece that
  begins or ends inside a two-unit character.
- `WEEKNUM` takes a missing type as 1. `WEEKNUM` and `YEARFRAC` give
  `#VALUE!` for a logical.
- `TIMEVALUE` refuses a text whose minute or second is 60 or over,
  where it gave `#VALUE!`.
- `ADDRESS` quotes a sheet name for a full stop only when the name
  begins with it.
- `PV` and `FV` compute their formula at a rate of -1 and under. `PV` at
  -1 with a count of periods above 0 is `#DIV/0!`.
- `IRR` gives `#VALUE!` for an error among its values and for a guess of
  -1 or less, and `RATE` for a guess of -1 or less.
- A database function reads `TRUE` as its first column, written or in a
  cell, and its records end at the sheet's last row in use.

## Item 5: every other place that states the count

Found by `git grep` over the tracked files at 7f0ab24, and for 52 again
at 59d5e63, specs/ and records/ apart (both are history and stay as
written). No document states the count of refusal classes; only the
code's `Class::ALL: [Class; 22]` does.

To change in P4 (beyond (a) to (d)):

- crates/emend-calc/Cargo.toml line 10, the description: "evaluates
  52 Excel functions" becomes "evaluates 141 Excel functions".
- scripts/compare-ironcalc-record.py line 251 writes "`emend-calc`
  computes the 52 functions this test corpus uses, after an edit, and
  leaves the rest of the file as it was." into the comparison record. It
  changes before the rerun (rulings E 3 and V 6). New: "`emend-calc`
  computes 141 functions, 52 of them the ones this test corpus uses,
  after an edit, and leaves the rest of the file as it was."
- The same script, lines 252 and 253, the next sentence: "The corpus
  chose `emend-calc`'s function set, so the calculation figures below
  favour `emend-calc`". It is no longer true as written. Proposed: "The
  corpus chose those 52 and calls none of the other 89, so the
  calculation figures below favour `emend-calc`".
- Four comments of tools/calc-survey that say "the 52" for the crate's
  list (ruling E 4): compare/whole.rs line 279, compare/whole/tests.rs
  lines 48 and 240, compare/tests.rs line 1036. Each names the crate's
  list instead.
- Both manifests read 0.4.0, and the dependency of `emend-calc` on
  `emend` with them.

Stating 52 or 141 and staying, with the reason:

- CHANGELOG.md line 52: the 0.3.0 section, history.
- ROADMAP.md lines 1600, 1606, 1626, 1663, 1668, 1688 to 1690:
  history and planning's.
- crates/emend-calc/src/eval/functions.rs line 123 (141) and
  functions/tests.rs line 42 (141): already right.
- tools/calc-survey (byfunction.rs lines 27, 79, 80, 104, 118, 237;
  byfunction/tests.rs line 74; compare.rs lines 96, 114, 120, 131,
  134, 410, 425; compare/tests.rs lines 473, 576, 577, 1036;
  compare/whole.rs line 279; compare/whole/tests.rs lines 48, 240;
  main.rs lines 55, 60, 65, 72, 104, 957, 1219), but for the four
  comments above: these name the corpus's 52 listed functions, the set
  the survey and its summary keys measure, not the crate's count.
