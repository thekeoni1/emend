# Fourth independent check of M14 part 3 P1 (specs/0076), code at ffe764a

Summary. One result on an exact middle is still wrong and named nowhere: `plain_mean`, under `TRIMMEAN`, can give the odd double, as for -29157689856754120, -9093513025657916 and
a small pair that cancels. The routine is older than P1. The README's "gave the even one for each of 34167" is true of what was tried, but its generator could not show the fault.
Ruling H itself is done as written; I found no wrong discount, no missing log line and no wrong number, only loose words.

"src" is check4/src/crates/emend-calc/src/eval. My programs are in check4/scratch, on a copy of precise.rs built for the host and i686 musl; exact values from Python's fractions,
whole numbers, or decimal at 150 digits. I did not run the crate's own tests.

## 1. Does the last commit do what ruling H says, and nothing else? YES

- The code change is one field (precise.rs 571, 586) and one branch (601 to 603). The rest is comments (41 to 44, 65 to 67, 472, 598 to 600) and one test (precise/tests.rs, the end).
- H 1: done, with the module's sentence on `Growth` (66, 67). H 2: the condition stays (474) and the README says so (37). H 3: 63 rows, the fifth run.
- The reason holds: for n from 1, (1 + rate)^-n is a whole number over a power of 2 only where 1 + rate is a power of 2; then `base.1` is 0 and `power` is exact.

What I tried, the same bits on both targets:

| Inputs | Count | Wrong |
|---|---|---|
| Discounts of 9997 rates: huge, tiny above -1, whole, two decimals, 2^k - 1 and its neighbours; periods 1 to 3 and those that end near 2^-899 to 2^-1080, or as far upward | 133679 | 0 |
| of them past 2^-900 / above 2^900 / exactly 2^-1075 | 73161 / 22497 / 32 | 0 |
| Rates 2^k - 1, k 1 to 53, and 2^-k - 1, k 1 to 53, against the exact power of 2, 0 or infinite (each on both targets) | 1783 | 0 |

- Not the nearest double: rate 2^55 at periods 2 and 18 alone, 2.1E-17 and 1.2E-15 of a last bit from the middle, so inside the claim's exception.
- Remark U1. The branch is also taken above 2^900, for a rate near -1. That is right, but the commit message, callers.md 29 and the ruling name 2^-900 alone.

## 2. Do the logs contain every line required, and do run-5.sh and the printed script agree? YES

- run-5.log 5 to 471 are the 467 lines of run-5.sh but for `<drive>`, in two of them (439, 458 of the script). The sha256 on line 3 is run-5.sh's; so for runs 1 to 4.
- 346 as expected, 0 not, 0 FINDING, exit 0 (3638), counted by me. The others: 298, 309, 327 and 1 not with exit 1, 335; the dry run 249.
- 65 control lines (2395 to 3152) for rows 1 to 63, rows 40 and 42 on both targets. Row 63 takes out the new branch and fails the new test (3152).
- The new check has its row; the one condition without a row that ruling H 2 excuses is `y.fract() != 0.0` (474). I took it out in a copy: 300000 squares to whole powers past 34, none differs.
- Remark U2. `m.0 == 1.0` (468) and `square.0 == m` (419) have no row either. The third check found that tests fail without them. They are of earlier commits; H 2 does not name them.
- The driver holds ad59067's spec by the sha256 of the spec I was given. The new middle is in the log on both targets, before and after (3556, 3566, 3576, 3586, 3591).

## 3. Does every number and quoted string appear in a primary? YES for the numbers; six places are loose

I read every cited line of run-5.log, run-3.log 2418, and precise.rs 361 to 366, 469 and 474: each holds what is said of it. All sha256 in the tables are right (27 papers, 24 scripts), and each
file of the record but README.md is in them. rows-56, rows-58, rows-62 and rows.tsv hold 56, 58, 62 and 63 rules, and runs 3 and 4 used one file. 123195 is the sum of 3492 to 3498.

Loosely worded:
- README 68, 69: the mean's sentence reads as an answer for all such means; it is one for the 34167 built (question 4).
- README 68: "`FACT`, `COMBIN` and `PERMUT` can give either double there". No `FACT` from 2 to 170 lies on a middle, and whole.rs 29 to 32 says "near the middle", past 2^100.
  All 47294 middles of `COMBIN` and `PERMUT` I tried went to the even one.
- README 66: "nothing calls it so", of `Growth::at` for growth (ruling H 1 and finding-discount.md say the same). `Discounts::next` does (604): at a rate of -0.3, where 1 + rate is no double,
  the discounts grow and from period 1750 go by `at`. None of them can be a middle, so no result is wrong.
- README 65: "it is 0, before and after" follows "Up to f2dc6c8 it was the least double"; before means 0.4.0.
- callers.md 29: U1.
- callers.md 31: "the exact product" is exact only while a pair holds it; past that it is a rounded pair.

The documents the last commit changed in precise.rs:

| Line | Sentence | True? |
|---|---|---|
| 41 to 43 | "a power of 2, which adds exponents" | loose: it multiplies the exponent by the power, and only where the result is a power of 2 too |
| 43 | "a square, which goes by its root" | loose: only to a power that is not whole; a whole one past 34 goes by the logarithm |
| 65, 66 | a discount goes by `power` where it can lie on a middle | yes |
| 66, 67 | `Growth` can give the odd double | yes |
| 471 to 473 | the root to twice the power | yes |
| 570 | "1 + rate, exact" | yes, as a pair |
| 598 to 600 | past these each is worked by itself; one of a double can be 2^-1075 | yes |

Remark U3. The document of `Discounts` (564 to 567) says "each the last one times the first"; that is so between 2^-900 and 2^900 alone, as the comment in `next` says.

