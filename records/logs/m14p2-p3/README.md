# Milestone 14 part 2 P3: the reference run and the size (specs/0075)

Rulings T 5, U and V. P3 holds the 47 functions of mathematics and statistics, and the ten names the fix of 0.4.0's two faults touches,
against the pinned LibreOffice image and against exact values, and measures the evaluator's size. No crate changes from dcd7f33.
LibreOffice is not Excel: whether Excel gives these values is part 4's to ask.

`<phase>` is `<home>/.cache/emend-build/m14p2-p3`. Line numbers are `run.log`'s.

## The commits, on 873a149

- d56053e, 63bf1aa, 14faffd: the rulings T, U and V.
- eb1ca5d: `tools/calc-survey/cases/0075.txt` and its test. The dry run's commit.
- ed467b7: ten cases of lists of 0.1 change their tag from a LibreOffice cause to a choice (ruling V 1). The logged run's commit.

## The logged run

From 04:49:06Z to 05:02:14Z, 2026-12-29: 207 as expected, 0 not, 0 FINDING, exit 0 (3249). The dry run had 204, 0 and 0.

- The gate: nine PASS (513 to 532).
- Tests on the host and on i686: emend-calc 516, calc-survey 151, ref-survey 31 (1077 to 2029).
- The core's budget: 420120, unchanged (2098).
- From dcd7f33 on, the case file and its test alone change outside specs, records and documents, so no corpus was read (ruling U 6).
- The older case files: two values move, those of ruling L 4 (2142 to 2168). Excel's 44 answers: 41 equal at 39461a2 and at ed467b7 (2173).

## Against LibreOffice

792 cases and two controls, at least five for each of the 57 names. Four are not for Excel's file (ruling U 5).

- 534 agree, 256 differ, 2 are refused (3148). Of the 534 (2642 to 2645): 224 the same double, 155 the same error, 153 by 15 digits, 2 by LibreOffice's two steps.
- None is without a tag. 68 have a LibreOffice cause, each beside the sentence of Microsoft's page it departs from; 190 a choice's tag, for part 4.
- No case tagged with a LibreOffice cause agrees (2263).
- I read no difference as a fault of the crate. Some go against the letter of a page by a ruling: `SLOPE` and `INTERCEPT` over no pair (K 4),
  `TRIMMEAN` at a percent of 1 (K 6), and a pair with a text, a boolean or an empty cell left out whole. `part-4-cases.md` lists them.
- The independent check finds the six cases of `LO-percentrank-round` resting on two examples of the page, three of them at another number of digits.
  Their tag stands as the logged run had it; whether it becomes a choice is planning's to rule.
- Controls: the cases read equal those written (2610), both controls came back 6 (2612), a planted wrong value is one difference more (2640).

`emend-calc`'s values are those of the dry run, to the byte: the two files `results.txt` in `<phase>` are equal, which no log states.

## Against exact values

Of the 509 numbers `emend-calc` gives to the cases sent, 483 are the nearest double to the exact value of the inputs' doubles and 26 are not
(3181 to 3184). Each of the 26 has a cause: a limit the module states, or plain doubles by design. LibreOffice writes 15 digits and cannot judge a
last digit; only Excel's file settles what the value should be.

- `STEYX` over xs 1000.1, 1000.2, 1000.4 and ys 0.1, 0.2, 0.4 is wrong from its eighth digit, the seventh after the point: 3.0384081011611833e-14 for
  3.0384085438580784e-14. The module's words cover it. P2's record calls it the doubles' own value, which its digits are not (ruling U 7).
- `SQRTPI(1)`, `SQRTPI(2)` and `SQRTPI("2")` are one unit off in the last place, and the module's words do not say so (ruling V 2). `HARMEAN(4,7,2)`
  is too, and its words do not say so either.

## The size

Four commits in turn at one path (2191 to 2212), i686 musl. Beside 39461a2 the 47 and the fix add 32232 section bytes where `recalculate` is not
linked and 29288 where it is (2219). `sizes.md` has the steps.

