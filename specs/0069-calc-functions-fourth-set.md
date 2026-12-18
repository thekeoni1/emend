# 0069: Milestone 12 part 2, functions, fourth set

Status: written 2026-12-18 under Milestone 12's decisions, which
the maintainer approved 2026-12-17 in the planning session (the
list of 89 by name, `NOW` by the caller's date and time, proof
as for 0.3.0). It takes no new decision. Follows
`specs/0068-calc-functions-third-set.md`.
DONE and PUSHED 2026-12-18 (main e17b4d4; ruling N and the
close-out verification below).

Part 2 gives `emend-calc` 31 more of the 89: text, date and
time, and lookup. After it 128 functions are implemented.

## Goal

1. Implement the fourth set, 31 functions.
2. Prove each against the pinned LibreOffice image on a file of
   fictional cases, as part 1's P3 did.
3. Measure the size.

Part 2 writes no document sentence and releases nothing. No
sentence about these functions cites Excel before part 4.

## The fourth set

- Text (14): `CONCATENATE`, `RIGHT`, `MID`, `FIND`, `SEARCH`,
  `SUBSTITUTE`, `REPLACE`, `REPT`, `EXACT`, `PROPER`, `CHAR`,
  `CODE`, `CLEAN`, `T`.
- Date and time (11): `NOW`, `HOUR`, `MINUTE`, `SECOND`, `TIME`,
  `TIMEVALUE`, `DAYS360`, `WORKDAY`, `WEEKNUM`, `YEARFRAC`,
  `DATEDIF`.
- Lookup (6): `HLOOKUP`, `LOOKUP`, `COLUMNS`, `ADDRESS`,
  `INDIRECT`, `HYPERLINK`.

## Rules every phase keeps

- A function follows the rules the 97 follow: the coercion of
  `specs/0062`, the array-argument rule of `specs/0063` ruling
  I, an error argument returned, a refusal under a counted
  class where a rule is not implemented.
- A rule taken from Microsoft's documentation is named as such
  in the design note. A rule that is not documented is a named
  choice: stated by a test, given a tagged case, decided by
  part 4's Excel values.
- A rule that depends on the machine's region or code page is
  not guessed. The forms that mean one thing everywhere are
  read and the rest are refused under a counted class, as
  `specs/0064` decision 3 has it for date texts.
- `emend-calc` depends on emend alone and holds no `unsafe`.
  The core is not touched.

## Text (P1)

The first commit is the carry of `specs/0068` ruling J 1: the
two `SUBTOTAL` tests and the `MODE` case.

- A text argument is the value as `&` writes it, as the seven
  text functions of `specs/0064` read theirs.
- Counting: `RIGHT`, `MID`, `REPLACE` and the positions `FIND`
  and `SEARCH` take and give count characters as `LEFT` does.
  For a character outside the basic plane that is a named
  choice.
- `FIND` matches case and takes no wildcard. `SEARCH` ignores
  case and takes `?`, `*` and `~`. Both take a start position
  and give `#VALUE!` when nothing is found or the start is out
  of range.
- `SUBSTITUTE` replaces every occurrence, or the one its fourth
  argument names. `REPLACE` works by position and length.
- `REPT` gives `#VALUE!` for a negative count and for a result
  longer than 32767 characters.
- `EXACT` compares case. `PROPER` puts the first letter after
  any character that is no letter in upper case and the rest in
  lower case.
- `CHAR` and `CODE` depend on the machine's code page above
  127. From 1 to 127 they are ASCII. The design note proposes
  the rule above 127 and it is a named choice.
- `CLEAN` removes the characters 0 to 31. `T` gives a text as
  it is, the empty text for any other value, and an error as
  itself.
- `CONCATENATE` joins its arguments as `&` does.
- Tests on both targets: each function, each argument rule,
  each error it returns.

## Date and time (P2)

- `NOW` takes the caller's date and time, whole. `TODAY` keeps
  taking its date alone. Without a date given `NOW` is refused
  under `TODAY`'s class. A formula that calls `NOW` is fed by
  every edit, as one that calls `TODAY` is, and leaves the list
  of functions that keep a formula.
- `HOUR`, `MINUTE` and `SECOND` read the fraction of a serial
  number. The design note states the rounding at a second's
  edge; it is a named choice.
- `TIME` takes hours, minutes and seconds outside their ranges
  and rolls them over; its result is below 1.
- `TIMEVALUE` reads the time forms that mean one time
  everywhere, with or without a date before them, and refuses
  the rest under the date reader's class.
- `DAYS360` takes both methods. `WORKDAY` takes the optional
  holidays as `NETWORKDAYS` does. `WEEKNUM` takes the return
  types 1, 2, 11 to 17 and 21.
- `YEARFRAC` takes the bases 0 to 4. Basis 1 has no documented
  formula; the design note states the one it uses and it is a
  named choice.
- `DATEDIF` takes the units Y, M, D, MD, YM and YD and gives
  `#NUM!` when the start is after the end. MD and YD are named
  choices.
- Tests on both targets, the two date systems included.

## Lookup (P3)

- `HLOOKUP` is `VLOOKUP` across rows and shares its code;
  `VLOOKUP`'s tests do not change.
- `LOOKUP` takes the vector form and the array form, matches
  as an approximate `MATCH` does, and gives `#N/A` below the
  first value.
- `COLUMNS` is `ROWS` across columns.
- `ADDRESS` gives the reference's text for its row, column,
  kind of reference (1 to 4), style (A1 or R1C1) and sheet
  name, quoted as emend's writer quotes a sheet name.
