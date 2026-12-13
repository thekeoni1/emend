# 0062: Milestone 11 part 2, values, operators and the first comparison

Status: APPROVED 2026-12-12 (the maintainer, in the planning
session: decisions 1 to 3 A). Follows
`specs/0061-calc-survey-and-parser.md`.
DONE and PUSHED 2026-12-13 (main at 3c6dc15, no tag).

Part 2 makes `emend-calc` evaluate a formula that calls no
function, and compares the result with the value Excel cached
beside it. The survey of part 1 puts 260730 of the corpus's
263528 formula cells in this part
(`records/calc-survey-2026-12-12-674f51a.md`, `plan.part2`).

## Goal

1. Fix the reference lexer's reading of an error literal (the
   finding of `specs/0061` ruling C 9).
2. Give `emend-calc` its values, its coercion rules, its error
   values and every operator the parser reads.
3. Evaluate each `plan.part2` formula from the cached values of
   the cells it reads, compare the result with the formula's own
   cached value, and count the outcomes.
4. Measure `emend-calc`'s size with a probe of its own.

Part 2 evaluates no function, follows no defined name and no table
reference, and writes nothing to a workbook. Those are parts 3 to
5.

## Decisions (the maintainer, 2026-12-12: 1 A, 2 A, 3 A)

Option A of each was chosen.

1. The rule for comparing a computed number with a cached one.
   - A (recommended): two numbers agree when they are the same
     double, or when both print to the same 15 significant digits.
     The log counts each kind apart. A formula outside both is
     counted as a difference and is a FINDING to explain before
     the phase is done.
   - B: the same double only. Every 15-digit agreement becomes a
     FINDING.
2. Where the lexer fix goes.
   - A (recommended): the first phase of this part. It ships with
     0.3.0. The corpus holds no error literal, so no corpus
     workbook is affected by the published 0.2.0.
   - B: a 0.2.1 release of emend now, with its own close-out and
     publish, before part 2 starts.
3. What a difference does to the phase.
   - A (recommended): a difference is recorded by class and
     workbook id, its cause is found, and the phase ends when each
     difference is either fixed or stated as a limit with its
     count. The maintainer accepts the stated limits at the
     part's close.
   - B: the phase ends only at 0 differences.

## The lexer fix (P1)

`crates/emend`, feature `refs`. The error-literal rule reads `/`,
letters and digits after `#`, so a division written directly
after `#N/A` joins the literal.

- The rule changes to read one of the standard's error values and
  the later ones Excel writes (`#NULL!`, `#DIV/0!`, `#VALUE!`,
  `#REF!`, `#NAME?`, `#NUM!`, `#N/A`, `#GETTING_DATA`, `#SPILL!`,
  `#CALC!`, `#FIELD!`, `#BLOCKED!`, `#CONNECT!`, `#UNKNOWN!`,
  `#BUSY!`), longest match first, case ignored. Any other text
  after `#` is read as before, so no formula that was readable
  becomes unreadable.
- Tests on both targets: each listed value followed by each
  operator and by a function call; a deleted-sheet qualifier
  (`#REF!` before a reference) still read as one.
- Proof that nothing else moved: the reference survey's totals
  equal `records/logs/m10p1-p2/survey.txt`; the parser's corpus
  proof still reads 262987, parses 262987 and prints 262987 back
  equal; the repair tests pass unchanged.
- Size: the core's budget is printed and is still 456360 (the
  lexer is outside the core). The cost of `refs` is printed
  beside its last recorded figure.
- The CHANGELOG gains one line under the unreleased heading.

## Values and operators (P2)

`emend_calc::value` and `emend_calc::eval`, on the tree of
`emend_calc::parser`.

- A value is a number (an `f64`), a text, a boolean, an error
  value, or empty. Dates are numbers; no date rule is needed
  until part 4.
- A cell's value comes through a trait the caller implements. The
  evaluator asks it for a cell by sheet, row and column and gets
  a value back. Part 2's caller answers from cached values. Part
  5's caller answers from the recalculation.
- Operators: `+ - * / ^`, `&`, the six comparisons, unary plus
  and minus, percent. Errors pass through, the left operand's
  first.
