# M14 part 2 P2: stopped after the dry run of the bound (specs/0075, ruling P 5)

The rule of ruling P 1 is in the code, with a bound that is worked and not fitted. The rows alone and the ONE dry
run are clean at a9cde2c. Nothing is pushed. No build or run starts before the maintainer decides on space.

## Commits, local

- 3ef5a38: ruling P, the spec at sha256 cfa89e52d7acb2f3fc80a41e5fcd7b1d3f344cbcd17945de34c1c0e421f34462.
- a9cde2c: the code and its tests. Tip of main, 37 over 39461a2, tree clean.

## Runs, 2026-12-28

| Run | As expected | Not | FINDING | Log | sha256 |
|---|---|---|---|---|---|
| rows alone | 574 | 0 | 0 | `<phase>/rows4/run.log` | 220fb22564992ae0b04ef6adb079b6bc2ca92c746f2f7b1e7474a414b2eeea2e |
| dry run | 820 | 0 | 0 | `<phase>/dry3/run.log` | 017d2111d38e113c908767b56c1502affe93f0ab4bdec7326eae9813a0e4da8c |

The driver of both: sha256 277cd37a0da27e65ab15afc58004b50f69e0eb71317337cc9df420da8238205f. Two of its lanes were tried
before, in a copy (`<phase>/trial3/run.log`). Line numbers are the dry run's:

- Gate: nine PASS (989 to 1008). Tests on both targets: emend-calc 513, calc-survey 150, ref-survey 31 (1548 to
  2551). Core budget 420120, unchanged (2677).
- 150 rows and the 23 counts moved four ways: 304 changes, the named test failing each time (3373 to 6462).
- Corpus on copies: the base byte for byte but for the 630 lines known (7143, 7146); the manifest holds (7149).
- Older cases: ruling L 4's two values move and no other. Excel's 44 answers: 41 equal at both (7228).
- Sizes, not linked and linked, over 39461a2: 32120 and 29176 (7279). At 7bacec2 30904 and 27592.

## The bound's working

With u = 2^-53, for pairs whose second double is at most u times the first:

- A sum of a and b rounds twice: 2 u^2 (|a| + |b|) and u^2 (|a| + |b|). Off by 3 u^2 (|a| + |b|).
- A product leaves out u^2 |a b| and rounds three times: 2, 2 and 3 times u^2 |a b|. Off by 8 u^2 |a b|.
- The code takes 4 and 9, for the terms in u^3 and the rounding of the bound itself.
- Each value carries its bound, and each operation adds what its operands bring: a sum both bounds, a product each
  bound times the other's size, and the two bounds' product.
- A distance is n d - sum. Its own error is 13 u^2 n |d| + 4 u^2 |sum|. The error of the list's sum, at most 4 n u^2 times
  the sizes of its terms, moves all distances alike. Over the other list's distances, which add up to 0, it is nothing
  but for a product of two errors, at most 3 n times the largest of each list. `SKEW`, `KURT` and `FORECAST` take it in full.
- 2^-900 is added for parts that fall below the doubles, for lists of up to 2^23 numbers.

It grows as the count. For a short list it is some 10^-30 of the terms. A value no larger than its bound is 0: the
covariances, `CORREL` and `PEARSON`, `SLOPE`, `RSQ`, `SKEW`, `KURT`, the rest of `STEYX`, `FORECAST`'s slope and `FORECAST`.

Held against exact fractions in the run, over eighteen kinds of lists, three times some 175000 values (7451, 7472, 7493): the largest
error is 0.063 of its bound; each of 28606 true zeros is 0; no result differs from 7bacec2's but to 0, or as item 1 below says.
With a thousandth of the bound, 894 true zeros are missed (7514).

## Ruling P, item by item