- `HYPERLINK` gives its second argument, or its first when
  there is one alone. It follows no link.
- `INDIRECT` reads a text as a reference in the A1 style: a
  cell, an area, a sheet-qualified one, a defined name. It
  takes the lexer's and the parser's reading of that text and
  no other. The R1C1 style, a reference into another workbook
  and a text that reads as no reference are `#REF!` or a
  counted refusal, as the design note proposes.
- The graph cannot see what `INDIRECT` reads. It is treated as
  `OFFSET` is: a formula that calls it is fed by every edit,
  and a cell it reaches that is not yet computed is refused as
  `OFFSET`'s is. `INDIRECT` leaves the list of functions that
  keep a formula. The design note states each place `OFFSET`'s
  treatment is used and how `INDIRECT` joins it.
- Tests on both targets; the recalculation tests cover a
  formula fed through `INDIRECT`.

## The reference run and the size (P4)

As `specs/0068` P3 and its rulings G and H: a second file of
fictional cases, at least five a function for the 31, one
tagged case at least for every named choice, the same
generator, route, comparison and controls, and tags by cause
for the differences LibreOffice is known to have. An untagged
difference or refusal is a finding for planning.

- `NOW` and `TODAY` cases are given one fixed, fictional date
  and time on both sides; the design note states how
  LibreOffice is given it, or that such cases are compared by
  their parts alone.
- The counts over the 39 with no date given equal the record's
  rows. With `INDIRECT` and `NOW` no longer keeping a formula,
  a changed count is expected only in cells that call them; the
  run names each changed key and its count before and after.
- Size: the two figures of `specs/0068` ruling I 3, at the
  phase's commit.

## Acceptance

- P1 to P3: the tests pass on both targets; the gate passes;
  the core's budget is unchanged.
- P4: no untagged difference or refusal; the table by function
  and the tagged differences in the record; the size with its
  commit.

## How each phase runs

As `specs/0068`: a doc commit (rule GN), a design note, the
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
| P1 | the carry; text (14) | DONE 2026-12-18 (docs 953ca91, 616fbb5; carry 4fbb582; code 27da055; record 6b5edef, local; 111 functions; tests 283 on both targets; budget 456344; corpus counts unchanged, the new class `code_page_not_read` 0; `records/logs/m12p2-p1/`; rulings A to C) |
| P2 | date and time (11) | DONE 2026-12-18 (docs f7ff44d, ccf74ae; carry c6c4eb1; code 059f744; record cb24375, local; 122 functions; tests 293 on both targets; budget 456344; corpus counts unchanged, no workbook calls `NOW`; `records/logs/m12p2-p2/`; rulings C to F) |
| P3 | lookup (6) | DONE 2026-12-18 (docs 6ed1845, 65fd4dc; carry 9f8e11a; code 1b5fa95, 5e4c0a0; record 557cf92, local; 128 functions, 19 classes; tests 307 on both targets; budget 456344; corpus counts unchanged, the new class `reference_style_not_read` 0; `records/logs/m12p2-p3/`; rulings F to I) |
| P4 | the reference run, the size | DONE 2026-12-18 (docs 93e10e1, fb8d6ad, 38f8e33; carry f889914; cases and tool 25afd09, tags 95f27a9; record 0db41e5, local; 281 cases: agree 224, differ 44 tagged, refused 11 tagged; size 312200 and 460964; `records/logs/m12p2-p4/`; rulings I to M) |
| Close | the close-out push, no tag | DONE 2026-12-18 ("push main" typed in the implementing session after ruling N; 11d5812..e17b4d4, 24 commits, 3909 blobs, 0 findings; `ci` 50352908321 and `msrv` 50352908523 success; no tag) |

## Out of scope

The last 13 of the 89 (part 3). The documents, the Excel check
and the release (part 4). Functions outside the standard's
list. Array formulas, which keep their cached values. Any
change to the core.

## Planning ruling A: P1's design note and the word to code (2026-12-18)

Read: the doc commit 953ca91 (three files, each hash equal to
planning's), the carry 4fbb582 (two test files, 60 lines added,
no code), and the design note whole (340 lines, sha256
48bb4998...). The carry's `MODE` case stays a unit test; its
line in a cases file goes to this part's file at P4.

1. Counting: accepted as proposed. `RIGHT`, `MID`, `REPLACE` and
   the positions of `FIND` and `SEARCH` count characters as
   `LEFT` does. Named choice 1 stands, one tagged case a
   function. The stale comment on `LEFT`'s helper is corrected
   in the code commit.
2. `CHAR` from 128 to 255 and `CODE` of a first character above
   U+007F are refused under the new class `code_page_not_read`,
   appended after `cycle`. No existing key moves or changes its
   name. The dry run shows the corpus counts equal to the
   record's under every existing key and prints the new key's
   count. Windows-1252 is not taken: a Mac reads those codes
   otherwise.
3. `SEARCH`: accepted with one condition. `criteria::pattern`
   takes the fold argument, and `wildcard`, `MATCH` and the
   criteria keep their behaviour and their tests unchanged. The
   new prefix match must not cost the text's length squared.
   When the pieces before the first `*` match at a start and
   the rest then fails, no later start can match, so the search
   ends there. A test runs a pattern of several `*` that does
   not match against a text of 32767 characters.
