# M14 part 3 P1: the stop report after the dry run (specs/0076, ruling A)

The dry run is clean: 249 checks as expected, 0 not, 0 findings, exit 0. No
result of an old caller moves, on either target. Nothing is pushed. The code departs from the note
in five places, listed below; ASK 1 is about them.

## The commits, on 4d7661c

- 022015d: the note accepted (the spec, f86abc35...bd182a).
- d6db3fe709a4cf2816938cb740ff20f6cf07a07e: the code and its tests, 11 files.

## The run

`<phase>/dry1/run.log`, 3294 lines, sha256
262033634b98d7c992ca1db2155bf8b3c5910199fcedc64b14825d7273850690,
18:51:42Z to 19:08:25Z on 2026-12-29. Driver `<phase>/scripts/m14p3-p1-run.sh`, sha256
469c05dc871289da2f3fc58cc09a48b6ac0cee3710b2b383509705e3b948a225. Its lanes were
tried in copies first; this is the one whole run.

- The gate's nine steps pass, privacy included.
- Both targets: emend-calc 527 (516 before), calc-survey 151, ref-survey 31. Core
  budget 420120, unchanged.
- No code of emend-calc outside the tests calls a platform routine for these or
  for the angles. The same search finds 16 lines at e7eda0b, and a planted call.
- 52 rules changed in a copy, two of them on both targets: each of the 54 runs fails the named test.
- The 39, on copies: the output is the base byte for byte (71dc9f1d...).
- Older case files, e7eda0b against d6db3fe: 0069, 0074 and 0075 do not move. 0068:
  log-10 alone. 0070: 11 cases of IRR and RATE, by at most 7.2e-14 of the value,
  both values of each in the log (lines 3018 on). No kind changed.

## Ruling A, by item

**1, the claim.** Of 432000 inputs in 36 kinds each result is the nearest double (values
of 90 digits); with the platform's routines and 0.4.0's forms it was 379543. The 15 checksums (1880000 results) are the same bits on both targets.
1048576 running discounts each equal the one worked by itself.

**2, the financial functions.** Formulas kept. Nearest double, before and after, on the host:

| | read | before | after |
|---|---|---|---|
| PV | 1998 | 1040 | 1243 |
| FV | 1949 | 637 | 1154 |
| PMT | 2000 | 1110 | 1232 |
| IPMT | 1945 | 510 | 537 |
| PPMT | 1945 | 288 | 327 |
| NPER | 1742 | 283 | 276 |
| NPV | 2000 | 580 | 787 |
| LOG, a base written | 2000 | 1432 | 1432 |
| IRR | 1000 | 371 | 377 |
| RATE | 940 | 290 | 339 |

NPER loses 7. IPMT and PPMT still miss without limit where their terms cancel (the
largest misses are the same before and after), as the note says: no bound.

**3 and 4.** `LOG(1000,10)` is 2.9999999999999996; `LOG(100,10)` 2, `LOG(536870912,2)`
29. `(-8)^(1/3)` is unchanged.

**5.** irr-5 moves from 0.19999999999999934 to 0.20000000000000082, as accepted.
Of 6000 calls each, `IRR` refuses 1662 and `RATE` 2284, before and after; none settles in one
version alone. Rates move by at most 1.1e-11 and 8.9e-15.

**6, the old callers.** Moved: 0 of 440000 on the host, 0 of 440000 on i686. Their
tables and tests are unchanged. The bounds, relative to the result, w = 2^-106,
worked by `<phase>/scripts/old-bounds.py`:

| | result | old bound | new bound |
|---|---|---|---|
| SINH | all | 181 w | the same |
| COSH | all | 98 w | the same |
| TANH, FISHERINV | all | 246 w | the same |
| ASINH | from 2^-27 | 2^-73.0 | 2^-75.6 |
| ASINH | from 1 | 77 w | 59 w |
| ACOSH | from 2^-25.5 | 2^-74.7 | 2^-80.4 |
| ACOSH | from 1 | 80 w | 62 w |
| ATANH, FISHER | from 2^-27 | 2^-73.9 | 2^-76.3 |
| ATANH, FISHER | from 1 | 46 w | 37 w |
| GEOMEAN | 1 number; 2; 1000 | 122 w; 102; 75 | 109 w; 96; 75 |

The first three rows do not change because the exponential of one double runs the
same operations as before. A smallest result's bound is the worst: it comes from the
argument's own error next to 1. Seen over 31950 arguments, the logarithm's pair stays inside: at
most 29.2 w absolute new, 28.8 old. These bounds are worked by hand, not
by the run; I found no bound of these functions written in part 2's spec, reports or records, so the old column is worked now too.
The old logarithm did fail just below 1: up to 8.3e10 w of the result, and 387 of
20800 such numbers not the nearest double; the new one 5.2 w and 0. Above 1 both hold.

**7.** Results below 2^-1022 are kept and rounded once. The tagged case is P5's.

**8.** The exact powers: 11509 whole powers of 2, 4, 8, 1024, 0.5 and 0.25 and their
negatives over the doubles' whole range; signs of a base below 0 past 34. Excel's held doubles: 75 of
125 numbers (74 before), log-10 gained, none lost; each by case name. To 15 digits 98 (99
before): irr-5. No kind changed.

Time, nanoseconds a call, the least of three readings outside the run on a machine not idle:

| | host before | after | i686 before | after |
|---|---|---|---|---|
| EXP | 7 | 882 | 23 | 905 |
| LN | 6 | 1007 | 21 | 1022 |
| LOG10 | 12 | 1060 | 22 | 1060 |
| log to base 2 | 6 | 1045 | 21 | 1058 |
| x^y | 18 | 1904 | 74 | 1945 |
| (1 + rate)^n | 23 | 1906 | 49 | 1917 |
| that less 1 | 42 | 1909 | 93 | 1952 |
| a running discount | not read | 12 | not read | 12 |

The run's own readings, beside its other lanes, are higher: up to 2658 ns.
Size on i686 musl: recalculate not linked 378632, linked 510792; the move alone takes
off 6752 and 6800 bytes.

**9, the tests of 0.4.0 changed.** `NPV(1E308,100,200)` to 1E-306; LOG's test, with `LOG(1000,10)`, and
`LOG(125,5)` written out, and the lines `LOG(100,10)` and `LOG(536870912,2)` added; `expected` in
`math/tests.rs`, its three values written out. No other.

## Where the code departs from the note

1. Rates below 2^-60 take a branch of their own (the rate with its second term),
   and periods above 2^900 are scaled. As designed, the digits were lost for rates below about 1e-307.
2. `x^-1` has no branch of its own: the general quotient gives the division's double.
   All 1078 doubles whose reciprocal lies nearest a middle were found by factoring; each is right.
3. Two cuts of the exponential became one, at 1000; two pieces no test could show were taken out.
4. The nearest double is missed at `e^(2^-53)`, which lies 2^-107 above a middle and gives 1.
   It is inside the claim's exception, and named in the module's document.
   Some subnormal rates times 2.5 are the same. Such inputs are not in the table.
5. One guard, `.max(-1022)`, has no row: no test can show it.

## Limits of the run

- With musl's log10 put in on i686, all tests pass: it gives the nearest double for
  the 10000 inputs of that checksum. That row runs on the host alone.
- Values against 90 and 70 digits are taken on the host; the checksums carry
  the routines to i686, and `the_financial_functions_give_one_checksum` the financial functions.
- The independent check of CLAUDE.md is not made yet; in part 2 it came with the logged run.

## ASKs

1. Are the five departures accepted?
2. If so, the word for the logged run by the same driver, the independent check and the record commit.
