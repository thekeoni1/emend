# The reference run of specs/0075 P3, by function

Made from the logged run's comparison (`run.log`, the lines `function` and `agree`). The controls are not counted.

| Function | Read | Agree | Differ | Refused |
|---|---|---|---|---|
| `ACOS` | 7 | 7 | 0 | 0 |
| `ACOSH` | 5 | 4 | 1 | 0 |
| `ASIN` | 7 | 7 | 0 | 0 |
| `ASINH` | 6 | 6 | 0 | 0 |
| `ATAN` | 6 | 6 | 0 | 0 |
| `ATAN2` | 9 | 7 | 2 | 0 |
| `ATANH` | 5 | 2 | 3 | 0 |
| `AVEDEV` | 16 | 11 | 5 | 0 |
| `COMBIN` | 22 | 17 | 5 | 0 |
| `CORREL` | 23 | 9 | 14 | 0 |
| `COS` | 6 | 4 | 2 | 0 |
| `COSH` | 5 | 5 | 0 | 0 |
| `COVAR` | 20 | 14 | 6 | 0 |
| `DEGREES` | 6 | 6 | 0 | 0 |
| `DEVSQ` | 15 | 12 | 3 | 0 |
| `EVEN` | 9 | 8 | 1 | 0 |
| `FACT` | 15 | 11 | 4 | 0 |
| `FISHER` | 10 | 7 | 3 | 0 |
| `FISHERINV` | 7 | 7 | 0 | 0 |
| `FORECAST` | 38 | 29 | 9 | 0 |
| `GCD` | 26 | 17 | 9 | 0 |
| `GEOMEAN` | 18 | 9 | 9 | 0 |
| `HARMEAN` | 13 | 7 | 6 | 0 |
| `INTERCEPT` | 19 | 13 | 6 | 0 |
| `KURT` | 13 | 10 | 3 | 0 |
| `LCM` | 23 | 17 | 6 | 0 |
| `ODD` | 8 | 8 | 0 | 0 |
| `PEARSON` | 27 | 11 | 15 | 1 |
| `PERCENTRANK` | 42 | 19 | 23 | 0 |
| `PERMUT` | 18 | 12 | 6 | 0 |
| `QUOTIENT` | 20 | 13 | 7 | 0 |
| `RADIANS` | 6 | 6 | 0 | 0 |
| `RSQ` | 22 | 11 | 11 | 0 |
| `SIN` | 13 | 9 | 4 | 0 |
| `SINH` | 6 | 6 | 0 | 0 |
| `SKEW` | 16 | 10 | 6 | 0 |
| `SLOPE` | 21 | 11 | 10 | 0 |
| `SQRTPI` | 10 | 6 | 4 | 0 |
| `STANDARDIZE` | 15 | 10 | 5 | 0 |
| `STDEV` | 7 | 7 | 0 | 0 |
| `STDEVA` | 8 | 6 | 2 | 0 |
| `STDEVP` | 7 | 7 | 0 | 0 |
| `STDEVPA` | 8 | 6 | 2 | 0 |
| `STEYX` | 27 | 13 | 14 | 0 |
| `SUBTOTAL` | 14 | 14 | 0 | 0 |
| `SUMX2MY2` | 10 | 7 | 3 | 0 |
| `SUMX2PY2` | 9 | 7 | 2 | 0 |
| `SUMXMY2` | 23 | 10 | 12 | 1 |
| `TAN` | 7 | 6 | 1 | 0 |
| `TANH` | 5 | 5 | 0 | 0 |
| `TRIMMEAN` | 27 | 14 | 13 | 0 |
| `VAR` | 8 | 8 | 0 | 0 |
| `VARA` | 10 | 6 | 4 | 0 |
| `VARP` | 5 | 4 | 1 | 0 |
| `VARPA` | 9 | 6 | 3 | 0 |
| `_xlfn.COVARIANCE.P` | 20 | 13 | 7 | 0 |
| `_xlfn.COVARIANCE.S` | 15 | 11 | 4 | 0 |
| all | 792 | 534 | 256 | 2 |

## How the 534 agree

| Way | Cases |
|---|---|
| the same double | 224 |
| the same error | 155 |
| the same 15 digits | 153 |
| the same 15 digits by LibreOffice's two steps | 2 |
