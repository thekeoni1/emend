# Fourth independent check of M14 part 2 P2, at adc11cf

## Kind 1: values wrong outside every limit the modules state

Each was given by the evaluator, the same on the host and on i686 musl.

### 1. `FORECAST` gives `#NUM!` for a finite value when x is far from the FIRST x of the list

| Call | adc11cf | True |
|---|---|---|
| `FORECAST(1E308, ys, xs)`, ys 1, 2 over xs -1E308, 0 | `#NUM!` | 3 |
| the same two pairs, the other one first (ys 2, 1 over xs 0, -1E308) | 3 | 3 |
| `FORECAST(8E307, ...)` over the first pairs | `#NUM!` | 2.8 |
| `FORECAST(9E307, ys, xs)`, ys 1, 2, 3 over xs -9E307, -8E307, -7E307 | `#NUM!` | 19 |

- Cause: `line_at` takes `at` less the first x. Past the largest double that is no number. The mean is not the matter.
- No stated limit covers it. `line_at` excepts an `at` "more than about 2^950 times the widest distance of `x` away"; here it is 2 times. `numeric.rs`
  excepts "a number further from the first of its list than the largest double"; x is not of the list, and every x of the list is near enough.
  `numeric.rs` also says that very large numbers "pass the doubles only where the result does". Here the result does not.
- 7bacec2 does the same. 0.4.0 has no `FORECAST`. No earlier check met it. In my sweeps 67 results over some 160000 pairs of lists near the top and over
  every power of 2 were lost this way. It needs x and the first x of opposite signs and about 1E308 in size. No ordinary sheet has this.
- By ruling R 7 a value outside the stated limits stops the phase. Whether this one does is for planning. One sentence would make it a stated limit.

### 2. `INTERCEPT` at the ends of the doubles, against the sentence on "very large and very small numbers"

| Call | adc11cf | True |
|---|---|---|
| `INTERCEPT`, ys 1E-150, 2E-150 over xs 1E200, 2E200 | 1.5E-150 | 0 |
| `INTERCEPT`, ys 1.5E308, 1.7E308 over xs 9, 10 | `#NUM!` | -2.999999999999993E+307 |

- `FORECAST` at 0 gives both right.
- `numeric.rs` says of the functions of pairs that such numbers "pass the doubles only where the result does". For `INTERCEPT` that is false: its slope falls
  below the doubles in the first, and slope times mean x passes them in the second.
- The next sentence says that the slope and the means are rounded and the last step is in plain doubles (ruling L 2). Read widely, that covers both. I put
  them here because the words excepted are "rounded once" and not the range. 39461a2 gives the same two results, so nothing moved.

I found no other. Every other miss below is under a limit the modules state.

## Kind 2: values under a stated limit, and words that are false or say too much

### 3. A true 0 of `FORECAST` that is given as 1

- Over xs -1, 0, 1 and ys -2^-110, 3, 2^-110, `FORECAST(-2^110, ys, xs)` is 1. The true value is exactly 0, and 7bacec2 gave 0. At -2^112 it is 1; the true value is -3.
- Cause: the slope, 2^-110, is below its bound and is given as 0, so the value is the mean of the ys.
- The value is under a limit: 10^-30 of "their widest distance carried as far as the line is" is about 4000 here. `line_at` says "the value then the mean wherever `at` is" (ruling Q 2).
- But `List` says, with no condition, that "a line's value are 0 wherever the numbers' own value is 0". That sentence is false. So is the aim that every true 0 of the
  functions under the rule is 0. The README's "each of 28606 true zeros is 0" is true of its sets.
- It needs ys more than about 10^30 apart and an x about 10^30 widths away.

### 4. The README's "three kinds of value move from 0.4.0's" is false

- There is a fourth, and it is the most common: last digits of ordinary numbers, with neither fault and nothing that cancels.
- `VAR(3.96,5.15,6.32)` goes from 1.3924333333333343 to 1.3924333333333336. `STDEVP` of the same goes from 0.9634774978632814 to 0.9634774978632813.
- `INTERCEPT` is in no kind but the fault of equal xs. Over ys 41.2, 4.5, 97.7 and xs 74.4, -49.6, 92.5 it goes from 27.303261169344122 to 27.30326116934413.
- 4999 pairs of ordinary lists of 3 to 12 numbers near 0:

  | Function | Moved | Moved past 1E-14 |
  |---|---|---|
  | `VAR` | 2111 | 0 |
  | `VARP` | 2210 | 0 |
  | `STDEV` | 1358 | 0 |
  | `STDEVP` | 1345 | 0 |
  | `INTERCEPT` | 2084 | 9 |
  | `SLOPE` | 3073 | 18 |
  | `CORREL` | 3192 | 18 |
  | `COVARIANCE.P` | 2754 | 18 |

- All but `INTERCEPT` are the nearest double now, each time. 364 of `INTERCEPT`'s are further from the true value than before (ruling L 2).
- Ruling R 5 has the same three kinds, so the changelog's sentence would be false too.

### 5. The limit's sizes are too small for `SKEW` and `KURT`

