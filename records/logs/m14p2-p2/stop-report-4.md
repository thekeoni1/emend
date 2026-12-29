# M14 part 2 P2: stopped after the dry run of the remedy (specs/0075, ruling N 5)

The remedy is committed, and the rows alone and the one dry run are clean at 7bacec2. The logged run
and the second check wait for planning's word. Nothing is pushed. One question is at the end.

## Commits, local

- 6e89dd2: ruling N, the spec at sha256 1db467d71841a1761527cd7d39e697bfa23de32544b26b7ea098599910a17b4c.
- 7bacec2: the remedy with its tests. Tip of main, 34 over 39461a2, tree clean.

## Runs, 2026-12-28

| Run | As expected | Not | FINDING | Log | sha256 |
|---|---|---|---|---|---|
| rows alone | 526 | 0 | 0 | `<phase>/rows3/run.log` | c767139ceae13bcfe8709c3acfd62f631174f91db6e96e25a71f99acf4e1c1eb |
| dry run | 745 | 0 | 0 | `<phase>/dry2/run.log` | 828ada131bb84870390b534852ef80ddab75aaa4feb721a55459b1cf41907545 |

The driver of both: sha256 39e1f49914b4da21e42c7048e73c262cbdc8389476c62c7d2e77fbda54a268ad. Before
them I tried three of its lanes in a copy (`<phase>/trial2/run.log`): one new control was wrong, as it
wanted whole numbers to need a pair's second double, and they do not. It now takes two decimals.

Line numbers are the dry run's:

- Gate: nine PASS (935 to 954). Tests on both targets: emend-calc 505, calc-survey 150, ref-survey 31
  (1488 to 2475). Core budget 420120, unchanged (2593).
- 132 rows and the 23 counts moved four ways: 268 changes, the named test failing each time.
- Corpus on copies: the base byte for byte but for the 630 lines known, each 0 or unproven (6672, 6675);
  the manifest holds (6678).
- Older cases: ruling L 4's two values move and no other. Excel's 44 answers: 41 equal at both (6757).
- Sizes, not linked and linked, over 39461a2: 30888 and 27624 (6808). At 45ee742 they were 30048 and
  26800. The 23 with the remedy: 15716 and 13040 (6807).

## Ruling N, item by item

1. The remedy is the trial's. With it:
   - Each call of the table by name: `correl_of_1_3_4_and_2_6_1_is_0` (with `CORREL(...)=0` TRUE),
     `slope_over_1_3_4_and_2_6_1_is_0`, `covariance_p_of_1_3_4_and_2_6_1_is_0`,
     `forecast_at_0_of_a_line_through_0_is_0`, `kurt_of_six_2_and_two_6_is_0`,
     `trimmean_near_the_largest_double_is_a_number`.
   - The sweep: every list of three numbers from 1 to 6 beside every other (46656 pairs), 20000 pairs of 3
     to 12 numbers from 1 to 5, and 20000 from -33 to 100. For 17 functions it holds how many results are
     truly 0 and a checksum of all. True zeros held: 5689 for a covariance, 2944 for `CORREL`, 4303 for `SLOPE`, 1072 for a line's value, 8 for `KURT`.
   - 2000 pairs each of whole numbers to a million, of two decimals, from 2^1023 up, and below 2^-1020.
     `STEYX` and the plain mean join the checksums of the random lists; a line's value is now held to
     2^-1021 and not 2^-968. `lists.txt` has 573 lines, the 538 of before among them.
   - The limits: whole numbers give a true 0 while the sums stay below 2^53. Three stay: a value halfway
     between two doubles; terms that cancel to less than about 10^-14 of their size; a result below 2^-1021.
     The limit of 2^-968 is gone.
   - Fresh lists: 5 times 142664 results, none wrong (6902 to 6914). Nine kinds of lists: over whole
     numbers, two decimals and the top each result is the nearest double (6934).
2. The standard library's exponential in `GEOMEAN`: row 39, the test fails on both targets (4665, 4675).
3. For the changelog, planning's: `CORREL`, `SLOPE` and the covariances move by up to 1E-12 where products cancel.
4. `STEYX` on a line has a log now: over 2400 lines of whole numbers 0, over 4800 of one and two decimals
   less than 10^-15 of the largest y (6951, 6952). The 7.1E-15 and the count of 17500 lists leave the report.

## What no row holds

By a test with no row: the counts, the names and the passing on of errors, as in stop-report-2.md. By nothing
(`<phase>/vary2.log`, sha256 071768d2bdc5cf2aeb1caa7d60bd50dc773dd3d4666f2c4b85f7f00436c544ed), each tried alone:

