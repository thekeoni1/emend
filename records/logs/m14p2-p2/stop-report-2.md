# M14 part 2 P2: the stop report after the dry run (specs/0075, rulings K and L)

The dry run is clean: 664 checks as expected, 0 not, 0 findings, exit 0. One gap
is in the tests, found while it ran: two terms that turn -0 into 0 have no test.
The code is right; the test is written, tried and not committed (ASK 1).
Nothing is pushed.

## The commits, on ad69a36

- bf26eef, 967b482: rulings K and L, at planning's hashes.
- 24f7331: the comments of ruling J 2.
- ec8b926: the two faults of 0.4.0 (K 1, L 2, L 6, L 7).
- d85c312: the 23 functions and their tests. I amended it once before any run (it was
  86c31c0), to state a third limit in the docs of `List`.

## The runs, both at d85c312

Driver `<phase>/scripts/m14p2-p2-run.sh`, sha256
d9f0bd51fcf04becb176a566ec4342c1c3437782efe0314920e7adcac1bedcd7.

- The rows alone, `<phase>/rows1/run.log`, 3784 lines, sha256
  8a8774a9ac24e4d6ae77c2b87620dab613f6b71badd685c3f2ed02a3a15d1e9e: 475 as expected, 0 not.
- The dry run, `<phase>/dry1/run.log`, 6315 lines, sha256
  d0e6633a8bbaa52735246acbfa2ecc47e6fd8c30e2baa0f6b9c820ce8c6293a7,
  16:43:04Z to 17:01:17Z on 2026-12-28.
- Between them I tried the lanes older, size and reference (no corpus) in a copy of the
  driver, `<phase>/trial1`. My limit of ten minutes stopped that copy in its privacy lane;
  the three had ended, with every check as expected.

What the dry run shows:

- The gate: nine PASS. Both targets: emend-calc 495, calc-survey 150, ref-survey 31.
  Core budget 420120. emend-calc depends on emend alone.
- The 39, on copies: no count changed but 630 new lines, each 0 or unproven (78
  functions x 8, 6 of a class). So no line moved, and no count of agreement fell. The
  manifest holds before and after.
- 114 rules changed in a copy, each on both targets, and the 23 counts moved four ways:
  232 changes, each fails the named test.

## K 1 and L: the fix

- The older case files, 1251 lines, 39461a2 against d85c312. Two values move, both of
  0074, both accepted in L 4; Excel has answered neither:
  covariance-p-9 from -1.3333333333333337 to -1.3333333333333333;
  covariance-s-6 from -2.0000000000000004 to -2.0.
- Excel's 44 answers for the functions of the fix: 41 equal at 39461a2, 41 at d85c312.
  The three others are L 5's: stdev-4, var-4, correl-1, with one value at both commits.
  intercept-2 is 0.19999999999999996, held by name.
- Tests: a_spread_of_numbers_far_from_0_keeps_its_digits (the four and SUBTOTAL 7, 8, 10, 11,
  107, 108, 110, 111), a_deviation_ends_where_its_variance_does (L 6),
  correl_of_very_large_and_very_small_numbers, equal_xs_that_do_not_sum_exactly_are_div0,
  intercept_2_and_its_like_are_excels_recorded_answers, pairs_too_far_apart_are_num;
  in recalculate, the_two_faults_of_0_4_0_are_mended_in_recalculate.
- Memory, by the types and not measured: `VAR` and its like keep 24 bytes a number, 8 as read
  and 16 as a pair, where 0.4.0 kept none. The list as read can have up to twice its room
  while it grows. The functions of pairs hold 64 bytes a pair (16 as read, 16 as two lists,
  32 as pairs of doubles), where the pairs as read were kept already.
- The largest list a test holds: 1048576 numbers, every row of a column
  (a_spread_over_a_column_of_every_row), on both targets.

## K 2: the aim, and what is claimed

- The same bits on both targets: 538 reference values and 18 checksums, by Python
  3.14.4 (fractions; decimal, libmpdec 2.5.1, 90 digits), made again by the run.
- Five fresh sets of lists, 629400 results of the fifteen functions of a list: 0 wrong. 20 are
  not the nearest double, each by a limit the module states: 1 halfway between two doubles,
  19 a mean or a line's value below 2^-968. Without the mean's second double, 10089 are wrong.
- The third limit: products or cubes that cancel to below about 10^-15 of their size lose last digits.
- `HARMEAN`, `STANDARDIZE`, `PERCENTRANK` and the three sums are in plain doubles, as the
  note has them: `HARMEAN(4,7,2)` is 3.3600000000000003, where the nearest is 3.36.

