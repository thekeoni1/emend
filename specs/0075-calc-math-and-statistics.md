# 0075: Milestone 14 part 2, math and statistics

Status: written 2026-12-28 under the milestone's decisions (the
maintainer, in the planning session, 2026-12-27: the scope, the
proof and release, and the lists of 102 by name). PART DONE and
PUSHED 2026-12-29 (main at e7eda0b, no tag).
Follows `specs/0074-calc-newer-functions.md`.

Part 2 gives `emend-calc` 47 functions of the standard's list:
24 of math and 23 of statistics.

## Goal

1. Implement the 47 functions.
2. Prove each against a second implementation: a generated,
   fictional workbook of cases, calculated by the pinned
   LibreOffice image, compared with `emend-calc`'s values.
3. Measure the size.

Part 2 writes no document sentence and releases nothing. The
Excel check of these functions is part 4's.

## Facts at drafting

- Part 1 is pushed: origin `main` at 39461a2, `ci` 52229267074
  and `msrv` 52229267063 success, the tag `v0.4.0` unchanged at
  c819ec8 (read by planning 2026-12-28).
- `emend-calc` computes 172 function names, eight of them second
  names of an older function (`specs/0074`, P3).
- Its size at 87c826f: 353152 section bytes with `recalculate`
  not linked, 488320 with it linked
  (`records/logs/m14p1-p4/README.md`). The core's budget is
  420120.
- Whether the corpus calls any of the 47 is not read here. P1's
  design note gives, from the survey's counts by name over the
  39, the calls of each of the 47. Every corpus count that moves
  is then explained by those calls and by nothing else.
- Each of the 47 is in the list the tools hold
  (`tools/ref-survey/src/functions.rs`) and is stored with no
  prefix.

## The 47

- Math (24): `SIN`, `COS`, `TAN`, `ASIN`, `ACOS`, `ATAN`,
  `ATAN2`, `SINH`, `COSH`, `TANH`, `ASINH`, `ACOSH`, `ATANH`,
  `DEGREES`, `RADIANS`, `EVEN`, `ODD`, `FACT`, `COMBIN`,
  `PERMUT`, `QUOTIENT`, `GCD`, `LCM`, `SQRTPI`.
- Statistics (23): `AVEDEV`, `DEVSQ`, `GEOMEAN`, `HARMEAN`,
  `TRIMMEAN`, `STDEVA`, `STDEVPA`, `VARA`, `VARPA`, `COVAR`,
  `PEARSON`, `RSQ`, `STEYX`, `FORECAST`, `SKEW`, `KURT`,
  `PERCENTRANK`, `STANDARDIZE`, `FISHER`, `FISHERINV`,
  `SUMX2MY2`, `SUMX2PY2`, `SUMXMY2`.

## What carries from part 1

These hold in every phase, and each design note says how it
meets them:

- A function follows the rules the 172 follow: the coercion of
  `specs/0062`, the array-argument rule of `specs/0063` ruling
  I, an error argument returned, a refusal under a counted class
  where a rule is not implemented.
- A rule Microsoft's page states is marked as stated, with the
  page's title. A rule it does not state is a choice: it gets a
  tagged case in P3 and goes to part 4's Excel check.
- Every reader of a function the phase changes is named in the
  note and in the stop report, with what it does after the
  change (`specs/0074` ruling D 6).
- A sentence that a rule has a test names the test. For each new
  argument place, each new check and each argument limit the
  driver changes the rule in a copy and shows the named test
  fail (`specs/0074` rulings K 3 and O 3).
- A behaviour of `recalculate` is proved by a test of
  `recalculate` (`specs/0074` ruling F 4): each of the 47
  computed and written, and fed by an edit in an argument.
- A claim that older behaviour is unchanged names the test or
  the corpus count that shows it (`specs/0074` ruling O 2). The
  driver compares the four older case files, `0068` to `0074`,
  at 39461a2 and at the code commit.
- Every corpus run follows `specs/0073` ruling A 1: the tools
  read copies outside the tree, and the driver checks the corpus
  against its manifest before and after and stops on a
  difference.
- The driver keeps its temporary files under the run's own
  directory (`specs/0074` ruling N 2).

P1's first code commit also makes a panic a failure in the test
of the 31's argument counts (`specs/0074` ruling R 4).

## Math (P1)

The 24 functions.

- The trigonometric and hyperbolic functions and their inverses
  give `#NUM!` outside their domain: `ASIN` and `ACOS` outside
  -1 to 1, `ACOSH` below 1, `ATANH` at or past -1 and 1.
  `ATAN2(0,0)` is `#DIV/0!`. The note states the size of
  argument past which Excel gives `#NUM!` for `SIN`, `COS` and
  `TAN`, with its source, or marks it a choice.
- The same double on both targets. The host and i686 musl may
  link different math routines. The note says which routines
  each function uses, whether the two targets can differ in the
  last digits, and how a test shows they do not. It says the
  same of `EXP`, `LN`, `LOG`, `LOG10` and `POWER`, computed
  since 0.4.0.
- The last digits against Excel are not known before part 4. A
  difference there is ruled then, as the financial functions'
  was in `specs/0071`.
- `DEGREES` and `RADIANS` convert by pi as `PI` gives it.
- `EVEN` and `ODD` round away from 0 to the next even or odd
  whole number.
- `FACT` truncates its number; below 0 is `#NUM!`, and so is a
  result past the doubles. `COMBIN` and `PERMUT` truncate both
  numbers and give `#NUM!` for a number below 0 or a chosen
  count above the number. The note states how each is computed
  so that a result that is a whole number is exact where a
  double can hold it.
- `QUOTIENT` truncates the quotient toward 0; a divisor of 0 is
  `#DIV/0!`.
- `GCD` and `LCM` truncate their numbers, take areas, and give
  `#NUM!` for a number below 0. The note states the largest
  number each takes and the result past it.
- `SQRTPI` gives `#NUM!` below 0.
- A result that is not finite is `#NUM!`.
- Tests on both targets: each function, each argument rule, each
  error it returns.

## Statistics (P2)

The 23 functions.

- `AVEDEV`, `DEVSQ`, `GEOMEAN`, `HARMEAN`, `SKEW` and `KURT`
  take the cells `AVERAGE` takes. `GEOMEAN` and `HARMEAN` give
  `#NUM!` for a number at or below 0. `SKEW` needs three numbers
  and `KURT` four, and a standard deviation that is not 0; else
  `#DIV/0!`.
- `TRIMMEAN` takes a percent from 0 to below 1, else `#NUM!`,
  and drops the count the page states, rounded down to an even
  number.
- `STDEVA`, `STDEVPA`, `VARA` and `VARPA` take the cells
  `AVERAGEA` takes.
- `COVAR` is a second name of `COVARIANCE.P`'s value, as
  `specs/0074` P3 foresaw. `PEARSON` is `CORREL`'s rule; the
  note says whether it is a second name.
- `RSQ`, `STEYX` and `FORECAST` pair their two areas as `SLOPE`
  does. The note states each one's errors for too few pairs and
  for no variance.
- `PERCENTRANK` takes a significance, 3 when not given, and
  truncates its result to it. The note states the result for a
  value between two of the array's, and outside them.
- `STANDARDIZE` gives `#NUM!` for a deviation at or below 0.
  `FISHER` gives `#NUM!` at or past -1 and 1.
- `SUMX2MY2`, `SUMX2PY2` and `SUMXMY2` pair their two areas and
  give `#N/A` for unequal counts.
- Tests on both targets, as P1.

## The reference run and the size (P3)

As `specs/0074` P4, over the 47:

- One case file, `tools/calc-survey/cases/0075.txt`, of
  fictional cases: at least five a function, covering each
  argument rule and each error of P1 and P2, with a tagged case
  for each choice.
- The pinned LibreOffice image recalculates it; `emend-calc`
  recalculates the same cells; the run counts agree, differ and
  refused by function.