| Term | Why it stays |
|---|---|
| -0 to 0 in `AVEDEV`, `DEVSQ`, `SKEW`, `KURT` | no input is known that gives -0; not proven |
| the stop for a list too wide | without it the result is no number, and `#NUM!` too |
| the least power of 2, -1022, in a list and in `TRIMMEAN` | keeps the powers in their routine's range |
| `KURT` over one divisor | it is 0 where a quotient is a whole number, which the division gives exactly; so the older form passes too |
| a deviation of 0 in `STANDARDIZE` | without it the quotient is not finite, and `#NUM!` too |

The -0 of `FORECAST` and of `TRIMMEAN`, which stop-report-2.md called without effect, fail a test when taken
out. They have rows now, 74 and 75.

## ASK: a true 0 over decimals

0.7 is no double, so a covariance that is 0 as written is often not 0 for the doubles. I made 300 pairs of lists
of 3 or 4 numbers of each kind, with a covariance of 0 as written (`<phase>/decimals.log`, sha256
73529beebf37e5dc3f223a9b8f9e7527429d5779ae4f52bb2ce52d8879a195ee):

| `CORREL` | 0 at 39461a2 | 0 at 7bacec2 | 0 before and not now | 0 now and not before |
|---|---|---|---|---|
| whole numbers | 298 | 300 | 0 | 2 |
| one decimal | 58 | 27 | 36 | 5 |
| two decimals | 48 | 28 | 22 | 2 |

`SLOPE` and `COVARIANCE.P` have the same counts. The new numbers are at most as large as 0.4.0's largest (3.8E-16
beside 4.0E-16 over one decimal). By the module's limit they are the doubles' own value but for last digits.

I recommend accepting this, naming it in the changelog's sentence, and asking Excel one such case in part 4. The
other way, to give 0 below some size, would be a rule no page states. A smaller case for part 4: `TRIMMEAN` at 0
of three 1.7E308 is now 1.7E308, by its scaled sum, where `AVERAGE` is `#NUM!`.

## Every row

