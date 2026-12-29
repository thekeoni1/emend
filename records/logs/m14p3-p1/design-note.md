# M14 part 3 P1: the design note (specs/0076)

Written at 4d7661c. No code in the tree and no cargo run that wrote it. The
figures come from trial copies and a probe outside the tree (section 10). They
are a trial's, not the record's: the driver measures them again.

In short:

- `EXP`, `LN`, `LOG`, `LOG10`, `POWER`, `^` and the nine financial functions
  move to `eval/precise.rs`. In the trial both targets gave the same bits over
  1440000 inputs, and all 432000 results compared with exact values were the
  nearest double. The platform's gave 379543 of them.
- No held Excel answer is lost or gained as a double: 74 of 125 numbers before
  and after. In 15 digits it is 99 before and 98 after; the one is irr-5 (ASK 4).
- A finding. Other formulas for `PV`, `FV`, `NPV` and `NPER` give Excel's double
  for every held answer of the four. They are less exact, and the roadmap says
  the maintainer keeps "the financial last digits" as they are. ASK 1.
- One result in a test of 0.4.0 moves, in its 15th digit.

[X] marks an Excel answer the records hold. [C] marks a choice: a tagged case in
P5, then part 4. No rule here rests on a page of Microsoft's: P1 adds none, and
the pages do not speak of last digits.

## 1. The routines

All use `+ - * /`, the square root, rounding to a whole number and the bits of a
double, on the existing `Pair`. No `unsafe`, no 128-bit integer, no dependency.

- e^r - 1 (`less_one`), r at most half of ln 2: `exponential`'s own loop, taken
  out as a function so that small results keep their digits.
- e^x (`exponential`): as now, but of a pair.
- ln x (`logarithm`): of any number above 0, the subnormal ones too. The number
  is taken as m times 2^e with m from sqrt(1/2) to sqrt(2), and the correction
  works on m - 1 and e^y - 1. Today's works on m and e^y, which loses the digits
  of a logarithm near 0.
- `LOG10` is ln x / ln 10 in pairs, and `LOG(x,2)` is ln x / ln 2 in pairs. Any
  other base is the quotient of two nearest doubles, as in 0.4.0. [X] log-9:
  `LOG(125,5)` is 3.0000000000000004, which only that quotient gives.
- x^y: 1/x for -1; the square root for 0.5; a whole power up to 34 in size by
  multiplying pairs; the rest e^(y ln x).
- (1 + rate)^n, the same less 1, and ln(1 + rate) (`Growth`): 1 + rate is an exact
  pair, so a small rate keeps its digits.
- `NPV`'s and `IRR`'s discounts: a running product of pairs. Outside 2^-900 to
  2^900 each is worked by itself.
- A subnormal result is rounded once, not twice.

Why whole powers stop at 34: 3^34 has 54 bits. A larger power of a number with an
odd part of 3 or more has over 54, so it is neither a double nor halfway between
two. Powers of 2 are exact by the logarithm too.

## 2. The bounds, worked