"Some 10^-30 of what the widest distances alone would give". The largest value I saw lost, over lists of 2 to 12 numbers:

| Function | Share lost | Measured against |
|---|---|---|
| covariances | 1.9E-31 | the two widest distances' product |
| `CORREL` | 9.9E-31 | 1 |
| `SLOPE` | 1.4E-30 | widest y over widest x |
| `FORECAST` | 1.5E-30 | as the module words it |
| `STEYX` | 2.8E-30 of the squares | the widest y, squared |
| `SKEW` | 8.9E-30 | 1 |
| `KURT` | 1.7E-29 | 1 |

- `KURT` of six 2 and two 6, one of the 6 moved in its last digits, is given as 0 where it is 1.66E-29.
- `SKEW` grows with the count: 1.3E-28 lost at up to 900 numbers, and some 10^-26 at 100000. The module says that the bound grows.
- `RSQ` loses values below about 10^-60, not 10^-30, since the rule is on the covariance. The module's words do not say so. They err to the safe side.

### 6. "Below about 10^-14 of the same" is a little short

- `SKEW(100.21,100.17,100.25)` is 5.329070518200865E-13. The nearest double is 5.329070518200864E-13. The true value is 4E-26 of itself from the middle of the two.
- One `CORREL` of 12 numbers, at 4.6E-13, is a unit off too, some 2E-4 of a unit from the middle.
- In 27.8 million results 7 were off in the last digit above 10^-14, and none above 10^-12. "About" can carry it.

### 7. A limit that stands only in a comment of `precise.rs`

- `AVEDEV(-1.7E308,0,1.7E308)`, `SKEW` of the same and `KURT(-1.7E308,0,0,1.7E308)` are `#NUM!`. With a 0 first they are 1.1333333333333334E+308, 0 and 1.5.
- `List::new` says it. The docs of `statistics.rs` do not; `numeric.rs` says it for the pairs.

### 8. Small ones

- "More than about 2^950": over 1048576 numbers `FORECAST` stops being a number at 2^946 times the widest distance, over 100000 between 2^952 and 2^960, over short lists between 2^992 and 2^1000. True but for the longest lists.
- The README says that over three xs of 0.1 "0.4.0 gives `SLOPE` 0". That is so for ys 1, 2, 3, which it does not name. For ys 100000000.1, 100000000.2, 100000000.4 it gives 1073741824.
- The README's list of "the limits the module states" leaves out `FORECAST` far away, numbers further apart than the largest double, and ruling L 6.
- The third check's remark on the comment of 2^-900, that it leaves out `FORECAST`'s far x, still holds. The code is right.

## What I tried

References: whole-number arithmetic in Python with my own rounding, and MPFR at 400 bits for `GEOMEAN`. I used none of the phase's makers or lists.
Programs: `<phase>/check4/work`. `ref.py`, `gen.py` and `sweep.py` are the main ones.

### a. The three earlier checks' inputs

Through the evaluator at adc11cf, at 7bacec2 and at 39461a2, on both targets.

- Right now: `TRIMMEAN` near the top, near the bottom and of 1E308, -1E308 with 1E-10 and 1E-16; every call of 1, 3, 4 with 2, 6, 1; `KURT(2,2,2,2,2,2,6,6)`; `FORECAST` at 0 and at 0.6; both
  `STEYX` lines and `STEYX(...)=0`; every call of 0.8, 0, 0.4, 0.1; `SLOPE` over 75, 38, 1; `CORREL` of 46000 to 46005.
- Both `KURT` values of the third check are 7bacec2's again: -2.299278453365713E-17 and -3.154042683594195E-17.
- Under a stated limit: the three functions over 1E-40 and over 1E-31 give 0, and over 1E-30 the right value; `STDEVP(0.6,0.3,0.5,0.7,0.3)`; the `GEOMEAN` below 2^-1021;
  `INTERCEPT` -0.25 (the mean); `TRIMMEAN` -5.077057400082998E-308; `STEYX` over 1000.1 and 1000000.1.
- `STANDARDIZE(1.7E308,-1.7E308,1E308)` is `#NUM!`, in plain doubles as stated.

### b. The limits, from both sides

| Limit | As written |
|---|---|
| `List`: values below the bound, by the widest distances | true for the pairs; findings 3 and 5 |
| `List`: the example 5E-41, and "the bound grows as the count" | true |
| `List`: 10^-14 of the same | true with "about" (finding 6) |
| `List`: `STEYX` by the squares, before the root | true: largest share lost 2.8E-30, wrong digits up to 2.4E-15 |
| `List`: `FORECAST` by the ys and their distance carried | true: 1.5E-30, and wrong digits up to 6.2E-14 once, else 2.7E-15 |
| The mean and `plain_mean`: 10^-14 and 10^-30 | true: no miss from 10^-14 up in 120000 lists; an error of 4 percent near 10^-30, and no right digit below 10^-32 |
| Halfway, and below 2^-1021 | true |
| `Product` | true: 386400 lists, 47 misses, each one unit and below 2^-1021 |
| `line_at`: 2^950 | findings 1 and 8 |
| `STEYX` over decimals: 2 x 10^-16 of the largest y and of the slope times the largest x | true: 1296000 lines of one to three decimals, xs from 0.1 to 10^10, largest 1.56E-16. By working, three pairs cannot pass 1.93E-16, and more pairs less |
| `STEYX` 0 where the doubles lie on the line | true, to 1048576 numbers |
| `STDEV` and `STDEVP` at the two ends (L 6) | true |
| `HARMEAN`, `PERCENTRANK` and `TRIMMEAN`, their limits | true by calls |
| `numeric.rs`: pass the doubles only where the result does | false (findings 1 and 2) |

