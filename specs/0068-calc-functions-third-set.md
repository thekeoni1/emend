# 0068: Milestone 12 part 1, functions, third set

Status: APPROVED 2026-12-17 (the maintainer, in the planning
session: the milestone, its three decisions and the list of 89).
DONE and PUSHED 2026-12-18 (main 11d5812; ruling K and the
close-out verification below).
Follows `specs/0064-calc-functions-second-set.md`.

Part 1 gives `emend-calc` 45 of the 89 functions Milestone 12
adds: logic and information, counting and statistics, and math.

## Goal

1. Implement the third set, 45 functions.
2. Prove each against a second implementation: a generated,
   fictional workbook of cases, calculated by the pinned
   LibreOffice image, compared with `emend-calc`'s values.
3. Measure the size.

Part 1 writes no document sentence and releases nothing. The
Excel check of these functions is part 4's.

## Why these functions

The corpus cannot choose them. Its 207 calls outside the 52
name nothing in the standard's function list and carry no
`_xlfn.` prefix (`records/calc-survey-2026-12-12-674f51a.md`:
`function.other` 207, `function.prefixed` 0), so they are a
user's own or an add-in's functions and stay kept.

The maintainer approved a list of 89 on 2026-12-17. Eight come
from the one per-function ranking planning found, the top 15 of
the Enron and EUSES corpora (B. Jansen, "Enron versus EUSES: A
Comparison of Two Spreadsheet Corpora", arXiv 1503.04055, table
IV): `CONCATENATE`, `DAVERAGE`, `HYPERLINK`, `INDIRECT`,
`ISBLANK`, `LOOKUP`, `NOW`, `OR`. The other 81 are planning's
choice of functions in the standard's list that sit beside ones
already covered. Each of the 89 is in the list the tools hold
(`tools/ref-survey/src/functions.rs`) and none is among the 52.

## The third set

- Logic and information (11): `OR`, `ISBLANK`, `ISTEXT`,
  `ISERROR`, `ISERR`, `ISNA`, `ISLOGICAL`, `ISNONTEXT`,
  `ISEVEN`, `ISODD`, `N`.
- Counting and statistics (18): `COUNT`, `COUNTBLANK`,
  `AVERAGEIFS`, `AVERAGEA`, `MEDIAN`, `MODE`, `SMALL`, `STDEV`,
  `STDEVP`, `VAR`, `VARP`, `PRODUCT`, `MAXA`, `MINA`,
  `INTERCEPT`, `CORREL`, `PERCENTILE`, `QUARTILE`.
- Math (16): `ROUNDUP`, `ROUNDDOWN`, `INT`, `TRUNC`, `CEILING`,
  `FLOOR`, `SQRT`, `POWER`, `EXP`, `LN`, `LOG`, `LOG10`, `SIGN`,
  `PI`, `MROUND`, `SUMSQ`.

## Decisions (the maintainer, 2026-12-17)

1. The list: every function the corpus uses that the standard
   lists (none new) and a common set, 89 in all, approved by
   name.
2. `NOW` takes the caller's date and time, as `TODAY` takes the
   caller's date since 0.3.0. No clock is read. This is part
   2's.
3. Proof as for 0.3.0: corpus cached values where the corpus
   has them (it has none for the 89), and a generated, fictional
   set the maintainer opens in desktop Excel once (part 4).

## Logic, information, counting and statistics (P1)

The 29 functions of the first two groups.

- A function follows the rules the 52 follow: the coercion of
  `specs/0062`, the array-argument rule of `specs/0063` ruling
  I, an error argument returned, a refusal under a counted class
  where a rule is not implemented.
- `OR` reads its arguments as `AND` does.
- The `IS` functions take one argument and return a boolean for
  any value, an error included. `ISBLANK` is true for an empty
  cell alone, not for an empty text.
- `ISEVEN` and `ISODD` truncate their number first.
- `N` gives a number for a number, 1 or 0 for a boolean, the
  error for an error and 0 for the rest.
- `COUNT`, `COUNTBLANK`, `MAXA`, `MINA` and `AVERAGEA` differ
  from the covered aggregates only in which cells they take;
  the design note states each one's rule for a text, a boolean
  and an empty cell, as a reference and as a direct argument.
