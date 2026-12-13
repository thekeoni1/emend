# 0063: Milestone 11 part 3, functions, first set

Status: DONE and PUSHED 2026-12-13 (main at 30b779d, no tag).
APPROVED 2026-12-13 (the maintainer, in the planning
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
| P4 | lookup, the comparison, the size | DONE 2026-12-13 (doc 3421e2d, code b9562f9 to 609bab5 (eight commits), record 72438ff local; rulings L to S) |
| Close | the close-out push | DONE and PUSHED 2026-12-13 (main at 30b779d, 23 commits, no tag; record 7808221 local) |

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

## Planning ruling M: P4's first dry run and a round of diagnosis (2026-12-13)

The first dry run (log 447f6d4b..., driver b86f7f51..., code
b9562f9, c383d81, 1b68a62) ended 132 as expected, 0 not, 0
FINDING, exit 0. Planning read the doc commit 3421e2d (two blobs
equal the brief), the lookup module in full with its limits
worked at their boundaries (`INDEX`'s row and column at 0, the
size and one past it; `VLOOKUP`'s column the same; `OFFSET`'s
height at -1, 0 and 1; the binary search over equal values and at
both ends), the tool's diff, and compare.txt (939b489f..., 0
lines outside the form). No defect found in what was read.

The comparison, first-set cells: workbooks Excel wrote 320 read,
320 agree, 0 differ, 0 refused. Another application's: 354 read,
304 agree, 46 differ, 4 refused. No producer stated: 274 read,
183 agree, 91 differ. Part 2's cells: the three areas of one
workbook Excel wrote now evaluate, and each gives an error where
the cached value is a text.

1. The rules of the stop report are accepted as the module
   documents state them, `ROWS`'s array place among them. The
   four `LARGE` cells over an array constant stay refused as
   `array`.
2. No word for the logged run yet. One round of diagnosis, in a
   new commit to the tool alone, with these named questions. Each
   answer is a counted key; nothing of a cell's content is
   printed.
   a. The three part-2 cells in the workbook Excel wrote: which
      error is computed; the area's shape (one column, one row,
      a block); whether the own row or column is inside it;
      whether the reference names a sheet; whether the cell or
      its formula is marked in the part as an array or with cell
      metadata; whether the cached text equals the value of a
      cell of the area, and if so whether that cell is in the own
      row, the own column, or neither.
   b. Every number difference, both sets: does the computed
      value, rounded to the count of digits the cached value is
      written with, equal the cached value?
   c. The 40 boolean against number differences: is the cached
      number 1 where TRUE is computed and 0 where FALSE is?
   d. Each first-set number difference as one counted key that
      joins its functions, its gap band and the answer to b.
   e. The `COUNTIF` difference: the criterion's kind and
      operator; the count of cells in its area by kind (number,
      text that reads as a number, other text, boolean, empty,
      error); computed less cached.
   f. The `SUBTOTAL` difference: the function number's set (1 to
      11 or 101 to 111); the count of the area's rows the part
      marks hidden; whether the sheet has a filter; the count of
      the area's cells that hold a `SUBTOTAL`.
3. Then a second dry run and a stop report with those keys in
   full. Planning rules on each difference from them.

## Planning ruling N: the diagnosis and what follows (2026-12-13)

The second dry run (log 31ea87c4..., driver b4857f03..., tool
commit 789bfda) ended 138 as expected, 0 not, 0 FINDING, exit 0.
compare.txt (1eb1add2...) without its diagnosis lines equals the
first dry run's. Planning read the diagnosis lines from the file.

1. Cached values written with fewer digits. 91 first-set number
   differences (88 in one workbook, three more in three others,
   none stating a producer) and 4 of part 2's are equal to the
   computed value once it is rounded to the digits the cached
   value is written with. The writer kept fewer digits than a
   double holds. A stated limit with its cause; the four are the
   differences `specs/0062` left with no cause.
