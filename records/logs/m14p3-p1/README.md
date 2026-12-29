# Milestone 14 part 3 P1: the crate's own exponential, logarithms and powers (specs/0076)

Rulings A to H. `EXP`, `LN`, `LOG`, `LOG10`, `POWER`, `^`, `PV`, `FV`, `PMT`, `NPER`, `IPMT`, `PPMT`, `NPV`, `IRR` and `RATE`
no longer call the platform's library: each gives the same bits on both targets. Two faults of `IRR` and `RATE` next to a
rate of -1 are fixed, the one of `RATE` in 0.4.0 too; one more of 0.4.0 stands as a limit until P4.

`<phase>` is `<home>/.cache/emend-build/m14p3-p1`. Line numbers are `run-5.log`'s where no other file is named.

## The commits, on 4d7661c

- 022015d, 394591c, 3063cf0, 0fdb799, cee5c24, 2deb74b, 0aa92dd, ad59067: the rulings A to H.
- d6db3fe: the routines and their callers. The dry run's commit.
- 8af3f80: `IRR` refuses a run that reaches a rate of -1 (ruling B 3).
- 0cff57b: `RATE` too; the cap in `settle`'s last test; the reciprocals' test (rulings C 1, C 5 and D). The first logged run's commit.
- d93e9da: `2^-1075` is 0 again; what the routines' documents say (ruling E). The second logged run's commit.
- 30c8cc2: a power of a square takes the exact root first (ruling F). The third logged run's commit.
- f2dc6c8: a test of a 0 with a sign, and no code (ruling G). The fourth logged run's commit.
- ffe764a: a discount of 2^-1075 is 0 again (ruling H). The fifth logged run's commit.

## The logged runs

The fifth, from 21:53:40Z to 22:09:55Z, 2026-12-29: 346 as expected, 0 not, 0 FINDING, exit 0. Every figure below that names no other paper is from it. All of them:

| Run | At | As expected, not, FINDING | What came of it |
|---|---|---|---|
| dry | d6db3fe | 249, 0, 0 | `finding-rate.md`: `IRR` could give -1 |
| first | 0cff57b | 298, 0, 0 | its check: `2^-1075` was wrong (`finding-tie.md`) |
| second | d93e9da | 309, 0, 0 | its check: powers of squares on a middle (`finding-middles.md`) |
| third | 30c8cc2 | 327, 1, 0 | failed: no test held `power`'s branch for a base of 0 (`run-3.log` 2418, `finding-zero.md`) |
| fourth | f2dc6c8 | 335, 0, 0 | its check: a discount of 2^-1075 (`finding-discount.md`) |
| fifth | ffe764a | 346, 0, 0 | its check: no fault of P1; an older one of the plain mean (below) |

- The gate: nine PASS (694 to 713).
- Tests on the host and on i686: emend-calc 533, 17 of them new; calc-survey 151, ref-survey 31 (1271 to 2256).
- The core's budget: 420120, unchanged (2366).
- No code of emend-calc outside the tests calls a platform routine (2280); the same search finds 16 lines at e7eda0b (2298).
- 63 rules changed in a copy, 2 of them on both targets: each of the 65 runs fails the test named for it (2395 to 3152).
- One condition of ruling F's branch has no rule, that the power is not whole (`precise.rs` 474). No result is known to change without it. It stays because it
  names the powers that can lie on a middle and keeps twice the power in the doubles (ruling H 2).
- The 39, on copies: the output is the base byte for byte (3201).

## The claim, and what holds it

- Each result of `EXP`, `LN`, `LOG10`, `LOG` with a base of 2, `POWER` and `^` is the nearest double, unless the exact value lies within
  2^-36 of a last bit of the middle of two doubles and not on it. A power exactly on the middle goes to the even double. Of 432000 results 432000 are the nearest,
  against values of 90 digits (3428): 300000 of these functions and 132000 of (1 + rate)^n, the same less 1, and ln(1 + rate).
- The claim leaves out a base below 0 to 1/3, 1/5 and the like: `(-8)^(1/3)` keeps the formula in doubles that gives Excel's double (ruling A 4). Of 7996
  such powers the first check tried, 3043 are not the nearest double, by up to 2.8 last bits (`independent-check-1.md`).
