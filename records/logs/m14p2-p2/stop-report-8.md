# M14 part 2 P2: stopped by the fourth independent check (specs/0075, ruling R 7)

The rows and the fourth logged run are clean. The fourth check then found a value wrong outside every limit the modules state. By ruling R 7 that
stops the phase, so no record is committed. Nothing is pushed, and the code is not changed since adc11cf.

## Done under ruling R

- 54cd615: ruling R, the spec at sha256 39184f8535f21242c3479a4acce5f93c73c7037861847660c4798a37757d3278.
- adc11cf: `KURT`'s older order (the trial of ruling R 3), the words of the limits, two tests, a row. Tip, tree clean, 40 over 39461a2.
- The rows alone at adc11cf: 591 as expected, 0 not, 0 FINDING. `<phase>/rows5/run.log`, sha256 9629fb0b8d0367ddc5ffbe32fee585003e3d1d0195610810d439ffe71a26849d.
- The ONE logged run at adc11cf: 843, 0, 0, exit 0. `<phase>/logged4/run.log`, sha256 a52ccfe0dbf527512139aa3ff39d6244d72f4e22e53ea3258155008b58541f99.
  The driver of both: 602a7aa66b1ef0498573ec0749837bdde56ac447c198d50a2feb768118539de1.
- The check: `<phase>/check4/answer.md`, sha256 4b9f469789516be8e8be8c4f7608e07d8a9cbd7d862bcbb51118aa9cc2ea8f97. The draft record: `<phase>/record`.

## Wrong outside every stated limit

Given again through the evaluator: `<phase>/check4-values.log`, sha256 02cf1848bf0a0f1c5ccd70a90e2de7f2fba8a74754b395e16b5cd4e361c298b4.

| Call | 39461a2 | adc11cf | True |
|---|---|---|---|
| 1. `FORECAST` at 1E308, ys 1, 2, xs -1E308, 0 | - | `#NUM!` | 3 |
| 1. the same pairs, the other one first | - | 3 | 3 |
| 1. `FORECAST` at 9E307, ys 1, 2, 3, xs -9E307, -8E307, -7E307 | - | `#NUM!` | 19 |
| 2. `INTERCEPT`, ys 1E-150, 2E-150, xs 1E200, 2E200 | 1.5E-150 | 1.5E-150 | 0 |
| 2. `INTERCEPT`, ys 1.5E308, 1.7E308, xs 9, 10 | `#NUM!` | `#NUM!` | -2.999999999999993E+307 |

1. `line_at` takes x less the first x of the list, and that passes the doubles where the two lie near opposite ends. It has done so since d85c312. The words
   on numbers too far apart speak of the list's own numbers, and x is not one. It needs an x and a first x of opposite signs, together past 1.8E308.
2. `numeric.rs` says that very large and very small numbers "pass the doubles only where the result does". For `INTERCEPT` that is false: its slope falls below the
   doubles in the first call, and its product passes them in the second. The next sentence states ruling L 2's plain last step, but not this cost of it. The
   published 0.4.0 gives the same two results.

## Under a stated limit, or words that are false

3. `FORECAST` at -2^110 over xs -1, 0, 1 and ys -2^-110, 3, 2^-110 is 1; the true value is 0, and 7bacec2 gave 0. The slope is given as 0 (ruling Q 2). `List`
   says that a line's value is 0 "wherever the numbers' own value is 0". For `FORECAST` that is false where its slope is given as 0.
4. "Three kinds of value move from 0.4.0's" is false, in the draft README and in ruling R 5. Last digits of ordinary numbers move too, with no fault and nothing that
   cancels: `VAR(3.96,5.15,6.32)` goes from 1.3924333333333343 to 1.3924333333333336. The check counts 2111 of 4999 lists for `VAR`, 3192 for `CORREL`.
   The new value is the nearest double, but for `INTERCEPT`, where 364 of 2084 moves go further from the true value.
5. "Some 10^-30" is too small for `KURT`, 1.7E-29, and `SKEW`, 8.9E-30. "About 10^-14" is a little short: 7 results in 27.8 million miss a last digit above
   it, the highest near 5E-13.
6. `statistics.rs` does not say that numbers further apart than the largest double give `#NUM!`; `AVEDEV` of -1.7E308, 0, 1.7E308 does.
7. The README: `SLOPE` 0 of 0.4.0 over three xs of 0.1 needs its ys named, 1, 2, 3. Its list of the limits leaves out three that the modules state.

## What held

Every input of the three earlier checks is right or under a stated limit. In 27846000 results of a sweep every true 0 of the functions under the rule is 0, the bits are equal
on both targets, and nothing but finding 1 is wrong outside a limit. `KURT` is 7bacec2's over 1200000 pairs of lists but where it is 0. The bound of `STEYX` over
decimals holds over 1296000 lines. The check answers YES to its first and second questions, PARTLY to the third (4 and 7).

## A trial for finding 1, not committed

`<phase>/fix-5-trial.diff`, sha256 b2fa54ae458c79e41f1069bc63aeeabf5641211336c7390394009841be4f265a. Where the difference passes the doubles it is taken by halves, which are exact for
numbers of that size, and doubled after the scale. In a copy the four calls of the check are 3, 3, 2.8 and 19, and the 515 tests pass on the host. I ran no i686,
no rows and no sweep on it. No other path changes.

## ASK

1. Finding 1: take the trial, with a test of the four calls and a row? I recommend it: it is a few lines, and it leaves no limit to state. The other way is one more sentence.
2. Finding 2: state it as the cost of ruling L 2's last step? I recommend it: the published value does not move, and Excel's intercept-2 needs that step. A case for part 4.
3. Finding 3: a sentence in `List` and `line_at`, and a case for part 4.
4. Finding 4: four kinds of move, in the README and the changelog's sentence: the two faults; last digits, of ordinary numbers too; and a value that is itself a rest of rounding.
   This one matters to users more than the others: a `VAR` over ordinary numbers can differ from 0.4.0's in its last digit.
5. Findings 5 to 7: words, corrected with the rest: "some 10^-29", "about 10^-12", the sentence in `statistics.rs`, and the README.
6. The runs, if 1 is taken: the commit, the rows, a fifth logged run. Does a fifth check follow, and may it be held to the diff since adc11cf and the limits whose words changed?
