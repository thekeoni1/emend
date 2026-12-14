# Milestone 11 part 6 P1: the list for the Excel check

`specs/0066-excel-check-and-release-0-3-0.md`, "The list (P1)", and
planning's ruling A. P1 writes no code and runs none.

## Files

- `list.md`: the list as ruled. Each item has its number, its kind,
  where it was marked, the rule, a fictional case with the value
  `emend-calc` gives and its basis, and whether Excel shows it by a
  script or by eye. It also names the items the release texts owe and
  the limits a document must state.
- `independent-check-1.md`: the independent check, run on the list as
  ruled, given the spec, the list, this README and the diff of the
  correction below.
- This README.

## How it was made

- The doc commit 17163a1 holds the spec, `specs/0065` and ROADMAP,
  each named by its sha256 (rule GN).
- Sources read: the rulings of `specs/0062` to `specs/0065`; the
  READMEs of the 23 records `records/logs/m11p1-*` to `m11p5-*`; for
  the values, the module documents and unit tests of
  `crates/emend-calc/src/eval`.
- The draft (sha256 10f108b238a84c7a47fe572049cef3980b775ceb2f1ff7e27a621afeffa1b9fa,
  1068 lines) went to planning with the stop report. Planning's ruling
  A accepted it with changes. Items 2 to 5 are applied in `list.md`:
  R86 and R87 added from the draft's groups X1 and X2 (A 2); R9,
  R38's third case and R68 put in the group of files Excel would not
  write, one case to a file, a repair prompt gating nothing (A 3);
  R79 c, d and f, R82 and R83 each in a file of its own (A 4); R73's
  case of 29 February left out (A 5).
- R86's two cases `=#FOO!` and `=1E999` are files Excel would not
  write. P1 put them in A 3's group by that item's rule; ruling A does
  not name them.
- The other items of ruling A bind P2 and P4 and are in the spec.

## Counts as ruled

| Kind | Items |
|---|---|
| F, an unproven function | 28 |
| R, a marked rule | 87 (R79 holds six cases) |
| T, owed by the release texts | 15 |
| L, a limit a document must state | 30 |

## Values

Each value carries its basis: `[test: file]` a unit test asserts it;
`[doc: where]` a module document or a record README states it;
`[rule]` P1 worked it from the rule and did not run it. By ruling A
10, the generator's run gives the values that go in the set, R59 and
R60's included, and a `[rule]` value that the run does not give is
reported in P2's stop report.

## The marks that disagreed (ruling A 9)

- R11: the evaluator's module document (`eval.rs`, lines 29 to 32)
  still gives the range operator's old form (`#VALUE!` for the own
  sheet unnamed against the same sheet named); the code refuses it as
  `range_operator` (`specs/0065` ruling H 1). Corrected in P2's first
  code commit, a comment alone.
- R14 and R23: the README of `records/logs/m11p3-p3` (rules 2 and 11)
  is wider than `specs/0063` ruling K 1. This commit adds a dated
  correction at that README's end and changes no line above it.
- X2 (numbers compared exactly against planning's expectation of 15
  digits in `specs/0062` ruling H 4): closed by R87.

## The independent check

`independent-check-1.md`, verbatim. It answered PARTLY to questions 1
and 3, and "not applicable" to question 2, since this phase has no logs.
It ran on the list as ruled. After it, `list.md` was corrected on these
points, and on nothing else:

- R19: the second case's value. `"1,000"` is asked of the date reader
  (`specs/0064` ruling L 3) and is refused as `date_text_not_read`, not
  counted as 0. The rule line now names the date step.
- The test file cited for F1, F2, F3, F5, F6 and R4 is now
  `functions/tests.rs`; for F8 and F9 `aggregate/tests.rs`; for F17
  `tests.rs`; for R76 `table/tests.rs`. The values were right.
- R11: the line citation now reads lines 607 to 611, the doc comment of
  `fn range`.
- R86 and R87 moved from after Part D to the end of Part B.

The check's other points are left for planning: R86's two files placed
in A 3's group by P1; values P1 left to the generator beyond R59 and R60
(R42's SUBTOTAL cases, R77's C1, R86's last two); 31 R items that carry
their rule in the heading alone; and whether `specs/0001`'s gate and
scan logs apply to a phase that runs nothing.

## Nothing else

No code changed. Nothing is pushed.
