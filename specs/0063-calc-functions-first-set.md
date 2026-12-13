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
| P2 | areas, calls, logic and arithmetic | DONE 2026-12-13 (doc 3da4494, code 0528acc, record 283cfba local; rulings D to G; one correction owed in P3) |
| P3 | aggregates and criteria | DONE 2026-12-13 (doc eab4cf7, code 36d1fac + 5aa3fe6 + f3051e1, record 1f2b4f8 local; rulings H to K) |
| P4 | lookup, the comparison, the size | briefed 2026-12-13 (ruling L) |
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

## Planning ruling E: P2's first dry run and the second (2026-12-13)

The first dry run (log 07dfd0e1..., driver dcb7b39f..., code
0528acc) ended 101 as expected, 1 not, 0 FINDING, exit 1. The one
"no" is the driver's constant for pushed main: a full hash typed by
hand, right in its first seven characters alone. Planning read the
doc commit 3da4494 (two blobs equal the brief), the code commit's
three source files in full, and the log.

1. The fix is named: that constant becomes the hash `git
   rev-parse` prints for 3c6dc15, and nothing else in the driver
   changes. A second dry run follows, then the stop report.
2. The code commit's message says 16 function tests and the log
   counts 15. The message stays; the record states it.
3. The code is accepted as read. No defect found. The rules the
   implementing session chose (its twelve points) are accepted as
   the module documents state them; those Excel has not been seen
   to follow join part 6's Excel check with the functions of
   decision 2.
