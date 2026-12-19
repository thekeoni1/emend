# 0070: Milestone 12 part 3, functions, fifth set

Status: written 2026-12-18 under Milestone 12's decisions, which
the maintainer approved 2026-12-17 in the planning session (the
list of 89 by name, proof as for 0.3.0). It takes no new
decision. Follows `specs/0069-calc-functions-fourth-set.md`.

Part 3 gives `emend-calc` the last 13 of the 89: financial and
database. After it 141 functions are implemented, the 52 of
0.3.0 and the 89.

## Goal

1. Implement the fifth set, 13 functions.
2. Prove each against the pinned LibreOffice image on a file of
   fictional cases, as parts 1 and 2 did.
3. Measure the size.

Part 3 writes no document sentence and releases nothing. No
sentence about these functions cites Excel before part 4.

## The fifth set

- Financial (8): `PV`, `FV`, `NPV`, `IRR`, `RATE`, `NPER`,
  `IPMT`, `PPMT`.
- Database (5): `DAVERAGE`, `DSUM`, `DCOUNT`, `DMAX`, `DMIN`.

## Rules every phase keeps

- A function follows the rules the 128 follow: the coercion of
  `specs/0062`, the array-argument rule of `specs/0063` ruling
  I, an error argument returned, a refusal under a counted
  class where a rule is not implemented.
- A rule taken from Microsoft's documentation is named as such
  in the design note. A rule that is not documented is a named
  choice: stated by a test, given a tagged case, decided by
  part 4's Excel values.
- `#REF!`, `#NUM!` and the other errors are given only where
  Excel gives them for every workbook. Where the answer depends
  on what emend does not read, the call is refused
  (`specs/0069` ruling G 3).
- No argument makes a function walk or allocate by its size:
  a count of periods or a guess of any size costs a bounded
  number of steps.
- `emend-calc` depends on emend alone and holds no `unsafe`.
  The core is not touched.

## Financial (P1)

The first commit is the carry of `specs/0069` ruling M 1: the
two doc lines of the cases module, rewrapped.

- `PMT` is implemented since 0.3.0. `PV`, `FV`, `NPER`, `IPMT`
  and `PPMT` share its equation and its reading of the rate,
  the periods, the type and the signs; `PMT`'s tests do not
  change. A rate of 0 has its own form in each.
- `IPMT` and `PPMT` take a period from 1 to the number of
  periods and give `#NUM!` outside it. The type (payment at
  the start) changes the first period's interest.
- `NPER` gives `#NUM!` where no number of periods solves the
  equation.
- `NPV` discounts each value from period 1. Its values come
  from arguments and areas in their order; in an area a text,
  a logical and an empty cell are skipped, and an error is
  returned.
- `IRR` and `RATE` iterate. The design note states the method,
  the starting guess, the stop (Excel documents 20 tries and a
  tolerance), and what a run that does not settle gives
  (`#NUM!`). The result must agree with Excel's to the
  comparison's 15 digits where Excel settles; where the method
  could settle on another root than Excel's, the case is a
  named choice. `IRR` needs one positive and one negative
  value or gives `#NUM!`.
- Tests on both targets: each function against values worked
  by the closed form, each error, the rate 0, both types, and
  an identity (`PPMT` plus `IPMT` equals `PMT`; `NPV` at the
  `IRR` is 0).

## Database (P2)

- The five take a database (an area whose first row holds the
  field names), a field and a criteria area (a row of field
  names over one row or more of conditions).
- The field is a name, matched without case, or a column
  number from 1. A name not found and a number outside the
  database give `#VALUE!`.
- A condition is read by the code `SUMIF`'s criteria use: a
  comparison, a text with wildcards, a number. Conditions in
  one row all hold; rows are alternatives. An empty condition
  cell holds for every record. A criteria row that is all
  empty takes every record.
- A criteria area whose header is not a field name is a
  computed criterion in Excel. It is not read: the call is
  refused under a counted class the design note names.
- `DSUM`, `DAVERAGE`, `DMAX` and `DMIN` take the numbers of
  the field in the records that pass; `DCOUNT` counts them.
  `DAVERAGE` with none is `#DIV/0!`. A text or a logical in
  the field is skipped; an error in a record that passes is
  returned.
- The database and the criteria are array places: an area, a
  name or a table reference, and anything else is refused as
  `array_argument`.
- The graph gives an edge to each formula cell of both areas.
- Tests on both targets: each function, each form of
  condition, the two ways to name a field, each error.

## The reference run and the size (P3)

