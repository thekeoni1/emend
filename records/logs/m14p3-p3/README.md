# Milestone 14 part 3 P3: thirteen functions of databases, information and text (specs/0076)

Rulings M 1, N and O. `emend-calc` computes `DCOUNTA`, `DGET`, `DPRODUCT`, `DSTDEV`, `DSTDEVP`, `DVAR`, `DVARP`, `TYPE`, `ERROR.TYPE`, `ISREF`, `AREAS`, `FIXED` and `DOLLAR`:
243 names, 230 before. No class of refusal is added. `MIRR` below a rate of -1 and `INDIRECT` to a sheet that is not there are mended.

`<phase>` is `<home>/.cache/emend-build/m14p3-p3`. Line numbers are `run.log`'s where no other file is named.

## The commits, on 78d3e42

- ee419ae: ruling N.
- 0e35dc6: `MIRR` below a rate of -1 (rulings M 1 and N 2).
- 13927a2: `Cells::holds_sheet`, and `INDIRECT` to a sheet the workbook does not have, or to another workbook, `#REF!` (ruling N 3).
- 850bf37: four more cases of `MIRR`, for four changed rules that no test caught in a trial, and a condition with no effect taken out.
- 113c8c7: the 13. The dry run's commit, and the code of the logged run.
- 49fd160: ruling O. The logged run's commit.

## The runs

| Run | At | As expected, not, FINDING |
|---|---|---|
| dry | 113c8c7 | 582, 0, 0 |
| logged | 49fd160 | 586, 0, 0 |

The two drivers differ in the doc commit of ruling O, in the chain and with its sha256, and in nothing else.

The logged run:

- The gate: nine PASS (915 to 934).
- Tests on the host and on i686: emend-calc 589, 20 of them new (569 in `records/logs/m14p3-p2/run-2.log`); calc-survey 152, one new; ref-survey 31 (1553 to 2613).
- The core's budget: 420120, unchanged (2737).
- No code of emend-calc outside the tests calls a platform routine (2652).
- 135 rules changed in a copy of emend-calc, on the host: each run fails the test named for it (2752 to 4205). What they leave out is under "What no test or row holds".
- The 39, on copies: without the 192 lines of P2's eleven names and the 13, 8 for each, the output is the base byte for byte (4266).
  Each of the 192 is 0 or `unproven`: the 39 hold no counted call of the 24, so this shows that nothing else moved and proves nothing of them.
- Older case files: 0068, 0070, 0074 and 0075 give P2's last logged results byte for byte. In 0069 two lines differ, indirect-9 and indirect-10, refused before and `#REF!`
  now, as Excel gave (4331).
- i686 musl: recalculate not linked 403688 section bytes, linked 536164 (4396). P3 adds 7880 and 9004 (4399).
- The tests lose 11 lines (759): the count of functions, two lines of a module's heading, two loop heads made longer, and six lines that held `INDIRECT` to another workbook as refused.

## The values (rulings M 2 and N 11)

- **54000 calls of the seven of databases, `FIXED` and `DOLLAR`** over random tables and numbers, each value against exact fractions and decimals, a number within 1E-14 of it: 0 not held (4425). With
  the answers changed, values of each of the nine fail (4430).
- **2003 calls of `MIRR` below -1** against 120 digits, a number within 1E-9 of 1 and its size: 0 not held (4437). The score asks
  for an error and not for which one; the independent check compared them, and all agree. At ee419ae neither list holds (4445).
- **P2's 65798 calls** again: 0 not held (4512).
- The bits are the same on both targets (4410, 4411, 4412).
- `TYPE`, `ERROR.TYPE`, `ISREF` and `AREAS` have no second implementation. Tables of forms in the tests hold them.

**What the score of the 54000 does not prove (ruling O 2).** For `DPRODUCT`, `DSTDEV` and `DSTDEVP` where a step on the way leaves the doubles, the scorer repeats the crate's steps and
proves nothing of them: 142 calls of `DPRODUCT` and 195 of each deviation, the column "a step past the doubles" (4418, 4421 and 4422).

**The scorer was changed after its first score.** That score did not hold in 793 calls. `first-score.txt` counts them, from the first scorer (`scripts/thirteen-0.py`) and the code without
its fix, both made again after the dry run:

| Cause | Calls | What changed |
|---|---|---|
| `DPRODUCT` gave a 0 with a sign | 48 | the code, before 113c8c7, with a row |
| the field meant to be empty was a cell that sometimes held a value | 34: `DGET` 4, the other five but `DCOUNTA` 6 each | the scorer's calls |
| `FIXED` 222 and `DOLLAR` 80 of the largest double, whose 15 figures read back past the doubles | 302 | the scorer: where nothing is rounded the text of the 15 figures is right |
| a step past or under the doubles: `DPRODUCT` 21, `DSTDEV` 194, `DSTDEVP` 194 | 409 | the scorer: the crate's steps |

The last two were settled by taking the code's answer as right.

## Limits

- `DPRODUCT`, `DSTDEV` and `DSTDEVP` do as `PRODUCT` and `STDEV` do where a step on the way leaves the doubles: `#NUM!`, 0, or few figures, though the exact value can be a double (ruling O 3).
  **The module does not say so yet.** Ruling O 3 wants it written there; no code changes between the dry run and the logged one, so the sentence is left for P4.