- `AVERAGEIFS` uses the criteria reader of `SUMIFS`.
- `MEDIAN`, `MODE`, `SMALL`, `PERCENTILE` and `QUARTILE` sort
  the numbers they take. `MODE` returns the first value by
  position among those most frequent and `#N/A` when none
  repeats. `PERCENTILE` and `QUARTILE` interpolate as Excel's
  inclusive forms do.
- `STDEV` and `VAR` divide by n - 1, `STDEVP` and `VARP` by n.
- `INTERCEPT` and `CORREL` pair their two arguments as `SLOPE`
  does.
- Tests on both targets: each function, each argument rule, each
  error it returns.

## Math (P2)

The 16 math functions.

- `ROUNDUP`, `ROUNDDOWN` and `TRUNC` take the digits argument
  `ROUND` takes, negative included, and work on the decimal
  value `ROUND` works on, so 2.675 at two digits does not fall
  to a binary neighbour.
- `INT` rounds toward negative infinity.
- `CEILING` and `FLOOR` take a significance. A zero
  significance gives 0 for `CEILING` and `#DIV/0!` for `FLOOR`.
  The design note states the result for each pair of signs.
- `MROUND` gives `#NUM!` when the number and the multiple
  differ in sign.
- `SQRT`, `LN`, `LOG` and `LOG10` give `#NUM!` outside their
  domain. `LOG`'s base defaults to 10. `POWER` gives the errors
  the `^` operator gives.
- A result that is not finite is `#NUM!`.
- Tests on both targets, as P1.

## The reference run and the size (P3)

- A generator writes one fictional workbook of cases: for each
  of the 45 functions, cases that cover each argument rule and
  each error of P1 and P2, at least five cases a function. No
  value comes from a real workbook.
- The pinned LibreOffice image recalculates the workbook and
  saves it. `emend-calc` recalculates the same cells. The run
  compares the two by the agreement rule of
  `docs/measurements.md` ("Calculation") and counts agree,
  differ and refused by function.
- A difference has its cause found. It ends as a fix in
  `emend-calc`, or as a recorded case where LibreOffice and
  Excel are known to differ, which part 4's Excel check then
  decides. No case is dropped to make the count agree.
- Controls: a case with a wrong expected value must be counted
  as a difference; the count of cases the run reads equals the
  count the generator wrote.
- Size: the delta of the evaluator's consumer, beside the last
  recorded figure, at the phase's commit.

## Acceptance

- P1 and P2: the tests pass on both targets; the gate passes;
  `emend-calc` depends on emend alone and holds no `unsafe`; the
  core budget is unchanged.
- P3: every difference fixed or recorded for part 4; the table
  by function in the record; the size with its commit.
- The whole-workbook recalculation over the 39 gives the counts
  of `records/compare-ironcalc-2026-12-17-f7d5939.md` for
  `emend-calc`, since no corpus formula calls a new function. A
  changed count is a finding.

## How each phase runs

As `specs/0064`: a doc commit (rule GN), a design note, the
code, ONE dry run, a stop report, planning's reading, planning's
word, one logged run, the independent check, the record commit
local, STOP. A failed dry run needs a named fix before another.
A fault in a commit is fixed by a new commit. A word given by
message is handed to the independent check as a file. The
close-out pushes main with no tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | logic, information, counting and statistics (29) | DONE 2026-12-18 (docs 4293234, 8cdfb85; code 9a21e67, d18fe25; record bd674f9, local; 81 functions; tests 253 on both targets; corpus counts unchanged; `records/logs/m12p1-p1/`; rulings A to C) |
| P2 | math (16) | DONE 2026-12-18 (docs be1e30b, d3ba6c0; carry ad0d005; code a59bf3b; record 4983987, local; 97 functions; tests 264 on both targets; corpus counts unchanged; `records/logs/m12p1-p2/`; rulings C to F) |
| P3 | the reference run, the size | DONE 2026-12-18 (docs 12db462, 5b978e9, 69c7dda; carry f654383; cases and tool 413d090, tags 3658172; fix c786015 (`SUBTOTAL` 2 and 102); record b0fd468, local; 387 cases: agree 317, differ 68 tagged, refused 0; size 273880 and 427424; `records/logs/m12p1-p3/`; rulings F to J) |
| Close | the close-out push, no tag | DONE 2026-12-18 ("push main" typed in the implementing session after ruling K; 9611f15..11d5812, 20 commits, 3852 blobs, 0 findings; `ci` 50296321844 and `msrv` 50296321794 success; no tag) |

