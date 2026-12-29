# M14 part 2 P3: the stop report of the dry run

At eb1ca5d, 2026-12-29, 04:34:07Z to 04:47:04Z: **204 as expected, 0 not, 0 FINDING, exit 0**. I read no difference as a
fault of the crate. Nothing is pushed: 46 commits over 39461a2, the tree clean.

- 63bf1aa: ruling U and the changelog, at planning's hashes.
- eb1ca5d: `tools/calc-survey/cases/0075.txt` and its test. No crate changes since dcd7f33, so no corpus was read.

## The reference run

794 cases written and read, both controls back at 6, none stale. Of the 792: 534 agree, 256 differ, 2 are refused; no
difference or refusal is without a tag. The 534: 224 the same double, 155 an error, 153 by 15 digits, 2 by LibreOffice's
two steps. One planted value was counted as one difference more.

Every difference, with its tag and its probe line, is in `dry1-differences.md`. 78 are under an `LO-` cause, 180 under a
choice (the 2 refusals with them). No case under an `LO-` cause agrees. The log prints each cause's sentence and checks it in
the saved page.

`SLOPE` and `INTERCEPT` over equal xs (item 2): both have an `LO-` cause, since the records hold Excel's `#DIV/0!` for each:

- `SLOPE`: F28t008, `records/logs/m11p6-round2/results-read11.txt`.
- `INTERCEPT`: intercept-4, `records/logs/m12p4-excel/round1-results-cases12.txt`.

In both the xs are 5, 5, 5. Excel has not been asked for three xs of 0.1, where LibreOffice departs.

## The second reference

`exact.py`, Python 3.14.4 with its `decimal` 1.70 (libmpdec 2.5.1): fractions for the statistics, 400 digits for series,
roots and logarithms. It reads the 509 numbers `emend-calc` gives to the cases sent. **483 are the nearest double, 26 are
not**, each with a cause; a changed last bit is counted as one more. Where a choice decides which numbers are read, the script
follows that choice, so it says nothing about the choice.

| Case | emend-calc | The nearest double | Cause |
|---|---|---|---|
| fix-correl-10 | 0.0 | 1e-40 | limit: R1 (`precise.rs`) |
| covar-11 | 0.0 | 5e-41 | limit: R1 (`precise.rs`) |
| pearson-18 | 0.0 | 1e-40 | limit: R1 (`precise.rs`) |
| rsq-13 | 0.0 | 9.999999999999998e-81 | limit: R1 (`precise.rs`) |
| fix-slope-7 | 0.0 | 1e-40 | limit: R1 (`precise.rs`) |
| fix-covariance-p-5 | 0.0 | 5e-41 | limit: R1 (`precise.rs`) |
| fix-covariance-s-5 | 0.0 | 6.666666666666666e-41 | limit: R1 (`precise.rs`) |
| fix-covariance-p-14 | 0.0 | 7.401486830834377e-17 | limit: R1 (`precise.rs`) |
| fix-correl-15 | -2.003086131649546e-17 | -2.0030861316495456e-17 | limit: last digits of a rest (`precise.rs`) |
| fix-slope-13 | -5.782411586589357e-18 | -5.7824115865893565e-18 | limit: last digits of a rest (`precise.rs`) |
| fix-covariance-p-10 | -6.167905692361981e-19 | -6.16790569236198e-19 | limit: last digits of a rest (`precise.rs`) |
| skew-7 | 1.3628226080542627e-16 | 1.362822608054263e-16 | limit: last digits of a rest (`precise.rs`) |
| skew-11 | 5.329070518200865e-13 | 5.329070518200864e-13 | limit: last digits of a rest (`precise.rs`) |
| forecast-24 | 2.401919801264265e+16 | 2.4019198012642644e+16 | limit: the slope given as 0 (`precise.rs`) |
| forecast-25 | 1.0 | 0.0 | limit: the slope given as 0 (`precise.rs`) |
| steyx-21 | 3.0384081011611833e-14 | 3.0384085438580784e-14 | limit: STEYX near a line (`precise.rs`) |
| fix-stdevp-7 | 0.15999999999999998 | 0.16 | limit: halfway (`precise.rs`) |
| fix-stdev-5 | 0.0 | 7.071067811865475e-171 | limit: the variance below the doubles (`precise.rs`) |
| fix-stdevp-5 | 0.0 | 5e-171 | limit: the variance below the doubles (`precise.rs`) |
| fix-intercept-2 | 27.30326116934413 | 27.303261169344125 | design: INTERCEPT's last step (`numeric.rs`) |
| fix-intercept-12 | 1.5e-150 | 0.0 | design: INTERCEPT's last step (`numeric.rs`) |
| harmean-11 | 3.3600000000000003 | 3.36 | design: HARMEAN in plain doubles (`statistics.rs`) |
| harmean-13 | 3.2621359223300974 | 3.262135922330097 | design: HARMEAN in plain doubles (`statistics.rs`) |
| sqrtpi-1 | 1.7724538509055159 | 1.772453850905516 | design: SQRTPI in plain doubles (`angles.rs`) |
| sqrtpi-2 | 2.5066282746310002 | 2.5066282746310007 | design: SQRTPI in plain doubles (`angles.rs`) |
| sqrtpi-5 | 2.5066282746310002 | 2.5066282746310007 | design: SQRTPI in plain doubles (`angles.rs`) |

