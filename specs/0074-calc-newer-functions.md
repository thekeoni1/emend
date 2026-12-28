# 0074: Milestone 14 part 1, the newer functions

Status: written 2026-12-27 under the milestone's decisions (the
maintainer, in the planning session, 2026-12-27: the scope, the
proof and release, and the lists of 102 by name).
DONE and PUSHED 2026-12-28 (main 39461a2; ruling R and the
close-out verification below).
Follows `specs/0070-calc-functions-fifth-set.md`.

Part 1 gives `emend-calc` 31 functions that Excel added after the
standard's list was written.

## Goal

1. Read the form a workbook stores these names in.
2. Implement the 31 functions.
3. Prove each against a second implementation where the pinned
   LibreOffice image computes it: a generated, fictional workbook
   of cases, compared with `emend-calc`'s values.
4. Measure the size.

Part 1 writes no document sentence and releases nothing. The
Excel check of these functions is part 4's.

## Facts at drafting

- Milestone 13 is pushed: origin `main` at dd3c9f7, `ci`
  52146208572 and `msrv` 52146208419 success, the tag `v0.4.0`
  unchanged at c819ec8 (read by planning 2026-12-27). No record
  commit followed that push; this line is its record.
- `emend-calc` computes 141 functions, each in the standard's
  list the tools hold (`tools/ref-survey/src/functions.rs`, 355
  names; planning's count 2026-12-27: 141 computed, 214 not).
- No corpus formula carries a prefixed function name
  (`records/calc-survey-2026-12-12-674f51a.md`:
  `function.prefixed` 0), so the corpus proves nothing here and
  its counts must not move.
- The core's budget is 420120
  (`records/size-m13p2-2026-12-26-531c777.md`).

## Decisions (the maintainer, 2026-12-27)

1. Scope: functions newer than the standard's list, more of the
   standard's list, and the limits of 0.4.0 that can be fixed.
   Array arithmetic is out.
2. Proof and release as 0.4.0.
3. The lists, approved by name. A name the first phase finds
   wrong, or stored in a form the list did not expect, returns
   to the maintainer.

## The 31

- Logic (4): `IFS`, `IFNA`, `XOR`, `SWITCH`.
- Text (5): `CONCAT`, `TEXTJOIN`, `NUMBERVALUE`, `UNICHAR`,
  `UNICODE`.
- By criteria (2): `MAXIFS`, `MINIFS`.
- Lookup and information (3): `XLOOKUP` where the result is one
  cell, `XMATCH`, `ISFORMULA`.
- Statistics (11): `STDEV.S`, `STDEV.P`, `VAR.S`, `VAR.P`,
  `MODE.SNGL`, `PERCENTILE.INC`, `QUARTILE.INC`, `RANK.EQ`,
  `RANK.AVG`, `COVARIANCE.P`, `COVARIANCE.S`.
- Rounding (2): `CEILING.MATH`, `FLOOR.MATH`.
- Dates (4): `ISOWEEKNUM`, `DAYS`, `NETWORKDAYS.INTL`,
  `WORKDAY.INTL`.

Planning wrote this list from memory. P1 checks it.

## The stored names (P1)

A workbook stores a newer function's name with a prefix, most
often `_xlfn.`. P1 settles the form of each of the 31 before any
function is written.

- The design note gives, for each of the 31: the name as the
  file stores it, with the prefix or without; the Excel version
  that added it; the source of both, which is Microsoft's own
  documentation, named by page title. A name with no such source
  is an ASK.
- The note says whether the lexer and the parser read each
  stored form today, shown by a test and not by reading the code
  alone.
- The rule planning proposes, for the note to confirm or
  contest: a function is computed in its stored form alone. One
  of the 31 written without the prefix its stored form has, and
  a prefix on a name of the standard's list, stay kept as
  `other_function`. What Excel does with either is asked in part
  4's check.
- The pinned LibreOffice image: the note lists which of the 31
  it computes. A function it does not compute has no reference
  run and is proved by part 4's Excel check alone.
- If reading the stored form needs a change in emend's `refs`
  feature, the note says so and it is an ASK. The core's budget
  stays 420120.
- P1's code: reading the stored form, the tests, and the 31
  names recognised and refused under one counted class until
  their phase computes them. The note proposes the class.

## Logic, text, by criteria, lookup and information (P2)

14 functions.

- A function follows the rules the 141 follow: the coercion of
  `specs/0062`, the array-argument rule of `specs/0063` ruling
  I, an error argument returned, a refusal under a counted class
  where a rule is not implemented.
- `IFS` takes pairs and gives `#N/A` when no condition is true.
  `SWITCH` gives its default, or `#N/A` with none. Both evaluate
  only the branch they take, as `IF` does; the note states how.
- `IFNA` catches `#N/A` alone. `XOR` reads its arguments as
  `AND` does.
- `CONCAT` and `TEXTJOIN` take areas. A result past 32767
  UTF-16 units is an error, not a cut; the note states which.
- `NUMBERVALUE` takes its two separators. `UNICHAR` and
  `UNICODE` work in code points; the note states the result for
  0, for a surrogate and for a number past U+10FFFF.
- `MAXIFS` and `MINIFS` use the criteria reader of `SUMIFS` and
  give 0 when no cell matches.
- `XLOOKUP` is computed where its result is one cell: a lookup
  value that is one value, a return area one row or one column
  wide beside a lookup area of the other shape. Any other shape
  is refused under a counted class. The note states the match
  modes and the search modes, the binary ones included, and what
  an unsorted area gives under them.
- `XMATCH` shares `XLOOKUP`'s modes.
- `ISFORMULA` needs to know that a cell holds a formula. The
  note states where the evaluator learns it and what a caller of
  the evaluator who does not give it receives.
- Tests on both targets: each function, each argument rule, each
  error it returns.

## Statistics, rounding and dates (P3)

17 functions.

- `STDEV.S`, `STDEV.P`, `VAR.S`, `VAR.P`, `MODE.SNGL`,
  `PERCENTILE.INC`, `QUARTILE.INC`, `RANK.EQ` and `COVARIANCE.P`
  each have an older name. Where the older one is among the 141
  the two share one implementation, and a test shows equal
  results. `COVARIANCE.P`'s older name, `COVAR`, is part 2's;
  it is written here and named there.
- `RANK.AVG` gives tied values the mean of their ranks.
  `COVARIANCE.S` divides by n - 1.
- `CEILING.MATH` and `FLOOR.MATH` take a significance and a
  mode. The note states the result for each pair of signs and
  each mode, and for a significance of 0.
- `ISOWEEKNUM` follows ISO 8601. `DAYS` reads a date text with
  the one date reader.
- `NETWORKDAYS.INTL` and `WORKDAY.INTL` take the weekend as a
  number or as a text of seven digits. The note lists the
  numbers and states the error for each bad form.
- Tests on both targets, as P2.

## The reference run and the size (P4)

As `specs/0068` P3, over the 31:

- A generator writes one fictional workbook of cases, at least
  five a function, covering each argument rule and each error of
  P2 and P3. No value comes from a real workbook.
- The pinned LibreOffice image recalculates it; `emend-calc`
  recalculates the same cells; the run counts agree, differ and
  refused by function.
- A difference has its cause found. It ends as a fix, or as a
  recorded case for part 4's Excel check. No case is dropped to
  make the count agree.
- A function the image does not compute is counted apart, by
  name, and its cases go to part 4 unread.
- Controls: a case with a wrong expected value must be counted
  as a difference; the count of cases read equals the count
  written.
- Size: the delta of the evaluator's consumer, beside the last
  recorded figure, at the phase's commit.

## Acceptance

- P1 to P3: the tests pass on both targets; the gate passes;
  `emend-calc` depends on emend alone and holds no `unsafe`; the
  core budget is unchanged at 420120.
- P4: every difference fixed or recorded for part 4; the table
  by function in the record; the size with its commit.
- The whole-workbook recalculation over the 39 gives the counts
  of `records/logs/m12p4-p3/README.md`, since no corpus formula
  calls a new function. A changed count is a finding.
- Every corpus run follows `specs/0073` ruling A 1: the tools
  read copies outside the tree, and the driver checks the corpus
  against its manifest before and after and stops on a
  difference.

## How each phase runs

As `specs/0068`: a doc commit (rule GN), a design note outside
the tree, planning's word to code, the code, ONE dry run, a stop
report, planning's reading, planning's word, one logged run, the
independent check, the record commit local, STOP. A failed dry
run needs a named fix before another. A fault in a commit is
fixed by a new commit. A word given by message is handed to the
independent check as a file. The close-out pushes main with no
tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the stored names: the 31 checked against their source, the prefix read, the names recognised | DONE 2026-12-27 (code f920245, fix 4e20965, test 17a38df; records 1792557, dc7824f, dcfd22f, local; 28 stored with `_xlfn.`, 2 bare, `XMATCH` taken as prefixed; 23 classes until P3; tests 359 on both targets; budget 420120; `records/logs/m14p1-p1/`; rulings A to G) |
| P2 | logic, text, by criteria, lookup and information (14) | DONE 2026-12-28 (code 2739c43, the graph fix 78d14a9; record ddf642c, local; 155 functions, 24 classes until P3; tests 408 on both targets; budget 420120; `records/logs/m14p1-p2/`; rulings G to K; six tests carried to P3) |
| P3 | statistics, rounding and dates (17) | DONE 2026-12-28 (code d9a3a62; record 1b77485, local; 172 names, 23 classes; tests 429 on both targets; budget 420120; one logged run failed on the temporary disk and is kept, the second passed; `records/logs/m14p1-p3/`; rulings K to O; four tests carried to P4) |
| P4 | the reference run, the size | DONE 2026-12-28 (tests 76a2f23, cases 27d51b7, tags 87c826f; record 7d29d84, local; 375 cases against LibreOffice: agree 265, differ 99 each tagged, refused 11 tagged; size 353152 and 488320, a change of 20196 and of 25052; tests 434 on both targets; `records/logs/m14p1-p4/`; rulings O to R) |
| Close | the close-out push, no tag | DONE 2026-12-28 (the maintainer typed "push main at 39461a2" in the implementing session after planning's word; dd3c9f7..39461a2, 34 commits, 4178 blobs, 0 findings; `ci` 52229267074 and `msrv` 52229267063 success; no tag) |

## Out of scope

The 71 functions of the standard's list and the limits to fix
(parts 2 and 3). The documents, the Excel check and the release
(part 4). Functions that return an array, `FILTER`, `SORT`,
`UNIQUE` and `SEQUENCE` among them, and `XLOOKUP` where its
result is more than one cell. Array formulas, which keep their
cached values. Any change to the core's budget.

## Planning ruling A: P1's design note and the word to code (2026-12-27)

Read by planning: the doc commit c667a48 (the two files at the
hashes planning sent, the message under rule GN, tree clean), and
the note `<home>/.cache/emend-build/m14p1-p1/design-note.md` (182
lines, sha256 0faf68f1...), with its probe files. Planning's own
spot checks: the saved [MS-XLSX] page holds `_xlfn.IFS`,
`_xlfn.TEXTJOIN`, `_xlfn.STDEV.S` and `_xlfn.ISFORMULA`, holds
`NETWORKDAYS.INTL` and no `_xlfn.NETWORKDAYS`; the probe's
LibreOffice reading has 65 lines.

Found by the note: all 31 names exist; 28 are stored with
`_xlfn.` and sourced, `NETWORKDAYS.INTL` and `WORKDAY.INTL` are
stored bare and sourced, and `XMATCH`'s stored form has no
Microsoft source. The lexer and the parser read every form today.
The pinned LibreOffice image computes all 31.

1. ASK 1: `_xlfn.XMATCH` is taken. Part 4's Excel check confirms
   it: the opener reads back the formula text Excel holds for an
   `XMATCH` case. Until then no document names `XMATCH` as
   computed in Excel's stored form.
2. ASK 2: the two bare names are not a form the list did not
   expect; the spec allowed for it. Recorded as found. Planning
   tells the maintainer.
3. ASK 3: accepted. P1's dry run counts the corpus calls of
   `NETWORKDAYS.INTL` and `WORKDAY.INTL`, as two counts and
   nothing else, under `specs/0073` ruling A 1. A count that is
   not 0 stops the phase for planning's ruling on the expected
   counts.
4. ASK 4: the class `not_yet_computed` is accepted, 22 to 23,
   with the table `NEWER`. Both are removed in P3 when the table
   is empty; P3's acceptance includes 22 classes and no `NEWER`.
5. ASK 5: yes. A prefix on a name of the standard's list
   (`_xlfn.SUM`) moves from refused to kept as `other_function`.
   Part 4's changelog names it, and part 4's Excel check asks
   what Excel does with it and with a bare newer name.
6. The note's section 3 change (the table under stored names,
   `classify` on the whole written name, the stripped names kept
   for the two lists that need them) and section 5 (the tests)
   are accepted as written.
7. The word: P1's code may be written as the note describes,
   then ONE dry run, then the stop report. Nothing is pushed.

## Planning ruling B: P1's failed dry run and the second (2026-12-27)

Read by planning: commits 4e1e84e (ruling A, the spec at
planning's hash) and f920245 (nine files of
`crates/emend-calc/src`), tree clean; the dry run's log
`<phase>/dry1/run.log` (1638 lines, sha256 f39cbd4d...) and the
stop report (76 lines, sha256 21f112fe...).

The dry run at f920245 ended 82 as expected, 2 not, 1 FINDING,
exit 1. The two lines that failed are "39 workbooks read" and
"both counts are 0". Their cause is the counting script: it read
a part that begins with the bytes FF FE as UTF-16, one corpus
part does not decode so, and the script stopped. The counts of
ruling A 3 were not read. The FINDING line is false as worded:
the driver wrote it for any output but two zeros. The rest of the
run passed: the gate, the tests (emend-calc 356, calc-survey 149,
ref-survey 31, each target), the budget 420120, the whole-workbook
output equal to Milestone 12's but for the new class's six lines,
each 0, and the corpus equal to its manifest before and after.

1. The failure is a finding, recorded here. The dry run's log,
   script and driver are kept and go into the phase's record as
   superseded.
2. The named fix is accepted: the script replaces what does not
   decode and searches the part's bytes as well; the driver tells
   a script that failed from a count that is not 0; the planted
   workbook gains a UTF-16 part with a call and a part that
   begins FF FE and does not decode. The control: the dry run's
   script fails on the planted workbook, the fixed one gives the
   planted counts.
3. The word: ONE second dry run of the whole driver at f920245
   with the fixed script and driver, under `specs/0073` ruling
   A 1. No code changes before it.
4. A count that is not 0 stops the phase, as ruling A 3. The
   report then gives the two counts and nothing of the formulas.
5. `docs/calculation.md` says 22 classes while the code has 23
   until P3. It stays: part 1 writes no document sentence, and
   nothing is released between P1 and P3.

## Planning ruling C: P1's second dry run and the word (2026-12-27)

Read by planning: commit 8456dcc (ruling B, the spec alone
differs from f920245), tree clean; the second dry run's log
`<phase>/dry2/run.log` (1653 lines, sha256 049dfe2a...) and the
second stop report (49 lines, sha256 2a0ca229...); the diff of
f920245 in `eval.rs`, `eval/functions.rs` and `recalc.rs`.

The log, counted by planning: 90 as expected, 0 not, 0 FINDING,
exit 0. The corpus calls `NETWORKDAYS.INTL` 0 times and
`WORKDAY.INTL` 0 times over the 39 copies. The planted workbook
gives 2 and 2 and the first dry run's script fails on it. Tests
on each target: emend-calc 356, calc-survey 149, ref-survey 31.
The budget is 420120. The whole-workbook output equals the base
but for the new class's six lines, each 0. The corpus equals its
manifest before and after. The log holds no home path.

The diff does what ruling A accepted: `NEWER` holds the 31 stored
names; a call of one is refused as `not_yet_computed` before its
arguments are counted; `classify` asks the whole written name;
the two lists of functions fed by every edit read the name
without its prefixes, as before.

1. The corpus counts of the two bare names are 0, so the
   acceptance line on the 39 stands for part 1 as written.
2. The driver changed after the first stop report (the ruling B
   commit in its chain, the check that the spec alone differs
   from the code commit, the control on the old script). The
   changes are accepted. The record names both drivers and both
   counting scripts with their hashes.
3. The word: ONE logged run of the driver at this ruling's doc
   commit, code commit f920245, under `specs/0073` ruling A 1.
   Then the independent check, given this spec, the diff, the
   draft report and the logs, and this word as a file.
4. The record, under `records/logs/m14p1-p1`: the logged run's
   log, the driver and the counting script, the first dry run's
   log, driver and script as superseded, the two stop reports,
   the design note, the independent check's answer verbatim, and
   a README. Its commit message lists each file's sha256. The
   note's saved pages and probe workbooks are not committed.
5. Before the commit the record's files are scanned for private
   strings and for a home or temporary path. Then STOP. Nothing
   is pushed.

## Planning ruling D: P1's record, the check's finding, the fix (2026-12-27)

Read by planning: commit e639435 (ruling C) and the record
1792557 (13 files under `records/logs/m14p1-p1`, each file's
sha256 equal to the commit message's, by planning's own
command); the logged run's log (94 as expected, 0 not, exit 0,
counted by planning); the independent check's answer in full;
`recalc.rs` at the third reader of `calls`. Planning's scan of
the 13 files: no home or temporary path, no private string; the
three lines that hold "Claude-Session" are the driver's planted
control.

