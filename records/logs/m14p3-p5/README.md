# Milestone 14 part 3 P5: the reference run and the size (specs/0076)

Rulings S to Y. 650 cases for the 24 new functions, the 15 that P1 moved and P4's limits go through LibreOffice and against exact values, and the part's size is measured. The first run's check found that
`PV`, `FV` and `PMT` lose a small growth; that is fixed, and the whole was run again. The later checks found that at long terms `RATE`, `FV`, `PV`, `IPMT` and `PPMT` can be wrong with no error where terms cancel, and that these but `RATE`, and `PMT`,
are `#NUM!` for some ordinary numbers. 0.4.0 has all of it. It is not fixed: the module states it as limits.

`<phase>` is `<home>/.cache/emend-build/m14p3-p5`. **Line numbers are `run-2.log`'s where no other file is named.** `run-1.log` is of the first run and is not the record's run (ruling V 1).

## The commits, on 45d45a1

- 57c4238: ruling T.
- 1d80e66: the limits P4 left unsaid, and four tests for rules that no test held (rulings S and T 3).
- a48244d: `tools/calc-survey/cases/0076.txt` and its test. The dry run's commit.
- c7f0aab: ruling U. The first logged run's commit.
- d369ae4 and 8a30f48: rulings V and W.
- da919d9: the fix of `PV`, `FV` and `PMT`, the limits of `NPV` and `RATE` in the module, three tests.
- 502f680: the call of `RATE`'s limit has two roots; da919d9 named one. Comments alone. Size and corpus are of this `crates/`.
- e744c9d: rate-19 and rate-20, the calls of `RATE`'s limit. The second logged run's commit.
- 76a6ce0: ruling X.
- b1222a3: the limits of `PMT`, `IPMT` and `PPMT` in the module. Comments alone.
- 1058ab8: ruling Y.
- 455cb46: the limits of `FV` and `PV`, and more of `IPMT` and `PPMT`. Comments alone.

**The run was made two commits of comments before 455cb46** (rulings X 6 and Y 3). `after-2.log` shows, outside a run, that with comments taken out `crates` at 455cb46 is e744c9d's, that the gate's nine steps pass there, and the tests on both
targets (20 as expected, 0 not, 0 FINDING). `after-1.log` is the same check at b1222a3 (20 as expected, 0 not, 0 FINDING). Neither has a reference run, size or corpus.

Against P4's code, 2f15325, the crates differ outside comments and tests by the fix alone: one new function and three lines (997).

## The runs

| Run | At | As expected, not, FINDING |
|---|---|---|
| trial | a48244d | 630, 0, 0 |
| dry, without the corpus | a48244d | 614, 0, 0 |
| first logged | c7f0aab | 635, 0, 0 |
| second trial | e744c9d | 667, 1, 0 |
| **second logged** | e744c9d | **669, 0, 0** |

- **The first logged run passed, and two of its count lines are false**: its second reference dropped the cells of a block for `NPV`, so npv-10 counted as the same. Right is 343 the same and 63 misses, not 344 and 62. No control had a case with a block.
- **The second trial's one failure** was the size: the driver still expected P4's (`trial-2.log` 4253). The fix moves it, so the driver now expects the trial's own figures. The second logged run's check of the size at 502f680 therefore shows that the figure repeats, and no more (ruling X 7).
- The drivers of the trials are in their logs. The first trial is not in the record: `<phase>/try1/run.log`, sha256 5b9e72d2368f905045dfaa57811c109493fcc9279345ec05ae88a0d180db816a. Both trials had the corpus lane over 39 fictional workbooks (ruling T 5).

The second logged run:

- The gate: nine PASS (1039 to 1058).
- Tests on the host and on i686: emend-calc 615, seven new; calc-survey 154, one new; ref-survey 31 (1703 to 2781).
- The core's budget: 420120, unchanged (2894).
- Eleven lines changed in a copy, nine of the code and two of the case file: each run fails the test named for it (2907 to 3019).
- Older case files 0068, 0069, 0074 and 0075: P4's logged results byte for byte; 0070 with pv-2 moved (4172 to 4229).
- The 39, on copies: P4's logged output byte for byte (4288). The corpus equals its manifest before and after (4264, 4323).
  It was read twice in P5, once in each logged run.

