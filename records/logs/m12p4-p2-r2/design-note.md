# M12 part 4, round 2: the design note (specs/0071 rulings F and G)

Written at 8d2a1fc (the doc commit of ruling G, parent 698839a, 11 ahead
of origin 6f23cdd). No code is written. Everything below is a proposal
for planning's reading. Points marked ASK go beyond the ruling's words
and need planning's answer.

"Today" values were printed by calc-survey built at 698839a over a draft
cases file outside the tree. "After" values are worked by hand and, for
`INT` and `MROUND`, by a short calculation over the same doubles; no
changed code has run.

## 0. What needs an answer

1. ASK 1 (section 1.4): `INT` read literally by G 4 changes whole numbers
   of 16 digits or more. I propose a guard.
2. ASK 2 (section 4): five case lines beyond G 9's list (int-13, int-18,
   int-19, small-11, and mround-2's new tag, which is a change to an old
   line). Four new lines and one tag.
3. ASK 3 (section 3): `WEEKNUM` and `YEARFRAC` have no case with a
   logical, and give a number for one, where `WORKDAY` gives #VALUE!.
   Four lines in `0069.txt` would ask Excel.
4. ASK 4 (section 1.6): `MROUND` with a logical written in the formula
   keeps today's value until Excel answers.

## 1. The changes in emend-calc (G 1 to G 8)

One commit for each change, with its test and its comment, as the spec's
P3 section has it: seven commits. Paths are under
`crates/emend-calc/src/eval/`.

### 1.1 N of an area (G 1): information.rs

- Change: in `apply`, for `N` alone, an area argument is replaced by the
  value of its cell at row 1, column 1 before `scalar` is called. The
  other nine functions keep implicit intersection.
- Consequence: `N` of an area no longer depends on the formula's own
  cell, so with no own cell known it gives a value where it was refused
  as `area`.
- Kept: a defined name that is an area of more than one cell is still
  refused as `name_area`, as in every one-value place. Excel was not
  asked about it.
- Test: `N` over A1:A7 is 1 (A1) with the formula in row 3, in row 9 and
  with no own cell; an area whose first cell is a text gives 0; one whose
  first cell is an error gives that error.
- Tests that change: `one_value_by_implicit_intersection`. Its line for
  `N(A1:A7)` in row 3 gives 1 by either rule (A3 is TRUE), so it moves to
  the new test, and `N` leaves the list of functions refused as `area`.
- Comment rewritten: the choice at information.rs 51 (`N` of an area) and
  the module's opening sentence that each function takes an area by
  implicit intersection.

### 1.2 SMALL's k (G 2): aggregate.rs

- `LARGE` shares the code. Both are the function `large`, which reads k,
  reads the array, gives #NUM! for k below 1 and then rounds k up
  (`k.ceil()`).
- `LARGE` today rounds k up, and Excel has answered that:
  `records/logs/m11p6-round2/results-excel11.txt`, F11t009,
  `LARGE(C1:C4,2.1)` over 5, 3, 5, 1 gave 3, the third largest; F11t010,
  k 0.5, gave #NUM!; F11t011, k 4.01 of 4 numbers, gave #NUM!. `LARGE` is
  not changed.
- Change: `k.ceil()` for `LARGE`, `k.trunc()` for `SMALL`. The check for
  k below 1 stays before it, so k 0.9 is #NUM! as before.
- Consequence: a k between the count and the count plus 1 is now in
  range for `SMALL`: k 3.5 of three numbers gives the third, where it
  was #NUM!. No case has asked this; small-11 does (ASK 2).
- Test: over 5, 3, 9: k 1.9 gives 3, 1.1 gives 3, 2.5 gives 5, 0.9 gives
  #NUM!, 3.5 gives 9; and `LARGE` with k 2.1 still rounds up.
- Test that changes: `small_reads_as_large_does`, `SMALL(C1:C4,1.2)`,
  from 3 to 1. The test is renamed, since the two no longer agree on k.
