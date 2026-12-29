# Third independent check of M14 part 2 P2, at 2bdd189 (the code of a9cde2c)

## Findings first

Every value here is the same on the host and on i686 musl.

### 1. A value lost outside the limit as the module words it

- `COVARIANCE.P` of 1, -1, 1E-40, -1E-40 with 0, 0, 1, -1 gives 0. The true value is 5E-41.
  `CORREL` and `SLOPE` of the same give 0; the true value of each is 1E-40.
- 39461a2 and 7bacec2 give all three right.
- The products of the distances are 0, 0, 1E-40 and 1E-40. Nothing cancels. The value is half of one
  term, not "below some 10^-30 of the terms it is the sum of", which is what `List` states.
- Cause: a distance's bound is absolute, some u^2 of the widest distance. Where the other list has a distance of 0
  beside the wide numbers, only the small terms are left, and they lie below that bound.
- It needs numbers of one list more than about 10^30 apart: with 1E-30 the value is right, with 1E-31 it is 0. No
  ordinary list has this. The error's bound itself holds; the sentence on the limit is false.

### 2. The sentence on `STEYX` over decimals is false, for ordinary numbers

- `numeric.rs`, as a9cde2c rewrote it: "numbers with decimals give 0 or less than 10^-15 of the ys".
  `part-4-cases.md` says the same: "a rounding rest below 10^-15 of the largest y".
- ys 0.1, 0.2, 0.4 over xs 1000.1, 1000.2, 1000.4 (y = x - 1000) give 3.0384081011611833E-14, which is 7.6E-14 of
  the largest y. Over xs 1000000.1, 1000000.2, 1000000.4 it is 3.11133034834083E-11, 7.8E-11 of it.
- 20000 lines of one decimal for each range of xs, slopes 1 to 9:

  | xs | Rests over 10^-15 of the largest y | Largest |
  |---|---|---|
  | 0 to 99.9 | 0 | 1.5E-16 |
  | 1000 to 1009.9 | 19299 | 4.5E-14 |
  | 10000 to 10009.9 | 19834 | 4.8E-13 |

- The values are the doubles' own rest (the xs round too, times the slope), so no value is wrong. The statement is.
- The driver's line lane cannot see it: its xs are 1 to 80, and 0.01 to 8 over decimals. The README names
  that range beside its counts. Neither earlier check found this.

### 3. `KURT` moved from 7bacec2 above the bound, and away from the true value

| Formula | 7bacec2 | 2bdd189 | Nearest double |
|---|---|---|---|
| `KURT(1,0,0.3,0.5,0.6,1,0.5,0.5)` | -2.299278453365713E-17 | -2.2992784533657202E-17 | -2.299278453365709E-17 |
| `KURT(0.3,0.1,0.7,0.6,0.5,0.3,0.4,0.5,0,0.5,0.5)` | -3.154042683594195E-17 | -3.154042683594193E-17 | -3.154042683594194E-17 |

- Ruling P 1 asks for "no result above the bound changed from 7bacec2", and ruling Q 2 excepts `FORECAST` alone.
- Cause: the squares were multiplied by n - 1 and then by 3. They are now multiplied by 3 (n - 1) at once. With the old
  order put back in a copy, both values are 7bacec2's again.
- Both lie where terms cancel to about 10^-17, so the stated limit on last digits covers them. No user would
  see it. No report names it, and the bound lane of run-3 did not meet one. I met 2 in 1368000 pairs of lists.

### 4. The limits of `List` no longer cover its mean

- `List::mean` is not under the rule, and it can have no right digit where numbers cancel wholly and lie more than
  about 10^30 apart. a9cde2c took out the words "and to less than 10^-30 all of them", and says "the last digits".
- `INTERCEPT` of ys 1E40, 1, -1E40, -1 over xs 1, 1, -1, -1 gives -0.25; it is 0. 39461a2 gives -0.25 too.
  `plain_mean` still states its own limit.

### 5. The README's figure of 1E-12 is too small

