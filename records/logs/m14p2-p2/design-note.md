# M14 part 2 P2: the design note (specs/0075)

Written at ad69a36. No code in the tree, no corpus run. The 23 functions of
statistics.

In short: the 23 can give the same bits on both targets, and in a trial the
nearest double too, if their sums are held in the pairs of doubles of
`eval/precise.rs`. The trial also found that eight published functions
lose digits or give a wrong value (section 2); I ask whether P2 mends them. No new
refusal class. The graph and the core do not change. Nine ASKs are at the end.

[M] marks a rule Microsoft's page of the function states; the pages, read
2026-12-28 and titled "<NAME> function" ("FORECAST and FORECAST.LINEAR
functions" for `FORECAST`), are saved under `note-probe/pages/`. [C] marks a
choice: a tagged case in P3, then part 4's Excel check. "LO" is what the pinned
LibreOffice image gave for one of 240 fictional cases (`note-probe/lo-read.txt`
and `note-probe/b/lo-read.txt`).

## 1. The corpus

None of the 23 is called by a formula cell of the 39 workbooks (P1's note,
section 1, which counted all 47). So no corpus count can move for a call of
them. `--whole` prints 23 times 8 lines more. If ASK 1 is accepted, the 2 calls
of `SLOPE` the survey counts are computed by new code; the driver holds their
counts to the ones before.

## 2. Two faults in published functions

Both are in 0.4.0, and both were found with fictional numbers.

**`VAR`, `VARP`, `STDEV`, `STDEVP` and `SUBTOTAL` 7, 8, 10 and 11 lose digits
when the numbers are far from 0 and close together.** Their one pass
(Welford's) rounds the running mean, and the spread carries that error:

| Numbers | `VAR` now | True value of those doubles |
|---|---|---|
| 1000000.1, .2, .4 | 0.02333333335448212 | 0.023333333341870457 |
| 100000000.1, .2, .4 | 0.023333334028720842 | 0.02333333502213164 |

LO gives the true values, to its 15 digits (`note-probe/c/`). The first of ours
differs at the 10th digit, so it shows in a cell. `STDEVA`,
`STDEVPA`, `VARA` and `VARPA` would inherit it.

**`CORREL`, `SLOPE` and `INTERCEPT` give a number where they should not, or the
wrong one:**

| Formula over | Now | Should be |
|---|---|---|
| `CORREL`, 1E150, -1E150, 3E150 with themselves | 0 | 1 |
| `CORREL`, 1E-81, 2E-81, 4E-81 with themselves | 1.049746552060079 | 1 |
| `SLOPE`, ys 1, 2, 3 and xs 0.1, 0.1, 0.1 | 0 | `#DIV/0!`, by our own rule for equal xs |

The product of two spreads passes the doubles, or falls below them. And the
mean of three 0.1 rounds to another double, so equal numbers seem to differ.
LO gives the same three as we do now. `PEARSON`, `RSQ`, `STEYX` and
`FORECAST` would inherit these.

## 3. The routines

### A list of numbers

One small type in `precise.rs` serves every function of spread. It takes a list
of numbers and holds each as a pair of doubles, less the list's first number,
over a power of 2 near the widest distance, less the mean of these. The sums
are pairs, rounded once at the end.

- Equal numbers have a spread of exactly 0.
- Numbers far from 0 lose nothing, since the first is taken away first.
- The power of 2 keeps every product inside the doubles.
- Two numbers further apart than the largest double give `#NUM!`.

A trial outside the tree (`moments-probe/`), 15000 lists of 4 to 40 numbers of
five kinds, sizes 2^-1000 to 2^1000 among them, against exact fractions:

| | Result |
|---|---|
| Host against i686 | every bit equal |
| `DEVSQ`, `AVEDEV`, `SKEW`, `KURT`, `CORREL`, `RSQ`, slope, `FORECAST` | at most 0.5 units in the last place, so the nearest double; `DEVSQ` 0.52 where the result is subnormal |
| `STEYX` | at most 1.1 units, but 110 for points within a millionth of a line |

Plain doubles in the page's formulas (`note-probe/methods.py`) gave `KURT` a
median error of 1.8 million units for numbers near 1000000. They gave `STEYX`
no right digit for many near-perfect lines.

### GEOMEAN

The product is held as a pair from 1 to 2 and a whole power of 2. The mean is
`exp(ln(product) / count)`, by the `logarithm` and `exponential` of
`precise.rs`; the whole part of the power's share is applied last. Nothing
passes the doubles on the way. A trial (`geomean-probe/`) of 36494 lists, every
power of 2 from 2^-1074 to 2^1023 among them, against values of 90 digits:

| | Own routines | Standard library's `ln` and `exp` |
|---|---|---|
| Host against i686, lists that differ | 0 | 57 |
| Not the nearest double | 0 | 34198 |
| Equal numbers not given back, of 6198 lists | 0 | 5240 |

Two results below 2^-1022 were one unit off, being rounded twice: the same on
both targets. A million numbers took 17 ms.

### Each function's source

| Function | Its value comes from |
|---|---|
| `AVEDEV`, `DEVSQ`, `SKEW`, `KURT` | the list; `SKEW` also `Pair`'s square root |
| `STDEVA`, `STDEVPA`, `VARA`, `VARPA` | the list, if ASK 1 is accepted; else `VAR`'s present pass |
| `PEARSON`, `RSQ`, `STEYX`, `FORECAST`, `COVAR` | two lists; `COVAR` if ASK 1 is accepted, else `COVARIANCE.P`'s present sum |
| `GEOMEAN` | above |
| `FISHER`, `FISHERINV` | `precise::atanh`, `precise::tanh` |
| `TRIMMEAN` | a sum in a pair, so the order of the cells hardly matters |
| `HARMEAN`, `STANDARDIZE`, `PERCENTRANK`, `SUMX2MY2`, `SUMX2PY2`, `SUMXMY2` | plain `+ - * /` in the page's formula, plus whole numbers for `PERCENTRANK` |

None calls the standard library's `exp`, `ln`, `powf` or a hyperbolic function.
The last row has the same bits on both targets by IEEE 754, and does not claim
the nearest double.

### How a test shows it

As P1: a table of inputs and results as bits, and a checksum for each routine
over generated inputs, both written in the test and run on both targets. Both
are made by Python's `decimal` and `fractions`, never by our code. The inputs
take every power of 2 of each domain:

- `GEOMEAN`: 2^-1074 to 2^1023;
- the list: distances of 2^-1074 to 2^1023, and numbers far from 0 (a result
  below 2^-1022 is rounded twice, so it is held by the bits it has, not as the
  nearest);
- `FISHER`: 2^-1074 to 2^-1, and 1 less 2^-2 to 2^-53;
- `FISHERINV`: 2^-1074 to 2^1023.

A checksum holds only results that are the nearest double, so `STEYX` has a
table alone. The dense lane outside the tree runs the same routines over many
more. The driver puts the standard library's `exp` in `GEOMEAN`, and shows the
test fail on both targets.

## 4. The rules

Where nothing is said, an argument follows the rules of the 196: a single
argument is one value by implicit intersection, with arithmetic's coercion; the
first error in argument order is the result; a result that is not finite is
`#NUM!`, and one of 0 is never -0.

"As `SUM`" is `aggregate::numbers`, which `AVERAGE` uses. In an area only
numbers are taken [M]. A boolean or a text of a number written as an argument
counts [M], and any other text is `#VALUE!` [M]. An argument written empty is 0
[C; LO].

| Function | Cells | Rule |
|---|---|---|
| `AVEDEV`, `DEVSQ` | as `SUM` | no number: `#NUM!` [C, ASK 5; LO `#NUM!`, `#DIV/0!`] |
| `GEOMEAN`, `HARMEAN` | as `SUM` | a number at or below 0: `#NUM!` [M; LO 0 or `#VALUE!`]; no number: `#NUM!` [C; LO] |
| `SKEW` | as `SUM` | fewer than 3 numbers, or all equal: `#DIV/0!` [M] |
| `KURT` | as `SUM` | fewer than 4 numbers, or all equal: `#DIV/0!` [M] |
| `STDEVA`, `VARA` | as `AVERAGEA` | fewer than 2 values: `#DIV/0!` [C; LO] |
| `STDEVPA`, `VARPA` | as `AVERAGEA` | no value: `#DIV/0!` [C; LO] |
| `TRIMMEAN` | as `PERCENTILE` | below |
| `PERCENTRANK` | as `PERCENTILE` | below |
| `COVAR` | pairs | a second name of `COVARIANCE.P`: no pair `#DIV/0!` [M] |
| `PEARSON`, `RSQ`, `STEYX`, `FORECAST` | pairs | below |
| `STANDARDIZE` | three values | a deviation at or below 0: `#NUM!` [M; LO `#DIV/0!`, `#VALUE!`] |
| `FISHER` | one value | at or past -1 and 1: `#NUM!` [M; LO `#VALUE!`]; `TRUE` is 1, so `#NUM!` [C] |
| `FISHERINV` | one value | any number; `TRUE` is 1 [C; LO] |
| `SUMX2MY2`, `SUMX2PY2`, `SUMXMY2` | pairs | below |

- An error in any argument comes before a number at or below 0:
  `GEOMEAN(-1,1/0)` is `#DIV/0!` [C; LO].
- The pages of the four of `AVERAGEA` say both that a text in a reference counts
  as 0 and that it is ignored. The spec takes the first, as `AVERAGEA` does [LO].
- `HARMEAN` of numbers so small that 1 over one passes the doubles (below about
  5.6E-309) is `#NUM!` [C; LO `#VALUE!`].

### TRIMMEAN(array, percent)

- The percent is read first, then the array, as `PERCENTILE` does; an error in
  the array comes before a percent out of range [C; LO the reverse].
- A percent below 0, or from 1 up, is `#NUM!` [spec; ASK 6].
- The count dropped is the count of numbers times the percent, rounded down to
  an even number [M], half from each end. The product is read as its 15-digit
  decimal, as `INT` reads a number [C]: 100 numbers at 0.58 drop 58, though the
  double product is just below 58.
- No number is `#NUM!` [C; LO `#VALUE!`].

### PERCENTRANK(array, x, significance)

- `x` and the significance are read before the array [C].
- The significance is 3 when not given [M]. Its fraction is dropped [C; LO], and
  below 1 it is `#NUM!` [M]. Written empty it is 0, so `#NUM!` [C; LO an error].
- An `x` in the array: the count of numbers below it, over the count of all less
  one [M: 3/(3+6)]. The array's one number: 1 [C; LO].
- An `x` between two: the ranks of its neighbours, in proportion to its place
  [M: 5 between 4 and 8 gives 0.583]. The page works from the
  `PERCENTRANK` of each neighbour, so among equals below, the first counts: 1.5
  over 1, 1, 1, 2 is half of 3/3, 0.5. LO takes the last of the equals: ASK 9.
- An `x` outside: `#N/A` [C; LO `#VALUE!`]. No number: `#NUM!` [M]. A
  significance below 1 comes before both [C].
- The result is cut, not rounded, to the significance [M: 0.555 and 0.666; LO
  rounds, 0.556 and 0.667]. For an `x` in the array it is cut in whole numbers
  of 128 bits, so 29/50 to two digits is 0.58, where doubles give 0.57. For one
  between, the 15-digit decimal is cut [C]. From 16 digits up nothing is cut
  [C; LO `#NUM!` for 400].

### Pairs

`SLOPE`'s reader serves all eight. An error in either argument is the result,
the first by place. Different counts of cells are `#N/A` [M]; different shapes
of one count pair row by row [C; LO an error]. A pair with a text, a boolean or
an empty cell on either side is left out whole: the pages say that such values
are ignored, not that their partner is [C; LO counts them as 0 in some]. An
argument written empty is `#VALUE!`, as Excel gave for `SLOPE` [C for these].

| | No pair | Too few | No variance |
|---|---|---|---|
| `PEARSON` | `#N/A` [M] | one: `#DIV/0!` [C; LO] | either: `#DIV/0!` [C] |
| `RSQ` | `#N/A` [M] | one: `#DIV/0!` [M] | either: `#DIV/0!` [C] |
| `STEYX` | `#DIV/0!` [M] | one or two: `#DIV/0!` [M] | xs: `#DIV/0!` [C]; ys: 0 [C] |
| `FORECAST` | `#N/A` [M] | one: `#DIV/0!`, as no variance | xs: `#DIV/0!` [M]; ys: their value [C] |
| `COVAR` | `#DIV/0!` [M] | one: 0 [C; LO] | 0 |
| the three sums | 0 [C; LO; ASK 7] | - | - |

LO's answers for no variance were read only over three 0.1, where its own mean
rounds, so they say nothing of its rule; P3 has cases of whole numbers.

- `PEARSON` is therefore not a second name of `CORREL`: over no pair `CORREL`
  is `#DIV/0!` [M] and `PEARSON` `#N/A` [M]. All else is one function.
- `SLOPE`'s and `INTERCEPT`'s pages also state `#N/A` for no pair, and we give
  `#DIV/0!`. ASK 4.
- `FORECAST` reads its `x` first, as one value; its error comes before the
  areas' [C; LO]. Its value is `mean y + slope * (x - mean x)`.
- `RSQ` is not `PEARSON`'s rounded value squared: it is rounded once.
- `STEYX` is the page's formula; a difference below 0 by rounding is 0.
- `SUMX2MY2` and the others work out each pair's term in plain doubles; a square
  past the doubles is `#NUM!` [C; LO].

### Array places (`specs/0063` ruling I)

`TRIMMEAN`'s and `PERCENTRANK`'s first argument, `FORECAST`'s second and third,
and both of `COVAR`, `PEARSON`, `RSQ`, `STEYX` and the three sums. Arithmetic
over an area there (`PEARSON(A1:A5,2*B1:B5)`) is refused as `array_argument`.
The arguments of the functions read as `SUM` are not array places, as `SUM`'s
are not.

## 5. The code, and its readers (ruling D 6 of specs/0074)

`precise.rs` gains the list and the product. The one-list functions go in
`eval/statistics.rs`, the paired ones in `eval/numeric.rs`, the four of
`AVERAGEA` in `eval/aggregate.rs`; `FISHER` and `FISHERINV` go in
`eval/angles.rs`, as second names of `ATANH` and `TANH` with one rule each.

| Changed | Its readers | After |
|---|---|---|
| `FUNCTIONS` (196 to 219), `find` | `eval::call`; `reference_or_literal`; `graph`'s walk and `function_name`; `functions::known`; `calc-survey`'s `main.rs` and `compare/whole.rs` | 23 entries more; the array places above in `reference_or_literal`; 8 lines more a name in the tool |
| `known` | `recalc::classify` | a cell calling one of the 23 is evaluated, where it was kept as `other_function` |
| `aggregate::numbers`, `array`, `second`; `math::fifteen` | their present ones | unchanged; read by the new functions too |
| `numeric::pairs` | `SLOPE`, `INTERCEPT`, `CORREL`, `COVARIANCE.P` and `.S` | takes the two arguments, not all, for `FORECAST`; no value moves |
| `numeric::line`, `covariance` | the same five | with ASK 1, last digits move, and section 2's cases |
| `aggregate::Tally` | `over` (`SUM`, `AVERAGE`, `MIN`, `MAX`, `PRODUCT`, the four of spread, `SUBTOTAL`), `over_a` | with ASK 1, the four of spread leave it for the list; the rest unchanged |
| `precise::atanh`, `tanh` | `ATANH`, `TANH` | unchanged |

P2's first code commit holds ruling J 2's comments alone. `recalc.rs` and
`graph.rs` do not change, nor do the 23 refusal classes. The documents' figures
stay until part 4.

With ASK 1, `VAR` and its like keep the numbers they read, 24 bytes each, where
they kept none. The trial read two lists of a million numbers from a
text file and worked out nine functions over them in 0.3 s.

## 6. The tests

The evaluator, on both targets:

- `the_list_gives_the_nearest_double`, `geomean_gives_the_nearest_double`, and
  `the_statistics_give_one_checksum` (section 3);
- `equal_numbers_have_no_spread`, over 0.1 three times, for each of `DEVSQ`,
  `AVEDEV`, `SKEW`, `KURT`, `PEARSON`, `RSQ`, `STEYX`, `FORECAST`;
- `fisher_is_atanh_and_fisherinv_is_tanh`, bit for bit, and `FISHER`'s domain at
  -1 and 1 and one double inside;
- `p2_numbers_are_taken_as_sum_takes_them`, `p2_values_are_taken_as_averagea`,
  `geomean_and_harmean_refuse_0_and_below`;
- `skew_and_kurt_at_their_least_counts`, `stdeva_and_its_three_at_theirs`;
- `trimmean_drops_an_even_count`, `trimmean_percent_limits`;
- `percentrank_in_between_and_outside`, `percentrank_cuts_its_digits`;
- `pearson_and_correl_part_over_no_pair`, `p2_pairs_too_few_and_no_variance`,
  `forecast_reads_x_first`, `the_three_sums_over_pairs`;
- `standardize_limits`, `p2_array_places`, `p2_argument_counts_written_here`,
  `p2_first_error_in_argument_order`.

`recalculate` (`specs/0074` ruling F 4): `p2_each_of_the_23_is_computed_and_written`
and `p2_each_argument_feeds_its_call`, an edit in every argument and in a cell
inside an area.

What shows that older functions do not move: the present tests of the
aggregates, `SLOPE`, `CORREL` and the covariances; the corpus counts; and the
older case files `0068`, `0069`, `0070` and `0074` at 39461a2 and at the code
commit. With ASK 1 the cases that move in a last digit are listed one by one,
and those Excel has answered are read against its answer.

The driver changes each rule in a copy and shows the named test fail on both
targets (rulings K 3 and O 3): each limit of the tables above; each array place;
the even count and the two 15-digit readings; the cut against a rounding; the
order of errors; the first number not taken away, the power of 2 left out, the
mean's second double left out; one step of `GEOMEAN`'s scaling; `STEYX`'s floor
at 0; every argument count up and down.

Ruling J 5: no branch or term is taken out for want of a test. The stop report
lists every branch of the new code with the test or row that holds it, or its
reason, before the first dry run is read. The independent check is briefed with
the directories it may read (ruling J 4).

## 7. For P3

Differences from LO to expect: `#VALUE!` or `#DIV/0!` where the rules give
`#NUM!` or `#N/A`; booleans and number texts written in `AVEDEV` and `GEOMEAN`,
which LO refuses; `GEOMEAN` with a 0; `PERCENTRANK`'s last digit and its equal
neighbours; equal numbers
that do not sum exactly; and pairs with a text or an empty cell. LO writes 15
digits, so the last ones rest on section 3's tests until Excel's file.

## 8. ASKs

1. The two faults of section 2. I propose that P2 mends them: `VAR`, `VARP`,
   `STDEV`, `STDEVP`, their `SUBTOTAL` forms, `SLOPE`, `INTERCEPT`, `CORREL` and
   the two covariances move to the list, in a code commit of their own before
   the 23. Published values change: in the last digits, more for numbers far
   from 0, and the three cases of the second table. The other way is to leave
   them to part 3; then `STDEVA` and `STDEV` of the same numbers can differ.
2. The nearest double as the aim for these functions, though Excel may work in
   plain doubles and so differ in the last digits. Accepted, as in P1?
3. `STEYX` as computed gives more right digits than the page's formula in plain
   doubles, so near a perfect line Excel may show other digits. Accepted, with a
   case for Excel?
4. `SLOPE` and `INTERCEPT` over no pair: their pages say `#N/A`, we give
   `#DIV/0!`. Change it in P2, or only ask Excel in part 4? I propose to ask.
5. `AVEDEV` and `DEVSQ` of no number: `#NUM!`, as `MEDIAN`. Their pages are
   silent. Accepted as a choice?
6. `TRIMMEAN` at a percent of exactly 1. The page refuses only above 1; the spec
   refuses 1 too, and so does LO. I propose the spec, with a case for Excel.
7. The three sums over no pair: 0. The pages are silent. Accepted as a choice?
8. The 15-digit decimal in `TRIMMEAN`'s count and in `PERCENTRANK`'s cut
   between two numbers. Accepted as a choice?
9. `PERCENTRANK` between two numbers: from the `PERCENTRANK` of each, as the
   page's example works, where LO takes the last of equal numbers below (0.278
   for 1.5 in the page's list, where the page's way gives 0.166). And an `x`
   outside is `#N/A`, which the page does not state. Accepted as choices?