1. Tests by name: `steyx_of_large_whole_numbers_on_a_line_is_0`, `correl_of_decimals_without_a_covariance_is_0`,
   `trimmean_keeps_a_small_number_beside_large_ones_that_cancel`. Sweeps: the whole numbers of before; 60000 pairs of lists
   of one and of two decimals, all 3013 true zeros of the doubles 0 (`zeros.txt`); 48000 lines of whole numbers, 6000 for each
   size to 10^8. The bound's arithmetic has a test by hand, and a value on each side of the bound one. The checksums of
   before are unchanged.
   - **To rule on.** "No result above the bound changed from 7bacec2" does not hold for `FORECAST` where its slope is below
     its own bound and so 0. The value is then the mean of the ys, and can move: `FORECAST` at -4.173968779025817 over
     xs 0, 1, 2 and ys 1, 7.205759403792794E+16, 1.0000000000000004 goes from 2.4019198012642644E+16 to
     2.401919801264265E+16. In a trial of 12 sets it was 17 results. It follows from the ruling's "`FORECAST`'s slope". I kept it.
     I also gave `FORECAST`'s own value the rule, as "a difference of two"; the sweep's true zeros need it.
   - The limit it brings is real: over xs 0, 1, 2 and ys 1, 2^50, 1 + 2^-52 the covariance is 2^-52 / 3, and is given as 0.
2. fix-3-trial.diff is in, with tests of both values and rows 37 to 39.
3. `GEOMEAN`'s limit below 2^-1021 is stated. The sentence on the sums is gone: the rule makes a true 0 a 0 without it.
4. The sentence in `numeric.rs` is corrected. The draft README's four places are corrected with the record, not yet.
5. This report. Next come planning's word, the third logged run and the third check.

Two faults of mine in the first drafts, both mended before the commit: `FORECAST` far away on a flat line gave 0 and not the mean,
found by a test; then the slope's error was left out of `FORECAST`'s bound, found by the exact fractions.

## What no row holds

By a test with no row: the counts, the names and the passing on of errors, as before. By nothing (`<phase>/vary3.log`, sha256
7f2b004d1f16d4d1082b228d1efc48a13aeb94d3f45eec0470e9979696ef64a8), each taken out alone:

| Term | Why it stays |
|---|---|
| -0 to 0 in `AVEDEV`, `DEVSQ`, `SKEW`, `KURT` | no input is known that gives -0; not proven |
| the stop for a list too wide | without it the result is no number, and `#NUM!` too |
| the least power of 2, -1022, in a list | keeps the powers in their routine's range |
| the count divided out last | the bound now covers what the older form lost; its working has no division in it |
| the product of the errors of two lists | part of the working, far below the rest |
| 2^-900 in the bound | part of the working, for parts below the doubles |
| the error of a list's sum in `FORECAST` | part of the working; the rest of the bound has room for it |
| a deviation of 0 in `STANDARDIZE` | without it the quotient is not finite, and `#NUM!` too |

`FORECAST`, `STEYX` and `KURT` over one divisor had rows or a place in this list before. The bound is worked on that form.

## Every row