- It says `CORREL`, `SLOPE` and the covariances "move by up to about 1E-12 of the value where products cancel", and that
  over decimals a 0 can become a small number or the other way. A small number can also become another small number.
- `CORREL` of 46000 to 46005 with 0, 0.7, 0.9, 0.2, 0.6, 0.2 goes from 3.388776457598829E-17 to
  1.694388228799414E-17, a move of half. The largest I met was 1.4 times. The new value is the nearest double each time.
- Rulings N 3 and O 2 do not name this third kind. The changelog's sentence should.

I found no other value that is wrong outside a stated limit.

## What I tried

References: whole-number arithmetic in Python, rounded by integer division or integer root, and MPFR at 400 bits for
`GEOMEAN`. I used none of the phase's makers or lists. My programs are under `<phase>/check3/work`.

### a. The earlier checks' inputs, through the evaluator

All are right now.

- First check: `TRIMMEAN` of 1E301, 2E301, 3E301 is 2E301; of three 1.4E300 and three 1.3E300 it gives them back; the list
  near 1E-308 gives 4.956456666666666E-308. `CORREL`, both `SLOPE`s, both covariances, `COVAR`, `PEARSON` and `RSQ` of 1, 3, 4 and
  2, 6, 1 are 0, and `CORREL(...)=0` is TRUE. `KURT(2,2,2,2,2,2,6,6)` is 0. `FORECAST` at 0 is 0 for both sets.
  `SLOPE` over 75, 38, 1 is 0.02567567567567537.
- Second check: both `STEYX` lines are 0, and `STEYX(...)=0` is TRUE. `CORREL`, `COVARIANCE.P`, `SLOPE` and `RSQ` of 0.8, 0, 0.4, 0.1 with
  0.2, 0.2, 0.8, 0.4 are 0. `FORECAST` at 0.6 is 0. `TRIMMEAN` of 1E308, -1E308 with 1E-10 is 3.3333333333333335E-11, and with
  1E-16 it is 3.3333333333333335E-17.
- Unchanged, under stated limits: `STDEVP(0.6,0.3,0.5,0.7,0.3)` is 0.15999999999999998, and the `GEOMEAN` below 2^-1021 is one
  unit off. `STANDARDIZE(1.7E308,-1.7E308,1E308)` is still `#NUM!`.

### b. The bound, worked by reading

u is 2^-53. Each constant covers its operation.

| Part | The error I work out | The code | Covers |
|---|---|---|---|
| A sum of pairs | 3 u^2 (size a + size b); both renormalisations are exact, also where the first doubles cancel | 4 | yes, u^3 and the bound's own rounding too |
| A product | 1 left out, 1 + 1 + 2 + 3 rounded: 8 u^2 | 9 | yes |
| A distance n d - sum | 8 u^2 n d, then 3 u^2 (n d + sum) | 13 (size + sum) + 4 sum | yes |
| A list's sum | 3 u^2 a step, no step above all the sizes | 4 n times the sizes | yes |
| The sum's error in `with` | what is left is one product of the two sums' errors a term, n in all | 3 n times the largest of each | yes |
| `SKEW`, `KURT`, `FORECAST` | the sum's error in full in each distance or sum | the same | yes |
| Parts below the doubles | see below | 2^-900 | yes |

- 2^-900: the comment says it is more than the operations can lose. `FORECAST` multiplies by a distance of up to about
  2^950, so for that product the comment's argument does not hold alone. The bound still holds, since
  `with` always carries at least some u^4, far more. The comment is incomplete, not the code.
- For 2^20 numbers the bound grows as the count, some 10^-25 of the terms, and no step breaks.
- By trial against exact fractions: 237728 pairs of lists of 2 to 600 numbers, six bounded quantities each, and six pairs of
  773811 or 773812 numbers. The largest error was 0.067 of its bound. The README's 0.063 is of its own sets.
- I could not build an input whose error passes the bound.

### c. The bound from both sides