## Out of scope

The other 44 of the 89 (parts 2 and 3). The documents, the Excel
check and the release (part 4). Functions outside the standard's
list, `IFS`, `IFNA` and `XOR` among them. Array formulas, which
keep their cached values. Any change to the core.

## Planning ruling A: P1's design note and the word to code (2026-12-17)

Read: the doc commit 4293234 (both files at the brief's hashes,
tree clean) and the design note (sha256 b94482f2..., 270 lines,
no home path), whole.

1. The sentence "the IS functions take one argument and return
   a boolean for any value" means the seven of this set whose
   result is a test of the value's kind: `ISBLANK`, `ISTEXT`,
   `ISNONTEXT`, `ISERROR`, `ISERR`, `ISNA`, `ISLOGICAL`. The
   note's "nine" is a miscount and is corrected in the code's
   comments. `ISEVEN` and `ISODD` follow the note: the
   argument's error is returned, a text that is not a number is
   `#VALUE!`, and a boolean is `#VALUE!` as a named choice.
2. `AVERAGEIFS` follows the spec: the criteria reader of
   `SUMIFS`, with no rule of its own for an empty criteria cell.
   P3 holds a case for it and part 4's set holds one.
3. `SUBTOTAL` 2 and 102 are not changed in P1. The note's
   finding stands as a finding: an error cell in the area is
   their result today, and Excel's `COUNT` skips errors. P3's
   workbook holds a case for `SUBTOTAL` 2, 3, 102 and 103 over
   an area with an error cell. A fix, if the reference run
   shows one is due, is its own commit in P3 with the corpus
   counts compared before and after.
4. "No document sentence" means the README, the CHANGELOG,
   `docs/` and the manifest's description. The "52" in `lib.rs`
   and in the manifest stays until part 4. The rule text in
   each module's own documentation is written in P1, as the 52
   have it.
5. The acceptance line on the 39 workbooks compares counts. The
   survey's output gains lines for the 29, each zero on the
   corpus, and is not compared byte for byte.
6. The note's unread choices stand as named choices, each with
   a P3 case: `ISBLANK` of a function's empty value, `N` of an
   area of more than one cell, `COUNT` and `PRODUCT` with a
   missing argument, `MODE`'s equality, the order of
   `PERCENTILE`'s and `QUARTILE`'s errors, `ISEVEN` at or above
   2^53, `COUNTBLANK` and the empty text. None is settled by
   P1's tests; a test states the choice, it does not prove it.
7. The code placement, the shared `pairs` helper with `SLOPE`'s
   tests unchanged, the two new modules and the unchanged graph
   are as the note has them.
8. The word: code P1 as the note and this ruling have it. Then
   ONE dry run of the phase driver (the tests on both targets,
   the gate, the count comparison of item 5 over the 39), a
   stop report, and planning's reading before the logged run.

## Planning ruling B: P1's dry run and the word (2026-12-18)

Read: the doc commit 8cdfb85 (the spec at 3d376332...), the code
commits 9a21e67 and d18fe25 (14 files under
`crates/emend-calc/src` and no other; the two new modules and
the aggregate changes read against the design note), the dry
run's log (sha256 35c31252..., 1550 lines, exit 1, no home
path) and the two drivers.

1. The dry run's one "no" is the driver's: it expected the
   core's budget at 456360, a figure from part 6 P3b. The log
   measures 989560 - 533216 = 456344, the figure last recorded
   (`records/logs/m11p6-p4/README.md`). The budget is unchanged.
