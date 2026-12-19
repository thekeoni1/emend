# 0071: the Excel check, the documents and the release of 0.4.0

Status: written 2026-12-19 by planning under Milestone 12's
decisions (the maintainer, 2026-12-17). Milestone 12, part 4.
Follows `specs/0070-calc-functions-fifth-set.md`. Working spec;
rulings are appended below.

## Goal

Release 0.4.0: `emend-calc` evaluates 141 functions, the 52 of
0.3.0 and the 89 the maintainer approved by name. Desktop Excel
checks the 89 before the publish (Milestone 12, decision 3).
The check covers every case of the three cases files and so
every named choice parts 1 to 3 tagged. The documents say what
is calculated, what is refused and what was measured.

## Facts at drafting (HEAD 6f23cdd)

- origin `main` is 6f23cdd. Tags v0.1.0 to v0.3.0; v0.3.0 is on
  abe0c19. Both manifests read 0.3.0.
- `emend-calc` holds 141 functions and 21 refusal classes. The
  core's budget is 456344 under the ceiling 458752, unchanged
  since 0.3.0.
- The size of `emend-calc` over `emend` with `refs` is 329936
  without `recalculate` and 478428 with it, at 17b35c5
  (`records/logs/m12p3-p3`).
- The cases files `tools/calc-survey/cases/0068.txt`,
  `0069.txt` and `0070.txt` hold 387, 281 and 136 case lines,
  804 in all, six of them controls. Each was compared with the
  pinned LibreOffice image; every difference and refusal there
  carries a tag, a named choice or a cause in LibreOffice.
- No corpus workbook calls one of the 89, so the corpus proves
  none of them.
- Four choices have no case: three of `specs/0069` (its ruling
  J 2) and a defined name in an array place of a database
  function (`specs/0070` ruling I 2).
- The crate's `lib.rs` and README, the README, `CHANGELOG.md`,
  `docs/calculation.md` and `docs/measurements.md` still say
  52 functions.
- No Excel on the development machine. The opener
  `scripts/excel-check-open.ps1`, the comparison
  `scripts/excel-check-compare.py` and the template
  `records/excel-check-template.md` stand from Milestone 11.

## Decisions this part rests on

No new decision is asked at drafting. The part rests on:

1. Milestone 12, decision 3: a generated, fictional set the
   maintainer opens in desktop Excel once. No corpus workbook
   goes to the Excel machine.
2. `specs/0066`, decision 3, carried as the proof is "as for
   0.3.0": a value Excel gives that `emend-calc` does not is
   fixed in `emend-calc` to follow Excel, and the changed cases
   are checked again. The maintainer is asked only when
   planning would document a difference as a limit, or when a
   fix reaches outside `emend-calc`.
3. The release date and the publication are the maintainer's
   and are asked when P4 needs them.

## The tool and the set (P1)

The carried points first, in the cases tool alone, before it
reads a value of Excel's (`specs/0068` ruling J 2):

- a stale cell is counted apart from agree and differ;
- the two sides are matched by case id and not by row alone;
- a value the tool does not report is counted apart from a
  refusal;
- the test's function check reads the call's name whole;
- a place marker inside a text literal is left alone.

Then the set:

- One workbook for each cases file, written by the tool as the
  reference runs wrote them. `0070.txt` gains one case first, a
  logical given to `IRR` (`specs/0070`, the P3 verification).
- A cases mode that reads Excel's values. Excel opens each
  workbook, calculates it in full and the opener writes each
  case cell's value to a results file; nothing is saved on the
  Excel machine. The tool compares `emend-calc`'s value with
  Excel's by the rule of 15 digits the reference runs used, and
  prints agree, differ and refused, each split by tag.
- A number is written so that it reads back as the same
  double. An error is written by its name, a text in full, a
  boolean as such, an empty cell as empty.
- A case that reads today's date or the time is given both
  through the case, as the reference runs gave them. The design
  note lists each such case and says how its answer is kept
  free of the day of the check, or names it for the checklist.
- The four choices with no case go on a checklist of what only
  the eye can see, each with the steps and one line to fill,
  or stay named limits. The design note proposes which.
- The opener gains what it needs by a numbered change.

The stage is `<corpus>/work/excel-check-m12-<utc-date>/` with
its zip beside it. The zip's byte count and sha256 are printed.
The scripts cannot be run here. A dry run stands Excel's
results in with a results file made from `emend-calc`'s own
values and with one planted difference, so the route and the
controls are exercised. The by-hand fallback of the template
stands for a step a script fails; such a failure is recorded
and is no finding against emend.