## The fix: `PV`, `FV` and `PMT` (ruling V 2)

(1 + rate)^-nper was worked as the growth less 1, plus 1, so of a small one only what lies above 1.1E-16 was left. 0.4.0 has the same fault. `finding-growth.md` has the calls: `PV(0.1,200,0,-1000000)` was wrong
from the ninth digit, `PV(0.1,400,0,-1E20)` was 0 for 2772.847191210572, `FV` lost it at rates below 0 and `PMT` with a future value. The readers: `PV`; `FV`; `PMT`; `IPMT` and `PPMT`, by both. The formula is as it was (ruling A 2).

- `a_small_growth_keeps_its_digits_in_pv_fv_pmt_ipmt_and_ppmt` holds the finding's eight calls and one each of `IPMT` and `PPMT`, on both targets, within 1E-15 of the exact value.
- `the_financial_functions_give_one_checksum` has new sums for `PV`, `PMT`, `IPMT` and `PPMT`; `FV`, `NPER`, `NPV`, `IRR` and `RATE` keep theirs.
- Of the six case files three values move, by last digits: pv-2 of 0070, 503.82554079402547 to 503.8255407940255; pv-3 of 0076, 196.86891402364574 to 196.86891402364586; pmt-3 of 0076, -129.08116086799095 to -129.08116086799092.
- Of the 125 numbers held of Excel 75 are its double, before and after; none is lost or gained. 99 agree to 15 digits, 98 before (`held-count.txt`).

## `RATE` at long terms: a stated limit, and a fault (rulings V 4 and W)

`RATE` keeps the same step. `finding-rate.md` measures it against exact roots: over 34425 calls of P1's and P4's sets it costs last figures alone, at most 1.9E-12 of the rate. 12 calls are wrong with the step and without it, the stated limits, and one counts as wrong with it and is refused without it: every rate solves that call, so it is wrong only by the measure. Over 6000 calls of 30 to 600 periods made from a true rate:

| Future value over present value | Calls | Right to 1E-10 | Wrong by more | Refused | Right with the growth itself |
|---|---|---|---|---|---|
| below 1E6 | 2955 | 2954 | 0 | 1 | 2954 |
| 1E6 to 1E10 | 1134 | 751 | 213 | 170 | 1049 |
| 1E10 to 1E14 | 671 | 324 | 74 | 273 | 608 |
| 1E14 and above | 1240 | 226 | 77 | 937 | 669 |

**Counted again with every root** (ruling X 8): the finding scored each rate against one root, and 1124 of the 6000 calls have two. Against every root the counts are the same in each band (`rate-roots.txt`), so ruling W 1's stand (roots with 1 + rate from 1E-6 to 1E4): 364 wrong
and 1380 refused of the 3045 with a future value of 1E6 times the present value or more, and none wrong of the 2955 below. The bound is soft: of 1961 calls below it that the third check made, one was wrong by 1.3E-10 (its K3-6).

`rate-score.txt` has the first scores. The ratio says little where the present value is 0; there the growth over the term decides (second check, K3-1). Tagged `W1-long-term`: rate-19, a wrong rate, and rate-20, a refused root. **`finding-rate.md` is wrong in one place**: rate-19's call has two roots, 0.1006236524968714 and 0.102, and 0.102, the rate it was made from,
is the nearer to what emend-calc gives. The second reference showed it. The module names both.

## `FV`, `PV`, `PMT`, `IPMT` and `PPMT` at long terms: stated limits, and faults (rulings X and Y)

The second check found them in the last three (`finding-periods.md`), the third in `FV` and `PV` (`finding-balance.md`). 0.4.0 has them too.

**A wrong number with no error**, in all but `PMT`: `FV` is the difference of two terms, `PV` too, with `s` in place of the growth, at a rate below 0, and `IPMT` and `PPMT` are worked from `FV`.

| Call | Given | Right |
|---|---|---|
| `FV(0.1,360,-100,1000)` | -1152 | -1044.233050490026 |
| `FV(1,60,-1000,1000)` | 0 | -1000 |
| `PV(-0.5,60,-500,1000)` | 0 | -1000 |
| `PPMT(0.1,360,400,1000)` | -10.399999999999991 | -2.008629832016363 |
| `IPMT(0.294,1132,1200,156214,-247710)` | 2.3168379643479952E+115 | -45926.916508492286 |