- It leaves out (1 + rate)^n less 1 below 2^-969, about 2E-292: the smallest can be more than a last bit off, 1.51 at the most seen (`finding-middles.md`; the second check saw 1.505).
- 15 checksums are equal on both targets (3386), and so is each of 123195 calls of the whole evaluator (3492 to 3498).
- `the_reciprocals_nearest_a_middle_are_the_nearest_doubles` holds the 1078 reciprocals of ruling B 2, each at seven powers of 2.
  To be among them 1/x had to lie within c 2^-k of itself from a middle, c up to 28 and k from 102 to 107. At k 107 that is 14 units of 2^-106,
  and more at every smaller k; a division of pairs can be off by 13.
- `LOG` to another base is a quotient of two doubles; the financial functions are formulas in plain doubles. Neither carries the claim.

## A value on the middle of two doubles (rulings E 1, F and H)

- `2^-1075`, the middle of 0 and the least double, is 0, as in 0.4.0; so are `POWER(0.5,1075)`, `POWER(32,-215)` and `POWER(4,-537.5)` (3587). At 0cff57b
  each was the least double.
- A power that is not whole can lie on a middle only where the base is a square. `POWER(2424249,2.5)`, 1557 to the fifth, is 9150462864199557, a middle.
  It is 9150462864199556, the even one, on both targets, as in 0.4.0 (3555, 3565, 3575, 3585). At d93e9da it was the odd one.
- `POWER(9*2^-430,2.5)` is 243 times 2^-1075, a middle below 2^-1022. It is 6.03E-322, the even one, on both targets (3573, 3583).
  0.4.0 gives 6E-322 on the host and 6.03E-322 on i686 (3553, 3563).
- Of 76380 powers of squares, fourth powers and eighth powers, 225 on a middle, none is wrong on either target; 0.4.0 on the host missed 205, 69 of them on a middle (3589).
- A discount of `NPV` and `IRR` lies on a middle only as 2^-1075, at a rate of 1 with 1075 periods, 31 with 215, 2^25 - 1 with 43 and 2^43 - 1 with 25.
  It is 0, as in 0.4.0. Up to f2dc6c8 it was the least double, so `NPV` of 1E308 after 24 zeros at 2^43 - 1 was 4.94E-16; it is 0 in 0.4.0 and now, on both targets (3556, 3566, 3576, 3586).
- `Growth::at` can give the odd double for growth. The discounts call it so only at a rate below 0 where 1 + rate is no double, and none of those lies on a middle
  (`independent-check-4.md`, question 4). `Growth::less_one` can too, within the claim's exception and in formulas
  that carry no claim. The module says so (`finding-discount.md`).
- The older routines name their own: `List` and `Product` can give either double there, and `COMBIN` and `PERMUT` past 2^100 near one.
- **One is left that no document names, older than P1: the plain mean of `TRIMMEAN`.** It gave the even double for each of 34167 means on a middle built from whole
  numbers, but the fourth check built lists with a small pair that cancels, and 5493 of 142198 give the odd one (`independent-check-4.md`, question 4). It is one last bit, and
  the same at e7eda0b (`mean-middles.txt`). Planning is asked for a sentence in its document.
- Excel was not asked such a power. It is on part 4's list.
- **Why the limit of 1100 on a power of 2's exponent could go (ruling F 3).** In `power`, `rounded(m, whole.0 as i32)` (`precise.rs` 469) takes the
  exponent as a whole number of 32 bits. Rust's `as` stops at the ends of that range. m is 1, so `rounded`'s `e` (361) is that number itself and cannot run over.
  Above 1023 `rounded` gives infinite (362 and 363) and below -1080 it gives 0 (365 and 366), and there these are the value of 2 to that power, rounded.
  So the limit changed no result, as no test could show it.

## What moves

- Older case files (from 3210): `LOG(1000,10)` from 3 to 2.9999999999999996, as Excel gives it (3251, 3611), and 11 cases of `IRR` and `RATE`, by at
  most 7.2e-14 of the value (3279). None changes its kind.
