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
| P2 | names and table references | DONE 2026-12-13 (doc 8d58030, code 344bed7 to ce9c47b, record ab4faff local; rulings D to H) |
| P3 | the graph, cycles, the whole-workbook comparison | DONE 2026-12-13 (doc 572d1c8, code 0bc6195 to 3e122e0, record d135333 local; rulings I to L) |
| P4a | the cached-value feature, the public call, the fixture, sizes | DONE 2026-12-13 (doc 59d6a8c, c49cdf1 and a514de8, code 0be32f5 to 42594ea, record 56117a2 local; rulings M to Q) |
| P4b | the corpus harness run and the LibreOffice proof | DONE 2026-12-13 (docs 7f22523 to 2992b70, code eac782b to a4f466d, record d1a9a3f local; rulings R to Y) |
| Close | the close-out push | DONE and PUSHED 2026-12-14 (docs a0ce3c8, code 38bc04a, record da7796a local; rulings Z to AB) |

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

## Planning ruling E: P2's dry run, word withheld (2026-12-13)

Read from primaries: the four commits (8d58030 with both GN hashes,
344bed7, ffbbc23, a7c4745; trailers clean), the driver 3df0490a (1049
lines), the dry log 8bd855e6 (283/1/1, STOP 0, nine gate PASS, 0 home
paths), the outputs (compare 90a92d35 less its third-set lines is
byte-equal to m11p4-p3's 7fc932cf; graph c8f25d92 less four
volatile.third lines is byte-equal to P1's; criteria 516db263 moves 60
and 96 operands as reported), and eval.rs, names.rs, table.rs and the
tool's caller in full. The report's figures are the log's. The word
for the logged run is withheld for items 1 to 3 below, each a new
commit, never an amend, then one more dry run.

1. DEFECT: a name in an array argument. `call` tests the argument's
   own expression, and a name passes as a reference form (0063 K 2,
   written when a name was refused). A name whose text is a formula
   over an area (a range times 2) given to SUMPRODUCT, MATCH or any
   other array place is now read as one value by implicit
   intersection, where Excel reads an array: a wrong value, not a
   refusal. Fix: in an array place a name is admitted only when its
   text is itself admitted there (a reference form, or no reference
   anywhere), the names in it tested the same way; else the call is
   refused as array_argument. A name the caller does not give stays
   admitted (#NAME?, or a table's data). Tests: a range name passes;
   a name over a range name passes; a formula name over a range is
   refused; a constant name passes.
2. DEFECT: no bound on the work names cause. Depth 16 bounds the
   chain, not the count: a name that names the next one k times, 16
   deep, is read k^16 times, so one small hostile workbook holds
   `evaluate` for hours. Fix: count each name text entered in one
   `evaluate`; past a limit (4096, a constant beside MAX_NAMES) the
   formula is refused as name at the token that reached it. Test: 16
   names, each naming the next twice in a sum, are refused, and the
   test ends at once; a chain inside the limit still gives its value.
3. INDEX and OFFSET in an array place. The 216 refused cells of the
   Excel-written workbook f3a462783621 pass a table column through
   INDEX to MATCH. Both functions give a reference here (lookup.rs),
   so the refusal is ours, not Excel's. Fix: an array place admits a
   call of INDEX or OFFSET whose first argument is a reference form
   that is not a literal (item 1's rule for a name in it). Their other
   arguments are read as before. Tests for MATCH and SUMPRODUCT over
   each, and for a first argument that is not admitted. The third
   set's new counts are findings to report, whatever they are.
4. Small, in item 2's commit: (a) `row - 1` and `column - 1` on a
   calling cell the caller gives as 0 must not overflow; refuse as
   name. (b) `bound` marks only the names on the stack at a back
   edge, so a name on a cycle reached by a cross edge is not marked
   (A names B and C, B and C name D, D names A: C is unmarked).
   Evaluation still ends, since every cycle holds a marked name, but
   the doc's rule ("or when it reaches itself") is not what the code
   does. Make the code do it, with that shape as a test.
5. The 82 date_text_not_read cells are in two Excel-written
   workbooks, so they are not a limit planning may accept (maintainer
   rule: such a limit goes to the maintainer). First, before any code
   for it: report the refused texts' shapes by character class only
   (digit run, letter run that is or is not an English month name,
   each separator, in order) with a count per shape and per workbook
   id, no content. Get them by a throwaway change that is in no
   commit and is restored before anything else; say how. Planning
   then rules the forms to add, or asks the maintainer. Items 1 to 4
   do not wait for this.
6. The driver: the range's file count becomes 16 (your fault as
   stated; the file set was right). It gains the new commits and
   tests; the third set's expected figures come from the new dry
   run's output, not from this one.
7. Accepted as reported: the two PMT differences (other producer,
   last digits) are a stated limit with 0064's cause; ffbbc23's
   message fault stays as recorded; the criteria operand moves; the
   sizes; 16 proven of 52 (information; final at P3).
8. Rules 1 to 18 stand as chosen, with these marks for part 6's
   Excel check: rule 10's "this row of a table on another sheet is
   #VALUE!" is [C]; rule 11 is [C]; new rule 19 [C]: a name with no
   qualifier inside a name's text is asked for the calling cell's
   sheet, not the sheet of the name that holds it; new rule 20 [C]:
   outside an array place, a name whose text applies an operator or a
   function to an area of several cells takes one cell by implicit
   intersection at the calling cell. Rule 6's first half is Excel's
   known behaviour and needs no mark.

Stop report after the dry run: commits, driver and log hashes, the
third set by producer, class and function, and the shapes of item 5
(sent as soon as you have them, ahead of the rest).

## Planning ruling F: the 82 date texts are read (2026-12-13)

The shapes reported (classes only): month name, one or two spaces,
one digit (34 cells, 3084c0591814); one digit, month name, nothing
between (48 cells, f9efcac9808f). No year in any. Both workbooks are
Excel-written, so the cells are fixed, not a limit. This stays inside
0064's decisions: English month names are already read (decision 3),
and the caller gives today's date (decision 2).

1. The date reader reads two more forms: a day of one or two digits,
   then a month name; and a month name, then a day of one or two
   digits. Between the two, any number of spaces, none included, or
   one `-`. The month name is as the reader's other forms take it.
   The year is the year of the date the caller gives as today.
2. With no today given, a text in one of these forms is refused as
   today_not_given. This holds for every caller of the reader,
   criteria included.
3. The digits must be a day of that month in that year (1 to its
   length). Any other number (0, `Feb 30`, a month name with a year)
   stays as it is now: not read, refused as date_text_not_read. [C]
4. One commit of its own, after E's. Tests: each form with 0, 1 and
   2 spaces and with `-`; both orders; the three-letter and the full
   name; 29 February in a leap year and in another; day 0 and day 32
   refused; no today refused as today_not_given; the reader's earlier
   forms unchanged. The doc on the reader and on rule 8 lists the new
   forms. The driver's list of the reader's callers follows any
   change to its signature.
5. Marked [C] for part 6's Excel check: the year is today's; the
   forms with no space and with `-`; item 3.
6. The dry run after E's and this commit reports the 82 cells'
   outcomes by workbook id and class. They are findings whatever
   they are.

Planning's own choice; the maintainer may overrule it.

## Planning ruling G: the word for P2's logged run (2026-12-13)

Read from primaries after rulings E and F: the eight commits
ac58676..ce9c47b (20 files, all under crates/emend-calc and
tools/calc-survey but the two documents; trailers clean), the diff of
the four fix commits line by line, the driver 1f02c0c0 (1097 lines;
no push, tag, stash or elevation; one guarded `rm -r`; 0 home paths)
and the dry log 098347dd (307 as expected, 0 not, 0 FINDING, STOP 0,
nine gate PASS, exit 0, 0 home paths). Outputs: compare f3433348 less
its third-set lines is byte-equal to m11p4-p3's 7fc932cf; graph
c8f25d92; criteria eb36d239 differs from m11p4-p3's by the 60 and 96
operand moves and three zero text.no_today keys. Third set: 1181
read, 1179 agree, 2 differ, 0 refused; Excel-written 997 of 997.

1. The word is given: one logged run with the driver 1f02c0c0 as it
   is, at HEAD ce9c47b, tree clean. Then the independent check, the
   record commit (local), and stop. Nothing is pushed.
2. E 1 to E 4 and F are done as ruled. The fixes read correct:
   the count of texts entered, the checked calling cell, the
   components by Tarjan's method, the name forms found once in
   component order, INDEX and OFFSET by their first argument, the two
   date forms with the year from today.
3. Rules F a to F c stand. F a (a day past the month's longest is
   date_text_not_read whatever today is) joins F 3's [C].
4. The record's README states, for part 6: the [C] rules of your
   list (3, 6 second half, 8, 9, 10, 11, 15, 16), rules 19 and 20,
   F 3, F 5, F b; the unproven table forms; the stated limit (two
   PMT cells, other producer, last digits); the recorded message
   fault of ffbbc23; dry run 1's driver fault and its cause.
5. Sizes are information: evaluator 201946, emend-calc over emend
   with refs 225998; parser, numfmt and the core budget unchanged.
6. The proven table (24 of 52) is information; final at P3.

## Planning verification: P2 (2026-12-13)

Read from primaries, not from the stop reports.

- Commits, all local, on ac58676: doc 8d58030 (both GN hashes
  equal the briefed ones), 344bed7 (ruling C 1), ffbbc23 (names
  and tables), a7c4745 (the third set), 0bdf696 (E 2, E 4),
  be59293 (E 1), a4e1f93 (E 3), ce9c47b (F). 20 files. Each
  message ends with the Co-Authored-By line alone. ffbbc23's body
  holds two wrapped lines that begin as a trailer does: a recorded
  fault, not amended.
- Dry run 1: driver 3df0490a, log 8bd855e6, 283/1/1. The 1 was
  the driver's own file count (17 written by hand, 16 in the
  range). Planning's reading of the diff found E 1 and E 2.