The independent check found what the note, both stop reports and
planning's reading of the diff missed. `calls` has a third
reader: a cell whose formula calls `SUBTOTAL` is marked so that
an outer `SUBTOTAL` skips it. Since f920245 the names are whole
there too, so a cell that calls `_xlfn.SUBTOTAL` is no longer
marked and an outer `SUBTOTAL` counts its cached value. The
implementing session showed it on a fictional workbook: 3 at
dd3c9f7, 103 at f920245. No count over the 39 changed. Planning
slipped here: it read the diff's three files and did not ask who
else reads `calls`.

1. The fix is accepted: the third reader takes the name without
   its prefixes, as before f920245, so the result is 0.4.0's. A
   test carries the fictional workbook. Ruling A 5 is unchanged:
   the one behaviour change of P1 is that `_xlfn.SUM` is kept.
2. What Excel gives for an outer `SUBTOTAL` over a cell that
   calls a prefixed `SUBTOTAL` joins part 4's questions.
3. A test names the 31 stored names written out and compares
   them with `NEWER`, in the same commit.
4. The driver's two weak checks are made what their words say:
   the dependency check reads every feature, and the path check
   looks for a temporary path as well as a home path. The
   counting script's comment says what it can miss.
5. P1 stays open. The order: the fix commit; ONE dry run of the
   driver at it, under `specs/0073` ruling A 1; a stop report;
   planning's word; one logged run; the independent check, given
   the corrected README as well; the record commit, local. The
   record keeps the first logged run, named as the run before
   the fix.
