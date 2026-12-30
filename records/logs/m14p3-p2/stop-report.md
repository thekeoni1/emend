# M14 part 3 P2: the stop report after the dry run (specs/0076, ruling J)

The code is done and tested on both targets. The one dry run ended 516 as
expected, 9 not, 0 findings, exit 1. The nine are a fault of the driver, not of
the code: in all nine the log shows the named test failing as it should. The
driver is mended; I did NOT repeat the dry run. Nothing is pushed.

## The commit

3addf69141cead73a42fc0197badcc51ee57bad7, on e4e5f58: 12 files, the eleven in
`eval/finance_more.rs`. Local. The tree is clean.

## The dry run

`<phase>/dry1/run.log`, 4488 lines, sha256
5417a3487776a73e9e2fb053875afee7151ba1d4fc65c3acce0be964f29db11f, 23:28:09Z to
23:47:39Z on 2026-12-29. Its driver is kept as `<phase>/dry-driver.sh`, sha256
c6a34a9a99188216b6efab7975739ac274d8d8d34513d2a10c1940db685fd005.

**The nine.** Rows 17, 25, 62, 85, 89, 90, 102, 112 and 114 are the nine whose
new text is empty. Bash's `read` takes two tabs in a row as one, so the driver
read no test name and looked for a test with an empty one. The rule was taken out
rightly: each run in the log has the line `test <the named test> ... FAILED`. My
trial of the rows used `cut`, so it did not show this, and the trial of the
lanes left these five out. That was my omission.

The driver now reads the names by `cut`, and has six rows more (below). I ran its
lanes of changes alone, in mode `rows`, as a trial:
148 of 148 rows fail their named test, 349 checks as expected, 0 not, exit 0
(`<phase>/rows1/run.log`, 2483 lines, sha256
0c7b62d420607ff9b870f622943c327dc2907df7c844df9a79a9fe96f845ede3).
The mended driver is `<phase>/scripts/m14p3-p2-run.sh`, sha256
acc217988bdb959b1dcd48707f76e5ce0c83e0bc918e0e31fa67073eca2c0e24.

The other lanes:

- The gate's nine steps pass, privacy included.
- Both targets: emend-calc 568 (533 before), calc-survey 151, ref-survey 31. Core
  budget 420120, unchanged. No platform routine is called.
- The 39, on copies: 88 lines more, 8 for each new name; without them the output
  is the base byte for byte (71dc9f1d...).
- Older case files: all five give P1's last logged results byte for byte (sha256).
  Against e7eda0b the moves are P1's, both values in the log.
- Size on i686 musl, against e4e5f58: recalculate not linked 15028 more, linked
  14028 more. Now 394376 and 525536.
- 65678 calls of the eleven against a second implementation in 80 digits: 0 rules
  not held; the same bits on both targets.

## Ruling J 3: what CUMIPMT and CUMPRINC claim

**The claim.** The nearest double of the exact value, unless that value lies
within 2^-35 of a last bit of the middle of two doubles; and the same bits on
both targets always. It holds for periods up to 2^190, a rate times periods up to
1E299, and amounts and results in the normal doubles.

**The bound** (`scripts/bound.py`, run in the log). With L = ln(1 + rate), m the
periods paid, n all, h those left, A(y) = (1 - e^-y) / y and B = 1 - A:

- principal = pv m e^(-hL) A(mL) / (n A(nL));
- interest = pv m ((rate - L) / L + B(mL) + (1 - e^(-hL)) A(mL)) / (n A(nL)).

Every term of the interest is 0 or above, so nothing cancels. The error of each
step is carried from P1's bounds of the logarithm and the exponential:

| part | largest relative error |
|---|---|
| (rate - L) / L | 2^-89.42 |
| A | 2^-96.96 |
| B | 2^-94.46 |
| interest | 2^-89.42 |
| principal | 2^-88.19 |
| principal with the first payment at a period's start | 2^-89.42 |

These are maxima over a grid of L, m and h, not a proof over every value between
its points.

**The nearest-double table**, without the trial's cut of small powers:

| inputs | CUMIPMT values | nearest | of them 0 | CUMPRINC values | nearest | of them 0 |
|---|---|---|---|---|---|---|
| whole numbers | 3000 | 3000 | 353 | 3000 | 3000 | 0 |
| two decimals | 3000 | 3000 | 385 | 3000 | 3000 | 0 |
| random | 3000 | 3000 | 419 | 3000 | 3000 | 0 |
| both ends of the doubles | 2820 | 2820 | 474 | 3000 | 3000 | 0 |
| the edges of each argument | 93 | 93 | 0 | 93 | 93 | 2 |
| rates of 1 to 5 | 3000 | 3000 | 262 | not drawn | | |