2. Booleans written as numbers. One workbook of another
   application caches 1 and 0 where `TRUE` and `FALSE` are
   computed (40 cells), and its `COUNTIF` of the value TRUE over
   those cells counts none of the cached numbers (1 cell). A
   stated limit with its cause.
3. Last digits. Four `SUM` cells in two workbooks of another
   application differ below 1e-12 and not by the digits written.
   The class of `specs/0062`'s fourteen: a stated limit.
4. `SUBTOTAL` and a filter. One cell of another application's
   workbook sums an area with a row the part marks hidden, on a
   sheet with a filter. This is fixed, not left: the caller is
   asked a row's state (shown, hidden by a filter, hidden by
   hand; the default is shown). Function numbers 1 to 11 skip
   rows a filter hides; 101 to 111 skip those and rows hidden by
   hand. The tool answers "by a filter" for a hidden row inside
   the sheet's filter range and "by hand" for any other hidden
   row. The cell is expected to agree after it. The spec's limit
   on hidden rows is replaced by this rule.
5. The three cells of the workbook Excel wrote are not ruled yet.
   A reference to a block on another sheet gives `#VALUE!` by
   implicit intersection, and Excel cached the text of a cell of
   the block. One more named question: is that cell the block's
   top-left cell; is the block exactly a merged range of its
   sheet; are the block's other cells empty?
6. Two new commits (the evaluator's, then the tool's with the
   question of point 5), a third dry run, a stop report.

## Planning ruling O: the third dry run (2026-12-13)

