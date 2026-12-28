# Milestone 14 part 2 P1: twenty-four functions of mathematics (specs/0075)

Rulings A to I. `emend-calc` computes 196 functions, 24 more: `SIN`, `COS`,
`TAN`, `ASIN`, `ACOS`, `ATAN`, `ATAN2`, `SINH`, `COSH`, `TANH`, `ASINH`, `ACOSH`,
`ATANH`, `DEGREES`, `RADIANS`, `SQRTPI` (`eval/angles.rs`), `EVEN`, `ODD`, `FACT`,
`COMBIN`, `PERMUT`, `QUOTIENT`, `GCD` and `LCM` (`eval/whole.rs`). The first
thirteen use the crate's own routines (`eval/precise.rs`). Excel was not asked:
part 4 does that.

The folder holds three logged runs:

1. at 96ab708, the code of f277c20. Commit 0f32ae5 holds the README written for it.
2. at a7ccac9. It is clean over a wrong value of `ATANH`: see below.
3. at eeb86ee, the code of 8d3fd18, which is the final code.

`<phase>` is `<home>/.cache/emend-build/m14p2-p1`. Line numbers are `run-3.log`'s
where no other file is named.

## The commits

- dcaa102, 45a19d2: the spec and ruling A. The rulings B to I: b00c772, 96ab708,
  a4ca8b9, 1b37501, 8f4ec17, b5834d6, d10eec8, eeb86ee.
- d36eef0: a panic is a failure in the test of the 31's counts (`specs/0074` R 4).
- b71577d: the 24 and their tests.
- 6216500: four checks taken out that changed no result; also, not named in its
  message, a `max(0.0)` in `ODD`, and the step that makes a -0 a 0, moved from
  `angles.rs`'s two inputs to its result.
- e7d3a7d: two cases of a count of 1, the first dry run's finding.
- f277c20: the 128-bit steps taken out.
- 0f32ae5: the first record, with the first independent check.
- c058210, 868ca17, dbd7493: after that check, branches out or held by a value, a test for each
  of the four rules it found, and comments (ruling D). c058210 made the wrong value.
- 6608788: a condition of `LCM` and two cubes out, a value of `cosh` (ruling E).
- 5ba4bab: `COMBIN` in one order, ln 2 as a pair, two values of `ATAN2` (ruling F).
- a7ccac9: a case of `COMBIN` past the half (ruling G).
- 8d3fd18: `ATANH`'s branch back, and a test in every power of 2 (ruling H). The final code.

## The wrong value of ATANH, and what the second logged run did not see

At a7ccac9 `ATANH` of a number from 2^-54 to 2^-53 in size was one unit in the last place off for
57545 of 400000 numbers (`independent-check-2.md`). The number itself is the right result.
The second logged run had 350 as expected, 0 not and 0 FINDING over it, since no test held a
number in that range.

c058210 had taken out the branch that gives the number back below 2^-27, by ruling D 3's rule:
it changed no result over the inputs compared, of which two were in that range. The second
check found it. Ruling H withdraws the rule. The branch is back, and:

- the table holds 5.690547729478042e-17 and its negative, and a row that takes the branch out
  fails (3466);
- `an_odd_routine_gives_a_small_argument_back` holds the eight odd routines to 2000 numbers in
  each of the 1047 powers of 2 from the least double to 2^-27, and fails without the branch (2806);
- the run compares the thirteen routines as at f277c20 and as at the argument (4422 to 4596):
  607840909 inputs. 562300000 are 200000 in each power of 2 of the argument from 2^-120 to 2^70
  and 10000 in each other one, for `ATAN2` of the quotient. The other 45540909 are near 1, for
  `ASIN`, `ACOS`, `ATANH` and `ACOSH`, and beside the multiples of pi/2, for `SIN`, `COS` and
  `TAN`. No result differs. Without the branch 28919 do, all
  of `ATANH`.

That comparison is a sample. A fault in fewer than about one in 100000 of a power's numbers
could pass it, or one in 5000 where 10000 were tried. It ran on the host alone.

## Files added after 0f32ae5