At the ends, 179 more of CUMIPMT are past the doubles and 1 has a step past them.

**The exception is met.** At a rate of 1 or 2 a period the interest is a hair under
pv times rate times m, which can be a middle. `CUMIPMT(1,360,152469.4,1,12,0)`
gives 1829632.8 where the nearest double is 1829632.7999999998. Five such loans
were drawn for the reference table and left out; the 600 kept are all nearest.

## Each older reader (ruling J 10)

`eval/financial/tests.rs` and `eval/numeric/tests.rs` do not change (checked in
the log), and these tests pass on both targets:

| reader | test |
|---|---|
| IRR | `the_financial_functions_give_one_checksum`, and the tests whose names begin `irr` |
| SLOPE | `slope_reads_pairs`, `slope_takes_both_arguments_as_arrays` |
| INTERCEPT, CORREL | `intercept_and_correl_read_pairs_as_slope_does`, `intercept_and_correl_take_both_arguments_as_arrays` |
| COVARIANCE.P, COVARIANCE.S | `covariance_over_the_count_and_over_one_less`, `covariances_errors` |
| COVAR, PEARSON, RSQ, STEYX, SUMX2MY2, SUMX2PY2, SUMXMY2 | `p2_the_pairs_of_the_pages`, `p2_pairs_none_too_few_and_no_variance` |
| FORECAST | `p2_the_pairs_of_the_pages`, `forecast_reads_x_first_and_its_limits` |

`dates::whole_day` is only made visible to the new file.

## Every rule the phase adds, with the test that fails without it

All 142 rows were tried first, on a tree whose tests passed. Tests are in
`eval/finance_more/tests.rs` unless marked P (`eval/precise/tests.rs`) or N
(`eval/numeric/tests.rs`).

| test | the rules |
|---|---|
| P `the_powers_and_logarithms_give_the_nearest_double` | the power of 2 test of power |
| P `a_power_of_a_square_on_a_middle_goes_to_the_even_double` | the root's square is the number; the root's square is exact |
| `a_logical_is_no_number_in_five_and_1_or_0_in_six` | a logical refused in five |
| `no_result_is_a_zero_below_0` | -0 written 0 |
| `sln_divides_by_the_life` | SLN's life of 0 |
| `syd_has_the_periods_from_1_to_the_life` | SYD's per from 1; SYD's per to the life |
| `the_examples_of_the_pages_and_the_standard` | SYD's formula; DB's three places; DB's first period; DB's last period; DDB's factor 2 when not given; EFFECT's own way; their sign; interest and principal told apart; ISPMT's formula; MIRR's first value at its place; MIRR's values of one sign at a time; XNPV's year |
| `db_truncates_the_period_and_the_month_and_not_the_life` | DB's month 12 when not given; DB's month truncated; DB's period truncated |
| `db_limits` | DB's month given empty; DB's cost below 0; DB's salvage below 0; DB's month from 1; DB's month to 12; DB's period from 1; DB's period to 1 after the life; DB's last period told without a rounding; DB's cost of 0; DB's life of 0 |
| `db_rounds_a_half_of_its_rate_away_from_0` | DB's 15 places before three |
| `db_a_rate_of_1_and_one_below_0` | DB's second period at a rate of 1; DB's rate of 1; DB's rate of 1 has no growth |
| `ddb_limits_and_a_period_that_is_not_whole` | DDB's factor given empty; DDB's cost of 0; DDB's cost below 0; DDB's salvage below 0; DDB's factor of 0; DDB's factor below 0; DDB's period from 1; DDB's period to the life; DDB's period used as given |
| `ddb_stops_at_the_salvage` | DDB's first period at a rate of 1; DDB's rate of 1; DDB's rate above 1; DDB no more than to the salvage; DDB at least 0 |
| `effect_and_nominal_truncate_the_count_and_not_the_rate` | npery truncated; their rate of 0; their rate below 0; npery from 1; EFFECT's digits; NOMINAL's digits |
| `the_cumulative_two_truncate_the_counts_and_not_the_type` | the cumulative two's nper truncated; the cumulative two's start truncated; the cumulative two's end truncated; their type 0 or 1; their type not truncated |
| `the_cumulative_two_have_limits` | their rate of 0 (loan); their rate below 0 (loan); their pv of 0; their pv below 0; their start from 1; their start to the end; their end to the nper |
| `the_cumulative_two_over_some_periods` | the type of 1 |
| P `what_a_loan_pays_is_the_nearest_double` | the first payment all principal; the first payment at the start alone; the shares' series near 0; the rate over 1 + rate at the start; the smallest rates scaled; the interest given back its scale; that at the period's end alone; that of the first period alone; that to the first period alone; the present taken apart; (rate - L) / L |
| P `what_a_loan_pays_past_the_exponential` | the shares past an exponent of 1000; the balance past an exponent of 1600; the balance to an exponent of 1600; the smallest rates scaled for few periods alone; the result's own size; the first payment's balance held in range |
| P `a_first_periods_interest_on_a_middle_goes_to_the_even_double` | the first period's interest by one product |
| `ispmt_is_computed_at_any_period` | ISPMT's nper of 0 |
| `mirr_takes_its_values_as_irr_does` | MIRR's positive value; MIRR's negative value; IRR's and MIRR's error in an area; IRR's and MIRR's error written; IRR's and MIRR's texts skipped |
| `mirr_at_rates_of_minus_1_and_below_and_far_above` | MIRR's finance rate of -1; MIRR's reinvestment rate of -1; that above -1 alone; that of a number above 0; MIRR's rate not lost in the root; MIRR's discounts below -1 |
| `mirr_over_a_long_flow_stays_in_the_doubles` | MIRR's rate out of the root |
| `xnpv_takes_numbers_alone` | XNPV's written errors before its counts; XNPV's error in an area; XNPV's places that are no number |
| `xnpv_pairs_by_place` | XNPV's counts |
| `xnpv_empty_places_past_the_last_cell_in_use` | XNPV's empty places past the last in use; the walk told whole |
| `xnpv_a_rate_of_0_or_below_is_num` | XNPV's rate of 0; XNPV's rate below 0 |
| `xnpv_dates_are_whole_days_of_the_date_system` | XNPV's date outside the system; XNPV's date system; XNPV's date before the first |
| N `slope_reads_pairs` | the walk's counts; SLOPE's #N/A for counts; SLOPE's argument written empty |
| `the_values_and_the_dates_are_array_places` | MIRR's array place; XNPV's array places; XNPV's first array place; XNPV's rate no array place; MIRR's rates no array place |
| `the_eleven_have_their_argument_counts` | the fewest and the most arguments of each of the eleven (22 rows) |