| 1 | the first number taken away | `numeric`: equal_xs_that_do_not_sum_exactly_are_div0 |
| 2 | the power of 2 of the widest distance | `numeric`: correl_of_very_large_and_very_small_numbers |
| 3 | equal ys in FORECAST | `numeric`: forecast_reads_x_first_and_its_limits |
| 4 | two steps down to the list | `precise`: the_statistics_give_one_checksum |
| 5 | the second double of the mean | `precise`: the_list_gives_the_nearest_double |
| 6 | the distances over the count at once | `precise`: small_whole_numbers_give_0_where_it_is_true_and_the_nearest_double |
| 7 | equal numbers | `numeric`: equal_xs_that_do_not_sum_exactly_are_div0 |
| 8 | the first number of a mean | `precise`: the_list_gives_the_nearest_double |
| 9 | the first number over the power of 2 | `precise`: the_list_gives_the_nearest_double |
| 10 | a covariance over the count's square | `precise`: the_list_gives_the_nearest_double |
| 11 | a deviation over the count's square | `precise`: the_list_gives_the_nearest_double |
| 12 | AVEDEV over the count's square | `precise`: the_list_gives_the_nearest_double |
| 13 | a variance of 0 in a deviation | `aggregate`: a_deviation_ends_where_its_variance_does |
| 14 | an infinite variance in a deviation | `aggregate`: a_deviation_ends_where_its_variance_does |
| 15 | a deviation's own rounding | `precise`: the_list_gives_the_nearest_double |
| 16 | the size of a distance in AVEDEV | `precise`: the_list_gives_the_nearest_double |
| 17 | SKEW's n | `precise`: the_list_gives_the_nearest_double |
| 18 | SKEW's second double of the deviation | `precise`: the_list_gives_the_nearest_double |
| 19 | KURT's n + 1 | `precise`: the_list_gives_the_nearest_double |
| 20 | KURT's last term | `precise`: the_list_gives_the_nearest_double |
| 21 | SLOPE by the power of 2 of both lists | `precise`: the_statistics_give_one_checksum |
| 22 | a covariance by the power of 2 of both lists | `precise`: the_statistics_give_one_checksum |
| 23 | RSQ rounded once | `precise`: the_list_gives_the_nearest_double |
| 24 | STEYX's count less 2 | `numeric`: steyx_at_three_pairs_and_on_a_line |
| 25 | STEYX's power of 2 | `precise`: the_list_gives_the_nearest_double |
| 26 | a root of 0 or below | `numeric`: steyx_at_three_pairs_and_on_a_line |
| 27 | FORECAST's distance from the mean of the xs | `precise`: the_list_gives_the_nearest_double |
| 28 | FORECAST over one divisor | `precise`: small_whole_numbers_give_0_where_it_is_true_and_the_nearest_double |
| 29 | STEYX over one divisor | `precise`: the_list_gives_the_nearest_double |
| 30 | FORECAST's exact distance | `precise`: the_statistics_give_one_checksum |
| 31 | FORECAST's two steps down | `precise`: the_statistics_give_one_checksum |
| 32 | a subnormal number in GEOMEAN | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 33 | GEOMEAN's step back below 2 | `precise`: a_geometric_mean_gives_equal_numbers_back |
| 34 | GEOMEAN's rest of the power of 2 | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 35 | GEOMEAN's second double of the logarithm | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 36 | TRIMMEAN's mean by pairs | `statistics`: trimmean_is_the_double_nearest_the_mean |
| 37 | TRIMMEAN's power of 2 | `statistics`: trimmean_near_the_largest_double_is_a_number |
| 38 | TRIMMEAN's size of a number below 0 | `precise`: the_statistics_give_one_checksum |
| 39 | the standard library's exponential in GEOMEAN | `precise`: geomean_fisher_and_fisherinv_give_one_checksum |
| 40 | the numbers kept for a spread | `aggregate`: a_spread_of_numbers_far_from_0_keeps_its_digits |
| 41 | STDEVA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 42 | STDEVA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 43 | STDEVPA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 44 | STDEVPA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 45 | VARA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 46 | VARA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 47 | VARPA apart from its other form | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 48 | VARPA's texts as 0 | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 49 | a sample of one | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 50 | a population of none | `aggregate`: stdeva_and_its_three_take_values_as_averagea |
| 51 | SUBTOTAL 7 and 10 over one less | `aggregate`: a_spread_of_numbers_far_from_0_keeps_its_digits |
| 52 | PEARSON over no pair | `numeric`: pearson_and_correl_part_over_no_pair_alone |
| 53 | RSQ over no pair | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 54 | CORREL over no pair | `numeric`: pearson_and_correl_part_over_no_pair_alone |
| 55 | STEYX over two pairs | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 56 | STEYX at three pairs | `numeric`: steyx_at_three_pairs_and_on_a_line |
| 57 | PEARSON's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 58 | RSQ's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 59 | STEYX's equal ys | `numeric`: p2_pairs_none_too_few_and_no_variance |
| 60 | INTERCEPT's last step in plain doubles | `numeric`: intercept_2_and_its_like_are_excels_recorded_answers |
| 61 | pairs too wide | `numeric`: p2_pairs_past_the_doubles_are_num |
| 62 | FORECAST's x read first | `numeric`: forecast_reads_x_first_and_its_limits |
| 63 | FORECAST over no pair | `numeric`: forecast_reads_x_first_and_its_limits |
| 64 | FORECAST's equal xs | `numeric`: forecast_reads_x_first_and_its_limits |
| 65 | FORECAST's pairs too wide | `numeric`: p2_pairs_past_the_doubles_are_num |
| 66 | which list of SUMX2MY2 is first | `numeric`: p2_the_pairs_of_the_pages |
| 67 | SUMX2MY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 68 | SUMX2PY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 69 | SUMXMY2's sign | `numeric`: p2_the_pairs_of_the_pages |
| 70 | a square past the doubles | `numeric`: p2_pairs_past_the_doubles_are_num |
| 71 | a covariance's -0 | `numeric`: a_covariance_or_a_slope_below_the_doubles_is_0_and_not_minus_0 |
| 72 | SLOPE's -0 | `numeric`: a_covariance_or_a_slope_below_the_doubles_is_0_and_not_minus_0 |
| 73 | CORREL's two roots | `precise`: a_correlation_halfway_between_two_doubles_rounds_to_the_even_one |
| 74 | FORECAST's -0 | `numeric`: forecast_reads_x_first_and_its_limits |
| 75 | TRIMMEAN's -0 | `statistics`: p2_a_result_of_0_is_never_minus_0 |
| 76 | TRIMMEAN's two steps down | `precise`: the_statistics_give_one_checksum |
| 77 | two steps down to a mean's first number | `precise`: the_statistics_give_one_checksum |
| 78 | SKEW of two | `statistics`: skew_and_kurt_at_their_least_counts |
| 79 | SKEW of three | `statistics`: skew_and_kurt_at_their_least_counts |
| 80 | KURT of three | `statistics`: skew_and_kurt_at_their_least_counts |
| 81 | KURT of four | `statistics`: skew_and_kurt_at_their_least_counts |
| 82 | the error of no number in AVEDEV and DEVSQ | `statistics`: p2_numbers_are_taken_as_sum_takes_them |
| 83 | the error of too few in SKEW and KURT | `statistics`: skew_and_kurt_at_their_least_counts |
| 84 | SKEW and KURT of equal numbers | `statistics`: p2_equal_numbers_have_no_spread |
| 85 | AVEDEV and DEVSQ of equal numbers | `statistics`: p2_equal_numbers_have_no_spread |
| 86 | one list too wide | `statistics`: p2_past_the_doubles_is_num |
| 87 | a number of 0 in GEOMEAN and HARMEAN | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 88 | a number below 0 in GEOMEAN and HARMEAN | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 89 | an error before a number below 0 | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 90 | GEOMEAN and HARMEAN of no number | `statistics`: p2_numbers_are_taken_as_sum_takes_them |
| 91 | 1 over a number past the doubles | `statistics`: geomean_and_harmean_refuse_0_and_below |
| 92 | TRIMMEAN over no number | `statistics`: trimmean_percent_limits |
| 93 | a percent of 1 | `statistics`: trimmean_percent_limits |
| 94 | a percent below 0 | `statistics`: trimmean_percent_limits |
| 95 | the order of the numbers in TRIMMEAN | `statistics`: trimmean_drops_an_even_count |
| 96 | TRIMMEAN's 15-digit count | `statistics`: trimmean_drops_an_even_count |
| 97 | an even count dropped | `statistics`: trimmean_drops_an_even_count |
| 98 | one or two numbers stay | `statistics`: trimmean_percent_limits |
| 99 | STANDARDIZE's -0 | `statistics`: p2_a_result_of_0_is_never_minus_0 |
| 100 | a deviation below 0 | `statistics`: standardize_limits |
| 101 | PERCENTRANK over no number | `statistics`: percentrank_in_between_and_outside |
| 102 | a significance below 1 | `statistics`: percentrank_cuts_its_digits |
| 103 | the significance's fraction | `statistics`: percentrank_cuts_its_digits |
| 104 | three places when not given | `statistics`: percentrank_in_between_and_outside |
| 105 | the array's one number | `statistics`: percentrank_in_between_and_outside |
| 106 | the lower neighbour | `statistics`: percentrank_in_between_and_outside |
| 107 | the upper neighbour | `statistics`: percentrank_in_between_and_outside |
| 108 | neighbours too far apart | `statistics`: percentrank_in_between_and_outside |
| 109 | the first of equal numbers | `statistics`: percentrank_in_between_and_outside |
| 110 | a rank on a number cut in whole numbers | `statistics`: percentrank_cuts_its_digits |
| 111 | a rank on a number cut and not rounded | `statistics`: percentrank_cuts_its_digits |
| 112 | a rank between two cut and not rounded | `statistics`: percentrank_cuts_its_digits |
| 113 | the 15-digit rank between two | `statistics`: percentrank_cuts_its_digits |
| 114 | 16 places on a number | `statistics`: percentrank_cuts_its_digits |
| 115 | 16 places between two | `statistics`: percentrank_cuts_its_digits |
| 116 | PERCENTRANK's x read before the array | `statistics`: p2_first_error_in_argument_order |
| 117 | TRIMMEAN's percent read before the array | `statistics`: trimmean_percent_limits |
| 118 | TRIMMEAN's array place | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 119 | PERCENTRANK's array place | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 120 | the places after an array | `statistics`: trimmean_and_percentrank_take_their_array_as_an_array |
| 121 | PEARSON's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 122 | RSQ's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 123 | STEYX's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 124 | SUMX2MY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 125 | SUMX2PY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 126 | SUMXMY2's array places | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 127 | FORECAST's ys, an array place | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 128 | FORECAST's xs, an array place | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 129 | FORECAST's x, none | `numeric`: p2_the_pairs_take_their_arguments_as_arrays |
| 130 | FISHER, a name of ATANH | `angles`: fisher_is_atanh_and_fisherinv_is_tanh |
| 131 | FISHERINV, a name of TANH | `angles`: fisher_is_atanh_and_fisherinv_is_tanh |
| 132 | COVAR, a name of COVARIANCE.P | `numeric`: p2_the_pairs_of_the_pages |
