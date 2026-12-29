# Milestone 14 part 2 P2: twenty-three functions of statistics, and two faults of 0.4.0 (specs/0075)

Rulings J to S. `emend-calc` computes 219 functions, 23 more: `AVEDEV`, `DEVSQ`, `GEOMEAN`,
`HARMEAN`, `TRIMMEAN`, `SKEW`, `KURT`, `PERCENTRANK`, `STANDARDIZE` (`eval/statistics.rs`),
`STDEVA`, `STDEVPA`, `VARA`, `VARPA` (`eval/aggregate.rs`), `PEARSON`, `RSQ`, `STEYX`,
`FORECAST`, `SUMX2MY2`, `SUMX2PY2`, `SUMXMY2` (`eval/numeric.rs`), and `COVAR`, `FISHER`,
`FISHERINV`, second names of `COVARIANCE.P`, `ATANH` and `TANH`. Excel was not asked about
them: part 4 does that.

`<phase>` is `<home>/.cache/emend-build/m14p2-p2`. Line numbers are `run-5.log`'s where no other
file is named.

## The two faults of the published 0.4.0, mended in ec8b926

1. `VAR`, `VARP`, `STDEV`, `STDEVP` and `SUBTOTAL` 7, 8, 10, 11 (and 107, 108, 110, 111) lose
   digits for numbers far from 0 and close together. `VAR` of 100000000.1, 100000000.2 and
   100000000.4 is 0.02333333502213164; 0.4.0 gives 0.023333334028720842.
2. The product of two spreads can leave the doubles, and a plain mean can miss equal numbers.
   - `CORREL` of 1E150, -1E150, 3E150 with themselves is 1; 0.4.0 gives 0. Of 1E-81, 2E-81,
     4E-81 it is 1; 0.4.0 gives 1.049746552060079.
   - `SLOPE` and `INTERCEPT` over three xs of 0.1 are `#DIV/0!`; over ys
     1, 2 and 3 0.4.0 gives `SLOPE` 0.

The values of 0.4.0 are those of the code at 39461a2, which holds 0.4.0's code of these functions.

Beyond the two faults a value of these functions can differ from 0.4.0's (ruling S 4, which withdraws R 5's count):

- In its last digits, for ordinary numbers too. `VAR` of 3.96, 5.15 and 6.32 was 1.3924333333333343 and is 1.3924333333333336
  (`check-4-values.log`). The fourth check counted moves in 2111 of 4999 lists for `VAR` and 3192 for `CORREL`. The new value was the nearest
  double each time, but for `INTERCEPT`: 364 of its 2084 moves go further from the true value (ruling L 2).
- A value that is itself a rest of rounding can move by more, or become 0. `CORREL` of 46000 to 46005 with 0, 0.7, 0.9, 0.2, 0.6, 0.2
  was 3.388776457598829E-17 and is 1.694388228799414E-17 (`check-3-values.log`). Over decimals, a result that is 0 as the numbers are written can be 0 before and a small number
  now, or the other way (accepted for P2 with a condition for part 4, ruling O 2). Of 300 pairs
  of lists of one decimal, 34 and 5; of two decimals 22 and 3; of whole numbers 0 and 2. The largest such
  number, over one decimal and over two: `CORREL` 3.8E-16 and 3.2E-15, `SLOPE` 1.7E-15 and 3.7E-14,
  `COVARIANCE.P` 1.2E-17 and 1.9E-17 (`decimals-4.log`).

One value that 0.4.0 has right is lost, under the limit of ruling P 1 (ruling R 1): where numbers of one list lie more than about 10^30
apart. `COVARIANCE.P`, `CORREL` and `SLOPE` of 1, -1, 1E-40, -1E-40 with 0, 0, 1, -1 are 0; the true values are 5E-41, 1E-40 and 1E-40.

## The commits, on ad69a36

- bf26eef, 967b482, c0e4771, 6e89dd2, 5451e8d, 3ef5a38, 2bdd189, 54cd615, a23162f: the rulings K, L, M, N, O, P, Q, R and S.
- 24f7331: two comments (ruling J 2).
- ec8b926: the fix, with its tests.
- d85c312: the 23, with theirs.
- 45ee742: two tests (ruling M 2 and 3). No code.
- 7bacec2: the first remedy (ruling N 1), with its tests and reference lists.
- a9cde2c: the second remedy (ruling P), with its tests and `zeros.txt`.
- adc11cf: `KURT`'s older order of products, and the words of the limits, with two tests (ruling R).
- dcd7f33: `FORECAST` where x less the first x passes the doubles, with a test, and the words of the limits (ruling S).