## Not sourced (ruling U 8)

The case file plants numbers of more than 15 digits in cells, and leaves four numbers below 2.2E-308 out of Excel's file. The two reasons are
beliefs, not sources: that Excel keeps 15 digits of a number typed in a formula, and that it holds no number below 2.2E-308 but 0. Part 4 asks.

## What differs from the papers here

- Ruling V 1 counts 11 cases tagged `LO-equal-numbers`. There are ten; the eleventh line with that text is the file's header of tags.
- `design-note.md` plans about 680 cases, and it and `dry-1.log` have the tag `LO-equal-numbers`, now `K1-equal-decimals`.
  `stop-report.md`'s 78 and 180 are 68 and 190 since.
- `stop-report.md` gives the size as 353136 and 488320 at 39461a2, so 32248 and 29288 added; the logged run 353152 and 488320. The place of the build
  moves a figure by up to 48 bytes.

## What the independent check changed here

It read a draft of this file. Corrected since: which papers have the old tag; the line of the ways of agreeing; the digit `STEYX` is wrong from (ruling U 7
and the note say the seventh); `HARMEAN` beside `SQRTPI`; the differences that go against a page by a ruling. In `differences.md` the sentences now stand whole.
`part-4-cases.md` has two sections and two sentences more. No code, case or tag moved. Its other points stand in `independent-check.md`.

`run.sh` holds the drive's mount point, which it must read; the logs have `<drive>` (ruling T 3).

## Files

| File | What it is | sha256 |
|---|---|---|
| run.log | the logged run at ed467b7 | 4f3be7321557e6648bc98edf5b2c5d08f4b7e9a6b611c9cef19fede930d7dec2 |
| run.sh | its driver | de28296cdf78785ae2c1515e92aafc6179de1ab559ea33f7e6659095d161f517 |
| dry-1.log | the dry run at eb1ca5d | 55244fc94b65db9766e488ebc50aea6740710303f4bea8d51e0ea2312c812136 |
| stop-report.md | the report after the dry run | 70aa637e5ae9ac427f78101fb7dff48d111901d69bdd0c4c90f81bfabdbd0b72 |
| design-note.md | the note ruling U accepts | 4f3c5c92da71c8f6dd7be19cff3c2a94d906c5f82d08953d7f7e1e4e1a0f706a |
| reference.md | the table by function | f9a1f2d24ee944cea77efb8ae4306cb0c92aaa999819599ef7d5d605af8ce5c3 |
| differences.md | every difference and refusal with its tag, its probe line, and the sentence behind each LibreOffice cause | 1de7041a10cb45ac21bea844825510cacedf2e625014ceccd68db4171cfd2648 |
| second-reference.md | the 26 numbers that are not the nearest double, each with its cause | 6985d1673630f665f033e10a5155bddd7dd2f594d1fb27220ba0b58ab43fef38 |
| exact.py | the tool that makes the exact values | e63d92da9b823d7ef010b3db6e9607cce7d12e63429ea3aefa0c7735b6f2bf53 |
| sizes.md | the size at four commits | 76f377d8b06a514a8fdc83f3edea5f9ceba2f79b5e60118fd8d6ae7639b66fbc |
| part-4-cases.md | what part 4 asks Excel and what it corrects | 1aefb981a2ff8846ce258a16843d04dd7d129c1a285b18f163418f8554fb306d |
| cases-map.txt | each case's tag and probe line, LibreOffice's value and `emend-calc`'s; the driver reads it | 8a3b4beb17862e628b2bd62b43c3a2fda405ea55c0314628be182d3b8b5b579e |
| page-sentences.txt | the sentence each LibreOffice cause departs from; the driver reads it | 939c0fca901d5f3524dd9dafe53d9a0cb23d722cad4428642b157588c6fdd4ce |
| exact-causes.txt | the cause of each miss; the driver reads it | 5a55dc916e7a6055ece630f07d37a4b449ba35ae8c5b7949ae206b64e6b20cc2 |
| independent-check.md | the independent check | (in the commit message) |
