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
| P1 | the count by producer and function | briefed 2026-12-13 |
| P2 | areas, calls, logic and arithmetic | not started |
| P3 | aggregates and criteria | not started |
| P4 | lookup, the comparison, the size | not started |
| Close | the close-out push | not started |

## Out of scope

Dates, text and the other 19 functions (part 4). Names, table
references, shared members, the dependency graph and written
cached values (part 5). Array formulas and references into other
workbooks keep their cached values. Any change to the core.
