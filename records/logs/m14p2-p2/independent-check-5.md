# Fifth independent check of M14 part 2 P2, at dcd7f33

## Kind 1: values wrong outside every limit the modules state

I found none.

## Kind 2: values under a stated limit, and words that are false or say too much

Every value here was given by the evaluator or by the routines of `precise.rs`, the same on the host and on i686 musl.

### 1. A list whose first number is the largest double itself can give `#NUM!`

| Call | dcd7f33 | True |
|---|---|---|
| `AVEDEV` of 1.7976931348623157E308, 3E307 | `#NUM!` | 7.488465674311579E+307 |
| the same two, the other one first | 7.488465674311579E+307 | the same |
| `SKEW` of 1.7976931348623157E308, 3E307, 0 | `#NUM!` | 1.5448874551701919 |
| the same three, turned round | 1.5448874551701919 | the same |
| `FORECAST(1E308, ys, xs)`, ys 1, 2 over xs 1.7976931348623157E308, 3E307 | `#NUM!` | 1.5326145365122799 |

- Cause: `Pair::sum`. The sum itself is a double, but a step on the way to its rest (`s - t`) rounds past the doubles. The rest is then no number.
- It is under the limit of ruling S 5 (a number above 2^900), so it stops nothing. The other sentence, on a number "further from the first than the
  largest double", does not cover it: these are nearer than that.
- 12865 of 100000 lists of the largest double and a second number at random gave it. With the other one first, or with the double just below the largest first, none did.
- It is the only way I found to lose a `FORECAST` near the top that the new code does not mend. `SLOPE`, `CORREL`, `INTERCEPT` and the covariances share it.
  adc11cf has it too. 39461a2 gives `#NUM!` for `SLOPE`, `CORREL` and `COVARIANCE.P` of the first and third of these lists as well.

### 2. "Some 10^-29" is still short for `KURT`

- `KURT` of -0.07592344275206664, 0.05627421032663582, 0.05627421032663582, 1.5471690606263106E-16 is given as 0. It is 6.19E-29.
- The largest value I found given as 0, over tuned lists: `KURT` 6.2E-29 for 4 numbers, 4.1E-29 for 5 and 6, 3.0E-29 for 7 to 12; `SKEW` 5.2E-30 for 3 and 7.1E-30 for 12.
- The bound itself, in the unit of the result, the largest over random lists of 3 to 12 numbers:

  | Function | Bound |
  |---|---|
  | covariances | 3.0E-31 |
  | `CORREL` | 1.8E-30 |
  | `SLOPE` | 2.3E-30 |
  | `FORECAST` | 2.5E-30 |
  | `STEYX`, squares | 3.2E-30 |
  | `SKEW` | 1.4E-29 |
  | `KURT` | 9.5E-29 |

- So the words are true of all but `KURT`, for which "some 10^-28" would hold. It grows as said: `KURT` 7.9E-28 at 50 numbers, 4.7E-24 at 10000.

### 3. "Below about 10^-12" the last digits can be wrong

Lists of 3 to 12 numbers tuned to a small value. Results off by a last digit, of all in that decade:

| Size of the value | `KURT` | `SKEW` | covariance | `SLOPE` | `CORREL` | `FORECAST` at 0 |
|---|---|---|---|---|---|---|
| 10^-14 to 10^-13 | 5039 of 242834 | 506 of 246193 | 12 of 192287 | 86 of 191965 | 71 of 192065 | 39 of 215357 |
| 10^-13 to 10^-12 | 518 of 246544 | 42 of 248963 | 3 of 192981 | 7 of 192412 | 6 of 192403 | 3 of 216506 |
| 10^-12 to 10^-11 | 54 of 246883 | 4 of 249563 | 0 | 0 | 0 | 0 |
| 10^-11 to 10^-10 | 5 of 246110 | 0 | 1 of 156196 | 0 | 0 | 0 |
| 10^-10 to 10^-8 | 0 | 0 | 0 | 0 | 0 | 0 |

- The covariance at 5.5E-11 is exactly halfway between two doubles. One `KURT` at 4.0E-11 is 7E-6 of a unit from the middle. Both are under the sentence on values halfway.
- "About" carries the rest. The size is right for all but `KURT`, for which it is 10^-11 or a little more.

### 4. `numeric.rs` on `INTERCEPT` at the ends of the doubles names two costs; there is a third, and "the same as in 0.4.0" is not true of it

| Call | 39461a2 | dcd7f33 | True |
|---|---|---|---|
| `INTERCEPT`, ys 1E200, 3E200 over xs -1E-200, 1E-200 | `#DIV/0!` | `#NUM!` | 2E+200 |
| `INTERCEPT`, ys 1E200, 3E200 over xs 1E-200, 2E-200 | `#DIV/0!` | `#NUM!` | -1E+200 |

