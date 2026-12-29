# Independent check of M14 part 2 P2, at 45ee742

## Wrong values first

All were given by the evaluator of 45ee742, the same on the host and on i686 musl.

1. `TRIMMEAN` gives `#NUM!` for a finite mean of 2^997 (about 1.34E300) or more in size.
   - `TRIMMEAN` of 1E301, 2E301, 3E301 at 0 is `#NUM!`. The value is 2E301, and `AVERAGE` gives it.
     Three times 1.4E300 fails too; three times 1.3E300 is right.
   - 6000 of 6000 lists of three numbers from 10^300.2 to 10^307 fail.
   - Cause, by reading: `plain_mean` divides unscaled pairs, and `halves` passes the doubles from
     about 2^997. The comment of `product` states that range. Nothing states it for `plain_mean`
     or `TRIMMEAN`, and the draft report does not name it. No test takes `TRIMMEAN` there.
   - At the other end, 178 of 3000 lists of three numbers from 1E-308 to 1E-307 are one unit off:
     6.87983E-308, 3.60126E-308, 4.38828E-308 give 4.956456666666667E-308, and the nearest is
     4.956456666666666E-308. The limits of `List` are not stated for this routine.

2. `CORREL`, `SLOPE` and the two covariances now give a tiny number where the true value is 0 and
   the code of 39461a2 gave 0. This is a move past the last two digits, over small whole numbers,
   and it is neither of the two faults.

   | Over 1, 3, 4 and 2, 6, 1 | 39461a2 | 45ee742 | True |
   |---|---|---|---|
   | `CORREL` | 0 | -3.049882071311538E-33 | 0 |
   | `SLOPE`, the first as ys | 0 | -1.7608502348683298E-33 | 0 |
   | `COVARIANCE.P` | 0 | -8.217301096052206E-33 | 0 |
   | `CORREL(...)=0` | TRUE | FALSE | TRUE |

   - Pairs of lists of whole numbers whose covariance is exactly 0:

     | Numbers a list | Pairs of lists | 0 before, not 0 now | not 0 before, 0 now |
     |---|---|---|---|
     | 3, from 1 to 6 (all of them) | 2304 | 72 | 0 |
     | 5, from 1 to 5 | 11923 | 2749 | 3 |
     | 6, from 1 to 5 | 12018 | 3901 | 231 |
     | 7, from 1 to 5 | 6830 | 2261 | 35 |

   - The limit stated in `List` (products that cancel to less than 10^-30 have no right digit)
     covers it. The report does not say that a published 0 becomes a number that shows in a cell.
     Its third limit says only that "the last digits can be wrong".

3. `KURT` gives a number where the true value is 0, under no limit the module states.
   `KURT(2,2,2,2,2,2,6,6)` is 6.010368801683899E-32. In 49983 small lists the true value was 0 nine
   times, and all nine failed. The last step takes one term from another; the limit names only
   products and cubes that cancel.

4. `FORECAST` loses digits where the mean of the ys and the slope's part cancel, under no limit the
   module states.
   - `FORECAST(0, ys, xs)` over xs 1, 2, 4 and ys 5, 10, 20 is 1.4791141972893971E-31; it is 0.
     `INTERCEPT` over xs 1, 2, 4 and ys 2, 4, 8 gives 0, where `FORECAST` at 0 gives
     2.465190328815662E-32.
   - Of 24153 small cases at an x of 0 whose true value is 0, 7105 gave another number.
   - In the sweep of a, 4720 of 352464 results were one unit or more off this way, beside 3305
     that should be 0. The fresh lists of the run take x as 0.75 times one of the xs alone.

## The three questions

### 1. Do the diffs do what the spec and its rulings say, and nothing else? PARTLY

- The seven commits touch only what they name. The three diffs of code and the one of tests equal
  `git show`. 45ee742 is tests alone, and 24f7331 comments alone.
- Held, by reading and by trying: both faults are mended; `INTERCEPT` as ruling L 2; the ends of
  `STDEV` as L 6; `PEARSON` apart from `CORREL`; the array places; 219 names; no 128-bit number.
- Not met: finding 1 is a wrong value of a new function. Findings 3 and 4 miss the nearest double,
  the aim of ruling K 2, with no limit stated. Finding 2 is within a stated limit, but it is a move
  the rulings do not name.
- The note, section 3, says a result below 2^-1022 is "held by the bits it has". The checksums
  put 0 in its place. Five rows of `lists.txt` (mean, two covariances, distance, slope) hold such
  results; no row does for a variance, a deviation, `STEYX` or `DEVSQ`.

### 2. Do the logs hold every line the spec asks for? PARTLY

- Counted from the logs: the logged run 681 as expected, 0 not, 0 FINDING, exit 0; the dry run
  664; the rows 475 and 488. The driver printed in run.log is the recorded one.
- They hold the gate's nine PASS, both targets' tests, the budget 420120, the corpus on copies with
  its manifest before and after, the older cases, the 44 answers, the sizes, the 128-bit search, and
  117 rows, each on both targets with the test `held.md` names.
- Missing: the accepted note, section 3, says the driver puts the standard library's `exp` in
  `GEOMEAN` and shows the test fail on both targets. No row or log line does it, and neither the
  stop report nor `held.md` says it was left out.

