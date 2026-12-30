# M14 part 3 P4: the stop report after the dry run (specs/0076, ruling Q)

P4 is coded and tested on both targets. The one dry run ended 642 as expected, 0
not, 0 findings, exit 0. Nothing is pushed. I stop here for your reading; no
logged run is started.

**Three things to judge first:** rule 7 failed your conditions, so rule 5 is in,
and it refuses true roots, most of them double roots; there are seven commits,
not five; and I changed two scorers after their first scores.

## The commits, on 5501819 (local; the tree is clean)

1. 79be336d77a47ce20e2dab4182b7fdde7fe77f13: what P3 left.
2. 08282014039f760bf79955a5c1a5b582e070ed92: time texts.
3. ebf9bbb2b796d9abb56c859578913479d909ef15: INDIRECT in the R1C1 style.
4. e9e92f13fffbfb56ccb410e40f9ee89eb88f355a: RATE near -1, rule 5.
5. 9a83d31ebc485665c231c87e76db4e7dfe784674: a result of 0 has no sign.
6. 9a24712a15bf93490742594079f02a27ca1cf3e7: `INDIRECT("R[1.5]",FALSE)` was
   refused as a table; it is `#REF!`. Tests for rules that no test held.
7. 6ed2c36393b6b0e4c0547aae30a51f9018aaf7e3: a wrong number, finding 1 below.

6 and 7 are what the second implementations and the rows showed after the five
were made.

## The dry run

`<phase>/dry1/run.log`, 4260 lines, sha256
d44696cc3d281915c95ccb47204c3b5b09ee91e9601b93d60797540fa6bb6db0, 05:20:00Z to
05:39:58Z on 2026-12-30. Driver `<phase>/dry-driver.sh`, sha256
f12eb3f703ef0619c18ae01b7887e4778df101b671acb965b7c39a0a20986aed.

- The gate's nine steps pass, privacy included.
- Both targets: emend-calc 608 (589 before), calc-survey 153 (152), ref-survey 31.
  Core budget 420120, unchanged.
- 93 of 93 changed rules fail their named test.
- The 39, on copies: without the 192 lines of the 24 names of P2 and P3, and
  without the base's 6 lines of `reference_style_not_read` (each a count of 0; the
  class is gone), the output is the base byte for byte.
- Older case files: 0068, 0070, 0074 and 0075 give P3's logged results byte for
  byte. 0069 has six cases that were refused and are now read, its refused going
  from 12 to 6: hour-6 10, timevalue-5 0, timevalue-6 0.4583333333333333,
  indirect-11 and indirect-14 0, indirect-13 `#REF!`.
- Size on i686 musl against 5501819: 7024 more with recalculate not linked, 6696
  linked. Now 410712 and 542860.
- The tests lose 39 lines: those that held the old refusals of time texts and of
  the R1C1 style, the counts of 23 classes, and lines made longer.

## RATE (ruling Q 9): the scores of 5, 6 and 7

Rates given that are no root ; roots refused. "P1" is a change of sign within
1E-6 of 1 + rate, "own" one within 1E-7 of the rate.

| set | rule 5, P1 | 5, own | 6, P1 | 6, own | 7, P1 | 7, own |
|---|---|---|---|---|---|---|
| calls, 2304 | 0;0 | 0;0 | 0;0 | 0;0 | 0;0 | 0;0 |
| near, 6600 | 6;0 | 0;0 | 6;0 | 0;0 | 0;0 | 0;6 |
| sweep, 6000 | 0;0 | 0;0 | 0;0 | 0;0 | 0;3 | 0;3 |
| fin, 1000 | 0;0 | 0;0 | 0;0 | 0;0 | 0;0 | 0;0 |
| wide, 18702 | 513;792 | 7;830 | 561;4 | 55;42 | 71;835 | 7;1315 |

**Rule 7 fails two of your three conditions.** It refuses three roots of "sweep":
RATE(12,-4930.62,19114.61,5000,0,-0.99), RATE(12,-4351.97,22023.04,5000,0,-0.9)
and RATE(12,-4316.38,5612.56,5000,0,-0.9). It keeps 71 rates of "wide" that are no
root by P1's measure. The held answers of Excel are unchanged under it. So rule 5
is taken.

**What rule 5 refuses that is a root: all in "wide", 792 by P1.** 754 are double
roots of two periods, where the function touches 0 and does not change sign, as
RATE(2,10,-25,-11,0,-0.806...) at -0.8. The other 38 are within 1E-3 of -1. Rule 6
refuses 4 instead of 792 but keeps 48 more that are no root. "wide" is a set I
made, with double roots planted, so its counts say nothing of how common they are.

**What rule 5 gives that is no root.**