- A difference has its cause found. It ends as a fix, or as a
  tagged case for part 4's Excel check. A tag that names a
  LibreOffice cause is used only where Microsoft's page states
  the rule LibreOffice departs from; anything else is a choice.
  No case is dropped to make the count agree.
- Controls: a case with a wrong expected value must be counted
  as a difference; the count of cases read equals the count
  written.
- Size: the two consumer costs at 39461a2 and at the code
  commit, in one run at one path.

## Acceptance

- P1 and P2: the tests pass on both targets; the gate passes;
  `emend-calc` depends on emend alone and holds no `unsafe`; the
  core budget is unchanged at 420120.
- P3: every difference fixed or tagged for part 4; the table by
  function in the record; the size with its commit.
- The whole-workbook recalculation over the 39 gives the counts
  of `records/logs/m14p1-p3/README.md` but for the lines the
  calls of the 47 move, each named with its count.

## How each phase runs

As `specs/0074`: a doc commit (rule GN), a design note outside
the tree, planning's word to code, the code, ONE dry run, a stop
report, planning's reading, planning's word, one logged run, the
independent check, the record commit local, STOP. A failed run
needs a named fix before another. A fault in a commit is fixed
by a new commit. A word given by message is handed to the
independent check as a file. The close-out pushes main with no
tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | math (24) | DONE 2026-12-28 (code d36eef0 to 8d3fd18; records 0f32ae5 and df24c6d, local; 196 names; tests 456 on both targets; the 24 add 12748 and 11372 section bytes; `records/logs/m14p2-p1/`; rulings A to J) |
| P2 | statistics (23), and two faults of 0.4.0 | DONE 2026-12-29 (fix ec8b926, the 23 d85c312, remedies to dcd7f33; record 873a149, local; 219 names; tests 516 on both targets; P1 and P2 add 32232 and 29256 section bytes over 39461a2; five logged runs and five checks; `records/logs/m14p2-p2/`; rulings K to T) |
| P3 | the reference run, the size | DONE 2026-12-29 (cases eb1ca5d, tags ed467b7; record d92d8bf, local; 792 cases against LibreOffice: agree 534, differ 256 each tagged, refused 2; `emend-calc` grows by 32232 and 29288 section bytes over 39461a2; `records/logs/m14p2-p3/`; rulings U to W) |
| Close | the close-out push, no tag | DONE and PUSHED 2026-12-29 (main at e7eda0b, 50 commits, no tag; ci 52551364870 and msrv 52551364892 success; "Planning verification: the close-out") |

## Out of scope

The other 24 of the standard's list and the limits to fix (part
3). The documents, the Excel check and the release (part 4). The
probability distributions and the functions that return an
array. Any change to the core's budget.

## Planning ruling A: P1's design note and the word to code (2026-12-28)

Read by planning: the doc commit dcaa102 (three files at
planning's hashes, tree clean, one commit over origin) and the
note `<home>/.cache/emend-build/m14p2-p1/design-note.md` (261
lines, sha256 5b4b1a2f...), in full. Checked by planning in the
primaries: `records/calc-survey-2026-12-12-674f51a.md` names
none of the 47 among its 5665 calls; the saved page of `PERMUT`
gives `#NUM!` for a number at or below 0; the saved pages of
`COT`, `SEC` and `CSC` state the limit 2^27.

The note is accepted with the points below. Its eight ASKs are
items 1 to 8.

1. ASK 1: accepted. The twelve trigonometric and hyperbolic
   functions and `ATAN2` are computed by routines of the crate,
   made of the four operations, the square root, rounding and a
   double's bits. No crate is added, no `unsafe`, and no code is
   copied from any project. The claim the code may make is the
   one its tests show: the same bits on the host and on i686
   musl. "The nearest double" is said only of the inputs a test
   holds. The claim holds for targets that compute in SSE2
   doubles; another target is a limit part 4 states.
2. ASK 2: accepted for P1. `EXP`, `LN`, `LOG`, `LOG10`, `POWER`,
   the operator `^` and the financial functions keep the
   standard library's routines here. That their last digits can
   differ between the two targets, in 0.4.0 too, is a finding of
   this note. Whether part 3 moves them is the maintainer's
   decision, since it adds to the milestone's list of limits and
   changes published digits; planning asks before part 3's spec.
3. ASK 3: accepted. `PERMUT` gives `#NUM!` for a number at or
   below 0, as its page says. This corrects the spec's "below
   0" for `PERMUT`'s number; `COMBIN` stays as written. The
   case `PERMUT(0,0)` goes to Excel.
4. ASK 4: accepted as a choice. A boolean written, or in a cell
   read as one value, is `#VALUE!` in `QUOTIENT`, `GCD`, `LCM`
   and `SQRTPI`. That the four share an origin with the six
   Excel answered for is the note's belief, not a source.
5. ASK 5: accepted as a choice. A text, a boolean or an empty
   cell in an area of `GCD` or `LCM` is passed over. The stop
   report says how the reader shared with `SUMSQ` gives item 4's
   `#VALUE!` for a boolean written, and names the test.
6. ASK 6: accepted as a choice: the whole part is taken before
   the range is judged. It joins `QUARTILE`'s question for
   Excel (`specs/0074` ruling R 1).
7. ASK 7: accepted as a choice. `SIN`, `COS` and `TAN` give
   `#NUM!` from 2^27 in size. Their own pages do not state it.
8. ASK 8: accepted as a choice: the 15-digit decimal in `EVEN`,
   `ODD`, `QUOTIENT` and every whole part.
9. The reference values of the tests (the 60-digit values, the
   171 factorials) are made outside the tree by a tool the stop
   report names with its version, and are not made by the code
   under test. The checksum test covers `ATAN2` as it covers
   the twelve.
10. The new module is named for what it holds, not `math2`.
11. The stop report gives the size the 128-bit arithmetic and
    the routines add on i686, as measured, and says whether any
    128-bit division is linked.
12. The word: the first code commit makes a panic a failure in
    the test of the 31's counts; then the code of the 24 and
    its tests; ONE dry run, with the corpus lanes under
    `specs/0073` ruling A 1; the stop report, naming each test
    and each reader. Nothing is pushed.

## Planning ruling B: P1's dry run, two changes, a second dry run (2026-12-28)

Read by planning: commits d36eef0 (the counts test), b71577d
(the 24) and 6216500 (four checks taken out), tree clean; the
code of `eval/angles.rs` and `eval/whole.rs` in full, the change
to `eval/math.rs`, and `eval/precise.rs` for any call of the
standard library's routines (none; no `unsafe`); the callers of
`one_value_each` and `fifteen`, by planning's grep (`math.rs`,
`angles.rs`, `whole.rs`, no other); the dry run's log (sha256
d4b72a7d...) and the stop report (sha256 fc90d248...).

The log, counted by planning: 231 as expected, 1 not, 0 FINDING,
exit 1. The one is control row 29: with the check for a count of
1 taken out of `choices`, no test fails. It is recorded as a gap
in a test. No result is read as wrong.

1. ASK 1: accepted. The two cases of `<phase>/fix-1.diff`
   (sha256 f3edd928...) are committed as they are.
2. ASK 2: the 128-bit steps come out, in a commit of their own.
   Code that no test holds does not stay. With it goes the
   hand-written division. The conditions:
   - a test in the tree holds `FACT`, `COMBIN` and `PERMUT` to
     reference values made outside the tree, every whole result
     below 2^53 exact, over a range the stop report states;
   - the driver repeats the wider comparison the report cites
     and logs its count, each value the nearest double;
   - what is known stays stated in the module: shown for the
     values compared, not proven for every number.
