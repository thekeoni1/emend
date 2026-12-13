# 0065: Milestone 11 part 5, recalculation

Status: APPROVED 2026-12-13 (the maintainer, in the planning
session: decisions 1 and 2 A). Follows
`specs/0064-calc-functions-second-set.md`.

Part 5 makes `emend-calc` follow defined names and table
references, order a workbook's formulas by what they read, and
recalculate the formulas an edit affects, writing their cached
values.

## Goal

After part 5 a caller edits cells of an opened workbook, calls one
function of `emend-calc`, and writes the file: each formula the
edited cells feed holds the value `emend-calc` computed, each
formula it could not evaluate keeps its cached value and is
reported, and every zip entry the edit and the recalculation did
not touch is byte-identical to the input.

## The input

From the calculation survey (`records/logs/m11p1-p1/survey.txt`),
over the 39 corpus workbooks:

- 1613 formula cells were planned for part 5: their formulas hold
  a defined name or a table reference. 336 formula texts hold a
  name (443 name spans, none unresolved) and 863 hold a table
  reference (3657 table spans).
- 63 shared-formula masters and 541 members.
- Kept, outside every part: 5 array formulas, 271 cells calling a
  function outside the list, 1 cell reading another workbook.
- The survey planned 70 cells as kept for a volatile function.
  Part 4 implemented `TODAY`, so part 5's survey counts again
  which of them the comparison now reads.

The comparison so far (`records/logs/m11p4-p3/compare.txt`) reads
each formula's precedents from their cached values. Part 5 adds a
second way: precedents taken from `emend-calc`'s own computed
values, in dependency order.

## Decisions (the maintainer, 2026-12-13: 1 A, 2 A)

1. The recalculation flag.
   - A (taken): `fullCalcOnLoad` is set only when an affected
     formula could not be evaluated. A recalculation that
     evaluated everything it reached leaves the flag as it was.
   - B: every recalculation sets it.
   - C: it is never touched.
2. The public calls.
   - A (taken): one call, which recalculates what the edited
     cells feed. A whole-workbook recalculation exists in
     `tools/calc-survey` as the proof and is not in the API.
   - B: both calls are published.

Carried and in force: a formula the crate cannot evaluate keeps
its cached value and is reported (2026-12-08); comparisons are
split by producer and a published agreement sentence cites the
Excel-written figure (2026-12-13); a difference is fixed or a
stated limit, and a limit touching a workbook Excel wrote goes to
the maintainer; a function no Excel-written cell proves is marked
unproven and gets a case in part 6's Excel check.

## Planning's choices (not the maintainer's; may be overruled)

1. Writing a cached value beside a kept formula is a new emend
   capability. It goes behind a new Cargo feature of emend, off by
   default, so the core budget (456360 against the ceiling
   458752) is not touched. Its cost is measured as `numfmt`'s was.
2. A formula in a cycle is not evaluated: it and what it feeds
   keep their cached values and are reported under a new class.
   Iterative calculation is out.
3. A formula that reads a kept formula (array, other function,
   other workbook, refused) reads that cell's cached value when
   the edit does not reach it. When the edit reaches a kept
   formula, that formula is stale, and so is everything it feeds:
   none is written, all are reported, and decision 1 sets the
   flag.
4. A call of `TODAY` in an affected formula takes the caller's
   date (0064 decision 2). With no date given the formula is
   refused and decision 1 applies.
5. The calculation chain part, when the workbook has one, is left
   as it is: the set of formula cells does not change.
6. A shared member's formula is its master's text translated by
   emend's translator (feature `rowcol`), as the comparison tool
   already reads it.

## The survey for part 5 (P1)

`calc-survey` gains a mode that prints, by workbook id and in
total, counts alone:

- Defined names by what their text is: one cell, one area, a
  whole column or row, a union, a constant, a formula holding a
  call, a reference into another workbook, a text the parser
  refuses; by scope (workbook, sheet); and how many a formula
  cell uses.
- Table spans by form: a column, a column range, this row, the
  headers, the totals, the data, all, the table's name alone, a
  form not read; and whether the table is on the formula's sheet.
- The graph over every formula cell: cells, edges, cells with no
  formula precedent, the longest chain, cells in a cycle, cells
  that read a kept formula.
- The 70 once-volatile cells by what the comparison now does
  with them.

No name, table name, column name or formula text is printed.

P1 also carries, from part 4: the driver's head-comment
corrections (0064 rulings O 2 and R 1) and the candidate test of
`choose_today` reading evaluated cells alone (0064 ruling O 3).

## Names and tables (P2)

- The `Cells` trait gains what the evaluator needs to follow a
  name and a table reference; each has a default that refuses, so
  part 4's callers compile unchanged. Classes `name` and `table`
  stay for what is still refused (a name whose text is not read,
  a table form not read).