w is 2^-106. An error of N w in a result is at most N 2^-53 units in its last
place (ulp). An addition is off by 3 w of the sum of the two sizes and a product
by 8 w (`Held`'s document). A division is off by 13 w: 3 for the product it takes
back, 6 for the difference, 3 for the last sum, 1 for the rest.

| Step | Worked | Bound | Largest seen |
|---|---|---|---|
| e^r - 1 | 14 additions of 3 w; the terms' own errors under 1 w; through four doublings times 1.16, plus 16 w | 70 w | 8.4 w |
| e^x | ln 2 as a pair leaves out 0.0463 w, times k up to 1076: 50 w; the rest 45 w | 95 w | 47.5 w |
| ln x | worst at e = 1 or -1, where the parts partly cancel | 120 w | 5.2 w |
| `LOG10`, `LOG(x,2)` | that and a division; ln 10 as a pair leaves out 0.81 w | 135 w | 5.3 w |
| x^y | the logarithm's 120 w and a product's 8 w, times y ln x, up to 745 | 95500 w | 2590 w |
| whole power up to 34 | 33 products, one division | 277 w | not printed |
| (1 + rate)^n | as x^y; less 1, at most 4 times that | 382000 w | less 1 near 0: 8.4 w |
| the i-th running discount | i times 108 w; i = 2^20 | 2^-79 of it | 0 of 1048576 differ from the one worked by itself |

So the claim: each result of `EXP`, `LN`, `LOG10`, `LOG(x,2)`, `POWER` and `^` is
the nearest double, unless the exact value lies within 2^-36 ulp of the middle of
two doubles, where it can be the other. That is within 0.5 + 2^-36 ulp. Exact
middles come out right for whole powers (the even double). For other powers, such
as x^1.5, a middle can give either.

`LOG` to another base is three roundings: under 2.5 ulp, 1.86 seen.

### What I did not take

| Alternative | Its bound | Why not |
|---|---|---|
| Plain-double routines of our own (a table or a polynomial), for all | under 1 ulp, not 0.5; the same bits on both targets too | about 100 times faster by the platform's timings, but gives up the nearest double. All 15 held numbers of `EXP`, `LN` and `LOG10` are the nearest double [X] |
| Today's `logarithm`, unchanged, for `LN` | off by a few w of 1, not of the result: near 1 + 2^-52 that is about 2^-54 of the result or more, up to about 1 ulp | fails for numbers next to 1 |
| `LOG10` as a quotient of doubles | three roundings, under 2.5 ulp | `LOG10(1000)` would be 2.9999999999999996; Excel gave 3 [X] log10-7 |
| Every power by the logarithm | the same 2^-36 | wrong at exact middles: right in 205 of 353 and in 407 of 590 of those tried; by products, all |
| Every whole power by plain products | about n/2 ulp and more | `1.005^120` loses some 40 ulp |
| `LOG` to any base as a quotient of pairs | near 0.5 ulp | `LOG(125,5)` would be 3 and lose Excel's double [X] log-9 |
| Each discount by the exponential | 2^-36 ulp | 0.8 microseconds a period; `IRR` over a whole column takes up to 24 readings of it, some 20 s |

## 3. How close, against exact values

Computed outside the crate with 90 digits; 12000 inputs a row. The kinds are
random, whole, two decimals, near the point where digits are lost, and both ends
of the doubles, subnormal ones included. The full table is `acc.txt`.

| | Read | Nearest before | Largest error before, ulp | Nearest after |
|---|---|---|---|---|
| e^x | 60000 | 59967 | 0.505 | 60000 |
| ln x | 60000 | 59996 | 0.504 | 60000 |
| log10 x | 60000 | 56071 | 1.54 | 60000 |
| log2 x | 60000 | 59992 | 0.528 | 60000 |
| x^y | 60000 | 59949 | 0.504 | 60000 |
| (1 + rate)^n | 48000 | 20678 | 314 | 48000 |
| the same less 1 | 48000 | 28288 | 239 | 48000 |
| ln(1 + rate) | 36000 | 34602 | 0.747 | 36000 |

The whole functions, over fictional arguments of whole numbers and two decimals.
Their formulas stay in plain doubles, so they are not the nearest double always.
"Excel's forms" are section 6's.

| | Read | Nearest: before | after | Excel's forms | Middle error, ulp: before | after | Excel's forms |
|---|---|---|---|---|---|---|---|
| `PV` | 1947 | 992 | 1195 | 577 | 0.48 | 0.39 | 1.2 |
| `FV` | 1949 | 637 | 1154 | 399 | 0.95 | 0.41 | 7.4 |
| `PMT` | 2000 | 1110 | 1232 | as after | 0.44 | 0.38 | as after |
| `IPMT` | 1945 | 510 | 537 | 434 | 2.4 | 2.2 | 8.7 |
| `PPMT` | 1945 | 288 | 327 | 228 | 22 | 19 | 21 |
| `NPER` | 1742 | 283 | 276 | 248 | 2.8 | 2.8 | 4.2 |
| `NPV` | 2000 | 580 | 787 | 484 | 1 | 0.7 | 1.3 |
| `IRR` | 1000 | 371 | 377 | as after | 0.76 | 0.73 | as after |
| `RATE` | 940 | 290 | 339 | as after | 0.89 | 0.75 | as after |
| `LOG`, other bases | 2000 | 1432 | 1432 | as after | 0.23 | 0.23 | as after |

No bound in ulp holds for the financial functions: where their terms cancel the
error has no limit in ulp, before and after (`fin.txt` has the largest). The
claim for them is the same bits on both targets.

## 4. The exact results

Each holds in the trial, over the count given (`exact-count.txt`):

- a whole power a double holds, bases 3 to 1999, 0.01 to 19.99 and three below 0:
  16304;
- a whole power halfway between two doubles gives the even one: 353, and 590
  squares;
- 2^k for k from -1074 to 1023, and `LOG(2^k,2)`: 2098 each;
- 10^k for k from 0 to 22: 23; `LOG10(10^k)` for k from 0 to 308: 309, and from
  -307 to -1: 307;
- x^-1 is the division, x^0.5 of a square its root, x^1 is x, and x^1.5 of a
  square the cube of its root: 4999 each;
- `EXP(0)` 1, `LN(1)` 0, `LOG10(1)` 0, `8^(1/3)` 2, `27^(1/3)` 3, `32^0.2` 2,
  `81^0.25` 3.

Not exact, and right not to be: `1000^(1/3)` is 9.999999999999998, since the
double 1/3 is below a third.

## 5. The rules of 0.4.0, each with its test

| Rule | Test |
|---|---|
| `0^0` `#NUM!`, `0^-1` `#DIV/0!`, a result past the doubles `#NUM!`, `(-8)^0.5` and `(-8)^(2/3)` `#NUM!`, `(-8)^3` -512, `(-8)^(1/3)` Excel's double | `arithmetic_errors` |
| `^` from left to right, a sign before it | `precedence_and_order` |
| `POWER` is `^`; `EXP(710)` `#NUM!`; `LN` and `LOG10` at and below 0 `#NUM!` | `sqrt_power_exp_ln_log_log10_sign_pi` |
| `LOG`: base 10 when not given, a base of 1 `#DIV/0!`, at or below 0 or written empty `#NUM!` | `log_takes_three_ways_and_its_errors` |
| the coercion of each | `each_of_the_14_over_each_kind_of_first_argument_by_reference_and_written` |
| `PV` and `FV` at -1 and below | `pv_and_fv_work_their_formula_at_a_rate_of_minus_1_and_below` |
| the others at -1 and below `#NUM!` | `a_rate_of_minus_1_and_below_is_num`, `pmt_at_a_rate_of_minus_1_and_below_is_num` |
| `NPER` where nothing solves it | `nper_by_the_equation_and_where_none_solves_it` |
| `IRR` and `RATE` refused | `irr_errors_and_refusals`, `a_run_that_settles_where_there_is_no_root_is_refused`, `rate_recovers_pmts_rate_and_settles` |
| 1E308 in each argument | `overflow_in_each_number_argument_is_num_or_a_finite_value` |

`(-8)^(1/3)` keeps its formula, -exp(r ln 8) in doubles, on the new routines. The
nearest double would be -2 and lose [X] power-10 and R86c.

I found no test that holds two behaviours of `^`: a result below the least double is
0, and a subnormal result is kept. I add one for each.

In the trial 515 of the 516 tests pass unchanged on both targets. The other:

| Test | Case | Now | After |
|---|---|---|---|
| `overflow_in_each_number_argument_is_num_or_a_finite_value` | `NPV(1E308,100,200)` | 9.99999999999987E-307 | 1E-306, the exact value |

Two tests take their expected value from the platform (`log_takes_three_ways...`
and `expected` in `math/tests.rs`). They pass, but I write the values out, so that
no test asks the platform.

## 6. The financial functions

What each computes after the move, if ASK 1 is answered A: the formula of 0.4.0,
in plain doubles, with these pieces each the nearest double.

- `PV`, `PMT`, `RATE`: (1 + rate)^-nper - 1.
- `FV`, `IPMT`, `PPMT`: (1 + rate)^n - 1, and `PMT`'s payment.
- `NPER`: ln of the quotient over ln(1 + rate).
- `NPV`, `IRR`: the discounts.
- At -1 and below, the power by x^y above.

`IRR` and `RATE` keep the steps, the tolerances, the refusals and the class. Over
6000 fictional calls of each, from nine guesses, none settled in one version and
not in the other (1662 and 2284 refused in both), and no rate moved by more than
1E-9. The trial used `sweep.py`; the driver runs it again.

### The finding: forms that give Excel's doubles

| | The form | Held numbers Excel's double: now, after A, with the form |
|---|---|---|
| `FV` | the growth g by plain products, the low bit of nper first; then -(pv g + pmt k (g - 1) / rate) | 3, 3, 8 of 8 |
| `PV` | the same g; -(fv + pmt k (g - 1) / rate) / g | 4, 4, 7 of 7 |
| `NPV` | each value over that growth of one period less, the sum over 1 + rate | 3, 3, 7 of 7 |
| `NPER` | ln(1 + rate) taken of the rounded sum | 1, 1, 5 of 5 |

With them and ASK 2, 92 of the 125 held numbers are Excel's double, none lost.

How much this shows: 126 forms were tried for `FV`, 441 for `PV`, 29 for `NPV` and
4 for `NPER`, many of them alike in value. Of the 126, five fit all 4 `FV` answers
searched on, all with the low bit first; the next best fit 2, and with the high bit
first fv-1 misses by 82 units of 2^-53 of it. I hold a chance fit there for very
unlikely. `PV` and `NPV` rest on fewer answers.

For `PMT` no form fits: of 1641 tried the best gives 3 of the 5 answers searched
on, and the one of these I built loses the held 753.77045879780576. `PMT` stays, and so do
`IPMT` and `PPMT`: with Excel's `FV` inside, `IPMT` agrees in 15 digits in 3 of 6
instead of 4.

What the forms cost: they are less exact (section 3), and at small rates much
less. `FV(1E-9,12,-100)` is 1200.0000066 exactly and in A; the form gives
1200.0000992884452. Excel was never asked `FV` at such a rate; for `PMT` it was,
and kept the digits. The trial of the forms was not made to pass the tests: it
failed 7 (one is ASK 2's line), among them `PV(0.1,1E308,...)` and `PV(-1,-3,-100)`, which need
branches of their own.

## 7. Excel's held answers

189 cases: 33 of Milestone 11's round 2, 156 of Milestone 12's three rounds. A
case asked again is counted once; its answer was the same each time. 125 are
numbers. Of the 64 others, 61 agree and 3 are refused (irr-15, rate-14, rate-17),
before and after. "After" is the trial's; the dry run counts again.

| | Numbers | Excel's double: before | after | In 15 digits: before | after | Largest relative difference of the rest, before | after |
|---|---|---|---|---|---|---|---|
| `EXP` | 6 | 6 | 6 | 6 | 6 | - | - |
| `LN` | 4 | 4 | 4 | 4 | 4 | - | - |
| `LOG` | 7 | 6 | 6 | 7 | 7 | 1.5E-16, log-10 | the same |
| `LOG10` | 5 | 5 | 5 | 5 | 5 | - | - |
| `POWER` | 5 | 5 | 5 | 5 | 5 | - | - |
| `^` | 12 | 12 | 12 | 12 | 12 | - | - |
| `PMT` | 19 | 9 | 9 | 18 | 18 | 3.5E-16, F27a | the same |
| `PV` | 7 | 4 | 4 | 6 | 6 | 5.6E-16, pv-2 | the same |
| `FV` | 8 | 3 | 3 | 7 | 7 | 4.0E-14, fv-1 | the same |
| `NPV` | 7 | 3 | 3 | 5 | 5 | 8.5E-15, npv-1 | the same |
| `NPER` | 5 | 1 | 1 | 3 | 3 | 1.0E-15, nper-2 | the same |
| `IPMT` | 6 | 3 | 3 | 4 | 4 | 3.9E-16, ipmt-2 | the same |
| `PPMT` | 6 | 3 | 3 | 5 | 5 | 3.6E-16, ppmt-2 | the same |
| `IRR` | 14 | 6 | 6 | 8 | 7 | 1.0E-10, irr-12 | the same |
| `RATE` | 14 | 4 | 4 | 4 | 4 | 8.0E-11, rate-6 | the same |
| All | 125 | 74 | 74 | 99 | 98 | | |

Five of the numbers are refused by us, before and after, and stand in no
difference: irr-8, irr-11, rate-8, rate-11 and F27t023 (a date text). A case is
filed under the first moved name in its formula, so the `ROUND(...)` twins count
too.

- Excel's double before and not after: none.
- Eleven move, all of `IRR` and `RATE`: irr-3, -5, -6, -9, -12 and rate-1, -3, -5,
  -7, -9, -12. None was or is Excel's double.
- irr-5: Excel 0.19999999999999862, now 0.19999999999999934, after
  0.20000000000000082. The exact root is 0.2. Two roots lie close together, so the
  last digits are loose. ASK 4.

## 8. Every caller, and whether its values move

| Caller | After |
|---|---|
| `EXP`, `LN`, `LOG`, `LOG10`, `POWER`, `^` | rare last digits; on the host `LOG10`'s are the commonest |
| `PV`, `FV`, `PMT`, `NPER`, `IPMT`, `PPMT`, `NPV`, `IRR`, `RATE` | last digits, often |
| `numeric::pmt` (reads `financial::read`, `payment`, `kind`) | as `PMT` |
| `SINH`, `COSH`, `TANH`, `ASINH`, `ACOSH`, `ATANH`, `FISHER`, `FISHERINV` (by `atanh`, `tanh`), `GEOMEAN` | they share `exponential` and `logarithm`. None of 440000 results moved, on either target, and their checksum tests pass. ASK 5 |
| `SIN`, `COS`, `TAN`, `ASIN`, `ACOS`, `ATAN`, `ATAN2`, the functions of spread | use neither: unchanged |
| `SQRTPI`, `SQRT` | the square root alone: unchanged |
| `INT`, `TRUNC` and others given `3-2^-51` | the power is exact: unchanged |
| `SUMSQ`, `SUMXMY2` and their like | products: unchanged |
| `TEXT` | the core's `numfmt` calls `powi` with whole powers of 10 and 100. It is not in `emend-calc`, is not one of decision 5's and is left alone |

No other of the 219 raises or takes a logarithm: I read every hit of the platform's
names in `crates/emend-calc/src`. `sqrt` stays, in `angles.rs`, `math.rs` and
`precise.rs`.

`recalc.rs`, `graph.rs`, the refusal classes and the core do not change.

Corpus: `records/calc-survey-2026-12-12-674f51a.md` counts 0 uses of `^` and 2
calls of `PMT`; I found no other of the fifteen there. So the recalculation over
the 39 can move at most those 2 cells and what they feed.

Older case files with a moved name in the formula: 62 lines of `0068.txt`, 94 of
`0070.txt`, 4 of `0075.txt`, none of `0069.txt` and `0074.txt`. The driver lists
each value that moves, with both values.

## 9. What carries from parts 1 and 2

- The rules of the 219: no argument is read in another way, and no function
  departs.
- Pages: none is cited; a choice is marked [C].
- Excel's value is the aim: followed at log-9, power-10 and R86c. Where it is not:
  ASKs 1, 2 and 4.
- Readers: section 8, and again in the stop report.
- Tests named: section 5 and the list below. The driver changes each of these in
  a copy and shows the named test fail: each limit in `exp` and in the power; the
  34; -1 and 0.5; the even middle; the sign of an odd power; m - 1 against m in
  the logarithm; the subnormal step; the 2^900 of the discounts; one term of a
  series; the platform's `exp` and `log10` put back.
- `recalculate`: P1 adds no name. A test edits an argument of each of the fifteen
  and reads the cell written. The present tests hold some of this; I list which.
- Older behaviour: the five case files at e7eda0b and at the code commit, the 516
  tests, and the corpus counts.
- Not removed on a sample: the `SMALL` branch of `asinh` and `atanh` stays. The new
  logarithm keeps the digits near 1, so it may no longer be needed there; I have
  not worked that, and leave it.
- Inputs: section 3's kinds, and exact results by section 4.
- Counts: made by commands that leave out headers and comments.
- The corpus: copies outside the tree, the manifest checked before and after.
- Temporary files under the run's directory; `<drive>` in logs. The host's drive
  read 45692 MiB before and after the trial builds.
- Before the word for the logged run: every branch with its test.

New tests, on both targets:

- `the_powers_and_logarithms_give_the_nearest_double`: bits from 90-digit values;
- `the_powers_and_logarithms_give_one_checksum`: inputs made without the platform;
- `exact_powers_and_logarithms_are_exact`, `a_power_halfway_goes_to_the_even_double`;
- `a_result_below_the_doubles_is_rounded_once_or_0`;
- `the_running_discounts_are_the_ones_worked_alone`;
- `the_financial_functions_give_one_checksum`;
- `the_held_excel_doubles_of_the_moved_functions`: the 74, bit for bit.

The driver's grep covers `emend-calc`'s sources outside the tests, for the nine
names of the spec and also `exp2`, `sin`, `cos`, `tan`, their inverses and
hyperbolics, `hypot` and `mul_add`, as methods and as `f64::name`. A planted call
must be found.

## 10. Cost, and the trial

Time on the host, in nanoseconds a call: e^x 811 for 7; ln 929 for 6; log10 978
for 11; x^y 1774 for 16. A running discount takes 12. So 100000 cells of `EXP`
gain about 0.08 s. i686's time was not measured.

Size: not measured. The driver measures the move alone, both consumer costs, the
two trees built at one path.

The trial is under this note's directory: `trial/before` is the tree at 4d7661c,
`trial/after` is A, `trial/excel` is section 6's forms and ASK 2. `patch.py`,
`patch2.py` and `patch-excel.py` make them. `probe` holds the inputs. `acc.py`,
`exact.py`, `fin.py`, `held-list.py`, `held-count.py`, `sweep.py` and `search*.py`
make the tables. One fault was found on the way and fixed: my first rounding of
subnormal results missed near 2^-1022, and the ends' inputs showed it.

## 11. ASKs

1. The financial formulas. A: keep them, with the crate's routines. B: Excel's
   forms for `PV`, `FV`, `NPV` and `NPER`. Ruling L 1 of `specs/0075` points to B.
   The roadmap's Milestone 14 says the maintainer's limits of 2026-12-23 stay,
   "the financial last digits" among them; the spec's "Out of scope" names only
   the `IRR` and `RATE` refusals. The form of Excel's was not known then, so I
   think the question is the maintainer's. I recommend A for P1, which decision 5
   covers, and B put to the maintainer with section 6. If B is wanted it is a
   commit of its own, and part 4 asks Excel small rates, long terms and fractional
   ones first.
2. `LOG` with a base of 10 written. Excel gave 2.9999999999999996 for
   `LOG(1000,10)` and 3 for `LOG(1000)` [X] log-10, log-7: the quotient of two
   logarithms. I recommend following it. It changes a line of
   `log_takes_three_ways_and_its_errors`, which holds 3, by a last digit. Base 2
   stays exact as the spec says; Excel's one answer there, `LOG(8,2)` 3, fits both
   ways, so part 4 asks `LOG(2^29,2)`, where a quotient gives 29.000000000000004.
3. `(-8)^(1/3)` by its formula in doubles, to keep Excel's double, and not the
   nearest double. Accepted?
4. irr-5 agrees with Excel in 15 digits now and not after. I recommend accepting
   it under its tag, `A7-other-root`.
5. One `logarithm` and one `exponential` for the old callers and the new. No value
   moved in 440000, but one very near the middle of two doubles could. The other
   way is a second logarithm beside the old, more code for the same results. I
   recommend one.
6. Results below 2^-1022 are kept, as in 0.4.0: `10^-320` is 1E-320. Whether Excel
   gives 0 is unread in the records I searched [C]. A case for part 4?