## 4. Is any value left on an exact middle, not given as the even double and not named? YES, one: `plain_mean`

Error U4. precise.rs 1160 to 1174, called by `TRIMMEAN` (statistics.rs 268).
- `TRIMMEAN` at a percent of 0 over -29157689856754120, -9093513025657916, -1.296875 * 2^-49 and 1.296875 * 2^-49. The sum is exact, and the mean is
  -9562800720603009, the middle of two doubles. `plain_mean` gives ...010, the odd one; the even one is ...008. The same on both targets.
- Of 142198 such lists (4 to 6 numbers, all below 0 but for a small pair that cancels), 5493 give the odd one. With the large numbers above 0: 0 of 43842, since `trimmed` sorts
  and the small pair then cancels first.
- The cause: adding the small number to a pair whose second double is not 0 rounds, and taking it away again does not undo that. The mean ends a hair to one side.
- Its document (1155 to 1159) names numbers that cancel to 10^-14 of their size, and results below 2^-1021. Neither is the case here: the large numbers do not cancel.
- scripts/mean-middles.rs could not show it: its lists with a cancelling pair use 2^-60 alone, put last, and it checks 2600 of them.
- Weight: one last bit, for a list built for it. It is no fault of P1: specs/0075 made the routine and no commit of P1 moves it. One sentence in the document, as `Product` and `List` have, would close it.
- I called `plain_mean` with the numbers sorted as `trimmed` sorts them, not the evaluator. That `TRIMMEAN` passes all four on is read from statistics.rs 255 to 268.

Every other routine:

| Routine | Can the value lie on a middle? | Given |
|---|---|---|
| `exp`; `sin`, `cos`, `tan`, `sinh`, `cosh`, `tanh` and their inverses; `ln`, `Growth::logarithm` | no: not rational but at 0 or 1, where it is exact | |
| `atan2`, `atan` | not itself; a subnormal quotient y / x can, the angle a hair below | named, 28 to 31 |
| `log10`, `log2` | no: rational only as a whole number | |
| `LOG` to another base; `NPER`, `PV` and their like; `INTERCEPT` | plain doubles, which round to even at each step | no claim |
| `(-8)^(1/3)` | no: a middle to the third power or more has too many bits | |
| `power`, 1/2 | no: the root of a double is never one | |
| `power`, whole up to 34 | yes | even, exact pair |
| `power`, a power of 2 | yes, 2^-1075 alone | 0 |
| `power`, not whole | yes, of a square alone | even, by the root |
| `power`, whole past 34, not of a power of 2 | no: 3^35 has 56 bits | |
| `Discounts` | yes, 2^-1075 alone | 0 |
| `Growth::at` upward, `Growth::less_one` | yes | either, named, 66 and 67 |
| `List` and the functions over two lists | yes | either, named, 818 to 820 |
| `Product` | yes | either, named, 1105 |
| `plain_mean` | yes | either, NOT named (U4) |
| `FACT` | no, none of 2 to 170 | |
| `COMBIN`, `PERMUT` | yes | even in 23137 and 24157 tried; whole.rs names values near a middle past 2^100 |

The powers' rows rest on the reasoning above and the third check's trials; I did not try whole powers and squares on middles again. The rows of `List` and `Product` I read and did not try.

Remark U5. `covariance`, `correlation`, `slope`, `determination`, `error_of_line` and `line_at` stand outside `List`, and the sentence on middles is in `List`'s document alone.

## 5. The earlier checks, one by one

The third:

| Item | Now |
|---|---|
| T1, a discount of 2^-1075 | fixed: 0 for all four pairs, on both targets |
| T1, the module's sentence | fixed |
| T1, `Growth::at` upward and `less_one` on middles | still so, now named; no function reaches such a middle through `at` |
| T2, doubles next to a square miss very near a middle | still so, inside the claim |
| T3, `y.fract() != 0.0` without a row | still so, excused by H 2 and in the README |
| T3, `square.0 == m`, `m.0 == 1.0` without a row | still so (U2) |
| Loose: README "as Excel gives it" | fixed: 3251 and 3611 |
| Loose: 1.51 put to the second check | fixed |
| Loose: no power of 1 + rate named on a middle | fixed: README 64 to 67 |
| Loose: callers.md, five functions missing | fixed: line 28 |
| Loose: callers.md, "infinite" the upper side alone; no row for `parts`, `rounded` | fixed: lines 22, 30, 31 |
| Document 41 to 43 | changed, and loose in another way (question 3) |
| Document 62 to 64; 468 to 470 | fixed, both |
| Document of `product`: `List` below 2^-969 not named | still so; callers.md 28 has it |
| Document of `Discounts`: one worked by itself, 128 and not 120 | still so; harmless |
| H1, by a rounding | still so, harmless; in the module for `exponential` alone |
| H2, H3 | still so: in the documents but for `List`; H3 as its document says |
| H4, `Pair::scale` is not exact below the doubles | still so, in no document, harmless |
| H5, `power_of_two` at -1023 from `raised` | still so, older than P1; read, not run |

The second and the first, what the third said still holds:

| Item | Now |
|---|---|
| R2 of the second, `m.0 == 1.0` without a row | still so (U2) |
| G2 of the second, `List` not in `product`'s document | still so |
| G5 of the second, `less_one` and `small_angle` by a rounding | still so, harmless |
| E1 of the first, in `Growth::at` | fixed for the discounts; upward see T1 |
| R3 of the first, no run shows that the cap changes no call | still so; README 100 says it |
| callers.md's title leaves out the older routines | still so, on purpose; its line 3 says where they are |

Not checked: Excel's own answers, the private corpus, the drivers, which I did not run, and the commits' hashes against the repository.