## Four logged runs that were clean, and what they did not see

1. At 45ee742: 681 as expected, 0 not, 0 FINDING, exit 0 (`run-1.log`). The first check then found wrong values:
   - `CORREL`, `SLOPE`, the covariances, `KURT` and `FORECAST` gave some 1E-32 where the true value is 0 over
     small whole numbers; at 39461a2 the first three gave 0.
   - `TRIMMEAN` gave `#NUM!` for a mean from about 2^997 up.
   - No list of the run's references held a true 0 that needs a mean with a fraction: they were random doubles.
     None took `TRIMMEAN` near the top.
2. At 5451e8d, the code of 7bacec2: 749, 0, 0, exit 0 (`run-2.log`). The second check then found:
   - `STEYX` over large whole numbers on a line gave a small number, not 0. The run's lines had xs of 1 to 80.
   - `CORREL` and its like gave some 1E-33 over some decimals where the doubles' own value is 0.
   - `TRIMMEAN` of 1E308, -1E308 and 1E-10 lost digits it had at 45ee742.
   - One line of that run, over one decimal below 1, had 10 true zeros not given as 0 and 87 results that were not the nearest
     double. No report named it.

3. At 2bdd189, the code of a9cde2c: 828, 0, 0, exit 0 (`run-3.log`). The third check then found:
   - The lost value above, which the module's words for the limit did not cover.
   - A false sentence: that `STEYX` over decimals on a line is below 10^-15 of the ys. Where the xs are near 1000 and the ys small it is more. The
     value is the doubles' own. The run's lines had xs of 1 to 80.
   - `KURT` had moved from 7bacec2 in last digits, by a changed order of two products.
   - The words for the limit of the mean had been taken out.

4. At adc11cf: 843, 0, 0, exit 0 (`run-4.log`). The fourth check then found:
   - `FORECAST` gave `#NUM!` for a value a double holds where x less the first x of the list passes the doubles: at 1E308, ys 1, 2 over xs
     -1E308, 0, the value is 3. No list of the run had an x across 0 from a first x near the top.
   - `INTERCEPT`'s last step costs it at the ends of the doubles, as in 0.4.0, and the module's words said otherwise.
   - False words: on the moves from 0.4.0, on a line's value that is truly 0, and on the sizes of the limits.

Each time the phase stopped with no record (rulings M 7, O 5, Q 8 and R 7).

## The rule that ends it (ruling P 1), and its limit

Each sum of products over a list carries a bound of its error, worked from the operations of a pair and the sizes of the
terms, not fitted to a sample. A result no larger than its bound is 0: the covariances, `CORREL`, `PEARSON`, `SLOPE`,
`RSQ`, `SKEW`, `KURT`, the rest of `STEYX`, `FORECAST` and its slope. The working stands in `stop-report-6.md`.

- Three fresh sets, 524695 values against exact fractions: each of 28606 true zeros is 0, and the largest error is 0.063
  of its bound (7580, 7601 and 7622). With a thousandth of the bound, 894 true zeros are missed (7643).
- No result of those sets differs from 7bacec2's but to 0, or where `FORECAST`'s slope is given as 0. `KURT` has 7bacec2's order of products again.
- The limit: a true value that is not 0 and lies below the bound is given as 0. Over xs 0, 1, 2 and ys 1, 2^50,
  1 + 2^-52 the covariance is 2^-52 / 3, and is given as 0.
- `FORECAST` with its slope given as 0 is the mean of the ys, and can move in a last digit from 7bacec2's (accepted, ruling Q 2).

## The fifth logged run

From 03:16:27Z to 03:38:01Z, 2026-12-29, at dcd7f33: 854 as expected, 0 not, 0 FINDING, exit 0
(7651). Before it, at the same commit, the rows alone had 600, 0. No dry run went between (ruling S 6). The driver differs from the fourth
run's by the two commits of ruling S, a row and a test. It reads the drive's free space at its
start (ruling Q 5, 699).

- The gate: nine PASS (1028 to 1047).
- Tests on the host and on i686: emend-calc 516, calc-survey 150, ref-survey 31 (1590 to 2599).
- The core's budget: 420120, unchanged (2728).
- The whole-workbook recalculation over copies of the 39: the base's output byte for byte, but
  for 630 lines of 78 functions and a class, each 0 or `unproven` (7264, 7267). No count of
  agreement fell. The corpus equals its manifest before and after (7270).
