# Second independent check of M14 part 2 P2, at 5451e8d (the code of 7bacec2)

## Wrong values first

Every value here is the same on the host and on i686 musl.

### 1. `STEYX` over whole numbers on a line is not always 0, and is now worse there than at 45ee742

- xs 34485754, 33335965, -5515018 and ys 104041843, 100592476, -15960473 lie on y = 3x + 584581.
  `STEYX` gives 6.90101989079145E-9. The true value is 0, and 45ee742 gave 0.
- xs 229513, 345048, 27272, -3949045, -2643567, 3985894, -3942893, -720995, 3204791, 1715967 and
  ys -3372411, -3025806, -3979134, -15908085, -11991651, 7896732, -15889629, -6223935, 5553423, 1086951
  give 8.599043970062595E-10. `STEYX(...)=0` is FALSE; it was TRUE at 45ee742.
- 6000 random lines of 3 to 12 whole numbers at each size:

  | xs up to | not 0 at 5451e8d | not 0 at 45ee742 |
  |---|---|---|
  | 10 to 10^6, each of six sizes | 0 | 647 to 720 |
  | 10^7 | 606 | 657 |
  | 10^8 | 1167 | 648 |
  | 10^9 to 10^12, each of four sizes | 1122 to 1221 | 566 to 608 |

- The largest rest was 2.6E-16 of the largest y, so it stays below 10^-15 of the ys.
- `numeric.rs`, in its text on `STEYX`, says without a bound: "Points on a line give 0 over whole numbers".
  That is false. The remedy wrote that sentence.
- `precise.rs` has a bound: "while the sums stay below 2^53". It holds if "the sums" includes the sums of
  squares of the distances times the count. In my trials the least such sum with a miss was 2^55.6. It
  does not hold if a reader takes "the sums" as the sums of the numbers: that one is 2^28.5 in the first
  case. The text does not say which.
- No test or log could see it. The line lane of the driver takes xs of 1 to 80, and `kinds.txt` has
  no lines of large whole numbers.
- By the strict reading of the bound this is outside it. Whether it stops the phase is for planning.

### 2. `CORREL`, `SLOPE` and the covariances: some true zeros over decimals are still not 0

- Lists 0.8, 0, 0.4, 0.1 and 0.2, 0.2, 0.8, 0.4: the covariance is 0 as written and also exactly 0 for the
  doubles. 39461a2 gives 0. 45ee742 and 5451e8d give `CORREL` -2.5261492308782018E-33 and
  `COVARIANCE.P` -1.925929944387236E-34.
- Ruling O 2 and `part-4-cases.md` explain such a number by the doubles not being the decimals. That does
  not explain this case: the doubles' own value is 0.
- Pairs whose covariance is 0 for the doubles too:

  | Decimals | Pairs | not 0 at 39461a2 | at 45ee742 | at 5451e8d | 0 at 39461a2, not at 5451e8d |
  |---|---|---|---|---|---|
  | one, 0 to 1 | 3217 | 564 | 129 | 111 | 54 |
  | one, 0 to 100 | 342 | 53 | 24 | 3 | 2 |
  | two, 0 to 1 | 502 | 80 | 27 | 6 | 5 |

- The module states it: "a result that is truly 0 can be a number of that size". The largest was 6.8E-33.
  The remedy made it rarer. The draft report does not name it, and none of the twelve cases is one.
- `FORECAST` does the same at a point of the line: ys 0, 0.4 over xs 0.6, 0.4 at 0.6 give
  -6.018531076210115E-34, where 45ee742 gave 0. This is under the same limit.

### 3. `TRIMMEAN` lost digits in one corner that 45ee742 had

- `TRIMMEAN` at 0 of 1E308, -1E308, 1E-10 gives 3.33333360913457E-11. Of 1E308, -1E308, 1E-16 it gives 0.
  45ee742 gave 3.3333333333333335E-11 and 3.3333333333333335E-17, both right, and `AVERAGE` gives the first.
- Cause: the scaling sends the small number below the doubles. The stated limit on terms that cancel
  to less than 10^-30 covers it. The remedy made it worse, and no report says so. It needs numbers
  that cancel and lie very far apart.

Beside these, `GEOMEAN` below 2^-1021 can be one unit off, a limit not stated for it (see d). Every other miss
I found is under a stated limit.

## What I tried

My references are whole-number arithmetic in Python (`ref.py`), and MPFR at 300 bits for `GEOMEAN`.
I used none of the phase's makers or lists.

### a. The first check's inputs, through the evaluator

All are right now: `TRIMMEAN` of 1E301, 2E301, 3E301 is 2E301, and three 1.4E300 give 1.4E300; the list near
1E-308 gives 4.956456666666666E-308; `CORREL`, both `SLOPE`s, both covariances, `COVAR`, `PEARSON` and `RSQ` of
1, 3, 4 and 2, 6, 1 are 0 and `CORREL(...)=0` is TRUE; `KURT(2,2,2,2,2,2,6,6)` is 0; `FORECAST` at 0 is 0 for
both sets of ys. `SLOPE` over 75, 38, 1 is still 0.02567567567567537.

