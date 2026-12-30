# Milestone 14 part 3 P4: the limits (specs/0076)

Rulings P 1, Q and R. `emend-calc` reads a text that is a time in `TIMEVALUE`, `HOUR`, `MINUTE` and `SECOND` and the R1C1 style in `INDIRECT`, refuses a `RATE` near -1 that is not shown to be a root,
and gives no 0 with a sign. The names stay 243. The class `reference_style_not_read` is gone: 22 classes, 23 before.

`<phase>` is `<home>/.cache/emend-build/m14p3-p4`. Line numbers are `run.log`'s where no other file is named.

## The commits, on d1bd53e

- 5501819: ruling Q.
- 79be336: what P3 left (ruling P 1).
- 0828201: texts that are times (rulings Q 2 to Q 4).
- ebf9bbb: `INDIRECT` in the R1C1 style, to references joined by a comma, and to a workbook by its file name (rulings Q 1, Q 5 to Q 8). Beyond the note, a name or a table after `'[Book1.xlsx]Data'!`,
  `#REF!` before, is refused.
- e9e92f1: `RATE` near -1, rule 5 (ruling Q 9).
- 9a83d31: a result that is 0 has no sign (ruling Q 11).
- 9a24712: `INDIRECT("R[1.5]",FALSE)` is `#REF!` and no table; tests for rules that no test held.
- 6ed2c36: `ROWS(INDIRECT("[Book1.xlsx]Data!A1:A3"))` gave 3 and is refused (ruling O 4). The dry run's commit.
- 8fad48b: ruling R.
- 2f15325: no `RATE` with 1 + rate at most 2E-7 (ruling R 3). The logged run's commit.

## The runs

| Run | At | As expected, not, FINDING |
|---|---|---|
| dry | 6ed2c36 | 642, 0, 0 |
| logged | 2f15325 | 649, 0, 0 |

The two drivers differ in the two commits of ruling R, in the chain, the doc's sha256 and the code commit; in the name of one new test; in the sha256 of the two files of rows;
in the check of what changes outside the crates, which now names the spec; and in the scores of "near" and "wide" that they expect.

The logged run:

- The gate: nine PASS (1016 to 1035).
- Tests on the host and on i686: emend-calc 608, 19 of them new (589 in `records/logs/m14p3-p3/run.log`); calc-survey 153, one new; ref-survey 31 (1670 to 2750).
- The core's budget: 420120, unchanged (2873).
- 93 rules changed in a copy, on the host: each run fails the test named for it (2887 to 3893).
- The 39, on copies: without the 192 lines of the 24 names of P2 and P3 and without the base's 6 lines of `reference_style_not_read`, each a count of 0, the output is the base byte for byte (3953).
- Older case files: 0068, 0070, 0074 and 0075 give P3's logged results byte for byte. In 0069 six cases refused before are read now, as Excel gave: hour-6, timevalue-5, timevalue-6,
  indirect-11, indirect-13 and indirect-14 (4024; the other two of the eight are P3's).
- i686 musl: recalculate not linked 410712 section bytes, linked 542876 (4090). P4 adds 7024 and 6696 (4093).
- The tests lose 39 lines (893): what held the old refusals of time texts and of the R1C1 style, counts of 23 classes, and lines made longer.

## The values

- **81432 calls on texts that are times**, half `TIMEVALUE` and half `HOUR`, `MINUTE` and `SECOND` together, and **40000 `INDIRECT`s in the R1C1 style** from C5, against second implementations:
  0 not held (4138 and 4141). With the answers changed 7520 and 9644 fail (4143, 4145).
- **No answer is a 0 with a sign** in the eleven sets (4134). At 5501819 105 of "fin" were.
- **P2's 65798, P3's 54000 and `MIRR`'s** again: 0 not held.
- The bits are the same on both targets in all eleven sets.

**`RATE` at or below -0.5**, against its function in 400 digits. "P1" is a change of sign within 1E-6 of 1 + rate, "own" one within 1E-7 of the rate; each cell is P1's count and own's:

| Set | `RATE`s | Judged | Given and no root | Refused and a root | Line |
|---|---|---|---|---|---|
| calls | 2304 | 14 | 0, 0 | 0, 0 | 4154 |
| near | 6600 | 327 | 0, 0 | 0, 6 | 4156 |
| sweep | 6000 | 363 | 0, 0 | 0, 0 | 4159 |
| fin | 1000 | 0 | 0, 0 | 0, 0 | 4161 |
| wide | 18702 | 3908 | 19, 5 | 956, 1486 | 4163 |

The answers held of Excel's cases are those of 5501819 byte for byte (4148). "wide" was made here to be hard, with roots planted near -1, payments that cancel and
2000 calls round a double root: its counts say nothing of how common such calls are.

**The three rules and ruling R.** `rate-rules.txt` has the scores of rules 5, 6 and 7 by P1's measure and `where.txt` says where the kept and the refused lie, by both. Rule 7 refuses three roots of
"sweep" and keeps 71 rates of "wide" that are no root, so it failed ruling Q 9. `score-r.txt` is ruling R 4's score, made from the dry run's values before the code: the change refuses 657 rates of
"wide" that rule 5 gave, of which 164 are roots by P1's measure and 656 by the other, and 6 of "near", of which 0 and 6. No held answer changed and no root of "calls", "sweep" or "fin" is refused.

**The scorer of the times and of the R1C1 texts was changed after its first score** (ruling R 2). `first-score.txt` has the counts, from the first scorer (`scripts/limits-0.py`) and the code of
that day, both made again after the logged run:

| Not held at first | Calls | What changed |
|---|---|---|
| a text with no digit and no date before it, as `TIMEVALUE("x:")`: `#VALUE!`, where the scorer asked a refusal | 4 | the scorer |
| an R1C1 text with a bracket after a word that is no form, or after nothing: refused as a table not given, where the scorer asked `#REF!` | 98 | the scorer, which takes that refusal |
| an R1C1 text whose first bracket follows a form and holds no step, as `R[1.5]`: refused as a table; 12 of them have a second bracket after no form | 664 | the code, 9a24712: `#REF!` |

The first two were settled by taking the code's answer as right.

## Limits

- `RATE` refuses true rates at -0.5 or below: one with 1 + rate at most 2E-7 (ruling R 3); a double root, where the function touches 0 and does not cross (ruling R 5); **and two kinds that the
  module does not name (K2-2)**: one of two roots up to about 1E-7 apart, and a single root where an amount is lost beside the others.
- `RATE` can give a rate that is no root at -0.5 or below where one amount, or what two leave, is about 1E-9 of the others or less (ruling R 5): `RATE(1,-1.97,-3.8546943414985435E-13,1.9700000000000533,0,-0.9981353420693326)`
  gives -0.862140942719905. By P1's measure the amount can be larger, 3.7E-7 in one call of the check, the rate then right to 3.5E-11 but 1 + rate only to 9.5E-5 of itself (K2-4).
- **`RATE` above -0.5 can still give a wrong rate where an amount is lost, and the module does not say so (K2-3).** `RATE(1,782342.4807041663,-5.459894911324844E-10,-782342.4807041655,0,0.4757717898047935)` gives
  0.1424384564714602; the root is 0.4925328527812386. P4 did not make this: ruling Q 9 asks for the change of sign only at -0.5 or below.
- **`INDIRECT` in the R1C1 style gives `#REF!` for four forms that the A1 style reads (K2-5)**: `(R1C1:R3C1)`, `R1C1 : R3C1`, `R1C1:R2C1:R3C1` and `Data!R1C1:Data!R3C1`. No answer of Excel is held for them, so each
  is a choice that wants a tagged case.
- `HOUR`, `MINUTE` and `SECOND` of a time with a part past its range, arithmetic on a time text and `VALUE` of one stay refused.
- `INDIRECT` to a workbook by its file name is refused, though it may be the formula's own.

## A fault of the trial

The trial of the changed rules took a line with the letters "ok" for a pass, and "lookup" has them. So four rules that no test held were not seen until the driver's trial: one was the wrong number that
6ed2c36 mends, one a condition with no effect, now gone, and two wanted a case. All 93 were tried again, and the logged run has each.
The trial's own log is not in the record; it is `<phase>/superseded/try2/run.log`, sha256 e59d05df307d6b319841ff1d948c0261c9adf7b80294912a841f1d54c4d793a0.

## Choices for part 4 and P5

`design-note.md` marks each choice `[C]` and `stop-report.md` lists them. Ruling R 5 adds the double root and the amount lost beside the others.
The check adds the four R1C1 forms of K2-5 and `RATE` above -0.5 with an amount lost.

## What no test or row holds (the independent check, K2-6)

The library's tests pass with each of these changed:

- the bound of `RATE`'s check, -0.5, made -0.6. The row tries -0.8;
- the terms of type 0 not joined first, `future * r - payment`: 5 rates of "wide" become refusals;
- the end of a quoted sheet's name in an R1C1 text found from the left, for a name with `'!` in it;
- a text as `Book1.xlsx!A1` for a caller that does not know its sheets.

The code is as ruled in each. No code changes after the logged run, so these, and the sentences the module lacks (K2-2 to K2-4), are left for planning to place.

## The independent check

`independent-check.md`, verbatim, by a fresh session given the spec, the diff, a draft of this file, the logs and the source. It found no kind 1 and six of kind 2, in about 457000 calls of its own: of the time texts, the R1C1
texts and the 0 with a sign none failed; of 64081 rates of `RATE` none had 1 + rate at most 2E-7, and 148 at -0.5 or below had no root within 1E-7, each inside the stated limit. It says where it was not independent:
the scorers of `RATE` were read before its own was written, so there it rests on exact solutions of one and two periods.
K2-1 is of the draft, whose table had the sha256 of a file that stood in this one's place; the table below is made from the files as they are. K2-2 to K2-5, K3-1, K3-3, K3-4, K3-5 and K3-9 changed this file. The other remarks are left.

## What differs from the papers here

- `stop-report.md` is of the dry run: its `RATE` is rule 5 alone, before ruling R 3. Its table for "wide" has one rate more than the driver, which judges only rates at or below -0.5.
- `design-note.md`'s working on `MIRR`'s `worth` is partly wrong: with sizes past the doubles and a finite sum it does hold where 2^20 times the sum is past them too. The comment and the test of 79be336 say so.

## Files

| File | What it is | sha256 |
|---|---|---|
| run.log | the logged run, at 2f15325 | 9f54cb6dc730b805d9cdc60f38893348cf71f995f6ddd76cf746f5b848c941ca |
| run.sh | its driver | 4ae4c1b6ab1bffdfbcb4ad94c38f5fa96d45a79081d3524b79b717c04d1681b1 |
| dry.log | the dry run, at 6ed2c36 | d44696cc3d281915c95ccb47204c3b5b09ee91e9601b93d60797540fa6bb6db0 |
| dry.sh | its driver | f12eb3f703ef0619c18ae01b7887e4778df101b671acb965b7c39a0a20986aed |
| design-note.md | the note ruling Q accepts | 0e9418cf874494d88d9f88b37e6f34654b5eea1484895d41ea4a29c49264e0d6 |
| stop-report.md | the report after the dry run | d16e35400af457a6babde5213bd2531e9f1d6fc400a492c843a9810abe4de30f |
| rate-rules.txt | the scores of rules 5, 6 and 7, by P1's measure | ae98a65fc25d29f7d736bbe1b06b07c7a11e6fe44a0bf3c5dba2835d1d36fa67 |
| where.txt | where the kept and the refused lie, by both measures | ebc61856f18ea1ac2fb62f23372709be5287e3432aea010d6971620744c80287 |
| score-r.txt | the score of ruling R 4, before the code | af07447ed425f2f67e3411aae05ce553f23427d96331bd1896ec10280855e79b |
| first-score.txt | the first scores of the times and the R1C1 texts | 39ec23518efad7a57e40f5708d87e163a72e33d2ed7c8eb553b736876a3ea1a8 |
| independent-check.md | the check of the logged run | 15b394345226a872a0725bda00d3aad2eb95903e4f4b138c0db460b9934dc151 |

Under `scripts`, byte for byte what the driver read by sha256; `rows.txt` is `rows.tsv` there, a name `.gitignore` leaves out.
mirr-below.tsv, 12 MB, is left out: `mirr-below.py make` writes it, and the driver checks that. `limits-0.py` is the first scorer and `score-r.py` made score-r.txt:

| File | sha256 |
|---|---|
| scripts/edge-calls.py | 352329dd1b58249f2c67e6787fcab312747f264163a705e34dbb2daf43180e82 |
| scripts/edges.py | 7aa9c19c03a3bad437259672ecb58ba29256f3e431e6f18f360fabd42533d890 |
| scripts/eleven.py | 45dc0b59c56297fea1bf96eec3ae566916b876dd347dd54f2d6db18eb510bf15 |
| scripts/fin.py | 5bb8b4557d51ff3b0b2104cee49cc194484e548961fbcc3e7988c481bab9fb60 |
| scripts/held-list.py | 2c22f439e6d08b366016f1869213df13c757accd8a1dc0657b3bd2b790f1931f |
| scripts/held-own.rs | 3d5c3b6e6962cfd9b066254eb66e3b70f270ed109ba0727108cad99f8b9e3cd5 |
| scripts/held.rs | e40dc89708d11220ea8513eb8528f6110e71a02060335abb67baaa758730cc38 |
| scripts/limits-0.py | 02c8044f78f93af2b2b05645ae8e341cfa5ceb4d963af804c0987dc8e35ece30 |
| scripts/limits.py | c0e81473b43c2baa0389d8c6b81e9a8b6aadcd2a66e81512f2a247ac90454dbe |
| scripts/make-rows.py | 8f993ec92594985dbf7a82ce67b78c2a5c810959d0d2a48565457d149abae02a |
| scripts/mirr-below.py | e757ec122e852793ad4ed26c7a230b9e77f668bf19169b2c3e9c2087dacea4af |
| scripts/moves.py | 16847d3b8f100784322e138e5dff6f73de7eae782df5326d0858208c5eef2877 |
| scripts/rates.py | c136942f4935a53148cf0efd553722ee2d803fb57d308d37d3076b9d8cb47746 |
| scripts/rows.txt | 04b5448a96aaa3b39a057b415d15dbc6812bdb85c8e915d832ba26aab8ce2b82 |
| scripts/score-r.py | 2f9babf07827a07cd186e56c1dae06a51d67abd9b88fa4b13db3c7b183ce5cb5 |
| scripts/sweep.py | e0caf6d2ace7c55e3b4ee356aa36cfa12f33b83a8da9df44124c834491ecdd0b |
| scripts/thirteen.py | 0fd6041469383fc7ef3c6e21e80d6c2be3d7d2a1087da01cc28e7d4b6548ea7d |
| scripts/wide.py | 30e5cbf6adc3898e9ad8b2a820a2e89175588bb439bd1df75d8cb22a53ccfbb0 |
