# 0063: Milestone 11 part 3, functions, first set

Status: APPROVED 2026-12-13 (the maintainer, in the planning
session: decisions 1 and 2 A). Follows
`specs/0062-calc-values-and-operators.md`.

Part 3 makes `emend-calc` evaluate function calls: the machinery
every function stands on (areas, arguments, lazy branches) and the
first set of functions (logic, arithmetic, aggregates, lookup). It
compares the results with cached values, reported by the
workbook's producer.

## A correction first

`ROADMAP.md` and `specs/0061` say the corpus uses 53 listed
functions. The survey they cite
(`records/logs/m10p1-p2/survey.txt`) holds 52 `function.` totals
that name a function; the two other lines are `function.other` and
`function.prefixed`. The count is 52. Decision 1 of Milestone 11
("all 53") means those 52. Planning corrects the ROADMAP's figure
in this part's doc commit.

## Goal

1. Count, per listed function, the formula cells that call it, by
   the workbook's producer, so each function's evidence is known
   before it is written.
2. Give the evaluator areas, function calls and Excel's argument
   rules.
3. Implement the first set, 33 functions.
4. Evaluate each formula cell whose functions are all in the first
   set, from its precedents' cached values, and compare.

Part 3 follows no defined name and no table reference (part 5),
and writes nothing to a workbook.

## The first set

- Logic and information: `IF`, `IFERROR`, `AND`, `NOT`, `TRUE`,
  `FALSE`, `NA`, `ISNUMBER`, `CHOOSE`.
- Arithmetic: `ABS`, `MOD`, `ROUND`.
- Aggregates: `SUM`, `AVERAGE`, `MIN`, `MAX`, `COUNTA`, `LARGE`,
  `RANK`, `SUBTOTAL`, `SUMPRODUCT`.
- Aggregates by criteria: `SUMIF`, `SUMIFS`, `COUNTIF`, `COUNTIFS`,
  `AVERAGEIF`.
- Lookup and reference: `INDEX`, `MATCH`, `VLOOKUP`, `ROW`, `ROWS`,
  `COLUMN`, `OFFSET`.

Part 4 takes the other 19: `DATE`, `DATEVALUE`, `DAY`, `EDATE`,
`EOMONTH`, `MONTH`, `NETWORKDAYS`, `TODAY`, `WEEKDAY`, `YEAR`,
`LEFT`, `LEN`, `LOWER`, `TEXT`, `TRIM`, `UPPER`, `VALUE`, `PMT`,
`SLOPE`.

## Decisions (the maintainer, 2026-12-13: 1 A, 2 A)

Option A of each was chosen.

1. The split between parts 3 and 4.
   - A (recommended): the 33 and the 19 as listed above.
   - B: another split, which the maintainer names.
2. A function that no formula in a workbook Excel wrote calls. P1
   counts how many of the 52 that is.
   - A (recommended): it is implemented from the standard's text
     and Excel's published behaviour, tested by unit tests, and
     listed in the record and the documents as not yet proven
     against Excel. Part 6's Excel check holds a case for each
     such function, and the publish waits on it as decided.
   - B: it is left out of 0.3.0. A formula that calls it keeps
     its cached value and is reported.

## The count by producer (P1)

`tools/calc-survey` alone.

- For each listed function: the formula cells that call it, by
  plan key and by producer (Excel, another application, none
  stated). The same for the formula cells whose functions are all
  in the first set.
- The producer match is made exact (`specs/0062` ruling O 2): the
  element's exact local name, with or without attributes. The
  producer counts are compared with part 2's: 17, 17 and 5.
- The CHANGELOG gains the sentence of `specs/0062` ruling S.
- The log prints ids, keys, counts and listed function names only.

## Areas and calls (P2)

- A value may be an area: a rectangle of cells on one sheet, read
  through the caller's trait cell by cell, or an array held in
  memory. An area is never copied whole when a function reads it
  cell by cell.
- An area where one value is needed takes the cell on the
  formula's own row or column (implicit intersection), and is
  `#VALUE!` when there is none. The caller gives the formula's
  own cell. This takes up the three areas part 2 refused.
- The range operator between two references is evaluated. The
  union and intersection operators stay refused.
- A call names a function in the set or is refused under its own
  counted class, with the function's name kept for the count. An
  argument count outside the function's limits is refused under
  another.
- `IF`, `IFERROR` and `CHOOSE` evaluate only the branch they take.
- Functions of P2: the nine of logic and information and the
  three of arithmetic.