As `specs/0069` P4 and its rulings J to L: a third file of
fictional cases, six at least a function, one tagged case at
least for every named choice, the same generator, route,
comparison and controls. The file's first form carries choice
tags alone; a cause in LibreOffice is tagged after a run has
shown the difference and planning has ruled. An untagged
difference or refusal is a finding for planning.

- A database case needs a table of several rows. The design
  note states how it is planted with the second input row of
  `specs/0069` ruling J 3, or what the tool needs beyond it.
- `IRR` and `RATE` are compared by the comparison's rule of
  15 digits; the note states what an iterated value's last
  digits may do and whether a case needs rounding to compare.
- The counts over the 39 equal the record's rows; no workbook
  calls one of the 13, by the record, and a changed count is a
  finding.
- Size: the two figures of `specs/0068` ruling I 3, at the
  phase's commit, beside part 2's 312200 and 460964.

## Acceptance

- P1 and P2: the tests pass on both targets; the gate passes;
  the core's budget is unchanged.
- P3: no untagged difference or refusal; the table by function
  and the tagged differences in the record; the size with its
  commit.

## How each phase runs

As `specs/0069`: a doc commit (rule GN), a design note, the
code, ONE dry run, a stop report, planning's reading, planning's
word, one logged run, the independent check, the record commit
local, STOP. A failed dry run needs a named fix before another.
A fault in a commit is fixed by a new commit. A word given by
message is handed to the independent check as a file. A message
check runs in its own command before a commit. A record
commit's message lists each file's sha256. The close-out pushes
main with no tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the carry; financial (8) | DONE 2026-12-18 (code 8a23e23, fixes 2e580f1 and 3dad53b, record 78d127b local; 136 functions, 20 classes; rulings A to E) |
| P2 | database (5) | DONE 2026-12-18 (code 14ab172, record 6c760de local; 141 functions, 21 classes; rulings F to H) |
| P3 | the reference run, the size | DONE 2026-12-19 (code bf48dee, cases 38cb7ce and 17b35c5, record 6fd15ef local; 134 cases, agree 79, differ 46, refused 9, all tagged; sizes 329936 and 478428; rulings H to K) |
| Close | the close-out push, no tag | DONE and PUSHED 2026-12-19 (main 6f23cdd; ruling L) |

## Out of scope

The documents, the Excel check and the release (part 4).
Functions outside the 89. Computed criteria in the database
functions. Array formulas, which keep their cached values. Any
change to the core.

## Planning ruling A: P1's design note and the word to code (2026-12-18)

Read: the doc commit 4aafe8d (three files, each hash equal to
planning's), the carry 80a6af9 (one file, comment lines alone;
`specs/0069` ruling M 1), and the design note whole (324 lines,
sha256 dac064eb...).

1. The module, the code shared with `PMT`, the equation, the
   signs and the type: accepted. `PMT`'s tests do not change and
   its results keep their bits.
2. `PV`, `FV`, `NPER`, `IPMT` and `PPMT`: accepted as the note
   has them, with two changes.
   - A rate of -1 or below giving `#NUM!` was read from Excel
     for `PMT` alone. For the other five it is a named choice,
     marked so in the module's doc, with a tagged case a
     function in P3.
   - `NPER` at a rate of 0 with a payment of 0 gives `#DIV/0!`,
     as the division it is, and not `#NUM!`. Planning's choice,
     tagged.
3. `NPV`: accepted as the note has it. An error in an area is
   returned, as the spec says, where Microsoft's text says it
   is ignored; a written text that is no number is `#VALUE!`
   where that text says ignored. Both are named choices with
   tagged cases. An error is chosen over a number because a
   wrong error is seen and a wrong number is not.
4. `IRR` and `RATE`, the method: accepted. Newton's method from
   the guess, settled at a change of 1e-7 within 20 steps, then
   three steps more at most.
5. `IRR` and `RATE`, a run that does not settle: changed from
   the note. Excel's method is not documented, so a run of this
   method that does not settle says nothing certain about
   Excel's. Such a run, and a run cut by a derivative of 0, a
   value that is not finite or a step to -1 or below, is
   refused under a new class, `iteration_not_settled`, appended
   last. No existing key moves. `#NUM!` stays where the
   documentation gives it whatever the method: `IRR` without
   one positive and one negative value.
6. A guess of -1 or below, a guess written empty read as 0, and
   `RATE` with a count of periods of 0 or below: accepted as
   named choices, tagged.
7. The other root: accepted as the note names it. The tagged
   cases of P3 include two sign changes from three guesses and
   `RATE` with two roots.