## The maintainer's check and the record (P2)

As `specs/0066`, "The maintainer's check and the record (P3)".
The zip is carried, Excel closed, the opener run, the checklist
filled, and the results files and the machine section brought
back under the stage. Planning gives the steps as commands when
the stage is ready. Planning assembles
`records/excel-check-m12-<utc-date>.md`; the implementing
session writes it byte for byte and commits it with the logs.

## What Excel decides (P3)

Planning reads every case with both values and rules, case by
case:

- A named choice Excel confirms keeps its rule; its tag is
  recorded as confirmed.
- A named choice Excel decides the other way is changed in
  `emend-calc` to follow Excel, with a test, under decision 2.
- A refusal where Excel gives a value stays a refusal unless
  planning rules the method widens (`specs/0070` rulings D 3
  and J 6: the long flows of `IRR` and `RATE`, and their last
  digits at an exact root). A refusal that stays is a limit the
  documents state.
- A difference no tag covers is a finding: fixed, or put to the
  maintainer as a limit.
- Of note from the reference runs (`specs/0070` ruling J 7):
  `DCOUNT` with no field over whole columns and past the rows
  in use; a criteria header that is no field; a bare text
  condition as a prefix.

Each fix is a commit with its test, then one run of the gate,
the tests on both targets, the counts over the 39 and the
LibreOffice reference run of the changed file. The changed
cases go back to Excel in one second round, as a small set. The
record states what Excel showed in each round.

After P3 a function of the 89 whose cases all agree with Excel
is proved by the Excel record. The documents say so, and name
each function that keeps a limit.

## The documents, the comparison and the manifests (P4)

- `docs/calculation.md`: the 141 by group, the refusal classes
  with the two new ones, the limits P3 leaves, `NOW` by the
  caller's date and time, and the proof of the 89 by the Excel
  record.
- `README.md`, the crate's README and `lib.rs`: the count and
  what proves it. `docs/measurements.md`: the two sizes with
  their commit and record.
- The comparison with `ironcalc` is rerun by
  `tools/ironcalc-compare` at the release's code, and the
  figures the README and `docs/measurements.md` cite are
  replaced with the new record's.
- `CHANGELOG.md`: a 0.4.0 section with the date the maintainer
  gives. Both manifests read 0.4.0.
- Every sentence about what is computed, about size or about
  the comparison cites a record in the repository. No sentence
  names a function as proved that P3 left with an open
  difference.

## Close-out push

One push of `main` and the tag `v0.4.0`, after the doc commit
that holds the last ruling. Planning's word names the tip and
is given by message. The push needs the maintainer's
authorisation typed in the implementing session.

## The publication and its verification (P5)

As `specs/0066` P5. The maintainer publishes `emend` and then
`emend-calc` 0.4.0. No session holds a registry token. The
implementing session reads both crate files back from the
registry and compares them with the packaged files of the
tagged commit; the record is committed.

## Acceptance

- P1: the tool's five points each have a test; the three
  workbooks' sha256 are printed; the dry run's controls pass;
  the gate passes on both targets; the core's budget is
  unchanged.
- P3: no case differs from Excel without a ruling; each change
  has a test; the record holds both rounds.
- P4: each document sentence cites a record; the gate passes.
- P5: the published files equal the tagged commit's.

## How each phase runs

As `specs/0070`: a doc commit (rule GN), a design note, the
code, ONE dry run, a stop report, planning's reading, planning's
word, one logged run, the independent check, the record commit
local, STOP. A failed dry run needs a named fix before another.
A word given by message is handed to the independent check as a
file. A message check runs in its own command before a commit.
A record commit's message lists each file's sha256. A ruling's
items in a message are the spec's, sentence for sentence.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the tool's carried points; the set, the opener, the stage | not started |
| P2 | the maintainer's check; the record | not started |
| P3 | what Excel decides; fixes; the second round | not started |
| P4 | the documents, the `ironcalc` rerun, the manifests | not started |
| Close | the close-out push with the tag `v0.4.0` | not started |
| P5 | the publication and its verification | not started |

## Out of scope

- A function outside the 141.
- A change to the core, or to its budget.
- The announcement, which is the maintainer's.

