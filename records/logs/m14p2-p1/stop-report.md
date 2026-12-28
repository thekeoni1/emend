# M14 part 2 P1: the stop report after the dry run (specs/0075, ruling A)

The dry run is not clean: 231 checks as expected, 1 not, 0 findings, exit 1.
The one is a gap in a test, not a wrong result: with the check for a count of 1
taken out, no test failed. A fix of two test lines is tried in a copy and not
committed (ASK 1). Nothing is pushed.

## The commits, on 45a19d2

- d36eef0: a panic is a failure in the test of the 31's counts.
- b71577d: the 24 functions and their tests.
- 6216500: four checks taken out that changed no result; six ATAN2 values more.

## The run

`<phase>/dry1/run.log`, 3574 lines, sha256
d4b72a7d1ab43482ed05874055d8ec05237172d68cfc476103005632547d906e,
05:46:27Z to 06:00:43Z on 2026-12-28. Driver `<phase>/scripts/m14p2-p1-run.sh`, sha256
1525abe37cd964b45f1e6e0cb65ff2cac4fee937f59f237ab25a5ffb89cc4591.

- The gate's nine steps pass, privacy included. emend-calc depends on emend alone.
- Both targets: emend-calc 454, calc-survey 150, ref-survey 31. Core budget 420120, unchanged.
- The 39, on copies: the output is the base byte for byte but for 446 lines, each 0
  or unproven (55 functions x 8, 6 of a class). No line moved. The manifest holds before and after.
- 0068, 0069, 0070, 0074: every value is the one of 39461a2.
- 42 rules changed in a copy (one of them on both targets) and the 24 counts moved
  four ways: 46 of 47 runs fail the named test.

## The one that is not as expected (log line 2374)

Row 29, the check `k == 1.0` in `choices`. Without it, `COMBIN(1E305,1)` and
`PERMUT(1E305,1)` are #NUM!, where the code gives 1E+305: a factor from 2^996
leaves no number in the pair. The tests stop at 1E300, below 2^996.6. My slip: the row
failed as it should before 6216500, which took out the check for 2^520; after
that commit I tried again only some of the rows.
`<phase>/fix-1.diff` adds the two cases. In a copy: 454 pass on both targets, and
without the check the named test fails.

## Ruling A, by item

- 1, the claim: the 13 routines equal 504 reference values and 13 checksums of
  10000 inputs each, on both targets. Std's sinh put in fails the checksum on both.
- 5, how GCD and LCM refuse a boolean written: `divisors` in `eval/whole.rs` puts
  #VALUE! in the place of a written boolean before `aggregate::numbers`, the reader
  shared with SUMSQ, reads the arguments. That reader is unchanged, and passes over a
  boolean in an area; a reference to one cell is an area to it. Tests:
  `p1_booleans_in_the_four`, `gcd_and_lcm_numbers_areas_and_limits`.
- 9, the reference tool: Python 3.14.4, its decimal module (libmpdec 2.5.1) at 90
  digits and its whole numbers. The run made both tables again: equal.
- 10: the modules are `eval/angles.rs` (16), `eval/whole.rs` (8), `eval/precise.rs`.
- 11, sizes on i686 musl, bytes, recalculate not linked / linked:

| | not linked | linked |
|---|---|---|
| the 24, over 39461a2 | 15744 | 14368 |
| of it, the 128-bit steps | 2564 | 2596 |
| own routines against std's in their place | -3246 | -3326 |

  No 128-bit division or remainder is linked. Three conversions are: __fixunsdfti,
  __floattidf, __floatuntidf.

## The tests

- `eval::angles::tests`: the_angles_and_their_limits, atan2_takes_x_first_over_the_quadrants_and_axes,
  the_hyperbolic_and_their_limits, degrees_radians_and_sqrtpi, a_result_of_0_is_never_minus_0,
  each_kind_of_value_is_read_as_arithmetic_reads_it.
- `eval::precise::tests`: the_precise_routines_give_the_nearest_double,
  the_precise_routines_give_one_checksum, past_the_doubles_is_infinite.
- `eval::whole::tests`: even_and_odd_go_away_from_0, factorials_combin_and_permut_are_the_nearest_double,
  fact_combin_and_permut_and_their_limits, quotient_drops_the_fraction, gcd_and_lcm_numbers_areas_and_limits,
  p1_booleans_in_the_four, p1_first_error_in_argument_order, an_argument_is_no_array_place.
- `eval::functions::tests::p1_argument_counts_written_here`;
  `recalc::tests`: p1_each_of_the_24_is_computed_and_written, p1_each_argument_feeds_its_call.

## The readers of what changed

| Changed | Readers | After |
|---|---|---|
| `FUNCTIONS` (172 to 196), `find` | eval::call, reference_or_literal, graph's walk and function_name, known, calc-survey | 24 entries more; 8 lines a name more in the tool |
| `known` | recalc::classify | a cell calling one of the 24 is computed, no longer kept |
| `math::one_value_each`, taken out of `math::apply` | math::apply, angles, whole | the older functions of math.rs read as before; held by eval::math::tests, unchanged |
| `math::fifteen`, now visible to the new module | the older readers, whole | unchanged |
| `aggregate::numbers` | the aggregates, SUMSQ, GCD, LCM | unchanged |

## Departures from the design note

1. `math.rs` does not keep its reader to itself: it is a shared function now (above).
2. Two modules, angles and whole, where the note had one.
3. 6216500 takes out FACT above 170, SQRTPI below 0, a count of 0, two factors from
   2^520: a later step gives the same result, held by the tests.

## What no test holds

- The 128-bit steps. Without them the pairs alone gave the nearest double for all
  349634 values compared: COMBIN to n = 1100, PERMUT to n = 400. With a wrong
  division 285194 are off, so the comparison does see faults.
- The part of the range check that stops at a factor from 2^996. Without it the
  result should still be #NUM!, but the loop would run on.

## ASK

1. The word to commit `fix-1.diff` and to run the driver again with that fix named.
2. Keep the 128-bit steps, or take them out? I recommend out: 2564 bytes and a
   hand-written division for no difference seen. Not proven for every n; ruling A
   was given on a note that has them, so they stay until you rule.