**`#NUM!` for an ordinary number**, in all five, where a step passes the doubles: `FV(0.5,1800,-50,100)` for -100, `PV(-0.5,1100,-500,1000)` for -1000, `PMT(-0.99,160,1000,500)` for -495.

**A growth below 2.2E-308 keeps few digits or is 0**, in all five, and so does the payment inside `IPMT` and `PPMT`, as in `NPV`: `PV(1E64,5,0,-1E300)` gives 9.99988867182683E-21 for 1E-20, `IPMT(0.5,1750,1845,0,-1E20)` 0 for -622.6000267280193.

How often, against the payment, for calls of type 0 at rates above 0. `IPMT` and `PPMT`, 12000 calls, 12 to 1200 periods (`periods-score.txt`):

| Growth to the period | Calls | Off by more than 1E-10 of the payment | 1E-6 | 1E-2 | The largest |
|---|---|---|---|---|---|
| below 1E4 | 8582 | 0 | 0 | 0 | 2.23E-12 |
| 1E4 to 1E8 | 1110 | 288 | 0 | 0 | 1.34E-8 |
| 1E8 to 1E12 | 608 | 496 | 226 | 0 | 1.85E-4 |
| 1E12 to 1E14 | 166 | 164 | 164 | 0 | 8.02E-3 |
| 1E14 and above | 1534 | 1534 | 1534 | 1498 | 5.04E+110 |

`FV` as what is owed on a loan paid to the cent, 6000 calls, loans of 60 to 480 periods (`balance-score.txt`):

| Growth | Calls | Off by more than 1E-10 of the payment | 1E-6 | 1E-2 | The largest | Off by more than 1E-2 of the value |
|---|---|---|---|---|---|---|
| below 1E4 | 4500 | 0 | 0 | 0 | 9.03E-11 | 0 |
| 1E4 to 1E8 | 578 | 293 | 0 | 0 | 9E-8 | 0 |
| 1E8 to 1E12 | 302 | 300 | 159 | 0 | 1.14E-3 | 0 |
| 1E12 to 1E14 | 117 | 117 | 117 | 20 | 0.104 | 0 |
| 1E14 and above | 503 | 503 | 503 | 502 | 3.38E+37 | 106 |

30 years at 2 percent a month is a growth of 1248. The third check has, for type 1 below 1E4, 2.5E-12 of the payment (its K3-1). `CUMPRINC` and `CUMIPMT` do not have the fault: it found none of 6000 calls off by more than 1.2E-16 of its value.

**The changelog and the documents do not name these faults yet, nor `RATE`'s** (rulings W 3, X 3 and Y 4). `docs/calculation.md` says of `PV`, `FV`, `NPV`, `NPER`, `IPMT` and `PPMT` only that they "differ from
Excel in the last digits in nine cases" that Excel was given. None of these calls was among them, so a reader is not told that a long term can be wrong by any amount; what Excel gives for them is not known.
Ruling Y 4 calls the sentence false: the fourth check disagrees (its K2-1), and so do I. Planning writes both after this record.

## Against LibreOffice