The third dry run (log eed0e58c..., driver aa9069a0..., commits
3f12d43 and f7b5c6c) ended 149 as expected, 3 not, 1 FINDING,
exit 1. The `SUBTOTAL` cell of the one workbook agrees now. A
`SUBTOTAL` cell of a second workbook of another application, of
the same shape by the keys (function 9, one hidden row inside the
filter's rows), agreed before and differs now: its cached value
counts the hidden row.

1. The evaluator's rule of ruling N 4 stands. The tool's answer
   is what is in doubt. Named fix: a hidden row is "by a filter"
   only when the sheet's filter holds at least one column
   criterion and the row is inside the filter's rows below its
   first; any other hidden row is "by hand". Two diagnosis keys
   beside it, for each `SUBTOTAL` cell with a hidden row in its
   area: whether the filter holds a criterion, and whether the
   hidden row is the filter's first. If both cells do not agree
   after it, that is reported and ruled as a limit of the tool's
   reading of filters in workbooks Excel did not write; the
   evaluator keeps the caller question.
2. The three cells of the workbook Excel wrote: each block is
   exactly a merged range, the cached text is its top-left cell
   and its other cells are empty. Excel reads a reference to
   exactly a merged range as its top-left cell. Fixed: the caller
   is asked whether an area is exactly a merged range of its
   sheet (default no); where one value is needed such an area
   gives its top-left cell, whatever the own cell. The tool
   answers from the part's merged ranges. The rule joins part 6's
   Excel check.
3. Two new commits (the evaluator's, then the tool's), a fourth
   dry run, a stop report. Expected: part 2's cells in workbooks
   Excel wrote 148 agree, 0 differ, 0 refused; the first set's
   other-application differences 44.

## Planning ruling P: the fourth dry run (2026-12-13)

The fourth dry run (log 95adf530..., driver dcf508e0..., commits
f829249 and 609bab5) stopped in the commit checks after 895
lines, with no summary and exit 1. The comparison did not run.

1. The message of 609bab5 holds a body line that begins with a
   word and a colon. It is not a trailer: the message ends with
   the Co-Authored-By line alone. The message stays as written;
   nothing is amended. The driver's check reads the last
   paragraph of each message and wants the one trailer there.
2. A check that fails must count one "no" and go on. The
   driver's checks that end the shell run in a subshell. A fault
   inherited from the earlier drivers; no earlier run met it.
3. `SUBTOTAL`, by the implementing session's unrecorded build:
   neither workbook's filter holds a criterion, so both hidden
   rows are "by hand", and the first workbook's cell differs
   again while the second's agrees. As ruling O 1 said: no third
   rule. The tool keeps the rule of O 1. The one cell is a
   stated limit: a workbook of another application whose cached
   value leaves out a hidden row that its part does not mark as
   filtered. The evaluator keeps the caller question.
4. A fifth dry run with the driver changed for points 1 and 2
   and the expectation of point 3 (the first set's
   other-application differences 45), then the stop report. The
   figures of the unrecorded build are not cited anywhere.

## Planning ruling Q: the fifth dry run (2026-12-13)

The fifth dry run (log 6526057a..., driver b8b7f939..., tip
609bab5) ended 166 as expected, 1 not, 0 FINDING, exit 1. The one
"no" is the expectation of ruling P 3: the first set's
other-application differences are 46, not 45. The 45 was a figure
the implementing session inferred and planning took into a ruling
from an unrecorded build. The comparison's file (8a0c05ba...)
gives 46: 44 in one workbook and 2 in another, as the second dry
run gave. Both sessions recorded the pattern.

1. The expectation is 46. Nothing else in the driver changes. A
   sixth dry run, then the stop report.
2. The 46 are: 40 booleans written as numbers, the `COUNTIF` over
   them, the `SUBTOTAL` cell of ruling P 3, and four `SUM` cells
   in their last digits. The 91 where no producer is stated are
   all cached values written with fewer digits.

## Planning ruling R: the sixth dry run and the word (2026-12-13)

Planning read the driver 89d4f3f6... as a diff against the fifth
(the expectation and its header comment) and the sixth dry log
912c7edf... (2706 lines; 167 as-expected, 0 not, 0 FINDING, STOP
0, exit 0, nine gate PASS, 0 home paths, ASCII alone). Its
compare.txt equals the fifth's (8a0c05ba...). The tree is clean at
609bab5.

1. The word: one logged run with the driver unchanged, the
   independent check, the record commit local, STOP.
2. The record holds the six dry logs and their drivers, the
   logged run's log and outputs, and a README with: the table by
   producer for both sets; the differences by cause (rulings N 1
   to 3 and P 3), each with its workbook ids and counts; the two
   rules the comparison found and fixed (merged ranges, rows a
   filter hides); the refusals; the size with its commit; the
   rules for part 6's Excel check from this phase; and the
   account of the dry runs, the two slips over the figure 45
   among them. A committed script reproduces the tables from
   compare.txt.
3. The check is given every code commit of this phase and
   rulings K to R.

## Planning verification: P4 (2026-12-13)

The record commit 72438ff (parent 609bab5) adds eighteen files
under records/logs/m11p3-p4/ and nothing else. Each blob's sha256
equals the reported one, and the committed run.log equals the
logged run's file. run.log 547e5ef4...: 2706 lines, 167
as-expected, 0 not, 0 FINDING, STOP 0, exit 0, nine gate PASS.
The eighteen files hold no home path and no non-ASCII byte.
compare.txt (8a0c05ba...) holds no line outside the form, and the
committed script gives the record's tables from it. Planning's
privacy scan of 609bab5..HEAD: 1 commit, 3507 blobs, 0 findings.
The independent check found no defect in the code and no missing
log line; its open points are ruled in S.

Code of P4: b9562f9, c383d81, 1b68a62, 789bfda, 3f12d43, f7b5c6c,
f829249, 609bab5.

| Set | Producer | Read | Agree | Differ | Refused |
| --- | --- | --- | --- | --- | --- |
| first set | Excel | 320 | 320 | 0 | 0 |
| first set | another application | 354 | 304 | 46 | 4 |
| first set | none stated | 274 | 183 | 91 | 0 |
| part 2's cells | Excel | 148 | 148 | 0 | 0 |
| part 2's cells | another application | 260492 | 260478 | 14 | 0 |
| part 2's cells | none stated | 90 | 86 | 4 | 0 |

| Cause (ruling) | First set | Part 2's cells |
| --- | --- | --- |
| cached value written with fewer digits (N 1) | 91 | 4 |
| booleans written as numbers (N 2) | 40 | 0 |
| `COUNTIF` over those booleans (N 2) | 1 | 0 |
| last digits, another application (N 3) | 4 | 14 |
| `SUBTOTAL`, a hidden row not marked filtered (P 3) | 1 | 0 |

No difference and no refusal is in a workbook Excel wrote. The
four refusals are `LARGE` over an array constant.

| Figure | Value |
| --- | --- |
| functions the evaluator knows | 33 |
| emend-calc tests, each target | 112 |
| core budget | 456360 |
| evaluator, section bytes (P3: 104222) | 115962 |
| emend-calc over emend with `refs` (part 2: 84934) | 140014 |

P4 is DONE.

## Planning ruling S: the check's points on P4 (2026-12-13)

1. The merged-range tests gain the two sides not tried (the top
   row and the left column removed), and the tool's comment that
   says the raw part is read for the diagnosis alone is
   corrected. Both in part 4's first code commit.
2. The diagnosis keys of ruling O 1 count calls, not cells, and
   the filter is read from the sheet's first filter element.
   Accepted for a diagnosis tool; the record says so.
3. The "last digits" column of the record's table is what is
   left after the other causes. For part 2's fourteen cells the
   cause rests on `specs/0062` ruling N and the maintainer's
   decision there. Accepted as stated.

## Planning ruling T: the close-out's brief (2026-12-13)

1. The doc commit holds this spec and ROADMAP as planning supplies
   them (rule GN), and nothing else. There is no text commit:
   `emend-calc` is unpublished and no published text speaks of
   it. The CHANGELOG's one sentence of P1 is already in the
   range.
2. The push carries twenty-three commits to main and no tag:
   09fc4d8, 604755f, e6ccf42, 20a1a94, 3da4494, 0528acc, 283cfba,
   eab4cf7, 36d1fac, 5aa3fe6, f3051e1, 1f2b4f8, 3421e2d, b9562f9,
   c383d81, 1b68a62, 789bfda, 3f12d43, f7b5c6c, f829249, 609bab5,
   72438ff and the doc commit.
3. The driver is part 2's close-out driver with its constants and
   range texts changed, the clock-offset step kept, and the
   message check and subshell of ruling P 1 and 2. Every hash in
   it is pasted from a command.
4. Order: the doc commit, ONE pre dry run, a stop report,
   planning's reading, planning's word, the logged pre, the
   maintainer's typed authorisation in the implementing session,
   the push, the post, the independent check, the record commit
   local, STOP.

## Planning ruling U: the close-out's pre dry run (2026-12-13)

The pre dry run (log 4a1722ef..., driver e06135ae..., doc commit
30b779d with its two blobs equal to the brief) ended 205 as
expected, 1 not, 0 FINDING, exit 1. The one "no" is the count of
message lines that hold a home path: 1, in 20a1a94's message,
where the P1 check's answer quotes the search pattern itself in
backticks. Planning read the line from git: the root's name and
no directory after it. No message in the range holds a real path;
the privacy scan of the range is 23 commits, 3571 blobs, 0
findings; every commit's author and committer address is the
host's no-reply one.

1. The check keeps its pattern and its meaning. It gains a
   second count: lines that hold the root's name followed by a
   name (a real path) must be 0. The first count must be exactly
   1, in 20a1a94 alone, and that line must equal the quoted line.
   A control shows a planted real path counts in both.
2. From now on a commit message does not quote a search pattern
   that the range checks look for; the record file may.
3. A second pre dry run with that change alone, then the stop
   report.

## Planning ruling V: the second pre dry run and the word (2026-12-13)

Planning read the driver b92f2320... as a diff against the first
(45 lines, the two home-path counts and their controls) and
against part 2's close-out driver where it speaks of the remote
(it pushes nothing and tags nothing), and the second pre dry log
8e849d8b... (2860 lines; 213 as-expected, 0 not, 0 FINDING, exit
0, 0 lines with a real path, ASCII alone). Planning's own read of
the remote: main at 3c6dc15, the four tags as they were. The tree
is clean at 30b779d.

1. Planning's word for the push of main, 23 commits (3c6dc15 to
   30b779d), no tag, after the logged pre ends with nothing
   unexpected. The maintainer's typed authorisation in the
   implementing session is still needed; this ruling is not it.
