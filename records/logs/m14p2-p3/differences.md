# The 256 differences and 2 refusals of the logged run

"LO" is the pinned LibreOffice image, 25.2.3. A probe line is a case of the probes kept outside the repository, `<phase>/probe/p.txt` (probe1) and
`<phase>/probe2/p.txt` (probe2). An `LO-` tag names a rule Microsoft's page states and LibreOffice departs from; any other tag is a choice for part 4.
The sentences are the saved pages' lines whole, a sign for "at most" or "at least" written `<=` or `>=`.

68 have an `LO-` cause, 190 a choice's tag.

## LO-boolean-cell (9)

- `AVEDEV`: "If an array or reference argument contains text, logical values, or empty cells, those values are ignored; however, cells with the value zero are included." (`avedev.txt`)
- `DEVSQ`: "If an array or reference argument contains text, logical values, or empty cells, those values are ignored; however, cells with the value zero are included." (`devsq.txt`)
- `GEOMEAN`: "If an array or reference argument contains text, logical values, or empty cells, those values are ignored; however, cells with the value zero are included." (`geomean.txt`)
- `HARMEAN`: "If an array or reference argument contains text, logical values, or empty cells, those values are ignored; however, cells with the value zero are included." (`harmean.txt`)
- `KURT`: "If an array or reference argument contains text, logical values, or empty cells, those values are ignored; however, cells with the value zero are included." (`kurt.txt`)
- `SKEW`: "If an array or reference argument contains text, logical values, or empty cells, those values are ignored; however, cells with the value zero are included." (`skew.txt`)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| avedev-3 | `AVEDEV(#1:1.5)` | -^"t";7;;TRUE;"" | 0.0 | 3.0 | probe1 p2-c3 |
| avedev-16 | `AVEDEV(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 1.5 | 1.68 | probe2 x-68 |
| devsq-4 | `DEVSQ(#1:1.5)` | -^"t";7;;TRUE;"" | 0.0 | 18.0 | probe1 p2-c14 |
| devsq-14 | `DEVSQ(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 14.0 | 21.2 | probe2 x-69 |
| geomean-6 | `GEOMEAN(#1:1.5)` | -^"t";7;;TRUE;"" | 7.0 | 2.64575131106459 | probe1 p2-c23 |
| geomean-18 | `GEOMEAN(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 3.6002057436785084 | 2.78651802273122 | probe2 x-70 |
| harmean-13 | `HARMEAN(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 3.2621359223300974 | 2.24598930481283 | probe2 x-71 |
| kurt-13 | `KURT(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 1.5 | 1.12851548593806 | probe2 x-73 |
| skew-16 | `SKEW(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 1.1903401282789947 | 1.032658539399 | probe2 x-72 |

## LO-direct-argument (6)

- `AVEDEV`: "Logical values and text representations of numbers that you type directly into the list of arguments are counted." (`avedev.txt`)
- `GEOMEAN`: "Logical values and text representations of numbers that you type directly into the list of arguments are counted." (`geomean.txt`)
- `VARPA`: "Logical values and text representations of numbers that you type directly into the list of arguments are counted." (`varpa.txt`)
- `VARA`: "Logical values and text representations of numbers that you type directly into the list of arguments are counted." (`vara.txt`)
- `VARA`: "Arguments that are error values or text that cannot be translated into numbers cause errors." (`vara.txt`)
- `STDEVPA`: "Arguments that are error values or text that cannot be translated into numbers cause errors." (`stdevpa.txt`)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| avedev-2 | `AVEDEV(1,TRUE,"3")` | - | 0.8888888888888888 | #VALUE! | probe1 p2-c2 |
| geomean-9 | `GEOMEAN(TRUE,"4")` | - | 2.0 | #VALUE! | probe1 p2-c26 |
| stdevpa-3 | `STDEVPA(1,"x")` | - | #VALUE! | 0.5 | probe2 x-45 |
| vara-5 | `VARA(1,TRUE,"3")` | - | 1.3333333333333333 | 0.333333333333333 | probe1 p2-c67 |
| vara-6 | `VARA(1,"x")` | - | #VALUE! | 0.5 | probe1 p2-c68 |
| varpa-5 | `VARPA(1,TRUE,"3")` | - | 0.8888888888888888 | 0.222222222222222 | probe2 x-48 |

## LO-error-kind (42)

- `COMBIN`: "If number < 0, number_chosen < 0, or number < number_chosen, COMBIN returns the #NUM! error value." (`combin.txt`)
- `CORREL`: "If either array1 or array2 is empty, or if s (the standard deviation) of their values equals zero, CORREL returns a #DIV/0! error." (`correl.txt`)
- `COVAR`: "If array1 and array2 have different numbers of data points, COVAR returns the #N/A error value." (`covar.txt`)
- `COVAR`: "If either array1 or array2 is empty, COVAR returns the #DIV/0! error value." (`covar.txt`)
- `FACT`: "#NUM!" (`fact.txt`)
- `FISHER`: "If x <= -1 or if x >= 1, FISHER returns the #NUM! error value." (`fisher.txt`)
- `FORECAST`: "If known_y's or known_x's is empty or one has more data points than the other, FORECAST and FORECAST.LINEAR return the #N/A error value." (`forecast.txt`)
- `GCD`: "If any argument is less than zero, GCD returns the #NUM! error value." (`gcd.txt`)
- `LCM`: "If any argument is less than zero, LCM returns the #NUM! error value." (`lcm.txt`)
- `GEOMEAN`: "If any data point <= 0, GEOMEAN returns the #NUM! error value." (`geomean.txt`)
- `HARMEAN`: "If any data point <= 0, HARMEAN returns the #NUM! error value." (`harmean.txt`)
- `PEARSON`: "If array1 and array2 are empty or have a different number of data points, PEARSON returns the #N/A error value." (`pearson.txt`)
- `PERCENTRANK`: "If the array is empty, PERCENTRANK returns the #NUM! error value." (`percentrank.txt`)
- `PERCENTRANK`: "If significance < 1, PERCENTRANK returns the #NUM! error value." (`percentrank.txt`)
- `PERMUT`: "If number <= 0 or if number_chosen < 0, PERMUT returns the #NUM! error value." (`permut.txt`)
- `PERMUT`: "If number < number_chosen, PERMUT returns the #NUM! error value." (`permut.txt`)
- `RSQ`: "If known_y's and known_x's are empty or have a different number of data points, RSQ returns the #N/A error value." (`rsq.txt`)
- `SKEW`: "If there are fewer than three data points, or the sample standard deviation is zero, SKEW returns the #DIV/0! error value." (`skew.txt`)
- `SQRTPI`: "If number < 0, SQRTPI returns the #NUM! error value." (`sqrtpi.txt`)
- `STANDARDIZE`: "If standard_dev <= 0, STANDARDIZE returns the #NUM! error value." (`standardize.txt`)
- `STEYX`: "If known_y's and known_x's have a different number of data points, STEYX returns the #N/A error value." (`steyx.txt`)
- `STEYX`: "If known_y's and known_x's are empty or have less than three data points, STEYX returns the #DIV/0! error value." (`steyx.txt`)
- `SUMX2MY2`: "If array_x and array_y have a different number of values, the SUMX2MY2 function returns the #N/A error value." (`sumx2my2.txt`)
- `TRIMMEAN`: "If percent < 0 or percent > 1, TRIMMEAN returns the #NUM! error value." (`trimmean.txt`)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| combin-5 | `COMBIN(3,4)` | - | #NUM! | #VALUE! | probe1 p1-c73 |
| combin-6 | `COMBIN(-1,0)` | - | #NUM! | #VALUE! | probe1 p1-c74 |
| combin-7 | `COMBIN(5,-1)` | - | #NUM! | #VALUE! | probe1 p1-c75 |
| fix-correl-1 | `CORREL(#1:1.5,#1:1.5)` | -^;;;; | #DIV/0! | #VALUE! | probe1 p2-c93 |
| covar-2 | `COVAR(#1:1.5,#2:2.4)` | -^1\|2;2\|4;3\|5;4\|4;5\|5 | #N/A | #VALUE! | probe1 p2-c75 |
| covar-3 | `COVAR(#2:2.5,#1:1.5)` | -^1\|;2\|;3\|;4\|;5\| | #DIV/0! | #VALUE! | probe1 p2-c76 |
| fact-2 | `FACT(-1)` | - | #NUM! | #VALUE! | probe1 p1-c58 |
| fisher-2 | `FISHER(1)` | - | #NUM! | #VALUE! | probe1 p2-c182 |
| fisher-3 | `FISHER(-1)` | - | #NUM! | #VALUE! | probe1 p2-c183 |
| forecast-2 | `FORECAST(3,#1:1.5,#2:2.4)` | -^1\|2;2\|4;3\|5;4\|4;5\|5 | #N/A | #VALUE! | probe1 p2-c117 |
| forecast-3 | `FORECAST(3,#1:1.5,#1:1.5)` | -^;;;; | #N/A | #VALUE! | probe1 p2-c118 |
| gcd-5 | `GCD(-1,5)` | - | #NUM! | #VALUE! | probe1 p1-c118 |
| gcd-18 | `GCD(#1:1.5)` | -^-1;-2;-3;-4;-5 | #NUM! | #VALUE! | probe1 p1-c131 |
| geomean-4 | `GEOMEAN(-1,-4)` | - | #NUM! | #VALUE! | probe1 p2-c21 |
| harmean-2 | `HARMEAN(1,0)` | - | #NUM! | #VALUE! | probe1 p2-c32 |
| harmean-3 | `HARMEAN(-2,3)` | - | #NUM! | #VALUE! | probe1 p2-c33 |
| lcm-5 | `LCM(-1,5)` | - | #NUM! | #VALUE! | probe1 p1-c137 |
| lcm-21 | `LCM(#1:1.2)` | -^-1;4 | #NUM! | #VALUE! | probe1 new-250 |
| pearson-2 | `PEARSON(#1:1.5,#2:2.4)` | -^1\|2;2\|4;3\|5;4\|4;5\|5 | #N/A | #VALUE! | probe1 p2-c81 |
| pearson-3 | `PEARSON(#1:1.5,#1:1.5)` | -^;;;; | #N/A | #VALUE! | probe1 p2-c82 |
| pearson-4 | `PEARSON(#2:2.5,#1:1.5)` | -^1\|;2\|;3\|;4\|;5\| | #N/A | #VALUE! | probe1 p2-c83 |
| percentrank-11 | `PERCENTRANK(#1:2.5,5,0.9)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | #NUM! | #VALUE! | probe1 p2-c155 |
| percentrank-12 | `PERCENTRANK(#1:2.5,5,0)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | #NUM! | #VALUE! | probe1 p2-c156 |
| percentrank-16 | `PERCENTRANK(#1:1.5,5)` | -^;;;; | #NUM! | #VALUE! | probe1 p2-c160 |
| percentrank-17 | `PERCENTRANK(#1:1.5,5,0)` | -^;;;; | #NUM! | #VALUE! | probe1 p2-c161 |
| percentrank-26 | `PERCENTRANK(#1:2.5,99,0)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | #NUM! | #VALUE! | probe1 p2-c170 |
| permut-5 | `PERMUT(3,4)` | - | #NUM! | #VALUE! | probe1 p1-c92 |
| permut-6 | `PERMUT(-1,0)` | - | #NUM! | #VALUE! | probe1 p1-c93 |
| rsq-2 | `RSQ(#1:1.5,#2:2.4)` | -^1\|2;2\|4;3\|5;4\|4;5\|5 | #N/A | #VALUE! | probe1 p2-c101 |
| rsq-3 | `RSQ(#1:1.5,#1:1.5)` | -^;;;; | #N/A | #VALUE! | probe1 p2-c102 |
| skew-4 | `SKEW(1,1,1)` | - | #DIV/0! | #VALUE! | probe1 p2-c133 |
| sqrtpi-3 | `SQRTPI(-1)` | - | #NUM! | #VALUE! | probe1 p1-c151 |
| standardize-2 | `STANDARDIZE(1,2,0)` | - | #NUM! | #DIV/0! | probe1 p2-c173 |
| standardize-3 | `STANDARDIZE(1,2,-1)` | - | #NUM! | #VALUE! | probe1 p2-c174 |
| steyx-2 | `STEYX(#1:1.5,#2:2.4)` | -^1\|2;2\|4;3\|5;4\|4;5\|5 | #N/A | #VALUE! | probe1 p2-c108 |
| steyx-3 | `STEYX(#1:1.2,#2:2.2)` | -^1\|2;2\|4;3\|5;4\|4;5\|5 | #DIV/0! | #VALUE! | probe1 p2-c109 |
| steyx-4 | `STEYX(#1:1.5,#1:1.5)` | -^;;;; | #DIV/0! | #VALUE! | probe1 p2-c110 |
| steyx-10 | `STEYX(3,4)` | - | #DIV/0! | #VALUE! | probe1 p2b-c15 |
| sumx2my2-2 | `SUMX2MY2(#1:1.5,#2:2.4)` | -^1\|2;2\|4;3\|5;4\|4;5\|5 | #N/A | #VALUE! | probe1 p2-c197 |
| trimmean-8 | `TRIMMEAN(#1:1.5,1.1)` | -^1;2;3;4;5 | #NUM! | #VALUE! | probe1 p2-c45 |
| trimmean-9 | `TRIMMEAN(#1:1.5,-0.1)` | -^1;2;3;4;5 | #NUM! | #VALUE! | probe1 p2-c46 |
| trimmean-11 | `TRIMMEAN(#1:1.5,2)` | -^;;;; | #NUM! | #VALUE! | probe1 p2-c48 |

## LO-no-error (5)

- `ATAN2`: "If both x_num and y_num are 0, ATAN2 returns the #DIV/0! error value." (`atan2.txt`)
- `GCD`: "If a parameter to GCD is >=2^53, GCD returns the #NUM! error value." (`gcd.txt`)
- `GEOMEAN`: "If any data point <= 0, GEOMEAN returns the #NUM! error value." (`geomean.txt`)
- `LCM`: "If LCM(a,b) >=2^53, LCM returns the #NUM! error value." (`lcm.txt`)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| atan2-1 | `ATAN2(0,0)` | - | #DIV/0! | 0.0 | probe1 p1-c22 |
| gcd-8 | `GCD($1,2)` | 9007199254740992 | #NUM! | 2.0 | probe2 x-4 |
| gcd-20 | `GCD(0,$1)` | 9007199254740993 | #NUM! | 9007199254740990.0 | probe2 x-10 |
| geomean-3 | `GEOMEAN(1,0)` | - | #NUM! | 0.0 | probe1 p2-c20 |
| lcm-7 | `LCM($1,1)` | 9007199254740992 | #NUM! | 9007199254740990.0 | probe2 x-6 |

## LO-percentrank-round (6)

- `PERCENTRANK`: "0.555" (`percentrank.txt`)
- `PERCENTRANK`: "0.666" (`percentrank.txt`)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| percentrank-2 | `PERCENTRANK(#1:2.5,4)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | 0.555 | 0.556 | probe1 p2-c146 |
| percentrank-3 | `PERCENTRANK(#1:2.5,8)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | 0.666 | 0.667 | probe1 p2-c147 |
| percentrank-9 | `PERCENTRANK(#1:2.5,5,1)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | 0.5 | 0.6 | probe1 p2-c153 |
| percentrank-10 | `PERCENTRANK(#1:2.5,5,1.9)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | 0.5 | 0.6 | probe1 p2-c154 |
| percentrank-31 | `PERCENTRANK(#1:1.4,3)` | -^1;2;3;4;5 | 0.666 | 0.667 | probe1 p2b-c4 |
| percentrank-32 | `PERCENTRANK(#1:1.3,1.5,1)` | -^1;2;3;4;5 | 0.2 | 0.3 | probe1 p2b-c5 |

## A3-permut-0 (1)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| permut-3 | `PERMUT(0,0)` | - | #NUM! | 1.0 | probe1 p1-c90 |

## A4-boolean (6)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| gcd-13 | `GCD(TRUE,2)` | - | #VALUE! | 1.0 | probe1 p1-c126 |
| gcd-23 | `GCD(TRUE)` | - | #VALUE! | 1.0 | probe1 new-242 |
| lcm-14 | `LCM(TRUE,2)` | - | #VALUE! | 2.0 | probe1 p1-c146 |
| quotient-7 | `QUOTIENT(TRUE,1)` | - | #VALUE! | 1.0 | probe1 p1-c105 |
| quotient-8 | `QUOTIENT(5,TRUE)` | - | #VALUE! | 5.0 | probe1 p1-c106 |
| sqrtpi-4 | `SQRTPI(TRUE)` | - | #VALUE! | 1.77245385090552 | probe1 p1-c152 |

## A5-area-passed-over (2)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| gcd-10 | `GCD(#1:1.5)` | -^"t";7;;TRUE;"" | 7.0 | 1.0 | probe1 p1-c123 |
| gcd-24 | `GCD(#1:1.4)` | -^12;"x";TRUE;18 | 6.0 | 1.0 | probe1 new-248 |

## A6-whole-part-first (7)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| combin-8 | `COMBIN(-0.5,0)` | - | 1.0 | #VALUE! | probe1 p1-c76 |
| combin-9 | `COMBIN(5,-0.5)` | - | 1.0 | #VALUE! | probe1 p1-c77 |
| fact-3 | `FACT(-0.5)` | - | 1.0 | #VALUE! | probe1 p1-c59 |
| gcd-6 | `GCD(-0.5,5)` | - | 5.0 | #VALUE! | probe1 p1-c119 |
| permut-13 | `PERMUT(-0.5,0)` | - | #NUM! | #VALUE! | probe1 new-209 |
| permut-14 | `PERMUT(0.5,0)` | - | #NUM! | 1.0 | probe1 new-210 |
| permut-15 | `PERMUT(5,-0.5)` | - | 1.0 | #VALUE! | probe1 new-211 |

## A7-angle-limit (7)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| cos-1 | `COS(134217728)` | - | #NUM! | 0.645922216876545 | probe1 p1-c7 |
| cos-2 | `COS(1E300)` | - | #NUM! | #VALUE! | probe1 p1-c8 |
| sin-4 | `SIN(134217728)` | - | #NUM! | -0.763403228801981 | probe1 p1-c4 |
| sin-5 | `SIN(1E15)` | - | #NUM! | 0.858272793170236 | probe1 p1-c5 |
| sin-6 | `SIN(1E300)` | - | #NUM! | #VALUE! | probe1 p1-c6 |
| sin-12 | `SIN(-134217728)` | - | #NUM! | 0.763403228801981 | probe1 new-215 |
| tan-2 | `TAN(134217728)` | - | #NUM! | -1.18188105139584 | probe1 p1-c10 |

## C-averagea-text (6)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| stdeva-6 | `STDEVA(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 2.5071326821120348 | 2.48327740429189 | probe2 x-76 |
| stdevpa-6 | `STDEVPA(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 2.3211538298959886 | 2.26691175145591 | probe2 x-77 |
| vara-2 | `VARA(#1:1.5)` | -^"t";7;;TRUE;"" | 11.333333333333334 | 14.3333333333333 | probe1 p2-c64 |
| vara-8 | `VARA(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 6.285714285714286 | 6.16666666666667 | probe2 x-78 |
| varpa-2 | `VARPA(#1:1.5)` | -^"t";7;;TRUE;"" | 8.5 | 9.55555555555556 | probe1 p2-c71 |
| varpa-7 | `VARPA(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 5.387755102040816 | 5.13888888888889 | probe2 x-79 |

## C-cell-passed-over (3)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| percentrank-40 | `PERCENTRANK(#1:1.8,3)` | -^"t";7;;TRUE;"";2;3;4 | 0.333 | 0.5 | probe2 x-75 |
| trimmean-25 | `TRIMMEAN(#1:1.8,0.5)` | -^"t";7;;TRUE;"";2;3;4 | 3.5 | 3.0 | probe2 x-74 |
| fix-varp-4 | `VARP(#1:1.8)` | -^"t";7;;TRUE;"";2;3;4 | 3.5 | 4.24 | probe2 x-80 |

## C-empty-argument (5)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| geomean-10 | `GEOMEAN(4,)` | - | #NUM! | 0.0 | probe1 p2-c27 |
| harmean-10 | `HARMEAN(2,8,)` | - | #NUM! | #VALUE! | probe1 p2b-c21 |
| percentrank-15 | `PERCENTRANK(#1:2.5,5,)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | #NUM! | #VALUE! | probe1 p2-c159 |
| quotient-19 | `QUOTIENT(5,)` | - | #DIV/0! | #VALUE! | probe1 new-244 |
| standardize-13 | `STANDARDIZE(1,2,)` | - | #NUM! | #DIV/0! | probe1 new-247 |

## C-error-order (4)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| atan2-5 | `ATAN2("x",1/0)` | - | #VALUE! | #DIV/0! | probe1 p1-c26 |
| percentrank-25 | `PERCENTRANK(#1:1.3,1,0)` | -^1;#DIV/0!;5 | #DIV/0! | #VALUE! | probe1 p2-c169 |
| standardize-11 | `STANDARDIZE(#1.2,#2.1,0)` | -^1\|#N/A;#DIV/0!\|1;5\|2 | #DIV/0! | #N/A | probe1 p2b-c26 |
| trimmean-19 | `TRIMMEAN(#1:1.3,2)` | -^1;#DIV/0!;5 | #DIV/0! | #VALUE! | probe1 p2-c56 |

## C-fisher-true (1)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| fisher-4 | `FISHER(TRUE)` | - | #NUM! | #VALUE! | probe1 p2-c184 |

## C-lcm-0 (1)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| lcm-17 | `LCM(0,$1)` | 9007199254740993 | #NUM! | 0.0 | probe2 x-9 |

## C-lcm-none (1)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| lcm-12 | `LCM(#1:1.5)` | -^;;;; | 0.0 | 1.0 | probe1 p1-c144 |

## C-near-0 (1)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| even-5 | `EVEN(0.1+0.2-0.3)` | - | 2.0 | 0.0 | probe1 p1-c47 |

## C-no-variance (8)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| pearson-6 | `PEARSON(#2:2.3,#1:1.3)` | -^1\|0.1;2\|0.1;3\|0.1;4\|0.1;5\|0.1 | #DIV/0! | 0.0 | probe1 p2-c85 |
| pearson-7 | `PEARSON(#1:1.3,#2:2.3)` | -^1\|0.1;2\|0.1;3\|0.1;4\|0.1;5\|0.1 | #DIV/0! | 0.0 | probe1 p2-c86 |
| pearson-17 | `PEARSON(#1:1.3,#2:2.3)` | -^0.1\|1;0.1\|2;0.1\|3 | #DIV/0! | 0.0 | probe1 new-76 |
| rsq-6 | `RSQ(#1:1.3,#2:2.3)` | -^1\|0.1;2\|0.1;3\|0.1;4\|0.1;5\|0.1 | #DIV/0! | 0.0 | probe1 p2-c105 |
| rsq-12 | `RSQ(#2:2.3,#1:1.3)` | -^0.1\|1;0.1\|2;0.1\|3 | #DIV/0! | 0.0 | probe1 new-72 |
| steyx-6 | `STEYX(#1:1.3,#2:2.3)` | -^1\|0.1;2\|0.1;3\|0.1;4\|0.1;5\|0.1 | #DIV/0! | 1.4142135623731 | probe1 p2-c112 |
| steyx-7 | `STEYX(#2:2.3,#1:1.3)` | -^1\|0.1;2\|0.1;3\|0.1;4\|0.1;5\|0.1 | 0.0 | 2.40370335797945e-17 | probe1 p2-c113 |
| steyx-14 | `STEYX(#2:2.3,#1:1.3)` | -^0.1\|1;0.1\|2;0.1\|3 | #DIV/0! | 1.4142135623731 | probe1 new-73 |

## C-pair-empty (1)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| sumxmy2-8 | `SUMXMY2(3,)` | - | #VALUE! | 9.0 | probe1 p2-c209 |

## C-pair-left-out (25)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| fix-correl-19 | `CORREL(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 0.7559289460184545 | -0.273512632807597 | probe2 x-95 |
| covar-5 | `COVAR(#1:1.5,#2:2.5)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8 | 0.0 | -3.0 | probe1 p2-c78 |
| covar-17 | `COVAR(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 2.6666666666666665 | -1.75 | probe2 x-91 |
| forecast-34 | `FORECAST(4,#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 5.571428571428571 | 4.05343511450382 | probe2 x-130 |
| fix-intercept-15 | `INTERCEPT(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 3.2857142857142856 | 4.90839694656489 | probe2 x-108 |
| pearson-8 | `PEARSON(#1:1.5,#2:2.5)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8 | #DIV/0! | -1.0 | probe1 p2-c87 |
| pearson-25 | `PEARSON(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 0.7559289460184545 | -0.273512632807597 | probe2 x-100 |
| rsq-5 | `RSQ(#1:1.5,#2:2.5)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8 | #DIV/0! | 1.0 | probe1 p2-c104 |
| rsq-20 | `RSQ(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 0.5714285714285714 | 0.0748091603053435 | probe2 x-113 |
| fix-slope-2 | `SLOPE(#1:1.5,#2:2.5)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8 | #DIV/0! | -0.333333333333333 | probe1 p2b-c7 |
| fix-slope-17 | `SLOPE(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 0.5714285714285714 | -0.213740458015267 | probe2 x-103 |
| steyx-9 | `STEYX(#1:1.5,#2:2.5)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8 | #DIV/0! | #VALUE! | probe1 p2-c115 |
| steyx-26 | `STEYX(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 1.8516401995451028 | 3.04169498749407 | probe2 x-116 |
| sumx2my2-3 | `SUMX2MY2(#1:1.5,#2:2.5)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8 | 5.0 | -58.0 | probe1 p2-c198 |
| sumx2my2-6 | `SUMX2MY2(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 42.0 | -21.0 | probe2 x-118 |
| sumx2py2-2 | `SUMX2PY2(#1:1.5,#2:2.5)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8 | 13.0 | 78.0 | probe1 p2-c201 |
| sumx2py2-5 | `SUMX2PY2(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 124.0 | 189.0 | probe2 x-122 |
| sumxmy2-2 | `SUMXMY2(#1:1.5,#2:2.5)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8 | 1.0 | #VALUE! | probe1 p2-c203 |
| sumxmy2-4 | `SUMXMY2(#2:2.5,#1:1.5)` | -^1\|;2\|;3\|;4\|;5\| | 0.0 | 55.0 | probe1 p2-c205 |
| sumxmy2-14 | `SUMXMY2(#1:1.5,#1:1.5)` | -^"a";"b";"c";"d";"e" | 0.0 | #VALUE! | probe1 p2b-c8 |
| sumxmy2-15 | `SUMXMY2(#2:2.5,#1:1.5)` | -^1\|"t";2\|7;3\|;4\|TRUE;5\|"" | 25.0 | #VALUE! | probe1 p2b-c9 |
| sumxmy2-16 | `SUMXMY2(#2:2.3,#1:1.3)` | -^1\|3;2\|"x";3\|9;4\|;5\|TRUE | 40.0 | #VALUE! | probe1 p2b-c10 |
| sumxmy2-20 | `SUMXMY2(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 18.0 | #VALUE! | probe2 x-126 |
| fix-covariance-p-15 | `_xlfn.COVARIANCE.P(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 2.6666666666666665 | -1.75 | probe2 x-81 |
| fix-covariance-s-10 | `_xlfn.COVARIANCE.S(#1:1.7,#2:2.7)` | -^3\|2;"x"\|5;9\|"y";\|4;TRUE\|8;5\|1;7\|6 | 4.0 | -2.33333333333333 | probe2 x-86 |

## C-pair-one-value (3)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| sumxmy2-6 | `SUMXMY2("3",5)` | - | 0.0 | 4.0 | probe1 p2-c207 |
| sumxmy2-7 | `SUMXMY2(TRUE,5)` | - | 0.0 | 16.0 | probe1 p2-c208 |
| sumxmy2-17 | `SUMXMY2("x",5)` | - | 0.0 | #VALUE! | probe1 p2b-c12 |

## C-pair-shape (4)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| sumxmy2-11 | `SUMXMY2(#1:2.2,#1:1.4)` | -^1\|2;2\|4;3\|5;4\|4;5\|5 | 1.0 | #VALUE! | probe1 p2-c212 |
| sumxmy2-12 | `SUMXMY2(#1:1.4,#1:2.2)` | -^1\|2;2\|4;3\|5;4\|4;5\|5 | 1.0 | #VALUE! | probe1 p2-c213 |
| fix-covariance-p-20 | `_xlfn.COVARIANCE.P(#1:1.5,#1:5.1)` | -^1\|"x"\|10\|"a"\|-1;2\|"y"\|20\|"b"\|-2;3\|"x"\|30\|"c"\|-3;4\|"y"\|40\|"d"\|-4;5\|"x"\|50\|"e"\|-5 | -1.3333333333333333 | #VALUE! | probe2 x-152 |
| fix-covariance-s-15 | `_xlfn.COVARIANCE.S(#1:1.5,#1:5.1)` | -^1\|"x"\|10\|"a"\|-1;2\|"y"\|20\|"b"\|-2;3\|"x"\|30\|"c"\|-3;4\|"y"\|40\|"d"\|-4;5\|"x"\|50\|"e"\|-5 | -2.0 | #VALUE! | probe2 x-153 |

## C-range (7)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| geomean-15 | `GEOMEAN(5E-324)` | - | 5e-324 | #VALUE! | probe1 new-177 |
| harmean-5 | `HARMEAN(1E-309)` | - | #NUM! | #VALUE! | probe1 p2-c35 |
| harmean-9 | `HARMEAN(1E-320,1E-320)` | - | #NUM! | #VALUE! | probe1 p2b-c20 |
| quotient-12 | `QUOTIENT(1E300,1E-10)` | - | #NUM! | #VALUE! | probe1 p1-c110 |
| sqrtpi-7 | `SQRTPI(1E308)` | - | #NUM! | #VALUE! | probe1 p1-c155 |
| sqrtpi-9 | `SQRTPI(6E307)` | - | #NUM! | #VALUE! | probe1 new-199 |
| standardize-9 | `STANDARDIZE(1,0,1E-320)` | - | #NUM! | #VALUE! | probe1 p2-c180 |

## C-stdeva-typed (1)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| stdeva-5 | `STDEVA(1,TRUE,"3")` | - | 1.1547005383792515 | 0.577350269189626 | probe2 x-44 |

## C-trimmean-array (2)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| trimmean-13 | `TRIMMEAN("7",0)` | - | 7.0 | #VALUE! | probe1 p2-c50 |
| trimmean-20 | `TRIMMEAN(#1:1.5,0)` | -^"t";7;;TRUE;"" | 7.0 | 4.0 | probe1 p2-c57 |

## I-array-place (2)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| pearson-13 | `PEARSON(#1:1.5,2*#1:1.5)` | -^1;2;3;4;5 | refused.array_argument | 1.0 | probe1 p2-c92 |
| sumxmy2-13 | `SUMXMY2(#1:1.5*2,#2:2.5)` | -^1\|2;2\|4;3\|5;4\|4;5\|5 | refused.array_argument | 42.0 | probe1 p2-c214 |

## K1-equal-decimals (10)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| fix-correl-4 | `CORREL(#2:2.3,#1:1.3)` | -^1\|0.1;2\|0.1;3\|0.1;4\|0.1;5\|0.1 | #DIV/0! | 0.0 | probe1 p2-c96 |
| fix-correl-5 | `CORREL(#1:1.3,#2:2.3)` | -^1\|0.1;2\|0.1;3\|0.1;4\|0.1;5\|0.1 | #DIV/0! | 0.0 | probe1 p2-c97 |
| fix-correl-9 | `CORREL(#1:1.3,#2:2.3)` | -^0.1\|1;0.1\|2;0.1\|3 | #DIV/0! | 0.0 | probe1 new-67 |
| forecast-4 | `FORECAST(3,#1:1.3,#2:2.3)` | -^1\|0.1;2\|0.1;3\|0.1;4\|0.1;5\|0.1 | #DIV/0! | 2.0 | probe1 p2-c119 |
| forecast-18 | `FORECAST(0,#2:2.3,#1:1.3)` | -^0.1\|1;0.1\|2;0.1\|3 | #DIV/0! | 2.0 | probe1 new-74 |
| fix-intercept-1 | `INTERCEPT(#1:1.3,#2:2.3)` | -^1\|0.1;2\|0.1;3\|0.1;4\|0.1;5\|0.1 | #DIV/0! | 2.0 | probe1 p2-c99 |
| fix-intercept-5 | `INTERCEPT(#2:2.3,#1:1.3)` | -^0.1\|1;0.1\|2;0.1\|3 | #DIV/0! | 2.0 | probe1 new-69 |
| skew-3 | `SKEW(#1:1.3)` | -^0.1;0.1;0.1;0.1;0.1 | #DIV/0! | -2.44948974278318 | probe1 p2-c132 |
| fix-slope-1 | `SLOPE(#1:1.3,#2:2.3)` | -^1\|0.1;2\|0.1;3\|0.1;4\|0.1;5\|0.1 | #DIV/0! | 0.0 | probe1 p2-c98 |
| fix-slope-6 | `SLOPE(#2:2.3,#1:1.3)` | -^0.1\|1;0.1\|2;0.1\|3 | #DIV/0! | 0.0 | probe1 new-68 |

## K1-range (21)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| avedev-12 | `AVEDEV(#1:1.2)` | -^3E307;1.7976931348623157E308 | 7.488465674311579e307 | #NUM! | probe1 new-165 |
| fix-correl-2 | `CORREL(#1:1.3,#1:1.3)` | -^1E+150;-1E+150;3E+150 | 1.0 | 0.0 | probe1 p2-c94 |
| fix-correl-3 | `CORREL(#1:1.3,#1:1.3)` | -^1E-90;2E-90;4E-90 | 1.0 | #NUM! | probe1 p2-c95 |
| fix-correl-7 | `CORREL(#1:1.3,#2:2.3)` | -^1E150\|1E150;-1E150\|-1E150;3E150\|3E150 | 1.0 | 0.0 | probe1 new-47 |
| fix-correl-8 | `CORREL(#1:1.3,#2:2.3)` | -^1E-81\|1E-81;2E-81\|2E-81;4E-81\|4E-81 | 1.0 | 1.04974655206008 | probe1 new-57 |
| forecast-26 | `FORECAST(1E308,#2:2.2,#1:1.2)` | -^-1E308\|1;0\|2 | 3.0 | #NUM! | probe1 new-147 |
| forecast-28 | `FORECAST(0,#2:2.2,#1:1.2)` | -^1E200\|1E-150;2E200\|2E-150 | 0.0 | #NUM! | probe1 new-150 |
| forecast-29 | `FORECAST(0,#2:2.2,#1:1.2)` | -^9\|1.5E308;10\|1.7E308 | -2.999999999999993e307 | #NUM! | probe1 new-152 |
| forecast-30 | `FORECAST(0,#2:2.2,#1:1.2)` | -^-1E-200\|1E200;1E-200\|3E200 | 2e200 | #DIV/0! | probe1 new-154 |
| pearson-10 | `PEARSON(#1:1.3,#1:1.3)` | -^1E+150;-1E+150;3E+150 | 1.0 | 0.0 | probe1 p2-c89 |
| pearson-11 | `PEARSON(#1:1.3,#1:1.3)` | -^1E-90;2E-90;4E-90 | 1.0 | #NUM! | probe1 p2-c90 |
| pearson-12 | `PEARSON(#1:1.3,#1:1.3)` | -^1E+200;-1E+200;3E+200 | 1.0 | #NUM! | probe1 p2-c91 |
| pearson-15 | `PEARSON(#1:1.3,#2:2.3)` | -^1E150\|1E150;-1E150\|-1E150;3E150\|3E150 | 1.0 | 0.0 | probe1 new-56 |
| pearson-16 | `PEARSON(#1:1.3,#2:2.3)` | -^1E-81\|1E-81;2E-81\|2E-81;4E-81\|4E-81 | 1.0 | 1.04974655206008 | probe1 new-66 |
| rsq-7 | `RSQ(#1:1.3,#1:1.3)` | -^1E+150;-1E+150;3E+150 | 1.0 | 0.0 | probe1 p2-c106 |
| rsq-10 | `RSQ(#2:2.3,#1:1.3)` | -^1E150\|1E150;-1E150\|-1E150;3E150\|3E150 | 1.0 | 0.0 | probe1 new-52 |
| rsq-11 | `RSQ(#2:2.3,#1:1.3)` | -^1E-81\|1E-81;2E-81\|2E-81;4E-81\|4E-81 | 1.0 | 1.10196782356202 | probe1 new-62 |
| skew-6 | `SKEW(#1:1.3)` | -^1E+200;-1E+200;3E+200 | 0.0 | #NUM! | probe1 p2-c135 |
| steyx-12 | `STEYX(#2:2.3,#1:1.3)` | -^1E150\|1E150;-1E150\|-1E150;3E150\|3E150 | 0.0 | #NUM! | probe1 new-53 |
| steyx-13 | `STEYX(#2:2.3,#1:1.3)` | -^1E-81\|1E-81;2E-81\|2E-81;4E-81\|4E-81 | 0.0 | 6.57128810616073e-82 | probe1 new-63 |
| trimmean-22 | `TRIMMEAN(#1:1.3,0)` | -^1.7E308;1.7E308;1.7E308 | 1.7e308 | #NUM! | probe1 new-171 |

## K2-last-digit (10)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| fix-correl-13 | `CORREL(#1:1.3,#2:2.3)` | -^75\|1010.1;38\|52504.13;1\|1008.2 | 3.1953566470952845e-5 | 3.19535664709215e-5 | probe1 new-107 |
| covar-14 | `COVAR(#1:1.3,#2:2.3)` | -^75\|1010.1;38\|52504.13;1\|1008.2 | 23.433333333333053 | 23.4333333333101 | probe1 new-115 |
| geomean-7 | `GEOMEAN(1E200,1E300)` | - | 1.0000000000000001e250 | 9.99999999999999e249 | probe1 p2-c24 |
| geomean-16 | `GEOMEAN(1E308,1E308)` | - | 1e308 | 1.00000000000001e308 | probe1 new-178 |
| kurt-10 | `KURT(#1:1.4)` | -^1000000.1;1000000.2;1000000.4;1000000.8 | 0.757655953959009 | 0.757655953958999 | probe1 new-157 |
| pearson-21 | `PEARSON(#1:1.3,#2:2.3)` | -^75\|1010.1;38\|52504.13;1\|1008.2 | 3.1953566470952845e-5 | 3.19535664709215e-5 | probe1 new-116 |
| rsq-16 | `RSQ(#2:2.3,#1:1.3)` | -^75\|1010.1;38\|52504.13;1\|1008.2 | 1.021030410213602e-9 | 1.0210304102116e-9 | probe1 new-112 |
| fix-slope-10 | `SLOPE(#2:2.3,#1:1.3)` | -^75\|1010.1;38\|52504.13;1\|1008.2 | 0.02567567567567537 | 0.0256756756756502 | probe1 new-108 |
| fix-covariance-p-8 | `_xlfn.COVARIANCE.P(#1:1.3,#2:2.3)` | -^75\|1010.1;38\|52504.13;1\|1008.2 | 23.433333333333053 | 23.4333333333101 | probe1 new-110 |
| fix-covariance-s-8 | `_xlfn.COVARIANCE.S(#1:1.3,#2:2.3)` | -^75\|1010.1;38\|52504.13;1\|1008.2 | 35.14999999999958 | 35.1499999999651 | probe1 new-111 |

## K3-near-line (3)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| steyx-19 | `STEYX(#2:2.3,#1:1.3)` | -^1000000.1\|1;1000000.2\|2;1000000.4\|4 | 3.111330348340935e-10 | 0.0 | probe1 new-123 |
| steyx-21 | `STEYX(#2:2.3,#1:1.3)` | -^1000.1\|0.1;1000.2\|0.2;1000.4\|0.4 | 3.0384081011611833e-14 | 0.0 | probe1 new-142 |
| steyx-22 | `STEYX(#2:2.4,#1:1.4)` | -^1\|2;2\|4;3\|6;4\|8.000001 | 3.8729833433088746e-7 | 3.86641345778976e-7 | probe1 new-143 |

## K4-slope-no-pair (2)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| fix-intercept-11 | `INTERCEPT(#2:2.2,#1:1.2)` | -^"a"\|1;"b"\|2 | #DIV/0! | #VALUE! | probe1 new-128 |
| fix-slope-12 | `SLOPE(#2:2.2,#1:1.2)` | -^"a"\|1;"b"\|2 | #DIV/0! | #VALUE! | probe1 new-127 |

## K5-no-number (2)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| devsq-2 | `DEVSQ(#1:1.5)` | -^;;;; | #NUM! | #DIV/0! | probe1 p2-c12 |
| trimmean-10 | `TRIMMEAN(#1:1.5,0.1)` | -^;;;; | #NUM! | #VALUE! | probe1 p2-c47 |

## K6-trimmean-1 (3)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| trimmean-5 | `TRIMMEAN(#1:1.5,1)` | -^1;2;3;4;5 | #NUM! | #VALUE! | probe1 p2-c42 |
| trimmean-6 | `TRIMMEAN(#1:1.4,1)` | -^1;2;3;4;5 | #NUM! | #VALUE! | probe1 p2-c43 |
| trimmean-15 | `TRIMMEAN(#1:1.5,TRUE)` | -^1;2;3;4;5 | #NUM! | #VALUE! | probe1 p2-c52 |

## K8-digits (2)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| percentrank-14 | `PERCENTRANK(#1:2.5,5,400)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | 0.5833333333333334 | #NUM! | probe1 p2-c158 |
| percentrank-34 | `PERCENTRANK(#1:1.7,#2:2.1,15)` | -^1\|1.5;2\|;3\|;4\|;5\|;6\|;7\| | 0.083333333333333 | 0.0833333333333333 | probe1 new-179 |

## K9-between (3)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| percentrank-28 | `PERCENTRANK(#1:2.5,1.5)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | 0.166 | 0.278 | probe1 p2b-c1 |
| percentrank-29 | `PERCENTRANK(#1:2.5,1.5,9)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | 0.166666666 | 0.277777778 | probe1 p2b-c2 |
| percentrank-36 | `PERCENTRANK(#1:1.4,1.5)` | -^1;1;1;2 | 0.5 | 0.833 | probe1 new-181 |

## K9-outside (4)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| percentrank-7 | `PERCENTRANK(#1:2.5,14)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | #N/A | #VALUE! | probe1 p2-c151 |
| percentrank-8 | `PERCENTRANK(#1:2.5,0)` | -^13\|3;12\|2;11\|1;8\|1;4\|1 | #N/A | #VALUE! | probe1 p2-c152 |
| percentrank-19 | `PERCENTRANK(7,8)` | - | #N/A | #VALUE! | probe1 p2-c163 |
| percentrank-38 | `PERCENTRANK(#1:1.2,30)` | -^1;2 | #N/A | #VALUE! | probe1 new-183 |

## O2-decimals (9)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| fix-correl-15 | `CORREL(#1:1.3,#2:2.3)` | -^0.1\|0.1;0.9\|0.1;0.5\|0.3 | -2.003086131649546e-17 | 0.0 | probe1 new-129 |
| fix-correl-17 | `CORREL(#1:1.4,#2:2.4)` | -^0.42\|0.02;0.58\|0.9;0.04\|0.83;0.22\|0.13 | 1.9223697221889745e-17 | 0.0 | probe1 new-135 |
| fix-correl-18 | `CORREL(#1:1.3,#2:2.3)` | -^0.3\|0.78;0.3\|0.74;0.55\|0.76 | 0.0 | -1.25192883228111e-17 | probe1 new-138 |
| fix-slope-13 | `SLOPE(#2:2.3,#1:1.3)` | -^0.1\|0.1;0.9\|0.1;0.5\|0.3 | -5.782411586589357e-18 | 0.0 | probe1 new-130 |
| fix-slope-15 | `SLOPE(#2:2.4,#1:1.4)` | -^0.42\|0.02;0.58\|0.9;0.04\|0.83;0.22\|0.13 | 3.753862133066147e-17 | 0.0 | probe1 new-136 |
| fix-slope-16 | `SLOPE(#2:2.3,#1:1.3)` | -^0.3\|0.78;0.3\|0.74;0.55\|0.76 | 0.0 | -1.734723475977e-18 | probe1 new-139 |
| fix-covariance-p-10 | `_xlfn.COVARIANCE.P(#1:1.3,#2:2.3)` | -^0.1\|0.1;0.9\|0.1;0.5\|0.3 | -6.167905692361981e-19 | 0.0 | probe1 new-131 |
| fix-covariance-p-12 | `_xlfn.COVARIANCE.P(#1:1.4,#2:2.4)` | -^0.42\|0.02;0.58\|0.9;0.04\|0.83;0.22\|0.13 | 1.5569143196891841e-18 | 0.0 | probe1 new-137 |
| fix-covariance-p-13 | `_xlfn.COVARIANCE.P(#1:1.3,#2:2.3)` | -^0.3\|0.78;0.3\|0.74;0.55\|0.76 | 0.0 | -2.40933816107917e-20 | probe1 new-140 |

## P1-rest (5)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| avedev-9 | `AVEDEV(#1:1.3)` | -^0.1;0.1;0.1;0.1;0.1 | 0.0 | 1.38777878078145e-17 | probe1 p2-c9 |
| kurt-8 | `KURT(#1:1.8)` | -^2;2;2;2;2;2;6;6 | 0.0 | -8.88178419700125e-16 | probe1 new-155 |
| skew-7 | `SKEW(#1:1.3)` | -^1E+150;-1E+150;3E+150 | 1.3628226080542627e-16 | 0.0 | probe1 p2-c136 |
| skew-11 | `SKEW(#1:1.3)` | -^100.21;100.17;100.25 | 5.329070518200865e-13 | 1.59872115546023e-12 | probe1 new-159 |
| trimmean-23 | `TRIMMEAN(#1:1.3,0)` | -^1E308;-1E308;1E-10 | 3.3333333333333335e-11 | 0.0 | probe1 new-172 |

## R1-far-apart (7)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| fix-correl-10 | `CORREL(#1:1.4,#2:2.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 1e-40 | probe1 new-77 |
| covar-11 | `COVAR(#1:1.4,#2:2.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 5e-41 | probe1 new-85 |
| pearson-18 | `PEARSON(#1:1.4,#2:2.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 1e-40 | probe1 new-86 |
| rsq-13 | `RSQ(#2:2.4,#1:1.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 1e-80 | probe1 new-82 |
| fix-slope-7 | `SLOPE(#2:2.4,#1:1.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 1e-40 | probe1 new-78 |
| fix-covariance-p-5 | `_xlfn.COVARIANCE.P(#1:1.4,#2:2.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 5e-41 | probe1 new-80 |
| fix-covariance-s-5 | `_xlfn.COVARIANCE.S(#1:1.4,#2:2.4)` | -^1\|0;-1\|0;1E-40\|1;-1E-40\|-1 | 0.0 | 6.66666666666667e-41 | probe1 new-81 |

## S-domain (9)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| acosh-2 | `ACOSH(0.5)` | - | #NUM! | #VALUE! | probe1 p1-c34 |
| atanh-1 | `ATANH(1)` | - | #NUM! | #VALUE! | probe1 p1-c36 |
| atanh-2 | `ATANH(-1)` | - | #NUM! | #VALUE! | probe1 p1-c37 |
| atanh-5 | `ATANH(TRUE)` | - | #NUM! | #VALUE! | probe1 new-232 |
| fact-9 | `FACT(171)` | - | #NUM! | #VALUE! | probe1 p1-c65 |
| fact-15 | `FACT(171.5)` | - | #NUM! | #VALUE! | probe1 new-208 |
| quotient-3 | `QUOTIENT(5,0)` | - | #DIV/0! | #VALUE! | probe1 p1-c101 |
| quotient-4 | `QUOTIENT(0,0)` | - | #DIV/0! | #VALUE! | probe1 p1-c102 |
| quotient-11 | `QUOTIENT(5,#1.1)` | -^;;;; | #DIV/0! | #VALUE! | probe1 p1-c109 |

## S2-intercept-ends (2)

| Case | Formula | Inputs | emend-calc | LO | Probe line |
|---|---|---|---|---|---|
| fix-intercept-12 | `INTERCEPT(#2:2.2,#1:1.2)` | -^1E200\|1E-150;2E200\|2E-150 | 1.5e-150 | #NUM! | probe1 new-149 |
| fix-intercept-14 | `INTERCEPT(#2:2.2,#1:1.2)` | -^-1E-200\|1E200;1E-200\|3E200 | #NUM! | #DIV/0! | probe1 new-153 |
