# 0062: Milestone 11 part 2, values, operators and the first comparison

Status: APPROVED 2026-12-12 (the maintainer, in the planning
session: decisions 1 to 3 A). Follows
`specs/0061-calc-survey-and-parser.md`.

Part 2 makes `emend-calc` evaluate a formula that calls no
function, and compares the result with the value Excel cached
beside it. The survey of part 1 puts 260730 of the corpus's
263528 formula cells in this part
(`records/calc-survey-2026-12-12-674f51a.md`, `plan.part2`).

## Goal

1. Fix the reference lexer's reading of an error literal (the
   finding of `specs/0061` ruling C 9).
2. Give `emend-calc` its values, its coercion rules, its error
   values and every operator the parser reads.
3. Evaluate each `plan.part2` formula from the cached values of
   the cells it reads, compare the result with the formula's own
   cached value, and count the outcomes.
4. Measure `emend-calc`'s size with a probe of its own.

Part 2 evaluates no function, follows no defined name and no table
reference, and writes nothing to a workbook. Those are parts 3 to
5.

## Decisions (the maintainer, 2026-12-12: 1 A, 2 A, 3 A)

Option A of each was chosen.

1. The rule for comparing a computed number with a cached one.
   - A (recommended): two numbers agree when they are the same
     double, or when both print to the same 15 significant digits.
     The log counts each kind apart. A formula outside both is
     counted as a difference and is a FINDING to explain before
     the phase is done.
   - B: the same double only. Every 15-digit agreement becomes a
     FINDING.
2. Where the lexer fix goes.
   - A (recommended): the first phase of this part. It ships with
     0.3.0. The corpus holds no error literal, so no corpus
     workbook is affected by the published 0.2.0.
   - B: a 0.2.1 release of emend now, with its own close-out and
     publish, before part 2 starts.
3. What a difference does to the phase.
   - A (recommended): a difference is recorded by class and
     workbook id, its cause is found, and the phase ends when each
     difference is either fixed or stated as a limit with its
     count. The maintainer accepts the stated limits at the
     part's close.
   - B: the phase ends only at 0 differences.

## The lexer fix (P1)

`crates/emend`, feature `refs`. The error-literal rule reads `/`,
letters and digits after `#`, so a division written directly
after `#N/A` joins the literal.

- The rule changes to read one of the standard's error values and
  the later ones Excel writes (`#NULL!`, `#DIV/0!`, `#VALUE!`,
  `#REF!`, `#NAME?`, `#NUM!`, `#N/A`, `#GETTING_DATA`, `#SPILL!`,
  `#CALC!`, `#FIELD!`, `#BLOCKED!`, `#CONNECT!`, `#UNKNOWN!`,
  `#BUSY!`), longest match first, case ignored. Any other text
  after `#` is read as before, so no formula that was readable
  becomes unreadable.
- Tests on both targets: each listed value followed by each
  operator and by a function call; a deleted-sheet qualifier
  (`#REF!` before a reference) still read as one.
- Proof that nothing else moved: the reference survey's totals
  equal `records/logs/m10p1-p2/survey.txt`; the parser's corpus
  proof still reads 262987, parses 262987 and prints 262987 back
  equal; the repair tests pass unchanged.
- Size: the core's budget is printed and is still 456360 (the
  lexer is outside the core). The cost of `refs` is printed
  beside its last recorded figure.
- The CHANGELOG gains one line under the unreleased heading.

## Values and operators (P2)

`emend_calc::value` and `emend_calc::eval`, on the tree of
`emend_calc::parser`.

- A value is a number (an `f64`), a text, a boolean, an error
  value, or empty. Dates are numbers; no date rule is needed
  until part 4.
- A cell's value comes through a trait the caller implements. The
  evaluator asks it for a cell by sheet, row and column and gets
  a value back. Part 2's caller answers from cached values. Part
  5's caller answers from the recalculation.
- Operators: `+ - * / ^`, `&`, the six comparisons, unary plus
  and minus, percent. Errors pass through, the left operand's
  first.
- Coercion as Excel's: an empty cell is 0 in arithmetic and the
  empty text in `&`; a boolean is 1 or 0 in arithmetic; a text
  that reads as a number is that number in arithmetic and any
  other text is `#VALUE!`; a comparison never coerces and orders
  numbers before texts before booleans, texts compared with case
  ignored.
- Arithmetic errors: division by zero is `#DIV/0!`; a result that
  is not finite is `#NUM!`.
- A number joined by `&` is printed as Excel's General format
  prints it, to 15 significant digits.
- A cell reference evaluates to its cell's value. An area, a
  whole row or column, and the range, union and intersection
  operators evaluate only where a later part gives them meaning.
  Until then each is refused under a counted class, as are a
  function call, a name, a table reference and an array constant.
- Evaluation is not recursive on the machine stack, as the parser
  is not.
- Tests on both targets: one per operator and operand-kind pair,
  each coercion rule, each error rule, each refusal class.

Known gaps are found by the corpus and ruled on in P3: Excel's
rounding of a sum or difference that is nearly zero, and a text
that reads as a date in arithmetic.

## The comparison (P3)

`calc-survey` gains a mode that, for each `plan.part2` formula
cell, evaluates the formula from its precedents' cached values and
compares the result with the cell's own cached value.

- The log prints ids, counts, booleans and class keys only
  (`specs/0054`, the survey's printing rule). No formula text,
  cell value, sheet name or address is printed.
- Counts, per workbook and in total: formulas read; evaluated;
  refused, by class; agreeing as the same double; agreeing to 15
  digits; agreeing as text, boolean or error; differing, by
  class (number against number, kind against kind, error against
  value).
- The formulas read must equal `plan.part2` (260730). Another
  count is a FINDING and a stop.
- A shared formula's members are part 5's. They are not read
  here.
- Size: a new consumer links `emend-calc` with its evaluator into
  an i686 musl release build, and the log prints its byte delta
  over the consumer that links emend with `refs` alone. No
  ceiling is set in this part. The core's budget is printed and
  unchanged.

## Acceptance

- P1: the listed proofs, the gate's nine PASS lines, 0 FINDING.
- P2: the tests pass on the host and on i686 musl; the gate
  passes; `emend-calc` still depends on emend alone and holds no
  `unsafe`.
- P3: formulas read equal 260730; every difference is fixed or is
  a stated limit with its count (decision 3); the size delta is
  recorded with its commit.

## How each phase runs

As `specs/0061`: a doc commit (rule GN), the code, ONE dry run, a
stop report, planning's reading of the driver, the diff and the
log, planning's word, one logged run, the independent check, the
record commit local, STOP. The close-out pushes main with no tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the lexer's error-literal rule | not started |
| P2 | values, coercion, errors, operators | not started |
| P3 | the corpus comparison and the size probe | not started |
| Close | the close-out push | not started |

## Out of scope

Functions (parts 3 and 4). Names, table references, shared
members, the dependency graph and written cached values (part 5).
Array formulas and references into other workbooks keep their
cached values (Milestone 11's stated limits). Any change to the
core.