2. The push is `main` alone to `origin`, no force, no tags.
3. Then the post with the clock offset before the run reads, the
   independent check, the record commit local, STOP.

## Planning verification: the close-out (2026-12-13)

Read from primaries, not from the report.

- The remote, by planning's own read after the push: main at
  30b779df727e, the four tags as they were (v0.1.0 cf727f70,
  v0.1.1 635aabad, v0.1.2 8bc601f0, v0.2.0 fcc73104).
- The workflow runs of the pushed head, by planning's own read:
  `ci` 49112136422 and `msrv` 49112136337, both completed with
  success.
- The record commit 7808221 holds nine files under
  `records/logs/m11p3-close/` and nothing else. Each blob's hash
  equals the reported one: `pre.log` 7b9ceb3c, `post.log`
  e0935e5f, `dry1-pre.log` 4a1722ef, `dry2-pre.log` 8e849d8b,
  `close.sh` b92f2320, `close-dry1.sh` e06135ae,
  `push-output.txt` 6f200193, `README.md` 0f954222,
  `independent-check-1.md` e4f2fb74.
- `pre.log`: 2860 lines, the driver's hash b92f2320 in its head,
  exit 0. `post.log`: 2040 lines, 195 as expected, 0 not, 0
  FINDING, exit 0; the three clock samples (50.9, 51.6 and 51.3
  seconds) stand before the run reads.
