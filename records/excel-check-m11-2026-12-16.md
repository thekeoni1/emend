# Excel check, Milestone 11 (formula calculation)

Spec: `specs/0066-excel-check-and-release-0-3-0.md`, P3, P3a and
P3b. The sources of this record, each named where it is used:

- round 1's returned files, rows and log,
  `records/logs/m11p6-p3`;
- the fixes and the set between the rounds,
  `records/logs/m11p6-p3a`;
- round 2's returned files and rows, `records/logs/m11p6-round2`,
  committed with this record;
- the late fixes and their comparison against round 2's
  returned files, `records/logs/m11p6-p3b`;
- the spec's rulings F to N, for what planning read in each
  round and for the maintainer's decisions.

Every count is printed in one of those files or is a count of
the lines one of them holds. Where a statement is inferred and
not read, it says so. The set is generated and fictional
(`tools/excel-set`); no corpus workbook went to the Excel
machine.

## The machine

One machine for both rounds, as the opener wrote it in
`machine-excel11.txt` and `machine-read11.txt`, the same bytes
in both rounds:

- Excel version 16.0, build 17932
- Windows (64-bit) NT 10.00
- culture and system locale en-US, decimal separator `.`, list
  separator `,`
- iteration False; calculation found automatic

## What was done

The maintainer ran `scripts/excel-check-open.ps1` in two modes.
In `read11` Excel opens emend's outputs with calculation manual
and reads the cached values emend wrote. In `excel11` Excel
opens the inputs, makes the same edits, calculates, and reads
its own values. `scripts/excel-check-compare.py` in mode `set11`
compares each mode with the values `emend-calc` gave, case by
case. A value agrees when it is the same double or the same in
15 significant digits (`specs/0062` decision 1). The maintainer
also filled a checklist by eye.

- Round 1, 2026-12-15: the set of P2, 1003 cases.
- Round 2, 2026-12-16: the set of P3a at dd9cb97, 175
  workbooks, 1045 cases, 18 edits.
- After round 2 there was no third round, by the maintainer's
  decision (ruling G 9). The late fixes of P3b are proven by
  tests that hold round 2's values and by one comparison of
  emend's new results against round 2's returned files.

## The gate

As the spec's section "Gate": a repair prompt or a refusal on
any output; a cell where the two values differ, in kind or by
the rule; a control cell of a proven function that differs; a
recalculation case where Excel's values after its own edit
differ from emend's output.

Recorded and gating nothing: what Excel does with a file Excel
itself would not write (the group `eye`, and by ruling F 4 a
probe whose formula Excel does not load), and a `read11`
difference. The comparison puts a case `emend-calc` refuses in
a class of its own, outside its gate count.

## Round 1

`excel11`: 1341 rows, gate 653. `read11`: 1003 rows, gate 0.

Round 1 was not a full reading. Excel could not open the set's
two large workbooks under automation, so 614 of the 1003 cases
were open errors. Opened by hand, Excel removed formula records
from ten sheets. The cause was the set's design: formulas Excel
does not load sat in one workbook with the rest (ruling F 1 and
F 2). No control differed.

In the 389 cases Excel read, round 1 proved six differences
(ruling F 7). Four were fixed before round 2 (ruling G):

1. PMT was one unit in the last place above Excel's. Fixed, and
   round 2 read the 28 further payment cases.
2. An area that is exactly a merged range, where one value is
   needed. Excel gives `#VALUE!`. By the maintainer's decision
   `emend-calc` follows Excel, and the rule of `specs/0063`
   ruling O 2 is removed.
3. A name read through another name. Excel gives `#NAME?`.
   Fixed for workbook names; the sheet-name half was finished
   after round 2.
4. A name over an area of more than one cell, inside a name's
   text, where one value is wanted. By the maintainer's
   decision `emend-calc` refuses it under the class `name_area`
   and reports it.

The other two, results near 0 and this row of a table, waited
for round 2's probes.

For round 2 each case of the ten sheets moved to a workbook of
its own, and the opener learned to retry with repair and to
mark what Excel removed.

## Round 2

