# M14 part 2 P1: the design note (specs/0075)

Written at dcaa102. No code in the tree, no corpus run. The 24 functions of
mathematics.

In short: the standard library's `sin`, `asin`, `sinh` and the rest can give
different last digits on the two targets, so I propose routines of our own,
made of `+ - * /` and square root, which gave the same bits on both in a trial.
`EXP`, `LN`, `LOG`, `LOG10`, `POWER` and `^` have the same fault in 0.4.0.
No new refusal class. The graph and the core do not change. Eight ASKs are at
the end.

[M] marks a rule Microsoft's page of the function states; the 24 pages, read
2026-12-28 and titled "<NAME> function", are saved under `note-probe/pages/`.
[C] marks a choice: a tagged case in P3, then part 4's Excel check. [X] marks
what Excel gave for another function. "LO" is what the pinned LibreOffice image
gave for one of 160 fictional cases (`note-probe/cases.tsv`, `lo-read.txt`).

## 1. The corpus

None of the 24, nor of P2's 23, is called by a formula cell of the 39
workbooks. `records/calc-survey-2026-12-12-674f51a.md` counts the 5665 calls by
name: 41 names of the standard's list, none of the 47, and 207 calls of names
outside that list, which holds all 47. The corpus manifest is unchanged since
2026-11-05. The survey does not count the formulas of defined names, so a call
there would be news to P1's corpus run.

So no corpus count can move for a call of the 47. `--whole` prints 24 times 8
lines more, each 0 or `unproven`, as it did for P3 of part 1.

## 2. The same double on both targets

### What the standard library gives

`f64::sin` and its like call the target's C library: glibc on the host, musl on
i686. I ran 100000 generated inputs of each routine on both
(`math-probe/src/main.rs`):

| Routine | Results that differ | Most units in the last place |
|---|---|---|
| `sin`, `cos`, `tan`, to 10 | 1029, 856, 1460 | 1 |
| `asin`, `acos`, `atan`, `atan2` | 146, 53, 79, 98 | 1 |
| `sinh`, `cosh`, `tanh` | 11880, 1180, 17572 | 2, 1, 3 |
| `asinh`, `acosh`, `atanh` | 12444, 10439, 7099 | 1 |
| `exp`, `ln`, `log2`, `powf` | 75, 36, 40, 88 | 1 |
| `log10` | 7181 | 2 |
| `ln_1p`, `exp_m1` | 6506, 8903 | 1 |
| `sqrt`; a number printed to 15 digits and read back | 0, 0 | 0 |

`powf` was run with the power 2.7; with 360 it gave 84. The host's digits
belong to its glibc (2.43 here), so another version may give others.

### The five the spec asks about

`EXP`, `LN`, `LOG`, `LOG10` and `POWER`, with the operator `^`, call these
routines, so they can differ between the targets in the last digits, and do so
in the published 0.4.0. The financial functions use `ln_1p`, `exp_m1`, `exp`,
`ln` and `powf` too. The present tests pass on both targets, since they
read few inputs. ASK 2.

### What I propose for the twelve

A module of the crate, `eval/precise.rs`, that holds a number as the sum of two
doubles (about 32 digits) and uses `+ - * /`, square root, rounding to a whole
number and the bits of a double. IEEE 754 fixes the result of each, and both
targets compute them in SSE2 doubles, so the results cannot differ. No crate is
added, no `unsafe`, and nothing is copied: the series are the textbook ones and
the constants are computed.

- `SIN`, `COS`, `TAN`: the angle less a multiple of pi/2 (pi/2 held in three
  doubles), then the series.
- `ATAN`, `ATAN2`, `ASIN`, `ACOS`: a first angle in doubles, corrected once by
  its sine and cosine; the last two as the angle of a point.
- `SINH`, `COSH`, `TANH`: from the exponential; near 0 by their series.
- `ASINH`, `ACOSH`, `ATANH`: from the logarithm; near 0 by their series.

A trial outside the tree (`math-probe/src/dd.rs`), over the same generated
inputs:

| | Own routines | Standard library |
|---|---|---|
| Host against i686, 100000 of each | every bit equal | as above |
| Not the nearest double, of 2000 of each, against 60-digit values, on each target | 0 | `sinh` 512 on the host, 484 on i686; `cosh` 452, 451; `atanh` 704, 700; the rest 0 to 365 |
| One call | 0.9 to 1.9 microseconds | not measured |
| Size added to a small i686 program | 8304 bytes | 14418 bytes |

The trial covers `ATAN2` by ten points only, and ordinary ranges: the code's
tests add the edges (near 0, near 1, near 2^27, the largest results).

The nearest double is also the best guess at Excel's digits, which part 4 reads.

### How a test shows it

- A table written in the test: inputs and results as bits, the results from
  60-digit values and not from the code. It runs on both targets.
- One checksum a routine, over 10000 generated inputs, written in the test. It
  fails on a target that gives one other bit.
- The driver puts the standard library's `sinh` in its place, and shows the
  test fail on both targets.

## 3. The rules