- Excel's held answers: 75 of 125 numbers are its double, 74 before; to 15 digits 98, 99 before (3609). log-10 is gained and none lost
  as a double (3623, 3624). `IRR` loses one to 15 digits (3604): irr-5, whose two values are at 3613, as ruling A 5 accepts.
- The old callers of the logarithm and the exponential: 0 of 440000 results on each target (3367, 3385). `bounds.txt` has each one's bound worked
  with the old routines and the new; none is wider.
- The nearest double, before and after (3535 to 3544): `PV` 1040 and 1243 of 1998, `FV` 637 and 1154 of 1949, `PMT` 1110 and 1232 of 2000, `NPV` 580
  and 787 of 2000. `NPER` loses 7: 283 and 276 of 1742 (ruling B 4).

## IRR and RATE next to a rate of -1

A step that would reach -1 goes half way to it, and from the double next above -1 half way rounds to -1 itself.

- d6db3fe gave -1 for `IRR` there, where 0.4.0 refused (`finding-rate.md`). It is refused again: over 6726 calls `IRR` settles where 0.4.0 does (3506, 3525).
- 0.4.0 gives -1 for `RATE` there, as `RATE(0.01,100,-1000,100,0,-0.9999999999999999)`: in 33 of 2304 calls and 5 of 6600 (3507, 3526). Now in none (3530).
- **A limit, a fault of 0.4.0, for P4 (ruling C 3).** From a guess close to -1 `RATE` can give rates that are no root. Of the 6600 calls, 138 of 419 rates in
  0.4.0, the 5 of -1 among them, and 134 of 415 now (3526). Of the 2304, whose guesses are within three doubles of -1, all 47 in 0.4.0, the 33 of -1 among them,
  and all 14 now (3507). With the payment the future value with its sign
  turned and the type 0, terms cancel in the value but not in the sum of the sizes, so near -1 any rate passes (`finding-rate.md`, fault 2).
- Settled in one version alone, a finding under the spec's words, accepted by ruling C 4: 16 of 2304 calls and 3 of 6600. Lines 3508 to 3523 and 3527 to
  3529 list each with both results. No rate gained is a root, and each has the payment the future value with its sign turned.
- Over 12000 calls with guesses farther off, none settles in one version alone (3501, 3502).
- The cap in `settle`'s last test changes no call of those sets by itself. The run does not show that; `finding-size.md` does.

`callers.md` names each caller of the new routines and what keeps it to the numbers they take, or that nothing does (rulings B 3, C 6 and E 2).

## Time and size

- About 0.9 to 2 microseconds a call, where the platform took under 0.1; a running discount 12 nanoseconds (`times.txt`, read at d6db3fe outside the runs).
  The run's own readings, beside its other lanes, are at 3435 to 3467.
- i686 musl: recalculate not linked 379348 section bytes, linked 511508 (3323). The move takes off 6036 and 6100 (3326).

## What differs from the papers here

- `stop-report.md` is of d6db3fe: 527 tests, 52 rows, and 6752 and 6800 bytes less.
- `finding-rate.md` counts at 8af3f80, before `RATE`'s guard: of the 6600 calls 420 rates, 139 no root.
- Ruling C 2 asks that the value and the sum be finite. That refuses correct rates (`finding-size.md`), and ruling D takes the cap in its place.
- The dry run's driver put the trees before and after into one build directory. `dry-1-trees.txt` has their counts of tests, 516 and 527, so each was
  built; the logged runs give each its own and check it (3491).
- `rows-56.txt` holds the first logged run's rules, `rows-58.txt` the second's, `rows-62.txt` the third's and fourth's and `rows.txt` the fifth's 63. Each is a `.tsv` file in
  the runs, byte for byte: `.gitignore` leaves such names out.
- `finding-middles.md` counts 84 misses at d93e9da among the 76380 powers; the fifth run does not build that commit.
- `precise.rs` 41 to 43 is loose (the fourth check, question 3): a power of 2 goes by its exponent only where the result is one too, and a square by its root only to a power
  that is not whole.
