# Milestone 14 part 3 P2: eleven financial functions (specs/0076)

Rulings J, K and L. `emend-calc` computes `SLN`, `SYD`, `DB`, `DDB`, `EFFECT`, `NOMINAL`, `CUMIPMT`, `CUMPRINC`, `ISPMT`, `MIRR` and
`XNPV`: 230 names, 219 before. None iterates, and none adds a class of refusal.

`<phase>` is `<home>/.cache/emend-build/m14p3-p2`. Line numbers are `run-2.log`'s where no other file is named.

## The commits, on 473ecde

- e4e5f58, 21a3508: the rulings J and K.
- 3addf69: the functions and their tests. The dry run's commit.
- 808dae6: two conditions of `Growth` are asserted in the tests alone (ruling K 3). The first logged run's commit.
- 62f504f: ruling L.
- 9e78794: `MIRR` over a long flow whose income is late, and the documents' words (ruling L 1). The second logged run's commit.

## The runs

| Run | At | As expected, not, FINDING | What came of it |
|---|---|---|---|
| dry | 3addf69 | 516, 9, 0 | failed, by a fault of the driver (below) |
| the mended lanes of changes alone, a trial | 3addf69 | 349, 0, 0 | 148 of 148 rules |
| first logged | 808dae6 | 540, 0, 0 | its check: `MIRR` wrong over long flows (`finding-mirr.md`) |
| second logged | 9e78794 | 559, 0, 0 | its check: no wrong value outside a stated limit, one false sentence of the module ("MIRR below a rate of -1") |

**The dry run failed.** Nine of its 142 rows of changes have an empty new text. Bash's `read` takes two tabs in a row as one, so the driver lost
the name of the row's test and looked for a test without a name (`dry-1.log` 2969, 3060, 3152, 3177, 3772, 3829, 3947, 4083, 4093). In each of the nine the log
shows the named test failing. The driver now takes the names by `cut`. By ruling K 1 this is the named fix.

**What the first logged run proved, and what it did not (ruling L 2).** It proved the values of `CUMIPMT` and `CUMPRINC`. Of the other nine it proved the kinds of
result alone, a number or which error: its score did not compare their numbers. So its line "every rule holds in 65678 calls" (`run-1.log` 4583) says less than it reads, and so
does `stop-report.md` where it repeats it. The first check changed every number of the nine and the score still passed. `MIRR` was wrong and the run did
not show it. The score now compares each number, and the second run has the control: with the numbers of the nine changed it fails for each of the nine (4680).

The second logged run:

- The gate: nine PASS (839 to 858).
- Tests on the host and on i686: emend-calc 569, 36 of them new (533 in `records/logs/m14p3-p1/run-5.log`); calc-survey 151, ref-survey 31 (1455 to 2508).
- The core's budget: 420120, unchanged (2647).
- No code of emend-calc outside the tests calls a platform routine (2562), and none can panic by an assertion or its like (675);
  the same search finds the two `debug_assert`s at 3addf69 (676).
- 153 rules changed in a copy, on the host: each run fails the test named for it (2669 to 4397).
- The 39, on copies: 88 lines more, 8 for each new name; without them the output is the base byte for byte (4456).
- Older case files: all five give the results of P1's last logged run byte for byte (4509 to 4556). What moves against e7eda0b is P1's.
- i686 musl: recalculate not linked 395808 section bytes, linked 527144 (4583). P2 adds 16476 and 15636 (4586).

## The claim of CUMIPMT and CUMPRINC, and what holds it (rulings J 3, K 4 and L 4)

- Each result is the nearest double, unless the exact value lies within 2^-35 of a last bit of the middle of two doubles; and the same bits on both targets. For periods below
  2^190, a rate times periods up to 1E299, and amounts and results that are normal doubles.
- The bound: no result is off by more than 2^-88 of itself; 2^-88.19 at the worst (4600). It is worked from the operations over a grid of
  rates and periods, and not proved between the grid's points.
- Of 27444 calls of the two by kind of input (whole numbers, two decimals, both ends of the doubles, the edges, dear rates, random draws) 27006 give a number, and each is the nearest double (4667; the
  table from 4609). The first check tried 77240 loans of its own and found the claim to hold below 2^190 periods.
- At exactly 2^190 periods and a rate below 2^-600 `CUMIPMT` can give 0. `stop-report.md` says "up to 2^190", which is wrong. Ruling K 4
  takes the claim in that report's words, and ruling L 4 corrects it.
- The answers are the same bits on both targets (4607).
- `what_a_loan_pays_is_the_nearest_double` holds 600 loans on both targets. Five more were drawn for them and left out (4590): the exact interest lies nearer
  a middle than the claim reaches. `CUMIPMT(1,360,152469.4,1,12,0)` is a call of that sort: it gives -1829632.8 where the nearest double is -1829632.7999999998
  (`independent-check-1.md`, kind 2, item 4).