### b. Whole numbers and exact zeros

- Small whole numbers, whole numbers to 10^7, numbers close together up to 10^15, and numbers to 2^52, in lists of 1 to
  12 and up to 1500: the only miss of any of the 17 functions is `STEYX` of finding 1.
- 80000 lists built to have a true 0, sizes to 2^40. `CORREL`, `SLOPE`, the covariances, `RSQ`, the mean and
  the plain mean gave 0 every time. The least sum of squares (distances times the count) with a miss:

  | Function | Least sum of squares missed | Least sum of the numbers missed |
  |---|---|---|
  | `STEYX` | 2^55.6 | 2^28.5 |
  | `KURT` | 2^55.8 | 2^28.6 |
  | `SKEW` | 2^71.9 | 2^37.2 |
  | `FORECAST` | 2^75.6 | 2^38.9 |

- 97926 lines with the largest sum of squares from 2^40 to 2^54: no miss at 5451e8d.

### c and d. Both ends, every power of 2, and decimals

337200 pairs of lists in the last series, 5308719 results of the 17 functions, over thirteen kinds of lists and
two that take a power of 2 at random over the whole range. An earlier series of 293524 pairs agrees with it. Bits equal on both targets
each time. Results that are not the nearest double:

| Cause | 5451e8d | 45ee742 | right at 45ee742, not now |
|---|---|---|---|
| true 0 not given as 0 | 86 | 1034 | 47 |
| another number given as 0, terms that cancel | 3094 | 2754 | 31 |
| terms cancel to less than 10^-30 | 2779 | 3071 | 19 |
| terms cancel to less than 10^-14 | 15226 | 15264 | 631 |
| terms cancel to between 10^-14 and 10^-13 | 1 | 1 | 1 |
| halfway between two doubles | 504 | 502 | 66 |
| below 2^-1021 | 2027 | 3142 | 552 |
| `FORECAST` very far from the xs | 34 | not told apart | 1 |

Near the largest double nothing misses: `TRIMMEAN`'s mean failed for every such list at 45ee742 and is right in all now.

Each limit the module states:

- "Whole numbers stay whole ... below 2^53": true if the sums of squares are meant (finding 1).
- Halfway: true as written. Worse for `FORECAST`: 100 against 67, and 130 against 56 in the earlier series.
  Also for `STDEVP`: 3 against 0, and 8 against 0. `STDEVP(0.6,0.3,0.5,0.7,0.3)` is 0.15999999999999998 here and at
  39461a2, 0.16 at 45ee742; 0.16 is the nearest. `AVEDEV` is better, 314 against 342.
- Terms that cancel: true, "about 10^-14" included. No worse in count, but see finding 3.
- Below 2^-1021: true. In a set of its own each miss was one unit. The mean is better, 206 misses against
  1426. The plain mean is worse, 206 against 24, since it is scaled now; the limit names it.
- `FORECAST` "more than about 2^950 times the widest distance": true for short lists, where it failed
  near 2^995. For 100000 numbers it failed at 2^977 at the latest, against 2^1001 at 45ee742. Worse, and stated.

`GEOMEAN`: 200000 lists, 13 misses, all below 2^-1021 and none other. Example: 4.7629136128206E-309 and
2.179607527674446E-308 give 1.0188857818306656E-308; the nearest is 1.018885781830666E-308. The
module states that limit for `List` and `plain_mean`, not for `Product`. The first check said so, and it was not changed.

### e. The functions of the fix against 39461a2

48000 pairs of lists of 2 to 200 ordinary numbers, 13 calls each. No number became an error or the
other way. Every move past 1E-14 of the value in the variances and deviations is over numbers far from
0, the first fault. In `CORREL`, `SLOPE` and the covariances each is where products cancel (N 3), the
largest 5.5E-13, or a true 0 that is 0 now. The new value is the nearest double each time. `INTERCEPT` moved past
1E-14 in 3590 calls, 2999 as near or nearer and 591 further; its error stays within 3.3E-16 of its larger part (L 2).
No finding.

### f. Ruling O 2's count

5000 pairs of each kind, covariance 0 as written, lists of 3 to 6 numbers. `CORREL`, `SLOPE` and `COVARIANCE.P` have one count:

| Numbers | 0 at 39461a2 | 0 at 5451e8d | 0 before, not now | 0 now, not before |
|---|---|---|---|---|
| whole, 0 to 10 | 4456 | 5000 | 0 | 544 |
| whole, 0 to 1000 | 3853 | 5000 | 0 | 1147 |
| one decimal, 0 to 1 | 1178 | 776 | 545 | 143 |
| one decimal, 0 to 100 | 770 | 383 | 432 | 45 |
| two decimals, 0 to 1 | 853 | 491 | 462 | 100 |
| two decimals, 0 to 100 | 655 | 281 | 421 | 47 |

