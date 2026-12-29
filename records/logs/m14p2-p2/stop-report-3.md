# M14 part 2 P2: stopped by the independent check (specs/0075, ruling M 7)

The logged run at 45ee742 is clean, and the independent check then found wrong values. No
record is committed. I gave its findings again through the evaluator at both codes: they are
right. Nothing is pushed.

## Done under ruling M

- c0e4771: ruling M. 45ee742: fix-1 and a value for the two roots of `CORREL`. Tests, no code.
- The rows alone at 45ee742: 488 as expected, 0 not. `<phase>/rows2/run.log`, sha256
  6530421688497ce750e0170111c102886fb4a2fd975f40ea7f81b940f0724121.
- The logged run at 45ee742: 681 as expected, 0 not, 0 FINDING, exit 0. `<phase>/logged/run.log`,
  sha256 30cddf247ec84cbc5018101fdf402f129473086ff3971e7ff2f9c969447fc3a4.
- The driver: sha256 6eaa536b37bfb26b5539be6494b1586e332a74c30b0aa5904e54cf6d8214d9a5.
- The check: `<phase>/check/answer.md`, sha256
  87bc37b8d3622c35ee1efe6f215ddf4dc33d19564a828cadc8163de1eaff1551. Its brief:
  `<phase>/check/brief.md`. The draft record: `<phase>/record`.

## The wrong values

| Call | 39461a2 | 45ee742 | True |
|---|---|---|---|
| `TRIMMEAN` of 1E301, 2E301, 3E301 at 0 | - | `#NUM!` | 2E301 |
| `CORREL` of 1, 3, 4 and 2, 6, 1 | 0 | -3.049882071311538E-33 | 0 |
| `SLOPE`, the same as xs and ys | 0 | -5.2825507046049895E-33 | 0 |
| `COVARIANCE.P`, the same | 0 | -8.217301096052206E-33 | 0 |
| `KURT` of 2 six times, 6 twice | - | 6.010368801683899E-32 | 0 |
| `FORECAST` at 0, xs 1, 2, 4, ys 5, 10, 20 | - | 1.4791141972893971E-31 | 0 |

The second to fourth are the gravest: a published 0 becomes a number, over small whole numbers.
The check counts 2749 of 11923 such pairs of five numbers.

Two causes:

1. The distance from the mean is held after a division by the count, which rounds. So sums that
   cancel over whole numbers leave a rest.
2. `plain_mean` adds the numbers unscaled, and a pair's product passes the doubles from 2^997.

Why nothing of mine saw it: the reference lists are random doubles, whose sums seldom cancel to 0;
no test held a true 0 that needs a mean with a fraction. I had written the limit in the module, and
did not try what it means for small whole numbers.

## The check's other points

- `CORREL`, `SLOPE` and the covariances move by up to about 1E-12 of the value where the products cancel
  to below a tenth. The new value is the nearest double each time. It is neither fault as worded.
- The accepted note, section 3, promises a control that puts the standard library's `exp` in
  `GEOMEAN`. I left it out, and no report of mine said so.
- The 7.1E-15 of `STEYX` and the 17500 lists have no recorded log.

## A trial of a remedy, not committed

`<phase>/fix-2-trial.diff`, sha256 519ebe31e7affab1422921da2b5a527006b50bb998b925c435c07cdc482cb537,
changes `eval/precise.rs` alone, on 45ee742. A list holds each distance times the count, `n x - sum`,
so whole numbers stay whole, and the division comes last. `KURT`, `STEYX` and `FORECAST` put
their terms over one divisor. `plain_mean` scales its numbers. In a copy:

- each call of the table gives the true value;
- of 31500 pairs of small whole lists, a true 0 is given as 0 each time. At 45ee742 it is not for 75 of
  383 covariances, 3 of 3 `KURT`, 26 of 95 lines' values. No other result misses the nearest double;
- three fresh sets of lists, 377640 results: none misses, not even halfway or below 2^-968;
- the 497 tests pass on both targets as they are;
- the older cases move in ruling L 4's two alone, and Excel's 44 answers stay 41 equal.

It has no tests of its own yet, its docs still state the old limits, and no row was tried on it.
The check has not read it.

## ASK

1. Take the trial's way, with a test for each call of the table, a sweep over small whole numbers whose
   true value is 0, and new rows? I recommend it: it removes the cause and not the one case. The
   other way, to call the limit accepted, leaves `CORREL(...)=0` FALSE where 0.4.0 has TRUE.
2. The control of `exp` in `GEOMEAN`: I would add it as a row on both targets.
3. The moves up to 1E-12: accepted as a gain, and named in the changelog's sentence? The spec has
   planning write it.
4. If ASK 1 is yes, which runs follow: the rows, a dry run, a logged run, a second check?