6. Every reader of a changed function is named in a design note
   or stop report from here on, with what it does after the
   change.

## Planning ruling E: the fix's dry run and the word (2026-12-27)

Read by planning: commits 0b03da2 (ruling D) and 4e20965 (the
fix: `recalc.rs` and two test files), tree clean; the diff of
`recalc.rs`; the third dry run's log `<phase>/dry3/run.log` (1746
lines, sha256 ac701753...) and the third stop report (78 lines,
sha256 c63d9645...).

The log, counted by planning: 123 as expected, 0 not, 0 FINDING,
exit 0. The third reader of `calls` takes the name without its
prefixes; planning's grep again finds three readers and no
fourth. The new test gives 3, and with f920245's `recalc.rs` it
fails with 103, as the control expects. Tests on each target:
emend-calc 358, calc-survey 149, ref-survey 31. The budget is
420120. Both bare names are called 0 times in the corpus. The
whole-workbook output equals the base but for the new class's
lines. The corpus equals its manifest before and after. The
dependency check reads every feature and target; the path check
looks for a temporary path too.

1. The fix and the driver's changes are accepted.
2. The word: ONE logged run of the driver at this ruling's doc
   commit, code commit 4e20965, under `specs/0073` ruling A 1.
   Then the independent check, given this spec, the diffs of
   f920245 and 4e20965, the corrected README's draft, the logs
   and this word as a file.