4. `FIND` and `SEARCH` with an empty `find`: changed from the
   note. The result is `start` when `start` is at most the
   length plus 1, so both texts empty give 1 and an empty
   `find` in a text of 3 with a start of 4 gives 4. A start
   past that is `#VALUE!`. The documentation's two sentences
   do not settle these cases. This is planning's choice,
   tagged, and part 4's Excel values decide.
5. Lengths: accepted. `REPT` gives `#VALUE!` past 32767 units,
   checked before the text is built. `CONCATENATE` is cut as
   `&` is. `SUBSTITUTE` and `REPLACE` give `#VALUE!`. Each
   choice has its tagged case at the edge.
6. `PROPER`, `EXACT`, `CLEAN`, `T`, `SUBSTITUTE`'s and
   `REPLACE`'s other choices, and the argument limits: accepted
   as the note has them.
7. Added tests: a count, a start and an instance of 1E308 and
   of -1E308 in each function that takes one, with no overflow
   and no allocation by the count; `CHAR` of 65.9; `MID` and
   `REPLACE` with a start of 0.5.
8. The word to code: the 14 functions in one or two commits,
   then a driver made from `specs/0068` P1's, ONE dry run, and
   the stop report. The report gives the function count (111
   expected), the tests on both targets, the core's budget, and
   the corpus counts.

## Planning ruling B: P1's dry run and the word (2026-12-18)

Read: the doc commit 616fbb5 (the spec 64685da2...), the code
commit 27da055 (eight files under `crates/emend-calc/src`, read
whole), the driver (sha256 ae52ceed..., its dry copy byte-equal)
and dry run 1's log (1652 lines, sha256 7e252a8e...): 99 checks
as expected, 0 not, 0 FINDING lines, exit 0, 0 home paths.

1. The code is accepted as ruling A has it. `pattern` keeps its
   signature and calls `pattern_by`; that meets A 3. The new
   class is last in the list, after `name_area`; A 2's "after
   `cycle`" meant the end, and no key moves.
2. Dry run 1's figures: 111 functions; `emend-calc` 283 tests,
   `calc-survey` 124 and `ref-survey` 31 on both targets; the
   gate's nine steps PASS; the core's budget 456344, unchanged;
   the counts over the 39 equal to the record's rows (written
   by Excel 1640 1633 3 2 2 0, all 263528 263043 175 277 3 30);
   118 new lines, each 0 or unproven; the rest equal to
   `specs/0068` P3's logged output byte for byte; the new class
   0 in each of its 6 lines.
3. This is the word for ONE logged run: the same driver,
   unchanged (sha256 ae52ceed...), at 27da055, in a new run
   directory. A result other than 99, 0 and 0 is a stop with
   no record commit.
4. Then the independent check, given this ruling as a file, the
   spec, the diff 4fbb582..27da055, the draft report and the
   logs. Then the record commit, local, under
   `records/logs/m12p2-p1/`: the logged run's log, dry run 1's
   log, the driver, the design note, the check and a README.
   Its message lists each file's sha256. Then STOP.

## Planning verification: P1 (2026-12-18)

Read from primaries, not from the report.

- The record commit 6b5edef holds six files under
  `records/logs/m12p2-p1/`; each file's sha256 equals the
  message's line. `run.log` (3e584350...) is byte-equal to the
  run directory's. No file holds a home path. The design note
  holds two lines with accented letters, its examples for
  `PROPER`; the other five files are ASCII.
- The logged run, 2026-12-18T13:03:49Z to 13:16:43Z at 27da055
  with the driver ae52ceed...: 99 as expected, 0 not, 0 FINDING
  lines, exit 0, 0 home paths.
- The figures are ruling B 2's. The log shows 111 through the
  test that asserts the table's length, not by a printed line.
- The independent check answers PARTLY, YES, PARTLY. Its three
  README points were corrected before the commit. Its points on
  the code are ruled in C.
- No code reads a class by its position in the declaration: the
  counts take `Class::ALL` and each class's key.

P1 is DONE.

## Planning ruling C: P1's carried points and P2's brief (2026-12-18)

1. `SEARCH`'s cost: accepted as it is. The cost is at most the
   text's length times the pattern's, which `MATCH`'s wildcard
   already has, and it is bounded by the 32767 units a text
   holds. Ruling A 3's "length squared" was about one run a
   start; that is gone. No linear search is asked for.
2. `CODE` of a text beginning with U+0000 gives 0. The code
   stays and the module's doc line is corrected to say U+0000
   to U+007F.
3. Tests added: `SUBSTITUTE` with a result of exactly 32767
   units; an empty `find` with a start of -1E308 in `FIND` and
   `SEARCH`.
4. Items 2 and 3 are P2's first commit, a doc line and tests
   alone.
5. P2's brief: then the design note for the 11 date and time
   functions, outside the tree, and a stop for planning's
   reading. For each function it gives the rule, documented or
   a named choice, each error, and the code it reuses. It must
   state:
   - how the caller gives `NOW` its date and time, the type and
     the API beside `TODAY`'s, and what `TODAY` reads when both
     are given;
   - each place `NOW` is named today (the list of functions
     that keep a formula, the survey tool) and what changes;
   - the rounding of `HOUR`, `MINUTE` and `SECOND` at a
     second's edge and at a serial just below a whole day;
   - the time forms `TIMEVALUE` reads and the class for the
     rest;
   - `DAYS360`'s two methods at the ends of February;
   - `WEEKNUM` 21 (the ISO week) and an unknown return type;
   - `YEARFRAC` basis 1's formula;
   - `DATEDIF` MD and YD, and whether `DATEDIF` is in the
     standard's list as the tool has it;
   - `WORKDAY` with 0 days, a negative count and a start on a
     weekend;
   - both date systems, and a serial below 0 or past the last
     date.