3. The departures are accepted: `one_value_each` shared by
   `math.rs` and the two new modules (the older functions read
   as before, by planning's reading of the diff); two modules
   for the note's one; the four checks of 6216500.
4. The part of the range check that stops the loop at a factor
   from 2^996 gets a row of the driver: the check changed in a
   copy, a named test of the largest calls run under a time
   limit, the row passing when the test fails or runs out of
   time. If no such test can be written, the stop report says
   why and the part is listed in the record as held by none.
5. Every control row is tried against the last commit before
   the run. The stop report says so by command, not by memory.
6. The word: the two commits, then a SECOND dry run with both
   changes named in its log, the corpus lanes as before under
   `specs/0073` ruling A 1, and a stop report with the sizes
   measured again. Nothing is pushed.

## Planning ruling C: P1's second dry run and the word (2026-12-28)

Read by planning: commits b00c772 (ruling B), e7d3a7d (the two
cases of fix-1) and f277c20 (the 128-bit steps out: `whole.rs`,
its tests and a table of exact values), tree clean; the diff of
`whole.rs`, which takes out the steps and the division and
changes nothing else; no 128-bit number and no `unsafe` left in
`eval`, by planning's grep; the second dry run's log (sha256
b862f590...) and stop report (sha256 07db5d2d...).

The log, counted by planning: 251 as expected, 0 not, 0 FINDING,
exit 0, ended 2026-12-28T06:23:04Z. In it: control row 44 (the
loop's stop) as expected; the 24 add 13180 bytes with
`recalculate` not linked and 11788 linked, over 39461a2; the
wider comparison read 349634 values, none not the nearest
double, and its control found 254920.

1. Ruling B's items are met. The second dry run is accepted.
2. The word: ONE logged run of the driver at the tip that holds
   this ruling, the code being f277c20's. A run that fails is a
   finding and the phase stops.
3. Then the independent check, given this spec, the diffs of
   d36eef0, b71577d, 6216500, e7d3a7d and f277c20, the draft
   report, the logs and this word as a file. It is asked, beside
   the three questions, to try the routines of `precise.rs`
   itself at the edges of each domain.
4. The record, under `records/logs/m14p2-p1`: the logged run's
   log and driver, both dry runs' logs, both stop reports, the
   design note, the fix's diff, the sizes, the check's answer
   verbatim, a README. The saved pages of Microsoft are not
   committed. The files are scanned before the commit; its
   message lists each file's sha256. Then STOP. Nothing is
   pushed.

## Planning ruling D: P1's record and the check's findings (2026-12-28)

Read by planning: commits 96ab708 (ruling C) and the record
0f32ae5 (11 files under `records/logs/m14p2-p1`, each file's
sha256 equal to the commit message's by planning's command, no
home path or private string in them); the logged run's log
(sha256 ebd981b4...); the independent check's answer.

The logged run, counted by planning: 255 as expected, 0 not, 0
FINDING, exit 0, at 96ab708, ended 2026-12-28T06:39:35Z. The 24
add 13196 bytes with `recalculate` not linked and 11772 linked.

The check found no wrong value but in `ATAN2`: 124 of 2100
inputs built to fail are one unit in the last place off, the
same on both targets. It found rules and branches no test holds.
P1 stays open.

1. `ATAN2` is not always the nearest double. The module says so,
   and no document says otherwise. The claim of ruling A 1
   stands: the same bits on both targets.
2. Four rules get a test each and a row of the driver: `ATANH`
   below -1; the one factor of `RADIANS`; `COMBIN` by the
   smaller of the count and the rest; the exact difference for
   numbers past 2^53. Planning's ruling C accepted a stop report
   that said none was known.
3. The branches of `precise.rs` the check names, each by one of
   two ways, the stop report saying which and why:
   - a branch that changes a result gets a reference value that
     fails without it, and a row of the driver;
   - a branch that changes no result over the reference inputs
     and the check's comes out, unless it guards something a
     value cannot show (a time, a panic), which then gets its
     row as the loop's stop did.
4. The two comments are corrected: the digits of the reference
   values, and the bound of the factor, which ruling B 4 and
   both stop reports repeated as 2^996.
5. The message of 6216500 leaves out two changes: a floor of 0
   in `ODD`, and the step that makes -0 a 0 moved to the result.
   They are recorded here. The commit is not rewritten.
6. The word: the commits of items 1 to 4, every control row
   tried by the driver's own mode at the last commit, then ONE
   dry run and a stop report. The stop report lists every branch
   of `precise.rs`, `angles.rs` and `whole.rs` with the test or
   row that holds it. Nothing is pushed.

## Planning ruling E: P1's third dry run, the last terms (2026-12-28)

Read by planning: commits a4ca8b9 (ruling D), c058210, 868ca17
and dbd7493, tree clean; the third dry run's log (sha256
235f9250...) and stop report (sha256 56ec6ec0...) with its list
of every branch; the log of the rows run alone (sha256
16ca8855...).

Counted by planning: the dry run 325 as expected, 0 not, 0
FINDING, exit 0, ended 2026-12-28T07:38:39Z; the 24 add 13020
bytes with `recalculate` not linked and 11644 linked. The rows
run alone: 201 as expected and 1 not, the reading of origin's
main, which the session reports as a failure to reach the host.
It is recorded; no row of a rule failed, and the dry run read
origin at 39461a2.

1. Ruling D's items are met.
2. ASK 1, `LCM`: the `past` half of the condition comes out. By
   planning's reading the next step gives 0 without it: the
   result held is 0, and 0 over any divisor, times the number,
   is 0.
3. ASK 1, `COMBIN`: the order of the factors STAYS. It makes
   every product a whole number, which is the reason a whole
   result is exact; a comparison of values does not replace a
   reason. The record lists it as held by no test, with that
   reason.
4. ASK 2: the third quotient of the pairs' division gets a
   reference value and a row. The two cubes, which change no
   result over the inputs compared, come out.
5. The driver's mode for the rows alone reads no remote.
6. The word: the commits of items 2, 4 and 5; the rows alone at
   the last commit, clean; ONE dry run; then, if it is clean and
   the stop report has no ASK and names no branch or term held
   by nothing beyond item 3's, the ONE logged run at once, the
   independent check as ruling C 3 says with the diffs since
   0f32ae5 added, and a second record commit that adds to
   `records/logs/m14p2-p1` without changing a file of 0f32ae5
   but the README. Else STOP after the dry run. Nothing is
   pushed.

## Planning ruling F: P1's fourth dry run, three terms (2026-12-28)

Read by planning: commits 1b37501 (ruling E) and 6608788, tree
clean; the fourth dry run's log (sha256 b4d21644...), the log of
the rows alone at 6608788 (sha256 f7f3b49c...) and the stop
report (sha256 83cd6348...).

Counted by planning: the dry run 333 as expected, 0 not, 0
FINDING, exit 0; the rows alone 209 as expected, 0 not. The
session stopped before the logged run, as ruling E 6 asks: it
changed every term of `precise.rs` and found three held by
nothing.

1. Ruling E 3's reason was wrong, and planning's: the products
   are whole numbers in either order of `COMBIN`'s factors,
   since n (n - 1) ... (n - j + 1) over j! is itself a `COMBIN`.
   The order is no reason for exactness. The branch comes out,
   as the session first recommended; `COMBIN` and `PERMUT` then
   take their factors in one order.
2. ASK 1: the third part of ln 2 comes out.
3. ASK 2: two of the `ATAN2` inputs go into the reference table,
   with a row each for the last low part of the sum and for the
   step before it.
4. ASK 3: the numbers with room to spare stay. The record lists
   them as numbers whose exact size no test holds, with the
   reason each has room.
5. The word: the commits of items 1 to 3; the rows alone at the
   last commit, clean; ONE dry run; then, if it is clean and the
   stop report has no ASK and names nothing held by nothing
   beyond item 4's list, the logged run, the independent check
   and the second record commit, as ruling E 6 says. Else STOP.
   Nothing is pushed.

## Planning ruling G: P1's fifth dry run and the word (2026-12-28)

Read by planning: commits 8f4ec17 (ruling F) and 5ba4bab, tree
clean; the diff of `whole.rs`; the fifth dry run's log (sha256
81e4b676...), the log of the rows alone at 5ba4bab (sha256
d758e732...) and the stop report (sha256 e7eec8dd...).

Counted by planning: the dry run 342 as expected, 0 not, 0
FINDING, exit 0; the rows alone 218 as expected, 0 not; the 24
add 12748 bytes with `recalculate` not linked and 11356 linked.