- The commit message of ffe764a names discounts past 2^-900. Those past 2^900 go the same way.

The five drivers hold the drive's mount point, which they must read; the logs have `<drive>`.

## Files

| File | What it is | sha256 |
|---|---|---|
| run-5.log | the fifth logged run, at ffe764a | f5b2ef61c16ea78f5e721d32ea772bbb52c914d40fd08590f6422aa52e25e386 |
| run-5.sh | its driver | 36a092762d2b051dbc106dbc14daf641e975d98c9a8f9e238d848ed0fa1c9ec2 |
| run-4.log | the fourth logged run, at f2dc6c8 | 2e9f72ce4a28db786ac9939497155da7841e55167f777d89c5b61523a237f539 |
| run-4.sh | its driver | 4ba9a6b0990772d1cc9426691f90628730eab526be2a503293bc1c6df55df715 |
| run-3.log | the third logged run, at 30c8cc2 | 88ccd26d2c2d2ce94eb56f048dd31b24603af1f4e927eab7ef011aaf411cf56e |
| run-3.sh | its driver | c4e52e174a936b2e1377fa343b8d80ba71da93a0d5c283ef4af1e096a167848e |
| run-2.log | the second logged run, at d93e9da | 75e7be1f37799fc54d9eee017194c954dbc1c2a70a782f425c0cf28d7115b489 |
| run-2.sh | its driver | efb2e2579421adee9c369e3ee20871607030d6228ac81d816d015bfc71df8b6d |
| run-1.log | the first logged run, at 0cff57b | c7655a40036a575d84b9cc444329662b921802040e662e60c2483275f512d27f |
| run-1.sh | its driver | f5dd5b683f949c8c34139506f0e1b23eaa850dae264679d1c6d11abe74bfa186 |
| dry-1.log | the dry run at d6db3fe | 262033634b98d7c992ca1db2155bf8b3c5910199fcedc64b14825d7273850690 |
| dry-1-trees.txt | the tests in each of the dry run's two trees | 8697b15cdb68e4c5ec794230c1d9048ef96c14356cc8b9208fb7ca698b96f31f |
| design-note.md | the note ruling A accepts | ec080d5291d1456868087c5d79e3236fd1edb88c06a872c2b217422d39c3e611 |
| stop-report.md | the report after the dry run | e18915f9dec891a8da6018a4b30226ef80542849e98aae565d891e258071a172 |
| finding-rate.md | `IRR`'s fault and `RATE`'s two | 06bfc53987ffd5fb64974e102aecd0f618373461b0efbe8a95da93997ae91945 |
| finding-size.md | why ruling C 2 gives way to the cap | 3da4c2be5ed2bacc39f9c664d9145fea0e3e965c316a9f30d569e647feb5f3dd |
| finding-tie.md | `2^-1075` and its fix | a43afc3ee14c7b34692ee84e0ea0b4beab29b506b83c3ab9ad6973514057c536 |
| independent-check-1.md | the check of the first logged run | 2e198822de4be7b3da5e32f5a7631418f84b28dc6f8837e0c7784db7b6c4e968 |
| finding-middles.md | middles among ordinary numbers, and the root | 5ff608dc6d57381c9c6b3f42d94b91d08b5b38dc759d465679035ea4cc10a9f9 |
| independent-check-2.md | the check of the second logged run | 94d12bfcb4376ecc43639756446cdeb68edd88e736f086b17bfb16e09956bbaa |
| finding-zero.md | the third run's failed control and its test | c89209114dfbb26949d52bac0005bc7f7ca96b499ee19865687be0f9245a0aba |
| independent-check-3.md | the check of the fourth logged run | 49be40322e46fe1cb3735bcd936a0aa18e1cca3a9b38d529862b7f03d5882896 |
| finding-discount.md | a discount of 2^-1075, and where else a middle can lie | 734f6ccfc7b6d5977fecb7223d32d19aa2659fd83095265881aab9a38a185f19 |
| mean-middles.txt | plain means on a middle | 4ffb6fca248cffeee4e8b892801d5904a79f66ba419510a21e6ad2415b87b157 |
| callers.md | each caller of the new routines and its check | 17ad55e971243a8794f3542f7142cf304e086c9968a9229520606c6b62fca4b5 |
| bounds.txt | the old callers' bounds, and the logarithm's errors seen | 57e20475a5c2bebcd096fca7cd40203b179ca938018297c3d42ec80395ea4e0c |
| times.txt | the time of each routine on both targets | e907d384393ff543b8f5fc61c5b9eec7abc7d9353618dfcc5f576a492f68444e |
| independent-check-4.md | the check of the fifth | (in the commit message) |