8. Overflow: accepted. Tests give 1E308 and -1E308 in each
   number argument of the eight. The independent check's table
   of them is asked for in the report: each argument, both
   values, the test's line.
9. The word to code: the 8 functions in one or two commits,
   then a driver made from `specs/0069` P3's, ONE dry run, and
   the stop report with the function count (136 expected), the
   classes' count (20), the tests on both targets, the core's
   budget and the counts over the 39 against the record's rows
   and P3's logged output of `specs/0069`, the 8's lines and
   the new class's taken out first.

## Planning ruling B: P1's dry run and one fix (2026-12-18)

Read: the doc commit 5964442 (the spec b451f2d9...), the code
commit 8a23e23 (the new module read whole, `RATE`'s derivative
worked by hand), the driver (sha256 5f4fb27b...) and dry run
1's log (1927 lines, sha256 211823bd...): 110 checks as
expected, 0 not, 0 FINDING lines, exit 0, 0 home paths.

1. Dry run 1's figures: 136 functions and 20 classes;
   `emend-calc` 320 tests, `calc-survey` 130 and `ref-survey`
   31 on both targets; the core's budget 456344; the counts
   over the 39 equal to the record's rows; no workbook calls
   one of the eight; 0 changed lines; the new class 0 in its 6
   lines.
2. The code follows ruling A. One point is changed by planning
   after reading the report, and it is a fault of ruling A 5,
   not of the code. A run cut by a step to -1 or below is
   refused. Planning worked three made-up cash flows by hand:
   -100 followed by three of 10, from the default guess, steps
   to -1.6 at once and is refused, though its one root is
   -0.424. A plain investment at a loss would be refused. The
   report's `RATE` of 48 payments from a guess of 0.5 is the
   same case.
3. The fix: a step that would reach -1 or below is replaced by
   a step half way from the rate to -1. It counts among the 20,
   and the run settles as before, by the size of the step taken.
   A run is still refused when it does not settle in 20, or
   when a derivative is 0 or a value is not finite. With one
   change of sign the root above -1 is the only one, so the
   fix reaches no other root there.
4. Tests for the fix: `IRR` of -100 and three of 10 from the
   default guess gives the root near -0.424 and `NPV` there is
   0; the report's `RATE` case settles on the rate its payment
   came from; a run that still does not settle is refused.
5. The tolerance asserts of the report's point 1 and the
   refusals of its point 3 are accepted. The overflow table is
   accepted: 38 arguments, each with both values.
6. Next: the fix and its tests in one commit, named. The driver
   changes only for the new commit, the test count and its one
   corrected note line. Then a second dry run and the stop
   report; no logged run before planning's word.

## Planning ruling C: P1's second dry run and a second fix (2026-12-18)

Read: the doc commit 787af7a (the spec eec39867...), the fix
2e580f1 (three changed lines of code in the module, and its
tests), the second driver (sha256 ec3f8876...) and dry run 2's
log (1947 lines, sha256 f7cb9df8...): 115 checks as expected, 0
not, 0 FINDING lines, exit 0, 0 home paths. Tests 321, 130 and
31 on both targets; the other figures are dry run 1's.

1. The fix is what ruling B 3 asked for and is accepted.
2. Planning then worked the method by hand near -1, as it
   should have before ruling A. A run can settle where there is
   no root. `IRR` of -100 and three of 10 from a guess of
   -0.9999999 takes one step smaller than 1e-7 and stops, at a
   rate where the sum is about 4e21 and not 0. The step is
   small there because the sum and its slope are both huge, not
   because the sum is near 0. This is in the method as the
   note had it, before the fix as after. It needs a guess a
   hair above -1, but the result is a wrong number given with
   no sign.
3. The second fix: a settled run gives its rate only when the
   sum there is small beside its own terms. With the rate
   reached, the function's value must be at most 1e-8 times the
   sum of the absolute values of its terms (for `IRR` each
   value times its discount; for `RATE` the three terms of the
   equation divided by the growth). Otherwise the run is
   refused as `iteration_not_settled`. At a root reached by the
   three last steps the ratio is near 1e-16, so no run that
   found a root is refused.
4. Tests: the case of item 2 is refused; every test that
   settles today still settles to the same value; a `RATE` case
   from a guess a hair above -1 is refused or reaches its root.
5. Next: the second fix and its tests in one commit, named. The
   driver changes only for the new commit and the test count.
   Then a third dry run and the stop report; no logged run
   before planning's word.

## Planning ruling D: P1's third dry run and the word (2026-12-18)

Drafted outside the tree, because the tip must not move before the
logged run; written into the spec with P1's verification.

