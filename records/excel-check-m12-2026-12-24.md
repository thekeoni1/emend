# Excel check, Milestone 12 (emend-calc coverage)

Spec: `specs/0071-excel-check-and-release-0-4-0.md`, P1 to P3.
The sources of this record, each named where it is used:

- the set and the first stage, `records/logs/m12p4-p1`;
- round 1's fixes and the second stage,
  `records/logs/m12p4-p2-r2`;
- round 2's fixes and the third stage,
  `records/logs/m12p4-p2-r3`;
- round 3's fixes and the comparison of all three rounds read
  again, `records/logs/m12p4-p3`;
- the nine files the maintainer brought back, three a round,
  `records/logs/m12p4-excel`, committed with this record;
- the spec's rulings F to S, for what planning read in each
  round and for the maintainer's decisions. Ruling S corrects
  two figures of ruling K (K 17 and K 18); this record holds
  the corrected ones;
- for `LARGE` alone, Milestone 11's returned files,
  `records/logs/m11p6-round2`.

Every count is printed in one of those files or is a count of
the lines one of them holds; the two relative differences are
computed from values the logs print. Where a statement is inferred and
not read, it says so. The counts before each round's changes
stand in rulings G, K and O alone: the comparison outputs they
were read from were kept outside the tree. A case is named by
its cases file and its id, since one id of the cases proper
(`mode-7`) stands in two files. The set is
generated and fictional (`tools/calc-survey/cases`); no corpus
workbook went to the Excel machine.

## The machine

One machine for the three rounds, as the opener wrote it in
`machine-cases12.txt` each time; the three files differ in
their two times alone:

- Excel version 16.0, build 17932
- Windows (64-bit) NT 10.00
- culture and system locale en-US, decimal separator `.`, list
  separator `,`
- iteration False; calculation found automatic

The maintainer's own Excel has "Enable iterative calculation"
ticked. The opener's instance reports iteration False, and the
staged workbooks do not ask for it.

## What was done

`calc-survey` writes a workbook for each cases file, a formula
a case. The maintainer ran `scripts/excel-check-open.ps1` in the
mode `cases12`: Excel opens each workbook, calculates, and the
script writes each cell's kind, value and formula to
`results-cases12.txt`. `calc-survey --cases-excel` compares a
cases file's lines with the values `emend-calc` gives. A value
agrees when it is the same double or the same in 15 significant
digits (`specs/0062` decision 1). The maintainer filled a
checklist each round; no round had a message before Excel
started, a repair prompt under the script, or a question.

| Round | Date | Cases sent | Results file, sha256 |
|---|---|---|---|
| 1 | 2026-12-22 | 805 | 79c6f4fe22649490d2fc5749e3666d774b87141b697ccd1bb8e7ba79a515b5df |
| 2 | 2026-12-23 | 462 | 3ff5ed95fd85954a7f000be6644ea66bd17ddce11b58cbed66d5f0f45803cf19 |
| 3 | 2026-12-24 | 72 | 35febe58cb1562e80da2186e4da3cec5e9f9b8cd2a0902d1cbf14ee83a3a0ac9 |

Round 3's checklist was given by the maintainer as text in the
planning session; planning wrote the five answers into the
stage's checklist and changed nothing else (ruling N).

After round 3 there was no fourth round. In the 22 cases of
round 2's changes Excel contradicted none (ruling O: 19 agree,
3 are refused as ruled). A probe contradicted one: the change
to `ADDRESS` had reached a text with a first full stop, which
Excel quotes, and it was corrected (ruling O 6). The seven
changes made after round 3 are proven by reading round 3's
results again with the changed code.

## Round 1

805 cases in three workbooks: 387 of `0068.txt`, 281 of
`0069.txt`, 137 of `0070.txt`. Excel read the 387. The other
two workbooks did not open under the script, with its repair
retry or without (ruling F 1).

Opened by hand, Excel repaired each of the two with "Removed
Records: Formula from /xl/worksheets/sheet1.xml part". One cell
lost its formula in each (ruling F 2 to F 4):

- `0069.txt`, `rept-7`: its formula held the constant `1E308`.
  Excel holds no constant in a formula above
  9.99999999999999E+307. The constant became `9E307`.
- `0070.txt`, `dsum-11`: a number where a database function's
  database goes. Excel holds no such formula. The case stays in
  the cases file and is not sent to Excel; the comparison
  counts it apart.

Neither is a finding against `emend-calc`: it computes a
formula Excel would not store.

Over the 387: both controls right, 377 agree, 8 differ, none
refused (ruling G). Each of the eight was changed to follow
Excel:

| Case of `0068.txt` | Formula | Before | Excel |
|---|---|---|---|
| `n-8` | `N` of an area holding 3 and 4 | #VALUE! | 3 |
| `small-6` | `SMALL` of 5, 3, 9 with k 1.9 | 5 | 3 |
| `product-3` | `PRODUCT(2,,3)` | 0 | 6 |
| `int-8` | `INT(3-2^-51)` | 2 | 3 |
| `int-9` | `INT` of a cell holding 2.9999999999999996 | 2 | 3 |
| `floor-13` | `FLOOR(0,0)` | #DIV/0! | 0 |
| `mround-2` | `MROUND` of a cell holding TRUE, by 2 | 2 | #VALUE! |
| `mround-15` | `MROUND(6.05,0.1)` | 6.1 | 6 |

The finding of the round against the tool: the comparison
counted a line with `open-error` as mismatched and printed no
message. It was fixed with a test (ruling G 10).

By hand, in workbooks the maintainer typed: a defined name gave
4, as `emend-calc`. Two cells in a cycle through `INDIRECT` showed
99 and 100 in round 1 and 0 and 1 in round 2, with no warning.
That is what Excel shows for a cycle it iterates, and the
maintainer's Excel has iteration ticked, so Excel takes the
two cells for a cycle, as `emend-calc` does; `emend-calc` gives
neither cell a value and does not iterate. A table's four
numbers summed to 10 on the recheck, as `emend-calc`; round 1's
12 is not explained and is taken for a typing slip (ruling J 3
and J 4).

## Round 2

462 cases: the workbooks of `0069.txt` (285) and `0070.txt`
(136) whole, and a workbook of 41 lines of `0068.txt`: its two
controls, round 1's eight and 31 new cases. All 462 were read, with
no open error (ruling J).

| Cases file | Read | Agree | Differ | Refused | Not read | Stale |
|---|---|---|---|---|---|---|
| `0068.txt`, 41 sent | 41 | 35 | 4 | 0 | 0 | 0 |
| `0069.txt`, 285 sent | 283 | 259 | 11 | 10 | 2 | 1 |
| `0070.txt`, 136 sent | 136 | 97 | 28 | 9 | 0 | 0 |

Read holds each file's two controls, which were right. Round
1's eight all agreed. The two not read are `mid-9` and
`replace-10`, where Excel gave half of a surrogate pair; the
stale one is `indirect-12`, which refers to its own cell and
which Excel left uncalculated (ruling K 20).

Fourteen changes followed (ruling K 1 to K 14). Twelve give
Excel's answer for the cases round 2 asked; items 5 and 14 end
in a refusal where Excel gave a value:

1. `MODE` gives #VALUE! for a missing argument.
2. `SMALL` gives #NUM! where k is under 1 or over the count.
3. `MROUND` gives #VALUE! for a logical in either argument.
4. `FIND` and `SEARCH` count their start and their result in
   UTF-16 code units.
5. `MID` and `REPLACE` count in UTF-16 code units; a piece that
   begins or ends inside a pair is refused, class
   `split_character`.
6. `SEARCH` with an empty text to find gives #VALUE! where the
   start is one past the text's end.
7. `WEEKNUM` with its type missing counts as type 1.
8. `WEEKNUM` and `YEARFRAC` give #VALUE! for a logical.
9. `ADDRESS` does not quote a sheet text for a full stop inside
   it.
10. `PV` and `FV` compute their formula at a rate of -1 and
    under.
11. `IRR` gives #VALUE! for an error among its values and for a
    guess of -1 and under.
12. A database function reads a written `TRUE` as its first
    column.
13. A database's records end at the sheet's last row in use:
    Excel gave 237 for whole columns and for 1000 rows alike on
    a sheet whose last row is 241.
14. `TIMEVALUE` of a text whose minute or second is 60 or over
    is refused, where it gave #VALUE!; Excel carried the minute.

The maintainer decided two limits on 2026-12-23 (ruling K 17
and K 18); they are listed under "What 0.4.0 documents".

## Round 3

72 cases: six controls, 22 lines of round 2's changes, 40
probes and 4 cases sent for a new tag. All 72 were read (ruling
N).

| Cases file | Read | Agree | Differ | Refused |
|---|---|---|---|---|
| `0068.txt`, 20 sent | 20 | 10 | 8 | 0 |
| `0069.txt`, 30 sent | 30 | 22 | 3 | 3 |
| `0070.txt`, 22 sent | 22 | 13 | 7 | 0 |

Of the 22 cases of round 2's fourteen changes, 19 agreed and 3
were refused as ruled (`mid-9`, `replace-10`, `timevalue-6`).
Of the 40 probes, 26 agreed and 14 differed. Seven changes
followed Excel (ruling O 1 to O 7):

1. `MROUND`: Excel rounded eight of thirteen halves up and five
   down, with the multiple 0.1. With three from rounds 1 and 2
   that is sixteen answers. One rule fits all sixteen: with q the
   double quotient and n its floor, the count is n + 1 where
   q - n is at least 0.5 - 2^-48, else n.
2. `REPT` gives #VALUE! for a count of 2147483648 or more,
   whatever the text.
