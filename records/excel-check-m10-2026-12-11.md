# Excel check, Milestone 10 (reference repair and autofit)

Spec: `specs/0058-excel-check-and-release-0-2-0.md`, P3. The
sources of this record, each named where it is used:

- the log beside it, `records/logs/m10p5-p3/results.log`, and
  the two comparison files there: every count is printed in
  them or counted from the lines they hold, and every line
  quoted is in them;
- the maintainer's answers on the variants,
  `records/logs/m10p5-p3/fill-in-filled.txt`;
- the spec itself: its decisions, its P3 section for the gate,
  its Phases table and verifications for the commits, and its
  rulings G to L for the maintainer's decisions, what the set
  holds, and planning's reading of Excel's own delete (ruling
  H 2);
- the record of the fixes, `records/logs/m10p5-p3a`, for the
  commits;
- the opener, `scripts/excel-check-open.ps1`, for what each
  mode does.

Where a statement is inferred and not read, it says so. The
set is generated and fictional (`tools/excel-set`); by the
spec's decision 1 no corpus workbook goes to the Excel machine.

## The machine

One machine for both rounds, as the maintainer wrote it, each
registered sign written (R):

- Microsoft(R) Excel(R) LTSC MSO (Version 2408 Build
  16.0.17932.21140) 64-bit
- Microsoft Windows 11 Home Version 10.0.26300 Build 26300

## What was done

The maintainer ran `scripts/excel-check-open.ps1` in read mode
(Excel reads emend's outputs) and in Excel mode (Excel makes the
same edit on the input and reads its own result; the opener
closes each workbook without saving),
and filled a checklist by eye. `scripts/excel-check-compare.py`
compares the two modes item by item.

- Round 1, 2026-12-11: the set of P2 at 9ff0c89, 353 items, 24
  checklist lines.
- Round 2, 2026-12-11: the set of P3a at 78faaee, after the two
  fixes round 1 led to, 407 items, 25 checklist lines.

Between the rounds the maintainer also opened five variants of
round 1's removal output, and saved Excel's own delete of the
same input; see "The removal" below.

## The gate

A repair prompt or a refusal on any output; a formula, name,
rule, hyperlink or series Excel reads to a different target than
Excel's own edit; a fitted column showing number signs or
narrower than Excel's fit by more than one digit width. Text
differences with the same target, wider columns and widths
within one digit are recorded only.

## Round 1

353 items: 262 equal, 82 differ, 9 error.

1. GATE. Excel offered a repair on the removal output (case 2)
   and could not open it under automation: the 9 error items.
   The checklist's last line names that output. Fixed; see "The
   removal".
2. GATE by the letter, decided to stay: three hyperlink
   locations, one per rename case. emend writes the new sheet
   name; Excel's own rename left the old name in one link of
   each case. The checklist says all six of emend's links reach
   the sheet. Decision (maintainer, 2026-12-11): emend's
   behaviour stays and is documented.
3. GATE. Ten fitted columns narrower than Excel's fit by more
   than one digit: General numbers in two columns of all three
   fonts (1.15 to 1.72 digits), the negative date's column in
   all three (6.72), one indented column in Calibri (1.14).
   Decision (maintainer, 2026-12-11): the General rule fixed;
   the negative date and the indented column documented.
4. Recorded only: 57 other width items, wider or within one
   digit; 12 shown-text items that follow from the widths.

## The removal

The maintainer opened five variants of round 1's output. Each
answer gives one notice: a named range removed from the
workbook part and a formula removed from the first sheet's
part. Four say repair; the fifth, the variant with both changes,
gives the notice with its repair-or-clean field empty, and
ruling H 1 reads it as repaired (the maintainer's
answers, `fill-in-filled.txt`). The maintainer then deleted the
sheet in Excel on the same input and saved; that file is not
committed. Planning read its parts (ruling H 2): Excel writes a
reference to the removed sheet as `#REF!` whole, with no address
after it, in formulas, the defined name and the chart's series
formula, and writes `SUM(First:Gone!B2)` as `SUM(First!B2)`.
emend had written `#REF!` followed by the address, which
ruling H 1 concludes is the form Excel repairs; round 2, that
form gone, was not repaired. Decision (maintainer, 2026-12-11): the
removal writes all of Excel's forms (commit 95aded1; the record
of that phase is `records/logs/m10p5-p3a`).

## Round 2

407 items: 302 equal, 104 differ, 1 error. The checklist's last
line reads no: Excel offered no repair on any output. Excel mode
has no message; read mode has one (point 3).

1. No gate item is new. The two that remain are the ones
   decided in round 1 to be documented: the negative date's
   column in all three fonts (6.72 digits; Excel shows number
   signs for it, and its fit equals the stored width) and
   the one indented column in Calibri (1.14).
2. The hyperlinks: the same three lines as round 1, decided.
3. The removal output opens clean. It has 11 lines not equal.
   Nine are text alone: seven cells, each showing `#REF!` on
   both sides, the rule and the name. Two are the chart's.
   - Excel's own edit, read before any save, shows `#REF!`
     with the address after it (`#REF!B2`), where emend's is
     `#REF!` whole: six cells and the rule. Excel's saved form
     was read for three of those cells and the name alone
     (ruling H 2), `#REF!` whole in each; for the other three
     cells and the rule it was not read. One of the six is two
     references to the removed sheet joined by a colon, which
     emend writes `SUM(#REF!:#REF!)`; Excel opened it with no
     repair and shows `#REF!`;
   - the name: emend writes `#REF!` (the P3a record), which
     Excel reads back as `=#REF!#REF!`; Excel's own edit
     shows `#REF!` with the address;
   - a cell using a name scoped to the removed sheet: emend
     `#REF!`, Excel a workbook-qualified name; both show
     `#REF!`;
   - the chart, two series lines: in emend's output Excel
     reads the series that remains as the first, and the
     second could not be read (the one read-mode message,
     "Parameter not valid"); in Excel's own edit the first
     series has an empty formula and the second is the one
     that remains. Inferred, not read: Excel drops the series
     written `#REF!` on loading. The checklist says the chart
     draws.
   The inferred forms of rulings H 3 and H 5 all opened with no repair:
   a range starting at the removed sheet, a range of the
   removed sheet alone, a whole-column reference, the rule's
   formula.
4. The General rule. Of the eight probes, all eight show the
   same text as Excel's fit in Arial, and six in Calibri and
   in Aptos Narrow (the cases `5-8 calibri` and `5-8 aptos`).
   In those two fonts the columns of `5E-10` and `1.23457E-05`
   are 0.43 and 0.58 digits narrower than Excel's fit, inside
   the gate, and Excel then shows the General number shortened
   to the column: `0` and `1.2346E-05`. Decision (maintainer,
   2026-12-11): documented,
   not fixed.
5. Recorded only: 92 of the 96 width items are wider or within
   one digit; no cell shows number signs but the negative date.

## What 0.2.0 documents from this check

- A rename rewrites hyperlink locations; Excel's own rename can
  leave one stale.
- A chart series on a removed sheet is written `#REF!`; Excel
  appears to drop it on loading.
- A fitted column can be narrower than Excel's AutoFit, within
  about one digit in this check apart from the next two items,
  and a General number may then show shortened (a very small
  number can show as `0`).
- A negative date's column is fitted narrow (1.71 here); Excel
  shows number signs for it at either width.
- An indented column was 1.14 digits narrow in Calibri.

## Result

No output of round 2 was repaired or refused (the checklist's
last line and the messages). Each gate item is fixed or decided
by the maintainer (rulings G 2, H 3 and L 3). On that, planning
reads the Excel check as passed for 0.2.0.