Read: the doc commit 0313512 (the spec 9fca7d68...), the second
fix 3dad53b (the module's changed lines and its test), the third
driver (sha256 493d240f...) and dry run 3's log (1966 lines,
sha256 8c6138bf...): 120 checks as expected, 0 not, 0 FINDING
lines, exit 0, 0 home paths.

1. Dry run 3's figures: 136 functions and 20 classes;
   `emend-calc` 322 tests, `calc-survey` 130 and `ref-survey` 31
   on both targets; the core's budget 456344; the counts over
   the 39 equal to the record's rows; 0 changed lines.
2. The second fix is what ruling C 3 asked for and is accepted.
   A run whose terms are all 0 is refused: accepted. The rate
   is worked as before and only passes or fails the last check,
   so no settled value moves.
3. Planning worked the finished method by hand on fourteen
   made-up cash flows. Thirteen give their root, or are refused
   where there is none. One is a limit: -100 followed by 240 of
   1, from the default guess, does not settle in 20 steps and is
   refused, though it has a root near 0.0077. The first step
   goes far below 0 and the run creeps back. The refusal keeps
   the cached value, so nothing wrong is written. It is accepted
   for P1 as a stated limit and carried:
   - P3's first commit states it in the module's doc;
   - P3's cases include `IRR` and `RATE` over 120 and 240
     periods, with the default guess and with a near one,
     tagged;
   - part 4's Excel values decide whether the method is widened.
4. The report says the fix was "stashed" for a print. The stash
   list is empty now. P1's report states how it was done;
   `git stash` is not used in this repository.
5. The word: ONE logged run at the tip 3dad53b, with the third
   driver as it is, into a new run directory. Then the
   independent check (the spec, P1's diff, the draft report, the
   logs and this word as a file), the record commit in
   `records/logs/m12p3-p1` with each file's sha256 in its
   message, and stop. Nothing is pushed.

## Planning verification: P1 (2026-12-18)

From primaries, not from the report.

- The record commit 78d127b holds 13 files in
  `records/logs/m12p3-p1`; each file's sha256 is in its message
  and equals the file's. The message is ASCII with one trailer
  line. The tree is clean, 9 commits ahead of the remote, the
  stash list empty. Nothing is pushed.
- The record's `run.log` (sha256 a6ce6379...) is byte for byte
  the run directory's: 120 checks as expected, 0 not, 0 FINDING
  lines; the run ended 2026-12-18T19:45:26Z. Its counts are dry
  run 3's.
- The record's files hold 0 home paths and 0 temporary paths;
  the one address in them is the trailer's.
- The independent check was read whole: question 1 PARTLY, 2
  YES, 3 PARTLY. It got ruling D as a file (sha256
  be83d802...). Its question 3 points are README wording, fixed
  before the commit as the report lists. Its points for planning
  are ruled in E.
- A first record commit failed the privacy scan on a temporary
  path inside the check's answer and was amended while local;
  the record gives the path as `<scratchpad>` and its header
  says so. The range scan then gave 9 commits, 0 findings.
- The implementing session used `git stash` once for a before
  and after print (ruling D 4). Nothing was lost; it has
  recorded the rule and copies a file aside in future.

## Planning ruling E: the check's points, and P2's start (2026-12-18)

1. Points 1 and 2 (the class's doc comment still names a step
   to -1 or below; a test comment says both `RATE` cases
   settled): comments alone, corrected in P2's first commit.
2. Ruling D 3's sentence in the module's doc (the long flow
   that is refused) goes in that same commit, earlier than D 3
   said. Its tagged cases stay P3's.