## K 11: PERCENTRANK's cut

No 128-bit number is written, and no 128-bit division, remainder or conversion is linked. The
cut is a long division in 64 bits, one digit a step. percentrank_cuts_its_digits fails
without it, on 29 over 50 to two places (row 92). Between two numbers the 15-digit
decimal is cut, as the note says, so at 15 places 1/6 reads 0.166666666666667.

## K 3: STEYX of points on a line

It is not always 0. Of 2604 lines through three small whole numbers, 105 give a rounding
rest, the largest 7.1E-15, and the others 0. The module says so. It belongs to the case
for Excel near a perfect line.

## Sizes on i686 musl, bytes

| | recalculate not linked | linked |
|---|---|---|
| the fix, over P1 | 2424 | 3228 |
| the 23, over the fix | 14876 | 12216 |
| P1 and P2 together, over 39461a2 | 30048 | 26784 |

## Every branch: held by a row

Each row names the test that fails without it, on both targets.

| Row | Branch or term | Test |
|---|---|---|
| 1 | the first number taken away | `numeric`: equal_xs_that_do_not_sum_exactly_are_div0 |
| 2 | the power of 2 of the widest distance | `numeric`: correl_of_very_large_and_very_small_numbers |
| 3 | two steps down to the list | `precise`: the_statistics_give_one_checksum |
| 4 | the second double of the mean | `precise`: the_list_gives_the_nearest_double |
| 5 | equal numbers | `numeric`: equal_xs_that_do_not_sum_exactly_are_div0 |
| 6 | the first number of a mean | `precise`: the_list_gives_the_nearest_double |
| 7 | a variance of 0 in a deviation | `aggregate`: a_deviation_ends_where_its_variance_does |
| 8 | an infinite variance in a deviation | `aggregate`: a_deviation_ends_where_its_variance_does |
| 9 | a deviation's own rounding | `precise`: the_list_gives_the_nearest_double |
| 10 | the size of a distance in AVEDEV | `precise`: the_list_gives_the_nearest_double |
| 11 | SKEW's n | `precise`: the_list_gives_the_nearest_double |
| 12 | SKEW's second double of the deviation | `precise`: the_list_gives_the_nearest_double |
| 13 | KURT's n + 1 | `precise`: the_list_gives_the_nearest_double |
| 14 | KURT's last term | `precise`: the_list_gives_the_nearest_double |
| 15 | SLOPE by the power of 2 of both lists | `precise`: the_statistics_give_one_checksum |
| 16 | a covariance by the power of 2 of both lists | `precise`: the_statistics_give_one_checksum |
| 17 | RSQ rounded once | `precise`: the_list_gives_the_nearest_double |
| 18 | STEYX's count less 2 | `numeric`: steyx_at_three_pairs_and_on_a_line |
| 19 | STEYX's power of 2 | `precise`: the_list_gives_the_nearest_double |
| 20 | a root of 0 or below | `numeric`: steyx_at_three_pairs_and_on_a_line |
| 21 | FORECAST's distance from the mean of the xs | `precise`: the_list_gives_the_nearest_double |
| 22 | FORECAST's exact distance | `precise`: the_statistics_give_one_checksum |
| 23 | FORECAST's two steps down | `precise`: the_statistics_give_one_checksum |
| 24 | a subnormal number in GEOMEAN | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 25 | GEOMEAN's step back below 2 | `precise`: a_geometric_mean_gives_equal_numbers_back |
| 26 | GEOMEAN's rest of the power of 2 | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 27 | GEOMEAN's second double of the logarithm | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 28 | TRIMMEAN's mean by pairs | `statistics`: trimmean_is_the_double_nearest_the_mean |
| 29 | the numbers kept for a spread | `aggregate`: a_spread_of_numbers_far_from_0_keeps_its_digits |
| 30 | STDEVA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 31 | STDEVA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 32 | STDEVPA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 33 | STDEVPA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 34 | VARA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 35 | VARA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 36 | VARPA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 37 | VARPA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 38 | a sample of one | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 39 | a population of none | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 40 | SUBTOTAL 7 and 10 over one less | `aggregate`: a_spread_of_numbers_far_from_0_keeps_its_digits |
| 41 | PEARSON over no pair | `numeric`: pearson_and_correl_part_over_no_pair_alone |
| 42 | RSQ over no pair | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 43 | CORREL over no pair | `numeric`: pearson_and_correl_part_over_no_pair_alone |
| 44 | STEYX over two pairs | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 45 | STEYX at three pairs | `numeric`: steyx_at_three_pairs_and_on_a_line |
| 46 | PEARSON's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 47 | RSQ's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 48 | STEYX's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 49 | INTERCEPT's last step in plain doubles | `numeric`: intercept_2_and_its_like_are_excels_recorded_answers |
| 50 | pairs too wide | `numeric`: p2_pairs_past_the_doubles_are_num |
| 51 | FORECAST's x read first | `numeric`: forecast_reads_x_first_and_its_limits |
| 52 | FORECAST over no pair | `numeric`: forecast_reads_x_first_and_its_limits |
| 53 | FORECAST's equal xs | `numeric`: forecast_reads_x_first_and_its_limits |
| 54 | FORECAST's pairs too wide | `numeric`: p2_pairs_past_the_doubles_are_num |
| 55 | which list of SUMX2MY2 is first | `numeric`: p2_the_pairs_of_the_pages |
| 56 | SUMX2MY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 57 | SUMX2PY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 58 | SUMXMY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 59 | a square past the doubles | `numeric`: p2_pairs_past_the_doubles_are_num |
| 60 | SKEW of two | `statistics`: skew_and_kurt_at_their_least_counts |
| 61 | SKEW of three | `statistics`: skew_and_kurt_at_their_least_counts |
| 62 | KURT of three | `statistics`: skew_and_kurt_at_their_least_counts |
| 63 | KURT of four | `statistics`: skew_and_kurt_at_their_least_counts |
| 64 | the error of no number in AVEDEV and DEVSQ | `statistics`: p2_numbers_are_taken_as_sum_takes_them |
| 65 | the error of too few in SKEW and KURT | `statistics`: skew_and_kurt_at_their_least_counts |
| 66 | SKEW and KURT of equal numbers | `statistics`: p2_equal_numbers_have_no_spread |
| 67 | AVEDEV and DEVSQ of equal numbers | `statistics`: p2_equal_numbers_have_no_spread |
| 68 | one list too wide | `statistics`: p2_past_the_doubles_is_num |
| 69 | a number of 0 in GEOMEAN and HARMEAN | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 70 | a number below 0 in GEOMEAN and HARMEAN | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 71 | an error before a number below 0 | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 72 | GEOMEAN and HARMEAN of no number | `statistics`: p2_numbers_are_taken_as_sum_takes_them |
| 73 | 1 over a number past the doubles | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 74 | TRIMMEAN over no number | `statistics`: trimmean_percent_limits |
| 75 | a percent of 1 | `statistics`: trimmean_percent_limits |
| 76 | a percent below 0 | `statistics`: trimmean_percent_limits |
| 77 | the order of the numbers in TRIMMEAN | `statistics`: trimmean_drops_an_even_count |
| 78 | TRIMMEAN's 15-digit count | `statistics`: trimmean_drops_an_even_count |
| 79 | an even count dropped | `statistics`: trimmean_drops_an_even_count |
| 80 | one or two numbers stay | `statistics`: trimmean_percent_limits |
| 81 | STANDARDIZE's -0 | `statistics`: p2_a_result_of_0_is_never_minus_0 |
| 82 | a deviation below 0 | `statistics`: standardize_limits |
| 83 | PERCENTRANK over no number | `statistics`: percentrank_in_between_and_outside |
| 84 | a significance below 1 | `statistics`: percentrank_cuts_its_digits |
| 85 | the significance's fraction | `statistics`: percentrank_cuts_its_digits |
| 86 | three places when not given | `statistics`: percentrank_in_between_and_outside |
| 87 | the array's one number | `statistics`: percentrank_in_between_and_outside |
| 88 | the lower neighbour | `statistics`: percentrank_in_between_and_outside |
| 89 | the upper neighbour | `statistics`: percentrank_in_between_and_outside |
| 90 | neighbours too far apart | `statistics`: percentrank_in_between_and_outside |
| 91 | the first of equal numbers | `statistics`: percentrank_in_between_and_outside |
| 92 | a rank on a number cut in whole numbers | `statistics`: percentrank_cuts_its_digits |
| 93 | a rank on a number cut and not rounded | `statistics`: percentrank_cuts_its_digits |
| 94 | a rank between two cut and not rounded | `statistics`: percentrank_cuts_its_digits |
| 95 | the 15-digit rank between two | `statistics`: percentrank_cuts_its_digits |
| 96 | 16 places on a number | `statistics`: percentrank_cuts_its_digits |
| 97 | 16 places between two | `statistics`: percentrank_cuts_its_digits |
| 98 | PERCENTRANK's x read before the array | `statistics`: p2_first_error_in_argument_order |
| 99 | TRIMMEAN's percent read before the array | `statistics`: trimmean_percent_limits |
| 100 | TRIMMEAN's array place | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 101 | PERCENTRANK's array place | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 102 | the places after an array | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 103 | PEARSON's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 104 | RSQ's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 105 | STEYX's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 106 | SUMX2MY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 107 | SUMX2PY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 108 | SUMXMY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 109 | FORECAST's ys, an array place | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 110 | FORECAST's xs, an array place | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 111 | FORECAST's x, none | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 112 | FISHER, a name of ATANH | `angles`: fisher_is_atanh_and_fisherinv_is_tanh |
| 113 | FISHERINV, a name of TANH | `angles`: fisher_is_atanh_and_fisherinv_is_tanh |
| 114 | COVAR, a name of COVARIANCE.P | `numeric`: p2_the_pairs_of_the_pages |