## The other nine

- They carry no claim of the nearest double. Each number of 65798 calls lies within 1E-12 of the sum of the sizes of its terms (4673), unless an argument is above 1E150 or
  below 1E-150: those that lose digits there are counted in the table's column "a step under them".
- The score accepts `#NUM!` for any value where an argument is above 1E250 or below 1E-250. The column "a step past them" counts these: 678 calls, 386 of them of `MIRR`. The second check
  held the 386 against exact sums: in 383 a sum passes the doubles, and 3 have a rate of -1E308.
- **Limits, as the module states them.** Terms that cancel lose digits. A step past the doubles gives `#NUM!`, or 0 where it is a divisor (`SYD(300,75,1E299,2)` is 0). A step below the
  least normal double loses digits or is 0 (`EFFECT(1E-17,1E307)` is 0). The last list of the score prints the far values of every kind but `ends`; 98 are counted (4669),
  the rest at the ends of the doubles.

## MIRR (ruling L 1 and L 3)

- **The fault, in 3addf69 and 808dae6, never pushed.** Over a long flow whose income is late the income's discount to the first place fell under the doubles, and a wrong number came out with no
  error: -100, zeros and 110 in row 7800 at rates of 0.1 gave -2.2E-6, right is 1.22E-5 (`finding-mirr.md`). At 808dae6 the mended score fails with 46 values, all of `MIRR` (4690).
- **The fix, for rates above -1.** Each sum is brought to a place of its own where one discount is 1, and the growth from there is kept as a logarithm. `mirr_of_a_flow_whose_values_of_one_sign_are_late` holds it.
- **Right before, `#NUM!` now.** Of the calls of `MIRR`, 131 gave a number at 808dae6 and give `#NUM!` now: 37 of them were right, 94 wrong. The 37 are listed
  with their values from 4692 to 4728. In each a sum of amounts near 1E308 passes the doubles, inside the module's limit. The other way, 111 that were `#NUM!` give a number (4729).
  `finding-mirr.md` says "59 more" and "a few": 59 is a difference of two counts, and 37 is the number.

## MIRR below a rate of -1: a limit left, and a false sentence

- **Over some hundred rows a rate below -1 can still give a wrong number, or -1 for a number or for `#NUM!`.** With -100 in A1, 110 in A3 and zeros between, `MIRR(A1:A325,0.1,-1.1)` gives -1;
  right is -0.8985. With 110 in A1 and -100 in A809, `MIRR(A1:A809,-3.5,0.1)` gives 1.75032312119; right is 1.75032440403 (`independent-check-2.md`, K2-1). In 42 of the 3250 calls the
  second check made below -1 the kind of answer was wrong.
- The cause is the first fault's. 9e78794 keeps the formula in plain doubles there, as `finding-mirr.md` says and its commit message does not. It is not new in 9e78794.
- `finance_more.rs` says that a step below the least normal double loses digits or is 0, which covers it, and then: "Amounts and rates of ordinary size do not come near either end." **For
  `MIRR` at a rate below -1 that sentence is false.** Planning is asked for a limit named at `MIRR`, or the size kept as a logarithm there too.
- The logged run does not show it: its long flows draw no rate below -0.3. With both rates above -1 the second check found no wrong number in 13450 calls of its own.

## Older functions (ruling J 10)

`IRR` and `MIRR` read their values by one routine; the pairs of `SLOPE` and its like and `XNPV` are walked by one. No older value moves: the tests of the
older readers are unchanged (659) and pass on both targets, and the five case files hold. `stop-report.md` names the tests for each reader.

## Growth's two conditions (ruling K 3)