3. Point 3 (a check's label reads "the 6"): corrected in P2's
   driver.
4. Point 4 (the overflow table gives `IRR`'s values both
   extremes in one area): noted, no change.
5. Point 5: a written value in `IRR`'s array place that is a
   text or a logical is skipped, and the call gives `#NUM!`. It
   stays, as a named choice: P2's first commit adds a test that
   states it, and P3 gives it a tagged case.
6. P1 is done. P2 starts with that one carry commit, then the
   database design note outside the tree, and stops for
   planning's reading.

## Planning ruling F: P2's design note and the word to code (2026-12-18)

Read: the doc commit ff7238e (two files, each hash equal to
planning's), the carry 5bf3a5e (comment lines and three asserts,
no code), and the database design note whole (375 lines, sha256
bf773ad1...).

1. A correction to ruling D 3, planning's slip: the root of -100
   followed by 240 of 1 is near 0.0088 (0.00877009..., worked
   again by planning), not 0.0077. Planning had not printed the
   figure before writing it. The module's doc has the right one.
2. The module, the reuse of `SUMIF`'s criteria reader, the areas
   read to their cells in use, the graph's edges and the cost:
   accepted.
3. The new class `computed_criterion`, appended last, 21 classes:
   accepted, for a criteria header that is no field name, or is
   empty, with a condition under it. With no condition under it
   the column takes no part.
4. The marks. Planning read Microsoft's pages for `DSUM` and
   `DCOUNT` on 2026-12-18. They give: the field as a label in
   quotation marks or a position number; `DCOUNT` counting every
   record that passes when the field is left out; a criteria
   range holding "at least one column label and at least one
   cell below the column label"; a blank line below the labels
   taking the whole column. They do not give the rule that a
   bare text matches as a prefix, nor the form for an exact
   match. Those two stay as the note has them, but as named
   choices, marked so in the module's doc, each with a tagged
   case.
5. Changed from the note: a criteria area of the header row
   alone, one cell included, gives `#VALUE!` and does not pass
   every record. The page asks for a cell below the label, and a
   wrong error is seen where a wrong number is not. A named
   choice, tagged.
6. `DCOUNT` with a field skips an error, as `COUNT` does:
   accepted as a named choice, tagged. The spec's sentence on an
   error returned is for the four that take the numbers.
7. The note's other choices (its section 12, items 1 to 4, 6
   and 10 to 12) are accepted as named choices, each stated by a
   test and tagged in P3.
8. The note's section 11 (P3's planting of several rows) is
   P3's, ruled with P3's note.
9. Tests: the plan of 20 is accepted, with item 5's case added
   and 1E308 and -1E308 in the field for each of the five. The
   stop report holds the table the note describes.
10. The word to code: the five in one or two commits, a driver
    made from P1's with ruling E 3's label corrected, ONE dry
    run, and the stop report: the function count (141
    expected), the classes' (21), the tests on both targets, the
    core's budget, and the counts over the 39 against the
    record's rows and against P1's logged output, the five's
    lines and the new class's taken out first.

## Planning ruling G: P2's dry run and the word (2026-12-18)

Given by message before the logged run, from a draft outside the
tree, and written here after it. The check was handed the
message's text as a file (sha256 67f1209f...).

1. Read from primaries at 14ab172 (parent 955d3b0, 13 ahead of
   origin e17b4d4, tree clean): database.rs whole, its tests
   whole (each value worked by hand from the grid), the diff of
   the other eight files, and the dry run's log (sha256
   f9f3a94b..., 1944 lines, 111 as expected, 0 not, 0 FINDING,
   0 home paths). 141 functions, 21 classes, 342 + 130 + 31
   tests on both targets, nine PASS, budget 456344. The --whole
   output (02ff07cf..., 2036 lines) less the five's 40 lines and
   `computed_criterion`'s 6 is byte-equal to P1's logged output
   (1990 lines); the six class lines are 0.
2. The word: ONE logged run with the dry run's driver, changed
   only in its name and what a logged run must change. No code
   change. Then the independent check, then the record commit
   under records/logs/m12p3-p2, each file's sha256 in its
   message, the privacy scan over the record's files before the
   commit. Local only. Then stop and report.
3. Carried to P3's code commit, not changed now: the criteria
   rows are read in order, so a row with no condition (or an
   area past its rows in use) takes every record before a later
   row is read, while a computed criterion or an unread date
   text in an EARLIER row is refused. No order gives a wrong
   value; a refusal there is the stricter answer. State this in
   the module doc and add one test of both orders. Mark [C].
   (The clause on an area past its rows in use is wrong; see
   ruling H 1.)
4. Notes (a), (b) and (c) of the stop report are accepted as
   written: a database of one cell is read as an area; a
   defined name in an array place names its sheet; a criteria
   area past its sheet's rows in use takes every record.
5. P3's tagged cases gain: the empty text as a condition, the
   logical and number headers, `DCOUNT` with no field over a
   whole column, and item 3's two orders.

## Planning verification: P2 (2026-12-18)

Read from primaries at 6c760de (parent 14ab172, 14 ahead of
origin e17b4d4, tree clean, nothing pushed).

- The record holds 8 files under records/logs/m12p3-p2; each
  file's sha256, computed by planning, is in the commit's
  message. run.log is byte-equal to the run directory's and
  design-note.md to the note planning read.
- The logged run: sha256 6a475671..., 1944 lines, 111 as
  expected, 0 not, 0 FINDING, exit 0, ended 22:53:58Z, 0 home
  paths.