`excel11`: rows 1383; same_double 993, digits_15 11, same 223,
differ_value 38, differ_kind 32, pre_differ 15, refused 40,
after_pre_differ 13, eye 5, created 2, not_loaded 11; gate 85.
`read11`: rows 1045; same_double 751, same 240, differ_value 2,
refused 36, eye 5, not_loaded 11; gate 0. The 18 controls
passed.

Round 2 was a full reading: all 1045 cases have a row and no
workbook failed to open outside the two groups below.

1. Formulas Excel does not load, gating nothing. Of the 137
   probe workbooks Excel opened 126 as they are. The other 11
   opened only by repair, which removed the formula:
   `=ROUND(` the largest double `,-308)`, `=RANK(3,7)`,
   `=RANK(3,5)`, `=COUNTIF("a","a")`, `=OFFSET(5,1,1)`,
   `=OFFSET(5,0,0)`, `=OFFSET(#N/A,1,1)`,
   `=SUBTOTAL(9,IFERROR(A4,0))`, `=SUBTOTAL(9,5)`,
   `=SUMIF(5,">0")`, `=#REF!A1`. The five `eye` files did not
   open under automation. By hand Excel removed the formula
   from four (`=ABS(1,2)`, the R38c case, `=#FOO!`, `=1E999`)
   and the table from the fifth. Decision (maintainer,
   2026-12-16): `emend-calc` keeps computing these, and the
   documents list the shapes.
2. GATE, 27 rows: results near 0. Where the outermost operation
   of a formula is `+` or `-`, Excel gives 0 when the result's
   magnitude is at most 4 times 2^-52 times the operand larger
   in magnitude, and keeps the result from 8 times. Between 4
   and 8 was not read. The same holds for `SUM` of exactly two
   numbers and, as equality, for `=`. Inside parentheses, under
   a unary minus, under `*1`, under `+0` and inside ABS the
   IEEE result is kept. Decision (maintainer, 2026-12-16):
   `emend-calc` follows this as read.
3. GATE, 4 rows: rules read at one point. `=MOD(1E15,7)` is
   `#NUM!`; `=(-8)^(1/3)` is a number; a text joined to 1E15
   shows 16 digits. Decision (maintainer, 2026-12-16): each is
   fixed to the case read, and the documents say where the
   boundary is unread.
4. GATE, 54 rows: differences with one plain cause each, all
   fixed in P3b (ruling I 7 lists the cases and both values):
   UPPER of the sharp s; MOD of a tiny negative; an empty
   value given as an argument; LARGE's k; COUNTIF with a text
   criterion that reads as a date or a number, and with `<>`;
   a boolean as a date in EDATE, EOMONTH and NETWORKDAYS; the
   first two months of 1900; LEFT over a character outside the
   basic plane; PMT at a rate of -1 or below; INDEX of two
   dimensions with one number; DATE with a negative fraction
   as month; SLOPE with an empty argument; a SUMIF sum area at
   the sheet's edge; `"(1)"+0` and `"$1"+0`; a long text joined
   to one more character; a sheet's name read inside a name's
   text; this row of a table.
5. Closed by round 2: the merged range (five cases agree, the
   corpus's shape among them); the name over an area (two
   cases agree, one refused as decided); the 28 payment cases.
6. Outside `emend-calc`, gating nothing: a cached text that
   begins with a tab was written into the value element as it
   is, and Excel read it back without the tab (two `read11`
   rows). Decision (maintainer, 2026-12-16): the writer puts
   `xml:space="preserve"` on a cached text with white space at
   either end, the form Excel-written files use for a space. A
   tab was not read back in Excel.
7. The checklist. The circular warning showed for the three
   cycle files although alerts were off. The two prompt files
   opened with no prompt. The maintainer did not open the other
   files by hand and saw no output calculate on open. From the
   data: no `read11` row differs from emend's output except
   the two of point 6.

## After round 2: the late fixes (P3b)