4. For P3: an area read cell by cell over a whole column is
   1048576 reads, and over a whole sheet far more. Before any
   aggregate, the caller's trait gains a way to bound an area to
   the cells in use (with a default that keeps today's behaviour),
   and `AND` uses it too.
5. For P4, when the tool changes: the two lists of refusal classes
   become one, and a refused call's name is printed only when it
   is one of the 52.

## Planning ruling F: P2's second dry run and the word (2026-12-13)

Planning read the driver 726415e3... as a diff against the first
(the one constant) and the second dry log bb604f8a... (1704 lines;
102 as-expected, 0 not, 0 FINDING, STOP 0, exit 0, nine gate PASS,
0 home paths, ASCII alone); the comparison's output equals part
2's; the tree clean at 0528acc.

1. The word: one logged run with the driver unchanged, the
   independent check, the record commit local, STOP.
2. The record holds both dry logs and drivers, and its README
   states ruling E 2 and lists the rules of ruling E 3.

## Planning verification: P2 (2026-12-13)

The record commit 283cfba (parent 0528acc) adds nine files under
records/logs/m11p3-p2/ and nothing else. Each blob's sha256 equals
the reported one, and the committed run.log equals the logged
run's file. run.log 72165c9b...: 1704 lines, 102 as-expected, 0
not, 0 FINDING, STOP 0, exit 0, nine gate PASS. The nine files
hold no home path and no non-ASCII byte. Planning's privacy scan
of 0528acc..HEAD: 1 commit, 3476 blobs, 0 findings. The
independent check answered partly, yes and partly, with no
privacy concern and one finding (ruling G 1).

| Figure | Value |
| --- | --- |
| emend-calc tests, each target | 79 |
| part 2's comparison against its record | the same bytes |
| the parser's proof against its record | the same bytes |
| core budget | 456360 |
| parser, section bytes | 24052 |
| evaluator, section bytes (part 2: 60882) | 80586 |
| parser and evaluator together | 104638 |

P2 is DONE, with the correction of ruling G 1 owed in P3's first
code commit.

## Planning ruling G: the check's points on P2 (2026-12-13)

1. FINDING, confirmed. `ROUND` returns the number unchanged when
   exactly 15 significant digits are kept, so the rounding to 15
   digits its document states is skipped: `ROUND(0.1+0.2,15)`
   gives the double above 0.3. Planning read the function and did
   not see it (ruling E 3 said no defect). The code is corrected
   to match the document: at exactly 15 the result is the
   15-digit decimal with the number's sign. A test pins it. This
   goes in P3's first code commit, before any other change, as
   its own commit.
2. The module document of `ROUND` gains the `#NUM!` it gives on
   overflow, and `sub_area`'s gains its answer for no rows or
   columns. Same commit as point 1.
3. A refused cell is now found when its value is used, where part
   2 found it when the reference was reached. This is accepted:
   lazy branches need it. Part 2's comparison is unchanged by it.
4. `Refusal` lost `Copy` and gained the call's name. Accepted;
   the crate is not published yet.
5. `IFERROR` gives its alternative as it is, an area included,
   and its kept value as one value. Accepted, and the module
   document says so from the commit of point 1.
6. A check writes its working files inside its own directory.

## Planning ruling H: P3's brief (2026-12-13)

1. The doc commit holds this spec and ROADMAP as planning supplies
   them (rule GN), and nothing else.
2. First code commit: ruling G 1, 2 and 5 alone.
3. Second code commit, in `crates/emend-calc` alone: the bound of
   ruling E 4, the nine aggregates and the five by criteria of
   "Aggregates (P3)". No tool changes; part 2's comparison is run
   unchanged and compared with the record's.
4. The bound: the caller's trait gains a method, with a default,
   that gives for a sheet the last row and column in use. Every
   loop over an area stops there. With the default (not known) a
   loop over more than a stated number of cells is refused with a
   counted key of its own; it never reads a million empty cells
   one by one. The stated number is in the module document.
5. Memory: an aggregate reads its area in one pass and keeps no
   copy, but for `LARGE` and `RANK`, which may keep the numbers,
   and `SUMPRODUCT`, which reads its areas side by side. The
   criteria functions read the criteria areas and the sum area
   side by side.
6. Rules to state in the module documents and list in the stop
   report where Excel's behaviour is not certain to the
   implementing session: what each aggregate does with a text or
   a boolean written as an argument against one read from an
   area; an empty argument; `AVERAGE`, `MIN`, `MAX` and `LARGE`
   over no number; `RANK`'s order argument and ties, and a number
   not in the list; `SUBTOTAL`'s function numbers outside the
   set, and its skipping of cells that hold a `SUBTOTAL` (the
   evaluator cannot see a cell's formula: a stated limit unless
   the caller is asked, propose which); `SUMPRODUCT` over areas
   of unequal shape, and over texts; a criterion's comparison of
   numbers against texts that look like numbers, the empty
   criterion, `=` and `<>` alone, and criteria and sum areas of
   unequal shape (Excel takes the sum area's corner).
7. The driver prints what P2's printed, with the per-module test
   counts, the evaluator's section bytes beside 80586, and the
   refusal keys.
8. Order as ruling D 8. A typed hash is never trusted: every hash
   in a driver is pasted from a command's output.

## Planning ruling I: P3's first dry run and two corrections (2026-12-13)

The first dry run (log 04657187..., driver 88c8beb0..., code
36d1fac and 5aa3fe6) ended 110 as expected, 0 not, 0 FINDING, exit
0. Planning read the doc commit eab4cf7 (two blobs equal the
brief), the first code commit's diff, the two new modules in full
and the other files' diffs, with the limits worked at their
boundaries (the extent, `LARGE`'s k, `SUBTOTAL`'s numbers, the
count past the cells in use). Two points need a change before the
logged run, so the word is not given yet.

1. FINDING by planning: arguments read as arrays. Excel reads
   every argument of `SUMPRODUCT`, and the first of `LARGE`, as an
   array: `SUMPRODUCT((A1:A3>0)*B1:B3)` multiplies cell by cell.
   The evaluator has no array arithmetic, so an operator on an
   area inside such an argument takes one cell by implicit
   intersection when the own cell is known, and a wrong number
   comes back with no refusal. With the own cell not known the
   formula is refused as `area`, which is why no test or run
   shows it. The correction: an argument in one of those places
   that is anything but a reference, references joined by the
   range operator, a literal, or one of those in parentheses is
   refused when the call is reached, with a counted key of its
   own, `array_argument`. Tests pin it with the own cell known
   and not known. P4 applies the same rule to the array places
   of its lookup functions.
2. A number criterion against a text cell. As planning knows
   Excel, `=` and `<>` with a number take a text cell that reads
   as that number, but `<`, `<=`, `>` and `>=` take number cells
   alone: a text that reads as 5 is not counted by `">0"`. The
   code and its document follow that, and the rule joins part 6's
   Excel check.
3. Both go in one new code commit. Then a second dry run with the
   driver changed for the new commit, its test counts and the new
   key alone, and the stop report.
4. `SUBTOTAL` over cells that themselves hold a `SUBTOTAL`: the
   caller question, in P4, with a default that keeps today's
   limit. The module document's limit on hidden rows also names
   rows a filter hides, which the plain forms skip in Excel too.
5. The other rules of the stop report are accepted as the module
   documents state them; those marked as the implementing
   session's choice join part 6's Excel check.
6. Noted for P4, no change now: reading a cell clones the sheet's
   name. If the comparison's time shows it, it is ruled on then.

## Planning ruling J: P3's second dry run and the word (2026-12-13)

Planning read the third code commit f3051e1 (parent 5aa3fe6; six
files in `crates/emend-calc`; the check of an array argument on a
stack of its own, the criterion's one changed line, the documents)
and the second dry log e29c8d86... with driver 8f5557dd... (1834
lines; 114 as-expected, 0 not, 0 FINDING, STOP 0, exit 0, nine
gate PASS, 0 home paths, ASCII alone); the comparison's output
equals part 2's; the tree clean at f3051e1.

1. The word: one logged run with the driver unchanged, the
   independent check, the record commit local, STOP.
2. The narrower rule the implementing session proposed (accept an
   array argument that names no reference) is not taken now. If
   P4's comparison counts such refusals, it is ruled on then.
3. The record holds both dry logs and both drivers (the first
   driver as the first dry log prints it, if its file was not
   kept, said so), and its README lists the rules for part 6's
   Excel check, planning's rule of ruling I 2 among them.

## Planning verification: P3 (2026-12-13)

The record commit 1f2b4f8 (parent f3051e1) adds nine files under
records/logs/m11p3-p3/ and nothing else. Each blob's sha256 equals
the reported one, and the committed run.log equals the logged
run's file. run.log ea81da9a...: 1834 lines, 114 as-expected, 0
not, 0 FINDING, STOP 0, exit 0, nine gate PASS. The nine files
hold no home path and no non-ASCII byte. Planning's privacy scan
of f3051e1..HEAD: 1 commit, 3487 blobs, 0 findings. The
independent check answered partly, yes and partly, with no
privacy concern; its open points are ruled in K.

| Figure | Value |
| --- | --- |
| emend-calc tests, each target | 100 |
| functions the evaluator knows | 26 |
| part 2's comparison against its record | the same bytes |
| core budget | 456360 |
| parser, section bytes | 24052 |
| evaluator, section bytes (P2: 80586) | 104222 |
| parser and evaluator together | 128274 |

P3 is DONE. Code: 36d1fac, 5aa3fe6, f3051e1.

## Planning ruling K: the check's points on P3 (2026-12-13)

1. Three document corrections, in P4's first code commit: the
   aggregate document's sentence on an empty value given by a
   function names the aggregates it holds for; the criteria
   document's sentence on error cells excepts `<>`; the count of
   cells past those in use is written in the criteria module
   document.
2. The check of an array argument (ruling I 1) is narrowed, same
   commit. A name and a table reference pass it, so they are
   refused as `name` and `table` when reached, as before. An
   argument that holds no reference, name, table reference or
   call anywhere passes it too (the implementing session's
   proposal), so `-1` and `2*3` are read. Everything else stays
   refused as `array_argument`.
3. The limit on an area with no known cells in use is per area,
   as the module document says. Accepted.
4. The driver's size heading cites the right ruling from P4 on.

## Planning ruling L: P4's brief (2026-12-13)

1. The doc commit holds this spec and ROADMAP as planning supplies
   them (rule GN), and nothing else.
2. First code commit, `crates/emend-calc` alone: ruling K 1 and 2.
3. Second code commit, `crates/emend-calc` alone: `INDEX`,
   `MATCH`, `VLOOKUP`, `ROW`, `ROWS`, `COLUMN`, `OFFSET` as
   "Lookup and the comparison (P4)" says; the caller question for
   a cell that holds a `SUBTOTAL` (ruling I 4), with a default;
   the two lists of refusal classes made one (ruling E 5). The
   array places of the lookup functions (`MATCH`'s second
   argument, `INDEX`'s first, `VLOOKUP`'s second) follow the rule
   of rulings I 1 and K 2. `ROW` and `COLUMN` with no argument
   need the own cell and are refused without it.
4. Third code commit, `tools/calc-survey` alone: the comparison
   takes the first-set formula cells of P1 beside part 2's cells.
   The caller gives the own cell, the cells in use, and the
   answer on `SUBTOTAL`. The producer reader skips comments
   (ruling C 1). A refused call's name is printed only when it is
   one of the 52.
5. The comparison's output keeps part 2's cells and the first-set
   cells apart, each by producer: read, evaluated, agree (same
   double, 15 digits, text, boolean, error), differ, refused by
   class. Differences and refusals of first-set cells are also
   counted by function (each listed function the cell calls) and
   by workbook id. Part 2's cells are expected to change in the
   three refused areas alone; any other change is a FINDING.
   P1's totals are the check on the cells chosen: 320, 354, 274.
6. A cell is compared with its cached value. `OFFSET` and every
   other function here read cached values of other cells; no
   chain of formulas is evaluated.
7. Hidden and filtered rows stay a stated limit unless the
   comparison shows a difference in a workbook Excel wrote that
   they explain; then it is ruled on.
8. Each difference is reported by class, function and workbook
   id, never by content. A round of diagnosis needs planning's
   word and a named question, as in `specs/0062` P3. The phase
   ends when each difference is fixed or a stated limit; a limit
   that touches a workbook Excel wrote goes to the maintainer.
9. Size: the evaluator's consumer over the consumer that links
   emend with `refs` alone, beside part 2's 84934, with its
   commit.
10. Order as ruling D 8, with ONE dry run after the third commit.
