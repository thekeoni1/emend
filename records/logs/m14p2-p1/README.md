# Milestone 14 part 2 P1: twenty-four functions of mathematics (specs/0075)

Rulings A, B and C. `emend-calc` computes 196 functions, 24 more: `SIN`, `COS`,
`TAN`, `ASIN`, `ACOS`, `ATAN`, `ATAN2`, `SINH`, `COSH`, `TANH`, `ASINH`, `ACOSH`,
`ATANH`, `DEGREES`, `RADIANS`, `SQRTPI` (`eval/angles.rs`), `EVEN`, `ODD`, `FACT`,
`COMBIN`, `PERMUT`, `QUOTIENT`, `GCD` and `LCM` (`eval/whole.rs`). The first
thirteen use the crate's own routines (`eval/precise.rs`). Excel was not asked:
part 4 does that.

`<phase>` is `<home>/.cache/emend-build/m14p2-p1`. Line numbers are `run.log`'s.

## The commits

- dcaa102, 45a19d2: the spec and ruling A; b00c772: ruling B; 96ab708: ruling C.
- d36eef0: a panic is a failure in the test of the 31's counts (`specs/0074` R 4).
- b71577d: the 24 and their tests.
- 6216500: four checks taken out that changed no result; also, not named in its
  message, a `max(0.0)` in `ODD`, and the step that makes a -0 a 0, moved from
  `angles.rs`'s two inputs to its result.
- e7d3a7d: two cases of a count of 1, the first dry run's finding.
- f277c20: the 128-bit steps taken out. The logged run's code.

## Files

| File | What it is | sha256 |
|---|---|---|
| run.log | the logged run at 96ab708 | ebd981b4535ce83ba88f7dc23f2f2309a7be124b1cc3406407d9590ed542b971 |
| m14p2-p1-run.sh | its driver | 8f443d0dedff6ecf3d37d0bc24fea043886ba08a3973322d88a2e02b73b0dc69 |
| dry1-run.log | the first dry run at 6216500 | d4b72a7d1ab43482ed05874055d8ec05237172d68cfc476103005632547d906e |
| dry2-run.log | the second dry run at f277c20 | b862f590e73ed597d0801f764b0744b3171939209c1b5b7186590c4b26950a1e |
| stop-report.md | the report after the first | fc90d24897af7df08e6f33d32371ddcb90011a2812f1de2af83be5cbe730e574 |
| stop-report-2.md | the report after the second | 07db5d2dea06c68ba0168c005d00eea9f6a026c22f7a50b6f0f18b70c85d7a34 |
| design-note.md | the note ruling A reads | 5b4b1a2f3b77e8f661670791b2eda69de8f6dfc65fe4530fd18b11b77c66e54d |
| fix-1.diff | the two cases of e7d3a7d | f3edd928cb08135bd8e2873d08f5f68e85ee25c8d15f10cd783f3f5d8a077edb |
| sizes.md | the sizes on i686 | 9b25d051ab8bacb22531e3559a7d6e5861935bc859dd60ec5940a7124d19240c |
| independent-check.md | the independent check | (in the commit message) |

Each log prints its driver. The driver of the logged run is the second dry run's
but for ruling C's commit and its sha256. The saved pages of Microsoft are not
recorded (ruling C 4).

## The logged run

From 06:24:03Z to 06:39:35Z on 2026-12-28: 255 as expected, 0 not, 0 FINDING, exit
0 (3592). The second dry run had 251, 0 and 0. The first had 231, 1 and 0: with
the check for a count of 1 taken out no test failed (dry1-run.log 2374). It was a gap
in a test, closed by e7d3a7d.

- The gate: nine PASS (654 to 673).
- Tests on the host and on i686: emend-calc 455, calc-survey 150, ref-survey 31
  (1155 to 2064).
- The core's budget: 420120, unchanged (2154).
- The whole-workbook recalculation over copies of the 39: the base's output byte
  for byte, but for 446 lines of 55 functions and a class, each 0 or `unproven`
  (3399, 3402). No call of the 24 moved a line. The corpus equals its manifest
  before and after (2907, 3405).
- `0068.txt`, `0069.txt`, `0070.txt` and `0074.txt` give the values of 39461a2 (3452 to
  3470).

## The same bits, and what is shown of them

- The thirteen routines equal 504 reference values and 13 checksums of 10000
  inputs each, on both targets, by
  `the_precise_routines_give_the_nearest_double` and
  `the_precise_routines_give_one_checksum`. With the standard library's `sinh` put
  in, the second fails on both (2294, 2306).