The tools under `scripts`, which the drivers read by the sha256 they print; the last four, which no driver reads, made `bounds.txt` and `mean-middles.txt`:

| File | sha256 |
|---|---|
| scripts/acc.py | b300ae08d8787e9ce1c7547b33895842b4ff5480e70a15bde67aefa3bfa5b42d |
| scripts/edge-calls.py | 352329dd1b58249f2c67e6787fcab312747f264163a705e34dbb2daf43180e82 |
| scripts/edges.py | 7aa9c19c03a3bad437259672ecb58ba29256f3e431e6f18f360fabd42533d890 |
| scripts/fin.py | 5bb8b4557d51ff3b0b2104cee49cc194484e548961fbcc3e7988c481bab9fb60 |
| scripts/held-count.py | 23fbd0c6f51ef6f6aa763888ab40cf969ac4c8559932f0f90513815f2f658133 |
| scripts/held-list.py | 2c22f439e6d08b366016f1869213df13c757accd8a1dc0657b3bd2b790f1931f |
| scripts/held.rs | e40dc89708d11220ea8513eb8528f6110e71a02060335abb67baaa758730cc38 |
| scripts/make-powers.py | 1d864707249bbf24fbc3d820a80b72765b81a11dabf9daf09057b594920bd8fe |
| scripts/make-reciprocals.py | 65a5d0de4421933f024b366417dbf6803147805537594ef30f2a0db1dc0014d2 |
| scripts/moves.py | ef9542366c90c44f983b92de12b7632db4eb3763d5783e8dcdc75eab0bde8bb8 |
| scripts/probe.rs | e4df7fcfadac6015678a0417678b8b33f5cb88d09668c4cee50a77eda81997bb |
| scripts/raw-tail.rs | b9044ae75ad4ea4f970cee4b7df9da299e0d7a2941e9a2c3cd1cf812c4d88812 |
| scripts/reciprocal.py | 9cb6996bc28aeb0ea61976c847be6ddcce04492d53f8d1eebd0253153e255022 |
| scripts/rows-56.txt | 751dea94a05745b76302febab3c0662f8a9342b6e0b52dc6e1d185288b6ccf8c |
| scripts/rows-58.txt | 4f36571b657ce8b1e03794b45c5e015930b8e1360e07ad08e49e2927290f0589 |
| scripts/rows-62.txt | c61cf92500aabaa2db4a1d932d1db8385733f56e3aa8e38202abd01966991976 |
| scripts/rows.txt | f916240edcdaaf45d88b54e3b7ac5a688db82e65f87ba95c3e39618b1c379ef2 |
| scripts/settles.py | faeb0f33fdc09b950ef84873004e441d4a20d8c225b3d7a9e4752efbe666484b |
| scripts/squares.py | 98173b8778fb7e9494324f48d2054659f7bfaa9dee8ae94fe58daa038a7cbada |
| scripts/sweep.py | e0caf6d2ace7c55e3b4ee356aa36cfa12f33b83a8da9df44124c834491ecdd0b |
| scripts/bound.py | 82fec38e32133a82aea7db4d40a21e302cf35196dc9f844711575496bf1ca2c9 |
| scripts/near.py | 54a1acfa19a08bd2a988510c43661c7b9e9270d66954e17de67ede7c350008cf |
| scripts/old-bounds.py | b5f88031adc6db72da93ea4d51c850995f7aded1b3969809e31150d63df7dd5a |
| scripts/mean-middles.rs | 9c29ae38da1c96b6b8340b640bd47e40d4955636d3723502fcbdd7db2c4e87be |