The pinned image, 25.2.3, in one container with no network (3050, 3052; `records/libreoffice-2026-09-15.md` has the image's hash and version). It is evidence about LibreOffice, not about Excel.

Read as written: 652 of 652, with both controls back at 6 from 999. **Agree 404, differ 209, refused 37; none of the 246 has no tag** (3881).
Of the agreeing 169 are the same double, 106 agree to 15 digits, one agrees by LibreOffice's two steps, 86 are errors, 31 texts and 11 logicals.

Of the 209, 34 have a cause in LibreOffice: another error than the page's or Excel's (`LO-error-kind`, 28), no error where the page has one (`LO-no-error`, 4), another type than the page's 4 for a logical (`LO-type`, 2: 1 for `TRUE` written, 8 for a cell of `FALSE`).
`scripts/page-sentences.txt` has the page's sentence or Excel's held answer for each function of each cause, and the driver finds each in its source.
The other 175, and the 37 refused, are a choice, a stated limit, one of the two faults, or digits. No answer of Excel is held for most of them: part 4 asks.

For xnpv-9 the page has two sentences that hold, `#NUM!` for a date before the first and `#VALUE!` for one that is no date. LibreOffice, which gives a number, departs from both; which comes first is a choice.

The 246 are those of `scripts/expected-differences.txt`, made from the probe, byte for byte (3831).

| Function | Cases | Agree | Differ | Refused |
|---|---|---|---|---|
| `AREAS` | 10 | 8 | 0 | 2 |
| `CUMIPMT` | 26 | 8 | 18 | 0 |
| `CUMPRINC` | 17 | 5 | 12 | 0 |
| `DB` | 34 | 15 | 19 | 0 |
| `DCOUNTA` | 7 | 6 | 1 | 0 |
| `DDB` | 24 | 10 | 14 | 0 |
| `DGET` | 8 | 6 | 2 | 0 |
| `DOLLAR` | 17 | 12 | 5 | 0 |
| `DPRODUCT` | 9 | 8 | 1 | 0 |
| `DSTDEV` | 8 | 3 | 5 | 0 |
| `DSTDEVP` | 6 | 4 | 2 | 0 |
| `DVAR` | 7 | 2 | 5 | 0 |
| `DVARP` | 5 | 3 | 2 | 0 |
| `EFFECT` | 17 | 6 | 11 | 0 |
| `ERROR.TYPE` | 12 | 12 | 0 | 0 |
| `EXP` | 13 | 13 | 0 | 0 |
| `FIXED` | 28 | 23 | 5 | 0 |
| `FV` | 12 | 7 | 5 | 0 |
| `HOUR` | 12 | 8 | 0 | 4 |
| `INDIRECT` | 45 | 34 | 7 | 4 |
| `IPMT` | 6 | 4 | 2 | 0 |
| `IRR` | 7 | 2 | 4 | 1 |
| `ISPMT` | 13 | 11 | 2 | 0 |
| `ISREF` | 14 | 11 | 2 | 1 |
| `LN` | 11 | 9 | 2 | 0 |
| `LOG` | 18 | 14 | 4 | 0 |
| `LOG10` | 10 | 8 | 2 | 0 |
| `MINUTE` | 8 | 5 | 0 | 3 |
| `MIRR` | 21 | 12 | 9 | 0 |
| `NOMINAL` | 15 | 4 | 11 | 0 |
| `NPER` | 9 | 7 | 2 | 0 |
| `NPV` | 10 | 9 | 1 | 0 |
| `PMT` | 7 | 7 | 0 | 0 |
| `POWER` | 27 | 22 | 5 | 0 |
| `PPMT` | 6 | 4 | 2 | 0 |
| `PRODUCT` | 3 | 3 | 0 | 0 |
| `PV` | 12 | 5 | 7 | 0 |
| `RATE` | 20 | 4 | 8 | 8 |
| `SECOND` | 8 | 5 | 0 | 3 |
| `SLN` | 12 | 10 | 2 | 0 |
| `STDEV` | 1 | 1 | 0 | 0 |
| `SYD` | 16 | 11 | 5 | 0 |
| `TIMEVALUE` | 23 | 15 | 0 | 8 |
| `TRIMMEAN` | 1 | 1 | 0 | 0 |
| `TYPE` | 14 | 9 | 5 | 0 |
| `VALUE` | 3 | 0 | 0 | 3 |
| `XNPV` | 21 | 4 | 17 | 0 |
| `^` | 17 | 14 | 3 | 0 |

`PRODUCT`, `STDEV`, `TRIMMEAN` and `VALUE` have fewer than five cases: each holds a ruling's case alone (ruling T 9).

## Against exact values

`scripts/exact.py` is a second reference, written apart from the crate: whole-number fractions or decimals of 700 digits, `FIXED`'s and `DOLLAR`'s texts from the decimal, times from their parts.
71 values are worked by hand from the case (`scripts/by-hand.txt`).

It reads each of the 407 values that is no error and not refused: 355 numbers, 39 texts, 13 logicals. **344 are the same and 63 miss** (3955, 3956).

Mended for this run (ruling V 6): it reads a block's cells, and an area with no number is not computed. **The control that the first run lacked** has a case with a block for each of the ten functions that take one: none is off by more than
16 last digits (3994), and with the last number of each block changed all ten are far off (3995).

**When the causes were written** (ruling U 1). `scripts/exact-causes.txt` was written after the probe had shown the misses, and before the runs; npv-10's and rate-19's, and npv-8's true one, after the first run's check. So it explains misses
already seen; it foretold none. The run shows only that no other miss came up, that each cause's words stand in the module, and that no value moved since.

- 41 are the last digits of formulas in plain doubles round P1's powers, each within 8 last digits.
- 4 are `LOG` with a base, a quotient of two logarithms (ruling A 3), and 3 a root of a number below 0, which keeps Excel's double (ruling A 4). `irr-7` is ruling D 2's 3.8277556198403516E-17 for 0 (ruling T 10).
- 12 are stated limits: the logarithm of a quotient near 1 (nper-8, nper-9), terms that cancel (ddb-5, xnpv-11), an amount lost (rate-15), a double root (rate-14), a discount below the normal doubles (npv-8, npv-10),
  a step below the doubles (effect-16, dstdev-8, dstdevp-6, stdev-1).
- **Two are faults of `RATE`, left for one piece of work (ruling W 2)**: rate-18, above -0.5 where an amount is lost, 0.1424384564714602 for 0.4925328527812386 (ruling S 2); and rate-19, 0.10419757964575388 for 0.102.

## The size

i686 musl, profile size, section bytes. The figures are of this run; where a phase gave others, both stand (ruling U 3).

| | Not linked | Linked |
|---|---|---|
| e7eda0b, this run | 385400 | 517608 |
| e7eda0b, `records/logs/m14p3-p1/run-5.log` | 385384 | 517608 |
| 502f680, this run | 410412 | 543056 |
| 502f680, the second trial | 410412 | 543056 |
| before the fix, 1d80e66, the first logged run | 410712 | 542860 |
| the same but for comments and tests, `records/logs/m14p3-p4/run.log` | 410712 | 542876 |
| **the part, this run** (4260) | 25012 | 25448 |
| e7eda0b, the first logged run | 385384 | 517592 |
| the part before the fix, the first logged run | 25328 | 25268 |

A directory's name alone can move a figure by up to 48 bytes (`specs/0073` ruling D 3); what differs by more is the fix.

## Controls

A planted wrong value is one difference more (3464). A case with its tag taken out is one untagged (3882).
A number with its last bit changed, a text, a logical and a time are each one miss more (3961 to 3964).
A line of the code changed is seen beside the fix (998). One changed line of the corpus's output, and one copy with a byte added, are seen (4322, 4326).

## Choices with no case (ruling T 7)

1. The newer errors (ruling N 6): `#GETTING_DATA` as 8, and the refusal of `#SPILL!`, `#CALC!` and their like. The case file reads the seven older errors alone. Part 4 asks this in a workbook of its own.
2. A reference written in a formula to a sheet that is not there (ruling N 3): refused. Excel may ask to repair such a workbook.
3. An own cell that is not known, and a caller that does not know its sheets: no workbook has that state.
4. `INDIRECT` to a sheet that is no worksheet: the tool writes one worksheet.
5. The whole range of exact powers and the 1078 reciprocals (ruling A 8): two cases stand for them.
6. The core's number format and its `powi` (ruling A 10): no formula reaches it alone.

The first five are held by tests of the crate; the sixth stays on part 4's list.

The first check found more that a sheet can hold and no case has: `ISREF` and `AREAS` of a defined name and of a table reference, `TYPE` of linked data, a database field that refers to an empty cell, and an array constant in `MIRR` and `ISREF`, which is refused.

The second check found two things more, for part 4's own cases (ruling X 5):

- No case holds the fault that ruling V fixed: none of the five has a small growth with a lone future or present value. The crate's test alone holds it.
- Four cases carry a tag that is not why LibreOffice differs: dcounta-7 (`N1-empty-text-or-error`), dproduct-8, dstdev-7 and dvar-7 (`C-area-error`). Their criteria have a blank line after another, and LibreOffice's values are those of the
  first line alone, the cause that `C-blank-line-after` names. emend-calc's values follow the rulings. Excel would be asked two things at once there.

## An area where one value is wanted (ruling T 11)

Excel may open such a formula under an `@`, and its answer is then of one cell. It touches type-12, `TYPE($1:$3)`; type-13, `TYPE(#1:1.3)`; and error-type-12, `ERROR.TYPE($1:$2)`.
The answers for type-12 and type-13 settle ruling N 5 only if the opener shows the formula without an `@`.

## For part 4

- Each `C-`, `D-` and `X-` tag is a choice for Excel to answer; `scripts/gen-cases.py` and the header of `0076.txt` say how the tags are named.
- The limits above. One piece of work (rulings W 2 and X 3): `RATE`'s three faults, s from s - 1, the lost amount (S 2) and the double root (T 3); and those of `FV`, `PV`, `PMT`, `IPMT` and `PPMT` at long terms (ruling Y 4). What ruling V mended in `PV`, `FV` and `PMT` is the small growth alone.
- Which of xnpv-9's two errors comes first.
- Two cases are not sent, `isref-13` and `areas-10`: a call with an argument too many.

## The independent checks

Each by a fresh session given the spec, the diff, a draft of this file, the logs, the pages and the source; the corpus closed to it. Verbatim:

- `independent-check-1.md`, of the first logged run: 3 of kind 1, 5 of kind 2, 7 of kind 3. It led to ruling V.
- `independent-check-2.md`, of the second: 1 of kind 1, 5 of kind 2, 6 of kind 3. It holds the fix: over 60000 calls of its own no value of the five functions is wrong where no terms cancel, but for what its K1-1 and K2-2 name and results below about 1E-290. It led to ruling X. Its K2-3, a range of
  lines cited here, is mended.
- `independent-check-3.md`, of the final draft at b1222a3: 1 of kind 1, 4 of kind 2, 7 of kind 3. It led to ruling Y. Its K1-1, K2-1 and K2-2 are limits now, and the draft is mended on K2-3, K2-4, K3-1, K3-2 and K3-4 to K3-7. Not mended:
  K3-3, a comment of the test of the small growth, "wrong from the ninth digit on or 0", which is not true of all ten calls: `FV(-0.1,200,0,-1000000)` was wrong from the seventh and `IPMT(-0.1,300,400,1000)` from the fourth. The two commits of comments after the run
  are of the module's text alone.
- `independent-check-4.md`, of this file alone (ruling Y 5): none of kind 1, 2 of kind 2, 8 of kind 3. Both of kind 2 are mended: the sentence on `docs/calculation.md`, and `balance-score.txt`, whose first lines were called the module's calls and were seven others in
  part, from a file the record did not have (`scripts/module-calls.txt` now). Of kind 3, K3-1 to K3-3, K3-5 and K3-7 are mended here. K3-4 (`PMT` too loses digits where its own two terms nearly cancel: the module's general sentence covers it), K3-6 (above) and K3-8 (the module gives `FV`'s low band
  alone; the table here has both) stand. No fresh session has read these mends (ruling Y 5).

## What differs from the papers here

- `design-note.md`'s figures are the probe's. Four cases had there a cause in LibreOffice, `LO-blank-condition`, and have a choice's tag now (ruling T 2), so 38 is 34. It compared 265 values and missed 61; the other 141 are read since, and one of them, stdev-1, misses.
- `stop-report.md` is of the dry run, before the fix. Its 344 and 62 have the first run's fault.
- `finding-growth.md` puts `RATE` off as not measured; `finding-rate.md` measures it, and names one of two roots.
- `finding-periods.md` asks of `PV`, `FV` and `PMT` alone for a growth below 2.2E-308; the second check had named `IPMT` and `PPMT` too. `finding-balance.md` had not run `PV(-0.5,1100,-500,1000)`; it is run since (`balance-score.txt`).

## Files

| File | What it is | sha256 |
|---|---|---|
| run-2.log | the second logged run, at e744c9d: the record's run | eaa714007a43a757ff1945f08b2d72a5c6ce86ccbef218c5b24ba15451db33a4 |
| run-2.sh | its driver | 7f1576c7e6da1bef2d3a43716c4717baab194b656e292c4e91096002208a0317 |
| run-1.log | the first logged run, at c7f0aab | f154b03af0bbba7f37c184315cda07191599729004c22a73d8ddcf2d3e49e2dc |
| run-1.sh | its driver | 8741184e551c21e5f045b86af03cb872b88a5517d3955540541ba29baeffdc70 |
| trial-2.log | the second trial, at e744c9d, with its driver in it | d54785af1753ebdfefc4213f9079059f68bf0d7eb4b5bc11fa9b757d44bec6fc |
| dry.log | the dry run, at a48244d | 556f071523d50165386ace4397cb17aca2c29661bcee8b18ac224cd86141cce6 |
| dry.sh | its driver, and the first trial's | bef9914c724731de347a8c5aa008fd3b4627090f13081d7a628c7ed029cfdcbf |
| compare.txt | each case of the second run: emend-calc's value and LibreOffice's | fcd8a86d706a2895db6553660da5202679ee18a14928c99f2d46bf15890b2ec7 |
| results.txt | emend-calc's values there, as part 4 will read them beside Excel's | b8948540544fe432bfdcb28598bdb46bfcfb8c26bff272435623fa910f23b72a |
| held-count.txt | Excel's held numbers before and after the fix | 09c48d6d8ab218ea8160a6621104bef512676d1d1b84a6ab048322fcd3d1bdf5 |
| rate-score.txt | `RATE` against exact roots, as it is and with the growth itself | f166286cb7b67982cab768db2a11439703b6f5da44449f21e7fa1607fd9fa2ca |
| design-note.md | the note ruling T accepts | a0aceeb13d91a9d99c3ec19ae4b7a24b09a2aea822fe2336be72537868148796 |
| stop-report.md | the report after the dry run | fb840fcca066bbf86470869cae90607beabc7874f8f8b7cf258864af26f436ef |
| finding-growth.md | the first check's three kind 1, for ruling V | 425079df00bbc19417fab24448ef01a53ef3f3b97c63ea3f77df06efe3d05733 |
| finding-rate.md | the measurement of `RATE`, for ruling W | c16d1e723476b64940169c7677c66420c4f4f867c1454a901f628c8fd5f6656b |
| finding-periods.md | the second check's findings on `PMT`, `IPMT` and `PPMT`, for ruling X | bdb2f834a0db69847ae442a858c1fd24b83528bacbc1059fda6dce2ef07e42e1 |
| rate-roots.txt | the same calls of long terms against every root | ff12afe56ad534ff0f9cc38d41c79bd9d6a7cdf872005a26aa91586dc1cae69b |
| periods-score.txt | `IPMT` and `PPMT` against exact values, by the growth | 83da63daee9289b634b86bfc32da3fb0278fdbaa7a76f241ec53e8093dd04428 |
| finding-balance.md | the third check's findings on `FV` and `PV`, for ruling Y | 7082bde18eed2b66e77370a4672f24e0f6f48af79a9eae03e5428d94035cf23b |
| balance-score.txt | `FV` against exact values, by the growth, and seven calls at long terms | 56dafa39d1e1c04836f71f482def9a7cfa4468172265e2829ac4c9aa1dcb8248 |
| after-1.log | the check of b1222a3 (ruling X 6) | 5364beacea47a28220a6be451c1f9370cbb3911a28cefe59fca75b302a314deb |
| after-1.sh | its script | 8fdc639ff8ae89720407fe2bd2c3d29e6aa5110d8e16aed7d853f252e538b33d |
| after-2.log | the check of 455cb46 (ruling Y 3) | 6f0d717e4f88691d6f08b04dd6ba66df6dc3a52aec85a76908df880fe8400874 |
| after-2.sh | its script | ca5dc0154e0133ee81f1e252eff01a41de39aaee0fefc6eefc2ae4110c23d25e |
| independent-check-1.md | the check of the first logged run | aaee56c23ff5bbe450ed8bef3a138792c22fad19b2e841bd0a3b6d6f9fadb1a5 |
| independent-check-2.md | the check of the second | 2412f72b49f6b747d687af75530b5aafb77698a30f45416872eca06ed89bf31d |
| independent-check-3.md | the check of the draft at b1222a3 | f17db785f128a66c13cef5b289510ef9220f1d4420705ec67ba130399113de02 |
| independent-check-4.md | the narrow check of this file (ruling Y 5) | 27a3fea17afa9578ddd355b4f7fe94da73edf80684e8d5321b1f35132e716a74 |

Under `scripts`, what the second run's driver read by sha256, `rows.txt` being `rows.tsv` there, a name `.gitignore` leaves out; and what made rate-score.txt, rate-roots.txt, periods-score.txt and balance-score.txt: `held.rs` is the test, put at the end of the crate's `financial/tests.rs` in a copy, that gave emend-calc's values, of 0.4.0 too; `periods-calls.py` and `balance-calls.py` stand as `gen.py` beside their scorers; `module-calls.txt` was made with the exact values of `balance-calls.py`. Under `scripts-1`, those that the dry run and the first logged run read and that changed since:

| File | sha256 |
|---|---|
| scripts/balance-calls.py | 7aa8dd61b1f1cc4d84c77a486828ea6776621760387835f23d71076876369906 |
| scripts/balance-score.py | 2b67eac7069c1a546b923e788d9fb806a5f3024ce98e7aa8c51cf1d95076d060 |
| scripts/blocks-changed.txt | b91aaeec0d9abc6c25051c20eb82fd875e95962f104f341a2c90927ecd61cecf |
| scripts/blocks.txt | bd46224de3ceef7861093571622caefeb396d2927a963dd1f7b5afa2db2a4086 |
| scripts/by-hand.txt | a6928a928067250c7c3015ee17854435238b1b07fa6bf00d7b146d234a9f45fe |
| scripts/exact-causes.txt | ba44d32ca46eeb0540372b5e6093f463172f0e2c7371c6d312e96dc57647d6ec |
| scripts/exact.py | e18ad54de6b808f859f9d18a0f1abb77e5cf5a09dc53c60f3383e76b78ac6d72 |
| scripts/expected-differences.txt | baf3f554c65364dce4a06e338f6eac38189f9715910087bce0b55ec1bb2dc3ba |
| scripts/gen-cases.py | e267ffb2877172c4a8dc6a284595910fd69fcc17048258e0ceec4984da98c180 |
| scripts/held.rs | e40dc89708d11220ea8513eb8528f6110e71a02060335abb67baaa758730cc38 |
| scripts/module-calls.txt | a1a94c2294286121d96c5b8c0cccb2633c419161605efd8dce2681cdd2d12cf1 |
| scripts/moves.py | 16847d3b8f100784322e138e5dff6f73de7eae782df5326d0858208c5eef2877 |
| scripts/page-sentences.txt | 45fad5263d9b0696b8be85cf9e75bc11b7d2e0217d0435d8250a4144588bab4e |
| scripts/periods-calls.py | 8f7a3598ff4a284d9a67cbea32f9518a27d707749cf223eaa1bba5f763ed7199 |
| scripts/periods-score.py | 737c8f2d32dac13681e7ead11e35366319dad81bccfbb25a502e3b0310c19ed1 |
| scripts/rate-long.py | 6f2766ff8ff0c7663c7f219c37e6b3fcf7150e8abf4e67385cbc7492517f3799 |
| scripts/rate-roots.py | 0207240f7fa0c9ce91d0da232a9406d8c1447c5a4a9f75b7775bb324f89df0d5 |
| scripts/rate-score.py | 9ef7eb82b7cfa631d031a4208287e0b84222c0b1d910fab9ad52a15fa281a9e0 |
| scripts/retag2.txt | 08bc4ec5145d90ddee3e7b5ad688c5ef4ced4bc80f9f74ccdca524baa21176b2 |
| scripts/rows.txt | 7b0c24cbcf5667dad3134c3e1d14416ba201d2a48cdcacb040e489b7ff0a5d7f |
| scripts-1/exact-causes.txt | 847ce98194836ce77e51826faf413b118dd2d0b4ac8f93e6c668fbcfcfc09b05 |
| scripts-1/exact.py | b2dc561d44ca7a9cc0c46a81fb51eae5ddcf70fc9a91320943b82045bb301311 |
| scripts-1/expected-differences.txt | 77161821904b62193f1879b4949fae60f636e6e621fd89334ab0c56e03abc595 |
| scripts-1/gen-cases.py | c0facb487bbbf4332566b976921d27163817a1e1aaa78c6116099061513ebdde |
| scripts-1/page-sentences.txt | 9412b0b71fa3c15c9fb3d28f36451d8a73d9c0e7c0ae72cb03352578ae473759 |
| scripts-1/rows.txt | 25befd347346fb7b96deb66c3682e3f1d15e1c432f99e32582a7c02db22fc529 |