- The older cases: two values move (`moved.md`). Excel's 44 answers: 41 equal before and after
  (`excel-44.md`).
- 152 rules changed in a copy, each on both targets, and the counts of the 23 moved four ways:
  308 changes, and the named test fails each time (2731 to 6583).

## The values, and what is shown of them

- The claim is the same bits on the host and on i686 musl. Both give 573 lines of reference values, 20
  checksums, 119 lines of kinds of lists and 32 of true zeros, made by Python 3.14.4 (`fractions`, and `decimal` with
  libmpdec 2.5.1 at 90 digits) and made again in the run (7423 to 7487).
- The aim is Excel's value, and the nearest double where Excel has not answered. `INTERCEPT`'s
  last step stays in plain doubles for that reason: intercept-2 is Excel's 0.19999999999999996.
- Small whole numbers: every list of three from 1 to 6 beside every other, and 40000 pairs of lists of 3
  to 12 numbers from 1 to 5 and from -33 to 100. Each true 0 is 0, and each other result the nearest double.
- Pairs of lists of one and of two decimals, 60000: each of the 3013 true zeros of the doubles is 0. Lines of whole
  numbers to 10^8, 48000: `STEYX` is 0.
- Five fresh sets of lists, 713320 results of seventeen functions: none wrong (7497 to 7509). With the second double of
  the mean dropped, 4661 of 142664 are wrong (7515).
- Fresh lists by kind: over whole numbers, over two decimals and near the top every result is the nearest double (7529).
  Over one decimal below 1, 87 of 50462 results are not, and each of the 152 true zeros is 0 (7523).
- The limits the module states: a value halfway between two doubles; terms that cancel to less than about 10^-14 of
  their size; a result below 2^-1021, `GEOMEAN`'s too; a value below its bound, given as 0; and a mean of numbers that
  cancel to less than about 10^-30, which can have no right digit. A bound is some 10^-29 of what the widest distances give, for `KURT` up to
  some 10^-28, and last digits can be wrong below about 10^-12 of the same, for `KURT` below some 10^-11. A number further from the first than the largest double gives `#NUM!`. `STDEV` and `STDEVP` are
  `#NUM!` or 0 where the variance leaves the doubles (L 6). `FORECAST` can be no number at an x more than about 2^950 widths of the xs away.
- One limit for the ends of the doubles (ruling S 5): where a number, a distance between two numbers of a list, or a result on the way lies above
  2^900 or, not 0, below 2^-900 in size, a result can be `#NUM!` or lose digits.
- `HARMEAN`, `STANDARDIZE`, `PERCENTRANK` and the three sums are in plain doubles, not the
  nearest double: `HARMEAN(4,7,2)` is 3.3600000000000003.
- `PERCENTRANK` cuts its rank by a long division in 64 bits. No 128-bit division is linked (7407).
- `STEYX` of points on a line, xs from 1 to 80 before they are divided for decimals: 0 over 2400 lines of whole numbers and over
  4800 of decimals. With xs near 1000 and 10000, 0 over 4800 lines of whole numbers; over 9600 of decimals a rest of at most 7.24E-17 of the
  largest y and of the slope times the largest x, together (7543 to 7551).
- A function of spread keeps 24 bytes a number and a function of pairs 64 a pair, by the types
  and not measured. A test holds a list of 1048576 numbers on both targets.

What no test holds stands in `held.md`, with its reasons.

## Slips, and what the reports say that is wrong

- The accepted note promised a control that puts the standard library's exponential in `GEOMEAN`. The first
  runs left it out and no report said so; the first check found it. It is row 33 now (4392).
- `stop-report-2.md` gives the two roots of `CORREL` no value that tells them from one root. There
  is one (`held.md`).
- `stop-report-2.md` says that the -0 to 0 of `FORECAST` and of `TRIMMEAN` shows nothing. Each fails a
  test when taken out, and has a row (95, 96).
- `stop-report-2.md` gives the largest rest of `STEYX` on a line from a trial with no log. The figures above
  replace it.
- `stop-report-4.md` did not say that the first remedy's scale costs `TRIMMEAN` small numbers beside large ones that cancel, though it was
  known when the remedy was written. It is value 3 of `stop-report-5.md`.