Beside them: p2_argument_counts_written_here holds each fewest and most;
p2_each_of_the_23_is_computed_and_written and p2_each_argument_feeds_its_call hold each
line that sends a name to its code; the lines that pass an error on are held by
p2_first_error_in_argument_order, p2_numbers_are_taken_as_sum_takes_them,
p2_pairs_none_too_few_and_no_variance and forecast_reads_x_first_and_its_limits, with no row.

## Every branch: held by no row

`<phase>/vary.log`, sha256 a36b6d90f8b36f43dc3840abf1b5bd3fef6d552760b3b26e68a78b79559689a4:
each taken out alone, and no test of the 495 fails.

| Branch or term | Why it stays |
|---|---|
| -0 to 0 in a covariance | changes a result. ASK 1 |
| -0 to 0 in `line` (`SLOPE`, `CORREL`, `RSQ`, `STEYX`, `INTERCEPT`) | changes a result of `SLOPE`. ASK 1 |
| -0 to 0 in `FORECAST` and `TRIMMEAN` | the sum of two pairs is never -0, so it shows nothing |
| -0 to 0 in `AVEDEV`, `DEVSQ`, `SKEW`, `KURT` | no input is known that gives -0 there; not proven |
| the stop for a list too wide | without it the result is no number, and so `#NUM!` too |
| the least power of 2, -1022 | keeps the powers of 2 in the range of their routine |
| two steps up in a mean and in `FORECAST` | the power is from -1022 to 1023, so one step would do |
| the two roots of `CORREL` taken apart | one root of the product gives the same doubles in every test |
| a deviation of 0 in `STANDARDIZE` | without it the quotient is not finite, and so `#NUM!` too |