- `MIRR` with a whole below 0 and three values or more is `#NUM!`, a choice (ruling O 6). So is `#NUM!` where the terms of one sum cancel past 2^-20 of their sizes.
- `AREAS` over references joined by a space is refused. So are references joined by a comma that come from a name or out of `IF`.
- An error newer than the page's list, in `ERROR.TYPE`, is refused under the class `function`, with the name ERROR.TYPE.

## Older faults found here

- **Mended by 13927a2.** `ROWS(INDIRECT("Gone!A1:A3"))` gave 3 for a sheet that is not there.
- **Left for P4 (ruling O 4).** `INDIRECT("[Book1.xlsx]Data!A1")`, with no quotes, gives `#REF!` even where that is the formula's own workbook. So `ISREF` of it is `FALSE` and `AREAS` of it `#REF!`.
- **Left for P4 (ruling O 5).** `PRODUCT(-1,0)` gives a 0 with a sign.

## Choices for part 4 and P5

`TYPE` of an area of more than one cell, 64, is asked first. `design-note.md` marks each choice `[C]`, and `stop-report.md` lists them; ruling O 6 adds `MIRR`'s.

## What no test or row holds (the independent check, K2-1 and K2-2)

- **The fewest arguments of `TYPE`, `ERROR.TYPE`, `ISREF` and `AREAS` have no row**, though the spec asks one for each argument limit. A test holds three of them. Nothing holds `ERROR.TYPE`'s:
  with it changed from 1 to 0 all 589 tests pass. The code is right: `ERROR.TYPE()` is refused.
- **The rules added to calc-survey have no row.** One has no test: that a sheet that is no worksheet is "not known" there, and not "not held". The same rule in `recalculate` has both.

No code changes after the logged run, so both are left for planning to place.

## The independent check

`independent-check.md`, verbatim, by a fresh session given the spec, the diff, a draft of this file and the logs. It found no wrong value (no kind 1): 3000 calls of `MIRR` below -1, 17500 of
the seven and 9000 of `FIXED` and `DOLLAR` with inputs of its own against exact values, 400 more of `MIRR` at the cancelling limit, and 355 forms of the four of information judged by reading. Its two findings of
kind 2 are above. Of its remarks, K3-3 to K3-8 changed this file; K3-1 and K3-2 are of the code (a comment on a case that may not occur, a branch not reached) and are left.

## What differs from the papers here

- `design-note.md` proposed the intersection for `TYPE` of an area; ruling N 5 has 64.
- `stop-report.md` is of the dry run, with its own sizes: 7896 and 9036 more.

## Files

| File | What it is | sha256 |
|---|---|---|
| run.log | the logged run, at 49fd160 | 05377382012aadfc13ca11719bf319483011ba85ae6d558b54dc3dcb2a42a4e4 |
| run.sh | its driver | 73c2e7415e002273967d279a958a4ddefec2dc0c0c5bfc5e2b07dcb541c7935e |
| dry.log | the dry run, at 113c8c7 | 70b43793e292d41d1b40b1b7adc6fd4d05df404606510d8033aa7d56e7479d4c |
| dry.sh | its driver | d32052524f96d71329dacf9eef6f14752ba79fbbedeb864f84ccdff78dbcbc44 |
| design-note.md | the note ruling N accepts | 6ebc6c0e46839e57cb9a386593022132ceecafa0c366f903490b59ea908ccfcc |
| stop-report.md | the report after the dry run | cc4b65b8182dfa005b519ec8e084ef448a0c2354d9402f7686a7d4b1735b8acf |
| first-score.txt | the 793 calls of the first score by function and cause | f0af1fc49715c7ec18d1029fb93e1aee18ab8c5d212728a8ba990559ab17ece0 |
| independent-check.md | the check of the logged run | bd6a5f5c1026bfe10358335a668478054061305b330f6c55fb04f6aa2d6c5b58 |

Under `scripts`, byte for byte what the driver read by sha256; `rows.txt` is `rows.tsv` there, a name `.gitignore` leaves out.
mirr-below.tsv, 12 MB, is left out: `mirr-below.py make` writes it, and the driver checks that. `thirteen-0.py` and `count.py` are of the first score:

| File | sha256 |
|---|---|
| scripts/count.py | fa00532aef39989c4b8544fb29dd8898f69c8949ec951eeb044239182176346a |
| scripts/eleven.py | 45dc0b59c56297fea1bf96eec3ae566916b876dd347dd54f2d6db18eb510bf15 |
| scripts/held.rs | e40dc89708d11220ea8513eb8528f6110e71a02060335abb67baaa758730cc38 |
| scripts/make-rows.py | e379000ee19e744e8adc1ac370afedc472419e331191cb479dcc6b79869fa755 |
| scripts/mirr-below.py | e757ec122e852793ad4ed26c7a230b9e77f668bf19169b2c3e9c2087dacea4af |
| scripts/moves.py | 04c42937a72513cb0467796fbd5e19d753677dd3efc12cace99edb5e6e857e73 |
| scripts/rows.txt | 37b6348af2eca268116df2c369da43d68f5da4fc121d6fea73bf2079a29444a6 |
| scripts/thirteen-0.py | 1d7526be66b08995d36d43beb9d5c1247a86a63463c91ecdf5f01e1119519d6f |
| scripts/thirteen.py | 0fd6041469383fc7ef3c6e21e80d6c2be3d7d2a1087da01cc28e7d4b6548ea7d |