Thirteen commits on 7dd00e1, to b0a48f4. The set's cases, edits
and manifest stayed round 2's byte for byte. Of the 175 inputs
174 are round 2's byte for byte. One departs: the third
recalculation workbook carries `emend-calc`'s own first-pass
values as cached values, and 15 of them are now 0 (one cell on
each of two sheets, 13 on the third). No formula changed and
nothing outside those cells changed. Excel's values for them
come from a full recalculation of the same formulas (ruling
K 2).

emend's new results against round 2's returned files:

`excel11`: rows 1383; same_double 1051, digits_15 11, same 263,
differ_value 0, differ_kind 0, pre_differ 0, refused 40,
after_pre_differ 0, eye 5, created 2, not_loaded 11; gate 0.
`read11`: rows 1045; same_double 687, same 221, differ_value
40, differ_kind 32, recalc_differ 13, refused 36, eye 5,
not_loaded 11; gate 0.

The 85 gate rows of round 2 are 0. `read11`'s rows that changed
class are the rows whose emend value changed: Excel had read
round 2's outputs, which held the old values. They are
information and gate nothing (ruling K 5).

The corpus measure at 7dd00e1 and at b0a48f4: 263156 cells
compared in one mode and 263528 in the other, and no cell
changed class.

The writer's change and the sizes (ruling L). The logged run's
check that the core consumer with the feature `cache` on, its
calls not linked, is the same size before and after printed
"no": 874100 and 874372, 272 bytes more. With the calls linked
the change is 256 bytes. The cause is read from the code and
was not measured on its own: the sheet writer reaches the
changed code whenever the feature is on. The finding is
recorded and not fixed. Without the feature the core consumer
is 863616 at both commits, and the budget stays 456360, 2392
under the ceiling 458752.

Not read in Excel: the outputs written by the new code. The
late fixes rest on the tests and on the comparison above, by
the maintainer's decision.

## What 0.3.0 documents from this check

- An area that is exactly a merged range, where one value is
  needed, is `#VALUE!` as in Excel. Three cells of the private
  corpus differ from their cached values by this rule.
- A name over an area of more than one cell, inside a name's
  text, where one value is wanted, is refused as `name_area`.
  Two cells of the private corpus that agreed are now refused
  so; a refusal keeps the cached value.
- The shapes Excel does not load (round 2, point 1) are
  computed by `emend-calc`.
- Results near 0: the rule of round 2, point 2. Between 4 and 8
  is unread. `<>` follows from `=`. The order operators, any
  other `SUM` and an operation that is not outermost keep the
  IEEE result, and Excel's result for them was not read.
- MOD gives `#NUM!` from a quotient of magnitude 1E15 / 7. The
  boundary is unread.
- A negative number to a power whose reciprocal is an odd whole
  number is computed, as Excel gave for `(-8)^(1/3)`. Other
  fractional powers of a negative number stay `#NUM!` and are
  unread.
- A number as text is written in fixed notation through decimal
  exponent 15. 1E15 alone was read; the rest of exponent 15 and
  exponent 16 and up are unread.
- `<>` in a criterion never reads a text cell as a date; `=`
  does.
- Text read as a number in arithmetic takes parentheses and a
  leading `$`, read in an en-US Excel under `+0`. Criteria and
  a function's text argument were not read with these forms.
- A text result is cut at 32767 UTF-16 units. A cut inside a
  pair is unread.
- An empty value given as an argument is 0 to SUM, MIN and MAX
  as to the aggregates read; those three are unread. AVERAGEIF's
  area is cut like SUMIF's, unread.
- A cached text with white space at either end takes
  `xml:space="preserve"`. A tab was not read back in Excel.

## Result

Round 2 read every case. In both modes the only files Excel
repaired or would not open are the 11 probes whose formula
Excel does not load and the five `eye` files, of which four
lost a formula and one its table. Those formulas and that
table are the generator's, and they gate nothing. Each of
round 2's 85 gate rows is fixed, and the comparison of the
fixed code against Excel's values of round 2
leaves none. Each limit above is decided by the maintainer or
stated as unread. On that, planning reads the Excel check as
passed for 0.3.0. That reading is planning's own, made in this
record and in no ruling.