1. ASK 1: the closing step of the pairs' sum, product, quotient
   and root stays. It keeps the form in which a pair's first
   double is the nearest to its sum, which the reading of every
   result relies on. The record lists the four as held by no
   test, with that reason.
2. ASK 2: the two defaults no call reaches stay, listed the same
   way.
3. ASK 3: accepted. `COMBIN(1040,690)` goes into the tests, with
   a row that moves the limit.
4. The sweep ends here. A step found later to be held by no
   test, its code being right, is added to the record's list and
   does not stop the phase. A wrong value stops it.
5. The word. Item 3 changes a test and no code, so no dry run
   goes before: the commit, the rows alone at it, clean, then
   the ONE logged run, the independent check as ruling C 3 says
   with the diffs since 0f32ae5 added, and the second record
   commit as ruling E 6 says, with the list of items 1 and 2 and
   of ruling F 4 in its README. A run that fails is a finding
   and the phase stops. Then STOP. Nothing is pushed.

## Planning ruling H: a wrong value of ATANH, and its cause (2026-12-28)

Read by planning: commits b5834d6 (ruling G) and a7ccac9, tree
clean; the logged run's log at a7ccac9 (sha256 ec9e54de...),
counted by planning: 350 as expected, 0 not, 0 FINDING, exit 0;
the stop report (sha256 f77e5a00...); the second independent
check's answer (sha256 723519be..., outside the tree).

The check found a wrong value. `ATANH` of a number from 2^-54 to
2^-53 in size is one unit in the last place off for about a
seventh of the numbers there; the number itself is the right
result. The code of f277c20 gave none. The logged run is clean
over it, since no test held a number in that range. No record
commit was made.

The cause is planning's rule in ruling D 3: a branch that
changed no result over the inputs compared came out. The inputs
held two numbers in that range. A sample cannot show that a
branch is not needed. The rule is withdrawn: from here a branch
or a term of these routines comes out only for a reason worked
in the ruling, as ruling G 2's was.

1. ASK 1: `ATANH`'s branch below 2^-27 comes back, with two
   reference values from 2^-54 to 2^-53, one of each sign, and a
   row that takes it out.
2. ASK 2: accepted. A test holds that each of the eight odd
   routines gives its argument back for some thousand numbers in
   each power of 2 below 2^-27.
3. What else came out under the withdrawn rule is tried against
   f277c20: the branch below 2^-27 in `SIN`, `TAN`, `ASIN`,
   `SINH` and `TANH`, the two cubes, the third part of ln 2.
   The driver runs every routine as at f277c20 and as at the
   last commit over inputs dense in every power of 2 of its
   domain, and logs each input where the two differ, with the
   60-digit value. A result that f277c20 had as the nearest
   double and the last commit has not is a wrong value, and what
   was taken out comes back.
4. ASK 3: a result one unit off for an input built so that the
   true value lies near the middle of two doubles is not a
   wrong value in ruling G 4's sense, where f277c20 gave the
   same. The modules and the record say it of every routine and
   of the whole-number functions past 2^100, not of `ATAN2`
   alone. The claim stays ruling A 1's: the same bits on both
   targets.
5. ASK 4: accepted: the commits, the rows alone, ONE dry run,
   the stop report and STOP; planning's word; one logged run; a
   third independent check of the diffs since 0f32ae5 and of
   the final record.
6. ASK 5: accepted. The logged run at a7ccac9 is recorded as the
   second, with what it did not see; the next is the third.
7. The slips the check lists in stop reports 3 to 5 are named in
   the record's README. The reports are recorded as read.

## Planning ruling I: the dry run after the fix, and the word (2026-12-28)

Read by planning: commits d10eec8 (ruling H) and 8d3fd18, tree
clean; the diff of `precise.rs`; the dry run's log (sha256
900edb85...), the log of the rows alone at 8d3fd18 (sha256
35b1ea2d...) and the stop report (sha256 f2a76704...).

Counted by planning: the dry run 367 as expected, 0 not, 0
FINDING, exit 0; the rows alone 235 as expected, 0 not. In the
log: the lane of ruling H 3 read 607840909 inputs of the
thirteen routines, as at f277c20 and as at 8d3fd18, and no
result differs; its control, without `ATANH`'s branch, differs
in 28919. The 24 add 12748 bytes with `recalculate` not linked
and 11372 linked.

1. Ruling H's items 1 to 4 are met. Nothing else comes back.
   The lane is a sample, as the stop report says, and the record
   says so with its counts.
2. The word: ONE logged run of the driver at the tip that holds
   this ruling, the code being 8d3fd18's. A run that fails is a
   finding and the phase stops.
3. Then the third independent check, given this spec, the diffs
   since 0f32ae5, the draft report, the logs and this word as a
   file. Beside the three questions it tries the thirteen
   routines by inputs of its own choosing, in the ranges the
   lane tried thinly first.
4. The second record commit adds to `records/logs/m14p2-p1`
   without changing a file of 0f32ae5 but the README: the three
   logged runs' logs as ruling H 6 says, the later dry runs'
   logs, stop reports 3 to 7, the checks' answers verbatim, the
   sizes, the list of what no test holds (rulings F 4, G 1 and
   G 2), and the slips of ruling H 7. Scanned before the commit;
   its message lists each file's sha256. Then STOP. A wrong
   value found by the check stops the phase before the record.
   Nothing is pushed.

## Planning verification: P1, and ruling J (2026-12-28)

Read by planning: commits eeb86ee (ruling I) and the second
record df24c6d (28 files, each file's sha256 equal to the commit
message's by planning's command; 27 added and the README changed
of 0f32ae5's; nothing outside the record's folder; no home path
or private string in them); the third logged run's log (sha256
d76b9d8f...); the third independent check's answer, its four
errors of text and the README's corrections for them. The corpus
holds its 39 files and the manifest its 39 rows.

The third logged run, counted by planning: 371 as expected, 0
not, 0 FINDING, exit 0, at eeb86ee, ended
2026-12-28T09:47:01Z. The 24 add 12748 bytes with `recalculate`
not linked and 11372 linked, over 39461a2.

The third check tried the thirteen routines on 238210441 inputs
of its own against a library that rounds correctly, the same
bits on both targets, and found no wrong value in the sense of
rulings G 4 and H 4.

P1 is DONE.

Ruling J:

1. `ATAN2` with a subnormal quotient that is the exact middle of
   two doubles gives the even one, a unit from the nearest:
   `ATAN2(2,1.5E-323)` is one such. No one built these inputs to
   fail. The code of f277c20 gives the same, so it is ruling H
   4's class and no stop. Part 4's Excel check asks one case of
   it, since Excel may hold no subnormal number at all.
2. ASK 1 and ASK 2: the head of `precise.rs` names that class
   again and says which routines a check has shown to miss; the
   comment in `angle` is made exact. Comments alone, in P2's
   first code commit, so that the code of the logged run is not
   moved now.
3. The trial logs in the record are accepted beyond ruling I
   4's list.
4. An independent check is briefed with the directories it may
   read and search. It never searches from the root, and the
   corpus directory is named as closed to it. The third check
   reports one search by file name that walked the names there
   and opened no file.
5. P2's design note, as the spec's sections "What carries from
   part 1" and "Statistics (P2)" ask, and beside them:
   - for each of the 23, the routines its value comes from. A
     function that needs an exponential, a logarithm, a power or
     a hyperbolic function (`GEOMEAN`, `FISHER`, `FISHERINV`,
     and any other) takes the crate's routines, never the
     standard library's, and the note shows how a test holds the
     same bits on both targets;
   - no code is taken out for want of a test: a branch or a
     term has a test, a row, or a place in a list with its
     reason (ruling H);
   - the stop report lists every branch of the new code with
     what holds it, before the first dry run is read;
   - reference values come from a tool outside the tree, with
     inputs in every power of 2 a routine's domain has.

## Planning ruling K: P2's design note and the word to code (2026-12-28)