- Coercion as Excel's: an empty cell is 0 in arithmetic and the
  empty text in `&`; a boolean is 1 or 0 in arithmetic; a text
  that reads as a number is that number in arithmetic and any
  other text is `#VALUE!`; a comparison never coerces and orders
  numbers before texts before booleans, texts compared with case
  ignored.
- Arithmetic errors: division by zero is `#DIV/0!`; a result that
  is not finite is `#NUM!`.
- A number joined by `&` is printed as Excel's General format
  prints it, to 15 significant digits.
- A cell reference evaluates to its cell's value. An area, a
  whole row or column, and the range, union and intersection
  operators evaluate only where a later part gives them meaning.
  Until then each is refused under a counted class, as are a
  function call, a name, a table reference and an array constant.
- Evaluation is not recursive on the machine stack, as the parser
  is not.
- Tests on both targets: one per operator and operand-kind pair,
  each coercion rule, each error rule, each refusal class.

Known gaps are found by the corpus and ruled on in P3: Excel's
rounding of a sum or difference that is nearly zero, and a text
that reads as a date in arithmetic.

## The comparison (P3)

`calc-survey` gains a mode that, for each `plan.part2` formula
cell, evaluates the formula from its precedents' cached values and
compares the result with the cell's own cached value.

- The log prints ids, counts, booleans and class keys only
  (`specs/0054`, the survey's printing rule). No formula text,
  cell value, sheet name or address is printed.
- Counts, per workbook and in total: formulas read; evaluated;
  refused, by class; agreeing as the same double; agreeing to 15
  digits; agreeing as text, boolean or error; differing, by
  class (number against number, kind against kind, error against
  value).
- The formulas read must equal `plan.part2` (260730). Another
  count is a FINDING and a stop.
- A shared formula's members are part 5's. They are not read
  here.
- Size: a new consumer links `emend-calc` with its evaluator into
  an i686 musl release build, and the log prints its byte delta
  over the consumer that links emend with `refs` alone. No
  ceiling is set in this part. The core's budget is printed and
  unchanged.

## Acceptance

- P1: the listed proofs, the gate's nine PASS lines, 0 FINDING.
- P2: the tests pass on the host and on i686 musl; the gate
  passes; `emend-calc` still depends on emend alone and holds no
  `unsafe`.
- P3: formulas read equal 260730; every difference is fixed or is
  a stated limit with its count (decision 3); the size delta is
  recorded with its commit.

## How each phase runs

As `specs/0061`: a doc commit (rule GN), the code, ONE dry run, a
stop report, planning's reading of the driver, the diff and the
log, planning's word, one logged run, the independent check, the
record commit local, STOP. The close-out pushes main with no tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the lexer's error-literal rule | DONE 2026-12-12 (doc 6cb7230, code de52e66 + 9cda41d, records 9c084c6 + ca350c8 local; rulings A to F) |
| P2 | values, coercion, errors, operators | DONE 2026-12-12 (doc ca8e1a1, code 599d5e4, record 5d0161d local; rulings G to J) |
| P3 | the corpus comparison and the size probe | DONE 2026-12-13 (doc 64a76ff, code 657d88a + af2a4af + 36c091b, record 4bd81d9 local; rulings K to O; two stated limits) |
| Close | the close-out push | DONE and PUSHED 2026-12-13 (main at 3c6dc15, no tag; record 09fc4d8 local; rulings P to S) |

## Out of scope

Functions (parts 3 and 4). Names, table references, shared
members, the dependency graph and written cached values (part 5).
Array formulas and references into other workbooks keep their
cached values (Milestone 11's stated limits). Any change to the
core.

## Planning ruling A: P1 and the parser's test of the old rule (2026-12-12)

The lexer fix makes one `emend-calc` test fail:
`parser::tests::each_refusal_class` pinned the old rule by expecting
`#N/A/ROUND(1,0)` to be refused. The implementing session stopped
and asked before touching `emend-calc`.

1. The test line changes to assert that the formula parses to the
   shape `(#N/A/ROUND<1|0>)` and prints back equal.
2. The comment in `parser.rs` that describes the old lexer rule is
   corrected. No parser logic changes. The parser's own split at
   Excel's error names stays.
3. The `emend-calc` test count stays 17.
4. Both edits go in P1's code commit, named in its message.

## Planning ruling B: P1's first dry run and the second (2026-12-12)

The first dry run (log 86a3c630..., driver 57b5500d...) ended 78 as
expected, 1 not, 0 FINDING, exit 1. The one "no" is a control of
the driver: its two key patterns reach awk through `-v`, which
reads `\.` as any character, so a planted key with a space passed.
Every code result of the run is as expected. Planning read the
driver in full, the code diff and the log, and checked the two
committed outputs under the strict pattern itself: 0 lines outside
the form in each.

1. The fix is named: `[.]` in place of `\.` in the two key
   patterns, and nothing else in the driver.
2. A second dry run follows, then the stop report. The first dry
   log is kept and goes in the record with the second.
3. Part 1 P2's committed log holds no such awk warning (0 lines).

## Planning ruling C: P1's second dry run and the word (2026-12-12)

Planning read: the driver d80f23b2... as a diff against the first
(lines 268 and 269 alone); the second dry log eef0b7a6... (1431
lines; 79 as-expected, 0 not, 0 FINDING, STOP 0, exit 0, 0 awk
warnings, nine gate PASS, 0 home paths, ASCII alone); the tree
clean at de52e66.

1. The word: one logged run with the driver unchanged, the
   independent check, the record commit local, STOP.
2. The record holds both dry logs, the first driver and the
   logged run's files. Its README says why there are two dry runs.
3. The cost of `refs` rose by 368 section bytes (58700) and the
   lexer alone by 416 (7156). The README's feature table and
   `docs/measurements.md` still give 58332 and 6740 from the 0060
   record. P1 changes no document. The two figures are replaced,
   citing P1's record, in a text commit of this part's close-out,
   which planning briefs then.

## Planning verification: P1's record (2026-12-12)

The record commit 9c084c6 (parent de52e66) adds ten files and
nothing else. Each blob's sha256 equals the reported one, and the
committed run.log equals the logged run's file. run.log ac831be6...:
1431 lines, 79 as-expected, 0 not, 0 FINDING, STOP 0, exit 0, 0 awk
warnings, nine gate PASS; the survey equals Milestone 10's byte for
byte, before and after the fix; the proof reads 262987, parses
262987 and prints 262987 back equal; the budget is 456360; `refs`
costs 58700 over a `rowcol` build and the lexer alone 7156. The ten
files hold no home path (one line of the check quotes its own
search pattern) and no non-ASCII byte. Planning's privacy scan of
de52e66..HEAD: 1 commit, 3411 blobs, 0 findings. The independent
check answered yes, yes and partly; the partly is five README
statements that no log backs, two reworded before the commit and
three stated as unrecorded by the README itself.

## Planning ruling D: the boundary after an unclosed error value (2026-12-12)

The check's note (a): the match is by prefix. `#N/A` and
`#GETTING_DATA` end in no closing character, so text such as
`#N/AB2`, one literal before the fix, is now `#N/A` and `B2`. The
spec says any other text after `#` is read as before. Excel refuses
such text when typed and the corpus holds none.

1. The rule gains a boundary: `#N/A` and `#GETTING_DATA` match only
   when the next byte is not a letter, a digit or `_`. Text that
   fails the boundary is read by the old rule, as before the fix.
   The thirteen values that end in `!` or `?` need no boundary.
2. Tests on both targets: each of the two values followed by a
   letter, a digit and `_` is one literal, as before the fix; each
   followed by an operator still ends at the value.
3. This is P1a: a code commit in `crates/emend` `refs` alone, ONE
   dry run with P1's driver (constants and test counts changed),
   planning's word, one logged run, the check, the record commit
   local, STOP. The size record of P1 is replaced by P1a's.
4. P1 is done when P1a's record is verified.

## Planning ruling E: P1a's dry run and the word (2026-12-12)

Planning read: the code commit 9cda41d (parent 9c084c6; refs.rs and
its tests alone; the boundary as ruling D 1 states it); the driver
a387a778... as a diff against P1's; the dry log c7dd4000... (1439
lines; 82 as-expected, 0 not, 0 FINDING, STOP 0, exit 0, 0 awk
warnings, nine gate PASS, 0 home paths, ASCII alone).

1. The driver's three changed logic lines are accepted: the doc
   commit is named by its hash since the code commit's parent is
   now P1's record, two checks place the code commit, and the file
   list is read from P1's record.
2. The word: one logged run with the driver unchanged, the
   independent check, the record commit local, STOP.
3. The figures to carry: `refs` 58780 over a `rowcol` build, the
   lexer alone 7236, the budget 456360.

## Planning verification: P1a's record, and P1 (2026-12-12)

The record commit ca350c8 (parent 9cda41d) adds eight files and
nothing else. Each blob's sha256 equals the reported one, and the
committed run.log equals the logged run's file. run.log de612144...:
1439 lines, 82 as-expected, 0 not, 0 FINDING, STOP 0, exit 0, 0 awk
warnings, nine gate PASS. The eight files hold no home path and no
non-ASCII byte. Planning's privacy scan of 9cda41d..HEAD: 1 commit,
3417 blobs, 0 findings. The independent check answered yes to its
three questions with notes.

| Figure | Value |
| --- | --- |
| reference survey against Milestone 10's | the same bytes |
| formula texts read, parsed, printed back equal | 262987 |
| refused | 0 |
| lexer tests under `refs::` | 57 |
| the core's budget | 456360 |
| `refs` over a build that has `rowcol` | 58780 |
| the lexer alone | 7236 |

P1 is DONE (code de52e66 and 9cda41d, records 9c084c6 and ca350c8,
all local).

## Planning ruling F: the digit case of the boundary test (2026-12-12)

The check's note: a digit after `#N/A` gives the same spans with
and without the boundary, since a number there is text and text
spans join. The test does not prove the digit boundary.

1. P2's first code commit adds the assertions that do: `#N/A1:3`
   and `#GETTING_DATA1:3` read as one literal followed by text,
   with no row range. Tests alone change in `crates/emend`.
2. No P1b. P2's run counts the lexer tests and names this one.

## Planning ruling G: P2's brief (2026-12-12)

1. The doc commit holds this spec and ROADMAP as planning supplies
   them (rule GN), and nothing else.
2. The code: `emend_calc::value` and `emend_calc::eval` as "Values
   and operators (P2)" states, their tests, and the two assertions
   of ruling F. `emend-calc` still depends on emend with `refs`
   alone. No corpus is read by the crate or its tests.
3. Names are the implementing session's to propose, as in
   `specs/0061` ruling C: every public type is `#[non_exhaustive]`
   where a later part may add to it, and nothing is frozen before
   part 6.
4. The refusal classes of the evaluator are counted keys, as the
   parser's are: one each for a function call, a name, a table
   reference, an array constant, an area or whole row or column
   in a place that needs one value, and the range, union and
   intersection operators. A reference to another sheet or
   workbook is passed to the caller's trait, which may refuse it.
5. The driver prints: the commits' checks; the gate's nine PASS;
   the tests of `emend-calc`, the lexer and the tools on both
   targets with their counts; the parser's corpus proof, unchanged
   (262987, 0 refused); the core's budget; the parser's section
   bytes beside 24164 and the evaluator's, for information.
6. Order: the doc commit, the code, ONE dry run, a stop report,
   planning's word, one logged run, the check, the record commit
   local, STOP.

## Planning ruling H: P2's first dry run and the second (2026-12-12)

The first dry run (log 722d30e2..., driver 656d6880...) ended 86 as
expected, 3 not, 0 FINDING, exit 1. The three are the per-module
test counts of `emend-calc`: the driver's loop set the positional
parameters and then read them inside `check`, which had shifted
them. The tests themselves passed, 50 on each target. Planning read
value.rs and eval.rs in full, the driver as a diff against P1a's,
and the log.

1. The fix is named: the loop reads the module and the count into
   two variables, and the control runs the same checked string over
   a planted file. Nothing else in the driver changes.
2. A second dry run follows, then the stop report. The first dry
   log and driver are kept and go in the record.
3. The public names and the nine refusal keys are accepted as
   proposed and are not frozen before part 6.
4. The ten choices where Excel's behaviour was not certain are
   accepted as the rules P3 tests. Planning adds two it expects the
   corpus to speak on: Excel compares two numbers to 15 digits, and
   it rounds a sum or difference that is nearly zero to zero. Both
   stay as written until P3 shows a difference.

## Planning ruling I: P2's second dry run and the word (2026-12-12)

Planning read: the driver 884856eb... as a diff against the first
(three hunks, the loop and its control alone); the second dry log
013c3a70... (1545 lines; 89 as-expected, 0 not, 0 FINDING, STOP 0,
exit 0, nine gate PASS, 0 home paths, ASCII alone); the tree clean
at 599d5e4.

1. The word: one logged run with the driver unchanged, the
   independent check, the record commit local, STOP.
2. The record holds both dry logs, both drivers, the logged run's
   log and proof, and a record of the section bytes (parser 24052,
   evaluator 60882) with the commit.

## Planning verification: P2 (2026-12-12)

The record commit 5d0161d (parent 599d5e4) adds nine files and
nothing else. Each blob's sha256 equals the reported one, and the
committed run.log equals the logged run's file. run.log 8dd3edc4...:
1545 lines, 89 as-expected, 0 not, 0 FINDING, STOP 0, exit 0, nine
gate PASS. The nine files hold no home path and no non-ASCII byte.
Planning's privacy scan of 599d5e4..HEAD: 1 commit, 3429 blobs, 0
findings. Planning read value.rs and eval.rs in full and found no
defect in the logic.

| Figure | Value |
| --- | --- |
| `emend-calc` tests on each target (parser, eval, value) | 50 (17, 23, 10) |
| formula texts read, parsed, printed back equal | 262987 |
| the core's budget | 456360 |
| the parser's section bytes, for information | 24052 |
| the evaluator's section bytes, for information | 60882 |

The independent check answered partly, yes and partly. Its points
on the record's wording were answered in the record before the
commit. Its three points on the code's documents are ruled below.
P2 is DONE.

## Planning ruling J: three statements in P2's module documents (2026-12-12)

1. value.rs says texts are lower-cased by Unicode's simple rule.
   The code uses the full mapping. The document changes to say so.
2. eval.rs says the first refusal in evaluation order is returned.
   A chain's range, union or intersection operator is refused
   before its operands are read. The document states that, and a
   test pins it.
3. Two rules the code holds are added to the documents: an error
   text outside the fifteen is `#NAME?`, and a number literal too
   large for a double is `#NUM!`.
4. No logic changes and there is no P2a. The three edits and the
   test go in P3's first code commit, and P3's run counts the
   test.

## Planning ruling K: P3's brief (2026-12-12)

1. The doc commit holds this spec and ROADMAP as planning supplies
   them (rule GN), and nothing else.
2. The code: a mode of `calc-survey` (as its proof mode is), the
   edits of ruling J, and nothing else. The mode reads each
   formula cell the survey's plan puts under `plan.part2`, by the
   survey's own rule, so the two counts cannot drift apart.
3. A precedent's value is its cell's cached value: a number, a
   text, a boolean, an error, or empty when the cell is absent or
   holds no value. A precedent on another sheet of the same
   workbook is read. A precedent in another workbook is refused
   by the caller.
4. The comparison (decision 1): two numbers agree as the same
   double, or as the same 15 significant digits when each is
   printed to 15. A text agrees byte for byte, a boolean and an
   error by value. A computed kind unlike the cached kind is a
   difference of kind.
5. The output prints ids, counts, booleans and keys only. Keys:
   formulas read, evaluated, refused by class, each kind of
   agreement, each kind of difference. For a difference between
   two numbers it also counts the relative gap in fixed bands,
   and the operators the formula holds, by key. These counts are
   how a cause is found. No formula text, value, address or
   sheet name is printed in a log, a record or a report.
6. Formulas read must equal 260730. Another count is a FINDING
   and a stop.
7. A difference does not stop the run. The stop report gives the
   counts by key. Planning rules on each class of difference:
   a fix, with the fix named before the next run, or a limit
   with its count (decision 3). Nothing is run again until a fix
   is named.
8. Size: the consumers of P2's driver are kept. The log prints
   the byte delta of the consumer that links `emend-calc` with
   its evaluator over the consumer that links emend with `refs`
   alone, and the record gives it with the commit. The core's
   budget is printed.
9. Order: the doc commit, the code, ONE dry run, a stop report,
   planning's ruling, and a logged run only on planning's word.

## Planning ruling L: P3's first dry run and its two classes (2026-12-13)

The first dry run (log fccb1013..., driver cfd1f7aa...) ended 116
as expected, 0 not, 0 FINDING, exit 0. Planning read compare.rs in
full, the diffs of book.rs and main.rs, ruling J's edits, and the
log, and counted compare.txt (469fbff5...) itself: 0 lines outside
the allowed form.

| Figure | Value |
| --- | --- |
| formulas read | 260730 |
| evaluated | 260727 |
| agree as the same double | 195826 |
| agree to 15 digits | 64870 |
| agree as text | 13 |
| differ, number against number | 18 |
| refused, an area where one value is needed | 3 |

By workbook id, 260000 of the 260730 formulas are in two workbooks
with the same counts in each (130000 read, 97628 the same double,
32372 to 15 digits, 0 differing). The other 730 are in 18
workbooks, several of them in pairs with equal counts. The record
of P3 states this weight beside its totals.

1. The 3 refused areas are a stated limit of part 2: an area where
   one value is needed (Excel's implicit intersection) is taken up
   with areas in part 3.
2. The 18 differences have a relative gap between 1e-15 and 1e-9,
   no zero and no sign change, and hold a subtraction (14) or a
   division (4). The counts do not yet name the cause. Planning's
   reading is that a precedent's cached value, rounded where it was
   stored, is magnified by cancellation. The evaluator does not
   change.
3. The fix is named and it is in the tool alone: for a difference
   between two numbers the comparison also counts (a) the gap
   against the largest magnitude among the values the formula
   read and its number literals, in the same bands, and (b)
   whether a precedent is itself a formula cell. If the gap
   against the largest operand is under 1e-15 in every case, the
   cause is rounding of an operand and the class is a limit with
   its count.
4. A second dry run follows with that one change, then the stop
   report. The first dry log, driver and compare.txt are kept for
   the record.

## Planning ruling M: P3's second dry run and one more count (2026-12-13)

The second dry run (log 3fff36c2..., driver 367ec7f7..., code
af2a4af in the tool alone) ended 121 as expected, 0 not, 0 FINDING,
exit 0. The totals are those of the first run. Of the 18
differences, 14 read a precedent that is a formula cell; against
the largest operand 2 gaps are under 1e-15, 12 are between 1e-15
and 1e-12, and 4 are between 1e-12 and 1e-9.

1. The test of ruling L 3 is not met, so cancellation of one
   rounding is not shown to be the cause. Planning's reading was
   too narrow and is withdrawn.
2. By workbook id the 18 are: 7 and 7 in a pair of workbooks with
   equal counts, each reading a formula precedent; 3 in one
   workbook and 1 in another, with no formula precedent and a gap
   against the operand in the same band as the gap against the
   result. Those 4 have no cancellation at all. A division or a
   subtraction of stored numbers that differs from the stored
   result in the tenth to twelfth digit points at how the numbers
   were stored, which the evaluator cannot change.
3. One more change in the tool alone, named here, to test that:
   (a) for every compared number, the count of significant digits
   in the stored text of the cached value, in bands (1 to 12, 13
   to 15, 16, 17 or more), by outcome (same double, 15 digits,
   differ);
   (b) for a difference, the same bands for the stored text of
   the numeric precedent with the fewest and with the most digits;
   (c) per workbook, one boolean: whether the package's
   application property names Microsoft Excel. The property's text
   is not printed.
4. A third dry run follows, then the stop report. This is the last
   diagnostic round. If the counts still do not name a cause, the
   class goes to the maintainer as a limit whose cause the counts
   could not determine, with the option of the maintainer looking
   at the cells.

## Planning ruling N: P3's third dry run, the maintainer's decisions and the word (2026-12-13)

The third dry run (log 7e425e99..., driver ad96320b..., code
36c091b in the tool alone) ended 127 as expected, 0 not, 0 FINDING,
exit 0. Planning read the driver as a diff against P2's and counted
compare.txt (b156c3c1...) by the producer key of each workbook:

| Producer stated by the workbook | Workbooks | Read | Same double | 15 digits | Text | Differ | Refused |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Microsoft Excel | 17 | 148 | 132 | 0 | 13 | 0 | 3 |
| another application | 17 | 260492 | 195608 | 64870 | 0 | 14 | 0 |
| none stated | 5 | 90 | 86 | 0 | 0 | 4 | 0 |

The maintainer decided, in the planning session on 2026-12-13:

1. The 14 differences in the two workbooks of another application
   are a stated limit: the producer is not Excel and stores each
   value rounded to 13 to 15 digits. The evaluator does not change.
2. The 4 differences in the two workbooks that state no producer
   are a stated limit whose cause the counts could not determine.
   No cell of them was read by either session.
3. Every comparison of this part and of parts 3 to 5 reports the
   workbooks Excel wrote apart from the rest. A published sentence
   about agreement cites the figure for the workbooks Excel wrote.
   The Excel check of part 6 stays the gate.

Planning adds:

4. The producer is read from the entry Excel names for the
   extended properties. A package that names the part otherwise
   reads as stating none. That choice is accepted and is stated in
   the record.
5. The word: one logged run with the driver unchanged, the
   independent check, the record commit local, STOP. The record
   gives the table above from the logged run's output, the
   per-workbook table by id (ruling L), the two limits with their
   counts, the three refused areas, and the size delta of ruling
   K 8 with the commit.

## Planning verification: P3 (2026-12-13)

The record commit 4bd81d9 (parent 36c091b) adds sixteen files under
records/logs/m11p2-p3/ and nothing else. Each blob's sha256 equals
the reported one; the committed run.log equals the logged run's
file, and compare.txt equals the third dry run's. run.log
eeef4263...: 1903 lines, 127 as-expected, 0 not, 0 FINDING, STOP 0,
exit 0, nine gate PASS. The sixteen files hold no home path and no
non-ASCII byte. Planning's privacy scan of 36c091b..HEAD: 1 commit,
3444 blobs, 0 findings. The record's script gives the table of
ruling N from compare.txt, row for row. The independent check
answered yes, yes and partly; its points on the record's wording
were answered in the record before the commit.

| Figure | Value |
| --- | --- |
| formulas read (`plan.part2`) | 260730 |
| evaluated | 260727 |
| agree | 260709 |
| differ, all in workbooks Excel did not write | 18 |
| refused, an area where one value is needed | 3 |
| in workbooks Excel wrote: read, agree, differ, refused | 148, 145, 0, 3 |
| `emend-calc` with its evaluator over emend with `refs` alone | 84934 |
| the core's budget | 456360 |

P3 is DONE, with two stated limits (ruling N 1 and 2) and the three
refused areas left to part 3.

## Planning ruling O: four notes on the comparison tool (2026-12-13)

1. A cached zero counts 0 digits and falls in the band `1_to_12`.
   Accepted as documented.
2. The producer is found by the literal text `Application>`, so an
   element written with an attribute reads as stating none. No
   workbook of this run is known to be affected. The match is made
   exact in the tool's first change of part 3, and the producer
   counts are compared with this run's then.
3. Two sheets whose names are equal in lower case: the first is
   kept. Accepted; Excel refuses such a pair.
4. The driver's header names rulings J and K alone. The record
   stands.

## Planning ruling P: the close-out's brief (2026-12-13)

1. The doc commit holds this spec and ROADMAP as planning supplies
   them (rule GN), and nothing else.
2. A text commit follows it, the last of the range. It replaces
   the two `refs` figures, 6740 and 58332, with 7236 and 58780 in
   the README's feature table and in `docs/measurements.md`, where
   the subtraction shown becomes 996812 - 989576. Each row cites
   `records/size-m11p2-p1a-2026-12-12-9cda41d.md` by a new numbered
   note in the file's own form. In the CHANGELOG the unreleased
   sentence that gives 6740 loses the figure, and the `refs` bullet
   under Fixed gains the two new figures with the record. No other
   sentence changes. `emend-calc` is unpublished and no published
   text speaks of it.
3. The push carries sixteen commits to main and no tag: 73c9552,
   6cb7230, de52e66, 9c084c6, 9cda41d, ca350c8, ca8e1a1, 599d5e4,
   5d0161d, 64a76ff, 657d88a, af2a4af, 36c091b, 4bd81d9, the doc
   commit and the text commit.
4. The driver is `specs/0061`'s close-out driver with its
   constants and range texts changed, the clock-offset step kept.
   It also checks the text commit: the three files alone, the old
   figures gone from the two rows, the new ones present, and the
   record named.
5. Order: the doc commit, the text commit, ONE pre dry run, a stop
   report, planning's reading of the text commit's diff and the
   driver, planning's word, the logged pre, the maintainer's typed
   authorisation in the implementing session, the push, the post,
   the independent check, the record commit local, STOP.

## Planning ruling Q: the close-out's pre dry run and one more sentence (2026-12-13)

Planning read: the doc commit 2a4cbf5 (its two blobs equal the
briefed hashes); the text commit a4e0d7f (three files, 8 lines
added and 4 removed, as ruling P 2 states); the range, sixteen
commits in the briefed order; origin by its own `ls-remote` (main
0228977, the four tags); the driver 88d470f2... as a diff against
`specs/0061`'s; the dry log 4f01539a... (1515 lines; 173
as-expected, 0 not, 0 FINDING, exit 0, privacy 16 commits, 3473
blobs, 0 findings, 0 home paths, ASCII alone).

1. Planning's brief missed a sentence. `docs/measurements.md`,
   under "Size", says one run measured every size probe at one
   commit and that every cost below is that run's. With the `refs`
   row now from a later record, that sentence is no longer true.
2. One more text commit amends it and nothing else: every cost is
   that run's except the `refs` row, which was measured again
   after the lexer's fix and cites its own record.
3. The released 0.2.0 entry of the CHANGELOG keeps 58332. It
   states what 0.2.0 measured.
4. The range becomes seventeen commits. The driver changes for
   that commit alone, a second pre dry run follows, then the stop
   report. The first dry log and driver are kept for the record.

## Planning ruling R: the second pre dry run and the word (2026-12-13)

Planning read: the commit 3c6dc15 (parent a4e0d7f;
`docs/measurements.md` alone, 4 lines added and 3 removed; the
paragraph now excepts the `refs` row and limits the 128-byte
sentence to that run's costs); the range, seventeen commits; origin
by its own `ls-remote` (main 0228977); the driver 07baae77... as a
diff against the first; the dry log 84c8184d... (1605 lines; 188
as-expected, 0 not, 0 FINDING, exit 0, privacy 17 commits, 3474
blobs, 0 findings, 0 home paths, ASCII alone).

1. The word: the logged pre with the driver unchanged. Planning's
   word for the push of main (seventeen commits, no tag) is given
   on a logged pre that ends as the second dry run did.
2. The push itself needs the maintainer's typed authorisation in
   the implementing session. This ruling is not that
   authorisation.

## Planning verification: the close-out (2026-12-13)

The implementing session reported that the maintainer typed the
authorisation there after the logged pre. Planning read the
primaries.

- Origin by planning's own `ls-remote`: main at 3c6dc15cb7da, the
  four tags v0.1.0 to v0.2.0 unchanged, no new tag.
- The record commit 09fc4d8 (parent 3c6dc15) adds nine files under
  records/logs/m11p2-close/ and nothing else. Each blob's sha256
  equals the reported one.
- pre.log a2d0550c...: 1605 lines, 188 as-expected, 0 not, 0
  FINDING, exit 0, privacy 17 commits, 3474 blobs, 0 findings.
- push-output.txt 6b07ddaf...: the pre-push privacy scan passes
  and one line moves main from 0228977 to 3c6dc15.
- post.log b13c33c3...: 1393 lines, 160 as-expected, 0 not, 0
  FINDING, exit 0. Three clock samples (GitHub 50.0, 49.7 and 50.4
  s ahead) come before the workflow runs are read. ci run
  49053520799 and msrv run 49053520786 ended in success. Planning's
  own `gh run list` for the pushed head shows the same two runs.
- The nine files hold no home path and no non-ASCII byte. The
  commit message is ASCII and ends with the Co-Authored-By line
  alone. Planning's privacy scan of 3c6dc15..HEAD: 1 commit, 3453
  blobs, 0 findings.

The independent check answered yes, yes and partly, with no privacy
concern. Its one point on a published text is ruled below.

Part 2 is DONE and PUSHED. Next is part 3, functions, first set.

## Planning ruling S: the CHANGELOG's sentence about one run (2026-12-13)

The unreleased bullet of `specs/0060` still says the feature costs
are one run's and that the largest difference from an earlier
reading is 128 bytes. The `refs` row no longer fits either
sentence. The bullet under Fixed, three paragraphs below it, gives
the new `refs` figures and their record, so the reader is not left
with a wrong figure.

1. The bullet gains one sentence that points at the `refs` bullet
   under Fixed. It goes with part 3's first text or doc change,
   before any release reads the CHANGELOG.
2. The README has no such sentence; planning read the lines above
   its table.