- The depth limit of the parser bounds a call's nesting. The
  evaluator still does not recurse on the machine stack.
- Tests on both targets: each function, each argument rule, each
  refusal class, implicit intersection on a row and on a column.

## Aggregates (P3)

The nine aggregates and the five by criteria.

- An aggregate over an area skips texts, booleans and empty cells
  as Excel does, and takes them when they are written as
  arguments. An error in the area is the result.
- `SUBTOTAL` takes the function numbers 1 to 11 and 101 to 111.
  Hidden rows are not known to the evaluator in this part: the
  100s behave as their plain forms, and that is a stated limit.
- A criterion is a number, a text with a comparison operator, or
  a text with the wildcards `*`, `?` and `~`, case ignored.
- A sum is a plain left-to-right sum of doubles. If the comparison
  shows Excel sums otherwise, the finding is ruled on.
- Tests on both targets, as P2.

## Lookup and the comparison (P4)

The seven lookup and reference functions, then the comparison.

- `MATCH` and `VLOOKUP` take the three match types; the
  approximate forms use Excel's binary search, so an unsorted
  column gives what Excel gives.
- `INDEX` and `OFFSET` give a reference, so `SUM(INDEX(...):A9)`
  and `ROW(OFFSET(...))` work. `OFFSET` is volatile in Excel;
  here it is a plain function of its cells.
- `calc-survey --compare` takes the formula cells whose functions
  are all in the first set and that hold no name and no table
  reference, beside part 2's. It reports by producer
  (`specs/0062` ruling N 3).
- A difference is recorded by class, by function and by workbook
  id, its cause found, and the phase ends when each is fixed or a
  stated limit (the rule of `specs/0062` decision 3).
- Size: the delta of the evaluator's consumer over the consumer
  that links emend with `refs` alone, beside part 2's 84934.

## Acceptance

- P1: the counts printed; the producer counts 17, 17 and 5; the
  gate's nine PASS.
- P2 and P3: the tests pass on both targets; the gate passes;
  `emend-calc` depends on emend alone and holds no `unsafe`; part
  2's comparison is unchanged in its counts but for the three
  areas.
- P4: every difference fixed or a stated limit; the table by
  producer in the record; the size with its commit.

## How each phase runs

As `specs/0062`: a doc commit (rule GN), the code, ONE dry run, a
stop report, planning's reading, planning's word, one logged run,
the independent check, the record commit local, STOP. The
close-out pushes main with no tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the count by producer and function | DONE 2026-12-13 (doc 604755f, code e6ccf42, record 20a1a94 local; rulings A to C) |
| P2 | areas, calls, logic and arithmetic | briefed 2026-12-13 (ruling D) |
| P3 | aggregates and criteria | not started |
| P4 | lookup, the comparison, the size | not started |
| Close | the close-out push | not started |

## Out of scope

Dates, text and the other 19 functions (part 4). Names, table
references, shared members, the dependency graph and written
cached values (part 5). Array formulas and references into other
workbooks keep their cached values. Any change to the core.

## Planning ruling A: P1's first dry run and the second (2026-12-13)

The first dry run (log 0cb690e8..., driver a881be77..., code
e6ccf42) ended 110 as expected, 1 not, 0 FINDING, exit 1. The one
"no" is the driver's pattern for an allowed key, whose first part
takes no digit and so refuses the fixed key
`functions_called_outside_the_52`. Planning counted functions.txt
(41e3d00c...) under its own pattern: 0 lines outside the form. The
comparison's output equals part 2's byte for byte, and the producer
totals are 17, 17 and 5 under the exact match.

1. The fix is named: the pattern's first part takes digits after
   its first letter, and the control of allowed lines gains that
   key. Nothing else in the driver changes.
2. A second dry run follows, then the stop report. The first dry
   log and driver are kept for the record.
3. The new mode, `calc-survey --functions`, and its keys are
   accepted. The tool holds the 33 and the 19 as two fixed lists,
   which is how the count of 52 is checked against the spec.
4. The implementing session amended its first code commit before
   the run and before any report. Nothing was lost by it here.
   From now on a fault found in a commit is fixed by a new commit,
   so the record shows it.

## Planning ruling B: P1's second dry run and the word (2026-12-13)

Planning read: the driver fdb3f025... as a diff against the first
(the pattern and its control alone) and its new section against
part 2 P3's driver; the second dry log 4a6302a8... (1626 lines; 111
as-expected, 0 not, 0 FINDING, STOP 0, exit 0, nine gate PASS, 0
home paths, ASCII alone); the tree clean at e6ccf42.