3. `RATE` gives #VALUE! for a guess of -1 or less.
4. `PV` at the rate -1 with a count of periods above zero gives
   #DIV/0!.
5. `SEARCH` counts a question mark as one UTF-16 unit.
6. `ADDRESS` quotes a sheet text whose first character is a
   full stop.
7. A logical in a cell given as a database function's field is
   read as the written one is.

## The three rounds read again

The logged run of `records/logs/m12p4-p3` (its `run.log`, 272
checks as expected, 0 not) compares each round's results file
with the code after the last change:

| Round | Cases file | Read | Agree | Differ | Refused |
|---|---|---|---|---|---|
| 1 | `0068.txt` | 387 | 385 | 0 | 0 |
| 2 | `0068.txt`, 41 sent | 41 | 39 | 0 | 0 |
| 2 | `0069.txt` | 285 | 269 | 0 | 14 |
| 2 | `0070.txt` | 136 | 104 | 21 | 9 |
| 3 | `0068.txt`, 20 sent | 20 | 18 | 0 | 0 |
| 3 | `0069.txt`, 30 sent | 30 | 25 | 0 | 3 |
| 3 | `0070.txt`, 22 sent | 22 | 16 | 4 | 0 |

Read holds the two controls of each file. The run checks that
no case that agreed before round 3's seven changes differs or
is refused after them. Agreement
includes agreement in 15 significant digits: for
`MROUND(1.15,0.1)` `emend-calc` gives 1.2 and Excel
1.2000000000000002.

The 21 that differ and the 23 refused in round 2's rows are the
limits below; round 3's four and three are among them.

## What 0.4.0 documents from this check

Differences that stay, by the maintainer's decision of
2026-12-23:

- Last digits. `PV`, `FV`, `NPV`, `NPER`, `IPMT` and `PPMT`
  differ from Excel in the last digits on nine cases of
  `0070.txt` (`pv-2`, `fv-1`, `npv-1`, `npv-2`, `nper-2`,
  `nper-6`, `ipmt-6`, `ipmt-7`, `ppmt-2`). The largest relative
  difference is 4.0e-14, at `fv-1`, where the exact value,
  computed by planning to 50 digits, rounds to `emend-calc`'s
  double.
- `IRR` and `RATE`. Twelve cases differ where both give a
  value (`irr-3`, `irr-6`, `irr-9`, `irr-12`, `rate-1`,
  `rate-3`, `rate-5`, `rate-6`, `rate-7`, `rate-9`, `rate-12`,
  `rate-15`); the largest relative difference is 1.0e-10, at
  `irr-12`. Four long flows are refused as not settled where
  Excel gave a value (`irr-8`, `irr-11`, `rate-8`, `rate-11`),
  and three cases are refused where Excel gave #NUM!
  (`irr-15`, `rate-14`, `rate-17`).

Refusals that stay where Excel gave a value or an error, all
of `0069.txt` but the last two:

- `mid-9` and `replace-10`: Excel gave half of a surrogate
  pair, which no text of `emend-calc` holds.
- `char-5` and `code-5`: the code page.
- `now-6`: no date given by the caller.
- `hour-6`, `timevalue-5` and `timevalue-6`: a time text
  `emend-calc` does not read.
- `indirect-9`, `-10`, `-11`, `-13` and `-14`; `indirect-12`
  is a cycle on both sides.
- `dcount-5` and `dcount-6` of `0070.txt`: a computed
  criterion.

Rules that reach past what Excel was asked, each marked in the
code's comments:

- `MROUND`'s rule applies to every multiple, though Excel was
  asked 0.1 alone, and no answer lies between the shortfalls
  2^-48 and 2^-47.
- A database's last row in use counts a row whose cells hold a
  style alone; Excel was not asked. When the caller does not
  give the rows in use, the records run to the area's end.
- A question mark or a star of `SEARCH` may begin inside a
  surrogate pair. The other functions that take wildcards were
  not asked and count a question mark as one whole character.
- In `ADDRESS`, a last full stop and a full stop after a
  workbook part stay bare.
- `RATE` was asked the guess -1 alone; `FALSE` in a cell as a
  database's field was not asked; `FV` where its power is no
  real number, or where it divides by 0, was not asked.

`LARGE` was not changed with `SMALL`. No case of `LARGE` with
such a k was in this check's set; Excel's answers of Milestone
11 stand (`records/logs/m11p6-round2`, the cases F11t009 to
F11t011).

Not explained: why the opener's repair retry did not open the
two workbooks Excel repaired by hand in round 1.

## Result

In the workbooks Excel opened, every case agrees with Excel
after the last change but the 21 differences and 23 refusals
listed above, each a decided limit or a ruled refusal. No
workbook was repaired or refused apart from the two of round 1,
each for one formula Excel itself does not store.

The following sentence is planning's own reading and no
ruling's: the Excel check is passed for 0.4.0.