- Dry run 2: driver 1f02c0c0, log 098347dd, 307/0/0.
- Logged run: the same driver at ce9c47b, run.log 66cb74c9, 3364
  lines, 307 as expected, 0 not, 0 FINDING, STOP 0, exit 0, nine
  gate PASS, ended 21:10:05Z.
- Record ab4faff (parent ce9c47b), 10 files under
  `records/logs/m11p5-p2/`: README eb926f9e, run.log 66cb74c9,
  compare f3433348, criteria eb36d239, graph c8f25d92, the two
  drivers, the two dry logs, independent-check-1.md 561a7ac0.
  Home paths 0, non-ASCII 0. The privacy scan over
  ac58676..ab4faff: 9 commits, 3611 blobs, 0 findings.
- The third set: 1181 read, 1179 agree, 2 differ, 0 refused.
  Excel-written 997 of 997 agree. The 2 are PMT cells of the
  other producer (16c3be622455, ae7e17525a35), a stated limit
  with 0064's cause (last digits).
- compare.txt less its third-set lines is byte-equal to
  m11p4-p3's (7fc932cf); graph.txt is P1's plus four zero lines.
- Sizes (i686, information): evaluator 201946, emend-calc over
  emend with refs 225998; parser 24052, numfmt 52528 and the core
  budget 456360 unchanged.
- The check answered yes, yes, no (seven README points, five
  corrected and two answered in the README). Its code points are
  ruled in H.

## Planning ruling H: the check's points on P2 (2026-12-13)

All go in P3's first code commit, each with a test.

1. D1: a range between an area with no sheet and one that names
   a sheet gives #VALUE! today, where Excel gives the range when
   the named sheet is the formula's own. The evaluator does not
   know its own sheet's name, so that case is refused as
   range_operator. A wrong value becomes a refusal.
2. D2: in an array place, an argument of INDEX or OFFSET after
   the first that gives an area of more than one cell is refused
   as array_argument (Excel reads an array there). One cell and a
   value are read as before. The third set's counts are reported
   if any moves.
3. D3: `Names` finds a name by a map, not a scan, and the names of
   one text are asked once each, so resolving is not quadratic in
   the names. A test with MAX_NAMES names ends at once.
4. D4: `table::area` uses checked arithmetic on the caller's
   fields; a table that is no area of the grid is refused as
   table.
5. D5: the month-first form gains its two-space test.
6. D6: no action.

## Planning ruling I: P3's brief (2026-12-13)

1. Doc commit first (rule GN): this spec and ROADMAP.md, each by
   its sha256 as planning's message gives it.
2. First code commit: ruling H 1 to H 5.
3. `emend-calc` gains the graph (a module of its own, no new
   dependency, no `unsafe`, no reading of a workbook: the caller
   gives the formula cells, each with its sheet, row, column and
   parsed formula, and the lookups `Cells` already has for names
   and tables). It gives, for a workbook: each formula cell's
   precedents, an order in which every cell comes after the
   formula cells it reads, and the cells on a cycle. The same
   structure must serve P4, which asks what a set of changed
   cells feeds; P3 need not write that call.
4. What is an edge. A formula reads the cells of each reference,
   name and table reference in its text, names and tables
   followed by P2's rules (a relative name read from A1 at the
   calling cell). An area gives an edge to each formula cell
   inside it. Not edges, since no value is read: the arguments
   of ROW and COLUMN, the argument of ROWS, and the first
   argument of OFFSET. INDEX's first argument is an edge to the
   whole area. A branch not taken still gives its edges (the
   graph is of the text, not of one evaluation).
5. A cell on a cycle is refused under a new class, key `cycle`,
   the sixteenth of `Class::ALL`; a cell that reads itself is a
   cycle of one. Cells that read a cycle's cell are stale (item
   8), not `cycle`.
6. Bounds, each a named constant with a test at both sides: no
   recursion anywhere (a chain of 100000 cells, each reading the
   one before, is ordered); the edges of one workbook are capped,
   and past the cap the build returns an error and no order. The
   build must not be quadratic in formula cells for whole-column
   areas inside the cap: say in the module's doc how an area's
   formula cells are found.
7. The tool gains `--whole`: for each workbook it builds the
   graph and evaluates every formula cell in the order, each
   precedent's value taken from what was computed, a cell that
   holds no formula from the workbook. TODAY is taken as the
   comparison takes it (0064 ruling L 1). A shared member's text
   is its master's, translated (choice 6).
8. Each formula cell gets exactly one outcome, counted by
   producer and by workbook id, and the outcomes add up to the
   survey's 263528:
   - `agree` and `differ`, as the comparison decides them;
   - `refused.<class>`, `cycle` among them;
   - `kept`: a formula the evaluator is not given (array, a
     function outside the 52, another workbook, unparsed, a
     member out of the grid). Its cached value stands for its
     value;
   - `stale`: a formula that reads, at any distance, a cell that
     is refused, on a cycle or stale. It is not evaluated. A
     formula that reads a kept cell is evaluated from the kept
     cell's cached value and is counted in `reads_kept` beside
     its outcome.
   A cell that OFFSET's result reaches and that the order has
   not yet computed is refused as cell_refused and counted in
   `order` beside it.
9. Counted apart: each cell that agreed in P2's comparison (from
   cached precedents) and differs here, with its workbook id,
   its functions and the first precedent that differs. Each is a
   finding with its cause in the stop report. Planning rules
   each: fixed, or a stated limit (one in an Excel-written
   workbook goes to the maintainer).
10. The 234 cells P1 counted in cycles are in an Excel-written
    workbook. Report how many remain on a cycle under item 4's
    edges, and for those that remain which argument makes the
    edge, as a class of form, no content.
11. The final list of the 52 functions: a function is proven
    when a cell of an Excel-written workbook calls it and agrees
    under `--whole`; else unproven. Printed by the tool, each of
    the 52 once.
12. Unchanged and checked by the driver: the comparison's, the
    graph survey's, the criteria count's, the survey's and the
    proof's outputs are byte-equal to P2's record; emend is
    untouched; the core budget is 456360. Sizes of the evaluator
    and of emend-calc over emend with refs are information.
13. Rules you choose where Excel's behaviour is not certain are
    listed in the stop report, [C] where Excel must confirm.
    Corpus content is never printed: ids, counts, keys and the
    52 function names only.
14. ONE dry run, then the stop report: commits, driver and log
    hashes, the table of item 8 by producer, items 9 to 11, the
    sizes. Nothing is pushed.

## Planning ruling J: P3 dry run 1 (2026-12-13)

The word is withheld. One new code commit, then a second dry
run and a stop report. Nothing is amended.

1. H 3's test: your choice (a). The wall-clock bound is removed
   and the test asserts the counts alone (names asked, texts
   entered) at MAX_NAMES. A test that depends on the load of the
   machine is a test defect.