## The readers of what changed

| Changed | Readers | After |
|---|---|---|
| `FUNCTIONS` (196 to 219), `find`, `known` | eval::call, reference_or_literal, graph, recalc::classify, calc-survey | 23 names more; a cell calling one is computed, no longer kept |
| `aggregate::Tally` | `over`, `over_a` | the four of spread keep their numbers; the other kinds as before |
| `numeric::pairs`, `line`, `covariance` | the five of pairs, and now eight more | two arguments, not all; values as in K 1 |
| `aggregate::numbers`, `math::fifteen`, `math::one_value_each` | the older ones, and the 23 | unchanged |

recalc.rs, book.rs, graph.rs, math.rs and whole.rs do not change. No code of P1's precise.rs is gone.

## Cases for Excel, part 4

`STDEV` and `STDEVP` at both ends (L 6); covariance-p-9, covariance-s-6 (L 4); `FORECAST` at 0
beside `INTERCEPT` (L 3); `STEYX` near and on a line (K 3); `SLOPE` and `INTERCEPT` over no pair
(K 4); `TRIMMEAN` at a percent of 1 (K 6) and at 0.58 of 100; `PERCENTRANK` between equal
numbers, and at 15 places between two; no number (K 5); the three sums over no pair (K 7).

## Slips on the way

- A row whose new text was empty lost its test name in the shell. Seen at the first
  trial, mended before the rows ran.
- A doc sentence of mine said that points on a line give 0. It was false, and was mended
  before the commit.

## ASK

1. The word to commit `<phase>/fix-1.diff` (sha256
   f0a32d7130a46093417af85d0810541518dfa39e30b237acee2a2b187a9c0a12), with a row for each of
   the two terms. It adds one test and changes no code. In a copy: 496 pass on both
   targets, and without either term the test fails on the host. Then the rows, and a run as
   you rule.