- `push-output.txt`: the pre-push scan of 23 commits, 3571 blobs,
  0 findings, then main 3c6dc15 to 30b779d. No tag, no force.
- The nine files hold no real home path and ASCII alone.
  Planning's privacy scan of 30b779d to 7808221: 1 commit, 3516
  blobs, 0 findings. The record's message ends with the
  Co-Authored-By line alone; its two addresses are the host's
  no-reply one.
- The order, from the two sessions' own records: planning's word
  (ruling V) left at 07:50:38Z, the logged pre began at
  07:50:40Z, the maintainer typed the authorisation in the
  implementing session at 12:52:01Z, and the runs of the pushed
  head were created at 12:55:07Z.

## Planning ruling W: the close-out report's points (2026-12-13)

1. Planning's word came before the logged pre. Ruling V is that
   word and it was sent two seconds before the run began (the
   times above). No finding.
2. Two pre dry runs where ruling T 4 says one: the first failed
   one check, ruling U named the fix, and the second ran with
   that fix alone. That is the rule for a failed run, kept.
   Rulings U and V went by message while the tree had to stay
   clean and are written here now.
3. The steps beyond ruling T 3 (tests on both targets, the
   comparison file against P4's, the core budget, the summary
   line) come with part 2's driver, which T 3 names as the base.
   Accepted.
4. The record's message names the check's file and hash and does
   not repeat its answer. Accepted, and it is the rule from now
   on wherever the answer quotes a searched pattern (ruling U 2).
   The answer stays verbatim in the record file.
5. One word covered the logged pre and the push (ruling V 1).
   No second word was owed after the pre.
6. Three points of the check go to the next close-out driver:
   the home-path check reads the whole log, its last lines too;
   the driver's head comment names the log as well as the
   messages; the repair tests run once.