2. The named fix is the one constant, with its comment. The two
   drivers differ in those lines alone (planning's own diff).
   No second dry run: the check that failed prints its measured
   value in the dry run's log, and no other check changes.
3. The counts over the 39 equal the `emend-calc` rows of
   `records/compare-ironcalc-2026-12-17-f7d5939.md`, as the
   acceptance asks.
4. The word: ONE logged run at the tip d18fe25 with a clean
   tree, the driver at sha256
   ef9704bb523c80ea9dbe9f9c5ce8e51fcf1ce88ded9566641bef57cb562208e8,
   mode logged. Then the independent check, handed this ruling
   as a file, and one record commit with the logged run's log,
   the dry run's log, both drivers, the design note, the check
   and a README under `records/logs/m12p1-p1`. Then stop. No
   push.

## Planning verification: P1 (2026-12-18)

Read from primaries at bd674f9, tree clean, 6 commits ahead of
the remote main, nothing pushed.

- The record commit bd674f9 adds seven files under
  `records/logs/m12p1-p1` and no other. `run.log` (sha256
  e1e7fe90..., 1553 lines) is byte-equal to the phase
  directory's log; the dry log, both drivers and the design
  note are at the hashes read before. No file holds a home path
  or a byte outside ASCII.
- The logged run: 94 checks and controls as expected, 0 not, 0
  FINDING lines, exit 0. The budget is 989560 - 533216 =
  456344. The counts over the 39 are 1640, 1633, 3, 2, 2, 0
  (Excel-written) and 263528, 263043, 175, 277, 3, 30 (all),
  the record's rows.
- The driver has one mode, `run`. Ruling B's "mode logged"
  named a mode it does not have; the run as made is accepted.
- The record commit's message does not list each file's sha256.
  The README does. Later record commits list them in the
  message, as the earlier ones did.
- The independent check answers partly, yes, partly. Its README
  points were corrected before the commit. Its code points are
  ruled in C below.

P1 is DONE. The commits stay local until the close-out.

## Planning ruling C: P1's carried points and P2's brief (2026-12-18)

1. `CORREL` is as the code has it: `#DIV/0!` when either
   argument's values are all equal. The design note's sentence
   named the wrong argument.
2. The shared helpers are as the code has them: `numbers`,
   `second` and `array` shared, `area_numbers` private.
3. P2's first commit is the carry, tests alone: an error
   argument and an error cell returned by `STDEVP` and `VARP`,
   an error cell in an area returned by `MINA`, and `CORREL`'s
   `#DIV/0!` for each argument all equal where a test is not
   there already.
4. P2 is the 16 math functions. First a design note, outside
   the tree, then stop for planning's reading before the code.
   Per function: the argument count, what it takes, each error,
   each refusal class, and the result for each pair of signs
   where the spec asks (`CEILING`, `FLOOR`, `MROUND`).
5. The note states how `ROUNDUP`, `ROUNDDOWN` and `TRUNC` reach
   the decimal value `ROUND` works on, by naming the code
   `ROUND` uses, and says where it believes LibreOffice and
   Excel differ.
6. The driver's expected figures come from the latest record,
   each cited by its path in a comment.

## Planning ruling D: P2's design note and the word to code (2026-12-18)

Read: the doc commit be1e30b (both files at the brief's hashes),
the carry commit ad0d005 (one test file, 11 lines added, no
code) and the design note (sha256 ff560ff7..., 186 lines, no
home path), whole.

1. The carry is accepted. `CORREL`'s two cases were tested
   already, so none is added.
2. `ROUND`'s code becomes one function with a mode, as the note
   has it. `ROUND`'s results and tests do not change; a changed
   `ROUND` test is a stop.
3. The sign table for `CEILING`, `FLOOR` and `MROUND` is
   accepted as the note has it, the rows of Excel 2010 and
   later for a negative number with a positive significance
   among them.
4. `INT` works on the double and `TRUNC` on the 15-digit
   decimal, so the two differ on a number just below a whole
   one. That is a named choice. A test states both results on
   one such number, P3 holds the case for both functions, and
   part 4's set holds it.
5. The other choices of the note's section 3 stand as named
   choices, each with a P3 case: the quotient's 15-digit decimal
   in `CEILING`, `FLOOR` and `MROUND`; `MROUND` at a binary
   half; `LOG`'s three ways to its result; `FLOOR(0,0)`;
   `ROUNDUP` and `ROUNDDOWN` past the 15-digit decimal; a base
   written empty in `LOG`.
6. `POWER` calls the `^` operator's own code. The placement,
   the unchanged graph and the survey's 128 new lines are as
   the note has them.
7. The word: code P2 as the note and this ruling have it. Then
   ONE dry run of the phase driver (the tests on both targets,
   the gate, the budget, the counts over the 39 against the
   record), a stop report, and planning's reading before the
   logged run. The driver names its one mode as it is.

## Planning ruling E: P2's dry run and the word (2026-12-18)

Read: the doc commit d3ba6c0 (the spec at 4a314545...), the code
commit a59bf3b (five files under `crates/emend-calc/src`; the
new module and the `ROUND` change read whole), the dry run's log
(sha256 bc8533e9..., 1608 lines, 99 as expected, 0 not, 0
FINDING lines, exit 0, no home path) and the driver.

1. `ROUND`'s path through the shared function is the old one:
   with the mode half away, a negative count of kept figures
   still gives 0 and the carry reads the same figure. Its test
   file changes in the table's count alone.
2. The sign table is as the code computes it; planning worked
   the four signed rows by hand from the quotient.
3. The counts over the 39 and the budget 456344 equal the
   records.
4. The word: ONE logged run at the tip a59bf3b with a clean
   tree, the driver at sha256
   c5b92618a4248b11c7d6ff5f4a8bebe6657929b9d481f1d6de6aa27a202cd2f3,
   its one mode `run`, in a fresh run directory. Then the
   independent check, handed this ruling as a file, and one
   record commit under `records/logs/m12p1-p2` (the logged
   log, the dry log, the driver, the design note, the check, a
   README) whose message lists each file's sha256. Then stop.
   No push.

## Planning verification: P2 (2026-12-18)

Read from primaries at 4983987, tree clean, 11 commits ahead of
the remote main, nothing pushed.

- The record commit 4983987 adds six files under
  `records/logs/m12p1-p2` and no other, and its message lists
  each file's sha256; planning's own hashes equal them.
  `run.log` (sha256 90753ded..., 1608 lines) is byte-equal to
  the phase directory's log. No file holds a home path or a
  byte outside ASCII.
- The logged run: 99 checks and controls as expected, 0 not, 0
  FINDING lines, exit 0. The budget is 456344. The counts over
  the 39 are the record's: 1640, 1633, 3, 2, 2, 0 and 263528,
  263043, 175, 277, 3, 30.
- The independent check answers partly, yes, partly. Its README
  points were corrected before the commit. Its code points are
  test gaps, ruled in F below.

P2 is DONE. `emend-calc` holds 97 functions. The commits stay
local until the close-out.

## Planning ruling F: P2's carried points and P3's brief (2026-12-18)

1. P3's first commit is the carry, tests alone:
   - one table-driven test that gives each of the 14 math
     functions with a one-value first argument a number, a
     boolean, an empty cell, a numeric text, another text and
     an error, by reference and written;
   - `#NUM!` past the largest double for `ROUNDUP`. `ROUNDDOWN`
     and `TRUNC` cannot pass it, and a test states that at the
     largest double;
   - `SUMSQ`'s refusal over an unbounded area.
2. A refusal in a later argument comes before an earlier
   argument's error, as `MOD` and `ROUND` read. It stands.
3. P3 starts with a design note, outside the tree, then a stop
   for planning's reading before any code. It states:
   - where the cases live. Planning expects one committed text
     file of fictional cases, one case a line: an id, the
     function, the formula, the cells it reads, and a tag for a
     named choice. The workbook is generated from it at run
     time by emend and is not committed;
   - how the pinned LibreOffice image is made to recalculate on
     load, and the control that proves it did (a case whose
     stored value is wrong on purpose must come back right);
   - how the two are compared: the agreement rule of
     `docs/measurements.md` ("Calculation"), counts of agree,
     differ and refused by function, and each differing case
     listed by its id with both values. Every value is
     fictional, so both may be printed;
   - the controls of the spec's P3 section;
   - the size probe used and the figure it is set beside.
4. The cases: at least five a function for the 45, each
   argument rule and each error of P1 and P2, and one tagged
   case at least for every named choice of rulings A 6, D 4 and
   D 5, for `AVERAGEIFS` with an empty criteria cell (A 2), and
   for `SUBTOTAL` 2, 3, 102 and 103 over an area with an error
   cell (A 3).
5. A difference is a finding with a cause. The run does not
   decide a named choice: where LibreOffice differs on one, the
   case is listed for part 4's Excel set with both values. Where
   it differs on a rule the spec states, the phase stops for
   planning.
6. No dry run before the note is read.

## Planning ruling G: P3's design note and the word to code (2026-12-18)

Read: the doc commit 12db462 (both files at the brief's hashes),
the carry commit f654383 (one test file, 124 lines added, no
code) and the design note (sha256 51fca67f..., 175 lines, no
home path), whole.

1. The carry is accepted. Its message holds a body line that
   starts with a word and a colon. Git reads one trailer, the
   Co-Authored-By line, and planning's own parse agrees. The
   commit stands as a recorded fault and is not amended. A
   message check runs in its own command before the commit.
2. The cases file's shape is accepted with the note's one
   departure: a formula names its inputs by place, and a case
   reads its own row alone. What that shape cannot express
   stays with the unit tests.
3. The recalculation route is that of `specs/0065` P4b, with
   the note's two controls: no case cell still reads its stale
   text, and the two control cases stored wrong come back
   right.
4. The reference is LibreOffice's value, so the spec's control
   "a case with a wrong expected value" is the note's planted
   copy: one case's reference value changed, the count of
   differences up by exactly one, that id listed.
5. A case `emend-calc` refuses is a finding unless its line is
   tagged, as a difference is. The cases are ones it computes.
6. The sign rows of `CEILING`, `FLOOR` and `MROUND` (ruling D 3)
   may carry a tag of their own. A difference there is listed
   with both values and goes to part 4's set; it does not
   stop the run.
7. An untagged difference or refusal prints a FINDING line and
   the run goes on to its end. The stop report lists each with
   its cause as far as it is known. Planning then rules: a fix
   in its own commit, a case corrected, or a rule recorded for
   part 4. The logged run follows that ruling.
8. The size is read as the note has it, beside the figures of
   `records/logs/m11p6-p4/README.md`, with the core's budget
   456344.
9. The word: code P3 as the note and this ruling have it, the
   cases and the tool in one commit, `emend-calc` and the core
   untouched. Then ONE dry run, a stop report, and planning's
   reading before the logged run.

## Planning ruling H: P3's dry run and its 53 findings (2026-12-18)

Read: the doc commit 5b978e9 (the spec at af8ff9e2...), the code
commit 413d090 (five files under `tools/calc-survey`, no other),
the dry run's log (sha256 5bd7cb07..., 2438 lines, 125 checks
as expected, 0 not, 53 FINDING lines, exit 0, no home path) and
the driver (sha256 287102d9...). Planning read the 53 lines
with both values in the log.

The run: 387 cases written and read, no stale cell, both
controls back at 6, the planted copy one difference more.
Agree 315, differ 70, refused 0. Of the 70, 17 carry a tag.

1. The cases file is a plain text file with the ending the
   repository does not ignore. Accepted, with `-` for no input.
2. In none of the 53 does `emend-calc` leave a rule this spec
   states. Each is LibreOffice's value against a rule taken
   from Microsoft's documentation or from an earlier ruling.
   The causes below are the implementing session's, as far as
   known, and are recorded as such.
3. Part 4's Excel set is the whole cases file. Excel's value
   for each of the 387 is then the reference, so no difference
   listed here is decided by this run and none is lost.
4. The 53 get tags, a tag a cause, and stay in the file. A tag
   means "LibreOffice is known to differ here, for this cause":
   - a boolean cell counted as a number by LibreOffice (9);
   - a numeric text or a boolean written as an argument (10);
   - a text that is no number written to `AVERAGEA`, `MAXA` or
     `MINA` (3);
   - LibreOffice's `#VALUE!` where the documented error is
     `#NUM!`, `#DIV/0!` or `#N/A` (20);
   - `POWER` at 0 with a power of 0 or below (2);
   - `MODE` with tied counts (1), a named choice from now on;
   - `SMALL` with a k that is not whole (1), which follows
     `LARGE`'s rule of `specs/0066` ruling J 7;
   - `ISEVEN` and `ISODD` of a numeric text and of an empty
     cell (4), a named choice from now on;
   - the empty text written as a cell's own value, which
     LibreOffice reads as an empty cell (3). The cases stay as
     they are written; Excel's reading in part 4 decides them.
5. `SUBTOTAL` 2 and 102 (ruling A 3). LibreOffice skips the
   error cell and gives 2; Microsoft's documentation of `COUNT`
   says an error is not counted. The fix is due: `SUBTOTAL` 2
   and 102 take `COUNT`'s rule for a reference. It is its own
   commit, with a test, and the driver compares the counts over
   the 39 before and after. A changed corpus count is a finding
   with its cells counted by class, not a reason to drop the
   fix.
6. The size is recorded: `emend-calc` without `recalculate`
   273276 (was 249828, up 23448) and with it 426432 (was
   403416, up 23016), for 45 functions. `emend-calc` has no
   ceiling of its own; the core's budget is unchanged.
7. Two commits follow: the tags (the cases file and its test's
   tag list alone) and the fix of item 5. Then ONE second dry
   run, whose named fixes are those two. Planning expects 0
   FINDING lines, agree 317, differ 68, each tagged, refused 0.
   Any other figure is reported as it is. Then a stop report
   and planning's reading before the logged run.

## Planning ruling I: P3's second dry run and the word (2026-12-18)

Read: the doc commit 69c7dda (the spec at e3f8b616...), the tag
commit 3658172 (the cases file alone; each changed case line
keeps its five fields), the fix commit c786015 (`SUBTOTAL` 2
and 102 call `COUNT`'s reader; two files), the second dry run's
log (sha256 e6efb4f7..., 2605 lines, 136 checks as expected, 0
not, 0 FINDING lines, exit 0, no home path) and the driver.

1. The figures are ruling H 7's: agree 317, differ 68, each
   tagged, refused 0.
2. The counts over the 39 are the same before and after the
   fix, line for line, and equal the record's rows. No corpus
   cell changes by the fix.
3. The size at c786015: `emend-calc` without `recalculate`
   273880 (was 249828, up 24052) and with it 427424 (was
   403416, up 24008). These replace ruling H 6's figures, which
   were read before the fix. The core's budget is 456344.
4. The word: ONE logged run at the tip c786015 with a clean
   tree, the driver at sha256
   e148600c2616703aa48b6cb000243d1538c991b98b63a724aac82dfbdd7593ed,
   its one mode `run`, in a fresh run directory. Then the
   independent check, handed this ruling as a file, and one
   record commit under `records/logs/m12p1-p3` (the logged
   log, both dry logs, the drivers, the design note, the check,
   a README with the table by function and the 68 tagged
   differences by tag) whose message lists each file's sha256.
   Then stop. No push.

## Planning verification: P3 (2026-12-18)

Read from primaries at b0fd468, tree clean, 19 commits ahead of
the remote main, nothing pushed.

- The record commit b0fd468 adds eight files under
  `records/logs/m12p1-p3` and no other, and its message lists
  each file's sha256; planning's own hashes equal them.
  `run.log` (sha256 1ca381ac..., 2605 lines) is byte-equal to
  the phase directory's log. No file holds a home path or a
  byte outside ASCII.
- The logged run at c786015: 136 checks and controls as
  expected, 0 not, 0 FINDING lines, exit 0. The reference run:
  agree 317, differ 68, each tagged, refused 0. The counts over
  the 39 are the same before and after the `SUBTOTAL` fix. The
  budget is 456344. The size is 273880 without `recalculate`
  and 427424 with it.
- The independent check answers yes, yes, partly. Its README
  points were corrected before the commit. Its code points are
  ruled in J below.

P3 is DONE. What the reference run shows and does not show: 317
of 385 cases agree with LibreOffice. The other 68 differ for
causes recorded by tag, and Excel's values in part 4 decide
them. No sentence about these 45 functions may cite Excel
before part 4.

## Planning ruling J: P3's carried points and the close-out (2026-12-18)

1. Carried to part 2's first commit, tests and cases alone: a
   `SUBTOTAL` test that tells 2 from 102 over a row hidden by
   hand and one over a nested `SUBTOTAL`; a `MODE` case in
   which both sides find a repeat only if two numbers that
   print alike are equal, since the case tagged for `MODE`'s
   equality finds no repeat on either side.
2. Carried to part 4, before the cases tool reads Excel's
   values: a stale cell is counted apart from agree and differ;
   the two sides are matched by case id and not by row alone; a
   value the tool does not report is counted apart from a
   refusal; the test's function check reads the call's name
   whole; a place marker inside a text literal is left alone.
   None changes this run's counts.
3. The third tool mode, the planting of one changed value, and
   the header's tag list changing with the tags are accepted.
   The driver's stale head comment stands in the record.
4. The close-out is one push of main with no tag, after the
   doc commit that holds this ruling. Planning's word names the
   tip and is given by message, since the tip must not move.
   The push needs the maintainer's authorisation typed in the
   implementing session. No gate run is added: the logged run's
   gate passed at c786015, and the commits since change records
   and planning's documents alone.

## Planning ruling K: the word for the close-out push (2026-12-18)

Read: the doc commit 11d5812 (the spec d8fba616... and ROADMAP
b014fe99..., two files). The range 9611f15..11d5812 holds 20
commits and changes 45 files. Its messages are ASCII with no
session line, its one identity is the noreply address, and no
added line holds a home path. The ten files changed since the
logged run's tip c786015 are records and planning's documents.

1. This is planning's word for one `git push origin main`, no
   tag, carrying the 20 commits 9611f15..11d5812. It is not the
   authorisation. The push runs only after the maintainer types
   the authorisation in the implementing session.
2. Preconditions, checked in the same script before the push:
   the tip is 11d5812c130ee2615552a6288d013bf5bec87c2d, the tree
   is clean, the remote main is
   9611f1583d1561110723ee9bf412e0818b537be2, and the privacy
   scan of `scripts/privacy.sh` over the range 9611f15..11d5812
   (identities, messages, paths, blobs) prints 0 findings. Any
   other result is a stop, with no push.
3. After the push: read back the remote main (11d5812), the tag
   `v0.3.0` still on abe0c19, and the `ci` and `msrv` runs for
   11d5812 to their conclusion.
4. No new commit. The pre and post output stays in a phase
   directory outside the tree (`<scratch>/m12p1-close`); report
   the files' sha256 and the run ids. No independent check is
   needed: no product changes after P3's.

## Planning verification: the close-out (2026-12-18)

Read from primaries, not from the report.

- The maintainer typed "push main" in the implementing session at
  2026-12-18T12:29:28Z (its transcript, a typed line, not a
  message). The push script's header is 12:29:30Z.
- The push log (`<scratch>/m12p1-close/push.txt`, a9efab6f...)
  shows ruling K 2's preconditions met in the same script: the
  tip 11d5812, 0 status lines, the remote main 9611f15, 20
  commits, and the privacy scan with 20 commits, 3852 blobs and
  0 findings. The pre-push hook repeats the scan with the same
  figures. The push prints `9611f15..11d5812  main -> main` and
  exit 0.
- Planning's own `git ls-remote` reads main at
  11d5812c130ee2615552a6288d013bf5bec87c2d and the tag `v0.3.0`
  at abe0c19cbfa3519fc7c9745fdfba6959b3cd0caf. No tag is new.
- Planning's own read of the runs for 11d5812: `ci` 50296321844
  success, `msrv` 50296321794 success.
- The four files' sha256 equal the report: the script 1d8e57ab...,
  the check-mode run 899b630f..., the push log a9efab6f..., the
  read back 340e6e3e.... The local tree is clean at 11d5812.

Part 1 is DONE and PUSHED. Ruling J 1 goes to part 2's first
commit and ruling J 2 to part 4.