The six rows added after the dry run are the last six of `scripts/rows.tsv`:
the hold at 2^-200 in `shares`, `XNPV`'s error among the dates, and written as
the values or as the dates, and two terms of the interest.

Without a row: the bounds 0.34 (the series near 0) and 2^-600 (the scaling of the
smallest rates). Moved to 3.4 and 2^-900, `what_a_loan_pays_is_the_nearest_double`
still passes. They choose a way of working, not a value.

`recalculate`: `finance_each_of_the_11_is_computed_and_written` and
`finance_each_argument_feeds_its_call` (every argument, and a cell in each area).

## Where the code departs from the note

1. The cumulative two use `precise::paid` and `shares`, not two new methods of
   `Growth`: the form above has no term that cancels.
2. `DB`'s rate is rounded to 15 places and then to 3. `1 - 0.9995` is a hair under
   0.0005 in doubles, and one rounding gave 0.000 for 0.001. The test tries
   all 1000 halves.
3. `MIRR` above -1 takes the reinvestment rate out of the root (`with_root`).
   Else a large rate lost every digit (at 1E17: 0 for 1.5) and a long flow passed
   the doubles.
4. `XNPV`'s order: an error written as an argument, then the counts, then the
   cells, then the rate of 0 or below.
5. The driver takes each rule out on the host alone, not on both targets. The
   tests pass on both, and the 65678 answers are the same bits.
6. New: two `debug_assert`s in `Growth`, that a rate is above -1 and a root's
   number above 0. Release builds do not have them.

## Limits, written in the modules

- A step past the doubles is `#NUM!`, or 0 where it is a divisor, though the
  value itself is neither: `SYD(300,75,1E299,2)` is 0.
- `SLN`, `SYD`, `DB`, `DDB`, `ISPMT`, `MIRR` and `XNPV` are plain doubles around
  the powers. Where terms cancel, last digits go: `DDB` in the period that reaches
  the salvage, `MIRR` near 0, `XNPV` where flows cancel. No nearest double is claimed.
- `EFFECT` and `NOMINAL` can lose digits at rates near the least doubles, and
  amounts near the least doubles lose digits in all.
- The independent check of CLAUDE.md is not made; it came with the logged run in P1.

## ASKs

1. Are the six departures accepted?
2. The dry run was not clean. Is the trial of the mended lanes enough for the word
   to the logged run, or do you want a second dry run first?
3. With that word, the independent check and the record commit?