Where nothing is said, an argument follows the rules of the 172: one value by
implicit intersection, arithmetic's coercion (a text that reads as a number is
one, an empty cell is 0), the first error in argument order as the result. A
result that is not finite is `#NUM!`, and one of 0 is never -0.

"Whole part" below is `TRUNC`'s: of the 15-digit decimal, toward 0, so
`FACT(3-2^-51)` is 6 [C; LO]. A number that is already whole is kept as it is.

| Function | Rule |
|---|---|
| `SIN`, `COS`, `TAN` | `#NUM!` from 2^27 (134217728) up, in size [C, ASK 7; LO computes] |
| `ASIN`, `ACOS` | -1 to 1 [M]; else `#NUM!` [spec] |
| `ATAN` | any number |
| `ATAN2(x, y)` | x first [M]; above -pi, up to pi [M]; `ATAN2(0,0)` is `#DIV/0!` [M; LO 0]. A y of -0 is 0, so `ATAN2(-1,0)` is pi |
| `SINH`, `COSH` | any number; past the doubles `#NUM!` |
| `TANH`, `ASINH` | any number [M] |
| `ACOSH` | from 1 [M]; below, `#NUM!` [spec; LO `#VALUE!`] |
| `ATANH` | between -1 and 1, both excluded [M]; else `#NUM!` [spec; LO `#VALUE!`] |
| `DEGREES`, `RADIANS` | the number times 180/pi, or times pi/180, the factor one double [C for the last digits] |
| `EVEN`, `ODD` | away from 0 to the next even or odd whole number; one already so is kept [M] |
| `FACT` | the whole part; below 0 `#NUM!`; `FACT(0)` is 1 [M]; from 171 `#NUM!` |
| `COMBIN` | whole parts; a number or count below 0, or a count above the number, `#NUM!` [M] |
| `PERMUT` | whole parts; a count below 0 or above the number `#NUM!` [M]; a number of 0: ASK 3 |
| `QUOTIENT` | the quotient's whole part [M]; a divisor of 0 `#DIV/0!` [spec; LO `#VALUE!`] |
| `GCD`, `LCM` | below |
| `SQRTPI` | below 0 `#NUM!` [M]; else the root of the double product with pi |

Choices inside these:

- `EVEN` and `ODD` read the 15-digit decimal of a number that is not whole, as
  `INT` and `CEILING` do: `EVEN(2.0000000000000004)` is 2 [C; LO]. `EVEN(0)` is
  0 and `ODD(0)` 1 [C; LO]. From 2^53 every double is even, so `ODD` gives the
  number back [C; LO]. `EVEN(TRUE)` is 2 [C; LO].
- `QUOTIENT(0.3,0.1)` is 3 and `QUOTIENT(6.05,0.55)` 11, though the double
  quotients are just below [C; LO]. `MROUND` was found to read the plain
  quotient in Excel, so this is a real question.
- The whole part is taken before the range is judged, so `FACT(-0.5)` is 1 and
  `COMBIN(5,-0.5)` 1 [C; LO an error]. It is `QUARTILE`'s open question again
  (`specs/0074` ruling R 1). ASK 6.
- `COMBIN` and `PERMUT` take a number of any size [C; LO]. No page states a
  largest.

### Exact whole numbers

`FACT`, `COMBIN` and `PERMUT` multiply in whole numbers of 128 bits while they
hold the product, then go on in the pair of doubles, scaled so that nothing
passes the largest double on the way. Every step of `COMBIN` is itself a whole
number, so the division is exact. A result below 2^127 is then the double
nearest the true one, exact where a double can hold it. Above, I expect the
nearest one too; the test holds all 171 factorials to it, by values made with
whole numbers of any size. A plain product of doubles misses the nearest for
118 of the 171, from `FACT(28)` on.

No call is long: `COMBIN` takes the smaller of the count and the rest, and each
step at least doubles the product; `PERMUT`'s product is at least the count's
factorial. So a result past the doubles is found within about 1030 steps and
171 steps.

### GCD and LCM

- 1 to 255 arguments, areas too; whole parts [M].
- The numbers are taken as `SUMSQ` takes them, by its reader: an area's texts,
  booleans and empty cells are passed over [C; LO, but it takes the boolean]; a
  text written that is no number is `#VALUE!` [M]. ASK 5.
- A number below 0 is `#NUM!` [M], and so is one from 2^53 up ([M] for `GCD`;
  [C] for `LCM`), both found after every argument's own error [C].
- `GCD` of 0 and n is n [M]; of zeros or of no number, 0 [C; LO].
- `LCM` is computed pair by pair in 128 bits; from 2^53 up the result is
  `#NUM!` [M; LO computes]. With a 0 among the numbers it is 0 [C; LO], whatever
  the others. Of no number it is 0 [C; LO 1].

### Booleans

`QUOTIENT`, `GCD`, `LCM` and `SQRTPI` come, as I know it, from the add-in that
also held `ISEVEN`, `ISODD`, `MROUND`, `WEEKNUM`, `WORKDAY` and `YEARFRAC`; I
have no page that says so. Excel gave `#VALUE!` for a boolean in all six [X:
iseven-10, isodd-10, mround-2, weeknum-13, workday-5, yearfrac-13 and their
like]. I propose `#VALUE!` for one written, or in a cell read as one value, in
the four [C; LO takes 1]. The other 20 read 1 or 0. ASK 4.