1. The word: one logged run with the driver unchanged, the
   independent check, the record commit local, STOP.
2. The record holds both dry logs and drivers, the logged run's
   log and outputs, and a record file with: the count of the 52 by
   producer (called and not called), the listed functions that
   cells of workbooks Excel wrote call, with their cell counts, the
   28 they do not call, named, split into the first set's 18 and
   part 4's 10, the 11 no formula cell calls, named, and the
   first-set formula cells by producer and plan key.

## Planning verification: P1 (2026-12-13)

The record commit 20a1a94 (parent e6ccf42) adds twelve files under
records/logs/m11p3-p1/ and nothing else. Each blob's sha256 equals
the reported one, and the committed run.log equals the logged
run's file. run.log 9a214167...: 1626 lines, 111 as-expected, 0
not, 0 FINDING, STOP 0, exit 0, nine gate PASS. The twelve files
hold no home path (one line of the check quotes its own search
pattern) and no non-ASCII byte. Planning's privacy scan of
e6ccf42..HEAD: 1 commit, 3465 blobs, 0 findings. The independent
check answered yes, yes and partly, with no privacy concern.

| Figure | Value |
| --- | --- |
| listed functions the corpus uses | 52 |
| called by a formula cell | 41 |
| called by a cell of a workbook Excel wrote | 24 |
| of the first set's 33 | 15 |
| of part 4's 19 | 9 |
| not called by any cell of a workbook Excel wrote | 28 |
| first-set formula cells in workbooks Excel wrote | 320 |
| in workbooks of another application | 354 |
| in workbooks that state no producer | 274 |
| producers under the exact match | 17, 17, 5 |

Under decision 2 the 28 are implemented and marked as not yet
proven against Excel. The first set's 18: `NOT`, `TRUE`, `FALSE`,
`ABS`, `MOD`, `ROUND`, `AVERAGE`, `MIN`, `MAX`, `COUNTA`, `LARGE`,
`RANK`, `SUMPRODUCT`, `COUNTIF`, `COUNTIFS`, `AVERAGEIF`, `ROWS`,
`OFFSET`. Part 4's 10: `DATEVALUE`, `EDATE`, `EOMONTH`,
`NETWORKDAYS`, `LEFT`, `LEN`, `TRIM`, `UPPER`, `PMT`, `SLOPE`. Part
6's Excel check holds a case for each. P1 is DONE.

## Planning ruling C: two notes on the tool (2026-12-13)

1. The producer reader's document says a comment is passed over,
   but an `Application` tag written inside a comment would match.
   No corpus workbook is affected: the comparison's output is
   unchanged. The code skips comments and a test pins it, in the
   tool's change of P4.
2. The test fixture made visible inside the tool's crate is
   accepted.

## Planning ruling D: P2's brief (2026-12-13)

1. The doc commit holds this spec and ROADMAP as planning supplies
   them (rule GN), and nothing else.
2. The code is in `crates/emend-calc` alone: areas, calls and the
   twelve functions of "Areas and calls (P2)". No tool changes;
   part 2's comparison is run unchanged by the driver and its
   output is compared with the record's.
3. The caller's trait grows so the evaluator can know the
   formula's own cell (for implicit intersection). The existing
   method keeps its meaning. Every addition has a default or is
   made so that part 2's caller in `calc-survey` compiles
   unchanged; if it cannot, stop and say so.
4. Part 2's comparison changes in the three refused areas alone,
   if at all: with implicit intersection they evaluate. Since no
   tool changes in P2 the caller gives no own cell and they stay
   refused, so the output must equal the record's byte for byte.
   P4 gives the own cell.
5. Each function's rules come from the standard's text and Excel's
   published behaviour. Where either is not certain to the
   implementing session, the rule chosen is written in the module
   documents and listed in the stop report, as in part 2.
6. Refusals are counted keys: a function outside the set (the
   name is kept beside the class, for counting by the tool), an
   argument count outside the function's limits, the union and
   intersection operators, a name, a table reference, an array
   constant, a refused cell. An area where one value is needed is
   no longer a refusal when the own cell is known.
7. The driver prints what part 2 P2's printed, the per-module
   test counts, part 2's comparison compared with the record's,
   the parser's proof, the core's budget, and the evaluator's
   section bytes beside 60882.
8. Order: the doc commit, the code, ONE dry run, a stop report,
   planning's word, one logged run, the check, the record commit
   local, STOP. A fault found in a commit is fixed by a new
   commit.