| File | What it is | sha256 |
|---|---|---|
| run-3.log | the third logged run, at eeb86ee: the final code, 8d3fd18's | d76b9d8f875b0326eec821eccfdb3e2613481c3586d113572071e7a730481c94 |
| m14p2-p1-run-3.sh | its driver | 092cc29c75afe9a9b5c865f6a24557ed60191f23ecc0fae85a647eabb967166b |
| run-2.log | the second logged run, at a7ccac9: clean over a wrong value | ec9e54de6a501688ab6016c9fede6e4325e746bb22a1eb51c1ac3b50f08076dd |
| m14p2-p1-run-2.sh | its driver | 25b27b3b925fed77d233084b3f40b5cf65d2e0e49b136df515152727618ef9bb |
| dry3-run.log | the third dry run, at dbd7493 | 235f9250e5239cc54f306144d3833d2f954beb5ab11ee6bfc4248e2d497769b8 |
| dry4-run.log | the fourth, at 6608788 | b4d21644b554cbcc1f687f0d57cd24af7a785f10e6d0c986060b6c6ca3c9cea1 |
| dry5-run.log | the fifth, at 5ba4bab | 81e4b6767b690ba089ebee9848925b1d1fd8f5c7bbbf1786ef78a4f424a08797 |
| dry6-run.log | the sixth, at 8d3fd18 | 900edb85d63ab3dc050f405e5ebf6ad0edeea9c8b25af58b284aba0c23e978a4 |
| stop-report-3.md | the report after the third dry run, with every branch | 56ec6ec088eafcfea71ecdd9cd446662e6bdfdfd20fe0583a27657851b072d76 |
| stop-report-4.md | after the fourth | 83cd6348347795c7b31cd37e058ef9565ba1edaf213508f706012a02b25d10e0 |
| stop-report-5.md | after the fifth, with every term | e7eec8dde85f715f4f457fc70d64c0aed068cbb57be00fb685e635a3ed36bdad |
| stop-report-6.md | after the second independent check | f77e5a00f16f1c3e19f4a71b685ba2b212ef33d3024b01aacdfff8049f421efb |
| stop-report-7.md | after the sixth | f2a76704f2f09f852cc5946684a05c75a4a86fdc32534fb9ff81051cda0536cb |
| independent-check-2.md | the second independent check, of a7ccac9 | 723519bea76ff1e8a19dcdff172e6abf58034589f74a2376b2bd63ad0f3917d2 |
| independent-check-3.md | the third independent check, of 8d3fd18 and this record's draft | 6b9a72ed83226449406791b9200ad7b03da07fe6ff70a52778533c592305c065 |
| sizes-2.md | the sizes of the final code | 98e8c9b522e1d354f517e52bb690e2b0fbfd6712f2e427e8f529164253c718f2 |
| trial-terms.log | each term and number of `precise.rs` changed, at 8d3fd18 | ff336aad82fb6c0ef1585df02a09fee0b5648fffd71bbfba1dafec52ea20274f |
| trial-margins.log | numbers and defaults changed against all 456 tests, at 8d3fd18 | 93324884bd4d944dd4725db027b08ae67124a732c672144a078995d7c9ab308e |
| trial-terms-4.log | the terms, as `stop-report-4.md` cites them | 02d3e2a12382e5036c61d55f66167f8fa02aae0a11e4196a1c60029347d086c3 |
| trial-terms-5.log | the terms and numbers, as `stop-report-5.md` cites them | fcbd5d48cc78a15de98f40391ee2baaed4dda69d5ac0cc095d162f9cbd2891fc |
| trial-margins-5.log | numbers of `whole.rs` and `angles.rs`, as `stop-report-5.md` cites them | f4b7c6c360bd6792134891733ee39256445db3a68d141109eac6f7b917a67c1a |
| trial-vary.log | the branches of `precise.rs`, each out or moved (ruling D 3) | 0ffd8a5ac4267f6cf812674a1c6f8cba7c24c2251cc597ba2c9489988e932866 |
| trial-back.log | two conditions of `whole.rs` out | 15b8766e838832df3c36309b009677dc0c83d75fccf279e32f0113c6bd928385 |
| trial-add.log | the six `ATAN2` inputs that need a pair's sum in full | 1419a378dc5744c83e4a814bc5c90afc7c60b5f3e9bea6c37dc9dd1b1a9b3602 |
| trial-closing.log | the four closing steps, every way of taking them out | d0ec1910ba11449a38788bd34a5882613a1494389b70172d31dc691adc1e029a |
| trial-half.log | the limit in `COMBIN` moved | 6290a938a5fb9f129772dca1008e2211a92fb5aae81cf4e02bfd3769e2fafa31 |
| trial-atanh.log | `ATANH` below 2^-1 at three codes | 654962277af01321a68c04d5d01f7fe2e45374cc4141d2bd6d9d71bbb96db6ed |