A rate above -1, and a number above 0 for a logarithm, are held in the tests alone, not taken out: two branches, `DB` at a rate of 1 and at 808dae6 the discounts of `MIRR` below -1, gave the
same results in the tests without them. The message of 808dae6 says three. That is false for `MIRR`'s ratio, where `past_the_doubles_is_num` failed too (`run-1.log` 3506); the
branch is gone in 9e78794. No call was found that reaches `Growth::new` at -1 or below, or `Growth::of` at 0 or below
(`independent-check-2.md`, question 5; the first check's was of 808dae6). `Growth::of` can get an infinite sum, and the result is `#NUM!`.

## Choices for part 4 and P5

- `XNPV` at a rate of 0 or below is `#NUM!`, by the standard alone: the first case for Excel, at 0, -0.5 and -1 (ruling J 6).
- A long loan and a dear one of `CUMIPMT` (ruling J 3), and a logical in each of `EFFECT`, `NOMINAL`, `CUMIPMT`, `CUMPRINC` and `XNPV`'s rate (ruling J 4).
- Every rule marked `[E]` or `[C]` in `finance_more.rs` gets a tagged case in P5.

## What no test holds

The rows show that a test holds each branch of `paid`. None holds where the bounds 0.34, 2^-600 and 2^190 lie. The first two choose a way of working, not a value (`stop-report.md`).

## What differs from the papers here

- `design-note.md` names two methods of `Growth` for the cumulative two and one rounding of `DB`'s rate; `stop-report.md` lists this and the other departures, which ruling K 2 accepts.
- `stop-report.md` is of 3addf69: 568 tests, 142 rows, its own sizes, and `MIRR` by `with_root`, which 9e78794 takes out.
- `rows-142.txt` holds the dry run's rows, `rows-148.txt` those of the trial and the first logged run, `rows.txt` the second's 153. `eleven-1.py` is the first run's score.

## Files

| File | What it is | sha256 |
|---|---|---|
| run-2.log | the second logged run, at 9e78794 | 61fcddc41820b31c772b9c85a5b004b77bf661cd3475206184b93019626fa207 |
| run-2.sh | its driver | 1be3d60e9e81951161ccf4b3bb5c21a7180f6818d8ef6eb50d63d60d57014e97 |
| run-1.log | the first logged run, at 808dae6 | e1162200ea4c1d522d9778c230c191f4d79b7b6c8d940648bfd49de2b61985f2 |
| run-1.sh | its driver | f5c08e45a604c0dcb7479437080a35b1e56d52c4dc3c567a4be552e8d9e5ad5a |
| dry-1.log | the dry run at 3addf69, which failed | 5417a3487776a73e9e2fb053875afee7151ba1d4fc65c3acce0be964f29db11f |
| dry-1.sh | its driver | c6a34a9a99188216b6efab7975739ac274d8d8d34513d2a10c1940db685fd005 |
| rows-trial.log | the mended driver's lanes of changes alone, at 3addf69; it prints the driver as run | 0c7b62d420607ff9b870f622943c327dc2907df7c844df9a79a9fe96f845ede3 |
| design-note.md | the note ruling J accepts | af463df399945a73fa0d0790288e4c8ada1f3292e01bf6150f533af877deea6d |
| stop-report.md | the report after the dry run | 9bdcb2df4bc81e52a3f77e2b15fd457a34cba62909058ec790bf1d426c311c5f |
| independent-check-1.md | the check of the first logged run | 0d101100cbf2743c69c88bda195902ae12bd6e4bb5452f903695e2435a21ce32 |
| finding-mirr.md | the fault of `MIRR`, and the score that did not see it | 78bcb9c0864bb93016c0646127fd4c97e56b92c7e0f2feb00ee2d6833dc61ed0 |
| independent-check-2.md | the check of the second logged run | 6ed27b39dca05a907cdab051f8ac774c5ab5b218137304ee7f5b14516f4c941c |

Under `scripts`, byte for byte what the driver read by sha256; `rows.txt` is `rows.tsv` there, a name `.gitignore` leaves out, and the older rows and
score are named above:

| File | sha256 |
|---|---|
| scripts/bound.py | f5c3af6e7da2edda6286c69e0aea087a7fcb9162ce829ccd3a85454205937205 |
| scripts/eleven-1.py | 2ef312844bf5fb0710f12a2038b18e9d54a611e22ff0bcedb9611e89164c6209 |
| scripts/eleven.py | 45dc0b59c56297fea1bf96eec3ae566916b876dd347dd54f2d6db18eb510bf15 |
| scripts/held.rs | e40dc89708d11220ea8513eb8528f6110e71a02060335abb67baaa758730cc38 |
| scripts/make-loans.py | 4f049ace24b4cf10468df24b369001e1cf708d3b3cdb2a1bb67e07a0384b9b33 |
| scripts/make-rows.py | 9d50bc04affe5a80c1510c44da5aab70623ab58ae293e97c587e17c98de26f8b |
| scripts/moves.py | ef9542366c90c44f983b92de12b7632db4eb3763d5783e8dcdc75eab0bde8bb8 |
| scripts/rows-142.txt | a502a1192dac7a69a5423636f725d104f578795f309165e70b0d9065466c7121 |
| scripts/rows-148.txt | f57c54c5948130ac802570bcf59d26a5ac5bbae1717fd7ef450299aea6ca2eae |
| scripts/rows.txt | d63ecc33f4c88c19c5610f197d6d900987fc7337ad487ea9e2f3127940f42cde |
| scripts/turned.py | 926bb461e7e15eab87268873eea8ee514c876fc5b11194c4aab808aa2bc5d856 |