Read by planning: the doc commit ad69a36 (two files at
planning's hashes, tree clean) and the note
`<home>/.cache/emend-build/m14p2-p2/design-note.md` (344 lines,
sha256 1b779e39...), in full.

The note reports two faults of the published 0.4.0, found with
fictional numbers. `VAR`, `VARP`, `STDEV`, `STDEVP` and
`SUBTOTAL` 7, 8, 10 and 11 lose digits for numbers far from 0
and close together. `CORREL` gives a wrong value for some very
large and very small numbers, and `SLOPE` and `INTERCEPT` give a
value for equal xs where their own rule gives `#DIV/0!`.

The maintainer decided on 2026-12-28, in the planning session:
the two faults are fixed now, in P2, and stated in the changelog
and `docs/calculation.md`; and part 3 moves the older functions
of ruling A 2 to the crate's own routines. Both are in ROADMAP.

The note is accepted with the points below. Its nine ASKs are
items 1 to 9.

1. ASK 1: by the maintainer's decision, P2 mends the two
   faults in a code commit of its own before the 23. With it:
   - a test for each case of the note's section 2, by name, and
     a test of `recalculate` for one of each fault;
   - every value of the older case files that moves, listed one
     by one with both values, and read against Excel's answer
     where a record holds one. A value that moves away from
     Excel's answer stops the phase;
   - the corpus comparison's counts, each line that moves named
     with its cause. A count of agreement that falls stops the
     phase;
   - the stop report states what the functions of spread now
     keep in memory for a list, and the largest list a test
     holds.
   Planning writes the changelog's and the document's sentences
   when the fix is verified, citing P2's record.
2. ASK 2: accepted. The aim is the nearest double; the claim is
   the same bits on both targets, as ruling A 1.
3. ASK 3: accepted, with a case for Excel near a perfect line.
4. ASK 4: no change in P2. `SLOPE` and `INTERCEPT` over no pair
   are asked of Excel in part 4.
5. ASK 5: accepted as a choice.
6. ASK 6: `TRIMMEAN` refuses a percent of 1, against its page,
   which refuses only above 1. A choice, marked as against the
   page, with a case for Excel.
7. ASK 7: accepted as a choice.
8. ASK 8: accepted as a choice.
9. ASK 9: accepted as choices, both.
10. `PEARSON` is not a second name of `CORREL`: accepted.
11. `PERCENTRANK`'s cut in whole numbers of 128 bits: the stop
    report says whether a 128-bit division is linked, what it
    adds on i686, and the test that fails without it. Ruling H
    holds: it has a test, or it is not written.
12. The word: the first code commit holds ruling J 2's
    comments; the second the fix of the two faults and its
    tests; then the 23 and their tests; the rows alone at the
    last commit, clean; ONE dry run with the corpus lanes under
    `specs/0073` ruling A 1; the stop report with every branch
    of the new code and what holds it. Nothing is pushed.

## Planning ruling L: INTERCEPT, and Excel's answers as the aim (2026-12-28)

Read by planning: commits bf26eef (ruling K) and 24f7331 (two
comments), tree clean; the stop report (sha256 09cd770b...);
the case intercept-2 in `tools/calc-survey/cases/0068.txt` and
Excel's answer for it, 0.19999999999999996, in
`records/logs/m12p4-excel/round1-results-cases12.txt` line 188.

The session stopped as ruling K 1 says: the draft of the fix
moves intercept-2 from Excel's answer to 0.2, the double nearest
the true value. The draft is not committed.

1. The aim of `emend-calc` is the value Excel gives. Ruling K
   2's nearest double is the aim where Excel has not answered;
   where a record holds Excel's answer, the answer decides.
2. The ASK: way A. `INTERCEPT` takes the slope and the two means
   from the list, each the nearest double, and the last step in
   plain doubles. It is an exception to ruling K 2, made for
   Excel's three recorded answers, and the module says so.
3. `FORECAST` stays as the note has it. That it may differ from
   `INTERCEPT` in the last digits at an x of 0 is a case for
   Excel in part 4.
4. The two cases of the covariances that move in a last digit
   are accepted. Excel has not answered them; they are among
   part 4's cases.
5. The three answers of Excel that 0.4.0 and the draft both
   miss in a last digit (stdev-4, var-4, correl-1) are listed
   in P2's record. The fix is not asked to reach them.
6. `STDEV` and `STDEVP` keep 0.4.0's results at the two ends:
   `#NUM!` where the variance passes the doubles, and 0 where
   it falls below them. The maintainer's decision covers the
   two faults, and this is neither. Each end gets a case for
   Excel.
7. The word stands as ruling K 12, the fix with items 2 and 6
   and its tests: among them intercept-2's value by name, and
   the 44 answers of Excel for the functions the fix touches,
   compared by the driver, the count that agrees not below 41.

## Planning ruling M: P2's dry run and the word (2026-12-28)

Read by planning: commits 967b482 (ruling L), ec8b926 (the fix
of the two faults) and d85c312 (the 23), tree clean; the changed
lines of `eval/aggregate.rs` and `eval/numeric.rs`; a grep of
the five changed modules for a call of the standard library's
routines (none), for a 128-bit number and for `unsafe` (none);
the dry run's log (sha256 d0e6633a...), the log of the rows
alone (sha256 8a8774a9...) and the stop report (sha256
b1ca5df5..., 268 lines) with its list of every branch.

Counted by planning: the dry run 664 as expected, 0 not, 0
FINDING, exit 0, at d85c312, ended 2026-12-28T17:01:17Z; the
rows alone 475 as expected, 0 not.

1. Rulings K and L are met as the stop report says them: two
   older case values move, both ruling L 4's; Excel's 44
   answers agree in 41 before and after; intercept-2 is Excel's
   value.
2. ASK 1: accepted. `<phase>/fix-1.diff` (sha256 f0a32d71...)
   is committed as it is, a test and no code, with a row for
   each of the two terms.
3. The list of what no row holds is accepted with its reasons,
   but for one: the two roots of `CORREL` taken apart. "The
   same in every test" is no reason. The same commit gives it a
   value that fails with one root of the product, or the list
   gives the worked reason it is there.
4. What the functions of spread and of pairs now keep in memory
   is accepted: 24 bytes a number and 64 a pair, a list of
   every row of a column held by a test on both targets. Part 4
   states it.
5. The word. Items 2 and 3 change tests and no code, so no dry
   run goes before: the commit, the rows alone at it, clean,
   then ONE logged run. A run that fails is a finding and the
   phase stops.
6. Then the independent check, briefed as ruling J 4 says, with
   this spec, the diffs since ad69a36, the draft report, the
   logs and this word as a file. Beside the three questions it
   tries, by inputs of its own and a tool that rounds correctly:
   the routines of the list and `GEOMEAN`, in every power of 2;
   and the functions the fix touches against the code of
   39461a2 over ordinary numbers, where a difference past the
   last two digits that is not one of the two faults is a
   finding.
7. The record, under `records/logs/m14p2-p2`: the logged run's
   log and driver, the dry run's and the rows' logs, both stop
   reports, the design note, the two diffs, the list of values
   that moved, the comparison with Excel's 44 answers, the
   sizes, the lists of what is held and what is not, the cases
   for part 4, the check's answer verbatim, a README. Scanned
   before the commit; its message lists each file's sha256. A
   wrong value found by the check stops the phase before the
   record. Then STOP. Nothing is pushed.

## Planning ruling N: wrong values found by P2's check (2026-12-28)

Read by planning: commits c0e4771 (ruling M) and 45ee742 (tests,
no code), tree clean; the stop report (sha256 b6a324cf...). The
logged run at 45ee742 is reported clean and the independent
check then found wrong values, so no record was committed, as
ruling M 7 says.

The wrong values, as the session gave them again at both codes:
where the true value is 0 over small whole numbers, `CORREL`,
`SLOPE`, the covariances, `KURT` and `FORECAST` give a number of
about 1E-32, and the first three gave 0 in 0.4.0; `TRIMMEAN`
gives `#NUM!` for a mean from 2^997 up. The cause of the first:
a distance from the mean is held after a division by the count.
No reference list held a true 0 that needs a mean with a
fraction.

1. ASK 1: accepted. The list holds each distance times the
   count and divides last, as the trial does; the plain mean
   scales its numbers. With it:
   - a test, by name, for each call of the stop report's table;
   - a test that sweeps small whole numbers: every list or pair
     of lists whose true value is 0 gives 0, and every other
     the reference value, the range stated;
   - reference lists of whole numbers, of numbers with two
     decimals, and of numbers near the top and the bottom of
     the doubles, beside the random ones;
   - the module's limits rewritten to what is now so;
   - rows for the new terms, and the list of every branch again.
2. ASK 2: the control of the standard library's exponential in
   `GEOMEAN` is added as a row on both targets. A control a note
   promised and a report left out without a word is a slip the
   record names.
3. ASK 3: the moves of up to about 1E-12 of the value, where
   products cancel, are accepted: 0.4.0's value lost those
   digits. Excel has not answered such a case; part 4 asks one.
   Planning names the move in the changelog's sentence.
4. The figures the check found without a log (the largest rest
   of `STEYX` on a line, the count of lists) get a log in the
   record or leave the report.
5. ASK 4, the word: the code commit with item 1's tests; the
   rows alone, clean; ONE dry run; the stop report, with every
   branch and what holds it, and STOP. Then planning's word,
   one logged run, and a second independent check that reads
   the diff since 45ee742, gives its own failing inputs again,
   and tries whole numbers, exact zeros and both ends of the
   doubles first. The logged run at 45ee742 is recorded as the
   first, with what it did not see. Nothing is pushed.

## Planning ruling O: P2's dry run after the remedy, and the word (2026-12-28)

Read by planning: commits 6e89dd2 (ruling N) and 7bacec2 (the
remedy: `precise.rs`, four lines of `numeric.rs`, tests and
reference lists), tree clean; the dry run's log (sha256
828ada13...), the log of the rows alone (sha256 c767139c...) and
the stop report (sha256 fbaf8cbf...).