3. The record is a second commit under `records/logs/m14p1-p1`:
   the second logged run's log and driver, the third dry run's
   log, the third stop report, the second independent check's
   answer verbatim, and the README brought up to date. The first
   logged run stays, named as the run before the fix. The commit
   message lists each new or changed file's sha256. The files are
   scanned before the commit. Then STOP. Nothing is pushed.
4. `tools/excel-set/src/m11/items.rs` describes a prefixed
   `CONCAT` as refused as a function. It is 0.3.0's Excel set and
   stays as written; part 4's set is new.

## Planning ruling F: the second record, a branch not taken (2026-12-27)

Read by planning: commit 2665186 (ruling E) and the record
dc7824f (seven files new or changed, each file's sha256 equal to
the commit message's, by planning's own command; 19 files in the
folder; no home path or private string in them); the second
logged run's log (127 as expected, 0 not, exit 0, counted by
planning); the second independent check's answer in full.

The second check found a second change that no ruling states.
`IF`, `IFERROR` and `CHOOSE` evaluate only the branch they take,
and `classify` decides before evaluation whether a formula is
kept. So since f920245:

- A formula with one of the 31, in its stored form, in a branch
  that is not taken was kept as `other_function`. It is now
  computed and written.
- A formula with a prefixed name of the standard's list
  (`_xlfn.SUM`) in a branch that is not taken was computed and
  written. It is now kept as `other_function`, and the workbook
  asks for a recalculation.
- A cell that calls one of the 31 can now be stale or left on a
  cycle, as a cell that calls any computed function can.

The implementing session showed the first two on a fictional
workbook at dd3c9f7 and at the tip.

1. All three are accepted as they are. The first and the third
   are how a computed function behaves, and what P2 and P3 give
   in any case. The second follows from the stored-name rule: a
   formula that calls a name the crate does not know is kept,
   wherever the call stands.
2. Ruling A 5 is widened. P1 changes 0.4.0's behaviour for a
   formula that calls a prefixed name of the standard's list
   anywhere in its text: it is kept as `other_function`, where
   0.4.0 refused it if the call was reached and computed it if
   not. Part 4's changelog says so.
3. A test of `recalculate` holds each of the two forms and the
   bare newer name in such a branch, with the result and whether
   the workbook asks for a recalculation.
4. The record's sentence that equal counts over the 39 show
   nothing else moved was wrong and is corrected in the README:
   the whole-workbook comparison has its own rule for a kept
   cell and never calls `recalculate`. From P2 on, a behaviour
   of `recalculate` is proved by a test of `recalculate`, and
   the design note says for each rule which of the two paths
   proves it.
5. P1 closes with one more run. The commit of ruling 3 holds
   tests alone, so no dry run goes before: ONE logged run of the
   driver at it, under `specs/0073` ruling A 1. A run that fails
   is a finding and the phase stops. Then the independent check,
   given the corrected README, and a third record commit as
   ruling E 3 describes. Then STOP.
6. If the tests of ruling 3 show a result other than this
   ruling states, nothing is changed to make them pass: the
   phase stops with the result.

## Planning verification: P1, and ruling G (2026-12-27)

Read by planning: commits cf5cb57 (ruling F), 17a38df (one test
file, 43 lines) and the record dcfd22f (four files new or
changed, each file's sha256 equal to the commit message's, by
planning's own command; no home path or private string in the
folder); the closing run's log `run-3.log` (1774 lines, sha256
0e8693bd...); the third independent check's answer in full.

The closing run, counted by planning: 145 as expected, 0 not, 0
FINDING, exit 0, at 17a38df. Tests on each target: emend-calc
359, calc-survey 149, ref-survey 31. The budget is 420120. The
corpus calls each bare name 0 times, and equals its manifest
before and after. The test of ruling F 3 gives the results that
ruling states.

The third check found no fault in the code. It found ruling F 2
too broad: `classify` reads a formula's own text and does not
look into a defined name's text. The implementing session ran a
fictional workbook at dd3c9f7 and at 17a38df: a formula that
reads a name whose text calls `_xlfn.SUM` is refused as
`function` where the call is reached and computed where it is
not, at both commits.

P1 is DONE. Three logged runs stand in the record: the first
before the fix, the second with it, the third with the tests of
ruling F.

Ruling G:

1. Ruling F 2 is corrected: "anywhere in its text" means the
   formula's own text. A prefixed name of the standard's list
   inside a defined name's text behaves as in 0.4.0. The code
   stays as it is. Part 4's changelog line states this limit.
2. P2's first code commit adds a test of that case, with the
   class, and corrects the comment of 17a38df's test.
3. A cell that reads an affected cell follows it, computed or
   stale. This is ruling F 1's consequence and is recorded.
4. Carried to part 4's Excel questions, in one list: what Excel
   gives for a prefixed name of the standard's list, for a bare
   newer name, for an outer `SUBTOTAL` over a cell that calls a
   prefixed `SUBTOTAL`; and the stored text of `XMATCH`.
5. P2 begins with its design note, outside the tree, for the 14
   functions of "Logic, text, by criteria, lookup and
   information (P2)". Beside what that section asks, the note
   gives: for each rule, whether a test of the evaluator or a
   test of `recalculate` proves it (ruling F 4); every reader of
   each function it changes (ruling D 6); and how a name leaves
   `NEWER` for `FUNCTIONS`. No code before planning's word.

## Planning ruling H: P2's design note and the word to code (2026-12-27)