- Here the slope passes the doubles, and the product with the mean of the xs does not. `FORECAST` at 0 gives both right.
- Where the slope is a subnormal number the result can lose digits, which the sentence does not say either.
- Both are inside ruling S 5's sizes, which the next paragraph of the module states. In 60000 pairs of lists over all sizes, no `INTERCEPT` that 0.4.0 has right is worse now.
- The two costs the module names are true: where the slope falls below the doubles the result is the mean of the ys, and where the product passes them it is `#NUM!`.

### 5. `INTERCEPT` with its slope given as 0

- Over xs 3.724080373294599E-91, -8.416010485122943E67, -3.621024384396755E100 and ys 4.1274630804892193E-135, -4.1274630804892193E-135, 0 it is 0.
  The true value is 4.8E-168. The slope is 1.7E-33 of the widest y over the widest x, so it lies below its bound and is given as 0. `FORECAST` at 0 is 0 as well.
- `List` states the limit for the slope. The words on `INTERCEPT` do not say that it takes such a slope. It needs xs more than about 10^30 apart.

### 6. The report leaves out "not 0"

`README.md` and `part-4-cases.md` say "or below 2^-900 in size". The modules say "or, not 0, below 2^-900". Without it, a distance of 0 or a result of 0 falls under the limit. Ruling S 5 has the same words.
Part 4's documents should take the modules' sentence.

### 7. Small ones

- The README says that the older sizes of the limits were "too small for `SKEW` and `KURT`". The fourth check also gave a `CORREL` above 10^-14.
- The four functions in finding 1 of the fourth check are mended. Its other findings give what `check-4-values.log` has (c, below).

## What I tried

References: exact fractions in Python, with my own rounding of a quotient and of a root, and `GEOMEAN` by an exact comparison of powers. I used none of the phase's makers or lists, nor the
fourth check's programs. Programs: `<phase>/check5/work` (`r.py` the references, `a.py`, `i.py`, `s.py`, `k.py`, `t.py`, `z.py`, `c4.py`, `d` and `h`).

### a. `FORECAST`

- The four calls: 3, 3, 2.8 and 19 on both targets. At adc11cf: `#NUM!`, 3, `#NUM!`, `#NUM!`.
- 600000 calls through the evaluator, xs and x near both ends and of both signs, 181515 of them with x less the first x past the doubles. The bits are equal on the two targets.
  121911 that adc11cf gave as `#NUM!` are now numbers. Of these calls 76 are lost, all by finding 1. The other misses: 636 a hair from the middle of two doubles, at most 2E-32 of the value; 462 whose terms cancel to below 10^-12;
  1 further than 2^950 widths. No call where the distance does not pass the doubles moved.
- 27 million pairs of lists by the routines of both commits, eight kinds of number, every power of 2: 485.9 million results of 18 routines. None differs but `FORECAST`, 118131 times, each with x past the doubles, and each no number before.
  The checksums are equal on i686.
- By the text: with the comments taken out, `line_at` is the only code that differs between adc11cf and dcd7f33, beside the new test. 1040000 results of 26 formulas through both evaluators are the same.
- The halves are exact as the comment says: both numbers are 2^970 or more there.

### b. The limits whose words changed

| Limit | As written |
|---|---|
| the bound at some 10^-29 | true but for `KURT` (finding 2) |
| last digits below about 10^-12 | true with "about" (finding 3) |
| a line's value of 0 but where the slope is given as 0 | true: 34995 true zeros, 1445 of them given as another number, each with its slope given as 0. Every true 0 of the covariances, `CORREL`, `SLOPE`, `RSQ`, `SKEW` and `STEYX` is 0, 123193 of them |
| `INTERCEPT`'s last step at the ends | true for the two costs named; findings 4 and 5 |
| a number further from the first than the largest double | true: `#NUM!` in each of 102329 lists; finding 1 is a loss below that distance |
| `FORECAST` past about 2^950 widths | true: the first loss is at 2^994 for 2 and 3 numbers and at 2^989 for 200 |
| the sizes of ruling S 5 | true, below |

Ruling S 5's limit from the inside: 94000 pairs of lists, with every number and every distance from the first between 2^-900 and 2^900, half of the sizes at the edges. 2228730 results of 26 formulas were held against the exact value,
on both targets. Each miss has a result on the way, or the result itself, outside the range, or falls under another stated limit. What left the range:

| Function | What left the range |
|---|---|
| `STDEV`, `STDEVP`, `STDEVPA` | the variance (ruling L 6) |
| `INTERCEPT` | the slope, or the slope times the mean of the xs |
| `VAR`, `VARP`, `VARA` | the sum of the squares, and the result |
| covariances, `COVAR` | the sum of the products, and the result |
| `SLOPE` | the squares of the xs and the result, or the result alone |
| `SUMXMY2`, `SUMX2PY2` | the squares, and the result |
| `SUMX2MY2` | the squares |
| `STANDARDIZE` | the result |
| `FORECAST` | x more than 2^950 widths away |

