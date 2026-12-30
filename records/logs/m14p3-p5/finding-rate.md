# M14 part 3 P5, ruling V 4: RATE and the same step. Stopped; no code committed

The doc commit of ruling V is d369ae4. The tree is clean, 53 commits over e7eda0b, nothing pushed. The fix of `PV`, `FV` and `PMT`
is not committed, since the ruling puts this measurement before it.

`RATE` works s = (1 + rate)^-nper as `(s - 1) + 1` in its iteration and in the change of sign. I compared each rate with the exact
root nearest it (120 digits), as the code is and with s worked as the growth itself (<phase>/rate/score.py, score.txt).

## Over the sets of P1 and P4: only last figures move

34425 different calls (calls, near, sweep, fin, wide). 27105 are refused both ways. Of the rest 5 rates are better with the growth
itself and 2 worse, all of them within 1E-10. The most the step costs is 1.9E-12 of the rate, in one of the calls made to be hard.
One call counts as wrong only by my measure: with nper 1, pv 0 and pmt + fv 0 every rate solves it. 12 others are wrong both
ways: the stated limits.

So by the ruling's own measure, P1's sets, `RATE` is not wrong. Those sets hold no long term with a large future value.

## Over long terms with a future value: wrong, and that is why I stopped

6000 calls made from a true rate: 30 to 600 periods, rates from 0.01 up, future values from 100 to 1E18 (long.py):

| Future value over present value | Calls | Right to 1E-10, now | Wrong by more, now | Refused, now | Right with the growth itself |
|---|---|---|---|---|---|
| below 1E6 | 2955 | 2954 | 0 | 1 | 2954 |
| 1E6 to 1E10 | 1134 | 751 | 213 | 170 | 1049 |
| 1E10 to 1E14 | 671 | 324 | 74 | 273 | 608 |
| 1E14 and above | 1240 | 226 | 77 | 937 | 669 |

The calls, each the same in v0.4.0, which I ran:

| Call | Now and 0.4.0 | The root | With the growth itself |
|---|---|---|---|
| RATE(120,0,-10.786431281765573,1000000) | 0.09999999999995908 | 0.1 | 0.1 |
| RATE(240,0,-0.1163470997962509,1000000000) | refused | 0.1 | 0.1 |
| RATE(400,0,-2772.847191210572,1E20) | refused | 0.1 | 0.1 |
| RATE(400,-0.029063,0.27892202581679004,448193000000000,0,0.0816) | 0.10419757964575388 | 0.1006236524968714 | 0.1006236524968714 |
| RATE(60,0.051407,-0.1105099335694863,684847000000000,1,1.1232) | 0.8697876212787593 | 0.936 | 0.936 |

A wrong rate with no error needs a future value of 1E6 times the present value or more. Below that none of 2955 was wrong.

## What the same patch does to RATE (trial, not proposed as it stands)

finding-rate-trial.diff has it, with the held-answers test that the trial used. On the host only the checksum test fails. In the case
files seven `RATE` cases move besides pv-2, pv-3 and pmt-3:

- rate-1 (0076), rate-12 (0070) and rate-4: last digits. rate-4 becomes -0.49, the exact root.
- rate-7 (0070): 0.20000000000000118 to 0.19999999999999654, a little farther from 0.2.
- rate-14: 0.2500000151694072 to 0.2500000357101559, a double root, a little worse.
- rate-17: refused to -0.6327881188657882. The root is -0.6327881410447275, 2.2E-8 away: inside the 1E-7 that Microsoft names.
- rate-18, the fault of S 2: 0.1424384564714602 to 0.4757717898047935, which is its guess. The root is 0.4925328527812386: still wrong.

So it mends the long terms and mends neither S 2 nor the double root, and it moves limits that rulings Q to T describe by example.

## ASK

1. `RATE`: (a) a stated limit now, with the RATE(240, ...) and RATE(400, -0.029063, ...) calls, and the change left to part 4 beside S 2; or
   (b) change it now with the rest. I recommend (a): the calls are far from ordinary, and the change moves rate-14, rate-17 and rate-18,
   on which rulings R, S and T rest, so it would want P4's scores of `RATE` made again.
2. If (a): the word to go on with ruling V as it stands, `PV`, `FV` and `PMT` alone.