## Planning ruling D: P2's design note and the word to code (2026-12-18)

Read: the doc commit f7ff44d (two files, each hash equal to
planning's), the carry c6c4eb1 (a doc line and 13 test lines,
ruling C 2 and 3), and the design note whole (403 lines, sha256
233cf9b6...).

1. `NOW`'s API: accepted. `Cells` gains `now`, default `None`.
   `recalculate` keeps its signature; its one date and time is
   `NOW`'s serial and, floored, `TODAY`'s. Without it `NOW` is
   refused under `today_not_given`. `NOW` leaves the list of
   functions that keep a formula and joins the list `OFFSET`
   and `TODAY` are in. The survey tool gives no time and its
   three places that name `NOW` stay.
2. `HOUR`, `MINUTE`, `SECOND`, `TIME`, `TIMEVALUE`, `DAYS360`,
   `WORKDAY`, `WEEKNUM` and `DATEDIF`: accepted as the note has
   them, each named choice tagged in P4. A time text in a
   number argument stays refused; `number` does not change.
3. `YEARFRAC`: accepted with one change. A serial out of range
   is `#NUM!`, as the other date functions give, and not
   `#VALUE!`. The documentation's sentence reads as about a
   text that is no date, and that case is `#VALUE!` already by
   the number reader. Planning's choice, tagged. Named choice 6
   changes to match.
4. `WORKDAY` and `DATEDIF` take a count or a result of any size
   without a walk a day at a time. Tests give 1E308 and -1E308
   in each number argument of the 11.
5. The corpus counts: the dry run compares the fresh output
   with P1's logged one. With `NOW` moved, a count may change
   only in a workbook that calls `NOW`. The run prints each
   changed line (a workbook's id, a key, the count before and
   after) and shows that the workbook calls `NOW`. A changed
   line elsewhere is a FINDING. The 11's own lines are taken
   out first as P1's driver took the 14's.
6. For P4: accepted that LibreOffice's clock is not set. The
   `NOW` and `TODAY` cases are written so that each gives one
   fixed value on both sides, such as `INT(NOW())-TODAY()`,
   `NOW()>=TODAY()` and `NOW()-TODAY()<1`. No comparison by a
   range is added to the tool.
7. The word to code: the 11 functions in one or two commits,
   then a driver made from P1's, ONE dry run, and the stop
   report with the function count (122 expected), the tests on
   both targets, the core's budget and item 5's result.

## Planning ruling E: P2's dry run and the word (2026-12-18)

Read: the doc commit ccf74ae (the spec b78b20d3...), the code
commit 059f744 (ten files under `crates/emend-calc/src` and
four added lines in the survey tool, read whole), the driver
(sha256 987611ee..., its dry copy byte-equal) and dry run 1's
log (1771 lines, sha256 057eaf3b...): 105 checks as expected, 0
not, 0 FINDING lines, exit 0, 0 home paths.

1. The code is accepted as ruling D has it. The four lines in
   the survey tool pass `now` on and are within D 1.
2. Dry run 1's figures: 122 functions; `emend-calc` 293 tests,
   `calc-survey` 124 and `ref-survey` 31 on both targets; the
   gate's nine steps PASS; the core's budget 456344, unchanged;
   the counts over the 39 equal to the record's rows; no
   workbook calls `NOW`; 0 changed lines with the 11's taken
   out, so the rest equals P1's logged output byte for byte.
3. This is the word for ONE logged run: the same driver,
   unchanged (sha256 987611ee...), at 059f744, in a new run
   directory. A result other than 105, 0 and 0 is a stop with
   no record commit.
4. Then the independent check, given this ruling as a file, the
   spec, the diff c6c4eb1..059f744, the draft report and the
   logs. Then the record commit, local, under
   `records/logs/m12p2-p2/`: the logged run's log, dry run 1's
   log, the driver, the design note, the check and a README.
   Its message lists each file's sha256. Then STOP.
5. One point for P4, no change now: `WEEKNUM` of type 21 for
   the first days of January 1900 gives `#NUM!`, since the week
   belongs to a year before the system. It gets a tagged case
   under named choice 8.

## Planning verification: P2 (2026-12-18)

Read from primaries, not from the report.

- The record commit cb24375 holds six files under
  `records/logs/m12p2-p2/`; each file's sha256 is in the
  message. `run.log` (bf21cd01...) is byte-equal to the run
  directory's. No file holds a home path. The check's answer
  holds one multiplication sign, kept as written; the other
  five files are ASCII.
- The logged run, 2026-12-18T14:02:16Z to 14:15:14Z at 059f744
  with the driver 987611ee...: 105 as expected, 0 not, 0
  FINDING lines, exit 0, 0 home paths.
- The figures are ruling E 2's. The log shows 122 through the
  test that asserts the table's length.
- The independent check answers PARTLY, YES, PARTLY. Its four
  README points were corrected before the commit. Its points on
  the code and the tests are ruled in F.
- Main is 10 commits ahead of the remote, nothing pushed.

P2 is DONE.

## Planning ruling F: P2's carried points and P3's brief (2026-12-18)

1. Ruling D 4's tests are not all there: 8 asserts of 1E308 or
   -1E308 are missing in `HOUR`, `MINUTE`, `SECOND`, `DAYS360`
   and `YEARFRAC`. The code commit's message says more than the
   tests do; that is a recorded fault and the commit is not
   amended. The 8 asserts are added.
