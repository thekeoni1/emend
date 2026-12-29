# Independent check of M14 part 3 P1 (specs/0076), code at 0cff57b

Summary. One wrong result in the code: 2^-1075 gives 4.94E-324 and not 0, on both targets; the committed test's own table
says 0 there, but no case reaches it. One wrong sentence in the draft report: the claim of the nearest double is made for all of `^`
and `POWER`, and the branch for `(-8)^(1/3)` does not meet it. I found no other wrong result in some 4 million of my own inputs;
the logs are complete, and the gaps of question 4 are harmless.

"src" is check/src/crates/emend-calc/src. My programs are in check/scratch. They copy precise.rs and the functions of
financial.rs, built for the host and for i686 musl. Exact values come from Python's decimal module at 130 digits, or from fractions.

## 1. Does the diff do what P1 and rulings A to D say, and nothing else? NO, for one value; otherwise yes.

Error E1. `power(2,-1075)`, `power(0.5,1075)`, `power(32,-215)`, `power(4,-537.5)` give 5e-324; `power(-2,-1075)` gives -5e-324.
- The exact value is the middle between 0 and the least double, so the even one is 0. The host's C library gives 0 (read through Python's `**`).
- The way: past a whole power of 34 the logarithm is used (src/eval/precise.rs 439 on), its pair lies a hair high, and `rounded` goes up.
- src/eval/precise/tests.rs 792 expects 0 for every k from -1075 down. The loop at 788 stops at n = 1074, and the bases 4, 8,
  1024 and 0.25 have no n with k = -1075. So the test states the rule and does not test it.
- Ruling A 8 asks the powers of 2 "over the whole range of the doubles"; the design note, section 5, states as a rule of 0.4.0 that a
  result below the least double is 0. The value falls inside the claim's exception (a middle), so the claim itself is not broken.
- It is the only power of 2 that is such a middle. It is a value that moves and is in no list.

Ruling A, by item:
- 1, 3, 4: done. src/eval.rs 1724 to 1734, src/eval/math.rs `log`.
- 2: the formulas of `PV`, `FV`, `PMT`, `NPER`, `IPMT`, `PPMT`, `NPV` are the old ones on the new routines.
- 5: irr-5 moves as accepted (run.log 3124).
- 6: one logarithm and one exponential; 0 of 440000 moved on each target (3222, 3240); bounds in bounds.txt.
- 7: subnormal results kept. 8: done but for E1; held.txt has 75 lines.
- 9: eight lines are taken out of the tests, all allowed: `NPV(1E308,...)`, `LOG`'s lines, the three expected values, two comments.
Ruling B 3: guard and test in 8af3f80. Ruling C 1, C 5: done. C 2 as replaced by D 2: financial.rs, end of `settle`. C 3: stated as a limit in the
module's document, not fixed, as ruled. D 3: `discounted` and `equation` are out of their closures, the lines the same.
Nothing beyond the rulings was found in the three commits.

My own inputs, three runs of 1.24 million and two smaller, the same bits on both targets:
- `exp`, `ln`, `log10`, `log2`, `power`, `Growth` (`at`, `logarithm`), `Discounts` and the six hyperbolic routines: every result the nearest double.
- `Growth::less_one` misses about 100 of 40000 a run, my inputs being weighted to the ends. About half lie on a middle to 2^-36, as the stop report says.
- `settle` with IRR and RATE: -1 is refused from -1 + 2^-53. `IRR` of -1E308, 1E308 is 3.83E-17, `IRR` of -9E307, 9.9E307 is 0.1, and
  `RATE(1,0,-1E308,1.1E308)` is 0.1. I ran the 2304 and the 6600 calls of `RATE` again: 14 rates, 14 no root; 415 rates, 134 no root,
  as logged. Each that is no root has pmt = -fv and type 0, so the stated limit covers all of them.

Remarks:
- R1. The other half of `less_one`'s misses are results below about 3.2E-307: up to 1.4 last bits off, not near a middle. The low part of `product` falls
  below the doubles there (precise.rs 485, 519). The document of `product` (96) says "exact" and names an upper limit alone. No claim is
  made for this routine, and no money amount I tried shows it.
- R2. Two comments name "ruling C 2" for the capped form, which is ruling D 2: financial.rs 522, financial/tests.rs 312.

## 2. Do the logs contain every line required, and do run.sh and the printed script agree? YES

- run.sh and run.log 5 to 459 are the same text but for `<drive>`; the sha256 at line 3 is run.sh's.
- 298 lines "as-expected", 0 "no", 0 FINDING, counted by me; exit 0 (3442).
- Gate 638 to 645, privacy 657. Both targets 531, 151, 31 (1214 to 2195), the 15 new tests by name on each.
- Search for platform routines 2217, with its controls 2235 and 2236. Budget 2303. Size 3178, 3181.
- Rows: 56, in 58 runs (I counted 58 control lines), each failing the test named.
- Corpus against its manifest before and after, output equal to the base (3056).
- Five older case files, each moved value with both values (3100 to 3150).
- One version alone: 3359 to 3374 (16) and 3378 to 3380 (3), each with both results.
- Excel: count of doubles, 15 digits and the largest difference by function before and after, moved, lost and gained (3397 to 3428).

Remark R3. Ruling C 2 asks for the calls before and after the line in `settle`. The run compares e7eda0b with 0cff57b alone; that the line changes no call
stands only in finding-size.md.

## 3. Does every number and quoted string appear in a primary? NO, three do not hold as written