Two of the causes are thinner than the rest:

- `SQRTPI(1)` and `SQRTPI(2)` are one unit off. The module says only "the square root of x times pi"; the cause is its line of
  code, the product in plain doubles. Its words do not say the last digit can be wrong.
- `STDEVP` of 0.6, 0.3, 0.5, 0.7, 0.3 is 0.15999999999999998: the true value lies 10^-17 of a unit from halfway. By the
  module's words either double can come; a person sees 0.16 at 15 digits.

## The size

Four commits in turn at one path, i686 musl:

| Code | Not linked | Linked |
|---|---|---|
| 39461a2 | 353136 | 488320 |
| bf26eef, P1's 24 | 365900 | 499692 |
| ec8b926, the fix | 368324 | 502920 |
| eb1ca5d, all | 385384 | 517608 |

The part adds 32248 and 29288. P2's run had 32232 and 29256: 39461a2's figures move by 16 and 32 with the directory, inside
the 48. The core's budget is 420120, unchanged.

## The rest

- The gate: nine PASS. Tests on both targets: 516, 151 (one new), 31.
- The older files: 0068, 0069 and 0070 do not move; 0074 moves in covariance-p-9 and covariance-s-6 alone. Excel's 44 answers:
  41 equal at both commits.

## Where I departed from the note

1. The file has 792 cases and the controls, not about 680: the added error orders and pair cells came to more.
2. A second probe of 154 forms, for the cases added since the first. It ran twice: the second time with one form more, for
   `VARP`'s fifth case.
3. Three tags the note does not have. `C-cell-passed-over`: a boolean in an area of `TRIMMEAN`, `PERCENTRANK` and `VARP`, for
   which I have no page's sentence saved. `C-stdeva-typed`: `STDEVA(1,TRUE,"3")`, since the page of `STDEVA` lacks the sentence
   `VARA`'s has on typed texts. `I-array-place`: the two refusals.
4. A pair with a boolean cell stays a choice (`C-pair-left-out`), though most of the pages say such cells are ignored.
   LibreOffice counts the boolean; the choice is that the whole pair goes.
5. The driver's logic was tried first with a stand-in for the image, which copies the file and recalculates nothing. The image
   ran once on `0075.txt`.
6. `exact.py`'s first tries had misses of its own making: whole numbers cut to 15 digits, `LCM` of no number, `PERCENTRANK`
   from 16 places. I corrected them by the modules' stated rules, before the dry run.

## ASKs

1. The word for the logged run, by the same driver, with this report's figures.
2. `SQRTPI`'s last digit: a line in part 4's list of the modules' sentences to correct, no change now?
3. The tags of item 3 above, and item 4 as it is?

## Files

- `<phase>/dry1/run.log` 55244fc94b65db9766e488ebc50aea6740710303f4bea8d51e0ea2312c812136
- `<phase>/scripts/m14p2-p3-run.sh` 92f3d93ae29f4037b5b518701ab8e3ab29ab26440976557a0ca1c85d31792383
- `<phase>/dry1-differences.md` 7299732cbc0fc52645fea1ee86c237b03d704fce91d8f70c991ac17b7dc1c60e
- `<phase>/scripts/exact.py` e63d92da9b823d7ef010b3db6e9607cce7d12e63429ea3aefa0c7735b6f2bf53
- `<phase>/scripts/cases-map.txt` f4e906cdc889d554f10de0d589c986c4c148ee36be9297bf43c0a818200fd616
- `<phase>/scripts/page-sentences.txt` b478300f8d8ce2a1477b97ffcdaea71f7a927d323e9b4d508844e0d104ab2ffb
- `<phase>/scripts/exact-causes.txt` 5a55dc916e7a6055ece630f07d37a4b449ba35ae8c5b7949ae206b64e6b20cc2
- `<phase>/dry1/compare.txt` 26cfaab432fffd9d018bddab837be8996f56dcde16482f041ec1b33c159cbc38
- `tools/calc-survey/cases/0075.txt` cdf4c82075c739702f991fc31994f3a06cbb403d3be9a89f129e20b9ccb576ef