2. `NOW` gets a test in the 1904 system.
3. `WEEKNUM` with an empty second argument reads the type as 0
   and gives `#NUM!`. That stays, as an empty argument is read
   everywhere else. A test states it and P4 tags a case.
4. `TODAY` in a recalculation is the floor of the serial taken
   to the millisecond. Accepted: the caller's date and time
   holds whole milliseconds, so it is the same day.
5. The driver's reading of which workbook calls `NOW` by the
   survey's own counter is accepted. `NETWORKDAYS` sharing the
   holiday reader is accepted; its tests did not change.
6. Items 1 to 3 are P3's first commit, tests alone.
7. P3's brief: then the design note for the 6 lookup functions,
   outside the tree, and a stop for planning's reading. For
   each function it gives the rule, documented or a named
   choice, each error, and the code it reuses. It must state:
   - `HLOOKUP`: the code shared with `VLOOKUP` and that
     `VLOOKUP`'s tests do not change;
   - `LOOKUP`: the vector form with vectors of unequal length
     or direction, the array form's choice of row or column,
     and a lookup value below the first;
   - `ADDRESS`: each kind of reference, the R1C1 form, a row
     or column out of range, and the quoting of a sheet name;
   - `HYPERLINK`: what it gives for each argument count;
   - `INDIRECT`: each form of text read and by which code; the
     second argument; a text that names a defined name; what
     it gives as a value and as an area inside another call;
     each refusal and its class;
   - each place `OFFSET`'s treatment is used in the graph and
     the recalculation, by file and line, and how `INDIRECT`
     joins it; a cycle through `INDIRECT`;
   - each place `INDIRECT` is named today, the survey tool
     included, and what changes;
   - how many of the 39 call `INDIRECT`, from the record, and
     the dry run's rule for changed counts, as ruling D 5 has
     it for `NOW`;
   - the cost: no text makes the reader walk more than its
     length.

## Planning ruling G: P3's design note and the word to code (2026-12-18)

Read: the doc commit 6ed1845 (two files, each hash equal to
planning's), the carry 9f8e11a (one test file, 34 lines added,
none removed; ruling F 1 to 3), and the design note whole (422
lines, sha256 7f1e4413...).

1. `HLOOKUP`, `LOOKUP`, `COLUMNS`, `ADDRESS` and `HYPERLINK`:
   accepted as the note has them, each named choice tagged in
   P4. `ADDRESS` quotes a sheet name by the reference
   repairer's rule, written again in `emend-calc` over emend's
   public lexer; the core is not touched. Its tests give each
   quoting case the note lists.
2. `INDIRECT`'s reading: accepted. The text goes through the
   parser and the evaluator's own machine, `evaluate` keeps its
   behaviour, and a name the text reaches that calls `INDIRECT`
   is refused as `name`.
3. Three changes to the note's table of results. The rule
   behind them: `#REF!` is given only where Excel gives it for
   every workbook; where the answer depends on what emend does
   not read, the call is refused.
   - A structured reference in the text is read as a written
     one is: given, or refused as `table`. It is not `#REF!`.
   - A reference into another workbook takes the path a
     written one takes today, a refusal, and is not `#REF!`.
     Excel reads it when that workbook is open.
   - The code's doc states what a text that is a table's bare
     name gives, and a test states it. If the evaluator cannot
     tell it from a name the caller does not give, that is
     `#REF!` with a tagged case and a named limit.
4. The second argument FALSE is refused under the new class
   `reference_style_not_read`, appended last; no existing key
   moves. A sheet the workbook does not hold stays refused as
   `cell_refused`; the trait is not widened.
5. `OFFSET`'s treatment: accepted as the note lists it. The
   tests state a cycle of one cell and of two cells through
   `INDIRECT`, a formula fed through `INDIRECT`, and a read of
   a later component refused as `order`. The stale doc line on
   `NameTexts::feed_all` is corrected in the code commit.
6. The dry run's rule for changed counts takes the six, as the
   note proposes: a count may change only in a workbook that
   calls one of them, each changed line is printed, and a
   change elsewhere is a FINDING. The new class's 6 lines are
   printed.
7. For part 4, no change now: `docs/calculation.md` names `NOW`
   and `INDIRECT` among the kept. Part 2 writes no document
   sentence, so the document is corrected in part 4 with the
   others.
8. The word to code: the 6 functions in one or two commits,
   then a driver made from P2's, ONE dry run, and the stop
   report with the function count (128 expected), the classes'
   count (19), the tests on both targets, the core's budget
   and item 6's result.

## Planning ruling H: P3's dry run and the word (2026-12-18)

Read: the doc commit 65fd4dc (the spec 4d4bdaeb...), the code
commits 1b5fa95 and 5e4c0a0 (the diff 9f8e11a..5e4c0a0, read
whole outside the tests), the driver (sha256 c4d2f094..., its
dry copy byte-equal) and dry run 1's log (1890 lines, sha256
86868e19...): 115 checks as expected, 0 not, 0 FINDING lines,
exit 0, 0 home paths.

1. The code is accepted as ruling G has it.
2. A cycle of two cells through `INDIRECT` is not found as a
   cycle: the cell that calls `INDIRECT` is refused for the
   order and the other is stale. Accepted. Neither cell is
   given a value, and the test and the module's doc state it.
   A cell that reads itself through `INDIRECT` is refused as a
   cycle.