## Files of 0f32ae5, unchanged

| File | What it is | sha256 |
|---|---|---|
| run.log | the first logged run, at 96ab708, the code f277c20's | ebd981b4535ce83ba88f7dc23f2f2309a7be124b1cc3406407d9590ed542b971 |
| m14p2-p1-run.sh | its driver | 8f443d0dedff6ecf3d37d0bc24fea043886ba08a3973322d88a2e02b73b0dc69 |
| dry1-run.log | the first dry run, at 6216500 | d4b72a7d1ab43482ed05874055d8ec05237172d68cfc476103005632547d906e |
| dry2-run.log | the second, at f277c20 | b862f590e73ed597d0801f764b0744b3171939209c1b5b7186590c4b26950a1e |
| stop-report.md | the report after the first | fc90d24897af7df08e6f33d32371ddcb90011a2812f1de2af83be5cbe730e574 |
| stop-report-2.md | the report after the second | 07db5d2dea06c68ba0168c005d00eea9f6a026c22f7a50b6f0f18b70c85d7a34 |
| design-note.md | the note ruling A reads | 5b4b1a2f3b77e8f661670791b2eda69de8f6dfc65fe4530fd18b11b77c66e54d |
| fix-1.diff | the two cases of e7d3a7d | f3edd928cb08135bd8e2873d08f5f68e85ee25c8d15f10cd783f3f5d8a077edb |
| sizes.md | the sizes at f277c20 | 9b25d051ab8bacb22531e3559a7d6e5861935bc859dd60ec5940a7124d19240c |
| independent-check.md | the first independent check, of 0f32ae5's content | 1377bbf27f5f1e810e0c2f5c0f1092d6f56e708db9a6fc2abacf5445e9738d9c |

Each log prints its driver. The saved pages of Microsoft are not recorded (ruling C 4).
Nor are the logs of the rows run alone, `<phase>/rows1/run.log` to `rows6/run.log`:

| Run | At | As expected, not | sha256 |
|---|---|---|---|
| 1 | f277c20 | 128, 0 | ca5d92dd453ba986b223fa05b5c2a58acd22495809fb71be102d54b7321770d3 |
| 2 | dbd7493 | 201, 1 | 16ca885570b930390615b3eea23dd2cfbb20cbbd837a2e81b4a337d7acee068c |
| 3 | 6608788 | 209, 0 | f7f3b49ce2c6315e3ae5df4ef495e681eb745231915d3079c01fa9d34e98dc02 |
| 4 | 5ba4bab | 218, 0 | d758e732f2f59ff3ab8b372cbd0ca7be048a4a0de6231373d465aa7b5e217f7e |
| 5 | a7ccac9 | 226, 0 | 655ec62eaabad030cc4ddd612d51749d47bbc8f53c3ef2475ffa5ae8e4373faa |
| 6 | 8d3fd18 | 235, 0 | 35b1ea2d9dafecbe6b0963563b0391ad3a1cb92d8690f76db3dc52ae65f05ce2 |

The one not as expected: `git ls-remote` did not reach the host. The mode reads no remote since.

## The third logged run

From 09:31:08Z to 09:47:01Z on 2026-12-28: 371 as expected, 0 not, 0 FINDING, exit
0 (4603). The dry runs 3 to 6 had 325, 333, 342 and 367 as expected, 0 not and 0 FINDING.