Counted by planning: the dry run 745 as expected, 0 not, 0
FINDING, exit 0, at 7bacec2, ended 2026-12-28T18:27:20Z; the
rows alone 526 as expected, 0 not; 505 tests of `emend-calc`
pass on each target.

1. Ruling N's items are met as the stop report says them.
2. The ASK. Over numbers with decimals, a result that is 0 as
   the numbers are written can be a tiny number, since such a
   number is no double; the report counts, of 300 pairs of one
   decimal to `CORREL`, 36 that were 0 at 39461a2 and are not
   now, and 5 the other way. It is accepted for P2, with this:
   the aim is Excel's value (ruling L 1), and Excel has not
   answered such a case. Part 4 asks at least ten of them, of
   one and of two decimals and both ways, for `CORREL`, `SLOPE`
   and a covariance. If Excel gives 0 where this code does not,
   that is a finding ruled before the release. Planning names
   the change in the changelog's sentence.
3. The word: ONE logged run of the driver at the tip that holds
   this ruling, the code being 7bacec2's. A run that fails is a
   finding and the phase stops.
4. Then the second independent check, as ruling N 5 and ruling
   J 4 say, with the diffs since ad69a36 and this word as a
   file. It also counts item 2's cases itself.
5. The record, as ruling M 7 lists it, with both logged runs'
   logs (the first with what it did not see), stop reports 1 to
   4, both checks' answers verbatim, and the slips of ruling N
   2. A wrong value found by the check stops the phase before
   the record. Then STOP. Nothing is pushed.

## Planning ruling P: wrong values found by P2's second check (2026-12-28)

Read by planning: commit 5451e8d (ruling O), tree clean; the
stop report (sha256 c7ef4cb9...). The second logged run, at
5451e8d with the code of 7bacec2, is reported clean; the second
independent check then found wrong values, so no record was
committed.

The values, as the stop report's table has them: `STEYX` of
large whole numbers on a line gives a small number, not 0;
`CORREL` of 0.8, 0, 0.4, 0.1 with 0.2, 0.2, 0.8, 0.4 gives about
-2.5E-33 where the doubles' own value is 0 and 0.4.0 gave 0;
`TRIMMEAN` of 1E308, -1E308 and 1E-10 loses digits it had before
the remedy.

1. ASK 1 and ASK 2 are not accepted as limits. A published 0
   that becomes a number over one-decimal numbers is not what
   the maintainer's decision bought. Both come from one thing: a
   difference of sums is given though it is smaller than the
   rounding of its own arithmetic. The rule: where a sum of
   products, or a difference of two, is below the bound of the
   error its pairs can have made, the result is 0.
   - The bound is worked in the module from the count of terms,
     their sizes and what a pair holds. It is not fitted to a
     sample (ruling H).
   - It serves the covariances, `SLOPE`, `CORREL`, `PEARSON`,
     `RSQ`, `FORECAST`'s slope, `KURT`, `SKEW` and the rest of
     `STEYX`.
   - The limit it brings is stated: a true value that is not 0
     and lies below the bound is given as 0.
   - Tests: the three values of the table by name; the sweeps
     of whole numbers, of one and of two decimals, every true 0
     of the doubles given as 0; `STEYX` on lines of whole
     numbers to 10^8; and no result above the bound changed
     from 7bacec2.
   If the bound cannot be worked, the session stops and says
   so; it does not tune one.
2. ASK 3: accepted. `<phase>/fix-3-trial.diff` (sha256
   dff40663...) for `TRIMMEAN`, with a test of both values and
   rows, on both targets.
3. ASK 4: `GEOMEAN`'s limit below 2^-1021 is stated, and the
   limit on the sums is worded as the check has it.
4. The false sentence on points of a line, and the four places
   of the draft README the check names, are corrected. The
   record names the slip of the stop report's value 3: a known
   effect of the remedy that was not reported.
5. ASK 5, the word: the code commit; the rows alone, clean; ONE
   dry run; the stop report with every branch and what holds
   it, the bound's working among it; STOP. Then planning's word,
   the third logged run, and a third independent check that
   reads the diff since 7bacec2, gives both earlier checks'
   inputs again, and tries the bound from both sides with exact
   arithmetic. Nothing is pushed.

## Planning ruling Q: P2's dry run of the bound, space, and the word (2026-12-28)

Read by planning: commits 3ef5a38 (ruling P) and a9cde2c (the
code), tree clean; the dry run's log (sha256 017d2111...) and
the stop report (sha256 ce061c12...) with the bound's working.

Counted by planning: the dry run 820 as expected, 0 not, 0
FINDING, exit 0, at a9cde2c, ended 2026-12-28T20:00:21Z.

1. Ruling P's items are met as the stop report says them. The
   bound is worked from the rounding of a pair's sum and
   product and carried with each value; the stop report holds
   it against exact fractions.
2. The point to rule on: `FORECAST` where its slope is below
   the slope's own bound takes the slope as 0, so its value is
   the mean of the ys and can move in a last digit from
   7bacec2's. Accepted: it follows from ruling P 1. The limit
   the rule brings, a true value below the bound given as 0, is
   stated in the module and goes to part 4's documents.
3. The list of what nothing holds is accepted with its reasons.
4. Space. The drive that holds the machine's image had 45692
   MiB free on 2026-12-28, by planning's own reading. The
   maintainer decided in the planning session: clean up, then
   continue. Planning removed its share, the older corpus run
   folders. The session removes from the build cache the target
   directories and the unpacked copies of finished phases and
   of ended trials, once the maintainer has typed the go in the
   implementing session. Before a copy goes, it is compared with
   its commit and each file that differs is kept; every log,
   report, diff and file a record cites or will cite is kept.
   The removal is by a logged script and reported with sizes.
5. From here a driver reads the free space of that drive at its
   start and does not start below 42000 MiB.
6. The word, after item 4's removal: ONE logged run at the tip
   that holds this ruling, the code being a9cde2c's. A run that
   fails is a finding and the phase stops.