## 4. The code, and its readers (ruling D 6 of specs/0074)

The older sixteen's module, `eval/math.rs`, keeps its reader of arguments. The
24 go in a new `eval/math2.rs`, on `precise.rs`.

| Changed | Its readers | After |
|---|---|---|
| `FUNCTIONS` (172 to 196), `find` | `eval::call`; `reference_or_literal`; `graph`'s walk and `function_name`; `functions::known`; `calc-survey`'s `main.rs` 1204 and `compare/whole.rs` | 24 entries more; plain functions to each; 8 lines more a name in the tool |
| `known` | `recalc::classify` | a cell calling one of the 24 is evaluated, where it was kept as `other_function` |
| `math::fifteen` | `INT`, `CEILING`, `FLOOR`, the two `.MATH` | unchanged; read by the new module too |
| `aggregate::numbers` | the aggregates, `SUMSQ` | unchanged; `GCD` and `LCM` too |
| the test of the 31's counts | itself | a panic is a failure (`specs/0074` ruling R 4), in the first code commit |

No argument of the 24 is an array place: as in `SUMSQ`, `GCD(A1:A3*2)` reads one
cell by implicit intersection. A function table's test counts 172 and becomes
196. The documents' figures stay until part 4. `recalc.rs` and `graph.rs` do not
change, nor do the 23 classes.

## 5. The tests

The evaluator, on both targets, in the new modules' tests:

- `the_precise_routines_give_the_nearest_double` and
  `the_precise_routines_give_one_checksum` (section 2);
- `the_angles_and_their_limits`, `the_hyperbolic_and_their_limits`: each domain
  at its edge and one double past it, `ATAN2`'s quadrants and axes;
- `even_and_odd_go_away_from_0`, `quotient_drops_the_fraction`,
  `degrees_radians_and_sqrtpi`;
- `factorials_are_the_nearest_double`, `combin_and_permut_exact_and_limits`;
- `gcd_and_lcm_numbers_areas_and_limits`;
- `p1_booleans_in_the_four`, `p1_argument_counts_written_here`;
- `p1_first_error_in_argument_order`, for the functions of more than one
  argument.

`recalculate` (`specs/0074` ruling F 4), in `recalc/tests.rs`:
`p1_each_of_the_24_is_computed_and_written`, and
`p1_each_argument_feeds_its_call`, an edit in every argument, a cell inside an
area of `GCD` and `LCM` included.

What shows that older functions do not move: the four older case files at
39461a2 and at the code commit; the corpus counts; and the present tests of
`INT`, `CEILING`, `FLOOR` and `SUMSQ`.

The driver changes each rule in a copy and shows the named test fail (rulings
K 3 and O 3): each domain check, the 2^27 limit, `ATAN2(0,0)`, the whole part
before the range, the 2^53 limits, the 0 in `LCM`, the four booleans, `EVEN`'s
and `QUOTIENT`'s 15 digits, the steps in 128 bits, one series cut short, and
every argument count up and down.

## 6. For P3

Differences from LO to expect: `#VALUE!` where the rules give `#NUM!` or
`#DIV/0!`; angles from 2^27; `ATAN2(0,0)`; numbers just below 0 in `FACT`,
`COMBIN` and `GCD`; `LCM` from 2^53 and of no number; booleans in the four. LO
writes 15 digits, so its values cannot test the last digits of the twelve: the
tests against 60-digit values do, and Excel's file, which holds 17.

## 7. ASKs

1. Our own routines for the twelve, in place of the standard library's.
   Accepted?
2. `EXP`, `LN`, `LOG`, `LOG10`, `POWER` with `^`, and the financial functions
   keep the standard library's in P1. I propose that part 3 moves them, as one
   of the limits it fixes: rare last digits of a published version would change,
   and Excel's answers held for them must be read again. Or in P1, or not at
   all?
3. `PERMUT(0,0)`. The page gives `#NUM!` for a number "<= 0"; the spec says
   below 0, and LO gives 1. I propose the page, so `#NUM!`, with a case for
   Excel.
4. A boolean in `QUOTIENT`, `GCD`, `LCM` and `SQRTPI`: `#VALUE!`. Accepted?
5. A text or a boolean in an area of `GCD` or `LCM` is passed over, where the
   page says that a nonnumeric argument is `#VALUE!`. Accepted as a choice?
6. The whole part before the range, so `FACT(-0.5)` is 1. Accepted, as in
   `QUARTILE`?
7. The limit 2^27: the pages of `SIN`, `COS` and `TAN` do not state it. Those of
   `COT`, `SEC` and `CSC` do ("must be less than 2^27", saved with the others),
   and third parties report it for `SIN` in Excel. Accepted as a choice?
8. The 15-digit decimal in `EVEN`, `ODD`, `QUOTIENT` and every whole part.
   Accepted as a choice?
