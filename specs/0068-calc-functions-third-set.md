# 0068: Milestone 12 part 1, functions, third set

Status: APPROVED 2026-12-17 (the maintainer, in the planning
session: the milestone, its three decisions and the list of 89).
Follows `specs/0064-calc-functions-second-set.md`.

Part 1 gives `emend-calc` 45 of the 89 functions Milestone 12
adds: logic and information, counting and statistics, and math.

## Goal

1. Implement the third set, 45 functions.
2. Prove each against a second implementation: a generated,
   fictional workbook of cases, calculated by the pinned
   LibreOffice image, compared with `emend-calc`'s values.
3. Measure the size.

Part 1 writes no document sentence and releases nothing. The
Excel check of these functions is part 4's.

## Why these functions

The corpus cannot choose them. Its 207 calls outside the 52
name nothing in the standard's function list and carry no
`_xlfn.` prefix (`records/calc-survey-2026-12-12-674f51a.md`:
`function.other` 207, `function.prefixed` 0), so they are a
user's own or an add-in's functions and stay kept.

The maintainer approved a list of 89 on 2026-12-17. Eight come
from the one per-function ranking planning found, the top 15 of
the Enron and EUSES corpora (B. Jansen, "Enron versus EUSES: A
Comparison of Two Spreadsheet Corpora", arXiv 1503.04055, table
IV): `CONCATENATE`, `DAVERAGE`, `HYPERLINK`, `INDIRECT`,
`ISBLANK`, `LOOKUP`, `NOW`, `OR`. The other 81 are planning's
choice of functions in the standard's list that sit beside ones
already covered. Each of the 89 is in the list the tools hold
(`tools/ref-survey/src/functions.rs`) and none is among the 52.

## The third set

- Logic and information (11): `OR`, `ISBLANK`, `ISTEXT`,
  `ISERROR`, `ISERR`, `ISNA`, `ISLOGICAL`, `ISNONTEXT`,
  `ISEVEN`, `ISODD`, `N`.
- Counting and statistics (18): `COUNT`, `COUNTBLANK`,
  `AVERAGEIFS`, `AVERAGEA`, `MEDIAN`, `MODE`, `SMALL`, `STDEV`,
  `STDEVP`, `VAR`, `VARP`, `PRODUCT`, `MAXA`, `MINA`,
  `INTERCEPT`, `CORREL`, `PERCENTILE`, `QUARTILE`.
- Math (16): `ROUNDUP`, `ROUNDDOWN`, `INT`, `TRUNC`, `CEILING`,
  `FLOOR`, `SQRT`, `POWER`, `EXP`, `LN`, `LOG`, `LOG10`, `SIGN`,
  `PI`, `MROUND`, `SUMSQ`.

## Decisions (the maintainer, 2026-12-17)

1. The list: every function the corpus uses that the standard
   lists (none new) and a common set, 89 in all, approved by
   name.
2. `NOW` takes the caller's date and time, as `TODAY` takes the
   caller's date since 0.3.0. No clock is read. This is part
   2's.
3. Proof as for 0.3.0: corpus cached values where the corpus
   has them (it has none for the 89), and a generated, fictional
   set the maintainer opens in desktop Excel once (part 4).

## Logic, information, counting and statistics (P1)

The 29 functions of the first two groups.

- A function follows the rules the 52 follow: the coercion of
  `specs/0062`, the array-argument rule of `specs/0063` ruling
  I, an error argument returned, a refusal under a counted class
  where a rule is not implemented.
- `OR` reads its arguments as `AND` does.
- The `IS` functions take one argument and return a boolean for
  any value, an error included. `ISBLANK` is true for an empty
  cell alone, not for an empty text.
- `ISEVEN` and `ISODD` truncate their number first.
- `N` gives a number for a number, 1 or 0 for a boolean, the
  error for an error and 0 for the rest.
- `COUNT`, `COUNTBLANK`, `MAXA`, `MINA` and `AVERAGEA` differ
  from the covered aggregates only in which cells they take;
  the design note states each one's rule for a text, a boolean
  and an empty cell, as a reference and as a direct argument.
- `AVERAGEIFS` uses the criteria reader of `SUMIFS`.
- `MEDIAN`, `MODE`, `SMALL`, `PERCENTILE` and `QUARTILE` sort
  the numbers they take. `MODE` returns the first value by
  position among those most frequent and `#N/A` when none
  repeats. `PERCENTILE` and `QUARTILE` interpolate as Excel's
  inclusive forms do.
- `STDEV` and `VAR` divide by n - 1, `STDEVP` and `VARP` by n.
- `INTERCEPT` and `CORREL` pair their two arguments as `SLOPE`
  does.
- Tests on both targets: each function, each argument rule, each
  error it returns.

## Math (P2)

The 16 math functions.

- `ROUNDUP`, `ROUNDDOWN` and `TRUNC` take the digits argument
  `ROUND` takes, negative included, and work on the decimal
  value `ROUND` works on, so 2.675 at two digits does not fall
  to a binary neighbour.
- `INT` rounds toward negative infinity.
- `CEILING` and `FLOOR` take a significance. A zero
  significance gives 0 for `CEILING` and `#DIV/0!` for `FLOOR`.
  The design note states the result for each pair of signs.