2. Ruling I 4 is planning's fault and is changed. It made 234
   cells of an Excel-written workbook `cycle` and 77 `stale`,
   yet all of them agreed in P2 from cached precedents, so Excel
   computes them. Excel finds a cycle by what an evaluation
   reads, not by the text. New rule:
   - The graph, its edges and its components stay as built. The
     edges remain the answer to "what does a changed cell feed"
     (P4) and the order between components.
   - A component the graph marks as a cycle (two or more cells,
     or a self-reader) is no longer refused outright. Its cells
     are evaluated by what they read: an attempt that reads a
     formula cell of the same component not yet computed is put
     back, not refused, and is tried again after another cell of
     the component is computed. When no cell of the component
     can be computed, those left are `refused.cycle`.
   - A value is only ever computed from computed values (or a
     kept cell's cached value, as before). No cell is given a
     value from a cached precedent.
   - Bound: a named constant caps the attempts of one component
     (state how it grows with the component's size; it must not
     be quadratic in evaluations for a column where each cell
     reads the one above). Past the cap the cells left are
     `refused.cycle` and counted under a key of their own. A
     test at both sides. No recursion.
   - Write it where P4's public call can use the same code, not
     only in the tool.
3. Tests for item 2, each with a value asserted: a cell whose
   INDEX names its own column and picks another cell (computed);
   a column of such cells each reading the one above (computed,
   in any order of the nodes given); a cell that SUMs its own
   column (cycle); two cells that read each other (cycle); IF
   whose branch not taken names the cell itself (computed); a
   component where some cells compute and a true cycle remains
   (those cells `cycle`, their readers stale).
4. `--whole` additions:
   - `cycle.component`: components the graph marks, the cells in
     them, the cells computed by item 2 and the cells left, by
     producer; attempts made, and the most for one component.
   - Rule 3 of your report stays, with one split: a read of a
     formula cell not yet computed outside the component is
     `order`; a read of a cell that is refused or stale is
     counted under a key of its own, not `order`.
   - Every `differ` is accounted for. Beside `changed`, count
     each differ cell as one of: differed in a comparison set;
     in no set. For those in no set give the same
     `precedent.<outcome>` count as for `changed`. A differ cell
     in no set whose precedents all agree exactly is a finding.
5. Item 9's 222 cells: accepted as a stated limit carried
   through (the two stated-limit causes, other producers, 0 in
   Excel-written workbooks), provided dry run 2 shows the same
   counts and item 4's account closes. They join part 6's
   limits list.
6. Item 11 is reprinted after item 2; the proven list is final
   at the logged run, not now.
7. Your rules 1, 2, 4, 5, 7, 8, 10 are accepted. Rule 6 stands.
   Rule 9 is replaced by item 2 and is [C]: "Excel finds a
   cycle by what the evaluation reads" joins part 6's Excel
   check, with one case per test of item 3.
8. Read and accepted without change: 0bc6195 (H 1, H 2, H 4,
   H 5 and H 3's code), graph.rs at 82fd143, whole.rs at
   faef022. The sizes are information; report them again.
9. The outputs of I 12 stay byte-equal. `cycle` stays out of
   the comparison's and the criteria count's keys.

## Planning ruling K: P3 dry run 2, the word (2026-12-13)

Planning's word for ONE logged run at 3e122e0 with driver
4e74b3e0 (m11p5-p3-run.sh), then the independent check, the
record commit (local) and stop. Nothing is pushed.

1. Read from primaries: commit 3e122e0 (six files, trailer
   alone), graph.rs's run and whole.rs in full, dry run 2's log
   009a965b (3420 lines, 322 as expected, 1 not, 1 FINDING, STOP
   0, home paths 0) and whole.txt 21f4c795. Compare f3433348,
   criteria eb36d239 and graph c8f25d92 equal P2's record.
2. The one "no" is the driver's count of changed cells in
   Excel-written workbooks, which read the total lines. The fix
   in 4e74b3e0 (ids alone, with a planted control) is read and
   accepted. The logged run is its first run; if the control or
   that line is not as expected the run is a finding, not a
   reason to run again.
3. Expected at the logged run, from dry run 2's whole.txt: read
   263528; Excel-written 1640 = 1472 same double, 141 text, 25
   error, 2 kept, with 0 differ, 0 refused, 0 stale; cycle
   components 4, cells 234, computed 234, left 0, capped 0;
   differ 372 = 222 set_agree, 148 set_differ, 0 set_other, 2
   no_set; changed 222 (98, 98, 26 by the three ids); stale 30;
   proven 24 of 52. One FINDING line (item 5) is expected and
   does not fail the run.
4. J 1: accepted as built. No counter is added: the map in Names
   is what keeps resolving linear, and the module's doc says so.
   The other wall-clock assert in the same test file (P2's
   fan(16) case) is the same defect. It is not touched now. It
   is removed in P4's first code commit, the test asserting its
   counts alone.
5. The 2 differ cells in no set (15205770ae5c, producer absent):
   accepted as a stated limit under 0063 cause 1 (the cached
   value is written with fewer digits), on your diagnostic. That
   diagnostic is in no record, so the record's README says so in
   those words. P4's first code commit makes it a primary:
   `--whole` counts, for each differ cell, the band of its
   cached value's digits and whether the computed value rounded
   to that many digits equals the cached value.
6. The 222 changed cells: a stated limit carried through (ruling
   J 5 holds; the counts are dry run 1's). The 30 stale cells
   read a TODAY cell refused as today_not_given: as 0064 L 1.
7. Rules a to e of your report are accepted; e is [C]. Rule b
   is stated in the README as a limit: a cell with an edge to a
   refused or stale cell of an earlier component is stale even
   when an evaluation would not read it.
8. The record's README lists for part 6: the [C] rules (3, 6,
   e, with one Excel case per graph test), the limits (items 5,
   6, 7), and the final proven and unproven lists as the logged
   run prints them.
9. The record holds: README, run.log, whole.txt and the other
   outputs, the three drivers, both dry run logs, the
   independent check. Its message names the check's file and
   sha256.

## Planning verification: P3 (2026-12-13)

Read from primaries, not from the stop reports alone.

- Commits, all local: doc 572d1c8 (this spec 55ac3ad4, ROADMAP
  4effc3a4, as briefed), 0bc6195 (H 1 to H 5), 82fd143 (the
  graph), faef022 (`--whole`), 3e122e0 (ruling J), record
  d135333 (parent 3e122e0). Trailers alone, ASCII.
- The record, records/logs/m11p5-p3/, 15 files, each hash as
  reported: README b8635a8f, run.log 8ee4f385 (3428 lines),
  whole.txt 21f4c795 (the same bytes as dry run 2's), the check
  179e4e55. Home paths 0, non-ASCII 0.
- The logged run, once: 324 as expected, 0 not, 1 FINDING (the
  2 cells of K 5), STOP 0, exit 0, the gate's nine PASS. The
  control of K 2 and its line are as expected.
- Byte-equal to P2's record: compare f3433348, criteria
  eb36d239, graph c8f25d92.
- `scripts/privacy.sh --range ab4faff..d135333`: 6 commits,
  3620 blobs, 0 findings, PASS.
- The whole workbook, 263528 formula cells, one outcome each:

| producer | read | agree | differ | kept | refused | stale |
|---|---|---|---|---|---|---|
| Excel-written | 1640 | 1638 | 0 | 2 | 0 | 0 |
| other | 261240 | 260985 | 251 | 4 | 0 | 0 |
| absent | 648 | 225 | 121 | 271 | 1 | 30 |

- The 234 cells P1 counted on cycles (4 components, one
  Excel-written workbook) are all computed and agree; 0 left.
- Differ 372: 222 agreed in a set and differ here (a stated
  limit carried through, K 6), 148 differed in a set, 2 in no
  set (K 5).
- Proven 24 of the 52, unproven 28, as the logged run prints
  them. This list is final for part 5.
- Sizes (i686, information): evaluator 216642, the graph with
  its run 22868, emend-calc over emend with refs 240694 (263562
  with the graph linked). Core budget 456360.
- Planning's choice 2 is now read under ruling J 2: a cell is
  on a cycle when it is left after its component is evaluated
  by what it reads.

P3 is DONE. Nothing is pushed.

## Planning ruling L: the check's points on P3 (2026-12-13)

The check answered partly to all three questions. Its report
points are corrected in the README. Its code points:

1. 1.1, a third wall-clock assert (graph/tests.rs, the whole
   column test, added at 82fd143): the same defect as J 1. It
   goes in P4's first code commit with K 4's, each test
   asserting counts alone. Planning read the graph's tests by
   name only and missed it.
2. 1.2 (the two caps are tested through small caps): accepted.
   The cap is a parameter of the same code.
3. 1.3 (H 4 by bounds and u64): accepted; no sum can overflow.
4. 1.4 (keys beyond the rulings): accepted, each is counted in
   the add-up.
5. 1.5 (the doc of changed.precedent): corrected in P4's first
   code commit. The precedents are in node order.
6. 1.6 (a cell of an unmarked component that reads itself
   through OFFSET): P4's first code commit counts it as a cycle
   cell left, so the two cycle sums agree, with a test.
7. 1.7 (reads_kept beside a stale cell): P4's first code commit
   counts reads_kept for a cell that was evaluated to a value
   or a refusal only.
8. 2.1 and 2.2: accepted. whole.txt is byte-equal to the one
   planning read; proof, survey and functions have their own
   records.

## Planning ruling M: P4's brief (2026-12-13)

1. Doc commit first (rule GN): this spec and ROADMAP.md, each by
   its sha256 as planning's message gives it.
2. First code commit: K 4, K 5 and L 1, L 5, L 6, L 7. No clock
   is read by any test of emend-calc after it.
3. The new emend feature (choice 1), off by default. One edit:
   set a formula cell's cached value (number, text, boolean,
   error) and leave its formula element byte for byte, for a
   normal formula, a shared master and a shared member. A cell
   that holds no formula, an array formula and a data table are
   refused. You name the feature. With it off the core is byte
   for byte what it is and the budget is 456360.
4. `emend-calc`'s one public call (decision 2 A): the package,
   the edits (a cell set to a value or to a new formula), and
   the caller's date or none. It records the edits, builds the
   graph, finds what the edits feed, evaluates through
   `graph::run`, records each computed value with item 3's
   edit, and returns a report: the cells written, the cells
   kept with each one's class, whether the flag was set.
5. What an edit feeds. The readers of an edited cell by the
   graph's edges, at any distance. Besides these, since no edge
   shows what they read, each of these is fed by every edit:
   - a formula that calls OFFSET or TODAY, or holds a range
     operator between operands that are not both written
     references (Excel recalculates the first two on every
     change);
   - a kept formula whose text does not parse.
   A kept formula that parses gives the edges of its text, so
   the graph can tell whether an edit reaches it. A kept formula
   that calls a function that reads outside its arguments or is
   volatile in Excel (INDIRECT, NOW, RAND, RANDBETWEEN,
   RANDARRAY, CELL, INFO) is fed by every edit. [C]
6. Choices 2 to 4 hold, choice 2 as ruling J 2 reads it. A kept
   formula the edit reaches is stale with everything it feeds:
   none is written, each is reported, and the flag is set. A
   cell refused, left on a cycle or stale is not written and
   sets the flag. When everything reached is evaluated the
   workbook part is not touched.
7. Bounds: the call does not recurse; it returns an error, and
   writes nothing, when the graph's build does. A cell not fed
   is never evaluated and never written.
8. A value written is the value computed, in the form emend
   writes a number (say which, and that a read gives back the
   same double). A formula cell whose computed value equals its
   cached value is still written; say so in the report's counts
   (written, of them unchanged).
9. The calculation chain (choice 5): say what emend does today
   when an edit replaces a formula with a value or sets a new
   formula, and keep it. If a new formula on a cell that held
   none leaves the chain without it, report that; planning
   rules before the dry run.
10. The fixture and its tests (the spec's list, plus a formula
    fed by every edit under item 5 and a cell left on a cycle),
    fictional, documented with what made it. Each test asserts
    the values written, the cells not written, the report and
    the flag.
11. The harness run over the corpus, as the spec says. The rule
    that picks the edited cell and the rule that changes its
    value are stated in the record and neither is printed. For
    each workbook: entries not touched byte-identical; the sheet
    differs only in the edited cell and each written cell's
    value; the workbook part only by the flag. Counted by
    producer: cells fed, written, unchanged, kept by class,
    stale, the flag set, and workbooks with no cell to edit.
12. The second proof: each output opened by the pinned
    LibreOffice, headless, recalculated on load; its values for
    the written cells against emend-calc's, by producer, as the
    comparison decides agreement. A difference is a finding
    with its cause; planning rules each. LibreOffice differing
    from Excel is not emend's fault: where the cached value
    before the edit shows the same gap, say so.
13. Sizes with their commit: emend-calc over emend with refs,
    with and without the public call linked; the new feature's
    own cost over the core; the core budget unchanged.
14. Unchanged and checked by the driver: the outputs of I 12
    and whole.txt are byte-equal to P3's record, but for the
    keys K 5 and L 6 add, which are listed.
15. Rules you choose where Excel's behaviour is not certain are
    listed in the stop report, [C] where Excel must confirm.
    Corpus content is never printed.
16. If the phase is too large for one dry run, say so before
    code and propose the split; planning rules. Else ONE dry
    run, then the stop report. Nothing is pushed.

## Planning ruling N: the chain, the flag and the split (2026-12-13)

Doc commit 59d6a8c carries this spec f7e1ea42 and ROADMAP
b23950ff, as briefed.

1. What emend does today (your reading of package.rs): an edit
   that sets a formula, or replaces a normal formula with a
   value, drops the calculation chain and sets `fullCalcOnLoad`.
   A cell in a shared, array or data table formula cannot be
   edited.
2. M 9's "keep it" is withdrawn where it meets decision 1 A.
   The decision is the maintainer's and holds for every edit the
   public call takes: the flag is set only when an affected
   formula could not be evaluated. Your option C is taken:
   - Behind the new feature, emend offers the caller a way to
     record a formula edit (a new formula with its cached value,
     or a formula replaced by a value) under which the chain is
     dropped as today and the flag is NOT set by the formula
     rule.
   - `emend-calc` uses that way for every such edit, and sets
     the flag itself under decision 1 A and M 6 alone. The
     report says why the flag was set.
   - Dropping the chain touches the workbook's relationships
     and the content types. M 6's "the workbook part is not
     touched" is corrected: with a formula edit among the
     edits, the chain's three places change and nothing else;
     the flag is as decision 1 A says.
   - With the feature off, and through emend's own edit calls
     with it on, the formula rule is byte for byte what it is.
     A test for each.
   - A new formula on a cell of a shared, array or data table
     formula stays refused, as does a value edit there.
   - [C] for part 6's Excel check: a workbook whose chain was
     dropped, whose flag is not set and whose new formula
     carries a cached value opens with no repair prompt and
     shows the value.
3. Option B is not taken: a chain that misses a formula cell is
   unmeasured in Excel. Option A is not taken: it narrows a
   maintainer decision.
4. The split is accepted.
   - P4a: M 1 to M 10, M 13, M 14 and this ruling. Its fixture
     gains a case with a new formula among the edits (chain
     dropped, flag not set, value written) and one replacing a
     formula with a value. One dry run, a stop report, the
     word, one logged run, the check, the record.
   - P4b: M 11 and M 12, on P4a's call as recorded. Its brief
     follows P4a's verification. The harness's generated edit
     is a value on an input cell, so the chain is not touched
     there; say so in its record.
5. P4a's doc commit (rule GN) carries this ruling before its
   first code commit.

## Planning ruling O: P4a dry run 1 (2026-12-13)

Read from primaries at 806313b: the six commits after d135333,
the diff c49cdf1 to 806313b in full for emend (`cache.rs`, the
`package.rs` diff) and for `recalc.rs` and `recalc/book.rs`,
the tests by name, the dry run's log (64bacdd0, 5409 lines,
202 as expected, 3 not, 0 FINDING, exit 1, 0 home paths) and
the two drivers' difference.

1. The word is withheld. The dry run failed on three driver
   checks, and planning's reading found two defects in what an
   edit feeds (O 3, O 4). A fix commit and a second dry run
   come first.
2. Accepted as read:
   - the two doc commits hold the briefed files (blobs hashed
     by planning) and name each by rule GN;
   - every message ends with the trailer alone, in ASCII;
   - no clock is left in an `emend-calc` test (K 4, L 1);
   - K 5, L 5, L 6 and L 7 as written in the comparison tool;
   - the feature `cache`: the three calls, the quiet rule, the
     ten tests, the budget unchanged at 456360;
   - no new dependency, the lock file unchanged, no `unsafe`;
   - the driver's three failed checks are the driver's (the
     shadowed variable, the test count's pattern). The fixed
     driver 88ac3e6a differs from dry run 1's in those two
     places, a comment for each, and the header, usage and
     invocation texts.
3. Defect: a name's text is not looked into. M 5 feeds by every
   edit a formula that calls `OFFSET` or `TODAY`, or holds the
   range operator between operands not both written references.
   `recalc.rs` tests the cell's own text alone. A formula that
   reads a name whose text calls `OFFSET` has no edge to what
   the call reaches, is not fed, and keeps a cached value an
   edit made wrong, with the flag not set. The fix:
   - M 5's tests apply to the formula's text and to the text of
     every name it reads, at any depth, each name once, within
     the evaluator's bounds;
   - a formula that reads a name whose text does not parse, or
     calls a function of the kept list (INDIRECT, NOW, RAND,
     RANDBETWEEN, RANDARRAY, CELL, INFO), or one the name
     lookup cannot bound, is fed by every edit;
   - a test for each: a name through `OFFSET` over a cell the
     edit sets (written with the new value), a name inside a
     name, a name whose text does not parse (not written, flag
     set).
4. Defect: the cells an array formula or a data table fills
   are no node. M 6 makes a kept formula the edit reaches
   stale with everything it feeds. An array formula and a data
   table feed every cell of their written range. Today a
   formula that reads one of those cells other than the anchor
   is computed from the cached value and written. The fix:
   - when the edit reaches an array formula or a data table,
     every formula with an edge to a cell of its written range
     is fed and stale, with everything it feeds;
   - a formula that reads such a cell with no edge (through
     `OFFSET`, or a range the operator spans) is stale too;
   - a range that cannot be read makes the formula fed by every
     edit and its sheet's formulas stale when it is reached;
   - a test: an array formula over three cells, a reader of
     its second cell, an edit the array reads; the reader is
     not written, is reported stale, and the flag is set.
   The mechanism is yours; emend gives the range as written
   (`Formula::reference`). No change to emend is expected.
5. Not a defect, fixed in the same commit: a read of a formula
   cell that is not fed takes its cached value whether or not
   the run has reached it. Today such a read through `OFFSET`
   of a cell later in the order is refused as `order` and sets
   the flag for nothing. A test: `OFFSET` reaching a formula
   cell the edit does not feed, placed after the reader.
6. Rules 1 to 13 of the stop report are accepted with these
   notes:
   - rule 1 gains O 3;
   - rule 4 gains O 4 and O 5;
   - rule 3 (an empty result written as 0), rule 6's formula
     with no value and rule 13 stay [C] for part 6;
   - rule 7: a set inside an array's range is refused by emend
     at the write, after the call has returned. The call's
     document says so already; the record's README says it as
     a limit;
   - rule 11 stands: the flag is set if and only if a fed cell
     was not written.
7. A consequence of M 5 for the record's README, as a stated
   limit and not a defect: a workbook that holds a kept formula
   of M 5's every-edit list has the flag set by every edit.
   P4b's corpus run counts how many workbooks that is.
8. K 5 is confirmed by a key once logged: workbook 15205770ae5c
   has 3 differ cells, all `1_to_12.yes`, the 2 no-set cells
   among them. The record's README cites the logged key in
   place of the unlogged diagnostic.
9. The sizes are accepted for information: 241022 without the
   call, 385430 with it, the feature 11320 over the core. They
   are measured again after the fix.
10. Next: a doc commit with this ruling (rule GN), one fix
    commit for O 3 to O 5 with its tests, a second dry run
    with the fixed driver (its expected test counts raised by
    the new tests and by nothing else), a stop report. Outputs
    stay byte-equal as M 14 says. Nothing is pushed.

## Planning ruling P: P4a dry run 2, the word (2026-12-13)

Read from primaries at 42594ea: the doc commit a514de8 (blobs
dfe13f35 and 5836fb70, hashed by planning), the fix commit's
diff in full (three files under `recalc`, emend untouched), the
six new tests, dry run 2's log (64b2253b, 5459 lines, 218 as
expected, 0 not, 0 FINDING, exit 0, 0 home paths) and driver
2cbc9556.

1. The word is given: one logged run with driver 2cbc9556 at
   42594ea, then the independent check and the record, local.
   Expected: 218 as expected, 0 not, exit 0; the outputs as dry
   run 2 gave them (whole 49eaa611); the budget 456360.
2. O 3, O 4 and O 5 are accepted as written, with rules a to c
   of the stop report. MAX_FILLED (1048576 cells for one range)
   is accepted.
3. Two points go to P4b's first code commit, neither a wrong
   value:
   - the cells of all filled ranges together have no bound. A
     workbook with many array formulas of large, distinct
     ranges makes a node for each cell. Bound the total at
     MAX_FILLED for the workbook; a range past the bound is
     read as one that cannot be read. A test by counts.
   - a filled cell whose formula the edits do not reach reads
     as cached whether or not the run has reached it, as O 5
     says for a formula cell. Today such a read through
     `OFFSET` depends on the order. A test with the filled
     cell after its reader in the order.
4. Limits for the record's README, each stated as a limit:
   - emend refuses at the write any edit to a sheet holding an
     array formula or data table whose range it cannot read;
     the call reports that sheet's formulas stale and the write
     fails;
   - with such a formula on one sheet, a formula on another
     sheet that reads a cell it fills, with no formula between,
     is not made stale; the flag is set;
   - rule 7 (a set inside an array's range refused at the
     write, after the call returned);
   - O 7 (a kept formula of the every-edit list sets the flag
     at every edit);
   - K 5's two cells, cited from the logged key (O 8).
5. The record: the run log, the outputs, the three drivers, both
   dry run logs, the check, a README with the sizes (241022,
   396966, 11320), the rules with their [C] marks, the limits of
   item 4 and the test counts. Its message names the check's
   file and sha256. Nothing is pushed.
6. P4b's brief follows this record's verification.

## Planning verification: P4a (2026-12-13)

Read from primaries at the record commit 56117a2 (local, tree
clean, origin main 8bd8b75).

- The record holds 15 files. Hashed by planning: run.log
  0d4bb365, whole.txt 49eaa611, the logged driver and dry run
  2's driver both 2cbc9556, dry run 1's driver a29c4d3d, the
  dry run logs 64bacdd0 and 64b2253b, the README ea8d0ec1, the
  check 60f8d580 (the sha256 the commit message names).
- run.log: 5459 lines, 218 as expected, 0 not, 0 FINDING,
  STOP 0, exit 0, 0 home paths. The budget line reads 989576 -
  533216 = 456360. The sizes lines read 241022, 396966 and
  11320.
- The six outputs other than whole.txt are byte-equal to P3's
  record by `cmp`, run by planning. The log's K 5 line gives
  workbook 15205770ae5c 3 cells under `1_to_12.yes` (O 8).
- The record's files hold no home path. The README is ASCII.
  The check holds one non-ASCII character, an arrow, in seven
  places on six lines; it is the check's own text and stays.
  Neither holds an office file name.
- The message is ASCII, has no session line, and ends with the
  trailer alone.
- `scripts/privacy.sh` over d135333..56117a2: 9 commits, 3632
  blobs, 0 findings, PASS.
- The README holds P 4's five limits, the sizes, and the rules
  with [C] on rules 1, 3, 6 and 13.

P4a is DONE. Nothing is pushed.

## Planning ruling Q: the check's points on P4a (2026-12-13)

The check answers PARTLY, YES, PARTLY. Planning read its code
points against the code at 42594ea and confirms each. None
gives a wrong written value. Each goes to P4b's first code
commits (ruling R 2).

1. Class of a data table. A data table or array formula with
   no formula text is reported kept as `empty_text`. Report
   the kind first: `data_table` or `array`. It stays fed by
   every edit, since a data table's input cells give no edge.
   A test. The README of P4b's record states the limit: a
   workbook that holds a data table has the flag set by every
   edit.
2. Name bounds. The walk enters each name once; the evaluator
   counts texts entered with repetition. The walk stays as it
   is: every name's text is still read once for M 5's tests,
   and a formula the evaluator refuses for its bounds is kept
   when fed. The module doc and `feed_all`'s doc say what the
   walk counts and stop claiming the evaluator's bounds.
3. M 10. Each of the 18 recalc tests asserts the report's fed
   and kept lists, the flag, and, where the test writes, that
   the entries the design does not change are the input's
   bytes. The limit 1 test asserts which error the write
   gives. The tests module doc claims what the tests do.
4. A quiet formula edit on a workbook with no calculation
   chain: a test in emend and a test in emend-calc. Only the
   sheet changes.
5. A computed value the format cannot carry (a text holding a
   character XML forbids, a number not finite) is not written.
   The cell is reported kept with a reason of its own, the
   flag is set, and its readers are stale by rule 4. The write
   after the call does not fail for a computed value. A test.
6. The message of f6e8245 says every change to the core is
   behind the feature. Two are not: `text_escaped` became
   `pub(crate)` and `drops()` has no `cfg`. Both leave the
   budget at 456360. The message stands, since a commit is
   never amended; this item is the correction of record.
7. The run log's title names rulings M and N and not O. P4b's
   driver names the rulings its phase runs under.
8. P 1's "outputs as dry run 2 gave them" rests on the two
   logs side by side. P4b's driver compares its unchanged
   outputs with P4a's record by `cmp`, in the log.
9. `Flag::Set` holds a count and the reasons are in the
   report's kept list. Accepted.

## Planning ruling R: P4b's brief (2026-12-13)

P4b is M 11 and M 12, with P 3's two points and ruling Q's
code items first.

1. A doc commit first (rule GN) with this spec and ROADMAP.
2. The first code commits, before any harness code, each with
   its tests: P 3's two points; Q 1, Q 2, Q 3, Q 4 and Q 5.
   One commit per point or one per crate, as reads best. The
   stop report gives each test's name and the new counts.
3. A design note before the harness code, by message, short:
   how the sheet's difference is checked, how LibreOffice is
   made to recalculate on load, how its values are read, the
   image's pin, and what the record commits. Planning answers
   before that code is written. Item 2's commits do not wait
   for the answer.
4. The harness (M 11), a mode of calc-survey. For each corpus
   workbook, up to two runs, each from the unedited input:
   - run A edits the first cell, by sheet order, then row,
     then column, that holds a number and no formula and that
     at least one formula reads by a graph edge;
   - run B edits the cell of that kind with the most formulas
     reading it by an edge, the first on a tie; when it is run
     A's cell, there is no run B;
   - the new value is the old value plus 1;
   - a workbook with no such cell is counted and not run.
   Per run it checks: every entry the design does not change
   is the input's bytes; the sheet differs only in the edited
   cell's value and in each written cell's value; the workbook
   part differs only by the flag, and only when the report
   says the flag is set. A check that fails is a finding.
5. Counted by producer, per run kind and in total: cells fed,
   written, unchanged, kept by class, stale; runs with the
   flag set; workbooks with no cell to edit; calls that return
   an error, by kind; writes that fail. And, edits apart, the
   workbooks where every edit sets the flag (O 7, Q 1).
6. The second proof (M 12). The pinned LibreOffice opens each
   output headless, recalculates on load and saves a copy; the
   harness reads the copy's values for the written cells and
   compares them with emend-calc's, as the comparison decides
   agreement, by producer. It does the same once for each
   unedited input, so that a difference at a written cell is
   split: LibreOffice already differs from the input's cached
   value at that cell, or it does not. Each difference of the
   second kind is a finding with its cause. Planning rules
   each.
7. A control proves the recalculation happened: a committed
   fictional workbook whose cached value is wrong on purpose
   comes back from LibreOffice with the right value. Without
   that line the second proof counts for nothing.
8. Each output also opens in LibreOffice headless with no
   error, as the open check has it.
9. The container: print the plan before the first container
   command. The image is named by digest and the digest is in
   the log. No network in the container. Nothing needs
   elevation; if something does, stop and ask.
10. Privacy. Outputs and copies stay in scratch and are never
    committed. The record names a workbook by its id and gives
    counts, classes and booleans. No sheet name, cell address,
    formula text or value of a corpus workbook is printed. A
    finding names its workbook's id and a count.
11. Unchanged, by `cmp` in the log: the outputs of I 12 and
    whole.txt against P4a's record. The budget is 456360. The
    sizes of M 13 are measured again, for information.
12. ONE dry run, then the stop report with the rules chosen,
    [C] where Excel must confirm. Then planning's word, one
    logged run, the independent check and the record, local.
    The record's README adds Q 1's and Q 5's limits. Nothing is
    pushed.

## Planning ruling S: P4b's design note (2026-12-13)

The doc commit 7f22523 carries this spec 9561385d and ROADMAP
c09aa684, hashed by planning from the commit. The code commits
eac782b and c002f35 touch five files under emend's cache and
emend-calc's recalc; the lock file is unchanged. Planning reads
their diff with the dry run.

The design note is accepted with these points.

1. The cell a run edits is never a cell an array formula or a
   data table fills: such a cell has no formula element and
   emend refuses the edit at the write (P 4). Runs A and B pick
   among cells that are no filled node.
2. A sheet that holds a formula whose filled range cannot be
   read gives no cell to a run (P 4's first limit). Workbooks
   left with no cell for that reason alone are counted on a
   line of their own.
3. The sheet's difference: a written cell may gain a `t`
   attribute and a value element it did not have, or lose a
   `t`. Nothing else in the cell's start tag changes, and its
   formula element is byte-equal.
4. The workbook part with the flag set: the input may hold no
   `calcPr` element. Then the one added element, holding the
   flag, is the whole difference.
5. LibreOffice by the image's macro, as the note has it, with
   no network and the corpus mounted read only. The note's
   reading of the profile is confirmed in
   `records/libreoffice-2026-09-15.md`. The two controls of the
   note are accepted; either one failing is a STOP.
6. The copy's cells are read by the sheet's position, and the
   harness checks that the copy has as many sheets as the
   output. A mismatch is a finding.
7. A run whose LibreOffice step fails or times out is counted
   and is a finding. It is not run again.
8. The manifest, the outputs and the copies hold corpus
   content. They stay in the scratch directory outside the
   repository, and no log line prints from them but ids, run
   kinds, counts, classes and booleans.
9. The two calc-survey passes and the record's contents are as
   the note has them. The control workbook is a committed
   fixture, with its generator and version beside it.
10. Next: a doc commit with this ruling (rule GN), the harness
    code, ONE dry run, the stop report.

## Planning ruling T: P4b's dry run (2026-12-13)

Read from primaries: the three commits 79baa76, 0f9fffa and
0e0187f, the diff of eac782b and c002f35, the harness source in
full, the driver d6f9a8c7 (its header and its harness and
LibreOffice sections), and the dry run log ef46b25a. 79baa76
carries this spec e92bc515 and leaves ROADMAP at c09aa684.

What planning confirms from the log: 234 checks as expected, 0
not, STOP 0, 5 FINDING lines, 0 home paths. The seven outputs of
P4a are the same bytes as its record's by cmp. The budget is
456360. The first pass read 39 workbooks with 25 runs A, 7 runs
B, 14 workbooks with no cell and 0 findings. LibreOffice ran 59
times from the pinned image, by id and digest, with no network,
and none was unclean. Both controls pass. The second pass read
32 runs and 1157 written cells. The open check passed on all 32
outputs. The code of P 3 and Q 1 to Q 5 does what the rulings
ask.

The word for the logged run is withheld. The five findings are
267 cells where emend-calc and LibreOffice differ after the
edit and did not differ before it. Their cause is not measured
yet.

1. The findings are not closed. The reading in the stop report
   (LibreOffice adjusts results near cancellation) is untested,
   and an untested reading is not a cause. LibreOffice's
   adjustment of a sum or a difference gives 0 or leaves the
   result alone, by planning's memory of its source. That would
   give a gap of 1 and not a gap between 1e-15 and 1e-12.
   Planning has not tested this either.
2. The log gives another reading to test. The two workbooks
   with 266 of the 267 cells are of the producer class `other`,
   and that class agrees with LibreOffice only to 15 digits in
   160 of run B's cells. A cell the edit does not feed is read
   by emend-calc as the workbook caches it, and LibreOffice
   computes it again. If the two doubles differ past the 15th
   digit, a formula that subtracts carries the gap forward and
   widens it.
3. The cause is measured by the second pass, in the log. A
   script outside the driver is not a primary and its counts do
   not go in the record. For each cell counted as
   `differ.new`, the second pass evaluates the cell's formula
   from the values LibreOffice's copy of the output holds, as
   the comparison evaluates a formula from cached values, and
   counts the cell under one of three keys:
   - `reads`: the result agrees with the copy's value by the
     comparison's rule. The two sides differ in what the cell
     reads.
   - `own`: the result differs from the copy's value. The two
     sides compute the cell differently from the same values.
     These are also counted by gap band and by each listed
     function the formula calls, or `no_function`.
   - `unevaluated`: the formula is refused or does not parse in
     the copy, by class.
4. For each run the second pass also counts the formula cells
   the report did not write, by how the copy's value agrees
   with the output's: each agreement's name, or `differ`. This
   shows how far LibreOffice's values of the cells emend-calc
   read as cached are from the cached ones.
5. The counts are by workbook id, run kind and producer, as the
   pass's other counts are. No value, address, formula text or
   name is printed.
6. The stop report gives 262 cells with no function, 2 with PMT
   and 1 with SUM. That is 265 and the findings are 267. The
   next stop report accounts for every cell from the log.
7. What follows from the split is planning's to rule after the
   next dry run. A cell counted `own` whose formula calls no
   function is a STOP for planning, with the operator classes
   counted. No fix is guessed before the split is read.
8. The rehearsal ran a copy of the driver over the corpus, and
   its result led to a code commit before the dry run. By
   content it was a dry run. The record's README names it as
   one, with its log's sha256, and states the two development
   passes. From here every run of the driver or a copy of it
   over the corpus is a dry run, named with what it follows.
9. The next step is a doc commit with this ruling (rule GN),
   one code commit for T 3 to T 5 with tests, and a second dry
   run named as following ruling T. Then the stop report.
   Nothing else in the harness or the driver changes.
10. The rules chosen are accepted as far as they go:
    - a written cell may gain `t` and a value or lose `t`, and
      its formula element is byte-equal (S 3);
    - the probe for "every edit sets the flag" is an edit of the
      last cell of the first sheet that gives a cell, not
      written. The README states it;
    - no date is given, so TODAY and NOW are refused. A date
      given would differ from LibreOffice's own clock. The
      README states the count;
    - agreement is the comparison's rule, the same double or
      equal to 15 significant digits. [C] for part 6: whether
      Excel's values after the same edits fall on emend-calc's
      side or LibreOffice's;
    - the unedited input is converted only for a workbook with
      a run A.
11. Sizes, for information: the recalculation over the edit
    consumer is 397510 by the stop report, 544 over P4a's
    396966. Planning read the budget line and did not read this
    one.

## Planning ruling U: P4b's dry run 2 (2026-12-13)

Read from primaries: the doc commit fb93c5d (this spec
62c41641, ROADMAP unchanged), the code commit 963a3da by its
stat, the driver a38338f0 and the dry run log 672eb182. The log
gives 245 checks as expected, 0 not, 5 FINDING lines, STOP 1
and 0 home paths. The split is as the stop report has it: 195
cells `reads`, 72 `own`, of which 70 call no function and 2
call PMT.

The word stays withheld. T 7's STOP is answered below. It does
not show a defect in emend-calc's arithmetic.

1. Planning counted the significant digits of the numbers in
   the outputs and in LibreOffice's copies of them, by a script
   that prints counts alone. The outputs hold numbers of 16 and
   17 digits (132 and 415 of those counted). The copies hold
   none over 15 (1148 of 15, 52 of 14). LibreOffice's copy is
   its doubles rounded to 15 digits.
2. So the split's `own` is not reliable for a formula that
   subtracts. Its operands in the copy are rounded, and the
   difference of two rounded numbers is not the rounded
   difference. 68 of the 70 cells hold an addition or a
   subtraction. The count stays in the tool, and the README
   states this limit on it. The driver's STOP on it is removed.
3. The 267 findings stand. They compare emend-calc's double
   with the copy at 15 digits, and that comparison is sound.
   Their root is still not known. It cannot be found through
   the copy of a private workbook, since no value may be
   printed.
4. The root is found on a fictional workbook, where every value
   may be printed. The generator builds a third control beside
   the two: a payment by PMT from a rate, a count of periods
   and a principal, and 36 rows that each take the interest
   from the balance, the principal part from the payment less
   the interest, and the next balance. All numbers are made up.
   A second form of it holds the payment as a number, the
   double emend-calc computes, with no function. A third sheet
   holds cells that test a sum or a difference near 0, such as
   0.1 plus 0.2 less 0.3 with and without brackets.
5. The harness edits the principal by 1 in both forms, as a run
   does, has LibreOffice copy each output, and counts the
   agreement of every written cell as the second pass does. The
   near-0 cells are counted as 0, the same 15 digits as IEEE
   arithmetic gives, or other.
6. This does not gate. It is a measurement, printed by keys and
   counts. What it shows decides the next ruling:
   - the first form differs and the second agrees: the root is
     PMT's last digits, carried and widened by the rows;
   - the second form differs: LibreOffice's arithmetic is not
     IEEE's on these rows, and the near-0 cells say how;
   - neither differs: the control does not reproduce the
     finding, and planning rules again.
7. On the corpus, one count is added for each `differ.new`
   cell, over the cells it reads at any depth by the graph's
   edges, itself included: `under.fn.<name>` for each listed
   function a fed formula among them calls,
   `under.not_written_differ` when one of them is a formula
   cell not written whose copy differs from the output, and
   `under.none` when neither holds. Keys and counts alone.
8. fb93c5d's message names its file with a short hash and not
   the full one. It stands, not amended. This item records the
   full values: the spec is
   62c416412173fdd6c84c8160281705a199f26cd410bb34766024291a94d7f043
   and ROADMAP is unchanged at c09aa684. The next doc commit
   uses the full form.
9. Next: a doc commit with this ruling (rule GN), one code
   commit for U 2, U 4, U 5 and U 7 with tests and the fixture
   note, a third dry run named as following ruling U, then the
   stop report. Since the control is fictional, its values and
   formulas may be quoted in the report.

## Planning ruling V: P4b's dry run 3, the root is PMT (2026-12-13)

Read from primaries: the doc commit 2c18272 (this spec
96aa2002), the code commit d9752d9 by its stat, the driver
c02061cb and the dry run log ef344f59. The log gives 255 checks
as expected, 1 not, STOP 0, the same 5 FINDING lines and 0 home
paths. The counts under U 7 and control 3's lines are as the
stop report has them.

1. The root of 266 of the 267 cells is emend-calc's PMT. On
   control 3 the form with PMT differs in 131 cells and the
   form with the payment as a number differs in none. On the
   corpus every one of the 266 has a fed PMT under it.
2. emend-calc's PMT is the less exact side. Planning computed
   PMT(0.0045, 36, -25001) in 50-digit decimal arithmetic from
   the double nearest 0.0045: 753.80060961615767. LibreOffice
   gives 753.800609616158. emend-calc gives 753.800609616166,
   off by 8e-12. The code adds 1 to the rate, raises the sum to
   the power and takes 1 from it. The rounding of 1 plus the
   rate is multiplied by the count of periods and then by the
   subtraction.
3. The named fix: PMT computes the growth less 1 as
   exp_m1(periods * ln_1p(rate)) and the growth as that plus 1.
   Planning's check of this form in doubles gives
   753.8006096161578. This is a textbook identity. The code is
   written here from the mathematics and nothing is copied from
   another project. PMT is the only function of the evaluator
   that raises to a power; the commit says so if that is wrong.
4. Tests for the fix: the figure above to 15 digits; a rate
   near 1e-9, where the old form loses most of its digits, with
   the expected value derived in the test's comment; type 1; a
   future value; and rate 0 unchanged. On both targets.
5. The comparison's outputs may now differ from P4a's record on
   PMT's cells. The driver keeps its cmp and prints each line
   that differs. Those lines are expected to be PMT's alone,
   and the stop report lists them. The limit "PMT's last
   digits" is stated again from the new counts, or dropped if
   none is left.
6. Control 3 gates from here: after the fix its PMT form has 0
   cells that differ, or it is a FINDING.
7. The one other cell (91d2bdffa46a, run A) is closed by its
   cause: it reads a formula cell the edit does not feed, whose
   cached value LibreOffice's own calculation differs from. The
   README states the limit: a cell not fed is read as cached.
8. Near 0, LibreOffice gives 0 for 13 of the 14 sums and
   differences and emend-calc gives the IEEE result in all 14.
   Nothing changes. The README states it as a limit, and it is
   [C] for part 6: what Excel gives for the same cells.
9. The driver's one check not as expected is a driver defect:
   its count of files left out of the text check is 2 and the
   range holds 3. Named fix: the count is 3.
10. Next: a doc commit with this ruling (rule GN), one
    emend-calc code commit for V 3 and V 4, the driver with V 5,
    V 6 and V 9, and a fourth dry run named as following ruling
    V. The stop report gives the differences left, the lines of
    V 5 and the sizes. Nothing is pushed.

## Planning ruling W: P4b's dry run 4, the copy's rounding (2026-12-13)

Read from primaries: the doc commit 5e1bd4e (this spec
222e3dc5), the code commit f845497 (its stat and the diff of
PMT), and the dry run log d1a5255b. The log gives 258 checks as
expected, 2 not, STOP 0, 6 FINDING lines and 0 home paths. The
new differences are 11, from 267: 5 in run A and 6 in run B.

1. The fix of V 3 is accepted as written, the rate of -1 and
   below included. The older test's new figure is right:
   planning's 60-digit value of PMT(0.1, 3, 100) is
   -40.21148036253776. The control's fixture made again from
   the fixed PMT is accepted, since its caches come from it.
2. The stop report gives the number form as 15, 124 and 5. The
   log gives 12, 128 and 4, and the report lists 4 such cells.
   The log stands. A stop report's figures are read from the
   log.
3. Planning tested the report's reading of control 3's cells on
   its 10 quoted pairs. Rounded once to 15 digits, emend-calc's
   double gives LibreOffice's value in 0 of 10. Rounded to 16
   digits and then to 15, halves up, it gives LibreOffice's
   value in 10 of 10. So the copy's writer rounds in two steps,
   and these cells do not show that the doubles differ.
4. The second pass gains one agreement for a value read from a
   LibreOffice copy, tried after `digits_15`:
   `digits_15_two_step`, the double rounded to 16 significant
   digits and that decimal rounded to 15 with halves away from
   0. It is counted on a line of its own wherever the pass
   counts agreements, the split of T 3 and control 3 included.
   The comparison of cached values does not use it.
5. V 6 stands with W 4: control 3's PMT form and its number
   form each have 0 cells that differ, or it is a FINDING.
6. A new difference left on the corpus after W 4 is a finding.
   The stop report gives each by id, run, gap band, split and
   the keys of U 7. Planning rules on them then.
7. The two checks not as expected are a driver defect: two test
   names of emend-calc are in calc-survey's list. Named fix:
   they move to emend-calc's list.
8. The lines of V 5 are accepted: every line that differs from
   P4a's record is of the two workbooks with PMT, PMT's 2 cells
   of the comparison now agree, and the cells that differ under
   the whole-workbook run fall from 372 to 172. The limit
   "PMT's last digits" is dropped. The carried cells are 32,
   from 222. Part 6's lists are restated from the logged run.
9. Next: a doc commit with this ruling (rule GN), one code
   commit for W 4 with tests, the driver with W 5 and W 7, and
   a fifth dry run named as following ruling W. Then the stop
   report. Nothing is pushed.

## Planning ruling X: P4b's dry run 5 and the word (2026-12-13)

Drafted outside the tree, which stays clean for the logged run,
and written here after it.

Read from primaries: the doc commit 2992b70 (this spec
93d74a17, ROADMAP c09aa684), the diff of the harness in a4f466d,
the driver 17eb8773 by its difference from the first driver, and
the dry run log 84d859f8. The log gives 270 checks as expected,
0 not, STOP 0, 1 FINDING line, 0 home paths and exit status 0.
Control 3 has 0 cells that differ in both forms, with 9 and 4
under `digits_15_two_step`. The corpus has 1 new difference
left. The budget is 456360. The range from P4a's record is 14
commits and nothing is pushed.

1. The word is given for one logged run at a4f466d with the
   driver 17eb8773, unchanged.
2. The run is expected to end as dry run 5 did: 0 checks not as
   expected, STOP 0, and the one FINDING line of 91d2bdffa46a,
   run A. That cell is closed by V 7. Any other outcome is a
   stop report, and nothing is run again.
3. The record holds the run log, the outputs, the two harness
   outputs, each dry run's driver and log, the rehearsal's log
   if it passes the same line checks, and control 3's values,
   which are fictional. The manifest, the outputs of the runs
   and LibreOffice's copies stay out.
4. The record's README states, each from the logged run:
   - the counts of R 5 and R 6 by producer and run kind;
   - the new differences, 267 before the fix of PMT and 1
     after, with the lines of V 5;
   - the agreement `digits_15_two_step`, what it is, why (W 3)
     and its counts;
   - the limits: Q 1, Q 5, U 2 on `own`, V 7 and V 8;
   - the rules of T 10 and the [C] items for part 6;
   - the five dry runs and the rehearsal, each with what it
     followed and its log's sha256, and the two development
     passes;
   - the sizes, for information.
5. The independent check follows, then the record commit, whose
   message names the check's file and sha256. The record is
   local. Nothing is pushed.

## Planning verification: P4b (2026-12-13)

The record is d1a9a3f, local, on a clean tree, with main pushed
at 8bd8b75. Planning hashed its 25 files. The run log is
c712e568 and the independent check is d4195d9b, the value in
the commit message. The run log has 6658 lines: 270 checks as
expected, 0 not, STOP 0, exit 0, 0 home paths, and the one
FINDING line X 2 expects. The two harness outputs, the
comparison and the whole-workbook output are the same bytes as
dry run 5's by cmp. No file of the record holds a home path or
U+2014, and the README and the check are ASCII. The commit
message is ASCII with its trailer last. The privacy scan over
the range from P4a's record reads 15 commits and 3668 blobs
with 0 findings.

Planning read the README and the check in full. The README
covers each item of X 4. The check's nine report points are
corrected in the README or answered there. P4b is DONE.

The figures part 6 takes from this record: 39 workbooks, 32
runs, 1157 written cells compared with LibreOffice, 1 new
difference; 5 workbooks where every edit sets the flag; the
whole-workbook run's cells that differ 172, its carried cells
32; the comparison's third class 1181 agree and 0 differ.

## Planning ruling Y: P4b's independent check (2026-12-13)

The check's code points, each read by planning. None changes a
figure of the record. Each fix goes to the first code commit of
part 5's close, with a test where it is code.

1. `two_step_15` fails on a number that is not finite, and the
   count of cells not written can reach it with a cached value
   that parses as one. Fix: a number not finite has no two-step
   agreement. A test.
2. The harness's module doc and the fixtures' note name the
   two-step keys, and the note says three controls.
3. The first pass's read-back of its own output accepts
   `digits_15`. emend writes a double so that it reads back the
   same. Fix: a number read back is the same double, or the
   check fails. The close's run shows the first pass's counts
   unchanged, or it is a finding.
4. `classify` reports the kind before `unparsed` too, which is
   wider than Q 1's words. It is accepted: an array formula or
   a data table is reported by its kind whatever its text.
5. The check could not see all of Q 3 in the diff. Planning
   read the test file: of its 23 tests, each asserts the fed
   count, the kept list and the flag but the one whose call
   fails, and each asserts the untouched entries but that one
   and the two that write nothing. Q 3 holds.
6. The run log's title names rulings Q, R and S and not T to X,
   and three check labels cite older rulings. The log stands.
   The close's driver names the rulings it runs under.
7. The close's run repeats both passes of the harness, with
   LibreOffice, and expects the record's counts.

## Planning ruling Z: the close-out's brief (2026-12-13)

1. Doc commit: this spec and ROADMAP, each named with its full
   sha256 (rule GN).
2. One code commit for Y 1 to Y 3, in calc-survey alone, with
   their tests. No crate of the library changes.
3. No README, CHANGELOG or docs text changes in this close-out.
   Owed to part 6's release texts: the feature `cache` with its
   cost; the public call and what it writes, keeps and flags;
   the limits of P 4, Q 1, Q 5, V 7 and V 8; a CHANGELOG bullet
   for PMT's fix; the limit on PMT's last digits dropped; and
   the figures of P4b's record.
4. The driver is part 4's close-out driver with its constants
   changed, 0064 ruling R 1's corrected line, and a title that
   names the rulings it runs under (Y 6). It adds Y 7: both
   passes of the harness with LibreOffice by the pinned image.
   The two harness outputs are compared with P4b's record by
   cmp, and a line that differs is a finding. The base is
   8bd8b75 and the range is every commit after it.
5. One pre dry run, then a stop report. Planning's word covers
   the logged pre and the push. The push of main, with no tag,
   needs the maintainer's authorisation typed in the
   implementing session. Then post, the independent check and
   the record commit, local.


## Planning ruling AA: the close-out's pre dry run and the word (2026-12-13)

Drafted outside the tree, which stays clean for the logged pre,
and written here after the close-out.

Read: the doc commit a0ce3c8 (this spec 57bea83a and ROADMAP
9034e992, hashed by planning from the commit), the code commit
38bc04a (three files of calc-survey; the harness diff read),
the driver 14102e23 (1101 lines; it pushes nothing, makes no
tag and runs each container with no network), and the pre dry
log 37fcc5f9 (4228 lines; 335 as expected, 0 not, 0 FINDING,
exit 0, no home path, ASCII). The range from 8bd8b75 is 46
commits and origin's main is 8bd8b75.

1. The word: ONE logged pre run of driver 14102e23 at HEAD
   38bc04a. When it is clean, and the maintainer has typed the
   authorisation in the implementing session, the push of main
   to 38bc04a with no tag. Then post, the independent check,
   the record commit, local, and stop. This word covers the pre
   and the push. It is not the maintainer's authorisation.
2. A pre run that is not clean stops everything, with no push.
3. The driver's choice is accepted: the second pass's one
   finding line, closed by V 7, is checked to be exactly the
   record's line and is not counted again as a FINDING.
4. Y 1 to Y 3 are done as ruled. The first pass's output is the
   record's bytes, so Y 3 changes no count. The fixtures' note
   changed under Y 2, which Z 3 does not forbid.
5. The record commit's message names the independent check's
   file and sha256.

## Planning verification: the close-out (2026-12-14)

Read from primaries, after the implementing session's report.

- The authorisation. The implementing session's transcript holds
  an entry of human origin, the one word "push", at
  2026-12-14T16:54:46Z. The push command follows it at
  16:54:52Z. No peer message stands between them.
- The push. `push-output.txt` (c453e6c8) holds the pre-push
  scan (46 commits, 3760 blobs, 0 findings, PASS) and one ref
  line, main from 8bd8b75 to 38bc04a. Planning's own
  `git ls-remote` reads main at 38bc04a and the four tags
  v0.1.0, v0.1.1, v0.1.2 and v0.2.0, each at its old commit.
- The logged pre, `pre.log` (bc8dd859): 4228 lines, 335 as
  expected, 0 not, 0 FINDING, exit 0, no home path. Read before
  the push.
- The post, `post.log` (0fad882a): 2488 lines, 285 as expected,
  0 not, 0 FINDING, exit 0, home paths 0; 0; 0. It reads
  origin's main as 38bc04a and both tag lists unchanged. The ci
  run 49341583718 and the msrv run 49341584042 of the pushed
  head ended in success.
- The record da7796a, local: seven files under
  `records/logs/m11p5-close/`, each hashed by planning and equal
  to the README's table. The check is
  `independent-check-1.md` (2e694829), named with its full hash
  in the commit message (AA 5). The message is ASCII and ends
  with the Co-Authored-By line. No record file holds a home
  path or a byte outside ASCII. The tree is clean.
- The README and the check were read in full.

Part 5 is DONE and pushed. The record commit stays local until
the next push.

## Planning ruling AB: the close-out check's points (2026-12-14)

1. `record_cmp` prints each line that differs and counts one
   FINDING for the file. Z 4 said a line that differs is a
   finding. The reading is accepted: any difference makes the
   run not clean, so the gate is the same.
2. The driver's line 535 names part 4's phase directory in a
   note. Every path substitution uses PHASE, which is right,
   and no check reads the note. The three logs stand as run.
   The next close-out driver corrects the line.
3. The authorisation is in no log, and a log cannot hold it.
   Planning read it in the implementing session's transcript,
   as the verification above states.
4. `read_back_agrees` compares with `==`, so 0.0 and -0.0
   agree. It is accepted: the first pass's output is the
   record's bytes, and the sign of a zero is no part of Y 3.
5. The check saw one diff of the whole range and could not set
   38bc04a apart. Planning read that commit's own diff before
   the word (AA): three files of calc-survey, Y 1 to Y 3 and
   nothing else.
6. The open check's containers were outside the check's inputs.
   `scripts/lo-check.sh` runs podman with `--network=none`
   (its line 61), read by planning.
7. The README's list of the driver's differences was short in
   the draft the check read. The committed README names them.
