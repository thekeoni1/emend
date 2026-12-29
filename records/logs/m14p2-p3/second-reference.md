# The second reference: the double nearest the exact value (rulings U 1 and V)

`exact.py` in this directory, Python 3.14.4 decimal 1.70 libmpdec 2.5.1. Fractions for the statistics; the decimal module at 400 digits for
series, roots and logarithms. It is given `emend-calc`'s 17 digits for each case sent whose value is a number.

509 numbers read, 483 the nearest double, 26 not, 0 not computed. Where a choice decides which numbers are read, the script follows the
choice, so it is no evidence for one.

| Case | Formula | Inputs | emend-calc | Nearest double | Units off | Cause | The module's words |
|---|---|---|---|---|---|---|---|
| fix-correl-10 | `CORREL(#1:1.4,#2:2.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 1e-40 | 4.9e+15 | limit: R1 | "cancel that far is lost, and so is one whose terms are all that small beside" (`precise.rs`) |
| covar-11 | `COVAR(#1:1.4,#2:2.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 5e-41 | 4.9e+15 | limit: R1 | "cancel that far is lost, and so is one whose terms are all that small beside" (`precise.rs`) |
| pearson-18 | `PEARSON(#1:1.4,#2:2.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 1e-40 | 4.9e+15 | limit: R1 | "cancel that far is lost, and so is one whose terms are all that small beside" (`precise.rs`) |
| rsq-13 | `RSQ(#2:2.4,#1:1.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 9.999999999999998e-81 | 5.34e+15 | limit: R1 | "cancel that far is lost, and so is one whose terms are all that small beside" (`precise.rs`) |
| fix-slope-7 | `SLOPE(#2:2.4,#1:1.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 1e-40 | 4.9e+15 | limit: R1 | "cancel that far is lost, and so is one whose terms are all that small beside" (`precise.rs`) |
| fix-covariance-p-5 | `_xlfn.COVARIANCE.P(#1:1.4,#2:2.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 5e-41 | 4.9e+15 | limit: R1 | "cancel that far is lost, and so is one whose terms are all that small beside" (`precise.rs`) |
| fix-covariance-s-5 | `_xlfn.COVARIANCE.S(#1:1.4,#2:2.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 6.666666666666666e-41 | 6.54e+15 | limit: R1 | "cancel that far is lost, and so is one whose terms are all that small beside" (`precise.rs`) |
| fix-covariance-p-14 | `_xlfn.COVARIANCE.P(#1:1.3,#2:2.3)` | -^0\|1;1\|1125899906842624.0;2\|1.0000000000000002 | 0.0 | 7.401486830834377e-17 | 6e+15 | limit: R1 | "cancel that far is lost, and so is one whose terms are all that small beside" (`precise.rs`) |
| fix-correl-15 | `CORREL(#1:1.3,#2:2.3)` | -^0.1\|0.1;0.9\|0.1;0.5\|0.3 | -2.003086131649546e-17 | -2.0030861316495456e-17 | 1 | limit: last digits of a rest | "the last digits can be wrong. For what a line leaves, both go by the" (`precise.rs`) |
| fix-slope-13 | `SLOPE(#2:2.3,#1:1.3)` | -^0.1\|0.1;0.9\|0.1;0.5\|0.3 | -5.782411586589357e-18 | -5.7824115865893565e-18 | 1 | limit: last digits of a rest | "the last digits can be wrong. For what a line leaves, both go by the" (`precise.rs`) |
| fix-covariance-p-10 | `_xlfn.COVARIANCE.P(#1:1.3,#2:2.3)` | -^0.1\|0.1;0.9\|0.1;0.5\|0.3 | -6.167905692361981e-19 | -6.16790569236198e-19 | 1 | limit: last digits of a rest | "the last digits can be wrong. For what a line leaves, both go by the" (`precise.rs`) |
| skew-7 | `SKEW(#1:1.3)` | -^1E+150;-1E+150;3E+150 | 1.3628226080542627e-16 | 1.362822608054263e-16 | 1 | limit: last digits of a rest | "the last digits can be wrong. For what a line leaves, both go by the" (`precise.rs`) |
| skew-11 | `SKEW(#1:1.3)` | -^100.21;100.17;100.25 | 5.329070518200865e-13 | 5.329070518200864e-13 | 1 | limit: last digits of a rest | "the last digits can be wrong. For what a line leaves, both go by the" (`precise.rs`) |
| forecast-24 | `FORECAST(-$1,#2:2.3,#1:1.3)` | 4.173968779025817^0\|1;1\|7.205759403792794E+16;2\|1.0000000000000004 | 2.401919801264265e+16 | 2.4019198012642644e+16 | 1 | limit: the slope given as 0 | "divisor. A slope below its bound is 0 here too, and the value then the mean" (`precise.rs`) |
| forecast-25 | `FORECAST(-2^110,#2:2.3,#1:1.3)` | -^-1\|-7.703719777548943e-34;0\|3;1\|7.703719777548943e-34 | 1.0 | 0.0 | inf | limit: the slope given as 0 | "divisor. A slope below its bound is 0 here too, and the value then the mean" (`precise.rs`) |
| steyx-21 | `STEYX(#2:2.3,#1:1.3)` | -^1000.1\|0.1;1000.2\|0.2;1000.4\|0.4 | 3.0384081011611833e-14 | 3.0384085438580784e-14 | 7.01e+08 | limit: STEYX near a line | "line it is 0, and for points very near one it can have few right digits." (`precise.rs`) |
| fix-stdevp-7 | `STDEVP(#1:1.5)` | -^0.6;0.3;0.5;0.7;0.3 | 0.15999999999999998 | 0.16 | 1 | limit: halfway | "A value halfway between two doubles can give either, where the pair is a" (`precise.rs`) |
| fix-stdev-5 | `STDEV(#1:1.2)` | -^1E-170;2E-170 | 0.0 | 7.071067811865475e-171 | 7.69e+15 | limit: the variance below the doubles | "though the root alone could be inside the doubles (ruling L 6)." (`precise.rs`) |
| fix-stdevp-5 | `STDEVP(#1:1.2)` | -^1E-170;2E-170 | 0.0 | 5e-171 | 5.44e+15 | limit: the variance below the doubles | "though the root alone could be inside the doubles (ruling L 6)." (`precise.rs`) |
| fix-intercept-2 | `INTERCEPT(#2:2.3,#1:1.3)` | -^74.4\|41.2;-49.6\|4.5;92.5\|97.7 | 27.30326116934413 | 27.303261169344125 | 1 | design: INTERCEPT's last step | "rounded, and `mean y - slope * mean x` is worked out in plain doubles, as" (`numeric.rs`) |
| fix-intercept-12 | `INTERCEPT(#2:2.2,#1:1.2)` | -^1E200\|1E-150;2E200\|2E-150 | 1.5e-150 | 0.0 | 3.04e+173 | design: INTERCEPT's last step | "rounded, and `mean y - slope * mean x` is worked out in plain doubles, as" (`numeric.rs`) |
| harmean-11 | `HARMEAN(4,7,2)` | - | 3.3600000000000003 | 3.36 | 1 | design: HARMEAN in plain doubles | "are worked out by `super::precise`; those three use `+ - * /` and whole" (`statistics.rs`) |
| harmean-13 | `HARMEAN(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 3.2621359223300974 | 3.262135922330097 | 1 | design: HARMEAN in plain doubles | "are worked out by `super::precise`; those three use `+ - * /` and whole" (`statistics.rs`) |
| sqrtpi-1 | `SQRTPI(1)` | - | 1.7724538509055159 | 1.772453850905516 | 1 | design: SQRTPI in plain doubles | "Function::SqrtPi => (x * PI).sqrt()," (`angles.rs`) |
| sqrtpi-2 | `SQRTPI(2)` | - | 2.5066282746310002 | 2.5066282746310007 | 1 | design: SQRTPI in plain doubles | "Function::SqrtPi => (x * PI).sqrt()," (`angles.rs`) |
| sqrtpi-5 | `SQRTPI("2")` | - | 2.5066282746310002 | 2.5066282746310007 | 1 | design: SQRTPI in plain doubles | "Function::SqrtPi => (x * PI).sqrt()," (`angles.rs`) |