- By P1's measure, 6 calls of "near", all within 1E-6 of -1; the first line
  stands for two calls of the set:
  RATE(3,100,-1E20,-100,0,g) with g = -1 + 2^-53: -0.9999999999999999
  the same with g = -1 + 9*2^-53: -0.9999999999999984
  the same with g = -1 + 33*2^-53: -0.9999999999999946
  RATE(1.5,-100,1000000,100,0,-1+1E-9): -0.9999999976325187
  RATE(3,230,-1E20,-230,0,-1+1E-14): -0.999999999999985
- By P1's measure, 513 of "wide": 493 with 1 + rate under 1E-7, 13 under 1E-3, 6
  up to 0.5 and 1 above -0.5. I name the kinds, not each call; the calls and
  answers are in `<phase>/dry1/values/`.
- By the own measure, 7 of "wide", all of one period, where one amount, or
  what two of them leave, is about 1E-9 of the others or less and the doubles'
  rounding turns the sign:
  RATE(1,-301545.04,-2.2351741790771484e-08,301545.0400000008,0,-0.992...): -0.9628934369961216
  RATE(1,-902101.26,-1.3192184269428253e-06,902101.2600005443,0,-0.977...): -0.5875120210609107
  RATE(1,2382.37,2.1966116037219763e-08,-2382.37000000112,0,-0.998...): -0.9490083451958601
  RATE(1,-1.97,-3.8546943414985435e-13,1.9700000000000533,0,-0.998...): -0.862140942719905
  RATE(1,44.94,1.2732925824820995e-11,-44.940000000000104,0,-0.999...): -0.99170923777992
  RATE(1,-10961.2,10961.199988552622,0,1,-0.999...): -0.9999999996927809
  RATE(1,-9.52,9.520000000000032,0,1,-1e-09): -1.5206404186746976e-8

The module's text names the limits. The driver judges only rates at or below -0.5,
so its "wide" line reads 512 and 6: the last call above is outside it. Its
refusals are the same 792 and 830. The three rules' scores come from the trial
before the code (`<phase>/note-probe/`); the dry run scores the coded rule 5 only.

## The values against second implementations

| calls | not held | control |
|---|---|---|
| 81432 of TIMEVALUE, and of HOUR, MINUTE and SECOND together | 0 | 7520 fail with the numbers changed |
| 40000 INDIRECTs in the R1C1 style, from C5 | 0 | 9644 fail with the answers changed |
| 54000 and 65798 of P3 and P2, and MIRR's, again | 0 | (P3's) |

The bits are the same on both targets in all eleven sets, and no answer in them is
a 0 with a sign. 105 answers of "fin" were such a 0 at 5501819.

**The first scores were not clean.** 4 of the time calls and 762 of the R1C1 calls
did not hold. Commit 6 mends the code's part. The rest I settled in the scorer, so
please judge it:

- A text with no digit, `TIMEVALUE("x:")`, gives `#VALUE!`; my scorer had asked for
  a refusal.
- 98 R1C1 texts with a bracket after something that is no form, as `3r[1]`, or
  after nothing, are refused as a table that is not given. My scorer had asked for
  `#REF!` and now takes the refusal.

## Corrections of what I told you or worked with

- The note's working on MIRR's `worth` was partly wrong. With sizes past the
  doubles and a finite sum it does hold where 2^20 times the sum is past them too.
  Comment and test say so.
- My trial of the rows read "ok" in the word "lookup" and so hid rows whose lookup
  test did not fail. I took 92 of 93 for good on it. The driver's trial showed four
  that failed no test: one was finding 1, one a condition with no effect, now
  gone, and two wanted cases. All 93 were tried again with the filter mended.

## Findings

1. **Fixed by commit 7: a wrong number, older than this phase in the quoted form.**
   `ROWS(INDIRECT("[Book1.xlsx]Data!A1:A3"))` gave 3, though ruling O 4 has the
   text refused: the refusal came only when a cell was read. It is refused now in
   either form and style.
2. **Fixed by commit 3, beyond the note.** `INDIRECT("'[Book1.xlsx]Data'!Rate")`,
   a name after such a workbook, was `#REF!` and is refused.

## Tagged cases for P5 and part 4

TIMEVALUE with hours 25 to 99 and minutes 61 to 99; HOUR, MINUTE and SECOND of the
same; arithmetic on a time text and VALUE of one; a range of two R1C1 forms of
different kinds; spaces round an R1C1 text; a plus sign and leading zeros in one; a
step off the sheet, which does not go round; INDIRECT's second argument written
empty; `(D1,E1)` in INDIRECT; a date with a time past its range; MIRR wholly below
0; RATE at a double root.

## What I need from you

1. A ruling on RATE: rule 5 with its refused double roots as a stated limit, which
   is what ruling Q 9 leads to, or another rule. I recommend rule 5: rule
   6 gives more numbers that are no root, and rule 7 refuses roots of "sweep".
2. A ruling on the two changes of the scorers and on commits 6 and 7.
3. Then the word for the logged run, or changes. A doc commit is added to the
   driver's chain by `<phase>/scripts/mk-driver.py`.