`AVEDEV`, `DEVSQ`, `SKEW`, `KURT`, `CORREL`, `RSQ`, `STEYX`, `HARMEAN`, `PERCENTRANK` and `TRIMMEAN` had no miss there but those under another stated limit. `GEOMEAN` had 8, of two neighbouring doubles each in the ones I looked at: their mean is some 10^-33
from the middle of the two, which `Product` states. Two `INTERCEPT` had nothing outside the range; the one I looked at is finding 5.

### c. The fourth check's other findings, given again

- `INTERCEPT`: 1.5E-150 and `#NUM!`; `FORECAST` at 0 of the same: 0 and -2.999999999999993E+307.
- `FORECAST(-2^110)` and at -2^112: 1 and 1.
- `VAR` 1.3924333333333336, `STDEVP` 0.9634774978632813, `INTERCEPT` 27.30326116934413 (true 27.303261169344125).
- `SKEW(100.21,100.17,100.25)` 5.329070518200865E-13. `AVEDEV`, `SKEW` and `KURT` of 1.7E308 and its like `#NUM!`, and with a 0 first 1.1333333333333334E+308, 0 and 1.5.
- `SLOPE` over three xs of 0.1: 0 and 1073741824 at 39461a2, `#DIV/0!` now.
- All are as adc11cf gave them, and each is now under words that cover it.

## The three questions

### 1. Do the diffs do what the spec and its rulings say, and nothing else? YES

- The 17 diffs and since-adc11cf.diff equal git's. The spec and the word have the hashes named.
- S 1: the trial's code, broken by hand, a test of its four calls, row 26. The comment is worded otherwise than in the trial. S 2: the sentence in `numeric.rs` (but finding 4). S 3: the sentences in `List` and `line_at`, the sizes, `statistics.rs`.
  S 4: the README. S 5: the limit in `precise.rs`, `numeric.rs`, `statistics.rs` and `aggregate.rs`. S 6: the rows ended 03:16:27Z, then one run, with no dry run between.
- No line of code changed that the ruling does not name.

### 2. Do the logs hold every line the spec asks for? YES

- run-5.log: 854 as expected, 0 not, 0 FINDING, exit 0. rows-6.log: 600, 0, 0. The other logs end as the README says.
- It holds the drive's space, the gate's nine PASS, 516, 150 and 31 tests on each target, the budget 420120, the corpus and its manifest, the older cases, the 44 answers, the sizes, the search for 128-bit
  divisions, the tables made again, the fresh lists, the lines, and the bound with its control.
- The new row, 26, fails its test on both targets.

### 3. Does every number and quoted string of the draft report stand in a primary? YES

- By program: the sha256 of every file the README lists; the 152 rows of `held.md`, each in the log on both targets; the 44 rows of `excel-44.md` in Excel's recorded files at the lines named, 41 equal; every size of `sizes.md`.
- By eye: the lines of run-5.log that the README, `moved.md`, `sizes.md` and `excel-44.md` cite; the sums 524695, 28606, 713320 and 1251; the decimals' counts; the fourth check's counts; the sizes of the sweeps in the tests.
- By my own build: the values of `part-4-cases.md` for the twelve decimals at both commits, and those for the other cases but the ones listed below. The four answers of the checks are verbatim.
- The words that say too little or too much are findings 2, 6 and 7. No number is without a primary.

## Read, and not done

- In full: the brief, the word, since-adc11cf.diff, "Statistics (P2)" and rulings J to S, the design note, the third and fourth checks' answers, stop reports 6 and 8, the README, `held.md`, `moved.md`, `excel-44.md`, `sizes.md`, `part-4-cases.md`, the logs check-4-values,
  part-4-values, decimals-4 and vary-5.
- In part: `precise.rs` (the head, the pairs, the bound, the list), `numeric.rs`, `statistics.rs`, `aggregate.rs` (its head); run-5.log at the cited lines and by program; run-5.sh by its difference from run-4.sh, long lines cut; the tests by search.
  The first and second checks' answers: their findings alone.
- Not read: rulings A to I of the spec, stop reports 1 to 5 and 7, the older diffs but by comparing them with git's. I read the design note, stop report 6 and the third check's answer after my trials. The constants of
  the bound's working are those of the code. I did not work the bound again myself.
- Not done: the driver, the gate and the crate's own tests were not run. No sizes measured. No trial through `recalculate`. No Excel or LibreOffice. No MPFR: fractions were enough. No list longer than 10000 numbers, and that only for the bound.
  Of `part-4-cases.md` I did not call `STEYX` on the line of large whole numbers, `PERCENTRANK`'s cases, `TRIMMEAN` of 100 numbers, the calls of no number or no pair, or the two covariances of `0074.txt`.
- Slips of mine: the tool kept some long or slow outputs of my commands outside the phase directory, one of them in the system's temporary directory. I opened none of them.
- The corpus and the cargo registry were not opened or listed, the network was not used, and nothing in the repository changed.