| 1 | the first number taken away | `numeric`: equal_xs_that_do_not_sum_exactly_are_div0 |
| 2 | the power of 2 of the widest distance | `numeric`: correl_of_very_large_and_very_small_numbers |
| 3 | equal ys in FORECAST | `numeric`: forecast_reads_x_first_and_its_limits |
| 4 | two steps down to the list | `precise`: the_statistics_give_one_checksum |
| 5 | the second double of the mean | `precise`: the_list_gives_the_nearest_double |
| 6 | equal numbers | `numeric`: equal_xs_that_do_not_sum_exactly_are_div0 |
| 7 | the first number of a mean | `precise`: the_list_gives_the_nearest_double |
| 8 | the first number over the power of 2 | `precise`: the_list_gives_the_nearest_double |
| 9 | a covariance over the count's square | `precise`: the_list_gives_the_nearest_double |
| 10 | a deviation over the count's square | `precise`: the_list_gives_the_nearest_double |
| 11 | AVEDEV over the count's square | `precise`: the_list_gives_the_nearest_double |
| 12 | a variance of 0 in a deviation | `aggregate`: a_deviation_ends_where_its_variance_does |
| 13 | an infinite variance in a deviation | `aggregate`: a_deviation_ends_where_its_variance_does |
| 14 | a deviation's own rounding | `precise`: the_list_gives_the_nearest_double |
| 15 | the size of a distance in AVEDEV | `precise`: the_list_gives_the_nearest_double |
| 16 | SKEW's n | `precise`: the_list_gives_the_nearest_double |
| 17 | SKEW's second double of the deviation | `precise`: the_list_gives_the_nearest_double |
| 18 | KURT's n + 1 | `precise`: the_list_gives_the_nearest_double |
| 19 | KURT's last term | `precise`: the_list_gives_the_nearest_double |
| 20 | SLOPE by the power of 2 of both lists | `precise`: the_statistics_give_one_checksum |
| 21 | a covariance by the power of 2 of both lists | `precise`: the_statistics_give_one_checksum |
| 22 | STEYX's count less 2 | `numeric`: steyx_at_three_pairs_and_on_a_line |
| 23 | STEYX's power of 2 | `precise`: the_list_gives_the_nearest_double |
| 24 | a root of 0 or below | `numeric`: steyx_at_three_pairs_and_on_a_line |
| 25 | FORECAST's exact distance | `precise`: the_statistics_give_one_checksum |
| 26 | FORECAST's two steps down | `precise`: the_statistics_give_one_checksum |
| 27 | a subnormal number in GEOMEAN | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 28 | GEOMEAN's step back below 2 | `precise`: a_geometric_mean_gives_equal_numbers_back |
| 29 | GEOMEAN's rest of the power of 2 | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 30 | GEOMEAN's second double of the logarithm | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 31 | TRIMMEAN's size of a number below 0 | `precise`: the_statistics_give_one_checksum |
| 32 | the standard library's exponential in GEOMEAN | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 33 | RSQ rounded once | `precise`: the_list_gives_the_nearest_double |
| 34 | CORREL's two roots | `precise`: a_correlation_halfway_between_two_doubles_rounds_to_the_even_one |
| 35 | FORECAST's distance from the mean of the xs | `precise`: the_list_gives_the_nearest_double |
| 36 | TRIMMEAN's mean by pairs | `statistics`: trimmean_is_the_double_nearest_the_mean |
| 37 | TRIMMEAN's step down near the top | `statistics`: trimmean_near_the_largest_double_is_a_number |
| 38 | TRIMMEAN's step up near the bottom | `precise`: whole_numbers_cents_and_both_ends_of_the_doubles_give_the_nearest_double |
| 39 | TRIMMEAN's step no larger than it must be | `statistics`: trimmean_keeps_a_small_number_beside_large_ones_that_cancel |
| 40 | a covariance below its bound | `precise`: a_true_0_over_decimals_is_0 |
| 41 | CORREL below its bound | `numeric`: correl_of_decimals_without_a_covariance_is_0 |
| 42 | SLOPE below its bound | `precise`: a_true_0_over_decimals_is_0 |
| 43 | RSQ below its bound | `precise`: a_true_0_over_decimals_is_0 |
| 44 | SKEW below its bound | `precise`: a_true_0_over_decimals_is_0 |
| 45 | KURT below its bound | `statistics`: kurt_of_six_2_and_two_6_is_0 |
| 46 | STEYX below its bound | `numeric`: steyx_of_large_whole_numbers_on_a_line_is_0 |
| 47 | FORECAST's slope below its bound | `numeric`: forecast_far_away_on_a_flat_line_is_the_mean |
| 48 | FORECAST below its bound | `precise`: a_true_0_over_decimals_is_0 |
| 49 | the error of an addition | `precise`: the_bound_of_an_error_is_the_one_worked |
| 50 | the error of a product | `precise`: the_bound_of_an_error_is_the_one_worked |
| 51 | the size of a bound | `precise`: a_value_below_the_bound_of_its_error_is_0_and_one_above_it_stays |
| 52 | the errors a product's operands bring | `precise`: the_bound_of_an_error_is_the_one_worked |
| 53 | the errors a sum's operands bring | `precise`: the_bound_of_an_error_is_the_one_worked |
| 54 | the error of a list's sum | `precise`: the_bound_of_an_error_is_the_one_worked |
| 55 | a distance's own error | `precise`: the_bound_of_an_error_is_the_one_worked |
| 56 | the product of two errors | `precise`: the_bound_of_an_error_is_the_one_worked |
| 57 | a value past the doubles and its bound | `precise`: the_bound_of_an_error_is_the_one_worked |
| 58 | the error of a list's sum in SKEW and KURT | `precise`: the_bound_of_an_error_is_the_one_worked |
| 59 | a 0 below its bound, exact for more work | `precise`: the_bound_of_an_error_is_the_one_worked |
| 60 | the numbers kept for a spread | `aggregate`: a_spread_of_numbers_far_from_0_keeps_its_digits |
| 61 | STDEVA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 62 | STDEVA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 63 | STDEVPA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 64 | STDEVPA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 65 | VARA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 66 | VARA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 67 | VARPA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 68 | VARPA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 69 | a sample of one | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 70 | a population of none | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 71 | SUBTOTAL 7 and 10 over one less | `aggregate`: a_spread_of_numbers_far_from_0_keeps_its_digits |
| 72 | PEARSON over no pair | `numeric`: pearson_and_correl_part_over_no_pair_alone |
| 73 | RSQ over no pair | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 74 | CORREL over no pair | `numeric`: pearson_and_correl_part_over_no_pair_alone |
| 75 | STEYX over two pairs | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 76 | STEYX at three pairs | `numeric`: steyx_at_three_pairs_and_on_a_line |
| 77 | PEARSON's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 78 | RSQ's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 79 | STEYX's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 80 | INTERCEPT's last step in plain doubles | `numeric`: intercept_2_and_its_like_are_excels_recorded_answers |
| 81 | pairs too wide | `numeric`: p2_pairs_past_the_doubles_are_num |
| 82 | FORECAST's x read first | `numeric`: forecast_reads_x_first_and_its_limits |
| 83 | FORECAST over no pair | `numeric`: forecast_reads_x_first_and_its_limits |
| 84 | FORECAST's equal xs | `numeric`: forecast_reads_x_first_and_its_limits |
| 85 | FORECAST's pairs too wide | `numeric`: p2_pairs_past_the_doubles_are_num |
| 86 | which list of SUMX2MY2 is first | `numeric`: p2_the_pairs_of_the_pages |
| 87 | SUMX2MY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 88 | SUMX2PY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 89 | SUMXMY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 90 | a square past the doubles | `numeric`: p2_pairs_past_the_doubles_are_num |
| 91 | a covariance's -0 | `numeric`: a_covariance_or_a_slope_below_the_doubles_is_0_and_not_minus_0 |
| 92 | SLOPE's -0 | `numeric`: a_covariance_or_a_slope_below_the_doubles_is_0_and_not_minus_0 |
| 93 | FORECAST's -0 | `numeric`: forecast_reads_x_first_and_its_limits |
| 94 | TRIMMEAN's -0 | `statistics`: p2_a_result_of_0_is_never_minus_0 |
| 95 | two steps down to a mean's first number | `precise`: the_statistics_give_one_checksum |
| 96 | SKEW of two | `statistics`: skew_and_kurt_at_their_least_counts |
| 97 | SKEW of three | `statistics`: skew_and_kurt_at_their_least_counts |
| 98 | KURT of three | `statistics`: skew_and_kurt_at_their_least_counts |
| 99 | KURT of four | `statistics`: skew_and_kurt_at_their_least_counts |
| 100 | the error of no number in AVEDEV and DEVSQ | `statistics`: p2_numbers_are_taken_as_sum_takes_them |
| 101 | the error of too few in SKEW and KURT | `statistics`: skew_and_kurt_at_their_least_counts |
| 102 | SKEW and KURT of equal numbers | `statistics`: p2_equal_numbers_have_no_spread |
| 103 | AVEDEV and DEVSQ of equal numbers | `statistics`: p2_equal_numbers_have_no_spread |
| 104 | one list too wide | `statistics`: p2_past_the_doubles_is_num |
| 105 | a number of 0 in GEOMEAN and HARMEAN | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 106 | a number below 0 in GEOMEAN and HARMEAN | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 107 | an error before a number below 0 | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 108 | GEOMEAN and HARMEAN of no number | `statistics`: p2_numbers_are_taken_as_sum_takes_them |
| 109 | 1 over a number past the doubles | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 110 | TRIMMEAN over no number | `statistics`: trimmean_percent_limits |
| 111 | a percent of 1 | `statistics`: trimmean_percent_limits |
| 112 | a percent below 0 | `statistics`: trimmean_percent_limits |
| 113 | the order of the numbers in TRIMMEAN | `statistics`: trimmean_drops_an_even_count |
| 114 | TRIMMEAN's 15-digit count | `statistics`: trimmean_drops_an_even_count |
| 115 | an even count dropped | `statistics`: trimmean_drops_an_even_count |
| 116 | one or two numbers stay | `statistics`: trimmean_percent_limits |
| 117 | STANDARDIZE's -0 | `statistics`: p2_a_result_of_0_is_never_minus_0 |
| 118 | a deviation below 0 | `statistics`: standardize_limits |
| 119 | PERCENTRANK over no number | `statistics`: percentrank_in_between_and_outside |
| 120 | a significance below 1 | `statistics`: percentrank_cuts_its_digits |
| 121 | the significance's fraction | `statistics`: percentrank_cuts_its_digits |
| 122 | three places when not given | `statistics`: percentrank_in_between_and_outside |
| 123 | the array's one number | `statistics`: percentrank_in_between_and_outside |
| 124 | the lower neighbour | `statistics`: percentrank_in_between_and_outside |
| 125 | the upper neighbour | `statistics`: percentrank_in_between_and_outside |
| 126 | neighbours too far apart | `statistics`: percentrank_in_between_and_outside |
| 127 | the first of equal numbers | `statistics`: percentrank_in_between_and_outside |
| 128 | a rank on a number cut in whole numbers | `statistics`: percentrank_cuts_its_digits |
| 129 | a rank on a number cut and not rounded | `statistics`: percentrank_cuts_its_digits |
| 130 | a rank between two cut and not rounded | `statistics`: percentrank_cuts_its_digits |
| 131 | the 15-digit rank between two | `statistics`: percentrank_cuts_its_digits |
| 132 | 16 places on a number | `statistics`: percentrank_cuts_its_digits |
| 133 | 16 places between two | `statistics`: percentrank_cuts_its_digits |
| 134 | PERCENTRANK's x read before the array | `statistics`: p2_first_error_in_argument_order |
| 135 | TRIMMEAN's percent read before the array | `statistics`: trimmean_percent_limits |
| 136 | TRIMMEAN's array place | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 137 | PERCENTRANK's array place | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 138 | the places after an array | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 139 | PEARSON's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 140 | RSQ's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 141 | STEYX's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 142 | SUMX2MY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 143 | SUMX2PY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 144 | SUMXMY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 145 | FORECAST's ys, an array place | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 146 | FORECAST's xs, an array place | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 147 | FORECAST's x, none | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 148 | FISHER, a name of ATANH | `angles`: fisher_is_atanh_and_fisherinv_is_tanh |
| 149 | FISHERINV, a name of TANH | `angles`: fisher_is_atanh_and_fisherinv_is_tanh |
| 150 | COVAR, a name of COVARIANCE.P | `numeric`: p2_the_pairs_of_the_pages |