3. Accepted too: a union or an intersection in the text is
   refused as a written one is; a table's bare name gives its
   data as a written one does, tagged in P4; the second
   argument follows the evaluator's logical rule, so an empty
   cell there is FALSE and refused; the changed test of the
   formulas fed by every edit.
4. Dry run 1's figures: 128 functions and 19 classes;
   `emend-calc` 307 tests, `calc-survey` 124 and `ref-survey`
   31 on both targets; the gate's nine steps PASS; the core's
   budget 456344, unchanged; the counts over the 39 equal to
   the record's rows; no workbook calls one of the six; 0
   changed lines; the new class 0 in each of its 6 lines.
5. This is the word for ONE logged run: the same driver,
   unchanged (sha256 c4d2f094...), at 5e4c0a0, in a new run
   directory. A result other than 115, 0 and 0 is a stop with
   no record commit.
6. Then the independent check, given this ruling as a file, the
   spec, the diff 9f8e11a..5e4c0a0, the draft report and the
   logs. Then the record commit, local, under
   `records/logs/m12p2-p3/`: the logged run's log, dry run 1's
   log, the driver, the design note, the check and a README.
   Its message lists each file's sha256. Then STOP.

## Planning verification: P3 (2026-12-18)

Read from primaries, not from the report.

- The record commit 557cf92 holds six files under
  `records/logs/m12p2-p3/`; each file's sha256 is in the
  message. `run.log` (c8b5f1e4...) is byte-equal to the run
  directory's. No file holds a home path and all six are ASCII.
- The logged run, ended 2026-12-18T15:18:48Z at 5e4c0a0 with
  the driver c4d2f094...: 115 as expected, 0 not, 0 FINDING
  lines, exit 0, 0 home paths.
- The figures are ruling H 4's.
- The independent check answers PARTLY, YES, PARTLY and says no
  figure is wrong. Its four README points were corrected before
  the commit. Its other points are ruled in I.
- Main is 16 commits ahead of the remote, nothing pushed.

P3 is DONE. `emend-calc` implements 128 functions.

## Planning ruling I: P3's carried points and P4's brief (2026-12-18)

1. The test of a formula fed through `INDIRECT` accepts two
   outcomes for one cell. A test states one outcome. The
   implementing session finds whether the order of the two
   cells' components is fixed by a rule or follows the order of
   a hash map. If it is fixed, the test asserts the one
   outcome. If it is not, that is a stop and a report before
   any change: a recalculation must give the same report for
   the same input.
2. The tests of a read refused for the order assert the class
   `cell_refused`. If the report carries the reason, they
   assert it too; if it does not, they stay.
3. `INDIRECT` of a name the caller does not give is `#REF!`.
   Confirmed: the recalculation gives every name the workbook
   defines, so a name not given is not defined, and a table's
   bare name is read before this case. The doc of `Cells::name`
   says that a caller who gives no names gets `#REF!` there.
4. The doc lines past the usual width are rewrapped. The
   driver's header comment that says four commits for five is a
   recorded slip; the record is not changed.
5. Items 1 to 4 are P4's first commit: tests, doc lines and
   comments alone, no code.
6. P4's brief, as the section "The reference run and the size
   (P4)" has it and as `specs/0068` P3 ran: a design note
   outside the tree, a stop for planning's reading, then the
   cases file, the tool's change if one is needed, ONE dry run
   and the stop report. The note states:
   - the cases file's name, its count, and the count for each
     of the 31 (five at least);
   - one tagged case at least for each named choice of the
     three design notes and for each choice a ruling added or
     changed: A 4, C 2, D 3, E 5, F 3, G 3 and H 2 and 3;
   - the `MODE` case of `specs/0068` ruling J 1;
   - the tags by cause it expects from LibreOffice, taken from
     `specs/0068` P3's nine and any new one, each with its
     reason;
   - how a case emend refuses is written and counted (the two
     new classes, a date text not read, `NOW` with no date);
   - the `NOW` and `TODAY` cases of ruling D 6 and the date and
     time emend is given for them;
   - how `INDIRECT`, `ADDRESS` and `HYPERLINK` cases are planted
     so that both sides read the same cells and sheet names;
   - a text near 32767 units: whether the route carries it;
   - the size: the two figures of `specs/0068` ruling I 3;
   - the counts over the 39 against the record's rows.
7. No case holds anything from a real workbook. Every text,
   name and number in the file is made up for it.

## Planning ruling J: P4's design note and the word (2026-12-18)

Read: the doc commit 93e10e1 (two files, each hash equal to
planning's), the carry f889914 (four files; outside comments
and doc lines its one change is the test, which now asserts one
outcome), and the design note whole (317 lines, sha256
0b45eaec...).

1. Ruling I 1's finding is accepted: the order of components is
   fixed by the workbook's sheet and cell order and a sorted
   walk, not by a hash map. The test asserts the one outcome.
2. The cases file and its plan are accepted: 278 cases for the
   31, six at least each, the `MODE` case and the two controls,
   281 lines. The three choices that cannot be planted (C 2,
   H 2's two cells, H 3's table name) stay with their unit
   tests, named as limits in the record.
3. The three changes to the tool are accepted, in the cases
   module alone:
   - a fixed, fictional date and time given to `emend-calc`,
     printed in a summary line, and a second recalculation with
     none for the cases tagged `D11-now-no-date`;
   - the escape for a character outside ASCII in a quoted
     input text;
   - a second input row and its markers.
   A test shows that the file of `specs/0068` is read as
   before: the same cases, formulas and inputs.
