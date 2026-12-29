# M14 part 2 P2: stopped on ruling K 1, before the fix's commit (specs/0075)

A value of the older case files moves away from Excel's answer, so the phase
stops. The fix of the two faults is not committed. The 23 are not begun. No
dry run, no corpus run, nothing pushed.

## The value

`intercept-2` of `cases/0068.txt`: `INTERCEPT` over ys 1, "x", 3 and xs 2, 4, 7.

| | |
|---|---|
| Excel (`records/logs/m12p4-excel/round1-results-cases12.txt`, line 188) | 0.19999999999999996 |
| 0.4.0 (39461a2) | 0.19999999999999996 |
| the draft fix, the double nearest the true value | 0.2 |

The slope is 0.4 and the means are 2 and 4.5. `2 - 0.4 * 4.5` in plain doubles
is 0.19999999999999996, so Excel's answer agrees with that last step in doubles.

## What else moves

The four older case files by calc-survey at 39461a2 and with the draft: three
lines of 1251 differ.

| Case | 0.4.0 | Draft | Excel |
|---|---|---|---|
| `intercept-2` (0068) | 0.19999999999999996 | 0.2 | 0.19999999999999996 |
| `covariance-p-9` (0074) | -1.3333333333333337 | -1.3333333333333333 | not asked yet |
| `covariance-s-6` (0074) | -2.0000000000000004 | -2.0 | not asked yet |

Of the 44 answers of Excel in `records/logs/m12p4-excel` for the functions the
fix touches, 0.4.0 has 41 bit for bit and the draft 40. The three that both miss
are `stdev-4`, `var-4` and `correl-1`, in a last digit, and the draft does not
move them (`<phase>/excel-compare.py`).

## Commits, local, nothing pushed

- bf26eef: ruling K, both files at planning's sha256. Privacy scan 0.
- 24f7331: ruling J 2's comments alone. 456 tests pass on the host.

The tree is clean. The draft is `<phase>/fix-draft.diff`, sha256
a145fe5f189fbb922318d9506d740861b53caaf93e64ad91b76d58303a98886b. It passes the
456 tests on the host. It has no tests of its own, and i686 was not run.

## ASK

How is `INTERCEPT` worked out?

- A (recommended): the slope and the two means each as the nearest double from
  the list, then `mean y - slope * mean x` in plain doubles. It gives Excel's three
  recorded numbers, mends equal xs, and has the same bits on both targets by
  IEEE 754. It is not the nearest double, so it is an exception to ruling K 2.
- B: the nearest double, as the draft. It moves `intercept-2` off Excel's answer.
- C: `INTERCEPT` keeps 0.4.0's sums, with only the equal xs mended.

Median and largest error in units in the last place, 3000 fictional lists of
each kind, against exact fractions (`<phase>/intercept-ways.py`):

| Numbers | 0.4.0 | A |
|---|---|---|
| whole, 1 to 100 | 5.2 / 9.7e3 | 2.3 / 4.8e3 |
| cents to 1000 | 63 / 6.4e4 | 23 / 5.9e4 |
| near 1000000 | 1.2 / 2e3 | 0.38 / 2e2 |

These A figures are a Python model of A, not code of the crate.

With A, `FORECAST(0, ys, xs)` can differ from `INTERCEPT(ys, xs)` in the last
digits, since `FORECAST` stays the nearest double. Its page gives `a + bx`, so
Excel may show plain doubles there too: a case for part 4.

On the word: the draft with that change and its tests, the 23, the rows, ONE dry
run, as ruling K 12.

## A choice the draft makes, not in the note

`STDEV` and `STDEVP` of numbers whose variance passes the doubles (1E200 and
-1E200) give the deviation, where 0.4.0 gives `#NUM!`; and for very small numbers
a deviation where 0.4.0 gives 0. Kept as a choice with a case for Excel, unless
planning rules otherwise.
