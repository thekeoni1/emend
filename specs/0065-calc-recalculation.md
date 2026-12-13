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
| P1 | the survey for part 5; the carried items | DONE 2026-12-13 (doc 119eca9, code 1096ec7 + 7a83b11, record ac58676 local; rulings A to C) |
| P2 | names and table references | briefed 2026-12-13 (ruling D) |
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

## Planning ruling B: P1's dry run and the word (2026-12-13)

Read: commits 119eca9 (the three hashes as briefed), 1096ec7 (one
code line out, one in, and a test) and 7a83b11 (the tool alone;
nothing under `crates/`); the driver aeb21a7c; the dry log
51fb3e66 (2647 lines, 233/0/0, exit 0, nine PASS, no home path);
graph.txt 83114a68 (542 lines, each of three fields, the seven
add-up lines yes, each sum checked by planning); `precedents`,
`name_kind` and `graph_counts` in graph.rs.

1. The word: ONE logged run of driver aeb21a7c at HEAD 7a83b11.
   Then the independent check and the record commit (local), and
   stop.
2. Choices (a) to (f) of the stop report are accepted as counting
   rules of this survey. None binds the evaluator: P2 and P3 rule
   on names and edges for `emend-calc`.
3. The driver is 861 lines by `wc -l`; the report said 859. The
   README states the count `wc -l` gives.
4. The README records, as findings for P2 and P3 and with ids
   and counts alone:
   - the 234 cells in a cycle and the 4 cycles are in one
     workbook Excel wrote; 216 of them read themselves, most (the
     stop report says) through `ROWS` over the cell's own table,
     whose values `ROWS` does not read;
   - the 81 cells whose name holds a relative reference are in
     two workbooks Excel wrote;
   - the 201 cells that read a kept cell are in two workbooks
     with no stated producer.
5. The record commit's message names the check's file and
   sha256 and quotes no searched pattern.

## Planning verification: P1 (2026-12-13)

Read from primaries, not from the report.

- Record ac58676 (local, parent 7a83b11): 6 files under
  `records/logs/m11p5-p1`. run.log 6afd35de, 2647 lines,
  233/0/0, STOP 0, exit 0, ended 19:40:39Z. graph.txt 83114a68,
  542 lines, the same bytes as the dry run's. The driver
  aeb21a7c, 861 lines. README 285e9581. The check daf4c363.
- ASCII; the trailer is the Co-Authored-By line alone. One line
  of the check quotes the bare home prefix with no name after
  it; accepted as 0064 ruling J 5.
- Privacy scan 4776b9b..ac58676: 4 commits, 3575 blobs, 0
  findings.
- The check: yes, yes, yes; three README mismatches corrected
  before the commit.
- The counts: 168 defined names, 39 used by a formula; 51
  tables, 3657 table spans, each of a form read; 263528 formula
  cells, 31448 edges, 1723 cells with a formula precedent, the
  longest chain 109; 234 cells in a cycle, 82 unfollowed, 277
  kept, 201 reading a kept cell; of the 70 once-volatile cells
  69 agree and 1 is refused.

P1 is DONE.

## Planning ruling C: the check's points on P1 (2026-12-13)

1. Points 1 to 4 (the kept count over read cells alone, a stale
   doc line, an unused parameter, the two lookups that differ
   when a qualifier does not resolve) are fixed in P2's first
   code commit, with a test for 1 and one for 4.
2. Point 5 needs no change.

## Planning ruling D: P2's brief (2026-12-13)

1. Doc commit (rule GN): this spec and ROADMAP. Then ruling C 1
   as the first code commit.
2. `Cells` gains two methods, each with a default that gives
   nothing, so every present caller compiles unchanged:
   - a defined name, asked by its text as written and the sheet
     the calling cell is on: the caller applies the scope rule
     (the sheet's name before the workbook's) and gives the
     name's text, or nothing;
   - a table, asked by name, or with no name for the table that
     holds the calling cell: the caller gives its sheet, its
     area, whether it has a header row and a totals row, and its
     columns' names in order.
3. A name. Its text is parsed and evaluated at the calling cell.
   - It gives a reference where its text is one, so an area
     function, `INDEX`, `ROWS` and the range operator read it as
     they read a written reference.
   - A relative component is read from cell A1: used at row r
     and column c it moves by r-1 rows and c-1 columns, wrapping
     at the grid's edge. [C] for part 6's Excel check; the 81
     corpus cells are its first proof. With the calling cell not
     known it is refused (`name`).
   - A reference in a name's text with no sheet is refused
     (`name`).
   - Names nest to 16 deep; deeper, or a name that reaches
     itself, is refused (`name`).
   - A name the caller does not give is `#NAME?`.
   - A text the parser refuses is refused (`name`).
4. A table reference. The forms: the name alone and the data,
   the headers, the totals, all, one column, a column range, this
   row, and an item with a column or a column range.
   - This row needs the calling cell, on the table's sheet and in
     a data row; else `#VALUE!`.
   - The headers of a table with no header row, and the totals of
     one with no totals row, give `#REF!`.
   - A column the table does not hold gives `#REF!`.
   - A table the caller does not give, and a form not listed, are
     refused (`table`).
   - The corpus holds five of the forms (the survey's counts).
     The others are implemented, tested and marked unproven for
     part 6's Excel check.
5. Each choice in 3 and 4 not fixed here is the implementer's,
   listed in the stop report as a numbered rule with [C] where
   Excel must confirm it.
6. `calc-survey --compare` gains a third set: the cells whose
   formula holds a name or a table reference and whose functions
   are all among the 52. Keys as the second set's with their own
   prefix; by producer, by class, by function and by workbook
   id. The tool gives the names and tables through emend
   (features `metadata` and `tables`).
7. The earlier sets' lines are the same bytes as part 4 P3's.
   The third set's expected figures come from the dry run, read
   by planning. A difference is recorded with its cause found;
   the phase ends when each is fixed or a stated limit.
8. No name, table name, column name, sheet name or formula text
   is printed. No change to emend. `emend-calc` keeps its one
   dependency and holds no `unsafe`.
9. Size: the evaluator's section bytes and `emend-calc` over
   emend with `refs`, beside 186846 and 210898.
10. One dry run, then the stop report.