Read by planning: the doc commit bbb5a8b (the two files at
planning's hashes, tree clean) and the note
`<home>/.cache/emend-build/m14p1-p2/design-note.md` (281 lines,
sha256 435a786a...), in full.

The note is accepted with the changes below. Its rules marked as
choices stay choices: each gets a tagged case in P4 and goes to
part 4's Excel check, and no document names a function as proved
before that check.

1. ASK 1, `XLOOKUP`'s shapes: accepted. The spec's sentence was
   planning's slip. The lookup area is one row or one column and
   the return area has the same rows and columns. Any other
   shape, areas of unequal length among them, is refused.
2. ASK 2, the class: accepted, with one change. Its key is
   `lookup_not_computed`, since item 3 gives it a second use. The
   classes are 24 in P2 and 23 after P3; ruling A 4's figure for
   P3 is corrected to 23.
3. ASK 3, the binary search modes: not as proposed. Microsoft's
   page says an unsorted area gives invalid results, so a value
   computed there by `MATCH`'s steps may not be Excel's.
   `XLOOKUP` and `XMATCH` under search mode 2 or -2 read the
   whole line first and are refused as `lookup_not_computed`
   unless it is sorted. Sorted means: no error cell; empty cells
   only after the last value; each value and the next in order,
   by the order the comparison operators give, the kinds
   included. On a sorted line the search is `MATCH`'s. Which of
   several equal values is found stays a choice for part 4.
   `MATCH` itself does not change.
4. ASK 4, `ISFORMULA`: accepted, with the stated limit.
5. ASK 5, `CONCAT` and `TEXTJOIN` over an expression on areas:
   `SUM`'s rule is accepted as a choice. P4 gives it a tagged
   case, and part 4 asks Excel with the formula stored as a
   plain formula.
6. ASK 6, `if_not_found` evaluated whether or not it is needed:
   accepted as a stated limit. A refusal there can only keep a
   cached value.
7. The driver takes away the new functions' lines and the two
   classes' lines from the whole-workbook output, checks each is
   0 or `unproven`, and compares the rest with the base, as the
   note's section 4 says.
8. The tests are those of the note's section 5, with two more
   for item 3: a sorted line and an unsorted one under each
   binary mode, in the evaluator.
9. The word: P2's code may be written as the note describes
   with these changes, ruling G 2's test in the first code
   commit, then ONE dry run under `specs/0073` ruling A 1, then
   the stop report. The stop report names every reader of each
   function changed. Nothing is pushed.

## Planning ruling I: P2's dry run, a fault in the graph (2026-12-27)

Read by planning: commits 49cbe83 (ruling H) and 2739c43 (23
files of `crates/emend-calc/src`), tree clean; the dry run's log
`<phase>/dry1/run.log` (2054 lines, sha256 6e4eeb87...) and the
stop report (113 lines, sha256 e14e1a7c...); the module comment
of `graph.rs`.

The log, counted by planning: 243 as expected, 0 not, 0 FINDING,
exit 0. Tests on each target: emend-calc 399, calc-survey 149,
ref-survey 31. The budget is 420120. The corpus equals its
manifest before and after. Planning has not yet read P2's diff;
it does so before the word for the logged run.

The implementing session found a fault outside the run, by a
probe on a fictional workbook. `graph.rs` gives no edge for
anything inside the arguments of `ROW`, `COLUMN`, `ROWS` and
`COLUMNS`, since a reference there is not read. A call there
reads its own arguments. With `ROW(INDEX(D1:D4,A1))`, an edit of
A1 does not feed the cell: it keeps its cached value, is not
reported, and the workbook does not ask for a recalculation. The
fault is in 0.3.0 and 0.4.0 as published. Its rule is in the
graph's own comment, so it was specified so, in `specs/0065`:
the slip is planning's.

1. The fault is fixed now, in `graph.rs`, in a commit of its
   own, with P2 held open for it.
2. The rule: inside the arguments of those four functions, a
   written reference and a table reference give no edge, in
   parentheses too. A call is walked as anywhere else, at any
   depth. A defined name is walked by the same rule applied to
   its text: its references give no edge, a call in it is
   walked. Any other expression there, an operator's operands
   among them, is walked as anywhere else.
3. If the walk of a name cannot carry the rule into its text,
   the phase stops and asks. A name there is not given its
   edges as a whole: that could put a cell on a cycle that was
   computed before.
4. `OFFSET`'s first argument has the same form of rule. Every
   edit feeds a formula that calls `OFFSET`, so no edit is
   missed there; the stop report confirms it by a test or says
   otherwise.
5. Tests of `recalculate`: for each of the four functions, a
   call inside whose argument is edited, fed and computed; a
   name whose text holds such a call; a plain reference inside
   that still gives no edge, by a cell that reads itself through
   `ROW` and is computed, not left on a cycle. Each test fails
   at 2739c43; the driver shows it.
6. The graph's counts over the 39 may change. The dry run
   prints each count that differs from the base, and a changed
   count stops the phase for planning's reading. Nothing is
   adjusted to make it equal.
7. Then ONE dry run of the whole driver at the fix commit, under
   `specs/0073` ruling A 1, and a stop report that names every
   reader of what the fix changes.
8. How the fault reaches users of 0.4.0 is the maintainer's
   decision, which planning asks now. Until it is made nothing
   is pushed and no document changes.

## Planning ruling J: the fix's dry run, P2's diff, the word (2026-12-27)

Read by planning: commits f99d61b (ruling I) and 78d14a9
(`graph.rs` and two test files), tree clean; the second dry
run's log `<phase>/dry2/run.log` (sha256 163f1edb...) and the
second stop report (sha256 611e555e...); the diff of `graph.rs`
in full; P2's diff of 2739c43 in every file that is not a test:
`eval.rs`, `functions.rs`, `criteria.rs`, `information.rs`,
`aggregate.rs`, `lookup.rs`, `text.rs`, `recalc.rs`,
`recalc/book.rs`, and the new `join.rs` and `lookup/xlookup.rs`
whole.

The log, counted by planning: 280 as expected, 0 not, 0 FINDING,
exit 0, at 78d14a9. Tests on each target: emend-calc 408,
calc-survey 149, ref-survey 31. Eight of the nine new tests fail
with 2739c43's `graph.rs`, as the control expects; the ninth
(`OFFSET`) passes on both, as ruling I 4 asked it to show. The
budget is 420120. The whole-workbook output over the 39 is the
first dry run's byte for byte. The corpus equals its manifest
before and after.

The diffs do what rulings H and I say. In the graph a reference
or a table reference in those four functions' argument gives no
edge, as a name's whole text too; a call, a prefix and an
operator's operands are walked. `sorted` in `xlookup.rs` is
ruling H 3's definition.

The maintainer decided on 2026-12-27, in the planning session,
how the fault of ruling I reaches users: the fix ships with
0.5.0, and the fault of 0.4.0 is stated on main now.

1. The two points of the stop report are accepted. The corners
   of a range written with the range operator give edges inside
   those arguments. `ROWS` and `COLUMNS` over `IF`, refused as
   `array_argument` when reached, are now reported where the
   edit was missed before.
2. The limit the stop report gives for `OFFSET`'s first argument
   (a call there that reads a cell computed later in the run is
   refused as `cell_refused`, reported) is recorded for part 4's
   documents.
3. The word: ONE logged run of the driver at this ruling's doc
   commit, code commit 78d14a9, under `specs/0073` ruling A 1.
   Then the independent check, given this spec, the diffs of
   2739c43 and 78d14a9, the draft report, the logs and this word
   as a file. Its third question covers the README's sentences
   about `recalculate` as ruling F 4 asks.
4. The record, under `records/logs/m14p1-p2`: the logged run's
   log and driver, the two dry runs' logs, the two stop reports,
   the design note, the check's answer verbatim, a README. The
   note's saved pages and probe workbooks are not committed. The
   files are scanned before the commit; its message lists each
   file's sha256. Then STOP. Nothing is pushed.
5. The statement of the fault, by the maintainer's decision, is
   an exception to "part 1 writes no document sentence". After
   P2's record, one commit adds to `docs/calculation.md`, under
   "Other limits", and to the changelog's unreleased section, a
   statement that 0.3.0 and 0.4.0 miss an edit read only through
   a call inside `ROW`, `COLUMN`, `ROWS` or `COLUMNS`, with the
   form `ROW(INDEX(D1:D4,A1))`, what the caller sees (the cached
   value kept, nothing reported, no recalculation asked), and
   that the fix is on main for 0.5.0. Planning drafts the two
   texts and sends them; the implementing session does not write
   them. They go out with part 1's close-out push.

## Planning verification: P2, and ruling K (2026-12-28)

Read by planning: commit cb47d29 (ruling J) and the record
ddf642c (nine files under `records/logs/m14p1-p2`, each file's
sha256 equal to the commit message's, by planning's own command;
no home path or private string in them); the logged run's log
(sha256 80f97624...); the independent check's answer in full.

The logged run, counted by planning: 284 as expected, 0 not, 0
FINDING, exit 0, at cb47d29 with code 78d14a9, ended
2026-12-28T02:39:47Z. Tests on each target: emend-calc 408,
calc-survey 149, ref-survey 31. The budget is 420120.

The check found no wrong value in the fourteen. It found one
effect no ruling states, and six rules with no test.

P2 is DONE, with the points below carried.

Ruling K:

1. The effect is accepted. Since 78d14a9 a call inside the
   argument of `ROW`, `COLUMN`, `ROWS` or `COLUMNS` gives the
   edges it gives anywhere, `INDEX`'s whole first area among
   them, and so do a range's corners. A formula whose new edge
   leads to a kept, refused or stale cell that the edits feed is
   stale where it was computed before. It is reported and the
   workbook asks for a recalculation; no value is wrong. Part
   4's documents state it as a limit. Narrowing the edges inside
   those arguments is not done in Milestone 14.
2. The six tests the check names go into P3's first code commit,
   apart from P3's own tests and named as P2's: the array places
   of `XLOOKUP` and `XMATCH` refusing an expression over an area
   as `array_argument`; `SWITCH(0.3,0.1+0.2,5,6)`; `XMATCH(3,3)`;
   `XLOOKUP` with its areas on another sheet; the range corners'
   edges; `ISFORMULA` of a kept formula that an edit feeds.
   P3's driver shows the first fails with those places removed.
3. The check's test of removing code to see whether a test fails
   is made a habit: from P3 on, the stop report names, for each
   new refusal and each new argument place, the test that fails
   without it.
4. Ruling J 5's two texts are written by planning with this
   ruling: a bullet under "Other limits" of
   `docs/calculation.md` with its source, and a section
   "Unreleased" at the head of `CHANGELOG.md`. They are in the
   doc commit. Nothing else in a document changes before part 4.
5. P3 begins with its design note, outside the tree, for the 17
   functions of "Statistics, rounding and dates (P3)". Beside
   what that section asks, the note gives what ruling G 5 asked
   of P2's, and how `NEWER` and `not_yet_computed` are removed
   (23 classes after, ruling H 2). No code before planning's
   word.

## Planning ruling L: P3's design note and the word to code (2026-12-28)

Read by planning: the doc commit 986fb58 (the four files at
planning's hashes, tree clean) and the note
`<home>/.cache/emend-build/m14p1-p3/design-note.md` (254 lines,
sha256 e05bd9cd...), in full.

The note is accepted as written. Its rules marked as choices
stay choices: each gets a tagged case in P4 and goes to part 4's
Excel check.

1. ASK 1: accepted. The eight are second names of the older
   function's value. An edge under one is labelled by the older
   name in the tools' counts; the record says so.
2. ASK 2: accepted as a choice. `DAYS` takes the whole day of
   each number.
3. ASK 3: accepted. `DAYS` reads a text as `DATEVALUE` does.
4. ASK 4: accepted as choices. A boolean is `#VALUE!` in the two
   `.INTL` functions, the weekend included, and in `ISOWEEKNUM`;
   it is 1 or 0 in `DAYS`.
5. ASK 5: accepted as a choice. A weekend number not listed is
   `#NUM!` in both functions.
6. ASK 6: accepted, with a case for part 4. `FLOOR.MATH`'s mode
   follows the page's default and example.
7. The two points the note asks planning to read closely are
   accepted. An error cell in a reference is the result of
   `STDEV.S` and its three siblings, as Excel gave for the older
   names. `FLOOR.MATH` and `CEILING.MATH` with a significance of
   0 give 0, by LibreOffice alone; part 4 asks Excel.
8. `NEWER` and `not_yet_computed` are removed as the note's
   section 3 says: 172 names, 23 classes.
9. The tests are those of the note's section 5, with P2's six of
   ruling K 2 in the first code commit, and the removals of
   ruling K 3 shown by the driver.
10. The word: P3's code may be written as the note describes,
    then ONE dry run under `specs/0073` ruling A 1, then the
    stop report. The stop report names every reader of each
    function changed, and for each new argument place and check
    the test that fails without it. Nothing is pushed.

## Planning ruling M: P3's dry run and the word (2026-12-28)

Read by planning: commits d95e6a7 (ruling L) and d9a3a62 (18
files of `crates/emend-calc/src`), tree clean; the dry run's log
`<phase>/dry1/run.log` (2498 lines, sha256 8f65a36f...) and the
stop report (88 lines, sha256 9bd3e96b...); P3's diff in every
file that is not a test: `eval.rs`, `aggregate.rs`, `dates.rs`,
`math.rs`, `numeric.rs`, `statistics.rs`, and the table of
`functions.rs`.

The log, counted by planning: 282 as expected, 0 not, 0 FINDING,
exit 0. Tests on each target: emend-calc 429, calc-survey 149,
ref-survey 31. The budget is 420120. The corpus equals its
manifest before and after. Planning's grep finds neither `NEWER`
nor the class `not_yet_computed` in the crate or the tools.

The diff does what ruling L accepted. Planning worked the
weekend numbers 1, 2, 7, 11 and 17 and the seven-mark text
through `days_off` by hand, and the four rows of the note's
table of signs and modes through the `CEILING.MATH` arm; each
gives the note's result.

1. The diff and the driver's 21 removals are accepted. What was
   not tried by removal (the argument limits, the order of
   errors, `COVARIANCE.P` of no pair) has an assertion each, as
   the stop report says.
2. `WORKDAY.INTL` with a count of days that has a fraction
   truncates toward 0, as `WORKDAY` does; LibreOffice rounds
   down. It is a choice, with a tagged case in P4.
3. The word: ONE logged run of the driver at this ruling's doc
   commit, code commit d9a3a62, under `specs/0073` ruling A 1.
   Then the independent check, given this spec, the diff, the
   draft report, the logs and this word as a file.
4. The record, under `records/logs/m14p1-p3`: the logged run's
   log and driver, the dry run's log, the stop report, the
   design note, the check's answer verbatim, a README. The
   note's saved pages and probe workbooks are not committed.
   The files are scanned before the commit; its message lists
   each file's sha256. Then STOP. Nothing is pushed.

## Planning ruling N: P3's failed logged run and the second (2026-12-28)

Read by planning: commit fc11ba0 (ruling M), tree clean; the
logged run's log `<phase>/logged/run.log` (2501 lines, sha256
968de0d8...).

The logged run at fc11ba0, code d9a3a62, ended 285 as expected,
1 not, 0 FINDING, exit 1. The line that failed is the gate's
step 9: the privacy scan exited 2, which is an error of the scan
and not a finding, and printed nothing. The implementing session
infers that the temporary disk, shared with other sessions, was
full during the scan; no log shows it. Its own run of the scan
alone afterwards, with its temporary files on the main disk,
passed: 1507 commits, 6768 blobs, 0 findings. That run is a
diagnosis and replaces nothing.

1. The failure is a finding, recorded here. The failed run's log
   and driver go into the record, named as the failed run. The
   cause stays written as inferred.
2. The named fix is accepted: the driver sets its temporary
   directory to one under the run's own directory for every
   lane, and checks before the lanes that the disk has the
   space. The gate and the privacy script do not change. The log
   writes that path as `<run>`.
3. The word: ONE second logged run of the whole driver at this
   ruling's doc commit, code commit d9a3a62, under `specs/0073`
   ruling A 1. The changed driver may be tried first with its
   lanes stubbed, on fictional files. A run that fails again is
   a finding and the phase stops.
4. Then ruling M 3's independent check and ruling M 4's record,
   with both logged runs' logs and drivers. Then STOP. Nothing
   is pushed.

## Planning verification: P3, and ruling O (2026-12-28)

Read by planning: commit 118820d (ruling N) and the record
1b77485 (nine files under `records/logs/m14p1-p3`, each file's
sha256 equal to the commit message's, by planning's own command;
no home path or private string in them); the second logged run's
log (sha256 ef8512a3...); the independent check's answer in
full.

The second logged run, counted by planning: 294 as expected, 0
not, 0 FINDING, exit 0, at 118820d with code d9a3a62, ended
2026-12-28T03:54:21Z. The failed run is in the record with 285
and 1. Tests on each target: emend-calc 429, calc-survey 149,
ref-survey 31. The budget is 420120.

The check found no wrong value. It changed the code in a copy,
one rule at a time, and for seven changes no test failed. Ruling
M 1 said that the argument limits and the order of errors each
have an assertion; planning took that from the stop report and
did not test it. It is corrected here: they do not all have one.

P3 is DONE, with the points below carried.

Ruling O:

1. Tests for the four gaps go into P4's first commit, named as
   P3's: the argument limits of all 31, written out in the test
   and not read from the table; `WORKDAY.INTL`'s seven days off
   judged before a start out of range; a `COVARIANCE` past the
   doubles as `#NUM!`, with the false comment corrected;
   `DAYS` of a text with a day and a month and no year, refused
   as `today_not_given` when no date is given. P4's driver shows
   each fails with its rule changed.
2. The whole-workbook comparison over the 39 shows nothing older
   moved only for what the corpus reads. The record's README
   says which older functions the corpus does not read. From P4
   on, a claim that older behaviour is unchanged names the test
   or the corpus count that shows it.
3. A stop report's sentence that a rule has a test names the
   test. Planning accepts no such sentence without the name.
4. P4 begins with its design note, outside the tree, for "The
   reference run and the size (P4)": the generator's cases for
   the 31, at least five a function, with a tagged case for each
   choice recorded in the P2 and P3 notes and in rulings H, L
   and M 2; the comparison with the pinned LibreOffice image as
   `specs/0068` P3 ran it; the controls; the size of the
   evaluator's consumer beside the last recorded figure. The
   note lists, for part 4, every choice and every question for
   Excel gathered in rulings G 4, J 2 and K 1 and in the notes.
   No code before planning's word.

## Planning ruling P: P4's design note and the word to code (2026-12-28)

Read by planning: the doc commit 0ff86cd (the two files at
planning's hashes, tree clean) and the note
`<home>/.cache/emend-build/m14p1-p4/design-note.md` (235 lines,
sha256 a746d15b...), in full.

The note is accepted with the points below.

1. ASK 1: accepted. A LibreOffice cause may be tagged in the
   first commit of the cases where a saved probe of P2 or P3
   shows that same form's difference. The stop report lists each
   such tag with its probe line. Every other case stays
   untagged, and an untagged difference is a FINDING, as is a
   case tagged with a LibreOffice cause that agrees.
2. ASK 2: accepted. P4 makes no corpus run while no code outside
   tests and the case file changes from d9a3a62; the driver
   checks it. A fix brings the corpus run back, under
   `specs/0073` ruling A 1.
3. ASK 3: accepted. The three questions that are no case of the
   31 go into part 4's own lines.
4. ASK 4: accepted for this file. The four formulas are listed
   as not sent, and the two the note names are asked in their
   place. That Excel refuses the four is an expectation, not a
   reading: part 4 sends each in a workbook of its own, so that
   a refusal cannot keep another case from being read.
5. The comparison of the older case files at dd3c9f7 and at the
   code commit is a lane of the driver, as the note's section 4
   says, with its stated limits. A control: one value changed in
   a copy of one output makes the comparison fail.
6. The size is measured as the note's section 5 says: both
   commits in one run at one path, the figures of dd3c9f7 within
   48 bytes of the recorded 332940 and 463316 or the run stops.
7. The list for part 4 in the note's section 6 is accepted as
   the start of part 4's spec.
8. The word: the first commit holds ruling O 1's four tests; the
   case file and its test follow in a commit of their own; then
   ONE dry run and the stop report. The stop report names, for
   each difference, its tag and cause, and for each test its
   name. Nothing is pushed.

## Planning ruling Q: P4's dry run, three tags, the word (2026-12-28)

Read by planning: commits 79ff413 (ruling P), 76a2f23 (four test
files) and 27d51b7 (the case file and its test), tree clean; the
dry run's log `<phase>/dry1/run.log` (3071 lines, sha256
0c190406...) and the stop report (187 lines, sha256
80f6be7a...), in full with its two appendices.

The log, counted by planning: 299 as expected, 0 not, 3 FINDING,
exit 1. The three findings are cases with no tag that differ
from LibreOffice: numbervalue-11, numbervalue-19 and isformula-6.
The reference run read 375 cases and both controls: 265 agree,
99 differ, 11 are refused. Of the 99, 47 are tagged choices, 49
tagged LibreOffice causes and 3 untagged. The older case files
give the same bytes at dd3c9f7 and at 27d51b7. The size, inside
the run: 332956 to 353152 with `recalculate` not linked, 463284
to 488320 with it linked. The budget is 420120. No corpus was
read.

1. The three findings are recorded. None is read as a fault of
   `emend-calc`.
2. numbervalue-11 takes the tag `LO-numbervalue-empty`:
   Microsoft's page gives 0 for the empty text and LibreOffice
   gives `#VALUE!`. isformula-6 takes `LO-isformula-value`, the
   cause of isformula-3.
3. numbervalue-19 is not a LibreOffice cause. The page does not
   name an empty cell, so 0 there is a choice. It takes a tag of
   a choice, `Q-numbervalue-empty-cell`, and goes to part 4's
   Excel check with the others.
4. The departures from the note are accepted: 375 cases, 15
   LibreOffice causes each with its probe line, five
   `NUMBERVALUE` cases that do not name both separators.
5. One commit changes the three cases' tags, the header's lists
   and the test's lists. No code changes.
6. No second dry run goes before: the fix is named and changes
   no code. The word: ONE logged run of the driver at that
   commit, the driver holding the totals 265, 99 and 11 with no
   case untagged. A run that fails is a finding and the phase
   stops. No corpus run while ruling P 2's condition holds.
7. Then the independent check, given this spec, the diffs of
   76a2f23, 27d51b7 and the tags commit, the draft report, the
   logs and this word as a file.
8. The record, under `records/logs/m14p1-p4`: the logged run's
   log and driver, the dry run's log, the stop report, the
   design note, the reference run's table by function and its
   list of every difference with tag and cause, the size
   figures, the check's answer verbatim, a README. The files
   are scanned before the commit; its message lists each file's
   sha256. Then STOP. Nothing is pushed.

## Planning verification: P4, and ruling R (2026-12-28)

Read by planning: commits fb5a808 (ruling Q), 87c826f (three
case lines' tags, the header's lists and the test's list) and
the record 7d29d84 (nine files under `records/logs/m14p1-p4`,
each file's sha256 equal to the commit message's, by planning's
own command; no home path or private string in them); the logged
run's log (3095 lines, sha256 6ea01656...); the independent
check's answer.

The logged run, counted by planning: 308 as expected, 0 not, 0
FINDING, exit 0, at 87c826f, ended 2026-12-28T04:45:50Z. The
reference run: 375 cases, 265 agree, 99 differ, 11 refused, none
untagged. The size inside the run: with `recalculate` not linked
332956 at dd3c9f7 and 353152 at 87c826f, a change of 20196; with
it linked 463268 and 488320, a change of 25052. The linked start
is 48 from the recorded 463316, the most ruling P 6 allows; the
dry run's start was 463284 with the same end. The budget is
420120.

P4 is DONE. Part 1's four phases are done.

Ruling R:

1. The check's points go to part 4, and no code changes before
   Excel answers. `QUARTILE.INC` and `QUARTILE` with a quart
   between -1 and 0 give the smallest value, since the quart is
   truncated before its range is judged; Microsoft's page states
   both rules and not their order. 0.4.0 publishes the same for
   `QUARTILE`. Part 4 asks Excel for both names and for
   `PERCENTILE`'s like case.
2. Part 4's first phase corrects the tags before the cases are
   staged for Excel: quartile-inc-3, xmatch-4, xmatch-8 and
   xor-8 become choices; the sentence of the cause
   `LO-separators` is corrected.
3. Part 4's first phase adds the cases the check found missing:
   `NUMBERVALUE` with `,` alone as the decimal separator and of
   a time; a `COVARIANCE` with two different errors; the two
   `.INTL` functions' other orders of errors; a tie under match
   mode 1; a lookup value of more than one cell; `XMATCH`'s
   modes. `ISFORMULA` of a cell that an array formula fills
   cannot be planted by the case file and joins part 4's own
   lines.
4. The test of the 31's argument counts takes a panic for a
   count let through. The next code commit of the milestone
   makes a panic a failure of the test.
5. The size is recorded as measured. The linked start at the
   limit of 48 is a note for part 4's size record, which
   measures again.
6. Part 1 closes with a push of main, no tag: the doc commit of
   this ruling, then the pre-push readings of `specs/0073`
   ruling E items 2 to 5 over the range from dd3c9f7, planning's
   own scan and word naming the tip, and the maintainer's typed
   authorisation in the implementing session naming main. The
   push carries the fix of the graph's fault and its statement
   in the changelog and `docs/calculation.md`.

## Planning verification: the close-out (2026-12-28)

Read by planning, by its own commands, after the implementing
session's report: the remote's main is
39461a29bf166e33a75d9925752fe9ae2fd5e560 and the local main is
level with it, the tree clean; the tag `v0.4.0` is unchanged at
c819ec8; the runs of that head, `ci` 52229267074 and `msrv`
52229267063, both ended in success. Planning's word was the file
`<home>/.cache/emend-planning/push-word-m14p1-2026-12-28.md`
(sha256 b84ec8c5...); the maintainer typed the authorisation in
the implementing session. No record commit follows.

Part 1 is DONE and PUSHED.