- `stop-report-4.md` says the new numbers over decimals are the doubles' own value but for last digits. The second check
  showed pairs whose own value is 0. It also left out the line over one decimal named above.
- The text of 7bacec2 said that points on a line give 0 over whole numbers, with no bound. That was false there; a9cde2c corrects it.
- `stop-report-6.md` did not name the change of `KURT`'s order of products. A result that changes and that no report names is a slip.
- The text of a9cde2c on `STEYX` over decimals was false too, and its words for the bound's limit did not cover numbers far apart. adc11cf corrects both.
- Ruling R 5's three kinds of move, and the draft record's, were false: last digits of ordinary numbers move too. No sweep over ordinary numbers had been read for it.
- The words of adc11cf gave the bound as some 10^-30 and the last digits as 10^-14, both too small for `SKEW` and `KURT`, the second for one
  `CORREL` too. dcd7f33 corrects them, but not far enough for `KURT` (below).
- The first check had asked for `GEOMEAN`'s limit below 2^-1021. It was passed over until the second asked again.

## The checks

The first is `independent-check-1.md`, of 45ee742. The second is `independent-check-2.md`, of 5451e8d.
The third is `independent-check-3.md`, of 2bdd189; its findings are given again in `check-3-values.log`.
The fourth is `independent-check-4.md`, of adc11cf; its findings are given again in `check-4-values.log`.
The fifth is `independent-check-5.md`, of dcd7f33, held to what changed since adc11cf and to the limits whose words changed.

It found no value wrong outside a stated limit, so the phase closes (rulings R 7 and S 6). It answers YES to its three questions. What it found is under a stated
limit or is a matter of words. The code and its words are not changed for it. The values are given again in `check-5-values.log`, and each point is listed for part 4:

1. A list whose first number is the largest double itself can give `#NUM!`: `AVEDEV` of 1.7976931348623157E308 and 3E307 does, and the other way round it is
   7.488465674311579E+307. A step inside the exact sum of two doubles passes the doubles. The limit of ruling S 5 covers it.
2. "Some 10^-29" in `precise.rs` is short for `KURT`: a true 6.19E-29 is given as 0, and its bound goes to 9.5E-29 over up to 12 numbers. "Some 10^-28" would hold.
   "About 10^-12" is short for `KURT` too, by about ten times.
3. `numeric.rs` names two costs of `INTERCEPT`'s last step, "the same as in 0.4.0". There is a third: where the slope itself passes the doubles the result is `#NUM!`. Over
   ys 1E200, 3E200 and xs -1E-200, 1E-200 the true value is 2E200; 0.4.0 gives `#DIV/0!` there. The limit of ruling S 5 covers it.
4. `numeric.rs` does not say that `INTERCEPT` takes a slope below its bound as 0. `List` states it for the slope.

This README and `part-4-cases.md` were corrected after that check read them: "not 0" in the limit of ruling S 5, the sizes for `KURT`, the `CORREL` beside `SKEW` and `KURT`, and
the cases of these four points. The check's words on them are of the draft.


## The files