4. Tags. The file's first form carries the choice tags of the
   note's section 2 and `A6-mode-equality`, and no tag that
   names a cause in LibreOffice. A cause is tagged after a run
   has shown the difference and planning has ruled on it, as
   `specs/0068` ruling H did. So dry run 1 may end with
   FINDING lines for differences with no tag; that is its
   purpose and no fault. The stop report lists each by case,
   function, both values and the cause proposed, the two new
   causes the note names among them.
5. A tag on a case that then agrees: the comparison counts
   such cases by tag and prints the count. For a choice tag
   that is information; for a cause tag, once there are any,
   it is a FINDING.
6. The text of 32767 units: accepted as an untagged case. A
   difference there names the route.
7. The size and the counts over the 39: accepted as sections
   11 and 12 have them. The fresh output over the 39 equals
   P3's logged one byte for byte, or each changed line is a
   FINDING.
8. The word: the cases file, the tool's change and its tests in
   one commit; a driver made from `specs/0068` P3's; ONE dry
   run; the stop report with the table by function, the counts
   agree, differ and refused, each split tagged and untagged,
   the two sizes, the core's budget and the tests on both
   targets. No second run and no logged run before planning's
   word.

## Planning ruling K: P4's dry run and its 19 findings (2026-12-18)

Read: the doc commit fb8d6ad (the spec b08dc255...), the commit
25afd09 (the cases file, 281 cases, ASCII, no cause tag; the
cases module and its tests), the driver (sha256 bee28098...)
and dry run 1's log (2548 lines, sha256 3a41c450...): 128
checks as expected, 0 not, 19 FINDING lines, exit 0, 0 home
paths. Each of the 19 is a difference with no tag; ruling J 4
expected such lines.

1. Dry run 1's figures: agree 224, differ 44 (25 tagged, 19
   not), refused 11 (all tagged, the eleven the file is
   written to reach); tests 307, 130 and 31 on both targets;
   the gate's nine steps PASS; the core's budget 456344; the
   output over the 39 equal to P3's byte for byte; the sizes
   312200 without `recalculate` and 460964 with it.
2. Planning read each of the 44 differences and the 11
   refusals with both values. In none does `emend-calc` leave
   the rule its design note or a ruling states. No code
   changes.
3. The 19 are tagged by cause, one tag a case:

   | Tag | Cases | LibreOffice's side |
   |---|---|---|
   | `LO-logical-text` | concatenate-2, mid-7 | a logical made into the text 1 |
   | `LO-error-kind` | time-6, weeknum-6, yearfrac-9, datedif-9, hlookup-7 | another error value for the same condition |
   | `LO-error-order` | find-6 | the second argument's error first |
   | `LO-char-zero` | char-3 | a character for code 0 |
   | `LO-code-empty` | code-3 | 0 for the empty text |
   | `LO-negative-serial` | hour-4, minute-4, second-5, workday-8, weeknum-10 | a value for a serial below 0 |
   | `LO-weeknum-type` | weeknum-12 | week 1 for the last day of a year under type 15 |
   | `LO-columns-scalar` | columns-4 | an error for a number in a reference's place |
   | `LO-address-sheet` | address-8 | its own separator after the sheet |
   | `K4-time-truncate` | time-7 | no truncation of the arguments |

4. `TIME` truncating each argument is not in Microsoft's
   documentation and the note did not mark it. It is a named
   choice from here, tagged `K4-time-truncate`, and part 4's
   Excel values decide it.
5. Each cause is a reading of the two values and not of
   LibreOffice's source. The record says so. No document
   sentence cites these cases before part 4, and part 4's
   Excel set is this whole file with the file of `specs/0068`.
6. Next: one commit that adds the ten tags to the file's
   header and the 19 cases, nothing else. The driver changes
   only where the new commit and the tags need it; the change
   is named in the report. Then a second dry run. Expected: 0
   not as expected, 0 FINDING lines, agree 224, differ 44 and
   refused 11, each all tagged, no case with a cause tag that
   agrees, and the sizes and counts of item 1. Then the stop
   report; no logged run before planning's word.

## Planning ruling L: P4's second dry run and the word (2026-12-18)

Read: the doc commit 38f8e33 (the spec 90d5d01a...), the tags
commit 95f27a9 (the cases file: the header's tag line and 19
cases, no id, function, formula or input changed; the file's
test, which now admits the nine cause tags of ruling K 3 and no
other), the second driver (sha256 b3a521ea..., 52 lines changed
from the first) and dry run 2's log (2674 lines, sha256
965cf7b6...): 137 checks as expected, 0 not, 0 FINDING lines,
exit 0, 0 home paths.

1. Dry run 2's figures: agree 224, differ 44 and refused 11,
   each difference and refusal tagged; no case with a cause
   tag agrees; tests 307, 130 and 31 on both targets; the
   gate's nine steps PASS; the core's budget 456344; the
   output over the 39 equal to P3's byte for byte; the sizes
   312200 without `recalculate` and 460964 with it.
2. The driver's changes are the ones ruling K 6 allows: the
   new commits, the tags and the expected totals.
3. The log holds two lines with a character outside ASCII,
   LibreOffice's values for the two code-page cases. They stay
   as read; the cases are made up.
4. This is the word for ONE logged run: the second driver,
   unchanged but for its name and title if the script needs
   them (say so in the report, with the hash), at 95f27a9, in
   a new run directory. A result other than 137, 0 and 0, or
   totals other than item 1's, is a stop with no record commit.
