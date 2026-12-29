# Cases for Excel in part 4

- `STDEV` and `STDEVP` where the variance passes the doubles, `#NUM!` here, and where it falls
  below them, 0 here (L 6).
- covariance-p-9 and covariance-s-6 (L 4).
- `FORECAST` at an x of 0 beside `INTERCEPT` over the same pairs (L 3).
- `STEYX` near a line, and on one (K 3). On a line of whole numbers it is 0; on one of decimals it is
  0 or the rest the doubles leave, at most some 2 x 10^-16 of the largest y and of the slope times the largest x, together (R 2).
- `CORREL`, `SLOPE` and a covariance where products cancel and last digits of 0.4.0's value move (N 3,
  S 4): `SLOPE` over xs 75, 38, 1 and ys 1010.1, 52504.13, 1008.2.
- `TRIMMEAN` at 0 of three 1.7E308: 1.7E308 here, where `AVERAGE` is `#NUM!`.
- `KURT` of 2 six times and 6 twice, and `FORECAST` at 0 of a line through 0: 0 here (N 1).
- The decimals of ruling O 2, below.
- A true 0 of the doubles too (P 1): `CORREL`, `SLOPE` and `COVARIANCE.P` of 0.8, 0, 0.4, 0.1 with 0.2, 0.2, 0.8,
  0.4: 0, 0 and 0 here.
- `STEYX` over xs 34485754, 33335965, -5515018 and ys 104041843, 100592476, -15960473, on a line: 0 here.
- A value below its bound, given as 0 (Q 2): `COVARIANCE.P` over xs 0, 1, 2 and ys 1, 2^50, 1 + 2^-52 is 0 here;
  the true value is 2^-52 / 3.
- `FORECAST` where its slope is given as 0, so the mean of the ys (Q 2): at -4.173968779025817 over xs 0, 1, 2 and
  ys 1, 7.205759403792794E+16, 1.0000000000000004 it is 2.401919801264265e+16 here.
- `TRIMMEAN` at 0 of 1E308, -1E308 and 1E-10: 3.3333333333333335e-11 here.
- Numbers of one list more than about 10^30 apart (R 1): `COVARIANCE.P`, `CORREL` and `SLOPE` of 1, -1, 1E-40, -1E-40 with 0, 0, 1, -1
  are 0, 0 and 0 here; 0.4.0 has the true 5E-41, 1E-40 and 1E-40.
- `INTERCEPT` at the ends of the doubles, where its last step in plain doubles has a cost (S 2): over ys 1E-150, 2E-150 and xs 1E200, 2E200
  it is 1.5e-150 here, the true value 0; over ys 1.5E308, 1.7E308 and xs 9, 10 #NUM!, the true value about -3E307. `FORECAST` at 0
  is 0 and -2.999999999999993e+307.
- `FORECAST` with its slope given as 0 where the line's own value is 0 (S 3): at -2^110 over xs -1, 0, 1 and ys -2^-110, 3, 2^-110 it is 1.0 here.
- The fifth check's (`check-5-values.log`): `AVEDEV` of 1.7976931348623157E308 and 3E307, `#NUM!` here, and the other way round
  7.488465674311579E+307; `INTERCEPT` over ys 1E200, 3E200 and xs -1E-200, 1E-200, `#NUM!` here, the true value 2E200.
- `VAR` of 3.96, 5.15 and 6.32, ordinary numbers whose last digits move from 0.4.0's (S 4): 1.3924333333333336 here.
- `STEYX` over xs 1000.1, 1000.2, 1000.4 and ys 0.1, 0.2, 0.4 (R 2): 3.0384081011611833e-14 here, the doubles' own rest.
- `SLOPE` and `INTERCEPT` over no pair (K 4): `#DIV/0!` here, `#N/A` by their pages.
- `TRIMMEAN` at a percent of 1 (K 6): `#NUM!` here, against its page. And 100 numbers at 0.58.
- `AVEDEV`, `DEVSQ`, `GEOMEAN`, `HARMEAN` and `TRIMMEAN` of no number: `#NUM!` here (K 5).
- `SUMX2MY2`, `SUMX2PY2` and `SUMXMY2` over no pair: 0 here (K 7).
- The 15-digit decimal in `TRIMMEAN`'s count and in `PERCENTRANK` (K 8), so at 15 places
  1/6 between two numbers is 0.166666666666667.
- `PERCENTRANK` between equal numbers and another, and of an x outside (K 9).
- stdev-4, var-4 and correl-1, which Excel has answered, are no cases: see `excel-44.md`.

Part 4 also states what the functions of spread and of pairs keep in memory: 24 bytes a number and
64 a pair (M 4); and one limit of theirs (S 5): where a number, a distance between two numbers of a list, or a
result on the way lies above 2^900 or, not 0, below 2^-900 in size, a result can be `#NUM!` or lose digits.

Part 4 also corrects two sentences of the modules, found by the fifth check: the sizes for `KURT` in `precise.rs`, some 10^-28 and 10^-11, and
`INTERCEPT` in `numeric.rs`, which can also be `#NUM!` where its slope passes the doubles and takes a slope below its bound as 0.

## A true 0 over decimals (ruling O 2)

Part 4 asks at least ten. Each pair of lists has a covariance of 0 as written; for the doubles it is
often another number. If Excel gives 0 where this code does not, that is a finding ruled before the
release. Twelve, both ways:

| Function | First list | Second list | 39461a2 | dcd7f33 |
|---|---|---|---|---|
| CORREL | 0.1, 0.9, 0.5 | 0.1, 0.1, 0.3 | 0 | -2.003086131649546e-17 |
| SLOPE of the second over the first | 0.1, 0.9, 0.5 | 0.1, 0.1, 0.3 | 0 | -5.782411586589357e-18 |
| COVARIANCE.P | 0.1, 0.9, 0.5 | 0.1, 0.1, 0.3 | 0 | -6.167905692361981e-19 |
| CORREL | 0.1, 0.7, 0.1, 0.7 | 0.1, 0.1, 0.3, 0.3 | 2.8912057932946793e-17 | 0 |
| SLOPE of the second over the first | 0.1, 0.7, 0.1, 0.7 | 0.1, 0.1, 0.3, 0.3 | 9.637352644315598e-18 | 0 |
| COVARIANCE.P | 0.1, 0.7, 0.1, 0.7 | 0.1, 0.1, 0.3, 0.3 | 8.673617379884035e-19 | 0 |
| CORREL | 0.42, 0.58, 0.04, 0.22 | 0.02, 0.9, 0.83, 0.13 | 0 | 1.9223697221889745e-17 |
| SLOPE of the second over the first | 0.42, 0.58, 0.04, 0.22 | 0.02, 0.9, 0.83, 0.13 | 0 | 3.753862133066147e-17 |
| COVARIANCE.P | 0.42, 0.58, 0.04, 0.22 | 0.02, 0.9, 0.83, 0.13 | 0 | 1.5569143196891841e-18 |
| CORREL | 0.3, 0.3, 0.55 | 0.78, 0.74, 0.76 | -1.251928832281107e-17 | 0 |
| SLOPE of the second over the first | 0.3, 0.3, 0.55 | 0.78, 0.74, 0.76 | -1.7347234759770035e-18 | 0 |
| COVARIANCE.P | 0.3, 0.3, 0.55 | 0.78, 0.74, 0.76 | -2.4093381610791728e-20 | 0 |