### c. `KURT`

1200000 pairs of lists of 4 to 14 numbers against 7bacec2: one and two decimals, whole numbers, sizes far apart. No `KURT` differs but to 0. Of some 600000 held against the exact value every true 0
is 0. The misses are where the value is below about 10^-13, two of them a little above. In every function of `List`, here and in d, no result above the bound differs from 7bacec2's, but `FORECAST` with its slope given as 0.

### d. The sweep

1638000 pairs of lists of 2 to 900 numbers over twenty kinds, 27846000 results of the 17 functions, every power of 2 and both ends among them. Then lists of 5000, 100000 and 1048576.

- The bits are equal on the two targets.
- Every true 0 of the covariances, `CORREL`, `SLOPE`, `RSQ`, `SKEW`, `KURT`, `STEYX` and `FORECAST` is 0. Finding 3 I built by hand.
- No result was wrong but by a stated limit and finding 1.

### e. The rules of the 23

79 calls through the evaluator, edges and errors included, on both targets, and nine more at the ends on the host. No finding.

## The three questions

### 1. Do the diffs do what the spec and its rulings say, and nothing else? YES

- The 15 diffs and since-a9cde2c.diff equal git's. adc11cf changes one order of products, words, and tests; 54cd615 changes the spec alone.
- R 1: the words as proposed, and the test by name. R 2: the sentence, and the driver's lines. R 3: the trial, a test of both values, row 46. R 4: the words for the mean are back.
  R 5: the README has the three kinds, as ruled (but see finding 4). R 6: the rows at 02:29:26Z, then one run, with no dry run between.
- The words that R 1 leaves in place are false in one sentence (finding 3).

### 2. Do the logs hold every line the spec asks for? YES

- run-4.log: 843 as expected, 0 not, 0 FINDING, exit 0. The others: 681, 749, 828; dry runs 664, 745, 820; rows 475, 488, 526, 574, 591; each with 0 and 0.
- It holds the gate's nine PASS, 515, 150 and 31 tests on each target, the budget 420120, the corpus and its manifest, the older cases, the 44 answers, the sizes, the 128-bit search,
  the drive's space, the tables made again, the fresh lists, the lines with xs near 1000 and 10000, and the bound with its control.
- What its lanes did not see: finding 1. No list has an x across 0 from the first x near the top.

### 3. Does every number and quoted string of the draft report stand in a primary? PARTLY

By program: the 46 sha256 of the README are right; the 151 rows of `held.md` match the log on both targets; the 44 rows of `excel-44.md` match Excel's recorded lines, 41 equal. By eye: the line numbers I looked up (about 35) hold
what the README says; `sizes.md`, `moved.md`, the decimals' counts, 524695, 28606, 0.063, 894, 713320, 4661, 87 of 50462 and 7.24E-17 are in the log or are sums of its lines. The values of `part-4-cases.md`
are what my own build gives, but for those I did not call: 9 of the 12 rows over decimals. Those stand in `part-4-values.log`. The three checks' answers are verbatim.

Not as it stands:

- README, "three kinds of value move" (finding 4). `decimals-3.log` and `check-3-values.log` do not show it to be all.
- README, "0.4.0 gives `SLOPE` 0", without its ys (finding 8). The design note has them.

## Read, and not done

- In full: the brief, the word, since-a9cde2c.diff, rulings I to R and "Statistics (P2)", the three earlier answers, the README, `held.md`, `moved.md`, `excel-44.md`, `sizes.md`, `part-4-cases.md`,
  stop reports 6 and 7, the decimals, vary-4 and check-3 logs, `precise.rs`, `numeric.rs`, `statistics.rs`, `aggregate.rs`.
- In part: run-4.log (its heads, the cited lines, 7223 to the end; the rows by a program), the difference of the last two drivers with long lines cut, the other logs' last lines, the design note by search, the tests by search.
- Not read: rulings A to H, stop reports 1 to 5, the older diffs but by comparing them with git's.
- Not done: the driver, the gate and the crate's own tests were not run; no sizes measured; `TANH`, `ATANH`, `FISHER` and `FISHERINV` only by a few calls; no trial through `recalculate`; no Excel or LibreOffice;
  Microsoft's pages not read; no list longer than 1048576.
- One slip of mine: to compare the diffs I wrote two files to the system's temporary directory and removed them at once. Some long outputs of my commands were kept by the tool outside the phase directory. I did not open them.
- The corpus and the cargo registry were not opened or listed, the network was not used, nothing in the repository changed.