- The gate: nine PASS (945 to 964).
- Tests on the host and on i686: emend-calc 456, calc-survey 150, ref-survey 31
  (1450 to 2361).
- The core's budget: 420120, unchanged (2451).
- The whole-workbook recalculation over copies of the 39: the base's output byte
  for byte, but for 446 lines of 55 functions and a class, each 0 or `unproven`
  (4233, 4236). No call of the 24 moved a line. The corpus equals its manifest
  before and after (3739, 4239).
- `0068.txt`, `0069.txt`, `0070.txt` and `0074.txt` give the values of 39461a2 (4286 to
  4304).

## The same bits, and what is shown of them

- The thirteen routines equal 515 reference values and 13 checksums of 10000
  inputs each, on both targets, by
  `the_precise_routines_give_the_nearest_double` and
  `the_precise_routines_give_one_checksum`. With the standard library's `sinh` put
  in, the second fails on both (3258, 3270).
- That is the claim: these inputs give these bits on the host and on i686 musl.
  A target without SSE2 doubles is not covered; part 4 states it.
- "The nearest double" is said of the inputs a test holds. An input built so that the true
  value lies near the middle of two doubles can give the other of the two, one unit in the last
  place off. The second check built such inputs, and 2100 missed, the same number at f277c20:
  1057 of `ASINH`, 1007 of `ATANH`, the rest of nine others. For `SIN` and `ACOSH` no check has
  shown a miss; that they can miss as well is likely, not found.
- For `ATAN2` such inputs need not be built. Where the quotient is a subnormal number it can be
  the exact middle of two doubles, with the angle a hair below it, and the code gives the even
  one. `ATAN2(2,1.5E-323)` is 1E-323, where the nearest is 4.94E-324; of `ATAN2(2,y)` for the
  100000 least y above 0, 25000 are one unit off (`independent-check-3.md`). f277c20 gives the
  same.
- `FACT`, `COMBIN` and `PERMUT`: every `COMBIN` and `PERMUT` below 2^53 for a number to
  100, and each such `FACT`, is exact
  (`every_result_below_2_53_is_exact`). Of 349634 values, `COMBIN` to 1100 and
  `PERMUT` to 400, none is not the nearest double (4391); with the low part of the
  quotient dropped, 256344 are not (4394). It is not proven for every number. For numbers
  past 2^100 the same holds of built inputs: the second check made 3276, and 844 missed by one
  unit.
- The reference values are Python 3.14.4's (`decimal` with libmpdec 2.5.1 at 90
  digits, and whole numbers), made again in the run and equal (4398 to 4419).

## The rules, each changed in a copy

91 rows, one of them on both targets, and the counts of the 24 moved four ways:
96 changes, and the named test fails each time (2455 to 3734). The rows stand in the
driver. For the loop's stop at a factor too large for a pair the test runs out of its 60
seconds (2608), and passes with the stop (2614).

## What no test holds (rulings F 4, G 1, G 2)

Steps:

- The closing step of the pairs' sum, product, quotient and root. Without any or all of the
  four, none of 229294 results differs (`trial-closing.log`). They keep the form in which a
  pair's first double is the nearest to its sum, which the reading of every result
  relies on.
- `unwrap_or(0.0)` in `whole.rs` and in `angles.rs`: no call reaches it. An index in its
  place could panic.
- The last arm of the `match` on the function, in each of the two files: no call reaches it,
  and the compiler asks for it.

Numbers whose exact size no test holds. Each was moved as shown and nothing failed: in
`trial-terms.log` no reference value and none of the 229294 results, in `trial-margins.log`,
where some were tried, none of the 456 tests. The reasons are readings of the code, not
measurements:

| Number | Moved to | Why it has room |
|---|---|---|
| 1e-33, the stop of the two series | 1e-20 | a result needs some 20 digits, but near a midpoint |
| a sixteenth and 4 doublings, in the exponential | an eighth and 3 | the series takes more terms instead |
| 21 and 17 terms of the first values of a logarithm and an angle | 6 and 5 | the correction after them doubles the digits |
| two halvings of the angle | one | the same |
| 2^500 and 2^-400, in `angle` | 2^900 and 2^-900 | they keep a square off the ends of the range |
| 2^600 and 2^-600, beside them | 2^900 and 2^-300 | the same |
| 2^-60, in `angle` | 2^-54 and 2^-70 | the quotient alone is enough near it |
| 2^-27, in `asinh` and `atanh` | 2^-30 | the way above it holds there too |
| 0.3, in `sinh` and `tanh` | 0.1 | both ways hold between the two |
| 1e8, in `asinh` and `acosh` | 1e6 and 1e12 | both ways hold between them |
| 1000, in `sinh` and `cosh` | 720 | past 710.5 the result is past the doubles |
| 1000, in `tanh` | 50 | past 19.1 the result is 1 |
| 2^-1000, in the half sums | 2^-500 | the smaller half is lost by then |
| 2^-100, the scale in `whole.rs` | 2^-60 | it keeps the last products off the top of the range |
| the factor 2, in the largest result of `choices` | 1 | the last division still ends within the doubles |

The 229294 inputs are `<phase>/d-trial/inputs.txt`, not recorded. The trials whose logs name no
commit ran at: vary, f277c20; back, dbd7493; add, 6608788; closing and half, 5ba4bab.

A sample does not show that a number may be moved, or a step taken out: that is what `ATANH` taught.

## What the reports say that is wrong

They are recorded as read (ruling H 7).

- `stop-report-2.md` says that it knows of no rule held by nothing. The first check found four;
  868ca17 holds them.
- `stop-report-3.md` gives 0 results that differ for `ATANH`'s branch, and "out". That is so
  of its inputs, not of the function.
- `stop-report-3.md` says "numbers to 2^120" of 423600 values. The log shows the count alone; the
  range is in `<phase>/d-trial/back.py`, not recorded.
- `stop-report-4.md` says that each term of `precise.rs` was changed. The four closing steps
  were not; `stop-report-5.md` has them.
- `stop-report-4.md` cites a `margins.log` of sha256 ff32e975... It was written over, and is
  not kept.
- `stop-report-5.md` says "every test of the tree still passes" with the limit of `COMBIN` moved.
  `trial-half.log` shows the 10 tests of `whole.rs` that ran.
- `stop-report-5.md` says of 2^-27 that "the series holds below it as well". `asinh` has no
  series.
- `stop-report-7.md` says that 50000 numbers were tried beside the multiples of pi/2 for each
  power of 2 of the multiple. In the last power those past 2^27 are left out: 1313668, 1313459
  and 1313782 of 1350000 stood for `SIN`, `COS` and `TAN`.
- `precise.rs` said 60 digits for 90, and `whole.rs` 2^996 for some 2^997. c058210 corrects
  both. Both first stop reports and ruling B 4 repeat the second.
- Ruling E 3's reason for `COMBIN`'s order is withdrawn by ruling F 1.
- `stop-report.md` tells of a trial of the fix, and of rows tried again, that no
  recorded log shows.

## The independent checks

- The first read 0f32ae5's content: YES for what the code computes and PARTLY for its text,
  PARTLY, PARTLY. Rulings D to G follow from it.
- The second read a7ccac9: PARTLY, YES, PARTLY. It found the wrong value above. The same bits on
  both targets held for each of its inputs.

- The third read 8d3fd18 and this record's draft: YES, YES, PARTLY. It found no wrong value
  in the sense of rulings G 4 and H 4: 238210441 inputs against the MPFR library, and the odd
  routines counted at 157050000 numbers each below 2^-27, with 0 off. The same bits on both
  targets. Its four errors are of text. This file is corrected for them; no check read the
  corrections. The first two are also in the head of `precise.rs`, which is as the logged run
  had it. For planning:
  - whether the head of `precise.rs` names the subnormal middles of `ATAN2` again, which 8d3fd18
    took out of it, and the comment in `angle` on a quotient below 2^-60;
  - whether it says "any of the thirteen", since no check has shown a miss of `SIN` or `ACOSH`.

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
