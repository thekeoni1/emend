# M14 part 2 P3: the design note (specs/0075, ruling T 5)

Written at d56053e. No code, no corpus run. P3 is the reference run over the 47
and the functions the fix touches, and the size.

In short: one new case file, `tools/calc-survey/cases/0075.txt`, of about 680
lines; the case tool reads it as it is; no code of a crate changes unless a
difference shows a fault. A probe of 651 forms shows none. LibreOffice cannot
judge a last digit, so I propose a second reference for those: exact values
made outside the tree. Seven ASKs are at the end.

"LO" is the pinned LibreOffice image, 25.2.3. What it gives is evidence about
LibreOffice, not about Excel.

## 1. The probe

Outside the tree, under `<phase>/probe/`, by `calc-survey` built from d56053e
(its evaluator is dcd7f33's). The drive had 45692 MiB free before it
(`drive.txt`). The file `p.txt` holds each form P1's and P2's notes probed, and
251 new ones: the fixed functions, the choices since, and the two records' lists
for part 4. One run of the image took under two minutes.

| | Forms |
|---|---|
| written and read back, both controls right, none stale | 651 |
| agree | 423 |
| of these the same double; an error; 15 digits; 15 digits by LO's two steps | 195; 96; 130; 2 |
| differ | 226 |
| refused, both as `array_argument` | 2 |

Each of the 228 is under one tag in `groups.tsv` (`group.py` refuses an id left
out or named twice):

- 70 depart from a rule Microsoft's page states (section 3).
- 157 are choices, or values a page gives by a formula and no rule (section 4).
- 1 is no case of the 47: `MROUND(TRUE,2)`, which Excel has answered.

I read none of them as a fault. The numbers that differ I also worked out by
exact fractions (`exact.py`, `exact.txt`), 15 of them:

- Eleven are the nearest double, among them all of `CORREL`, `SLOPE`, `RSQ` and
  the covariances of 75, 38, 1 with 1010.1, 52504.13, 1008.2, where LO loses
  digits from the 12th or 13th on.
- Four are not, each a rest of rounding under a limit the modules state. Three
  are off in the last digits: `SKEW` of 100.21, 100.17, 100.25, `SKEW` of the
  three near 1E150, and `CORREL` of 0.1, 0.9, 0.5 with 0.1, 0.1, 0.3.
- The fourth needs a word. `STEYX` over xs 1000.1, 1000.2, 1000.4 and ys 0.1,
  0.2, 0.4 is 3.0384081011611833E-14, and the true value of those doubles
  3.0384085438580784E-14: wrong from the seventh digit. The module says that
  points very near a line can have few right digits. P2's `part-4-cases.md`
  calls it "the doubles' own rest", and the README "the doubles' own" value,
  which is true of its size and not of its digits.

## 2. The case file

`0074.txt`'s form: ASCII, five fields, the two controls first, every value
fictional, `# tags:` and `# not-sent:` lines. The function field is the name in
the formula, `_xlfn.` before the two covariances alone.

It takes the probe's forms, less two (`MROUND` and `AVERAGE`), and adds what the probe lacks:

- Fourteen names have fewer than five forms there: `ASIN`, `ASINH`, `ATAN`,
  `COS`, `COSH`, `DEGREES`, `SINH`, `STDEVA`, `STDEVPA`, `SUMX2PY2`, `TAN`,
  `TANH`, `VARP`, `VARPA`. Each is brought to five or more.
- covariance-p-9 and covariance-s-6 of `0074.txt`, whose last digit the fix
  moves (ruling L 4), under new ids.
- Two errors in the two orders for each function of two arguments or more that
  has no such form yet.
- A blank cell, a boolean cell and a text cell for each of the functions read
  as `SUM`, and for each of the eight of pairs.

About 680 lines. The commit's own count is the one that stands. I would not cut
it: `0068.txt` has 432 for 45 functions, and this file has 57.

The functions the fix touches, by ruling T 5: `VAR`, `VARP`, `STDEV`, `STDEVP`,
`SUBTOTAL` 7, 8, 10, 11 (and 107, 108, 110, 111), `CORREL`, `SLOPE`,
`INTERCEPT`, `COVARIANCE.P`, `COVARIANCE.S`. Each takes:

- the fixed cases: 100000000.1 and its like for the spreads; 1E150 and 1E-81
  for `CORREL`; three xs of 0.1 for `SLOPE` and `INTERCEPT`;
- ordinary numbers: 3.96, 5.15, 6.32; and 74.4, -49.6, 92.5 with 41.2, 4.5, 97.7;
- the ends: `STDEV` and `STDEVP` past the doubles and below them (L 6), and
  `INTERCEPT`'s last step (S 2).

A fifth test of the cases module reads the file: the 47 and the 10 others by
name and no more, at least five cases each of the 47, every listed tag used, no
marker inside a text, the causes `LO-` being the list of section 3.

### Numbers of more than 15 digits stand in cells

As I know Excel, it keeps 15 digits of a number typed in a formula, and all of
a cell's value; and it has no number below 2.2E-308 but 0. I have no page saved
that says so. The file therefore writes such a number as an input and not in
the formula: 9007199254740993, 1.5707963267948966, 1.7976931348623157E308, 1 less
1E-15, and the numbers of the rests. The four forms below 2.2E-308 stay
in LO's run; ASK 5.

Not plantable in a generated sheet, so held by their unit tests: a hidden or
filtered row under `SUBTOTAL`, a formula edited in each argument, a list of
1048576 numbers.

## 3. LO causes, each with the sentence it departs from (`specs/0074` ruling Q 3)

| Tag | LO gives | The page states | Forms |
|---|---|---|---|
| `LO-error-kind` | another error, mostly `#VALUE!` | the error, by name, for that case: `COMBIN`, `PERMUT`, `GCD`, `LCM`, `SQRTPI`, `GEOMEAN`, `HARMEAN`, `TRIMMEAN`, `COVAR`, `CORREL`, `PEARSON`, `RSQ`, `STEYX`, `FORECAST`, `SKEW`, `PERCENTRANK`, `STANDARDIZE`, `FISHER`, `SUMX2MY2`; for `FACT(-1)` by its example | 42 |
| `LO-no-error` | a number | `ATAN2(0,0)` is `#DIV/0!`; `GCD` and `LCM` from 2^53 `#NUM!`; `GEOMEAN` with a 0 `#NUM!` | 5 |
| `LO-direct-argument` | `#VALUE!`, or a text counted as 0 | logical values and texts of numbers typed as arguments are counted; a text that is no number causes an error (`AVEDEV`, `GEOMEAN`, `VARA`) | 4 |
| `LO-boolean-cell` | the boolean counted | logical values in a reference are ignored (`AVEDEV`, `DEVSQ`, `GEOMEAN`) | 3 |
| `LO-equal-numbers` | a number for three 0.1 | `#DIV/0!` where the deviation or the variance is zero (`CORREL`, `SKEW`, `FORECAST`), and for the like in `SLOPE` and `INTERCEPT` | 10 |
| `LO-percentrank-round` | 0.556, 0.667 | its examples give 0.555 and 0.666 | 6 |

Two of these need care:

- The pages of `SLOPE` and `INTERCEPT` state `#DIV/0!` by an example, ys all 0
  over xs all 1, and not as a rule. I take equal xs to be that case.
- `PERMUT(0,0)` departs from its page too, but ruling A 3 has it as a question
  for Excel, so it keeps a choice's tag.

A cause is tagged in the first commit, each with its probe line, as
`specs/0074` ruling P 1 had it. `ACOSH(0.5)`, `ATANH(1)`, `FACT(171)` and
`QUOTIENT(5,0)` take a choice's tag: their pages give the domain or nothing, and
not the error.

## 4. A tag for each choice

The letter is the ruling that accepted it; `S-` is the spec's own rule where the
page is silent; `C-` is a choice of the two notes that no ruling numbers. "Forms"
are those of the probe that differ from LO; a choice LO shares is tagged too.

| Tag | Choice | Forms |
|---|---|---|
| `S-domain` | `#NUM!` or `#DIV/0!` outside the domain | 9 |
| `A3-permut-0` | `PERMUT(0,0)` `#NUM!` | 1 |
| `A4-boolean` | `#VALUE!` in `QUOTIENT`, `GCD`, `LCM`, `SQRTPI` | 6 |
| `A5-area-passed-over` | a text or a boolean in an area of `GCD`, `LCM` | 2 |
| `A6-whole-part-first` | `FACT(-0.5)` 1 | 7 |
| `A7-angle-limit` | from 2^27 `#NUM!` | 7 |
| `A8-15-digits` | `EVEN`, `ODD`, `QUOTIENT`, whole parts | 0 |
| `C-lcm-none`, `C-lcm-0` | 0 for no number; a 0 beside a number from 2^53 | 2 |
| `C-factor` | `DEGREES`, `RADIANS` by one factor | 0 |
| `C-even-0`, `C-any-size` | `EVEN(0)` 0, `ODD(0)` 1, `ODD` from 2^53; `COMBIN`, `PERMUT` of any number | 0 |
| `C-range` | `#NUM!` where a step passes the doubles: `SQRTPI(6E307)`, `HARMEAN(1E-309)` | 7 |
| `C-error-order` | the order of two errors | 4 |
| `C-empty-argument` | written empty it is 0 | 5 |
| `C-near-0` | `EVEN(0.1+0.2-0.3)` 2: the difference is 5.6E-17 here, and 0 to LO | 1 |
| `K5-no-number` | `#NUM!` | 2 |
| `K6-trimmean-1` | a percent of 1 `#NUM!`, against the page | 3 |
| `K7-sums-no-pair` | 0 | 0 |
| `K8-digits` | the 15-digit decimal in `TRIMMEAN`'s count, `PERCENTRANK`'s cut | 2 |
| `K9-between`, `K9-outside` | from the rank of each neighbour; `#N/A` outside | 7 |
| `K4-slope-no-pair` | `#DIV/0!`, against the page | 2 |
| `C-averagea-text` | a text in a reference is 0, one of the page's two sentences | 2 |
| `C-trimmean-array`, `C-fisher-true` | the array read as `PERCENTILE`'s; `TRUE` is 1 | 3 |
| `C-pair-left-out`, `C-pair-one-value`, `C-pair-empty`, `C-pair-shape` | a pair with no number left out whole, also of two written values; `#VALUE!`; by place | 18 |
| `C-no-variance` | `PEARSON`, `RSQ`, `STEYX` with equal numbers | 8 |
| `K3-near-line` | `STEYX` near a line, and 0 on it | in the rests |
| `L3-forecast-0` | beside `INTERCEPT` over the same pairs | 0 |
| `L6-ends` | `STDEV`, `STDEVP`: `#NUM!` and 0 | 0 |
| `K1-range` | the value where LO's product passes the doubles or falls below them | 21 |
| `K2-last-digit` | the nearest double, where LO differs within 15 digits | 10 |
| `O2-decimals` | the twelve true zeros of decimals | in the rests |
| `P1-rest` | what rounding leaves, given or 0 | 17 |
| `P1-below-bound`, `Q2-slope-0` | a value below its bound is 0; `FORECAST` is then the mean | in the rests |
| `R1-far-apart` | 0 for numbers more than about 10^30 apart | 7 |
| `S2-intercept-ends` | the cost of the plain last step | 2 |
| `S5-ends` | the largest double first in a list, `#NUM!` | 0 |
| `I-array-place` | arithmetic over an area in an array place, refused as `array_argument` (`specs/0063` ruling I) | 2 |

`SUMXMY2("3",5)` and `SUMXMY2(TRUE,5)` are 0 here and 4 and 16 to LO: a text or a
boolean written as an argument is an array of one, whose pair is left out. The
pages speak of arrays and references and not of written values.

## 5. How a last digit is compared

LO writes 15 digits, and its plain sums lose digits before that. So:

1. The comparison with LO stays as it is: the same double, or the same 15
   digits, one step or two. A case that agrees so says nothing of digits 16 and
   17. The driver prints how many agree by each way.
2. A second reference, for the cases whose value is a number and no whole
   number: the double nearest the exact value of the inputs' doubles, made by a
   script outside the tree on whole-number fractions, and at 90 digits for the
   functions that need a series. The driver holds `emend-calc`'s 17 digits
   (`--cases-results`) against it. Each miss is listed with its cause: a stated
   limit, or plain doubles by design (`HARMEAN`, `STANDARDIZE`, `PERCENTRANK`,
   the three sums, `DEGREES`, `RADIANS`, `SQRTPI`, `INTERCEPT`'s last step). One
   with no cause is a FINDING. A control: one last bit changed is counted.
3. A miss of LO's in the last of 15 digits takes the tag `K2-last-digit`, or
   `P1-rest` where the value is a rest, and never an `LO-` cause.
4. Neither reference says what Excel gives. Its file holds 17 digits and settles
   it (ruling L 1). Its comparison calls 15 equal digits an agreement, so part 4
   must also count the same doubles, as P2's lane did for the 44 answers. The
   record says so in its table.

## 6. The run

The driver is `specs/0074` P4's, with P2's checks of the drive and `<drive>` for
its mount point (ruling T 3). Its lanes:

- the gate, the privacy scan, the tests on both targets, the budget (420120);
- the reference run: one write, one image run with no network, one comparison;
  both controls back at 6; one planted value counted; one table of the 57
  functions; every difference and refusal printed. A difference or a refusal with
  no tag is a FINDING, and so is a case with an `LO-` cause that agrees;
- section 5's second reference;
- the four older case files at 39461a2 and at the code commit, the moves being
  P2's two, and Excel's 44 answers, 41 equal at both;
- the size, below.

No rule is changed in a copy, since no rule is new; P2's rows stand at dcd7f33.
The driver checks that `crates/` is dcd7f33's.

The commits: the case file and its test in one; then ONE dry run, the stop
report with each difference, its tag and its probe line; planning's word; ONE
logged run; the independent check; the record.

## 7. The size

As P1 and P2: the four consumers of `records/logs/m13p2-p2/consumers.sh`, i686
musl, profile `size`, in one run at one path, at 39461a2, bf26eef (P1), ec8b926
(the fix) and the code commit. `crates/` being dcd7f33's, the figures must be
those of P2's fifth run within 48 bytes, or the run stops:

| Code | Not linked | Linked |
|---|---|---|
| 39461a2 | 353152 | 488352 |
| dcd7f33 | 385384 | 517608 |

## 8. For part 4

The case file whole. Beside it, no case of the file:

- the two sentences of the modules the fifth check found (`KURT`'s sizes,
  `INTERCEPT`'s third cost), and "the doubles' own rest" of section 1;
- the memory of a list, 24 bytes a number and 64 a pair; the limit of ruling S
  5; a target without SSE2;
- a count of the same doubles against Excel (section 5).

## 9. ASKs

1. The second reference of section 5, by exact values, held by the driver and
   not in the case file. Accepted?
2. `LO-` causes in the first commit, each with its page's sentence and its probe
   line, as section 3. Accepted, with `SLOPE`'s and `INTERCEPT`'s by their
   pages' example?
3. The 21 forms of `K1-range`. The pages state a formula, and LO misses its value
   because a product leaves the doubles. I read a formula as no rule on that, so
   they are a choice's tag and go to Excel. Accepted?
4. About 680 cases. Accepted, or a limit?
5. The four forms of numbers below 2.2E-308 (`HARMEAN(1E-309)` and of two
   1E-320, `STANDARDIZE(1,0,1E-320)`, `GEOMEAN(5E-324)`). I propose to list them
   under `# not-sent:`, since I expect Excel to read them as 0. Or are they sent,
   to learn that?
6. No corpus run in P3, as long as `crates/` stays dcd7f33's: P2's fifth run has
   the counts of that code. A fix brings it back (`specs/0074` ruling P 2).
   Accepted?
7. The word on `STEYX`'s seventh digit (section 1). P2's record is committed; I
   propose a line in P3's README and in part 4's list, and no change of the
   record. Accepted?