I read every cited line of run.log: each holds what is said of it. Every sha256 in the two tables is right. README.md:

- Error E2, lines 29 and 30. "Each result of ... `POWER` and `^` is the nearest double, unless ..." is false for a base below 0 to 1/3, 1/5 and so on:
  `(-8)^(1/3)` is -1.9999999999999998, the nearest is -2. Of 7996 such powers I tried (bases -2 to -2000; 1/3, 1/5, 1/7, 1/9), 3043 are not the
  nearest, by up to 2.8 last bits. The formula is accepted (ruling A 4); the sentence must leave it out. The 432000 inputs hold none of these.
- Line 72. "-1 in 38 calls still" is given as finding-rate.md's count. That paper has 33 of 2304 and no count of -1 for the 6600. The 38 is 33 + 5, from
  finding-size.md and run.log 3358 and 3377.
- Line 74. "516 and 527" as the dry run's counts of the two trees is in no paper of record/. dry-1.log has 527 for the code commit and 516 only in a
  comment of the script. The figures are right: they stand in <phase>/dry1/values/held-before.out and held-after.out, outside the record.

Loosely worded, not wrong:
- Line 24: 2330 is the first result line; the lanes begin at 2306.
- Line 39: the older case files begin at 3100, not 3101.
- Line 52: that d6db3fe gave -1 for `IRR` is in finding-rate.md and not in the lines cited.
- Line 42: run.log does not name irr-5 as the case lost to 15 digits. It follows from 3408 (8, then 7) and the two values printed at 3417.

callers.md:
- "`exponential`: below 1000 in size ... the cut at 1000" is not exact: 1000 itself passes the cut (gap G1).
- The rows of `logarithm` leave out `ln`, `log2` and `log10`, its direct callers. The infinite case is told in the row of `ln`.
- Its title limits it to the routines P1 added, so G2 to G6 are not in it.

## 4. Does any routine of precise.rs get a number outside what it states? YES, six gaps, none with a wrong result

| | Routine and what it states | Who goes outside | Result |
|---|---|---|---|
| G1 | `exponential`, "x below 1000 in size" (299) | `EXP(1000)`, `EXP(-1000)`; a power or growth whose exponent is 1000 exactly. The cuts are `> 1000` (372, `power`, `exponent`) | inf, so #NUM!, and 0: right |
| G2 | `product`, so `Pair::mul`, "each below 2^996.9" (96) | whole.rs 149: `COMBIN` and `PERMUT` of n from about 2^997, k 2 or more | no number, then #NUM! at the next step: right; tested, `COMBIN(1E300,2)`; whole.rs states it |
| G3 | the same, through `line_at` | `FORECAST` with x some 2^950 widths away | no number, #NUM!; its document says so |
| G4 | `logarithm`, `ln`: a finite number | `NPER`'s infinite quotient | no number, #NUM!; stated and tested |
| G5 | `List`, "up to 2^23 numbers" (243) | nothing limits the count: `VAR` of nine full columns has 9.4 million; so for `STDEV`, `SKEW`, `SLOPE` and their like | harmless: by its own reasoning the constant holds past 2^50 numbers. Not run |
| G6 | `Discounts`, the loss stated "over 2^20" (524) | `NPV` or `IRR` over more than one full column | the bound grows with the count; no wrong result expected. Not run |

By a rounding alone: `less_one` ("at most half of ln 2") gets up to 1E-16 more from `logarithm` and `exponential`; `small_angle` ("t from -1 to 1") can get a
quotient a hair above 1 where the two first doubles are equal. Both harmless.

What keeps the others:
- Every number read is finite: `Value::number` (value.rs 182), the text reader (value.rs 289), the cell reader (recalc/book.rs 433).
- `exp`: any finite number. In `(-8)^(1/3)` 1/r is an odd whole number, so r is at most 1 in size.
- `ln`, `log10`, `log2`: n <= 0, base <= 0 and base 1 leave before (math.rs). In `NPER` a quotient at or below 0, or no number, leaves before.
- `power`: takes any two finite numbers; callers `^`, `POWER`, and `PV`, `FV`, `NPV` at a rate of -1 or below.
- `Growth`, `Discounts`: `rate > -1` in `growth_less_one` and `npv`; `rate <= -1` leaves `nper` and `payment`; `discounted` and `equation` give no numbers at -1 or below.
  `settle` hands on finite rates alone (`step`), and -1 only by the half-way step.
- `sin`, `cos`, `tan`: from 2^27 #NUM! before. `asin`, `acos`: above 1 in size #NUM!. `atan2`: (0, 0) is #DIV/0!. `acosh`: below 1 #NUM!. `atanh`, also as `FISHER`:
  from 1 in size #NUM!. `atan`, `sinh`, `cosh`, `tanh`, `asinh`: any number (angles.rs).
- `List`: a list of one or more everywhere. `SKEW` 3, `KURT` 4, `STEYX` 3 or more; `VAR`, `STDEV` 2; the divisor of a covariance above 0. Equal `x`, and equal `y` for
  `CORREL`, `PEARSON` and `RSQ`, are #DIV/0! before. Two lists have one length, from `pairs`.
- `Product::take`: n <= 0 is not given. `Product::mean`: a count of 0 is #NUM! before. `plain_mean`: `TRIMMEAN` keeps one number or more.
- `Pair` in whole.rs (`new`, `sum`, `mul`, `div`, `double`): finite whole numbers, the divisor from 1; G2 is the exception.

Not checked: Excel's own answers, the private corpus, and the driver, which I did not run.