7. Then the third independent check, as rulings P 5 and J 4
   say, with the diffs since ad69a36 and this word as a file.
8. The record, as rulings M 7 and O 5 list it, with the three
   logged runs' logs, stop reports 1 to 6, the three checks'
   answers verbatim, the bound's working and the slips the
   reports name. A wrong value found by the check, outside a
   limit the module states, stops the phase before the record.
   Then STOP. Nothing is pushed.

## Planning ruling R: P2's third check, words and one order of products (2026-12-29)

Read by planning: commit 2bdd189 (ruling Q), tree clean; the
third logged run's log (sha256 c9e80aa9...), counted by
planning: 828 as expected, 0 not, 0 FINDING; the stop report
(sha256 b718a298...). The build cache's removal was made on the
maintainer's typed go in the implementing session; the cache is
18794 MiB by planning's reading.

The third check found no value wrong inside the rule of ruling
P 1. It found a value given as 0 that 0.4.0 has right, where one
list holds numbers more than about 10^30 apart, and the module's
words for the limit did not cover it. No record was committed.

1. ASK 1: accepted. The value is under the limit ruling P 1
   states, a true value below the bound given as 0. The words
   are corrected as proposed; the call is a test by name and a
   case for part 4; the changelog's sentence names it, since
   0.4.0 has it right. No other bound is tried.
2. ASK 2: accepted, both sentences of `STEYX`, and the driver's
   lines with xs near 1000 and 10000.
3. ASK 3: the trial is taken (`<phase>/fix-4-trial.diff`,
   sha256 3197af1b...), with a test of both values and a row.
   `KURT` gives 7bacec2's digits again. A change of a result
   that a report does not name is a slip the record names.
4. ASK 4: the words for the mean are put back.
5. ASK 5: accepted. The README and the changelog's sentence say
   three kinds of move from 0.4.0: the two faults; last digits
   where products cancel; and a value that is itself a rest of
   rounding, which can move by more or become 0.
6. ASK 6, the word: the commit; the rows alone at it, clean;
   then ONE logged run, the fourth, with no dry run between,
   since the one change of code is a trial already tried and a
   failed run is a finding. Then a fourth independent check of
   the diff since a9cde2c: each limit the modules state is tried
   from both sides, and both earlier checks' inputs are given
   again.
7. The phase closes on the rule now written: a value wrong
   outside a limit the modules state stops it; a value under a
   stated limit, or words that say too much, are corrected in
   the record's README and listed for part 4, and do not stop
   it. Then the record, as ruling Q 8 lists it with the fourth
   run and check, and STOP. Nothing is pushed.

## Planning ruling S: P2's fourth check, and how the phase ends (2026-12-29)

Read by planning: commits 54cd615 (ruling R) and adc11cf, tree
clean; the fourth logged run's log (sha256 a52ccfe0...), counted
by planning: 843 as expected, 0 not, 0 FINDING; the stop report
(sha256 f14f3ee5...).

The fourth check found `FORECAST` giving `#NUM!` for a value a
double holds, where x less the list's first x passes the doubles
(at 1E308 over xs -1E308 and 0), in the code since d85c312, and
no stated limit covers it. No record was committed.

1. ASK 1: the trial is taken (`<phase>/fix-5-trial.diff`,
   sha256 b2fa54ae...), with a test of its four calls and a row.
   Its lines are broken by hand as the file's others are; no
   formatter is run over the file.
2. ASK 2: accepted. `INTERCEPT` at the ends of the doubles is
   the cost of ruling L 2's last step, as in 0.4.0; the module
   says so; a case for part 4.
3. ASK 3 and ASK 5: the sentences are corrected as proposed.
4. ASK 4: ruling R 5 was wrong to count three kinds. The record
   and the changelog's sentence say: the two faults are mended;
   beyond them a value of these functions can differ from
   0.4.0's in its last digits, for ordinary numbers too; and a
   value that is itself a rest of rounding can move by more or
   become 0. Planning holds the sentence until P2 is verified.
5. One limit is stated for the functions of a list and of
   pairs, in the module and for part 4's documents: where a
   number, a distance between two numbers of a list, or a result
   on the way lies above 2^900 or below 2^-900 in size, a result
   can be `#NUM!` or lose digits. From here a finding inside
   that range of sizes is under a stated limit.
6. ASK 6, the word: the commit; the rows alone at it, clean;
   ONE logged run, the fifth. Then a fifth independent check,
   held to the diff since adc11cf and to the limits whose words
   changed, each tried from both sides. Ruling R 7's rule
   closes the phase: the record, as ruling Q 8 lists it with
   every run and check, and STOP. Nothing is pushed.

## Planning verification: P2, and ruling T (2026-12-29)