- Comments rewritten: aggregate.rs 80 (`SMALL` read as `LARGE`) and 139
  (its k rounded as `LARGE`'s).

### 1.3 PRODUCT's missing argument (G 3): aggregate.rs

- Change: `PRODUCT` leaves out its `Item::Missing` arguments before
  `over` is called. `numbers`, which `SUM` and the others share, is not
  changed. `PRODUCT` of nothing but missing arguments takes no number
  and gives 0, by the rule in place.
- Kept: an empty value a function gives (`IFERROR` of an empty cell)
  is still the number 0 to `PRODUCT`. Excel was not asked.
- `SUBTOTAL` 6 takes references alone, so it is not affected.
- Test: `PRODUCT(2,,3)` is 6, `PRODUCT(2,)` is 2.
- Test that changes: aggregate/tests.rs 407, `PRODUCT(2,)` from 0 to 2.
- Comment rewritten: aggregate.rs 136 to 138.
- Not changed, for planning to know: `STDEV`, `STDEVP`, `VAR`, `VARP`,
  `MEDIAN`, `MODE`, `AVERAGEA`, `MAXA` and `MINA` also take a missing
  argument as 0, and no case asks. `COUNT(1,,2)` was asked and agrees at
  3, so Excel does count one there. sumsq-6 agrees, but gives 4 by either
  rule.

### 1.4 INT (G 4): math.rs

- G 4's words give floor of `fifteen(n)`, the function `CEILING` and
  `FLOOR` use on their quotient.
- ASK 1. Taken literally, that also rounds a number of 16 digits or more:

  | n | floor today | floor of the 15-digit decimal |
  |---|---|---|
  | 2^53 - 1 = 9007199254740991 | 9007199254740991 | 9007199254740990 |
  | 1234567890123456.5 | 1234567890123456 | 1234567890123460 |

  I do not think the ruling means this. Proposed rule: when the 15-digit
  decimal of n is the next whole number up, `INT` gives that whole number;
  otherwise it is the floor of the double, as today. Over every case of
  section 4 but int-18 the two readings give the same value.
- Where the boundary falls under the rule: by the decimal and not by a
  count of steps. Under 3 it lies between 11 and 12 steps; under 100
  between 3 and 4 steps. So one, two, four and eight steps under 3 all
  give 3, and those cases alone cannot show the far side. int-13, sixteen
  steps, gives 2 and does (ASK 2).
- A negative number: -3 - 2^-51, one step under -3, gives -3 where it
  gave -4.
- `TRUNC` is not changed.
- Test: int-8 to int-19 of section 4 and `INT(-0.5)`.
- Test that changes:
  `int_on_the_double_and_trunc_on_the_decimal_differ_below_a_whole_number`,
  `INT(3-2^-51)` from 2 to 3, and its name.
- Comments rewritten: math.rs 23 and 53 to 55.

### 1.5 FLOOR(0,0) (G 5): math.rs

- Change: in `multiple`, the check for n 0 moves before the check for a
  significance of 0. `CEILING` and `MROUND` give 0 for both already.
- Test: `FLOOR(0,0)` is 0, `FLOOR(5,0)` and `FLOOR(-5,0)` are #DIV/0!.
- Test that changes: `ceiling_floor_and_mround_for_each_pair_of_signs`,
  `FLOOR(0,0)` from #DIV/0! to 0.
- Comments rewritten: math.rs 31 to 32 and 64.

### 1.6 MROUND and a logical (G 6): math.rs

- Change: in `apply`, for `MROUND` alone, an argument that is an area (so
  a cell) and whose value is a boolean reads as #VALUE!. Either argument.
  The arguments are still read left to right, the first one's error
  first.
- ASK 4. A logical written in the formula, `MROUND(TRUE,2)`, keeps
  today's value, 2, since G 6 names a cell. mround-17 asks Excel.
  `ISEVEN` and `ISODD` refuse both, but only the cell was asked of Excel
  (iseven-10, isodd-10).
- Test: a cell holding TRUE as the number and as the multiple is #VALUE!;
  `MROUND(TRUE,2)` is 2; a cell holding TRUE before a cell holding #N/A
  gives #VALUE!, and after it #N/A.
- Test that changes:
  `each_of_the_14_over_each_kind_of_first_argument_by_reference_and_written`
  gains one exception, `MROUND` by reference over the boolean cell.
- Comments rewritten: math.rs 6 to 11, which reads every boolean as 1 or
  0, and the `MROUND` entry at 33.

### 1.7 MROUND's quotient (G 7): math.rs

- Change: in `multiple`, the quotient is `n / s` as it is for `MROUND`,
  and `fifteen(n / s)` for `CEILING` and `FLOOR` as today. The product is
  still given as its 15-digit decimal.
- Test: `MROUND(6.05,0.1)` is 6, `MROUND(7.05,0.1)` is 7.1, and mround-19
  to mround-21.
- Test that changes:
  `the_quotient_and_the_product_are_taken_as_15_digit_decimals`,
  `MROUND(6.05,0.1)` from 6.1 to 6.
- Comments rewritten: math.rs 33 to 35, 56 to 58 and 59 to 60.

The core is not touched, so its budget cannot move. By the spec, no
corpus workbook calls one of the 89, so the counts over the 39 are
expected unchanged.

## 2. G 6's list: the functions with a logical

A case counts when TRUE or FALSE stands in its formula, outside a text,
or in an input cell.

`0068.txt`, all read by Excel: 58 cases over 38 functions. 57 agree;
mround-2 alone differs.

| Kind | Functions | Cases | Agree |
|---|---|---|---|
| a test of kind | ISBLANK, ISTEXT, ISNONTEXT, ISERROR, ISERR, ISNA, ISLOGICAL | 8 | 8 |
| logic | OR | 4 | 4 |
| a logical gives #VALUE! | ISEVEN, ISODD | 2 | 2 |
| N | N | 2 | 2 |
| counts and statistics | COUNT, COUNTBLANK, AVERAGEA, MAXA, MINA, MEDIAN, SMALL, STDEV, STDEVP, VAR, VARP, PRODUCT, SUMSQ | 28 | 28 |
| a logical is 1 or 0 | ROUNDUP, ROUNDDOWN, INT, TRUNC, CEILING, FLOOR, SQRT, POWER, EXP, LN, LOG, LOG10, SIGN | 13 | 13 |
| changed by G 6 | MROUND | 1 | 0 |

`0069.txt`, not read in round 1: 21 cases over 11 functions. CONCATENATE,
MID, EXACT, T, HOUR, SECOND, DAYS360, WORKDAY and INDIRECT have 1 each,
HLOOKUP 3, ADDRESS 9.

`0070.txt`, not read in round 1: 53 cases over 9 functions. PV, IRR and
NPER have 1 each and NPV 2. The 48 of the five database functions count
because their block holds one TRUE.

Round 2 sends both files whole, so all of these are answered then.

## 3. A gap the list shows (ASK 3)

`MROUND`, `ISEVEN` and `ISODD` were, to my knowledge, add-in functions of
Excel before 2007, and those three give #VALUE! for a logical in a cell.
This is my recollection, not a record. Of the 89, `WORKDAY`, `WEEKNUM`
and `YEARFRAC` have the same origin. workday-5 asks for `WORKDAY`, where
emend-calc gives #VALUE!. Nothing asks for the other two, and emend-calc
gives a number:

| Proposed line for 0069.txt | Input | emend-calc today |
|---|---|---|
| `WEEKNUM($1)` | TRUE | 1 |
| `WEEKNUM(45000,$1)` | TRUE | 11 |
| `YEARFRAC($1,$2)` | TRUE, 400 | 1.0888888888888888 |
| `YEARFRAC(1,400,$1)` | TRUE | 1.0916552667578658 |

#VALUE! from Excel would contradict each. The file goes to Excel whole in
this round, so the four lines cost no further round. No code changes for
them now. If accepted they take a new tag, `G6-logical-cell`.

## 4. The case lines of 0068.txt (G 9)

Tags are the ones in place, but for one new tag, `G6-mround-logical`.
mround-2 moves to it from `-`: LibreOffice gives 2 there, so after the
change the line differs from LibreOffice and may not stay untagged.

"Sent again" are the eight of round 1. For int-8, "one step" of G 9 is
already this case.

| Id | Formula | Inputs | Today | After | Excel's answer that contradicts the rule |
|---|---|---|---|---|---|
| n-8 (again) | N($1:$2) | 3, 4 | #VALUE! | 3 | read: 3 |
| small-6 (again) | SMALL($1:$3,1.9) | 5, 3, 9 | 5 | 3 | read: 3 |
| product-3 (again) | PRODUCT(2,,3) | | 0 | 6 | read: 6 |
| int-8 (again) | INT(3-2^-51) | | 2 | 3 | read: 3 |
| int-9 (again) | INT($1) | 2.9999999999999996 | 2 | 3 | read: 3 |
| floor-13 (again) | FLOOR(0,0) | | #DIV/0! | 0 | read: 0 |
| mround-2 (again) | MROUND($1,2) | TRUE | 2 | #VALUE! | read: #VALUE! |
| mround-15 (again) | MROUND(6.05,0.1) | | 6.1 | 6 | read: 6 |
| int-10 | INT(3-2^-50) | | 2 | 3 | 2: the boundary is under two steps |
| int-11 | INT(3-2^-49) | | 2 | 3 | 2: it is between two and four steps |
| int-12 | INT(3-2^-48) | | 2 | 3 | 2: it is between four and eight steps |
| int-13 (ASK 2) | INT(3-2^-47) | | 2 | 2 | 3: it is past sixteen steps, wider than 15 digits |
| int-14 | INT(3+2^-51) | | 3 | 3 | any but 3 |
| int-15 | INT(-3-2^-51) | | -4 | -3 | -4: the rule is not the same below 0 |
| int-16 | INT(100-2^-46) | | 99 | 100 | 99: at this size one step is not passed over |
| int-17 | INT(100-2^-44) | | 99 | 99 | 100: the boundary counts steps, not decimals |
| int-18 (ASK 2) | INT(2^53-1) | | 9007199254740991 | 9007199254740991 | 9007199254740990: the literal reading of G 4 |
| int-19 (ASK 2) | INT(123456789012345+0.5) | | 123456789012345 | 123456789012346 | 123456789012345: Excel does not round up a true half |
| small-8 | SMALL($1:$3,1.1) | 5, 3, 9 | 5 | 3 | 5: k 1.1 is rounded up |
| small-9 | SMALL($1:$3,2.5) | 5, 3, 9 | 9 | 5 | 9: k is rounded to the nearest or up |
| small-10 | SMALL($1:$3,0.9) | 5, 3, 9 | #NUM! | #NUM! | 3: k below 1 is taken as 1 |
| small-11 (ASK 2) | SMALL($1:$3,3.5) | 5, 3, 9 | #NUM! | 9 | #NUM!: the range is checked before the fraction is dropped |
| n-10 | N($1:$2) | "x", 4 | #VALUE! | 0 | 4: Excel takes the first number, not the first cell |
| product-7 | PRODUCT(2,) | | 0 | 2 | 0: a missing argument at the end counts |
| floor-15 | FLOOR(5,0) | | #DIV/0! | #DIV/0! | 0 or another error |
| mround-17 | MROUND(TRUE,2) | | 2 | 2 | #VALUE!: a written logical is refused too |
| mround-18 | MROUND($1,$2) | 5, TRUE | 5 | #VALUE! | 5: only the first argument refuses a logical |
| mround-19 | MROUND(1.15,0.1) | | 1.2 | 1.1 | 1.2: the quotient 11.499999999999998 is taken as 11.5 |
| mround-20 | MROUND(4.35,0.1) | | 4.4 | 4.3 | 4.4: the quotient 43.49999999999999 is taken as 43.5 |
| mround-21 | MROUND(-6.05,-0.1) | | -6.1 | -6 | -6.1: the rule is not the same below 0 |

- int-19 is the weakest point of the rule: a number halfway between two
  whole numbers goes up, because its 15 digits hold no decimal.
- floor-15 repeats floor-12, `FLOOR` of cells holding 5 and 0, which
  agreed at #DIV/0! in round 1. It is kept because G 9 names it.
- New lines: 22 (int 10, small 4, n 1, product 1, floor 1, mround 5).
  `0068.txt` goes from 387 case lines to 409.
- Against LibreOffice, by its values in P1's logged run, the 387 old
  cases should stay at agree 317 and differ 68. small-6, int-8, int-9 and
  floor-13 come to agree; n-8, product-3, mround-2 and mround-15 come to
  differ, each tagged. LibreOffice's values for the 22 are not known;
  every one is tagged.

## 5. rept-7 in 0069.txt (F 3)

One line: `"<"&REPT("",1E308)&">"` becomes `"<"&REPT("",9E307)&">"`.
emend-calc gives `<>` for the new line, as for the old. 1E308 is the only
constant of that size in the three files. LibreOffice gave #VALUE! for
the old line; the tag `A6-rept-empty` covers the difference.

## 6. dsum-11 left out of Excel's workbook (F 4)

- The cases file says so itself, in one header line beside `# tags:`,
  which every present reader takes as a comment:

      # not-sent: dsum-11

- `parse` keeps the ids named there and refuses one that is no case.
- One function gives the file as Excel gets it: the cases without those,
  and the list of those left out. `--cases-manifest`, `--cases-excel` and
  `--cases-results` serve the Excel route alone and always use it.
  `--cases-write` uses it when given a last word `excel`.
- `--cases-excel` prints `summary not_sent 1` and
  `not_sent dsum-11 DSUM F7-written-value`. It is in no other count, and
  the comparison can still be whole. A results line that names dsum-11
  is an unknown line, so not whole.
- The LibreOffice route does not change: dsum-11 stays in its workbook
  and its comparison, where emend-calc gives #VALUE!.
- In Excel's workbook the cases after dsum-11 stand one row higher and
  their blocks move. The tool writes the manifest and reads the results
  from the same reduced file, so rows and ids match.
- dmax-7 has the same tag and stays: it gives a text where the criteria
  go, and Excel removed one formula only from that workbook, dsum-11's.
- Tests: a file with one case not sent; its Excel workbook, manifest and
  results lack the case; the comparison counts it in `not_sent` alone and
  is whole; the plain workbook is unchanged; an id that is no case is
  refused.

I considered dropping the line in the driver, which needs no tool code.
Then nothing would count the case, so the tool does it.

## 7. The open-error finding (G 10)

- Cause: `results_by_id` checks the row and the id before the kind. The
  opener writes an empty id on an `open-error` line, and on a
  `read-error` line too, so both have the fault.
- Change: the row is always checked; the id is checked only when the kind
  is neither of the two. The arm that gives `not_read` with the message
  is then reached.
- Test: a line as the opener writes it, with an empty id, for each of the
  two kinds: `not_read` 1, `mismatched` 0, the message printed, not
  whole. A line of kind `n` with an empty id is still mismatched. The
  present test gives a `read-error` line an id the opener never writes,
  which is why it did not catch this.
- Check on real data: the new tool over round 1's results file and round
  1's workbooks should print `not_read` 281 and 137 and `mismatched` 0.
  This needs P1's cases files, taken from git at 698839a. The driver can
  do it in the logged run.

## 8. The opener's repair retry (F 5)

- What it did: the first `Workbooks.Open` threw. The script then set
  DisplayAlerts off and opened the file again with CorruptLoad 1
  (repair), the 15th argument. That threw as well, with the same words:
  "Unable to get the Open property of the Workbooks class".
- The script does not show why. The call has its 15 arguments in order,
  and Excel's message gives no cause.
- The retry has worked before: in Milestone 11's round 2 it opened probe
  files (F06t024, F12t010, F14t044, F18t029, F18t030), and it failed on
  others (`records/logs/m11p6-round2/results-read11.txt` 518 to 522, 891
  to 977). So it repairs some files and not others.
- No plain change exists, and I propose none. The opener is staged as it
  is, sha256 cc797d5e.... Asking the maintainer to open a file by hand
  remains the way to learn which formula Excel removes.

## 9. The second stage (G 11)

`<corpus>/work/excel-check-m12-<utc-date>-r2/`, with its zip beside it:

| File | What |
|---|---|
| files/cases-0068r2.xlsx | 32 cases: 2 controls, the 8 of round 1, the 22 new |
| files/cases-0069.xlsx | 281 cases, or 285 with ASK 3 |
| files/cases-0070.xlsx | 136 cases, without dsum-11 |
| manifest.tsv | 449 case lines, or 453 |
| excel-check-open.ps1 | unchanged |
| README.txt, checklist.txt | as round 1's, changed as below |

- The 32 are taken from `0068.txt` by the driver, by a list of ids, into
  a cases file of the run: the header, then the lines unchanged. No tool
  code. The record holds that file. A draft of it, made the same way,
  parses and gives a workbook of 32 cases.
- README: it says the script has now run once, in round 1; that this
  folder is a second one, to be unpacked apart from the first; and that
  the messages line is still wanted.
- Checklist: the same first five lines, and the two by-hand cases of F 9
  (the cycle, the table) with a line each for the recheck. For the cycle
  it asks for File, Options, Formulas, "Enable iterative calculation":
  ticked or not. For the table it asks for the four numbers as they
  stand and the table's range. If the maintainer has answered both by
  then, planning strikes them.

## 10. The dry run and the logged run

One driver, from P1's, in the two modes. The steps:

1. The commits, trees and messages, from 6f23cdd to HEAD.
2. The gate; the crate's and the tool's tests on the host and on i686,
   with the new counts of tests.
3. The core's budget (456344, unchanged) and the two sizes of
   `emend-calc`. These may move a little from 329936 and 478428, since
   the crate changes. The new figures are printed and are for P4.
4. The counts over the 39, equal to the logged baseline.
5. The LibreOffice reference run, whole, of all three files. `0068.txt`
   and `0069.txt` change in their cases. `0070.txt` changes by its header
   line alone, so its workbook must be byte-equal to P1's (88939508...)
   and its totals 79, 47 and 9.
6. The control: a planted reference value gives one more difference.
7. The finding's check over round 1's results (section 7).
8. The Excel route without Excel: results made from emend-calc's own
   values over the three staged workbooks, one untagged case of
   `0069.txt` planted. Expected: one difference, `not_sent` 1 for 0070
   and 0 for the others, each file whole. Then the control with one
   results line dropped.
9. The stage, its listing with sha256, and the zip.

The dry run makes its stage under its own run directory; the logged run
makes it under the corpus's work directory, as P1 did.

## 11. The commits

1. to 7. `emend-calc`: `N`; `SMALL`; `PRODUCT`; `INT`; `FLOOR`; `MROUND`
   and a logical; `MROUND`'s quotient. Each with its tests and comments.
8. The cases tool: `not-sent` and the open-error finding, with tests.
9. The cases files: `0068.txt` (22 lines, one tag), `0069.txt` (rept-7,
   and ASK 3's four lines if accepted), `0070.txt` (the header line).

Between commits 7 and 9 nothing is run against LibreOffice, so no state
of the tree is reported with an untagged difference. All stay local.