- `MROUND` gives `#NUM!` when the number and the multiple
  differ in sign.
- `SQRT`, `LN`, `LOG` and `LOG10` give `#NUM!` outside their
  domain. `LOG`'s base defaults to 10. `POWER` gives the errors
  the `^` operator gives.
- A result that is not finite is `#NUM!`.
- Tests on both targets, as P1.

## The reference run and the size (P3)

- A generator writes one fictional workbook of cases: for each
  of the 45 functions, cases that cover each argument rule and
  each error of P1 and P2, at least five cases a function. No
  value comes from a real workbook.
- The pinned LibreOffice image recalculates the workbook and
  saves it. `emend-calc` recalculates the same cells. The run
  compares the two by the agreement rule of
  `docs/measurements.md` ("Calculation") and counts agree,
  differ and refused by function.
- A difference has its cause found. It ends as a fix in
  `emend-calc`, or as a recorded case where LibreOffice and
  Excel are known to differ, which part 4's Excel check then
  decides. No case is dropped to make the count agree.
- Controls: a case with a wrong expected value must be counted
  as a difference; the count of cases the run reads equals the
  count the generator wrote.
- Size: the delta of the evaluator's consumer, beside the last
  recorded figure, at the phase's commit.

## Acceptance

- P1 and P2: the tests pass on both targets; the gate passes;
  `emend-calc` depends on emend alone and holds no `unsafe`; the
  core budget is unchanged.
- P3: every difference fixed or recorded for part 4; the table
  by function in the record; the size with its commit.
- The whole-workbook recalculation over the 39 gives the counts
  of `records/compare-ironcalc-2026-12-17-f7d5939.md` for
  `emend-calc`, since no corpus formula calls a new function. A
  changed count is a finding.

## How each phase runs

As `specs/0064`: a doc commit (rule GN), a design note, the
code, ONE dry run, a stop report, planning's reading, planning's
word, one logged run, the independent check, the record commit
local, STOP. A failed dry run needs a named fix before another.
A fault in a commit is fixed by a new commit. A word given by
message is handed to the independent check as a file. The
close-out pushes main with no tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | logic, information, counting and statistics (29) | not started |
| P2 | math (16) | not started |
| P3 | the reference run, the size | not started |
| Close | the close-out push, no tag | not started |

## Out of scope

The other 44 of the 89 (parts 2 and 3). The documents, the Excel
check and the release (part 4). Functions outside the standard's
list, `IFS`, `IFNA` and `XOR` among them. Array formulas, which
keep their cached values. Any change to the core.

## Planning ruling A: P1's design note and the word to code (2026-12-17)

Read: the doc commit 4293234 (both files at the brief's hashes,
tree clean) and the design note (sha256 b94482f2..., 270 lines,
no home path), whole.

1. The sentence "the IS functions take one argument and return
   a boolean for any value" means the seven of this set whose
   result is a test of the value's kind: `ISBLANK`, `ISTEXT`,
   `ISNONTEXT`, `ISERROR`, `ISERR`, `ISNA`, `ISLOGICAL`. The
   note's "nine" is a miscount and is corrected in the code's
   comments. `ISEVEN` and `ISODD` follow the note: the
   argument's error is returned, a text that is not a number is
   `#VALUE!`, and a boolean is `#VALUE!` as a named choice.
2. `AVERAGEIFS` follows the spec: the criteria reader of
   `SUMIFS`, with no rule of its own for an empty criteria cell.
   P3 holds a case for it and part 4's set holds one.
3. `SUBTOTAL` 2 and 102 are not changed in P1. The note's
   finding stands as a finding: an error cell in the area is
   their result today, and Excel's `COUNT` skips errors. P3's
   workbook holds a case for `SUBTOTAL` 2, 3, 102 and 103 over
   an area with an error cell. A fix, if the reference run
   shows one is due, is its own commit in P3 with the corpus
   counts compared before and after.
4. "No document sentence" means the README, the CHANGELOG,
   `docs/` and the manifest's description. The "52" in `lib.rs`
   and in the manifest stays until part 4. The rule text in
   each module's own documentation is written in P1, as the 52
   have it.
5. The acceptance line on the 39 workbooks compares counts. The
   survey's output gains lines for the 29, each zero on the
   corpus, and is not compared byte for byte.
6. The note's unread choices stand as named choices, each with
   a P3 case: `ISBLANK` of a function's empty value, `N` of an
   area of more than one cell, `COUNT` and `PRODUCT` with a
   missing argument, `MODE`'s equality, the order of
   `PERCENTILE`'s and `QUARTILE`'s errors, `ISEVEN` at or above
   2^53, `COUNTBLANK` and the empty text. None is settled by
   P1's tests; a test states the choice, it does not prove it.
7. The code placement, the shared `pairs` helper with `SLOPE`'s
   tests unchanged, the two new modules and the unchanged graph
   are as the note has them.
8. The word: code P1 as the note and this ruling have it. Then
   ONE dry run of the phase driver (the tests on both targets,
   the gate, the count comparison of item 5 over the 39), a
   stop report, and planning's reading before the logged run.