Read by planning: commits a23162f (ruling S), dcd7f33 (the last
code: `FORECAST` past the doubles, the limits' words) and the
record 873a149 (58 files under `records/logs/m14p2-p2`, each
file's sha256 equal to the commit message's by planning's
command, nothing outside that folder; no home path, temporary
path or private string in them); the fifth logged run's log
(sha256 d643d403...); the fifth check's answer; the README's
account of the two faults and of what moves.

The fifth logged run, counted by planning: 854 as expected, 0
not, 0 FINDING, exit 0, at dcd7f33, ended
2026-12-29T03:38:01Z. In it: 516 tests of `emend-calc` pass on
each target; the core's budget is 420120; P1 and P2 together add
32232 bytes with `recalculate` not linked and 29256 linked, over
39461a2. The corpus holds its 39 files. No call of the standard
library's exponential, logarithm, power or a hyperbolic function
is in the changed modules, by planning's grep.

The fifth check answers yes to its three questions and found no
value wrong outside a stated limit.

P2 is DONE. The phase took five logged runs: four were clean
over values a check then found wrong, and the record says of
each what it did not see.

Ruling T:

1. The fifth check's four points are of words and of ruling S
   5's limit. They are listed in the record for part 4, which
   corrects the three sentences with its documents. Ruling S 5
   reads "below 2^-900 and not 0".
2. Planning has written the statement of the two faults and of
   what moves, by ruling K 1 and ruling S 4, into the changelog
   and `docs/calculation.md`, citing the record. They go in the
   doc commit of this ruling.
3. The record's logs name the mount point of the drive whose
   free space ruling Q 5 has the driver read. It is no home path
   and names no person; it stays. From here a driver writes
   `<drive>` for it, as the logs write `<home>`.
4. What Excel is asked in part 4 grows by the record's list of
   cases (`part-4-cases.md` there). The condition of ruling O 2
   stands: a 0 of Excel where this code gives a number is a
   finding ruled before the release.
5. P3's design note, as the section "The reference run and the
   size (P3)" and `specs/0074` rulings P and Q ask, and beside
   them:
   - the case file holds the 47 and the functions the fix
     touches (`VAR`, `VARP`, `STDEV`, `STDEVP`, `SUBTOTAL`'s four
     forms, `CORREL`, `SLOPE`, `INTERCEPT`, the two covariances),
     these with the fixed cases and ordinary numbers;
   - a case for each choice of rulings A, K, L, O, P, R and S and
     for each case of the two records' lists for part 4 that the
     case file can plant;
   - a LibreOffice cause is tagged only where Microsoft's page
     states the rule LibreOffice departs from (`specs/0074`
     ruling Q 3);
   - LibreOffice writes 15 digits: the note says how a last
     digit is compared, and that only Excel's file settles it;
   - the size as P1 and P2 measured it, in one run at one path.
   No code of the crate changes in P3 unless a difference shows
   a fault; then the session stops and reports before a fix.

## Planning ruling U: P3's design note and the word (2026-12-29)

Read by planning: the doc commit d56053e (four files at
planning's hashes, tree clean) and the note
`<home>/.cache/emend-build/m14p2-p3/design-note.md` (260 lines,
sha256 4f3c5c92...), in full.

The session read the changelog's sentences against the record
and found one looser than it: `SLOPE` gives 0 over three xs of
0.1 for the ys 1, 2 and 3. Planning has corrected the sentence;
it goes in the doc commit of this ruling.

The note is accepted with the points below. Its seven ASKs are
items 1 to 7.

1. ASK 1: accepted. A second reference, the double nearest the
   exact value of the inputs' doubles, made outside the tree and
   held by the driver. Each miss has a cause, a stated limit or
   plain doubles by design, or it is a FINDING. The tool and its
   version are named in the record.
2. ASK 2: accepted, each cause with its page's sentence and its
   probe line. For `SLOPE` and `INTERCEPT` over equal xs an
   example is no rule: the tag is a LibreOffice cause only if a
   record holds Excel's answer for equal xs, named in the stop
   report; else it is a choice's tag.
3. ASK 3: accepted. A page's formula is no rule on a product
   that leaves the doubles; the 21 are choices and go to Excel.
4. ASK 4: accepted, about 680 cases, no limit.
5. ASK 5: the four forms of numbers below 2.2E-308 are listed as
   not sent in this file. Part 4 sends each in a workbook of its
   own, to learn what Excel does (`specs/0074` ruling P 4).
6. ASK 6: accepted. No corpus run in P3 while `crates/` stays
   dcd7f33's; the driver checks it. A fix brings it back.
7. ASK 7: accepted. `STEYX` near a line can be wrong from the
   seventh digit; the module's words cover it and P2's record's
   do not. A line in P3's README and in part 4's list. The
   record of P2 is not changed.
8. That Excel keeps 15 digits of a number typed in a formula,
   and holds no number below 2.2E-308 but 0, is the note's
   belief. The case file may plant such numbers as inputs for
   that reason; the record marks both as not sourced, and part 4
   asks.
9. The word: the commit of the case file and its test; ONE dry
   run; the stop report with every difference, its tag and its
   probe line, and every miss of the second reference with its
   cause; STOP. A difference that shows a fault of the crate
   stops the phase before any fix. Nothing is pushed.

## Planning ruling V: P3's dry run, one tag, the word (2026-12-29)

Read by planning: commits 63bf1aa (ruling U) and eb1ca5d (the
case file of 792 cases and two controls, and its test), tree
clean, `crates/` as at dcd7f33; the dry run's log (sha256
55244fc9...) and the stop report (sha256 70aa637e...); the cases
tagged `LO-equal-numbers`.

Counted by planning: the dry run 204 as expected, 0 not, 0
FINDING, exit 0, ended 2026-12-29T04:47:04Z. The session
reports: of 792 cases 534 agree with LibreOffice, 256 differ, 2
are refused, none without a tag; 483 of 509 numbers are the
nearest double and the other 26 each have a cause; the size over
39461a2 is 32248 bytes with `recalculate` not linked and 29288
linked.

1. The tag `LO-equal-numbers` is not accepted. Its 11 cases
   are lists of 0.1, whose plain mean is another double. Excel
   answered `#DIV/0!` for xs of 5, 5 and 5, which sum exactly;
   it has not been asked for numbers that do not. Whether Excel
   sees three 0.1 as equal is the open question behind the
   second fault's `SLOPE` and `INTERCEPT`, and LibreOffice's
   number there may be Excel's too. The 11 take a choice's tag,
   `K1-equal-decimals`, and go to part 4. If Excel gives a
   number there, that is a finding ruled before the release, as
   ruling O 2's is.
2. ASK 2: accepted. `SQRTPI(1)` and `SQRTPI(2)` are a unit off
   in the last place, by a product in plain doubles; a line in
   part 4's list, no change now.
3. ASK 3: the three new tags are accepted. A pair with a
   boolean cell stays a choice.
4. The departures are accepted: 792 cases, the second probe.
5. The word. Item 1 changes tags and the test's lists and no
   code: the commit, then ONE logged run by the same driver,
   holding the totals 534, 256 and 2 with none untagged and no
   case of an `LO-` cause that agrees. A run that fails is a
   finding and the phase stops.
6. Then the independent check, briefed as ruling J 4 says, with
   this spec, the diffs of eb1ca5d and the tags commit, the
   draft report, the logs and this word as a file. Beside the
   three questions it reads each `LO-` cause against its page's
   sentence, and each miss of the second reference against its
   cause.
7. The record, under `records/logs/m14p2-p3`: the logged run's
   log and driver, the dry run's log, the stop report, the
   design note, the table by function, every difference with
   its tag, the second reference's misses with their causes and
   its tool, the sizes, the list for part 4, the check's answer
   verbatim, a README. Scanned before the commit; its message
   lists each file's sha256. Then STOP. Nothing is pushed.

## Planning verification: P3, and ruling W (2026-12-29)

Read by planning: commits 14faffd (ruling V), ed467b7 (tags and
the test's lists) and the record d92d8bf (16 files under
`records/logs/m14p2-p3`, each file's sha256 equal to the commit
message's by planning's command, nothing outside that folder, no
home path or private string; the driver's script names the
drive's mount point, which it must read, and the logs write
`<drive>`); `crates/` as at dcd7f33; the logged run's log.

The logged run, counted by planning: 207 as expected, 0 not, 0
FINDING, exit 0, ended 2026-12-29T05:02:14Z. In it: the totals
534, 256 and 2 held; the size over 39461a2 is 32232 bytes with
`recalculate` not linked and 29288 linked.

The independent check answers yes on the diffs, the logs and the
26 misses of the second reference, and no on numbers and quotes
of the draft report, which the session then corrected, and on
three of the cases under a LibreOffice cause.

P3 is DONE. Part 2's three phases are done.

Ruling W:

1. Ruling V 1's count was planning's slip: the cases of 0.1 are
   ten, and the eleventh line is the file's header of tags.
2. `PERCENTRANK`: a case that is the page's own example, with
   its numbers and its three digits, keeps the LibreOffice
   cause, since the page gives its result. The three cases of
   one digit (percentrank-9, -10 and -32) are choices, and
   percentrank-33 takes ruling K 8's tag. No tag changes now,
   so that the tree is the one the logged run read: part 4's
   first phase makes these four changes with `specs/0074`
   ruling R 2's, before the cases are staged for Excel.
3. The three sentences the session lists (`LCM` with a 0 beside
   a number from 2^53, `HARMEAN`'s last digit, `STEYX` wrong
   from its eighth digit, which ruling U 7 gave as the seventh)
   go to part 4's list.
4. Ruling T 3 covers what a log prints. The driver's script
   keeps the mount point it reads.
5. Part 2 closes with a push of main, no tag: the doc commit of
   this ruling, then the pre-push readings of `specs/0073`
   ruling E item 2 over the range from 39461a2, with the files
   changed since ed467b7, where the gate last passed in a logged
   run, listed and all under `records`, `specs` or ROADMAP.md;
   planning's own scan and word naming the tip; the maintainer's
   typed authorisation in the implementing session naming main.
   The push carries the 47 functions, the fix of the two faults
   of 0.4.0 and their statement in the changelog and
   `docs/calculation.md`.

## Planning verification: the close-out

Read by planning on 2026-12-29, after the session's report, from
git and `gh`:

- The word named the tip e7eda0b, 50 commits over 39461a2. The
  session reports the maintainer's authorisation typed in the
  implementing session, naming main, and one push.
- The remote's main is e7eda0b; local main is 0 ahead and 0
  behind; the tree is clean. The tag `v0.4.0` is unchanged at
  c819ec8 and no tag was pushed.
- On e7eda0b the run ci 52551364870 and the run msrv 52551364892
  both read success.
- The session reports the hook's scan of the range: 50 commits,
  4334 blobs, 0 findings. Planning's own scan before the word
  read 153827 lines of patches and messages with 0 findings
  beside the mount point of ruling T 3.
- The mount point of the host's drive is in the pushed logs, as
  rulings T 3 and W 4 leave it. The maintainer was told before
  the push that they may refuse it, and did not.

No record commit follows this push: the readings above are the
record. Part 2 is DONE. Part 3 is `specs/0076`.