### 3. Does every number and quoted string of the draft report stand in a primary? PARTLY

- All 16 sha256 of the README's table are right. The line numbers I looked up (20) are right. The
  117 rows of `held.md` match the log. The 44 rows of `excel-44.md` match Excel's recorded lines, 41
  equal. `moved.md` and `sizes.md` match the log.
- The values of the two faults, `HARMEAN(4,7,2)` and the `STEYX` case of `part-4-cases.md` I
  recalculated: right.
- In no recorded primary, and the report says so itself: 7.1E-15 over 2604 lines (README), and 17500
  lists, 43 and 33 (`held.md`). `stop-report-2.md` repeats the first; I did not make them again.
- `held.md` says `trial-vary.log` is of d85c312 and of 495 tests. That log names neither.
- "0 wrong" of the 629400 results is true of the run's inputs. It does not show the functions free
  of findings 3 and 4. `STEYX` is not among the fifteen functions, and the README does not say so.
- The README's account of what changed is not complete: see finding 2, and b below.

## What I tried

My references are whole-number arithmetic in Python (a nearest double by integer division or
integer root) and MPFR at 400 bits for `GEOMEAN`, `ATANH` and `TANH`. I used none of the phase's makers.

### a. The routines, in every power of 2

- 616812 pairs of lists of 1 to 40 numbers, 10485804 results of the 17 functions. In every power from
  2^-1074 to 2^1023: random, close together, one outlier, whole numbers, mixed sizes, two values
  alone, near symmetric. Then 190 pairs of 300 to 30000 numbers. Every bit equal on both targets.
- Variance, deviation, mean, squares, distance, covariance, correlation, slope, determination,
  skewness: each miss is under a stated limit. They are halfway cases, results below 2^-1021 (a mean
  below 2^-968), and products or cubes that cancel. Where the products cancel wholly and the
  powers of 2 are very large, `SLOPE` or a covariance can be `#NUM!` for a true 0.
- `STEYX`: misses only near a line, halfway, or below 2^-1021. One miss had 3.5E-15 of the squares
  left, a little above the limit's "about 10^-15".
- `KURT` and `FORECAST`: findings 3 and 4. The plain mean under `TRIMMEAN`: finding 1.
- `GEOMEAN`: 151176 lists, up to 20000 numbers. 169 misses are halfway and 34 below 2^-1021, none
  other. The module states both for `List`; for a halfway case its head speaks for all routines. For
  `GEOMEAN` below 2^-1021 it states nothing.
- `TANH` and `ATANH`: 77436 and 40572 results, no miss.

### b. The functions of the fix against 39461a2

100116 pairs of lists of 2 to 3000 numbers in six runs over nine kinds: whole numbers, cents,
measurements, shares, date serials. 13 calls each.

- `VAR`, `VARP`, `STDEV`, `STDEVP` and the `SUBTOTAL` forms: every move past 1E-14 of the value is over
  numbers far from 0 beside their spread (the mean more than 10 times the deviation), so the first
  fault. The new value is the nearest double each time.
- `CORREL` 43, `SLOPE` 42, the covariances 41 each: moves past 1E-14, the largest about 1E-12, where
  the products cancel to below a tenth. They are neither fault as the report words them, so a
  finding by ruling M 6. The new value is the nearest double each time. `SLOPE` over xs 75, 38, 1 and
  ys 1010.1, 52504.13, 1008.2 goes from 0.025675675675650166 to 0.02567567567567537.
- `INTERCEPT` 481 moves past 1E-14; the new value is as near or nearer in 431, the old in 50. The error
  stays within 4E-16 of the mean of the ys or the slope's part. That is ruling L 2's plain last step.
- The changelog's sentence should cover these moves and finding 2.

### c. The rules of the 23

- 130 calls with my own expected values: each function, its limits, its errors, their order, empty
  arguments, array places. One differed, `SUMXMY2` over two shapes; my expected value was wrong and
  the evaluator right.
- 60000 generated `PERCENTRANK` and `TRIMMEAN` calls against fractions: no difference.
- `STANDARDIZE(1.7E308,-1.7E308,1E308)` is `#NUM!`, the true quotient 3.4. The report says this
  function is in plain doubles.

## Read, and not done

- In full: the brief, the word, rulings J to M and the parts of the spec before P1's rulings, the
  note, the README, `held.md`, `moved.md`, `excel-44.md`, `sizes.md`, `part-4-cases.md`, both stop
  reports, `precise.rs`, `numeric.rs`, `statistics.rs`, `angles.rs`, five of the seven diffs, and the
  code of ec8b926 and d85c312.
- In part: `aggregate.rs` (its diffs), the new tests (most), the logs (heads, summaries, the lanes for
  the corpus, older cases, size and reference; the rows by a program), the driver (its difference
  from the dry run's).
- Not done: rulings A to I were not read; no run of the driver, the gate or the crate's own tests; no
  sizes measured; no LibreOffice or Excel; no trial through `recalculate`; Microsoft's pages not read,
  so a rule marked as documented is checked against the note alone.
- The corpus directory was not opened. Nothing in the repository was changed.