- The record's files hold no home or scratch path and are
  ASCII; the one address in them is the trailer's. The commit
  message is ASCII with no session line. The stash list is
  empty.
- The independent check answers YES (three notes), YES and
  PARTLY. Its note (c) is right and is ruling H 1. Its notes (a)
  and (b) rest on the design note, which it was not given: the
  array places are the note's item 11, accepted in ruling F 7,
  and the plan of 20 is the 19 database tests and the graph
  test. Its question 3 points were fixed in the README before
  the commit or rest on files the record holds.

## Planning ruling H: ruling G 3 corrected, and P3's start (2026-12-18)

1. Planning's slip, found by the independent check: ruling G 3
   says an area past its rows in use takes every record "before
   a later row is read". The code decides that case before any
   row is read, so an earlier row's computed criterion or
   unread date text is not refused there. Planning had read the
   lines and worded the item wrongly.
2. The rule, replacing G 3, a code change in P3's code commit:
   a criteria row with no condition takes every record wherever
   it stands. The rows in use are all read; a refusal met in a
   row (a computed criterion, a date text not read, today not
   given) is kept and raised only when no row is without a
   condition. An area past its rows in use stays as it is. So
   no order of rows changes the answer. Worked on the tests'
   grid: a header that is no field over a condition and then an
   empty row gives 6 by `DCOUNT` with no field in either order
   (one order is refused at 14ab172), and the same header and
   condition with no empty row stays refused. Mark [C]; one
   test of both orders and of the area past its rows in use.
3. P3's code commit also carries ruling E 5's tagged case (a
   text given to `IRR`) and ruling G 5's.
