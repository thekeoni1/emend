# M14 part 2 P1: the stop report after the dry run of ruling D (specs/0075)

The dry run is clean: 325 checks as expected, 0 not, 0 findings, exit 0. Two
branches of `whole.rs` are held by no test or row (ASK 1). Nothing is pushed.

## The commits, on the record 0f32ae5

- a4ca8b9: ruling D, the spec at planning's sha256.
- c058210: items 1, 3 and 4.
- 868ca17: item 2.
- dbd7493: one comment of c058210 named asinh, where it could be read as asin. No code.

## The run

`<phase>/dry3/run.log`, 4132 lines, sha256
235f9250e5239cc54f306144d3833d2f954beb5ab11ee6bfc4248e2d497769b8,
07:17:32Z to 07:38:39Z on 2026-12-28, at dbd7493. Driver
`<phase>/scripts/m14p2-p1-run.sh`, sha256
cf8d2369b56a67f0fcc8cc88a886f0d4289e9036972a0fede1e4e207e7363de5.

- The gate: nine PASS. Both targets: emend-calc 455, calc-survey 150, ref-survey 31. Core budget 420120.
- The 39, on copies: no count changed; the manifest holds before and after.
- 0068, 0069, 0070, 0074: every value is the one of 39461a2.
- 349634 values of COMBIN and PERMUT: 0 not the nearest double.
- 85 rows, one of them on i686 too, and the 24 counts moved four ways: 90 changes.

## The rows at the last commit, by command (item 6)

`RUN_DIR=<phase>/rows2 bash m14p2-p1-run.sh rows dbd7493`: every row holds. The log
(sha256 16ca885570b930390615b3eea23dd2cfbb20cbbd837a2e81b4a337d7acee068c)
has 201 as expected and 1 not, exit 1. The one is no row: the look at origin's
main failed, "Could not resolve host: github.com" (its line 638). The
dry run read 39461a2 there (line 639). I did not run the rows again apart from the dry run.

## Item 1

The head of `precise.rs` says that the result is not the nearest double for every
input, and which inputs of `atan2` are known to miss it.

## Item 2: the code of the four rules is unchanged

| Rule | Test | Row |
|---|---|---|
| ATANH below -1 | the_hyperbolic_and_their_limits: -1.5 and the double next below -1 | 44 |
| the one factor of RADIANS | degrees_radians_and_sqrtpi: 3, 6 and 12 | 45 |
| COMBIN by the smaller count | fact_combin_and_permut_and_their_limits: COMBIN(1E10,9999999999) | 46, out of 60 seconds |
| the exact difference past 2^53 | factorials_combin_and_permut_are_the_nearest_double: two numbers more in the table | 47 |

## Item 3: each branch the check names

By the check's 228790 inputs (its two scripts, run again) and the 504 reference
values of 96ab708: 229294. `<phase>/d-trial/vary.log`, sha256
0ffd8a5ac4267f6cf812674a1c6f8cba7c24c2251cc597ba2c9489988e932866,
gives the results that differ without each branch.

| Branch | Results that differ | What was done, and why |
|---|---|---|
| 2^-27 in sin, tan, asin, sinh, tanh, atanh | 0, each alone and all six together | out |
| 2^-27 in asinh | 288 | stays, held by the table; row 51 |
| sinh's series below 0.3 | 481, once the 2^-27 branch is out | stays, held by the table; row 52. It showed no difference before, since that branch hid it |
| tanh's series below 0.3 | 490, the same | stays, held by the table; row 53 |
| 2^-60 in angle | 201 | stays; two values added to the table; row 48 |
| the second term of a large asinh and acosh | 2 | stays; values added for each; row 49, its sign row 50 |

The table has 510 values. None of the older 504 moved when it was made again.

## Item 4

"60 digits" is 90. The bound of a factor is given as about 2^997, in `whole.rs` and at
`product` in `precise.rs`, whose words had the same bound of 2^996.

## Every branch, with what holds it (item 6)

`precise.rs`, by the rows of the driver:

| Branch | Row |
|---|---|
| Pair::sqrt, a number not above 0 | 54 |
| series, its loop | 37 |
| sine_cosine, the four quarters | 55, 56, 57, 58 |
| exponential, its loop | 59 |
| angle: the steeper side | 60 |
| angle: a quotient below 2^-60 | 48 |
| angle: large numbers; small numbers | 39; 40 |
| angle: y below 0; x below 0 | 61; 62 |
| half_sums, the stop at 2^-1000 | 63 |
| raised, two steps | 64 |
| sinh: below 0.3; from 1000 | 52; 65 |
| cosh from 1000 | 66 |
| tanh: below 0.3; from 1000 | 53; 67 |
| inverse, above 1e8; its second term | 38; 49, 50 |
| asinh below 2^-27 | 51 |

`angles.rs`:

| Branch | Row or test |
|---|---|
| an argument's error | 68 |
| a boolean to SQRTPI | 13 |
| the domains of SIN, COS, TAN | 1, 2, 3, 4, 69 |
| of ASIN and ACOS | 5, 6, 70 |
| of ACOSH; of ATANH | 7; 8, 44 |
| ATAN2(0,0), each half of its condition | 9, 71, 72 |
| the function to its routine, 16 arms | recalc::tests::p1_each_of_the_24_is_computed_and_written; ATAN2's order 10; the factors 12, 45 |
| the last arm, another function | none: no call reaches it, the compiler asks for it |

`whole.rs`:

| Branch | Row or test |
|---|---|
| GCD and LCM to their own code | 73 |
| an argument's error; a boolean to QUOTIENT | 74; 14 |
| EVEN or ODD | 75 |
| FACT below 0 | 21 |
| COMBIN's three limits; the smaller count | 22, 23, 24; 46 |
| PERMUT's three limits | 25, 26, 27 |
| QUOTIENT by 0 | 31 |
| the last arm, another function | none: no call reaches it, the compiler asks for it |
| whole: a whole number kept; its 15 digits | 17; 16 |
| away: whole; 15 digits; from 2^53; below 0 | 19; 18; 20; 76 |
| choices: a count of 1 | 29 |
| choices: the largest result; by the step; the stop | 30; 78; 43 |
| choices: COMBIN's division | 79 |
| **choices: COMBIN's factors going up** | **none** |
| divisors: a boolean written | 15 |
| divisors: a number below 0; from 2^53 | 32; 33 |
| divisors: GCD or LCM; a 0 before | 80; 81 |
| **divisors: a result already past 2^53 before the next number** | **none** |
| divisors: a multiple from 2^53; past 2^64 | 34; 82 |
| divisors: the error first; a 0 over a past result; no number | 83; 35; 84 |
| common, its loop | 85 |

A row holds a branch by the test it names, in the driver's table.

## What no test holds

1. `choices`, `let back = if divide { k - 1.0 - done } else { done }`. With `done` for both,
   COMBIN goes down as PERMUT does.
2. `divisors`, `|| past` in `Some(_) if zero || past => 0`. By reading, the 0 left there makes
   each later step 0 as well, and `past` stays set.

   With both taken out in a copy no test fails, and of 423600 values of COMBIN and PERMUT, numbers
   to 2^120, none is not the nearest double, as with the code
   (`<phase>/d-trial/back.log`, sha256
   15b8766e838832df3c36309b009677dc0c83d75fccf279e32f0113c6bd928385).
3. No branch, but three terms of `precise.rs` that the inputs do not need or that no test
   holds: the cube in `logarithm` and in `small_angle` (0 results differ), and the third
   quotient of `Pair::div` (3 results of cosh differ, none in the table).

## The sizes on i686 musl, bytes

| | recalculate not linked | linked |
|---|---|---|
| the 24, over 39461a2 | 13020 | 11644 |
| in the logged run at 96ab708 | 13196 | 11772 |
| own routines against std's in their place | -3326 | -3438 |

No 128-bit division, remainder or conversion is linked.

## ASK

1. Items 1 and 2 above are in `whole.rs`, which item 3 of the ruling does not name, so I left
   them. I recommend that both come out.
2. The third quotient changes results: I recommend one value of cosh in the table and a
   row. The two cubes I recommend out: they are some 1e-32 of the correction they follow.