## Planning ruling A: P1's design note and the word to code (2026-12-19)

Read: the doc commit 7c9b5fd (three files, each hash equal to
planning's) and P1's design note whole (380 lines, sha256
797ac343...).

1. The five carried points as the note's section 1 has them,
   each with its test, and the shared core keyed by case id:
   accepted. The comparison is whole only when stale, not read,
   mismatched, not reported and missing are all 0.
2. The three tool modes of section 2: accepted. The rule for
   Excel is the rule of 15 digits that the Excel check of 0.3.0
   used, without LibreOffice's two-step rounding; a difference
   the two-step rule would pass is listed and gates nothing.
   The implicit and array listings: accepted, gating nothing.
3. The opener's change 3 is accepted with one point added. The
   five modes it has must not change. The functions lifted for
   the new mode keep their text, and the driver shows it: each
   lifted function's body at the code commit is equal to its
   body at 7c9b5fd. The script cannot be parsed here, so the
   stage's README asks the maintainer to send back any message
   the script prints before Excel starts.
4. Section 3: accepted. The first five `NOW` cases hold on any
   day; a run that crosses midnight is shown by the two times
   the machine file gains. The sixth stays refused, and Excel's
   number on its line is the one value that depends on the day.
   A difference in a case that reads a text as a date or a
   time, on a machine whose culture is not en-US, is reported
   with the culture for planning to rule on.
5. Section 4: accepted. The text that begins with U+0000 stays
   a named limit. The other three go on the checklist with the
   note's steps. Planning worked two of the three values from
   the steps: the table's data sum to 10, and the database
   case gives 4 under the prefix rule. Each value is fixed by a
   test before the stage is made.
6. Section 5: accepted. The case of a logical given to `IRR`
   joins the third file under the tag `E5-irr-text`. Planning
   read the names the three files call against `emend-calc`'s
   list: each is a function Excel has had since before 2010,
   so no formula needs a prefix.
7. A risk named, not a condition: the three workbooks have been
   opened by LibreOffice alone. If Excel shows a repair prompt
   for one, the opener's retry records it and the round is a
   finding about the cases writer, fixed before a second round.
8. Section 6, the dry run, and section 7, the two commits:
   accepted. The word to code: the two commits, the driver,
   ONE dry run and the stop report with the dry run's figures,
   the staged files' sha256 and the zip's bytes and sha256. No
   logged run before planning's word. The zip does not go to
   the maintainer before the logged run and its record.

## Planning ruling B: P1's dry run, two driver fixes, the parser (2026-12-19)

Read: the doc commit 39e8464 (hash equal to planning's), the
cases tool's commit 6a11143 (the cases module's changes read
whole), the opener's commit 41b23f4 (every added line read),
the driver (sha256 74f60690...) and dry run 1's log (3814
lines, sha256 9274a876...): 182 checks as expected, 3 not, 0
FINDING, exit 1, 0 home paths. Planning also read the staged
README, checklist and manifest.

1. The three checks not as expected are the driver's: the
   cases module's test count written as 24 where the module
   has 27, on both targets, and the third file's figures check,
   which read a positional parameter that its inner shell does
   not have. The figures themselves are in the log and are as
   expected. No code is at fault.
2. The fix, named: the driver alone, the count 27 and the
   third file's four figures passed as named variables. Then
   ONE more dry run at 41b23f4.
3. The table's name in the checklist is `Tbl`, since a name
   that reads as a cell reference is refused by the core and
   by Excel: accepted. The zip made by Python's standard
   library, listed back: accepted.
4. The parser. Ruling A 3 said the opener cannot be parsed
   here; the Windows PowerShell of the host is reachable. The
   driver may parse the opener with it, under these limits:
   the parser alone (the language's own parse of the script's
   text, given on standard input), no profile, not
   interactive, nothing of the script executed, Excel not
   started, no file written on the Windows side. The check
   prints the count of parse errors and each error's line and
   message. Its output is masked like every other line before
   it reaches a log, and no Windows path or account name goes
   into a committed file. A parse error is a stop with a named
   fix. If the parser cannot be run this way, the driver says
   so, the check is recorded as not run, and the README's
   request for the script's messages stands.
5. The staged README and checklist read as they should; they
   keep the request of ruling A 3 either way.
6. After dry run 2: the stop report with its figures, the
   staged files' sha256 and the zip's. No logged run before
   planning's word.
