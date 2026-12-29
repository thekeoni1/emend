# What is held, and by what, at dcd7f33

## By a row of the driver

Each rule changed in a copy; the named test fails on both targets (`run-5.log` 2731 to
6583). The rows stand in the driver by these numbers.

| Row | Branch or term | Test |
|---|---|---|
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
| 26 | FORECAST's distance past the doubles | `numeric`: forecast_further_from_the_first_x_than_the_largest_double |
| 27 | FORECAST's two steps down | `precise`: the_statistics_give_one_checksum |
| 28 | a subnormal number in GEOMEAN | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 29 | GEOMEAN's step back below 2 | `precise`: a_geometric_mean_gives_equal_numbers_back |
| 30 | GEOMEAN's rest of the power of 2 | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 31 | GEOMEAN's second double of the logarithm | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 32 | TRIMMEAN's size of a number below 0 | `precise`: the_statistics_give_one_checksum |
| 33 | the standard library's exponential in GEOMEAN | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 34 | RSQ rounded once | `precise`: the_list_gives_the_nearest_double |
| 35 | CORREL's two roots | `precise`: a_correlation_halfway_between_two_doubles_rounds_to_the_even_one |
| 36 | FORECAST's distance from the mean of the xs | `precise`: the_list_gives_the_nearest_double |
| 37 | TRIMMEAN's mean by pairs | `statistics`: trimmean_is_the_double_nearest_the_mean |
| 38 | TRIMMEAN's step down near the top | `statistics`: trimmean_near_the_largest_double_is_a_number |
| 39 | TRIMMEAN's step up near the bottom | `precise`: whole_numbers_cents_and_both_ends_of_the_doubles_give_the_nearest_double |
| 40 | TRIMMEAN's step no larger than it must be | `statistics`: trimmean_keeps_a_small_number_beside_large_ones_that_cancel |
| 41 | a covariance below its bound | `precise`: a_true_0_over_decimals_is_0 |
| 42 | CORREL below its bound | `numeric`: correl_of_decimals_without_a_covariance_is_0 |
| 43 | SLOPE below its bound | `precise`: a_true_0_over_decimals_is_0 |
| 44 | RSQ below its bound | `precise`: a_true_0_over_decimals_is_0 |
| 45 | SKEW below its bound | `precise`: a_true_0_over_decimals_is_0 |
| 46 | KURT below its bound | `statistics`: kurt_of_six_2_and_two_6_is_0 |
| 47 | the order of KURT's products | `statistics`: kurt_near_0_keeps_the_digits_it_had |
| 48 | STEYX below its bound | `numeric`: steyx_of_large_whole_numbers_on_a_line_is_0 |
| 49 | FORECAST's slope below its bound | `numeric`: forecast_far_away_on_a_flat_line_is_the_mean |
| 50 | FORECAST below its bound | `precise`: a_true_0_over_decimals_is_0 |
| 51 | the error of an addition | `precise`: the_bound_of_an_error_is_the_one_worked |
| 52 | the error of a product | `precise`: the_bound_of_an_error_is_the_one_worked |
| 53 | the size of a bound | `precise`: a_value_below_the_bound_of_its_error_is_0_and_one_above_it_stays |
| 54 | the errors a product's operands bring | `precise`: the_bound_of_an_error_is_the_one_worked |
| 55 | the errors a sum's operands bring | `precise`: the_bound_of_an_error_is_the_one_worked |
| 56 | the error of a list's sum | `precise`: the_bound_of_an_error_is_the_one_worked |
| 57 | a distance's own error | `precise`: the_bound_of_an_error_is_the_one_worked |
| 58 | the product of two errors | `precise`: the_bound_of_an_error_is_the_one_worked |
| 59 | a value past the doubles and its bound | `precise`: the_bound_of_an_error_is_the_one_worked |
| 60 | the error of a list's sum in SKEW and KURT | `precise`: the_bound_of_an_error_is_the_one_worked |
| 61 | a 0 below its bound, exact for more work | `precise`: the_bound_of_an_error_is_the_one_worked |
| 62 | the numbers kept for a spread | `aggregate`: a_spread_of_numbers_far_from_0_keeps_its_digits |
| 63 | STDEVA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 64 | STDEVA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 65 | STDEVPA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 66 | STDEVPA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 67 | VARA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 68 | VARA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 69 | VARPA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 70 | VARPA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 71 | a sample of one | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 72 | a population of none | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 73 | SUBTOTAL 7 and 10 over one less | `aggregate`: a_spread_of_numbers_far_from_0_keeps_its_digits |
| 74 | PEARSON over no pair | `numeric`: pearson_and_correl_part_over_no_pair_alone |
| 75 | RSQ over no pair | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 76 | CORREL over no pair | `numeric`: pearson_and_correl_part_over_no_pair_alone |
| 77 | STEYX over two pairs | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 78 | STEYX at three pairs | `numeric`: steyx_at_three_pairs_and_on_a_line |
| 79 | PEARSON's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 80 | RSQ's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 81 | STEYX's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 82 | INTERCEPT's last step in plain doubles | `numeric`: intercept_2_and_its_like_are_excels_recorded_answers |
| 83 | pairs too wide | `numeric`: p2_pairs_past_the_doubles_are_num |
| 84 | FORECAST's x read first | `numeric`: forecast_reads_x_first_and_its_limits |
| 85 | FORECAST over no pair | `numeric`: forecast_reads_x_first_and_its_limits |
| 86 | FORECAST's equal xs | `numeric`: forecast_reads_x_first_and_its_limits |
| 87 | FORECAST's pairs too wide | `numeric`: p2_pairs_past_the_doubles_are_num |
| 88 | which list of SUMX2MY2 is first | `numeric`: p2_the_pairs_of_the_pages |
| 89 | SUMX2MY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 90 | SUMX2PY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 91 | SUMXMY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 92 | a square past the doubles | `numeric`: p2_pairs_past_the_doubles_are_num |
| 93 | a covariance's -0 | `numeric`: a_covariance_or_a_slope_below_the_doubles_is_0_and_not_minus_0 |
| 94 | SLOPE's -0 | `numeric`: a_covariance_or_a_slope_below_the_doubles_is_0_and_not_minus_0 |
| 95 | FORECAST's -0 | `numeric`: forecast_reads_x_first_and_its_limits |
| 96 | TRIMMEAN's -0 | `statistics`: p2_a_result_of_0_is_never_minus_0 |
| 97 | two steps down to a mean's first number | `precise`: the_statistics_give_one_checksum |
| 98 | SKEW of two | `statistics`: skew_and_kurt_at_their_least_counts |
| 99 | SKEW of three | `statistics`: skew_and_kurt_at_their_least_counts |
| 100 | KURT of three | `statistics`: skew_and_kurt_at_their_least_counts |
| 101 | KURT of four | `statistics`: skew_and_kurt_at_their_least_counts |
| 102 | the error of no number in AVEDEV and DEVSQ | `statistics`: p2_numbers_are_taken_as_sum_takes_them |
| 103 | the error of too few in SKEW and KURT | `statistics`: skew_and_kurt_at_their_least_counts |
| 104 | SKEW and KURT of equal numbers | `statistics`: p2_equal_numbers_have_no_spread |
| 105 | AVEDEV and DEVSQ of equal numbers | `statistics`: p2_equal_numbers_have_no_spread |
| 106 | one list too wide | `statistics`: p2_past_the_doubles_is_num |
| 107 | a number of 0 in GEOMEAN and HARMEAN | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 108 | a number below 0 in GEOMEAN and HARMEAN | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 109 | an error before a number below 0 | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 110 | GEOMEAN and HARMEAN of no number | `statistics`: p2_numbers_are_taken_as_sum_takes_them |
| 111 | 1 over a number past the doubles | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 112 | TRIMMEAN over no number | `statistics`: trimmean_percent_limits |
| 113 | a percent of 1 | `statistics`: trimmean_percent_limits |
| 114 | a percent below 0 | `statistics`: trimmean_percent_limits |
| 115 | the order of the numbers in TRIMMEAN | `statistics`: trimmean_drops_an_even_count |
| 116 | TRIMMEAN's 15-digit count | `statistics`: trimmean_drops_an_even_count |
| 117 | an even count dropped | `statistics`: trimmean_drops_an_even_count |
| 118 | one or two numbers stay | `statistics`: trimmean_percent_limits |
| 119 | STANDARDIZE's -0 | `statistics`: p2_a_result_of_0_is_never_minus_0 |
| 120 | a deviation below 0 | `statistics`: standardize_limits |
| 121 | PERCENTRANK over no number | `statistics`: percentrank_in_between_and_outside |
| 122 | a significance below 1 | `statistics`: percentrank_cuts_its_digits |
| 123 | the significance's fraction | `statistics`: percentrank_cuts_its_digits |
| 124 | three places when not given | `statistics`: percentrank_in_between_and_outside |
| 125 | the array's one number | `statistics`: percentrank_in_between_and_outside |
| 126 | the lower neighbour | `statistics`: percentrank_in_between_and_outside |
| 127 | the upper neighbour | `statistics`: percentrank_in_between_and_outside |
| 128 | neighbours too far apart | `statistics`: percentrank_in_between_and_outside |
| 129 | the first of equal numbers | `statistics`: percentrank_in_between_and_outside |
| 130 | a rank on a number cut in whole numbers | `statistics`: percentrank_cuts_its_digits |
| 131 | a rank on a number cut and not rounded | `statistics`: percentrank_cuts_its_digits |
| 132 | a rank between two cut and not rounded | `statistics`: percentrank_cuts_its_digits |
| 133 | the 15-digit rank between two | `statistics`: percentrank_cuts_its_digits |
| 134 | 16 places on a number | `statistics`: percentrank_cuts_its_digits |
| 135 | 16 places between two | `statistics`: percentrank_cuts_its_digits |
| 136 | PERCENTRANK's x read before the array | `statistics`: p2_first_error_in_argument_order |
| 137 | TRIMMEAN's percent read before the array | `statistics`: trimmean_percent_limits |
| 138 | TRIMMEAN's array place | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 139 | PERCENTRANK's array place | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 140 | the places after an array | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 141 | PEARSON's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 142 | RSQ's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 143 | STEYX's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 144 | SUMX2MY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 145 | SUMX2PY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 146 | SUMXMY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 147 | FORECAST's ys, an array place | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 148 | FORECAST's xs, an array place | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 149 | FORECAST's x, none | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 150 | FISHER, a name of ATANH | `angles`: fisher_is_atanh_and_fisherinv_is_tanh |
| 151 | FISHERINV, a name of TANH | `angles`: fisher_is_atanh_and_fisherinv_is_tanh |
| 152 | COVAR, a name of COVARIANCE.P | `numeric`: p2_the_pairs_of_the_pages |

The log says "without" before each name. For row 33 that reads the wrong way round: the row puts the
standard library's exponential in the place of the crate's.

## By a test, with no row

- Each fewest and most of the 23: p2_argument_counts_written_here. The run moves them four
  ways in a copy.
- Each line that sends a name to its code: p2_each_of_the_23_is_computed_and_written and
  p2_each_argument_feeds_its_call.
- The lines that pass an error on: p2_first_error_in_argument_order,
  p2_numbers_are_taken_as_sum_takes_them, p2_pairs_none_too_few_and_no_variance and
  forecast_reads_x_first_and_its_limits.

## By nothing

`vary-5.log` has each taken out alone at dcd7f33, with the count of the tests; none fails. (Its last line is a term that a
test holds.)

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

## The two roots of CORREL (ruling M 3)

Row 35 takes one root of the product of the two spreads in place of their two roots. The
test holds two lists of 16 whole numbers, whose correlation is a whole number over 2^54,
exactly halfway between two doubles. The two roots give the even one, 0.994086738672765, as
rounding asks; one root gives 0.9940867386727649. That is a value that fails, not a proof that
the two roots are the better form in general.