4. P3 starts with a design note, read by planning before any
   code: the cases file's plan (six cases at least a function,
   a tagged case for every named choice of rulings A, E 5, F
   and G 5, `IRR` and `RATE` at 120 and 240 periods, a second
   root), the several-row form for the cases tool (the P2
   note's section 11), what an iterated value's last digits may
   do under the comparison of 15 digits, and the size figures'
   commands. No code before planning's word.

## Planning ruling I: P3's design note and the word to code (2026-12-18)

Read: the doc commit 8cc4e9a (two files, each hash equal to
planning's) and P3's design note whole (355 lines, sha256
84bc517f...).

1. Ruling H 2's change as the note's section 1 has it, with its
   doc paragraph and its test of four cases: accepted.
2. The cases file's plan (131 cases and the two controls, six
   at least a function) and the tags of section 3: accepted.
   The one choice with no case, a defined name in an array
   place, stays with its unit test and is named as a limit in
   the record.
3. The block form of section 4 is accepted in place of the P2
   note's section 11, in the cases module alone, with two
   points added:
   a. A case that means an area past the sheet's rows in use
      names rows past the greatest row that any case's row, any
      second row or any block writes. The file's test states
      it; the note's 1000 rows hold only while no case of the
      file has a second row.
   b. The cases of the first two files read as before, by a
      test. The driver also compares the sha256 of the workbook
      written from each of those two files with the one
      `specs/0069` P4's logged run printed, if that log holds
      it, and says so if it holds none.
4. Section 5: each value case of `IRR` and `RATE` is compared
   as it is; the ten twins under `ROUND` to 12 places are
   accepted, untagged. No case is rounded in place of being
   compared. A direct difference whose twin agrees is listed
   for a cause tag after the run; a twin that differs is a
   finding.
5. Section 6's expected causes stay listed and untagged until
   a run has shown them. Sections 7 to 9 (the refusals, the
   size, the counts over the 39 byte-equal to P2's logged
   output): accepted.
6. Two commits, emend-calc's and then calc-survey's: accepted.
7. The word to code: the two commits, the driver made from
   `specs/0069` P4's, ONE dry run with LibreOffice's one run,
   and the stop report: the table by function; agree, differ
   and refused, each split tagged and untagged; the twins; the
   two sizes beside 312200 and 460964; the budget; the tests on
   both targets; the counts over the 39. No logged run before
   planning's word.

## Planning ruling J: P3's dry run, the tags by cause, one case fixed (2026-12-19)

Read: the doc commit ac9a1e6 (hash equal to planning's), bf48dee
(ruling H 2's change, read whole), 38cb7ce (the cases file,
sha256 18c29cf8..., 134 cases and two controls), the driver
(sha256 7c3c2458...) and dry run 1's log (2701 lines, sha256
02b92c28...): 142 checks as expected, 0 not, 15 FINDING lines,
exit 0, 0 home paths. Each of the 15 is a difference with no
tag; ruling I 5 expected such lines.

1. Dry run 1's figures: agree 78, differ 47 (32 tagged, 15 not),
   refused 9 (all tagged, the nine the file is written to
   reach); tests 343, 133 and 31 on both targets; the core's
   budget 456344; the output over the 39 equal to P2's byte for
   byte; the sizes 329936 without `recalculate` and 478428 with
   it, beside 312200 and 460964. The workbooks written from the
   first two files have the sha256 their own logged runs
   printed.
2. Planning read each of the 47 differences and the 9 refusals
   with both values. In none does `emend-calc` leave the rule
   its design note or a ruling states. No code changes.
3. Eight of the 15 are values that part in the 12th to 15th
   digit. Planning worked each formula at 50 digits:

   | Case | The value at 50 digits, cut |
   |---|---|
   | pv-1, pv-4 | 772.17349291848125 |
   | fv-1 | 32775.869361292529 |
   | npv-1, npv-2 | -19.124376750221979 |
   | ipmt-2 | -292.44712990936556 |
   | irr-1 | 0.088963394693349935 |
   | rate-1 | 0.0080529819239060342 |

   `emend-calc`'s value is the nearer in each, right to 15
   digits or more; LibreOffice's leaves it between the 12th
   digit and the 15th. The cause is LibreOffice's arithmetic.
4. The 15 by cause, one tag a case:

   | Tag | Cases | LibreOffice's side |
   |---|---|---|
   | `LO-precision` | pv-1, pv-4, fv-1, npv-1, npv-2, ipmt-2, irr-1, rate-1 | a value that parts between the 12th digit and the 15th |
   | `LO-error-order` | pv-6 | a later argument's error first |
   | `LO-error-kind` | ipmt-3, ppmt-4 | another error value for the same condition |
   | `LO-boolean-cell` | npv-3, dmin-3 | a logical in a cell taken as a number |
   | `LO-direct-argument` | npv-8 | an error for a written logical and number text |

   The fifteenth, dcount-2, is a planting error: its field
   names an empty cell of the block. It is changed to name the
   header cell it meant, and is expected to agree.
5. The eight direct cases of `IRR` and `RATE` that carry a
   choice tag and differ while their twins agree (irr-3, 6, 9,
   12 and rate-3, 5, 9, 12) keep their choice tags; the record
   lists them as differences of the last digits.
6. Carried to part 4, not changed now: at the roots 0.1 and 0.2
   of the two-root flows `emend-calc`'s value is off in the
   15th or 14th digit (irr-3 0.1000000000000013, rate-5
   0.1000000000000067). Excel's values there decide whether the
   last steps of the method change.
7. The tagged differences of the database cases stand as
   named choices for part 4. Of note for it: `DCOUNT` with no
   field over whole columns (1048572 beside LibreOffice's 3)
   and past the rows in use (996 beside 3), and the criteria
   header that is no field (6 or refused beside `#VALUE!`).
8. The fix, named: one commit to the cases file alone, the
   five cause tags added to its header and to the 14 cases of
   item 4, and dcount-2's field. Then ONE more dry run with the
   same driver, changed only where the file's hash and counts
   need it. Expected: agree 79, differ 46 and refused 9, each
   all tagged; 0 FINDING lines. Then the stop report. No logged
   run before planning's word.

## Planning ruling K: P3's dry run 2 and the word (2026-12-19)

Given by message before the logged run, from a draft outside the
tree, and written here after it.

1. Read from primaries at 17b35c5 (parent 1479a59, 20 ahead of
   origin e17b4d4, tree clean): the doc commit 1479a59 (hash
   equal to planning's), the tags commit (14 case lines changed
   in the tag alone, each from - to ruling J 4's; dcount-2's
   field alone; 21 comment lines; the file's test in 0069's
   form with the five causes) and dry run 2's log (sha256
   7682a088..., 2835 lines, 151 as expected, 0 not, 0 FINDING,
   exit 0, 0 home paths). Agree 79, differ 46 and refused 9,
   each all tagged; tests 343, 133 and 31 on both targets;
   budget 456344; the output over the 39 P2's byte for byte;
   sizes 329936 and 478428.
2. A slip of planning's: the message giving ruling J carried a
   sentence the spec's J 8 lacks, that the file's test may take
   the form of 0069's if it forbids a cause tag. The tags
   commit's second file rests on that sentence; it is accepted
   here.
3. The word: ONE logged run with dry run 2's driver, a byte
   copy under the logged run's name. No code change. Then the
   independent check, then the record commit under
   records/logs/m12p3-p3, each file's sha256 in its message,
   the privacy scan over the record's files before the commit.
   Local only. Then stop and report.
4. The record's README names: the table by function; the 46
   differences and 9 refusals by tag; the ten twins; the two
   sizes with their commit; the limit with no case (a defined
   name in an array place); and what is carried to part 4
   (rulings J 6 and J 7).

## Planning verification: P3 (2026-12-19)

Read from primaries at 6fd15ef (parent 17b35c5, 21 ahead of
origin e17b4d4, tree clean, nothing pushed).

- The record holds 10 files under records/logs/m12p3-p3; each
  file's sha256, computed by planning, is in the commit's
  message. run.log is byte-equal to the run directory's.
- The logged run: sha256 f50a6c3e..., 2835 lines, 151 as
  expected, 0 not, 0 FINDING, exit 0, ended 00:50:10Z, 0 home
  paths. Its figures are dry run 2's.
- The record's files hold no home, scratch or mount path, are
  ASCII, and their one address is the trailer's. The check
  found the repository's absolute path on one line of the
  failed gate's log; the record's copy has `<home>` there and
  the README states the substitution. The commit message is
  ASCII with no session line. The stash list is empty.
- The independent check answers YES, YES and PARTLY. Its points
  on the README were fixed before the commit or name sources
  outside the record. Two of its notes are for planning: the
  file has 134 cases where the note planned 131, which ruling
  J read and accepts; and `E5-irr-text` is planted with a text
  alone, the logical staying with its unit test.
- The range e17b4d4..6fd15ef: 21 commits, 50 files, one
  identity (the noreply address), messages ASCII with no
  session line, no added line with a home, scratch or mount
  path.

Carried to part 4: rulings J 6 and J 7, the Excel check of the
three cases files, and a case for a logical given to `IRR`.

## Planning ruling L: the word for the close-out push (2026-12-19)

Given by message from a draft outside the tree, and written
here after the push.

Read: the doc commit 6f23cdd (the spec 8fe95271... and ROADMAP
466b1f44..., two files). The range e17b4d4..6f23cdd holds 22
commits, no merge, and changes 50 files. Its messages are ASCII
with no session line, its one identity is the noreply address, and
no added line holds a home, scratch or mount path.

1. This is planning's word for one `git push origin main`, no tag,
   carrying the 22 commits e17b4d4..6f23cdd. It is not the
   authorisation. The push runs only after the maintainer types the
   authorisation in the implementing session.
2. Preconditions, checked in the same script before the push: the
   tip is 6f23cdd5033b986a6c17baca896d732e1b6a1f19, the tree is
   clean, the remote main is
   e17b4d4ea6f24f90c300b1842121f57168280181, and the privacy scan
   of `scripts/privacy.sh` over the range e17b4d4..6f23cdd
   (identities, messages, paths, blobs) prints 0 findings. Any
   other result is a stop, with no push.
3. After the push: read back the remote main (6f23cdd), the tag
   v0.3.0 still on abe0c19, and the ci and msrv runs for 6f23cdd
   to their conclusion.
4. No new commit. The pre and post output stays in a phase
   directory outside the tree (<scratch>/m12p3-close); report the
   files' sha256 and the run ids. No independent check is needed:
   no product changes after P3's.

## Planning verification: the close-out (2026-12-19)

Read from primaries, not from the report.

- The maintainer typed "Push main" in the implementing session
  at 2026-12-19T02:38:57Z (its transcript, a typed line, not a
  message). The push script's header is 02:39:00Z.
- The push log (`<scratch>/m12p3-close/close.log`, 9590138e...)
  shows ruling L 2's preconditions met in the same script: the
  tip 6f23cdd, the remote main e17b4d4, and the privacy scan
  with 22 commits, 3923 blobs and 0 findings, repeated by the
  pre-push hook. The push prints `e17b4d4..6f23cdd  main ->
  main` and exit 0. The log holds no home path.
- Planning's own `git ls-remote` reads main at
  6f23cdd5033b986a6c17baca896d732e1b6a1f19 and the tag `v0.3.0`
  at abe0c19cbfa3519fc7c9745fdfba6959b3cd0caf. No tag is new.
- Planning's own read of the runs for 6f23cdd: `ci` 50433395145
  success, `msrv` 50433395150 success.
- The script's sha256 is 92b0caba..., as reported. The local
  tree was clean at 6f23cdd.

Part 3 is DONE and PUSHED. Rulings J 6 and J 7 and the case for
a logical given to `IRR` go to part 4.