- From below: 1368000 pairs of lists of 2 to 12 numbers over nineteen kinds, 22696177 results of the 17 functions; then 36480 pairs of up to 40000
  numbers (620337 results). Every true 0 of the covariances, `CORREL` (`PEARSON`), `SLOPE`, `RSQ`, `SKEW`, `KURT`, `STEYX`, `FORECAST`, the variances,
  deviations and `AVEDEV` is 0. There were 1632821 and 47068 true zeros, the two means among them.
- The two means miss a true 0 only where sizes lie far apart (finding 4, and the stated limit of `plain_mean`).
- From above, over ordinary numbers of up to 6 digits, 720000 pairs of lists with 0 to 3 decimals:

  | Function | Largest value lost |
  |---|---|
  | `STEYX` | 2.8E-16 of the largest y |
  | a covariance | about 1E-33 of the largest x times the largest y |
  | `CORREL` | 3.1E-32 |
  | `SLOPE` | about 1E-32 of the largest y over the spread of the xs |
  | `SKEW` | 6.1E-32 |
  | `KURT`, `FORECAST` | none met |

- Over whole numbers of up to 6 digits none was lost. All 359733 true zeros were 0.
- No user would meet a loss that matters. Each is a rounding rest of decimals, and 0 is the value as written.
- Results moved from 7bacec2: to 0; `FORECAST` with its slope given as 0; and finding 3. No other.

### d. `TRIMMEAN`'s scale

- 900000 lists over fifteen kinds, and four lists of 10^6 or 2^20 numbers. No miss at the step at 2^900 or at 2^-900, near the largest
  double, over whole numbers or decimals, or over ordinary numbers that cancel.
- Misses are below 2^-1021, or where the numbers cancel to less than 2^-121 of their size. Both are stated. Some of the second kind were
  right at 7bacec2: for example -1.000481291464882E-268, its opposite and -1.5231172200248992E-307 give -5.077057400082998E-308,
  and the nearest is -5.077057400082997E-308.

### e. The other functions

- Whole numbers, decimals, every power of 2 and both ends: in the sweep of c each other miss is halfway between two doubles, below
  2^-1021, or where terms cancel to less than about 10^-14.
- `GEOMEAN`: 225000 lists, 6 misses, each one unit and below 2^-1021.
- Every bit is equal on the two targets.
- The limits, as written:

  | Limit | True as written |
  |---|---|
  | `List`: a value below its bound is 0, "some 10^-30 of the terms it is the sum of" | no (finding 1) |
  | `List`: the bound grows as the count | yes |
  | `List`: terms that cancel to less than about 10^-14 | yes, but not enough for the mean (finding 4) |
  | Halfway, and below 2^-1021, for `List` and `GEOMEAN` | yes |
  | `FORECAST` from about 2^950 times the widest distance | yes |
  | `plain_mean`, all of its limits | yes |
  | `numeric.rs`: points on a line give 0 where the doubles lie on it | yes |
  | `numeric.rs`: decimals give less than 10^-15 of the ys | no (finding 2) |

### f. The functions of the fix against 39461a2

- 48000 pairs of lists of 2 to 200 ordinary numbers, 13 calls each. No number became an error or the other way.
- `VAR`, `VARP`, `STDEV`, `STDEVP` and the `SUBTOTAL` forms: every move past 1E-14 is the first fault, and the new value the nearest double.
- `CORREL`, `SLOPE`, the covariances: every such move is the second fault or where products cancel, some much larger than
  ruling N 3's 1E-12 (finding 5).
- `INTERCEPT`: 2962 moves past 1E-14, 2568 as near or nearer and 394 further. Its error stays within 3.5E-16 of its larger part (ruling L 2).

### g. The rules of the 23

94 calls through the evaluator, edges and errors included, on both targets, the examples of the functions' pages as I know them among them.
Two of my expected values were wrong (`COVAR` and `FORECAST` over one pair of lists), and the evaluator right. No finding.

## The three questions

### 1. Do the diffs do what the spec and its rulings say, and nothing else? PARTLY