- That is the claim: these inputs give these bits on the host and on i686 musl.
  "The nearest double" is said of the inputs a test holds. A target without
  SSE2 doubles is not covered; part 4 states it.
- `FACT`, `COMBIN` and `PERMUT`: every `COMBIN` and `PERMUT` below 2^53 for a number to
  100, and each such `FACT`, is exact
  (`every_result_below_2_53_is_exact`). Of 349634 values, `COMBIN` to 1100 and
  `PERMUT` to 400, none is not the nearest double (3557); with the low part of the
  quotient dropped, 254920 are not (3560). It is not proven for every number.
- `ATAN2` is not the nearest double for every input: the independent check built
  inputs to fail, and 124 of 2100 are one unit in the last place off, with the same
  bits on both targets.
- The reference values are Python 3.14.4's (`decimal` with libmpdec 2.5.1 at 90
  digits, and whole numbers), made again in the run and equal (3568 to 3585).

## The rules, each changed in a copy

44 rules, one of them on both targets, and the counts of the 24 moved four ways:
49 changes, and the named test fails each time (2157 to 2903). The rows stand in the
driver. For the loop's stop at a factor too large for the pair the test runs out of its 60
seconds (2482), and passes with the stop (2487).

## What the independent check found

Its answer is `independent-check.md`, verbatim: YES for what the code computes and
PARTLY for its text, PARTLY, PARTLY. On both targets it ran 218790 inputs of the
thirteen routines, chosen at the edges, and 72630 calls of `FACT`, `COMBIN`,
`PERMUT`, `GCD` and `LCM`. It found no value wrong but the 124 of `ATAN2` above. After
it, sentences of this file and of `sizes.md` were corrected; no check read the
corrections. The code, its comments and the tests are unchanged. For planning:

- **Four rules no test holds, and no row of the driver changes.** The code is right
  in each:
  - `ATANH` below -1: with that side of the check lost, `ATANH(-1.5)` panics in a debug
    build and no test fails;
  - `RADIANS`'s one factor (`DEGREES`'s has a row);
  - `COMBIN` by the smaller of the count and the rest: without it
    `COMBIN(1E10,9999999999)` does not return in 30 seconds;
  - the exact `n - back` in a product, for numbers past 2^53.

  So "What no test holds" in `stop-report-2.md` ("Nothing I know of among the rules") is
  wrong.
- In `precise.rs` some branches can go with no test failing: that of 2^-27, the
  series of `sinh` and `tanh` below 0.3, that of 2^-60 in `angle`, and the second term
  for a large `asinh` and `acosh`. The third changes results. Ruling B 2 says that code no test
  holds does not stay.
- Two comments are wrong. `precise.rs` says "60 digits" for the reference values; they have
  90. `whole.rs` says that a factor from 2^996 leaves no number in the pair; some up to about
  2^997 do leave one, and 1E300, above 2^996, is computed. Both stop reports
  repeat the bound.
- `stop-report.md` tells of a trial of the fix, and of rows tried again, that no
  recorded log shows.

Not recorded, since ruling C 4 does not list them: `<phase>/rows1/run.log`, sha256
ca5d92dd453ba986b223fa05b5c2a58acd22495809fb71be102d54b7321770d3; the maker of the reference tables, `<phase>/scripts/make-reference.py`, sha256
5e7beacaea39c48b578e9597ed8c39ae6ee26b3210d588253a299e0ee60d768d.

## Choices for part 4 to ask Excel

- `SIN`, `COS` and `TAN` are `#NUM!` from 2^27.
- `PERMUT(0,0)` is `#NUM!`, by the page.
- The whole part is taken before the range is judged: `FACT(-0.5)` is 1.
- `DEGREES` and `RADIANS` multiply by one factor, 180/pi or pi/180 as a double.
- `EVEN(0)` is 0, `ODD(0)` 1, and from 2^53 `ODD` gives the number back.
- `COMBIN` and `PERMUT` take a number of any size.
- `SQRTPI(6E307)` is `#NUM!`: the product with pi passes the doubles, the root
  would not. It is not in the module's list of choices.
- The 15-digit decimal in `EVEN`, `ODD`, `QUOTIENT` and every whole part.
- A boolean is `#VALUE!` in `QUOTIENT`, `GCD`, `LCM` and `SQRTPI`; in an area of `GCD` or
  `LCM` it is passed over, as a text is.
- `LCM` with a 0 is 0 whatever the others; `GCD` and `LCM` of no number are 0;
  `LCM` is `#NUM!` for a number from 2^53.

`EXP`, `LN`, `LOG`, `LOG10`, `POWER`, `^` and the financial functions keep the standard
library's routines, whose last digits can differ between targets (ruling A 2).