This agrees in kind with the report's 36 and 5, and 22 and 2, of 300.

The twelve cases: all 24 values in `part-4-cases.md` are what the two codes give. At 5451e8d nine are the
nearest double to the doubles' own value. The three of 0.1, 0.9, 0.5 with 0.1, 0.1, 0.3 are one unit off:
the nearest are -2.0030861316495456E-17, -5.7824115865893565E-18 and -6.16790569236198E-19. At 39461a2 none of
the twelve is the doubles' own value; the six zeros there are the value as written.

### g. The rules of the 23

79 calls with my own expected values, edges and errors included, on both targets. One differed, `COVAR` over
3, 4, 5, 9 and 2, 4, 6, 8: my expected value was wrong (4.75 is right). No finding.

## The three questions

### 1. Do the diffs do what the spec and its rulings say, and nothing else? PARTLY

- The ten diffs and since-45ee742.diff equal git's. 7bacec2 changes `precise.rs`, two lines of comment in
  `numeric.rs`, tests and lists; 6e89dd2 and 5451e8d change the spec alone. Nothing else is in them.
- Ruling N 1 is met in its tests by name, its sweep, its lists and its rows.
- Not met in full: "the module's limits rewritten to what is now so". The sentence on `STEYX` in `numeric.rs` is false
  for large whole numbers, "the sums" in `precise.rs` is unclear, and `GEOMEAN`'s limit is not stated (finding 1 and d).

### 2. Do the logs hold every line the spec asks for? YES

- Counted: run-2 749 as expected, 0 not, 0 FINDING, exit 0; run-1 681; dry runs 664 and 745; rows 475, 488
  and 526. The recorded logs equal those of the runs.
- run-2 has the gate's nine PASS, 505, 150 and 31 tests on each target, the budget 420120, the corpus with its
  manifest before and after, the older cases, the 44 answers, the sizes, the 128-bit search, 268 changes that
  fail, `GEOMEAN`'s control on both targets (row 39) and the `STEYX` lane of ruling N 4.
- The log holds one result the report leaves out: see the next answer.

### 3. Does every number and quoted string of the draft report stand in a primary? PARTLY

By program: the 26 sha256 of the README are right; the 132 rows of `held.md` match the log's names and tests on both
targets; the 44 rows of `excel-44.md` match Excel's recorded lines, 41 equal. The README's cited line numbers,
`moved.md` and `sizes.md` match the logs. Not in a primary, or not as it stands:

- README, "a number of some 1E-17 now". `decimals.log` gives a largest of 3.8E-16 (`CORREL`) and 1.7E-15 (`SLOPE`)
  over one decimal, and 3.2E-15 and 3.7E-14 over two. Only the covariances' largest are near 1E-17.
- README, the limits: terms that cancel "over numbers no double holds". The module does not limit it so, and
  finding 1 is a case over whole numbers.
- README, "every result is the nearest double (6939)" is true of the kinds it names. The same lane, line 6933, reads
  over one decimal below 1: 50462 results, 87 misses, 10 true zeros not 0. Neither the README nor
  stop-report-4.md mentions that line.
- README, "0 over 2400 lines of whole numbers": in the log, but the xs were 1 to 80, and the README does not say so.
- stop-report-4.md says the new numbers over decimals are "the doubles' own value but for last digits". Finding 2 has
  cases where the doubles' own value is 0. The README does not repeat the sentence.

## Read, and not done

- In full: the brief, the word, rulings J to O, the spec's sections before the rulings, the design note, the README,
  `held.md`, `moved.md`, `excel-44.md`, `sizes.md`, `part-4-cases.md`, `decimals.log`, both vary logs, stop reports 3 and 4,
  the first check's answer, `precise.rs`, `numeric.rs`, `statistics.rs`, and the changes to `aggregate.rs`, `eval.rs`,
  `angles.rs` and `functions.rs`.
- In part: since-45ee742.diff, all of its code, tests and spec, but its long rows of numbers in `kinds.txt` and
  `lists.txt` cut short; run-2.log (its last 325 lines, its heads and the cited lines; the rows by a program); the
  other logs by their counts and last lines; the older diffs' tests by name and size alone.
- Not read: rulings A to I, stop reports 1 and 2, the drivers.
- Not done: the driver, the gate and the crate's own tests were not run; no sizes measured; no trial through
  `recalculate`; no Excel or LibreOffice; Microsoft's pages not read; lists longer than 40000 only for one trial of `FORECAST`.
- The corpus directory was not opened, the network not used, nothing in the repository changed.