- The 13 diffs and since-7bacec2.diff equal git's. a9cde2c changes `precise.rs`, one sentence of `numeric.rs`, tests and `zeros.txt`;
  3ef5a38 and 2bdd189 change the spec alone.
- Met: the bound is worked, not fitted, and serves every function ruling P 1 names; the three values have tests by name; `TRIMMEAN`'s
  scale is the trial's; `GEOMEAN`'s limit is stated.
- Not met: "no result above the bound changed from 7bacec2" (finding 3); the limit as it is stated (finding 1); and the sentence on points
  of a line, which ruling P 4 has corrected, is still false for decimals (finding 2).

### 2. Do the logs hold every line the spec asks for? YES

- run-3.log: 828 as expected, 0 not, 0 FINDING, exit 0. The other last lines read 681, 749, 664, 745, 820, 475, 488, 526 and 574, each with 0 and 0.
- It holds the gate's nine PASS, 513, 150 and 31 tests on each target, the budget 420120, the corpus and its manifest, the older cases, the 44 answers,
  the sizes, the 128-bit search, the free space of ruling Q 5, the reference tables, the fresh lists, the lines, and the bound with its control.
- For each of the 150 rows of `held.md` the log has a line for both targets with that name and that test.
- The driver differs from the dry run's only in the commit of ruling Q and the reading of the drive.
- What the lanes did not see: findings 1, 2 and 3.

### 3. Does every number and quoted string of the draft report stand in a primary? PARTLY

By program: the 37 sha256 are right; the 150 rows match; the 44 rows of `excel-44.md` match Excel's recorded lines, 41 equal; the line numbers I looked up (about 30)
hold what the README says. 524695, 28606, 0.063, 894, 713320, 4661, 87 of 50462 and 152 are in the log or are sums of its lines. `sizes.md`, `moved.md` and the decimals'
counts match. The two checks' answers are verbatim. The values given for 0.4.0 are what 39461a2 gives.

Not in a primary, or not as it stands:

- `part-4-cases.md`: the rest of `STEYX` over decimals "below 10^-15 of the largest y" (finding 2). The log shows it for its own lines alone.
- README: "up to about 1E-12 of the value" (finding 5).
- README, "The limit": the wording is right there ("lies below the bound"). It does not say how small that is, and the module's words for it are false (finding 1).
- `held.md` says `vary-3.log` is "in the code of a9cde2c; none of the 513 tests fails". That log names neither the commit nor a count of tests.
  The first check said the same of the first such log.

## Read, and not done

- In full: the brief, the word, since-7bacec2.diff but for the long rows of `zeros.txt`, rulings J to Q and "Statistics (P2)", the design note, both earlier answers, the README,
  `held.md`, `moved.md`, `sizes.md`, `part-4-cases.md`, stop-report-6.md, the decimals and vary logs, `precise.rs`, `numeric.rs`, `statistics.rs`, and the changes to
  `aggregate.rs` and `angles.rs`.
- In part: `excel-44.md` (by a program, and most rows by eye), run-3.log (its heads, the cited lines, 7253 to 7539; the rows by a program), the other logs (last lines and cited lines),
  the older diffs (compared with git's, their files named), the tests of `precise.rs`, `line.py` of the phase.
- Not read: rulings A to I, stop reports 1 to 5, the drivers but for the difference of the last two.
- Not done: the driver, the gate and the crate's own tests were not run; no sizes measured; `TANH`, `ATANH`, `FISHER` and `FISHERINV` tried only by a few calls, their code being
  unchanged since the second check; `HARMEAN`, `STANDARDIZE`, `PERCENTRANK` and the three sums only by calls; no trial through `recalculate`; no Excel or LibreOffice;
  Microsoft's pages not read.
- Three outputs of my own commands were too long, and the tool kept copies outside the phase directory. I did not open them. One early command also listed the four names in
  the directory of the toolchain's package registry, outside what the brief names. I opened nothing there.
- The corpus directory was not opened, the network not used, nothing in the repository changed.