5. Then the independent check, given this ruling and ruling K
   as files, the spec, the diff f889914..95f27a9, the draft
   report and the logs. Then the record commit, local, under
   `records/logs/m12p2-p4/`: the logged run's log and its
   comparison output, both dry runs' logs, the drivers, the
   design note, the check and a README. The README names the
   three choices that have no case (C 2, H 2's two cells, H 3's
   table name) and says that each cause is a reading of two
   values. Its message lists each file's sha256. Then STOP.

## Planning verification: P4 (2026-12-18)

Read from primaries, not from the report.

- The record commit 0db41e5 holds nine files under
  `records/logs/m12p2-p4/`; each file's sha256 is in the
  message. `run.log` (257ca7c1...) is byte-equal to the run
  directory's. No file holds a home path.
- The logged run, 2026-12-18T16:40:43Z to 16:54:50Z at 95f27a9
  with the driver b3a521ea..., unchanged: 137 as expected, 0
  not, 0 FINDING lines, exit 0, 0 home paths. Its title still
  reads "second dry run", since the driver was not changed;
  the README says so.
- The figures are ruling L 1's: agree 224, differ 44, refused
  11, each difference and refusal tagged; the sizes 312200
  and 460964 at 95f27a9.
- A correction to ruling L 3: the two lines outside ASCII in
  each log are both LibreOffice's value for one case, `CHAR`
  of 200, printed twice. `CODE`'s value is a number.
- The independent check answers PARTLY, YES, PARTLY. Its four
  README points were corrected before the commit. Its other
  points are ruled in M.
- Main is 23 commits ahead of the remote, nothing pushed.

P4 is DONE.

## Planning ruling M: P4's carried points and the close-out (2026-12-18)

1. The two doc lines past the usual width in the cases module
   are rewrapped in part 3's first commit.
2. The tool refusing a file of 10000 cases or more, and its
   changed message for more than nine inputs in a row, follow
   from ruling J 3's second input row. Accepted.
3. The gate's output names no commit; the driver's own lines
   do. Accepted as it is.
4. Carried to part 4 with `specs/0068` ruling J 2: the Excel
   set is both cases files, 668 cases; the three choices with
   no case are checked by hand there or stay named limits;
   `docs/calculation.md` and the other documents are corrected
   there; no document sentence cites the new functions before.
5. The close-out: after the doc commit of this ruling, the
   push word is given against that tip and is given by
   message, since the tip must not move. The push needs the
   maintainer's authorisation typed in the implementing
   session. No gate run is added: the logged run's gate passed
   at 95f27a9, and the commits since change records and
   planning's documents alone.

## Planning ruling N: the word for the close-out push (2026-12-18)

Read: the doc commit e17b4d4 (the spec 8201611e... and ROADMAP
046cb5a7..., two files). The range 11d5812..e17b4d4 holds 24
commits and changes 53 files. Its messages are ASCII with no
session line, its one identity is the noreply address, and no
added line holds a home path. The eleven files changed since
the logged run's tip 95f27a9 are records and planning's
documents.

1. This is planning's word for one `git push origin main`, no
   tag, carrying the 24 commits 11d5812..e17b4d4. It is not the
   authorisation. The push runs only after the maintainer types
   the authorisation in the implementing session.
2. Preconditions, checked in the same script before the push:
   the tip is e17b4d4ea6f24f90c300b1842121f57168280181, the tree
   is clean, the remote main is
   11d5812c130ee2615552a6288d013bf5bec87c2d, and the privacy
   scan of `scripts/privacy.sh` over the range 11d5812..e17b4d4
   (identities, messages, paths, blobs) prints 0 findings. Any
   other result is a stop, with no push.
3. After the push: read back the remote main (e17b4d4), the tag
   `v0.3.0` still on abe0c19, and the `ci` and `msrv` runs for
   e17b4d4 to their conclusion.
4. No new commit. The pre and post output stays in a phase
   directory outside the tree (`<scratch>/m12p2-close`); report
   the files' sha256 and the run ids. No independent check is
   needed: no product changes after P4's.

## Planning verification: the close-out (2026-12-18)

Read from primaries, not from the report.

- The maintainer typed "push main" in the implementing session
  at 2026-12-18T17:40:15Z (its transcript, a typed line, not a
  message). The push script's header is 17:40:17Z.
- The push log (`<scratch>/m12p2-close/push.txt`, edf94ec2...)
  shows ruling N 2's preconditions met in the same script: the
  tip e17b4d4, 0 status lines, the remote main 11d5812, 24
  commits, and the privacy scan with 24 commits, 3909 blobs and
  0 findings. The pre-push hook repeats the scan with the same
  figures. The push prints `11d5812..e17b4d4  main -> main` and
  exit 0.
- Planning's own `git ls-remote` reads main at
  e17b4d4ea6f24f90c300b1842121f57168280181 and the tag `v0.3.0`
  at abe0c19cbfa3519fc7c9745fdfba6959b3cd0caf. No tag is new.
- Planning's own read of the runs for e17b4d4: `ci` 50352908321
  success, `msrv` 50352908523 success.
- The four files' sha256 equal the report: the script caad11be...,
  the check-mode run 5570a137..., the push log edf94ec2..., the
  read back 485e2e61.... The local tree is clean at e17b4d4.

Part 2 is DONE and PUSHED. Ruling M 1 goes to part 3's first
commit and ruling M 4 to part 4.