| File | What it is | sha256 |
|---|---|---|
| run-1.log | the first logged run, at 45ee742 | 30cddf247ec84cbc5018101fdf402f129473086ff3971e7ff2f9c969447fc3a4 |
| run-1.sh | its driver, also rows-2.log's | 6eaa536b37bfb26b5539be6494b1586e332a74c30b0aa5904e54cf6d8214d9a5 |
| run-2.log | the second logged run, at 5451e8d, the code of 7bacec2 | ec1bd488c1dd382a420322e05ca366a583fd8dba4d5b83387eaae4c7c51ff35e |
| run-2.sh | its driver | 39ceb65dcdd785638442f16976c3e82c588d48417ae40b616f2f9324efdcc4a5 |
| run-3.log | the third logged run, at 2bdd189, the code of a9cde2c | c9e80aa96d317c0c9a74db1540cda0cdbe61dbff6e85eb469a5867a6597bebb7 |
| run-3.sh | its driver | 9dc8871598afb9026a444a0be0171e417359ce3d0f98b356b91d04c73532e845 |
| run-4.log | the fourth logged run, at adc11cf | a52ccfe0dbf527512139aa3ff39d6244d72f4e22e53ea3258155008b58541f99 |
| run-4.sh | its driver, also rows-5.log's | 602a7aa66b1ef0498573ec0749837bdde56ac447c198d50a2feb768118539de1 |
| run-5.log | the fifth logged run, at dcd7f33 | d643d403fd4cebae1daaa3608996c9b6f9402b5a27077a03af30ea5f6d314a5f |
| run-5.sh | its driver, also rows-6.log's | 9e909ff82b79afbfd0598e6defac3dc7edd89d3d5fc989aadad2ea15dd2ed56b |
| dry-1.log | the dry run at d85c312; it prints its driver | d0e6633a8bbaa52735246acbfa2ecc47e6fd8c30e2baa0f6b9c820ce8c6293a7 |
| dry-2.log | the dry run at 7bacec2; it prints its driver | 828ada131bb84870390b534852ef80ddab75aaa4feb721a55459b1cf41907545 |
| dry-3.log | the dry run at a9cde2c; it prints its driver | 017d2111d38e113c908767b56c1502affe93f0ab4bdec7326eae9813a0e4da8c |
| rows-1.log | the rows alone, at d85c312 | 8a8774a9ac24e4d6ae77c2b87620dab613f6b71badd685c3f2ed02a3a15d1e9e |
| rows-2.log | the rows alone, at 45ee742 | 6530421688497ce750e0170111c102886fb4a2fd975f40ea7f81b940f0724121 |
| rows-3.log | the rows alone, at 7bacec2 | c767139ceae13bcfe8709c3acfd62f631174f91db6e96e25a71f99acf4e1c1eb |
| rows-4.log | the rows alone, at a9cde2c | 220fb22564992ae0b04ef6adb079b6bc2ca92c746f2f7b1e7474a414b2eeea2e |
| rows-5.log | the rows alone, at adc11cf | 9629fb0b8d0367ddc5ffbe32fee585003e3d1d0195610810d439ffe71a26849d |
| rows-6.log | the rows alone, at dcd7f33 | 6154c967db6d193c4b021bcfd5cce8d7766d1082d9612819cdba1bbffd3d1344 |
| design-note.md | the note ruling K accepts | 1b779e39100f0a527bba2082d7c167ca1f7401730f3d113d2944089b4d90f4d1 |
| stop-report-1.md | the stop before the fix: intercept-2 | 09cd770b0db3c1e76ea91ca1fe5b5145df722a3860fec50e357d9db8ddba5513 |
| stop-report-2.md | after the first dry run | b1ca5df528fb10e5fa77df54e5115c26a16cea92f116fb9e7813f7d533d16cf7 |
| stop-report-3.md | the stop by the first check | b6a324cff9bc0ab8a60aa73fd5546fad75394cb4524a66fcd146fad10c732dce |
| stop-report-4.md | after the second dry run | fbaf8cbf8a0dbb6253332abfcb8a8e56752c63838b7e00edbd63a4795d01301e |
| stop-report-5.md | the stop by the second check | c7ef4cb951156525f191cfd5d15c63532bd92d5264b32501bc60e7489ac3e38b |
| stop-report-6.md | after the third dry run, with the bound's working | ce061c12b47e51d147f9f226569d59351391d44ea25d72b3b05b1f34cb10c2fd |
| stop-report-7.md | the stop by the third check | b718a298845074d88ae481b0cb9c7d4dd959fe9ebbe8e3f318ceddb5e4df152e |
| stop-report-8.md | the stop by the fourth check | f14f3ee58a8b820b8a2a47052f35d7c43249118814bc9214b09f1578808c5b6c |
| fix-draft.diff | the first draft of the fix, which moved intercept-2; not committed | a145fe5f189fbb922318d9506d740861b53caaf93e64ad91b76d58303a98886b |
| fix-1.diff | the test for two zeros, in 45ee742 | f0a32d7130a46093417af85d0810541518dfa39e30b237acee2a2b187a9c0a12 |
| fix-2-trial.diff | the trial of the remedy, before 7bacec2 | 519ebe31e7affab1422921da2b5a527006b50bb998b925c435c07cdc482cb537 |
| fix-3-trial.diff | the trial of TRIMMEAN's scale, in a9cde2c | dff40663d89207816ebeacabf9eec5490feb74d4bfe34bf4aca013ad140639ca |
| fix-4-trial.diff | the older order of KURT's products, in adc11cf | 3197af1b0cb098a9d34a32be1f38ce5f20d4e997de6791457be9f4a1d31e94aa |
| fix-5-trial.diff | the trial of FORECAST's distance by halves, in dcd7f33 | b2fa54ae458c79e41f1069bc63aeeabf5641211336c7390394009841be4f265a |
| moved.md | the older case values that move | 4f5b34508a6d6ad0fc1140c0c4a897d04cea16735114a1114ba5ae0306b277a7 |
| excel-44.md | Excel's 44 answers beside both codes | 727c3c2f490d336cf342bee6609427d8aeeef7df2a13c408914e7f6db46ecf45 |
| sizes.md | the sizes | 56b12924709fc80046d5ab0374fe5d27f0f531c9410b7a040a23a6f8ec3d90fc |
| held.md | every branch: held by a row, by a test, or by nothing | 4a2fc8440d7e7707fbe4aa0870a820b6bfcdb32005ee853d00aa52b26450748a |
| vary-1.log | what no row held at d85c312, each taken out | a36b6d90f8b36f43dc3840abf1b5bd3fef6d552760b3b26e68a78b79559689a4 |
| vary-2.log | the same at 7bacec2 | 071768d2bdc5cf2aeb1caa7d60bd50dc773dd3d4666f2c4b85f7f00436c544ed |
| vary-3.log | the same in the code of a9cde2c | 7f2b004d1f16d4d1082b228d1efc48a13aeb94d3f45eec0470e9979696ef64a8 |
| vary-4.log | the same at adc11cf, with the count of the tests | f851b077a7da60c677264a5d00ff644b39bcd150c6529b319f730c8be141de8a |
| vary-5.log | the same at dcd7f33 | c93b48d6d8bca90509df0b20ad1839734f6964c15639530b2835461873dafbe5 |
| decimals-1.log | a true 0 over whole numbers and decimals, at 39461a2, 45ee742 and 7bacec2 | 73529beebf37e5dc3f223a9b8f9e7527429d5779ae4f52bb2ce52d8879a195ee |
| decimals-2.log | the same at 39461a2, 7bacec2 and a9cde2c | 38b26ff090c082f13e41a97c6bb3d75ed70352abacd775c257dd3a0f4fd2f3c8 |
| decimals-3.log | the same at 39461a2, a9cde2c and adc11cf | b61474a344f2bf57004e042b340b2bd20f5fed531bf921f58492991e1c2a3bed |
| decimals-4.log | the same at 39461a2, adc11cf and dcd7f33 | 36ffb463820cac20e2315441076fa22723742ac9a94dfbc5aedcb0c249ae9259 |
| part-4-values.log | the evaluator's values for part-4-cases.md | 35e91a34d8acb5c122f4c9b6110a6b219ce6d6d24ace876e3868b8672a8fdfc0 |
| check-3-values.log | the third check's findings again, at 39461a2, 7bacec2 and a9cde2c | 6d7d4e800bf1f5cd6168b5cfa267f1c636bca7cc1aad0c077a138e45d47ec0b2 |
| check-4-values.log | the fourth check's findings again, at 39461a2, adc11cf and with the trial | 02cf1848bf0a0f1c5ccd70a90e2de7f2fba8a74754b395e16b5cd4e361c298b4 |
| part-4-cases.md | the cases for Excel | 1e3bf136f440e7adc5e9c2c68f453afcab15896da677595c6a319540ee1b180d |
| check-5-values.log | the fifth check's findings again, at 39461a2 and dcd7f33 | 868c4e664c52d2838850b03aa87b02144f03c1172363109ac05869083368dcae |
| independent-check-1.md | the first check's answer, verbatim | 87bc37b8d3622c35ee1efe6f215ddf4dc33d19564a828cadc8163de1eaff1551 |
| independent-check-2.md | the second check's answer, verbatim | 734ee0059dc913ed573ff59e539d6df3e09e9192d08b1a35c4bd43dd9c581b54 |
| independent-check-3.md | the third check's answer, verbatim | 0d0cc6f35a5780830aa4fb2cc5a3333133fdee49ef1a016ee5d31c516f6132ec |
| independent-check-4.md | the fourth check's answer, verbatim | 4b9f469789516be8e8be8c4f7608e07d8a9cbd7d862bcbb51118aa9cc2ea8f97 |
| independent-check-5.md | the fifth check's answer, verbatim | 0cbc4b8d9a7d7fb74593f95e663f867def42fb26563f27a0705818749ac4d5cc |

The reference makers are not recorded; the driver holds their sha256. Microsoft's saved pages
are not recorded (ruling C 4).