- A name's text is parsed and evaluated at the calling cell, with
  the scope rule: the sheet's name before the workbook's.
- A table reference gives the area its form names, from the
  table's area, header row and totals row as emend reads them
  (feature `tables`).
- `calc-survey --compare` reads the part 5 cells with precedents
  from cached values and reports by producer, by class and by
  workbook id. Earlier parts' counts are unchanged but for cells
  a stated rule of this part changes.

## The graph and the whole workbook (P3)

- `emend-calc` builds the graph of a workbook: for each formula
  cell the cells it reads, names and tables followed. An area
  counts each formula cell inside it. A formula whose precedents
  cannot be listed (a refused parse, a kept class) is marked.
- The order is topological. A cycle is found and its cells given
  the new class.
- The tool recalculates each whole workbook from its values and
  the graph, precedents taken from computed values, and compares
  every formula cell with its cached value: by producer, the
  counts agree, differ, refused, kept, stale.
- A cell that agreed from cached precedents and differs from
  computed ones is counted apart and its cause found.

## Recalculation after an edit (P4)

- The new emend feature: an edit that sets a formula cell's
  cached value and leaves its formula element as it is, for a
  normal formula, a shared master and a shared member.
- `emend-calc`'s one public call takes the package and the edits
  (cells set to values or to new formulas), records them, finds
  what they feed, evaluates in order, records the cached values,
  and returns a report: cells written, cells kept with each one's
  class, whether the flag was set.
- The harness run: over the corpus, for each workbook a
  generated edit of one input cell that formulas read (chosen by
  a stated rule, its value changed by a stated rule, neither
  printed), recalculated and written. Entries not touched are
  byte-identical; the touched sheet differs only in the edited
  cell and in the value of each written formula cell; the
  workbook part differs only by the flag when decision 1 sets
  it. Each output opens in LibreOffice headless.
- The second proof: LibreOffice recalculates each output on
  load; the values it gives for the written cells are compared
  with `emend-calc`'s, by producer.
- A committed fictional fixture with tests: a chain, a name, a
  table column, a shared member, a cycle, a kept formula
  upstream.
- Size: `emend-calc` over emend with `refs`, beside part 4's
  210898; the new feature's own cost; the core budget unchanged.

## Acceptance

- Every phase: tests pass on both targets; the gate passes;
  `emend-calc` depends on emend alone and holds no `unsafe`; the
  core budget 456360 is unchanged.
- P2 and P3: every difference fixed or a stated limit; the table
  by producer in the record.
- P3: the final list of the 52 functions, each proven or
  unproven.
- P4: the fidelity conditions above hold for every corpus
  output; the sizes with their commit.

## How each phase runs

As `specs/0064`: a doc commit (rule GN), the code, ONE dry run, a
stop report, planning's reading, planning's word, one logged run,
the independent check, the record commit local, STOP. A failed
dry run needs a named fix before another. A fault in a commit is
fixed by a new commit. The close-out pushes main with no tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the survey for part 5; the carried items | not started |
| P2 | names and table references | not started |
| P3 | the graph, cycles, the whole-workbook comparison | not started |
| P4 | recalculation after an edit, cached values written, sizes | not started |
| Close | the close-out push | not started |

## Out of scope

Array formulas, functions outside the 52 and references into
other workbooks keep their cached values. Iterative calculation.
A whole-workbook call in the API. Recalculation after a
structural edit (rows, columns or sheets inserted, removed or
renamed). The Excel check, the documents and the release (part
6). Any change to the core.

## Planning ruling A: P1's brief (2026-12-13)

1. Doc commit (rule GN): this spec, `specs/0064` (rulings Q and
   R, the close-out verification) and ROADMAP, each named with
   its sha256. Parent 4776b9b.
2. The first code commit carries 0064 ruling O 3 (the candidate
   test) with a test. The driver is built from part 4 P3's with
   0064 rulings O 2 and R 1 applied to its head comment.
3. The new mode is `--graph`. Its keys are fixed words, lower
   case with `_`, as the survey's; a form or a name text outside
   the listed kinds goes under one `other` key and is never
   printed. Every count is by workbook id and in total, with a
   summary line that says the parts add up.
4. The graph in P1 is the tool's own, built to count; the
   crate's graph is P3's. A name or a table the tool cannot
   follow marks the cell and is counted, not guessed.
5. `--compare`'s output is unchanged from part 4 P3's but for
   the cells ruling O 3 moves, each named by workbook id. The
   expected figures come from this run's dry run, read by
   planning, not from this brief.
6. No change to `emend-calc` or to emend in P1.
7. One dry run, then the stop report: commits, the driver's and
   the log's sha256, the tallies, the output file's sha256 and
   line count.
