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
| P1 | the tool's carried points; the set, the opener, the stage | DONE 2026-12-19 (code 6a11143 and 41b23f4, record 1bcc254 local; the zip 50010 bytes, sha256 892627b2...; rulings A to C) |
| P2 | the maintainer's check; the record | round 1 back 2026-12-22: 387 of 805 read, two workbooks refused (ruling F); round 2 staged 2026-12-22 (code 8816ac6 to 6c477ab, record adaa354 local; 462 cases; the zip 39504 bytes, sha256 baa4b1a1...; rulings G to I); round 2 back 2026-12-23, all 462 read (ruling J); round 3 back 2026-12-24, all 72 read (ruling N); the Excel record committed 2026-12-24 (2069750 local, four checks; rulings R to U); DONE |
| P3 | what Excel decides; fixes; the second round | round 1's eight fixed and confirmed (ruling G); round 2 ruled 2026-12-23 (ruling K: 14 changes, probes, limits); round 3's design note read, word to code 2026-12-23 (ruling L); dry run verified at a9c0158, word for the logged run (ruling M); round 3 staged 2026-12-23 (code 59ae5a8 to 2bc2757, record 3eacd82 local; 72 cases; the zip 19479 bytes, sha256 ea248881...); round 3 back 2026-12-24, all 72 read (ruling N); round 3 ruled 2026-12-24 (ruling O: 7 changes, no further Excel round), word to code; dry run verified at db93d17, a comments commit and dry run 2 with the LibreOffice lanes asked (ruling P); dry run 2 verified at 293dbfe, word for the logged run (ruling Q); DONE 2026-12-24 (code 6d43e2c to 293dbfe, record a68d5d1 local) |
| P4 | the documents, the `ironcalc` rerun, the manifests | DONE 2026-12-25 (rulings V to Z; documents e5e4476 to 35125dd; the logged run at 2847df8 256 and 0; record fc5bfef local; 0.4.0 dated 2026-12-26) |
| Close | the close-out push with the tag `v0.4.0` | DONE and PUSHED 2026-12-26 (rulings AA to AC; main and the tag `v0.4.0` at c819ec8; pre 491 and 0, post 465 and 0; `ci` and `msrv` success; record 6928fe0 local) |
| P5 | the publication and its verification | DONE 2026-12-26 (rulings AD to AF; `emend` and `emend-calc` 0.4.0 published by the maintainer, read back equal to the tag; record b25a335 local) |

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

## Planning ruling C: P1's dry run 2 and the word (2026-12-19)

Given by message before the logged run, from a draft outside the
tree, and written here after it.

1. Read from primaries at 58b7fcf (parent 41b23f4, 6 ahead of origin
   6f23cdd, tree clean): the doc commit (the spec alone, hash equal
   to planning's), the driver (sha256 5392049e...) with its
   difference from dry run 1's read whole, and dry run 2's log
   (sha256 ee25ff57..., 3834 lines, 187 as expected, 0 not, 0
   FINDING, exit 0, 0 home paths). The staged files are byte-equal
   to dry run 1's.
2. The driver's two changes beyond ruling B 2, the chain gaining the
   doc commit and the parser stated as not run: accepted.
3. The parser stays not run. Ruling B 4's limit of no file written
   on the Windows side stands, and the implementing session was
   right not to start PowerShell to see. The README's request for
   the script's messages stands.
4. The word: ONE logged run with dry run 2's driver, a byte copy
   under the logged run's name, in mode run, the stage and its zip
   made under the corpus's work directory. No code change. Then the
   independent check (given this word as a file, the spec, the diff
   7c9b5fd..58b7fcf less the doc commits, the draft README and the
   logs), then the record commit under records/logs/m12p4-p1, each
   file's sha256 in its message, the privacy scan over the record's
   files before the commit. The record holds the staged README,
   checklist and manifest and the sha256 of each staged file and of
   the zip, with its byte count; it does not hold the three
   workbooks or the zip. Local only. Then stop and report the zip's
   path as `<corpus>`-relative, its bytes and its sha256.
5. The zip does not go to the maintainer from the implementing
   session. Planning gives the maintainer the steps after reading
   the record.

## Planning verification: P1 (2026-12-19)

Read from primaries at 1bcc254 (parent 58b7fcf, 7 ahead of
origin 6f23cdd, tree clean, nothing pushed).

- The record holds 12 files under records/logs/m12p4-p1; each
  file's sha256, computed by planning, is in the commit's
  message. run.log is byte-equal to the run directory's.
- The logged run: sha256 74ccd57f..., 3834 lines, 187 as
  expected, 0 not, 0 FINDING, exit 0, ended 04:00:09Z, 0 home
  paths. Its figures are dry run 2's.
- The record's files hold no home, scratch or mount path, and
  their one address is the trailer's. One line of each run log
  and of the check is outside ASCII, a fictional character
  LibreOffice gave for a case; the README states it. The
  commit message is ASCII with no session line. The stash list
  is empty.
- The zip under the corpus's work directory: 50010 bytes,
  sha256 892627b2..., computed by planning. It lists the
  README, the checklist, the opener, the manifest and the three
  workbooks, and each staged file's sha256 is the record's.
  The record holds no workbook and no zip. The manifest is in
  the record under a text name, since the repository ignores
  its own extension; the bytes are equal.
- The independent check answers YES, YES and PARTLY. Its points
  on the README were fixed before the commit. It notes that the
  checklist cites `specs/0070` ruling G 4 for the defined name
  where this spec cites I 2: G 4 (b) is the rule and I 2 the
  limit, and both stand.

## P2: the maintainer's steps (planning, 2026-12-19)

1. Copy the zip beside the stage to the Excel machine and
   unpack it. Close Excel.
2. In the unpacked folder run the opener in the mode
   `cases12`, as the folder's README shows. Excel opens the
   three workbooks in turn, calculates each and closes it
   without saving.
3. If the script prints a message before Excel starts, copy it
   whole into the checklist. The script could not be parsed
   before it left the development machine.
4. Answer any prompt, and note it on the checklist with the
   file's name. Fill each line of the checklist, the three
   by-hand cases included, and save it under the name the
   README gives.
5. Bring back, into the stage's folder: the results file, the
   machine file and the filled checklist. Nothing else leaves
   the Excel machine, and nothing is saved there.

Planning then briefs the implementing session: the comparison,
the record, and what Excel decides (P3).

## Planning ruling D: two counts, and P4's note begun early (2026-12-19)

The maintainer asked on 2026-12-19 for the documents of P4 to be
drafted while the Excel run is awaited.

1. Two counts above are wrong by one. Ruling C 1 says 58b7fcf is
   6 ahead of origin 6f23cdd: `git rev-list --count` gives 5. The
   verification of P1 says 1bcc254 is 7 ahead: it gives 6. The
   tip 72d8797 is 7 ahead. Nothing else in either text changes.
2. The implementing session writes P4's design note now, outside
   the tree, under the build cache's directory for P4. It is a
   note only: no file of the repository changes, no cargo and no
   container runs, and nothing under the Excel stage is read.
3. The note holds, as text ready to place:
   (a) `docs/calculation.md`: the section on the functions with
       the 141 by group, the 21 refusal classes with the two new
       ones, and `NOW` by the caller's date and time;
   (b) the sentences of `README.md`, of the crate's README and
       of `lib.rs` that say 52, each with its replacement;
   (c) the rows of `docs/measurements.md` for the two sizes;
   (d) the 0.4.0 section of `CHANGELOG.md`, its date left open.
4. Each sentence of the note about what is computed or about
   size names the committed record it rests on, by path. A
   figure with no record yet is written as OPEN, with what will
   supply it. OPEN at least: the proof of the 89 by the Excel
   record, each limit P3 leaves, the release's sizes if P3
   changes code, the figures of the `ironcalc` rerun, and the
   date.
5. The note lists every other place in the repository that
   states the count of functions or of refusal classes, found
   by search, so that P4 changes them all.
6. The prose follows the documents' present style: plain, no
   U+2014, no sentence of praise.
7. Then stop and report the note's sha256 and line count. P4
   itself starts only after P3, by a later ruling; planning
   reads the note before then and P3's results may change it.

## Planning ruling E: P4's note read (2026-12-19)

Read whole at 7f0ab24 (parent 72d8797, 8 ahead of origin
6f23cdd, tree clean): the doc commit holds the spec alone with
planning's hash; the note is 511 lines, sha256 2aeb8a9e..., with
no home or scratch path. Planning's counts over it: 141 rows in
ten groups, 52 marked 0.3.0 (24 by the corpus) and 89 marked
0.4.0. The four sizes it gives are the ones the measurements page
and the record of `specs/0070` P3 print.

1. Ruling D 3 (a) and the section on P4 say "the two new"
   classes. That is wrong: 0.3.0 had 17 classes and the code has
   21, so four are new, as the note states them. The note's
   reading stands.
2. The note's text for the formulas every edit feeds is
   accepted. `NOW` and `INDIRECT` are in the code's list beside
   `OFFSET` and `TODAY`, and tests of the recalculation assert
   both. The page cites for it the record of `specs/0069` P4,
   whose gate ran those tests.
3. The comparison script's sentence changes in P4, before the
   rerun: 141 functions, 52 of them the ones the test corpus
   uses. The crate manifest's description changes to 141.
4. The survey's function `calls` reads the crate's list, which
   holds 141. Its comment and the three test comments that say
   "the 52" for that list are stale; P4 changes those four
   comments to name the crate's list. The survey's other uses
   of 52 name the corpus's set and stay.
5. The install lines that read 0.3 change to 0.4 in P4, in
   every file the note lists.
6. The parameter keeps its name `today` on the page. The
   present "Unreleased" section of the changelog moves under
   0.4.0. The grouping of the tables is accepted.
7. No independent check for the draft. P4's own run has one.
8. Nothing more now. The note waits for P3; its OPEN marks are
   filled from the Excel record and the release's run.

## Planning ruling F: round 1 back, two formulas Excel refuses (2026-12-22)

The maintainer ran the opener on 2026-12-22 and brought three
files back under the stage. Planning read them whole.

| File | Bytes | sha256 |
|---|---|---|
| results-cases12.txt | 104708 | 79c6f4fe22649490d2fc5749e3666d774b87141b697ccd1bb8e7ba79a515b5df |
| machine-cases12.txt | 271 | b9a885fc31600b3687645c5e2cdb24175e15d7a0431462d4b658b2f937b82d69 |
| checklist-filled.txt | 1344 | c2ea12c1c627e46810e9337762e36f5bc75fb6af77a912fa40df1b03351bbdf4 |

The machine file: Excel 16.0 build 17932, culture en-US,
iteration False, started 17:57:15Z, ended 17:57:27Z. The
checklist: no message before Excel started, no prompt, no
question.

1. The results file holds 805 lines. The 387 of the workbook of
   `0068.txt` were read, each with its id and no message. The
   281 of `0069.txt` and the 137 of `0070.txt` carry
   `open-error`: the workbook did not open, and the retry with
   repair did not either.
2. The maintainer then opened both by hand. Excel repaired
   each with "Removed Records: Formula from
   /xl/worksheets/sheet1.xml part". One cell lost its formula
   in each: `rept-7` in the first, `dsum-11` in the second.
3. `rept-7` holds the constant `1E308`. Excel holds no constant
   in a formula above 9.99999999999999E+307. The case's
   constant becomes `9E307` in `0069.txt`. The case asks the
   same thing as before.
4. `dsum-11` gives `DSUM` a number where the database goes.
   Excel holds no such formula, so Excel has no answer for the
   case. The case stays in the cases file and in the reference
   run, and is left out of the workbook written for Excel. The
   comparison counts it apart, as not sent. The design note
   says how, with the least code.
5. Neither is a finding against `emend-calc`: it computes a
   formula Excel would not store. The opener's failure is none
   either. Its repair retry did not open what Excel repaired by
   hand; the design note says why if the script shows it, and
   proposes a change only if one is plain.
6. First, with no code change: the comparison is run once over
   the round's results file, outside the tree. It prints agree,
   differ and refused by tag for the 387, and the 418 apart.
   Planning rules on the 387 from that output (P3).
7. Then the second stage: the corrected workbooks of
   `0069.txt` and `0070.txt` whole, as
   `<corpus>/work/excel-check-m12-<utc-date>-r2/` with its zip.
   The phase runs as every phase: note, code, ONE dry run, stop
   report, word, logged run, check, record. The changed cases
   file has its LibreOffice reference run in the logged run.
8. Cases of `0068.txt` that P3 changes go to Excel in a later
   round with the changed cases of the other two files.
9. By hand: the defined name gave 4, as `emend-calc` (I 2). The
   cycle gave 99 and 100 with no warning, which is what Excel
   shows with iteration on, and the table gave 12 where its
   four numbers sum to 10. The maintainer rechecks both;
   neither is ruled on yet.

## Planning ruling G: the 387 of round 1, eight differences (2026-12-22)

Read at 698839a (parent a4ae8e5, 10 ahead of origin 6f23cdd,
tree clean): the doc commit holds the spec and the roadmap with
planning's hashes. The comparison's output is 579 lines, sha256
f62dd7d9..., with no home path. Over the workbook of `0068.txt`:
387 written, 387 read, controls 2 of 2, agree 377, differ 8,
refused 0, stale 0. Planning read the eight case lines and
Excel's eight values in the results file.

| Case | Formula | emend-calc | Excel |
|---|---|---|---|
| n-8 | `N` of an area holding 3 and 4 | #VALUE! | 3 |
| small-6 | `SMALL` of 5, 3, 9 with k 1.9 | 5 | 3 |
| product-3 | `PRODUCT(2,,3)` | 0 | 6 |
| int-8 | `INT(3-2^-51)` | 2 | 3 |
| int-9 | `INT` of a cell holding 2.9999999999999996 | 2 | 3 |
| floor-13 | `FLOOR(0,0)` | #DIV/0! | 0 |
| mround-2 | `MROUND` of a cell holding TRUE, by 2 | 2 | #VALUE! |
| mround-15 | `MROUND(6.05,0.1)` | 6.1 | 6 |

Each is changed to follow Excel, under decision 2. None is put
to the maintainer: no limit is proposed and no fix lies outside
`emend-calc`.

1. `N` of an area gives `N` of its first cell.
2. `SMALL` drops the fraction of k. The note says whether
   `LARGE` shares the code and what it does today; `LARGE` is
   not changed without a case Excel has answered.
3. `PRODUCT` passes over a missing argument.
4. `INT` reads its number as `CEILING` and `FLOOR` read their
   quotient, by its decimal of 15 digits, so a number one step
   under 3 gives 3. `TRUNC` keeps its rule: its case of the same
   tag agrees with Excel. This is fixed to the two cases; round
   2 asks where the boundary is.
5. `FLOOR(0,0)` gives 0. A number other than 0 by 0 keeps its
   error.
6. `MROUND` gives #VALUE! for a logical in a cell. The note
   lists which other functions of the 89 have a case with a
   logical and how each agreed.
7. `MROUND` rounds the plain quotient of the two doubles, half
   away from 0, with no decimal of 15 digits: 6.05 by 0.1 is
   60.49999999999999 and gives 6, and 7.05 by 0.1 is 70.5 and
   gives 7.1, as Excel showed for both cases of the tag.
8. Each change has a test and the comment that states the old
   rule is rewritten. The 377 that agree are not ruled on one
   by one: each tagged choice among them is confirmed by Excel,
   and P3's record lists the tags.
9. Round 2 asks Excel more, as new cases in `0068.txt`: `INT`
   at one, two, four and eight steps under an integer, one
   step over, a negative, and a second size of number; `SMALL`
   with k 1.1, 2.5 and 0.9; `N` of an area whose first cell is
   a text; `PRODUCT(2,)`; `FLOOR(5,0)`; `MROUND` with a literal
   logical and with a logical as the multiple; three more
   binary halves for `MROUND`, one negative. The note gives each
   line with `emend-calc`'s value after the change.
10. The finding of the round: the comparison counts a line
    with `open-error` as mismatched and prints no message,
    since the id is checked before the kind. It is fixed in
    round 2's code, with a test: such a line is `not_read` and
    its message is printed.
11. Ruling F 7 and 8 change: round 2 is one stage. It holds
    the workbooks of `0069.txt` and `0070.txt` whole and one
    workbook of the changed and new cases of `0068.txt`, the
    eight above included. Its logged run repeats the LibreOffice
    reference run of each changed cases file, the gate, the
    tests on both targets and the counts over the 39.

## Planning ruling H: round 2's design note and the word to code (2026-12-22)

Read whole at 8d2a1fc (parent 698839a, 11 ahead of origin
6f23cdd, tree clean): the doc commit holds the spec alone with
planning's hash; the note is 403 lines, sha256 f55a8966..., ASCII,
with no home path. Planning worked the boundary under 3 itself:
eleven steps under 3 read as 3 at 15 digits and twelve do not.

1. ASK 1, `INT`: the note's rule stands in place of G 4's
   words. When the decimal of 15 digits of the number is the
   next whole number up, `INT` gives that whole number;
   otherwise it gives the floor of the double, as before.
2. ASK 2: the four lines beyond G 9 are accepted (sixteen steps
   under 3, 2^53 - 1, the true half, k 3.5 of three numbers),
   and so is the new tag for mround-2.
3. ASK 3: the four lines for `WEEKNUM` and `YEARFRAC` with a
   logical in a cell are accepted in `0069.txt`, under the
   note's new tag. No code changes for them in this round.
4. ASK 4: a logical written in the formula keeps today's value
   for `MROUND` until Excel has answered the case that asks.
5. One addition. `STDEV`, `STDEVP`, `VAR`, `VARP`, `MEDIAN`,
   `MODE`, `AVERAGEA`, `MAXA` and `MINA` take a missing argument
   as 0 and no case asks Excel. `0068.txt` gains one line for
   each, chosen so that the two readings give different values,
   and each goes in round 2's workbook. No code changes for
   them in this round. The stop report gives the nine lines
   with both values.
6. The rest of the note is accepted as written: the seven
   changes with their tests and comments, `LARGE` left as
   Excel confirmed it in Milestone 11, the header line that
   names the case not sent, the fix for lines with no id, the
   opener unchanged, the stage, the checklist with the two
   rechecks, the driver's nine steps and the nine commits.
7. This is the word to code. Then ONE dry run and the stop
   report. The report gives the counts of cases the note could
   not know: the lines of each file, the stage's total, and
   LibreOffice's value for each new line.

## Planning ruling I: round 2's dry run and the word (2026-12-22)

Read from primaries at efebb7f (21 ahead of origin 6f23cdd,
tree clean): the doc commit 11b343b holds the spec with
planning's hash, and nine commits follow it, each message ASCII
with the trailer alone. The stop report is 184 lines, sha256
911203b7...; the dry run's log is 3660 lines, sha256 3e288b1c...,
with 210 as expected, 0 not, 0 FINDING, exit 0 and no home path.
Planning read the code's changed lines and every changed case
line.

- Tests on both targets: `emend-calc` 345, the survey 147, the
  reference survey 31. The core's budget is 456344, unchanged.
  The two sizes are 331064 and 480020.
- LibreOffice: 339, 77 and 0 for `0068.txt`; 226, 46 and 11 for
  `0069.txt`; 79, 47 and 9 for `0070.txt`; no line untagged.
- Round 1's results read by the new tool: 385 agree and 0
  differ of the 387; the 281 and the 137 are `not_read`, none
  mismatched.
- The dry stage holds 462 cases: 41, 285 and 136.

1. The statement about `N` is wrong, as the check found: `N`
   of a defined name that is an area gave no `name_area`
   before and gives the first cell now. The behaviour is G 1's
   and stays. One more commit corrects the comment and tests
   both forms: a name that is an area, and a name whose own
   text is `N` of an area. Its message says what the earlier
   message got wrong.
2. The second new tag, for H 5's nine lines, is accepted. So
   is the README's step that asks for a refused workbook to be
   opened by hand.
3. The driver prints LibreOffice's own value for each of the
   35 new lines in the logged run.
4. No second dry run. Item 1 changes a comment and a test, and
   item 3 one printed column; the logged run's gate and tests
   cover both. The count of `emend-calc`'s tests the driver
   expects is raised by the number of tests item 1 adds, and
   the report says so. A logged run that fails is a finding.
5. This is the word for the one logged run, after the doc
   commit and item 1's commit. The stage is made under the
   corpus's work directory with its zip beside it. Then the
   independent check, the record commit under
   `records/logs/m12p4-p2-r2`, local, and STOP. The report
   gives the zip's byte count and sha256 and each staged
   file's sha256.
6. Planning then checks the staged formulas against what Excel
   stores, reads the record, and gives the maintainer the
   steps for round 2.

## Planning verification: round 2's stage (2026-12-22)

Read from primaries at adaa354 (24 ahead of origin 6f23cdd,
tree clean, nothing pushed, the stash list empty).

- de65abb holds the spec alone with planning's hash. 6c477ab
  changes the comment on `N` and adds one test of both forms.
- The record holds 12 files under records/logs/m12p4-p2-r2;
  each file's sha256, computed by planning, is in the commit's
  message, which is ASCII with the trailer alone.
- The logged run: 3724 lines, sha256 3a133d78..., 217 as
  expected, 0 not, 0 FINDING, exit 0, ended 23:54:59Z, 0 home
  paths. The record's files hold no home, scratch or mount
  path, and their one address is the trailer's.
- The zip under the corpus's work directory: 39504 bytes,
  sha256 baa4b1a1..., computed by planning. It lists the README,
  the checklist, the opener, the manifest and three workbooks,
  and each staged file's sha256 is the report's. The manifest
  holds 462 case lines.
- Planning read every formula staged. The 41 of the first
  workbook are listed and hold no constant above Excel's limit
  and no value where Excel wants a range. The other two hold
  no such constant and no database function over a number.
- The three points the report leaves stand as notes in the
  record. The message of 6c477ab says "never" where a name
  inside another name's text is still refused; the record's
  README states it, and the message stays.

The maintainer's steps for round 2 are the stage's README:
unpack the zip apart from round 1's folder, close Excel, run
the opener in the mode `cases12`, open by hand any workbook
that reports `open-error`, fill the checklist with the two
rechecks, and bring back the results file, the machine file
and the filled checklist.

## Planning ruling J: round 2 back, all 462 read (2026-12-23)

The maintainer ran the opener on 2026-12-23 and brought three
files back. Planning copied them under round 2's stage and
read them whole.

| File | Bytes | sha256 |
|---|---|---|
| results-cases12.txt | 80839 | 3ff5ed95fd85954a7f000be6644ea66bd17ddce11b58cbed66d5f0f45803cf19 |
| machine-cases12.txt | 271 | 0c54b8fe3a1594727f28b3b7bcb6a163f08783367fed963922e344586f76b9f2 |
| checklist-filled.txt | 1368 | 5f718f7170f45d1a2259e9f7cc5b3ca1bc5f799281d15ef650f61ba9182480b0 |

The machine file: Excel 16.0 build 17932, culture en-US,
iteration False, started 20:49:18Z, ended 20:49:25Z. The
checklist: no message before Excel started, no repair prompt,
no question.

1. The results file holds 462 lines under its header, each of
   11 fields, each with its id as read and no message: 41 of
   the workbook of `0068.txt`, 285 of `0069.txt`, 136 of
   `0070.txt`. No line carries `open-error`. No cell is an
   array or a spill. The ids are the manifest's.
2. The id `mode-7` stands in two cases files: the missing
   argument probe in `0068.txt` and an older case in
   `0069.txt`. The comparison runs per file, so neither
   answer is lost. The line of `0068.txt` keeps its id; the
   Excel record names a case by its file and its id.
3. The cycle by hand (specs/0069 ruling H 2): the maintainer's
   Excel has "Enable iterative calculation" ticked. It gave no
   warning and showed 0 and 1; round 1 showed 99 and 100. Both
   are what Excel shows for a cycle it iterates, so Excel
   takes the two cells for a cycle, as `emend-calc` does.
   `emend-calc` gives neither cell a value and does not
   iterate. Settled; the record states the setting.
4. The table by hand (specs/0069 ruling H 3): with the four
   cells read back as 1, 2, 3 and 4 and the table's range as
   A1:B3, the sum is 10, as `emend-calc`. Round 1's 12 is not
   explained and is taken for a typing slip in that workbook.
   Settled.
5. The opener's instance reports iteration False while the
   by-hand setting is ticked. Excel takes the setting from the
   first workbook opened, and the staged workbooks do not ask
   for it. No case of the set holds a cycle, so no result
   depends on it.
6. Next, with no code change and no commit: the comparison is
   run once per cases file over round 2's results file,
   outside the tree, as round 1's was. It prints written,
   read, not sent, not read, the two controls, and agree,
   differ and refused by tag, and every differing or refused
   case with its line, both values and its tag. It also
   states, for each of ruling G's eight differences and each
   probe of rulings G and H, the case's id and whether it now
   agrees. The output goes beside round 1's, under the
   implementing session's build cache.
7. Planning rules on the differences from that output and the
   results file (P3). No fix is written before that ruling.

## Planning ruling K: round 2's differences (P3, 2026-12-23)

Doc commit 9cb4688 holds ruling J with planning's hash (26
ahead of origin 6f23cdd, tree clean). The comparison's output
is the implementing session's `excel-round2.txt`, 466 lines,
sha256 54f173d8cbe031111a0dfbcba51e0077897cd3a43b95d5292983867d87479c11,
read whole by planning with the results file beside it.

| File | Read | Agree | Differ | Refused | Not read | Stale | Not sent |
|---|---|---|---|---|---|---|---|
| `0068.txt`, 41 sent | 41 | 35 | 4 | 0 | 0 | 0 | 0 |
| `0069.txt`, 285 sent | 283 | 259 | 11 | 10 | 2 | 1 | 0 |
| `0070.txt`, 136 sent | 136 | 97 | 28 | 9 | 0 | 0 | 1 |

The two controls are right in each file. Ruling G's eight
differences all agree now. Every tag on an agreeing case is
confirmed by Excel.

The maintainer decided two points on 2026-12-23: the last
digits of the closed-form financial functions are a stated
limit (item 17), and `IRR` and `RATE` keep their refusals
(item 18).

Changed now, each to follow Excel, each a commit with a test:

1. `MODE` gives `#VALUE!` for a missing argument (`mode-7`).
2. `SMALL` gives `#NUM!` where k is under 1 or over the count
   of numbers; otherwise k's whole part (`small-11`, with
   `small-8` to `small-10`). `LARGE` is not touched.
3. `MROUND` gives `#VALUE!` for a logical in either argument,
   written or in a cell (`mround-17`, with `mround-2` and
   `mround-18`).
4. `FIND` and `SEARCH` count their start and their result in
   UTF-16 code units, as `LEN` does (`find-10`, `search-12`).
5. `MID` and `REPLACE` count in UTF-16 code units. Excel gave
   half of a pair (`mid-9`, `replace-10`), which no text of
   `emend-calc` holds. Where a piece begins or ends inside a
   pair, the cell is refused. The design note names the class,
   an existing one if one fits. `RIGHT` keeps the pair whole,
   as Excel did (`right-8`); `LEFT` stays as it is.
6. `SEARCH` with an empty text to find gives `#VALUE!` where
   the start is one past the text's end (`search-10`). `FIND`
   gives the start there, as Excel did (`find-8`).
7. `WEEKNUM` with its type missing counts as type 1
   (`weeknum-7`).
8. `WEEKNUM` and `YEARFRAC` give `#VALUE!` for a logical in
   any argument, in a cell (`weeknum-13`, `weeknum-14`,
   `yearfrac-13`, `yearfrac-14`) and written, as `MROUND`
   showed. Round 3 asks the written form.
9. `ADDRESS` does not quote a sheet text for a full stop
   (`address-10`). Its other five cases agree and stay.
10. `PV` and `FV` compute their formula at a rate of -1 and
    under, as Excel did (`pv-7`, `fv-6`); a result that is no
    finite number is `#NUM!`. `NPER`, `IPMT` and `PPMT` keep
    `#NUM!` there, as Excel gave.
11. `IRR` gives `#VALUE!` for an error among its values
    (`irr-14`) and for a guess of -1 and under (`irr-16`).
12. A database function reads a written logical as its field
    number, so `TRUE` is the first column (`dsum-9`).
13. A database's records end at the sheet's last row in use.
    Excel gave 237 for both `dcount-9` and `dcount-10`; the
    sheet's last row is 241 (read by planning from the staged
    workbook), the header is row 1, and the criterion leaves
    out three of the 240 records. For `emend-calc` a row is in
    use when it holds a cell with a value or a formula. A row
    that holds formats alone is a limit the documents state.
14. `TIMEVALUE` of a text whose minute or second is 60 or over
    is refused as a date text not read, where it gave
    `#VALUE!` (`timevalue-6`; Excel carried the minute). The
    documents state it with `timevalue-5`.

Asked in round 3 first, changed after its answers if they say
so. The comparison is then run again over round 3's results,
as round 1's was after its fixes:

15. `MROUND(1.15,0.1)`: Excel gave 1.2000000000000002, where
    the quotient in doubles is one unit in the last place
    under 11.5. It gave 6 and 4.3 for 6.05 and 4.35, whose
    quotients stand the same way. Planning tried ten forms;
    the plain quotient alone gives eight of Excel's nine
    answers and none gives nine. Twelve probes, each with the
    multiple 0.1: 0.15, 0.35, 0.95, 1.45, 1.65, 2.05, 3.15,
    3.55, 5.05, 6.85, 9.35 and 12.95. No change before their
    answers. If no rule shows, the case is a limit put to the
    maintainer.
16. Probes, a line each: `REPT("",n)` for n of 32767, 32768,
    2147483647 and 2147483648 (`rept-7` gave `#VALUE!` at
    9E307 and stays as it is until then); `MROUND(5,TRUE)`
    written; the four lines of item 8 written; `WORKDAY` with
    a logical as its start and as its days, in a cell and
    written (no change to `WORKDAY` before the answers); `IRR`
    with `#DIV/0!` among its values, and with guesses of -2
    and -0.99; `RATE` with a guess of -1; `PV(-1,3,-100)`,
    `FV(-2,3,-100)` and `PV(-2,2.5,-100)`; a database function
    with the field `FALSE`; `MODE(1,,1)`.

Limits, with no code change. The documents state each:

17. Last digits (maintainer, 2026-12-23). `PV`, `FV`, `NPV`,
    `NPER`, `IPMT` and `PPMT` differ from Excel in the last
    digits on nine cases; the largest relative difference is
    4.1e-14 (`fv-1`, where the exact value, computed by
    planning to 50 digits, rounds to `emend-calc`'s double).
    The three with no tag (`pv-2`, `nper-2`, `ppmt-2`) get
    the tag `XL-last-digits`.
18. `IRR` and `RATE` (maintainer, 2026-12-23). The four long
    flows refused as not settled stay refused, where Excel
    gave a value. Where both give a value the largest
    relative difference is 1.1e-10 (`irr-12`): Excel stops at
    its own tolerance. `rate-6` gets the tag `A7-other-root`.
    The three cases refused where Excel gave `#NUM!` stay.
19. Refusals that stay where Excel gave a value or an error:
    `char-5` and `code-5` (the code page), `now-6` (no date
    given), `hour-6` and `timevalue-5` (a time text),
    `indirect-9`, `-10`, `-11`, `-13` and `-14`, `dcount-5`
    and `dcount-6` (a computed criterion).

The tool and the round:

20. `indirect-12` refers to its own cell, so ruling J 5's
    last sentence is wrong for it. Excel left it uncalculated
    with iteration off, and the results file holds the
    planted text. That is a cycle on both sides. The
    comparison counts a case tagged `H2-indirect-self` that
    reads stale as refused by both, and reads half of a pair
    from Excel as a value `emend-calc` refuses under item 5,
    so that a whole file exits 0. The design note says how,
    with the least code.
21. Round 3 is one stage: every case line changed or added
    here, as `<corpus>/work/excel-check-m12-<utc-date>-r3/`
    with its zip. The phase runs as every phase: note, code,
    ONE dry run, stop report, word, logged run, check, record.
    Each changed cases file has its LibreOffice reference run
    in the logged run. Planning reads every staged formula
    against Excel's limits before the zip leaves.
22. No code before planning's word on the design note.

## Planning ruling L: round 3's design note and the word (2026-12-23)

Doc commit ea7f9b4 holds ruling K and the ROADMAP row with
planning's hashes (27 ahead of origin 6f23cdd, tree clean).
The design note, 445 lines, sha256 9d1550b7..., was read
whole.

1. ASK 1: accepted. The class `split_character` is the 22nd,
   appended last; no existing key moves. The documents name it
   in P4.
2. ASK 2: accepted. `MID` with a count of 0 gives the empty
   text; `REPLACE` with a count of 0 inside a pair is refused.
3. ASK 3: accepted, with `search-14`.
4. ASK 4: accepted: `find-11`, `search-13`, `address-15`.
5. ASK 5: accepted. An error written as the first argument of
   `IRR` is the result; `#VALUE!` is for an error in the area.
6. ASK 6: accepted. A logical in a cell as the field stays
   `#VALUE!`. No case has asked Excel that, so one probe is
   added: `DSUM` with its field a reference to a cell holding
   `TRUE`, tag `F7-logical-field`.
7. ASK 7: accepted, three new `WORKDAY` lines; `workday-5`
   answered the fourth (`#VALUE!`, read by planning).
8. ASK 8: accepted, `mround-19` goes again.
9. K 13 is changed in one point, and the note's change to
   `recalc/book.rs` is not made. A row is in use when the
   sheet holds a cell in it, a cell with a style alone
   included: that is what `used` gives today, and it stands
   nearer Excel's own used range than planning's wording did.
   The survey's caller takes the same rule. What Excel counts
   in use for a row with no cell is unread, and is the limit
   the documents state. The note's correction for an area
   right of the last column in use is accepted.
10. One more probe: `WEEKNUM` with its type a reference to an
    empty cell (the note's K 7 keeps `#NUM!` there, unread),
    tag `F3-weeknum-empty`.
11. `MROUND`'s product is left as it is: Excel's
    7.1000000000000005 and `emend-calc`'s 7.1 agree at 15
    digits. A logical a function gives is refused by K 3 and
    K 8 as a written one is; unread, and stated in the
    comment.
12. The stage is then 72 cases with the two probes of items 6
    and 10. The rest of the note is accepted as written: the
    16 commits, the tool's two arms, the driver, and the
    expected figures, which the dry run prints against.
13. This is the word to code. Then ONE dry run and the stop
    report with the independent check. No logged run before
    planning's word on the dry run.

## Planning ruling M: round 3's dry run and the word (2026-12-23)

Read from primaries at a9c0158 (44 ahead of origin 6f23cdd,
tree clean, the stash list empty, nothing pushed).

- 0fcdbeb holds the spec alone with planning's hash. The
  sixteen commits after it are K 1 to K 14 in order, the cases
  tool and the case lines; each message is ASCII with the
  trailer alone.
- Planning read the whole diff of `emend-calc` and of the
  cases tool. Each change is its item's; `recalc/book.rs` is
  not touched (L 9); the class `split_character` is the 22nd
  and last.
- The dry run's log: 3895 lines, sha256 62d4ae19..., 242 as
  expected, 0 not, 0 FINDING, exit 0, ended 21:48:58Z, 0 home
  paths. Tests on both targets 350, 149 and 31. The core's
  budget 456344. `emend-calc` 330900 and 479628, 164 and 392
  under round 2's.
- Planning read the 72 formulas of the dry stage's three
  workbooks: none holds a constant above Excel's limit or a
  value where Excel wants a range. The stage's third sheet
  ends at row 22, so its two `DCOUNT` cases give 18 there.

1. The gaps of the stop report's point 5 and its point 4 are
   closed by one commit before the logged run: the sentence
   under `LEN`; a test through `recalculate` of a cell with a
   style alone under the data, with the count L 9 gives; the
   comments of `financial.rs` and `database.rs` marked unread
   where Excel has not answered (a guess under -1, `PV` at -1,
   a power that is no real number, a logical a function gives
   as the field); the three long comment lines wrapped. No
   value changes. The tests of `emend-calc` go to 351.
2. No second dry run: the commit changes comments and adds one
   test, and the logged run runs the gate and the tests.
3. The driver's trial that read one row off (point 1) passed
   its own checks. The record's README states it, and that a
   check on a named case's value caught nothing then.
4. This is the word for the ONE logged run, at item 1's
   commit. Then the independent check, the record under
   `records/logs/m12p4-p2-r3`, and the stage with its zip
   under the corpus's work directory. Planning reads the
   staged formulas again before the zip goes to the
   maintainer.

## Planning verification: round 3's stage (2026-12-23)

Read from primaries at 3eacd82 (47 ahead of origin 6f23cdd,
tree clean, nothing pushed, the stash list empty).

- 71aab34 holds the spec alone with planning's hash. 2bc2757
  changes comments in four files and adds one test under
  `recalc`.
- The record holds 14 files under records/logs/m12p4-p2-r3;
  each file's sha256, computed by planning, is in the commit's
  message, which is ASCII with the trailer alone. The files
  hold no home, scratch or mount path, and their one address
  is the trailer's.
- The logged run: 3969 lines, sha256 70f59cca..., 246 as
  expected, 0 not, 0 FINDING, exit 0, ended 22:09:18Z, 0 home
  paths. The core's budget 456344; `emend-calc` 330900 and
  479628.
- The stage's seven files are byte for byte the dry run's,
  whose 72 formulas planning read (ruling M). The zip: 19479
  bytes, sha256 ea248881..., computed by planning; its seven
  files are the stage's.
- Left as notes in the record: one comment line of
  `eval/lookup.rs` is still long, and `eval/database.rs` does
  not say that Excel has not been asked about a row with a
  style alone. Both go with the next code commit.

The maintainer's steps for round 3 are the stage's README:
unpack the zip apart from the folders of rounds 1 and 2, close
Excel, run the opener in the mode `cases12`, open by hand any
workbook that reports `open-error`, fill the checklist, and
bring back the results file, the machine file and the filled
checklist.

## Planning ruling N: round 3 back, all 72 read (2026-12-24)

The maintainer ran the opener on 2026-12-24 and brought the
results file and the machine file back. Planning copied them
under round 3's stage and read them whole. The maintainer gave
the checklist's five answers as text in the planning session;
planning wrote them into the stage's checklist, changing
nothing else, and the file below is that copy.

| File | Bytes | sha256 |
|---|---|---|
| results-cases12.txt | 7259 | 35febe58cb1562e80da2186e4da3cec5e9f9b8cd2a0902d1cbf14ee83a3a0ac9 |
| machine-cases12.txt | 271 | 2699c92553ca5df8b4c596bc9f329f20e78333653171cb090c2722503ee0b81e |
| checklist-filled.txt | 454 | 39dab6389d84431b21a11a9a2e352b455cf6e8a1b8aac7ae08c945e2a165b65f |

The machine file: Excel 16.0 build 17932, culture en-US,
iteration False, started 16:31:49Z, ended 16:31:53Z. The
checklist: no message before Excel started, no repair prompt,
no question.

1. The results file holds 72 lines under its header, each of
   11 fields, each with its id as read and no message: 20 of
   the workbook of `0068.txt`, 30 of `0069.txt`, 22 of
   `0070.txt`. No line carries `open-error`. No cell is an
   array or a spill. The six control lines read 6.
2. The thirteen halves of MROUND with the multiple 0.1, as
   Excel gave them. Up: 0.15, 0.35, 0.95, 1.15, 1.45, 1.65,
   2.05, 3.15. Down: 3.55, 5.05, 6.85, 9.35, 12.95. With
   round 2's three (4.35 down, 6.05 down, 7.05 up) that makes
   sixteen answers. Planning tried sixteen candidate rules
   over them and none fits all. One further reading, tried by
   command, fits all sixteen: take the double
   quotient of the number by the multiple; where its
   fraction is a half or falls short of a half by no more
   than 2^-48 (the largest shortfall Excel rounded up,
   3.55e-15), round away from zero; else round to nearest.
   The smallest shortfall Excel rounded down is 2^-47. No
   answer lies between the two. The rule is ruled after the
   comparison.
3. Excel's answers to the other probes, as read: REPT of the
   empty text gives the empty text for a count up to
   2147483647 and #VALUE! at 2147483648; MROUND(5,TRUE),
   every logical of WORKDAY and the written logicals of
   WEEKNUM and YEARFRAC give #VALUE!; WEEKNUM with its type in
   an empty cell gives #NUM!; PV(-1,3,-100) gives #DIV/0!,
   PV(-2,2.5,-100) gives #NUM!, FV(-2,3,-100) gives 100; IRR
   over an area holding #DIV/0! and IRR with the guess -2
   give #VALUE!, the guess -0.99 gives a rate; RATE with the
   guess -1 gives #VALUE!; the field FALSE gives #VALUE!, the
   field TRUE in a cell gives 0; MODE(1,,1) and SEARCH of the
   empty text in the empty text give #VALUE!; ADDRESS quotes
   a sheet text that begins with a full stop.
4. Next, with no code change and no commit beyond this
   document: the comparison is run once per cases file over
   round 3's results file, outside the tree, as round 2's
   was. It prints written, read, not sent, not read, the two
   controls, and agree, differ and refused by tag, and every
   differing or refused case with its line, both values and
   its tag. It also states, for each change K 1 to K 14 and
   each probe of K 15, K 16 and L 3 to L 10, the case's id
   and whether `emend-calc` agrees now. The output goes
   beside round 2's, under the implementing session's build
   cache.
5. Planning rules on the differences from that output and the
   results file. No fix is written before that ruling.

## Planning ruling O: round 3's differences (P3, 2026-12-24)

Read from the implementing session's comparison (281 lines,
sha256 4595c471..., read whole by planning) and the results
file. The doc commit 9e75cf0 holds ruling N with planning's
hash, 49 ahead, tree clean.

| Cases file | Read | Agree | Differ | Refused |
|---|---|---|---|---|
| `0068.txt`, round 3 | 20 | 10 | 8 | 0 |
| `0069.txt`, round 3 | 30 | 22 | 3 | 3 |
| `0070.txt`, round 3 | 22 | 13 | 7 | 0 |

The controls are right in each, and no case is mismatched,
missing, untagged or stale. Of the 22 cases of K 1 to K 14,
19 agree and 3 are refused as K 5 and K 14 rule (mid-9,
replace-10, timevalue-6). Excel contradicts no change already
made, so no further Excel round is asked. Of the 40 probes,
26 agree and 14 differ. The 14 are ruled here; each change
follows Excel.

1. MROUND, the eight halves Excel rounded up. The rule of
   N 2 is taken: with q the double quotient of the number's
   magnitude by the multiple's, and n its floor, the count is
   n + 1 where q - n is at least 0.5 - 2^-48, else n. The
   result stays the product of the count and the multiple,
   with the number's sign. All sixteen answers and every
   older MROUND case must agree. Limit to state: Excel was
   asked with the multiple 0.1 alone, and no answer lies
   between the shortfalls 2^-48 and 2^-47.
2. REPT with a count of 2147483648 or more gives #VALUE!,
   whatever the text (rept-12, and round 2's rept-7).
3. RATE with a guess of -1 or less gives #VALUE!, as IRR
   (rate-18). Excel was asked -1 alone for RATE.
4. PV with the rate -1 and a count of periods above zero
   gives #DIV/0! (pv-9). Other functions at the rate -1 are
   unchanged.
5. SEARCH counts a question mark as one UTF-16 unit, so the
   find text "?b" over a pair and b is found at 2
   (search-14). The star stands for any run of units. The
   other functions that take wildcards were not asked and
   are unchanged; the limit is stated.
6. ADDRESS quotes a sheet text whose first character is a
   full stop (address-15). A full stop elsewhere stays bare
   (K 9); a last full stop was not asked and stays bare.
7. A logical in a cell given as a database function's field
   is taken as the written logical is (K 12): TRUE is the
   first column, FALSE gives #VALUE! (dsum-14; this replaces
   L 6's first half).
8. Stay as they are: the refusals of mid-9 and replace-10
   (K 5) and of timevalue-6 (K 14); the last digits of pv-2,
   nper-2 and ppmt-2 (K 17); rate-6 (K 18).
9. Each change is one commit with its unit tests and its
   case lines' expectations. The two comment notes of round
   3's verification go with the first commit that touches
   each file, or with a last commit of comments.
10. The word to code is given. There is no design note
    unless an item cannot be coded as written; then the
    implementing session stops and asks before any commit.
    After the commits: ONE dry run with the gate, both
    targets' tests, the budget and the two sizes, and the
    comparison reread over the results files of rounds 1, 2
    and 3, per cases file. Wanted: in round 3, no difference
    beyond the four of item 8 and no refusal beyond its
    three; in rounds 1 and 2, no case that agreed before
    differs now. Then the stop report with the independent
    check. No logged run before planning's word. Nothing is
    staged for Excel.

## Planning ruling P: the dry run of ruling O's changes (2026-12-24)

Read from primaries at db93d17 (57 ahead of origin 6f23cdd,
tree clean, nothing pushed): a670e73 holds the spec alone
with planning's hash; seven commits follow, O 1 to O 7 in
order, each message ASCII with the trailer alone. Planning
read the whole diff of the six source files. The stop report
(142 lines, sha256 8677e860...) holds the independent check
verbatim. The dry run's log: 2621 lines, sha256 aa44df88...,
159 as expected, 0 not, exit 0, 0 home paths; tests 352, 149
and 31 on both targets; the budget 456344; `emend-calc`
332940 and 481412.

The three rounds read again: round 1 385 agree of 385; round
2 39 of 39, 269 with 14 refused, 104 with 21 differing and 9
refused; round 3 18 of 18, 25 with 3 refused, 16 with 4
differing. Round 3's four and three are those of O 8. No case
that agreed before differs now.

1. Accepted as coded: O 1 to O 7. O 9's "case lines'
   expectations" has nothing to change, since the cases files
   hold no expected value.
2. Accepted as stated limits, each marked unread in its
   comment: a question mark or a star of SEARCH may begin
   inside a pair; a full stop after a workbook part stays
   bare; the rule of O 1 applies to every multiple though
   Excel was asked 0.1 alone.
3. One commit of comments before anything else: in
   `eval/financial.rs`, the sentence on a power that is no
   real number names PV alone as asked and says FV there is
   unread, and FV's division by 0 is stated again; in
   `eval/database.rs`, FALSE in a cell is said not to have
   been asked. No value changes.
4. The record states the independent check's notes on the
   driver as they are: the count of FINDING lines can only be
   0, and the checks it names as weaker than their words. No
   driver change is asked for them.
5. The dry run left out the LibreOffice run, the counts over
   the 39 and the route without Excel. Values changed, so
   these are measured again before the documents cite them.
   The driver takes those lanes from round 3's driver. No
   stage is built.
6. Because the added lanes have not run on this code, there
   is a dry run 2 of the whole driver at the comments commit.
   Its report is short: the log's lines, hash and tally, and
   each figure of the added lanes beside round 3's. No second
   independent check is needed for dry run 2.
7. No logged run before planning's word on dry run 2.

## Planning ruling Q: dry run 2 and the word (2026-12-24)

Read from primaries at 293dbfe (59 ahead of origin 6f23cdd,
tree clean, nothing pushed): a85f985 holds the spec alone
with planning's hash; 293dbfe changes comment lines alone in
`eval/database.rs` and `eval/financial.rs`, as P 3 asked.
Dry run 2's log: 3816 lines, sha256 a06156ea..., 271 as
expected, 0 not, exit 0, 0 home paths. Tests 352, 149 and 31
on both targets; the budget 456344; `emend-calc` 332940 and
481412; the reread's figures are dry run 1's.

The added lanes, read by planning in the log:

| Lane | Round 3's logged run | Now |
|---|---|---|
| the 39, written by Excel (read, agree, differ, kept, refused, stale) | 1640, 1633, 3, 2, 2, 0 | the same |
| the 39, all | 263528, 263043, 175, 277, 3, 30 | the same |
| LibreOffice, `0068.txt` (agree, differ, refused) | 336, 94, 0 | 344, 86, 0 |
| LibreOffice, `0069.txt` | 227, 58, 14 | 228, 57, 14 |
| LibreOffice, `0070.txt` | 85, 50, 9 | 85, 50, 9 |

No case differs or is refused untagged, and no case tagged
with a cause in LibreOffice agrees.

1. Accepted. Where Excel and LibreOffice part, `emend-calc`
   follows Excel: search-14 and pv-9 now differ from
   LibreOffice, under their tags.
2. The word for the ONE logged run is given: the driver of
   dry run 2 in its logged mode, at the doc commit that holds
   this ruling, its chain changed for that commit and nothing
   else. Then the independent check, with this ruling given
   as a file, and the record commit under
   records/logs/m12p4-p3, local, its message listing each
   file's sha256. The record's README states the notes of
   P 4. Then stop.
3. Nothing is staged for Excel and nothing is pushed.

## Planning verification: P3's record (2026-12-24)

Read from primaries at a68d5d1 (61 ahead of origin 6f23cdd,
tree clean, nothing pushed, the stash list empty).

- 998594b holds the spec alone with planning's hash.
- The record holds 9 files under records/logs/m12p4-p3; each
  file's sha256, computed by planning, is in the commit's
  message, which is ASCII with the trailer alone. The files
  hold no home, scratch or mount path, and their one address
  is the trailer's.
- The logged run, at 998594b: 3826 lines, sha256 b431eb7c...,
  272 as expected, 0 not, exit 0, ended 17:29:48Z, 0 home
  paths. Its figures are dry run 2's (ruling Q).
- The second independent check answers YES, YES and PARTLY;
  the README was corrected after it on each point it names,
  and states the notes of P 4.

P3 is done. The state the documents cite: 141 functions, 22
refusal classes, the core's budget 456344, `emend-calc`
332940 without the call `recalculate` and 481412 with it,
tests 352, 149 and 31. Against Excel, over the three rounds
read again: every case of the workbooks Excel opened agrees
but the limits ruled (K 17 to K 19, O 8) and the refusals
that stay. Next: the Excel record, assembled by planning, and
P4.

## Planning ruling R: the Excel record (2026-12-24)

The doc commit 2922c4e holds the spec and the roadmap with
planning's hashes (62 ahead of origin 6f23cdd, tree clean).
Planning assembled the record of the three rounds outside the
tree and gives it as a file.

1. The record is `records/excel-check-m12-2026-12-24.md`,
   written byte for byte from planning's file: 295 lines,
   sha256
   dcbd1dda4ab69ca32eb8bfe569c3b0439d649975035a9f18a3b4a62c06b0b904.
2. With it, under `records/logs/m12p4-excel`, the nine files
   the maintainer brought back, copied from the three stages
   and named by round: `round1-`, `round2-` and `round3-`
   before `results-cases12.txt`, `machine-cases12.txt` and
   `checklist-filled.txt`. Their sha256 are those of rulings
   F, J and N. A short README lists the nine with their
   hashes and names this ruling.
3. Before the commit: the privacy scan over the ten files and
   the README, and an independent check of the record. The
   check is a fresh subagent given the record, this spec and
   the five log directories the record names, and not the
   conversation. It answers: does the record match the
   rulings and say nothing they contradict; does it cover the
   three rounds and do the logs hold the lines it relies on;
   does every number, hash and quoted string appear in a
   primary. Its answer is written verbatim as
   `records/excel-check-m12-2026-12-24-check-1.md`.
4. If the check finds a wrong statement, nothing is
   committed: its answer goes to planning, which corrects its
   file and gives a new hash. If it finds none, one record
   commit, local, its message listing each file's sha256.
   Then stop.

## Planning ruling S: the record's first check (2026-12-24)

The doc commit c0dbfd4 holds ruling R with planning's hash (63
ahead of origin 6f23cdd, tree clean). The independent check of
the record (60 lines, sha256 7902e2ef...) finds four wrong
statements. Planning confirmed each by its own command, and
nothing was committed, as R 4 rules.

1. Corrections to earlier rulings, which the record repeated.
   K 17: the largest relative difference is 4.0e-14 (computed
   4.018e-14), not 4.1e-14. K 18: it is 1.0e-10 (computed
   1.031e-10), not 1.1e-10. N 2: of the three older halves,
   7.05 was answered in round 1 and 4.35 in round 2; 6.05 in
   both. The documents use the corrected figures.
2. `LARGE`: the record said no such case went to Excel. Excel
   answered three in Milestone 11 (the cases F11t009 to
   F11t011 of `records/logs/m11p6-round2`), as ruling H 6
   says. The record now says so.
3. The check's four loose statements are reworded in the
   record, and its gap is stated there: the counts before
   each round's changes stand in rulings G, K and O alone.
4. The record's file is now 306 lines, sha256
   b64ce963dfe0cfcfd935933e43ef07cf0a7be0658b3d6c73a1ac0deabc04c9a2.
   R 1's figures give way to these; R 2 to R 4 stand.
5. The first check's answer is committed verbatim as
   `records/excel-check-m12-2026-12-24-check-1.md`, with a
   line above it that names the file's first hash
   (dcbd1dda...) as the one it read. A second fresh check
   reads the corrected record and is written as
   `-check-2.md` beside it. R 4 applies to the second check
   as to the first.

## Planning ruling T: the record's second check (2026-12-24)

The doc commit 6eff067 holds ruling S with planning's hash (64
ahead of origin 6f23cdd, tree clean). The second check (34
lines, sha256 d5a20f2c...) read all of the corrected record
and finds one wrong statement; nothing was committed.

1. The record called all 41 lines of round 2's workbook of
   `0068.txt` changed or new. Two are its controls, so 39
   are; planning counted the cases file. The record now says
   so.
2. The check's loose statements are reworded: the sources now
   name rulings F to S and Milestone 11's returned files, and
   say the two relative differences are computed; "confirmed
   every case line" gives way to ruling O's own count; the
   twelve changes that give Excel's answer do so for the cases
   round 2 asked.
3. The record's file is now 313 lines, sha256
   20190f0cfdb24d021281872f6a1c959d71559fffce4e520f4d3be08a82d1a1f9.
   S 4's figures give way to these.
4. The second check's answer is committed verbatim as
   `-check-2.md`, with a line above it naming the hash it
   read (b64ce963...). A third fresh check is given the
   corrected record, the diff from the file the second check
   read, and rulings R to T. It reads the changed lines
   against the primaries and answers whether any is wrong; it
   is written as `-check-3.md`. R 4 applies to it.

## Planning ruling U: the record's third check (2026-12-24)

The doc commit 94bedcd holds ruling T with planning's hash (65
ahead of origin 6f23cdd, tree clean). The third check (44
lines, sha256 7b72ab8b...) finds one wrong statement in a
changed line; nothing was committed.

1. The record said Excel contradicted no change made after
   round 2 in the cases it was asked. The probe `address-15`
   did: change K 9 had made `ADDRESS` write a text with a
   first full stop bare, and Excel quotes it. The same
   sentence of ruling O is corrected with it: in the 22 cases
   of K 1 to K 14 Excel contradicted none; a probe
   contradicted one change's reach, and O 6 corrected it.
   Ruling O's end stands: round 3's results read again prove
   the correction, so no further Excel round is asked.
2. The record now says so, and names round 2's 39 cases of
   `0068.txt` as round 1's eight and 31 new ones.
3. The record's file is 313 lines, sha256
   cd78b50093430225245ca3079b8bdcc78efbd6e2466946fd3e4d97fc93ab6c6f.
   T 3's figures give way to these.
4. The third check's answer is committed verbatim as
   `-check-3.md`, with a line above it naming the hash it
   read (20190f0c...). A fourth fresh check is given the
   corrected record, the diff from the file the third check
   read, and rulings R to U; it reads the changed lines
   against the primaries and is written as `-check-4.md`.
   R 4 applies to it.

## Planning verification: the Excel record (2026-12-24)

Read from primaries at 2069750 (67 ahead of origin 6f23cdd,
tree clean, nothing pushed, the stash list empty).

- 4449707 holds the spec alone with planning's hash.
- The record commit holds 15 files: the record (313 lines,
  planning's file byte for byte), the four checks, and under
  records/logs/m12p4-excel the nine returned files and a
  README. Each file's sha256, computed by planning, is in the
  commit's message, which is ASCII with the trailer alone.
  The nine are byte for byte the stages' files. No file holds
  a home, scratch or mount path or an address.
- The fourth check finds no wrong and no unsupported
  statement. Its three loose points stay as notes: `pv-9`
  went against a clause of K 10, though no answer K 10
  changed; the record's item on K 9 reads narrower than the
  change was; the record names rulings F to S, and ruling O's
  sentence it cites is corrected by U 1.

P2 and P3 are done. P4 is next.

## Planning ruling V: P4 begins, the note revised (2026-12-24)

P4's note (ruling D, read under ruling E; 511 lines, sha256
2aeb8a9e...) is revised outside the tree before any file of
the repository changes.

1. The marks for the Excel check are filled from
   `records/excel-check-m12-2026-12-24.md` and the logged run
   of `records/logs/m12p4-p3`. The page names the record and
   says what it holds: three rounds, the cases read in each,
   and what stays.
2. For each of the 89, the table's proof column is filled
   from the logged run's comparison of the three rounds read
   again, by the lines it prints for each function, a case
   counted once by its latest answer. A function whose cases
   all agree is proved by the Excel record. A function with a
   case that differs or is refused is not named as proved:
   its row names the limit. Planning expects these to be `PV`,
   `FV`, `NPV`, `NPER`, `IPMT`, `PPMT`, `IRR`, `RATE`, `MID`,
   `REPLACE`, `CHAR`, `CODE`, `NOW`, `HOUR`, `TIMEVALUE`,
   `INDIRECT` and `DCOUNT`; the note gives the list the log
   shows and says where it departs from this one. A function
   of the 89 with no case read by Excel is named as such.
3. The limits section states every item of the record's
   section "What 0.4.0 documents from this check", with the
   figures 4.0e-14 and 1.0e-10 (ruling S 1), in the page's
   own words. A rule that reaches past what Excel was asked
   is stated as that.
4. The refusal classes are 22; 0.3.0 had 17, so five are new.
   The sizes are 332940 and 481412, from the logged run of
   `records/logs/m12p4-p3`, with its commit. The tests' counts
   are not cited unless a page cites them today.
5. The changelog's 0.4.0 section lists what changed to follow
   Excel, a line a change: ruling G's eight, K's fourteen and
   O's seven, grouped by function where that reads shorter.
6. The comparison with `ironcalc`: the script's sentence
   changes first (ruling E 3), and its figures stay OPEN
   until P4's dry run gives them.
7. The date stays OPEN until the maintainer gives it; planning
   asks.
8. Then stop and report the note's line count and sha256, and
   every place where the revised note departs from the note
   ruling E read, beyond filling its marks. No file of the
   repository changes before planning's word.

## Planning ruling W: P4's note read, the date, the word (2026-12-24)

The doc commit 59d5e63 holds the spec and the roadmap with
planning's hashes (68 ahead of origin 6f23cdd, tree clean).
The revised note is 659 lines, sha256 610f4755..., with no
home or scratch path; planning read it whole.

The maintainer gave the date on 2026-12-24: 0.4.0 is dated
2026-12-26.

1. The note is accepted with its eight departures. Of the 89,
   72 are proved by the Excel record and 17 are not named as
   proved, the 17 of V 2. Planning checked the counts of
   `INDIRECT`, `RATE`, `IRR`, `DCOUNT` and `TIMEVALUE` against
   the logged run's lines.
2. The comparison script's next sentence changes as the note
   proposes: the corpus chose those 52 and calls none of the
   other 89.
3. P4's run prints, for each of the 141 functions, its cases
   read, agreeing, differing and refused over the three
   rounds, a case counted once by its latest answer. The
   table's 0.4.0 rows cite that committed output, and the run
   checks each row of the page against it.
4. Round 1's two formulas Excel does not store are added to
   "Formulas Excel does not load", a line each, cited to the
   Excel record: a constant above 9.99999999999999E+307, and
   a number where a database function's database goes.
   `emend-calc` computes both.
5. The word to change the repository is given. First commits:
   the documents, the manifests, the script's two sentences,
   the four comments and the crate's description, as the note
   has them, with the date 2026-12-26; the figures of the
   `ironcalc` rerun stay as they are in the pages for now.
6. Then ONE dry run. It holds what the release run of 0.3.0
   held (`records/logs/m11p6-p4`), at 0.4.0: the gate, the
   tests on both targets, the budget and the two sizes at the
   release's manifests, the packaging of both crates, and the
   checks of the documents against their records. It adds the
   output of item 3 and the `ironcalc` rerun at this code. A
   size that is not the one the pages cite is a finding.
7. After the dry run, one commit puts the rerun's figures and
   its record's name into the pages, and the stop report
   follows with the independent check. No logged run before
   planning's word.

## Planning ruling X: P4's dry run, the sizes, the rerun (2026-12-25)

Read from primaries at 3016f98 (78 ahead of origin 6f23cdd,
tree clean, nothing pushed): fda2130 holds the spec alone
with planning's hash; nine commits follow, each message ASCII
with the trailer alone. Planning read the diff of every
changed file but the calculation page's tables, which the
independent check compared row by row. The stop report (155
lines, sha256 b8d2199f...) holds the check verbatim. The dry
run's log, at d9a9cb5: 5345 lines, sha256 eea7afa9..., 203 as
expected, 0 not, 12 FINDING lines, exit 1, 0 home paths.

1. The five sizes. At the 0.4.0 manifests the core's budget
   is 456360, 2392 under the ceiling; `autofit` 103960, and
   53856 over a build with read; `numfmt` 52528; `emend-calc`
   481428 with `recalculate` and 332940 without. The pages
   take these figures, say "at the 0.4.0 manifests", and cite
   P4's record. For the budget the pages keep the sentence
   that it was 456344 at 998594b, with the 0.3.0 manifest,
   and say that the manifests' change alone moves it by 16
   bytes: the implementing session built one source with both
   manifests. The cause of the other four is said to be
   untested.
2. The comparison with `ironcalc`. The dry run's rerun ran
   beside other work on a loaded machine, and its largest
   wall time is `ironcalc`'s, so the pages would hold a time
   that may be raised to the other library's cost. It is run
   once more, alone: no other lane, no cargo and no container
   of either session beside it, at the commit of item 3. That
   run's record is the one the pages cite. The dry run's
   record is kept in P4's record and named as replaced, with
   this reason.
3. Before that rerun, one commit: the script writes the
   record's title for this spec and phase where it says
   "specs/0067 P1"; and the changelog's moved bullet says
   that the comparisons changed no library code, where it
   says "No library code changed".
4. Then a commit that holds the rerun's record and its log,
   and the per-function output of W 3 from the dry run, under
   records/logs/m12p4-p4, so that the pages cite files in the
   tree. Its message lists each file's sha256.
5. Then one commit of the pages: item 1's figures, and the
   rerun's figures and record name.
6. The driver's three changes are accepted, with a fourth:
   the logged run leaves `ironcalc` out, and checks the pages
   against the committed record of item 4 and the
   per-function file byte for byte against its own output.
   The driver's checks may be tried with the slow parts
   stubbed.
7. Then stop with a short report: the commits, the rerun's
   figures beside the two earlier runs', the machine's load
   at its start and end, and the diff of the pages. No second
   dry run and no independent check at this stop. No logged
   run before planning's word.

## Planning ruling Y: where the pages cite the sizes (2026-12-25)

Given by message on 2026-12-25 while the comparison's rerun
ran and the tree was not to move, and written here after it
ended.

1. X 4's commit also holds README.md under
   records/logs/m12p4-p4 and the dry run's log as
   `dry1-run.log`. The README lists its files with their
   sha256, gives the dry run's sizes at d9a9cb5 with the
   log's lines, and names the dry run's `ironcalc` record as
   replaced, with X 2's reason.
2. The pages cite that README for the five sizes. The logged
   run's record extends it.
3. The dry run's `ironcalc` record is kept there too, under a
   name that says it is replaced.

## Planning ruling Z: P4's pages and the word (2026-12-25)

Read from primaries at 35125dd (82 ahead of origin 6f23cdd,
tree clean, nothing pushed): e074e05 holds the spec alone
with planning's hash; 299ff15 changes the script's title and
the changelog's bullet; 022f2b8 holds six record files, each
file's sha256, computed by planning, in its message; 35125dd
changes three pages. Planning read the diff of the pages and
the script whole.

The comparison with `ironcalc`, run alone at 299ff15: 74
checks as expected, 0 not; the load over one minute 0.20 at
its start and 1.35 at its end. Its largest wall time is 2.97
s and its largest peak RSS 300512 kB; the first run's were
3.04 s and 300452 kB, and the replaced run's 3.80 s and
300712 kB. Every count is the same in the three.

1. Accepted: the pages' figures, the sentence on which run
   measured which row, and the record's README.
2. The driver's four changes are accepted; ruling Y's doc
   commit joins its list of commits.
3. The word for the ONE logged run is given: the driver in
   its logged mode at the doc commit that holds this ruling.
   Then the independent check, with rulings V to Z given as
   files, and the record commit, local, which extends the
   README of records/logs/m12p4-p4 and lists each file's
   sha256 in its message. Then stop.
4. A size in the logged run that is not the one the pages
   cite is a finding, as in W 6; the run then stops short of
   the record and planning rules.
5. Nothing is pushed. The close-out's word follows planning's
   verification of the record.

## Planning verification: P4 (2026-12-25)

Read from primaries at fc5bfef (84 ahead of origin 6f23cdd,
tree clean, nothing pushed, the stash list empty).

- 2847df8 holds the spec alone with planning's hash.
- The record commit changes the README of
  records/logs/m12p4-p4 and adds eleven files; each file's
  sha256, computed by planning, is in the commit's message,
  which is ASCII with the trailer alone. The files hold no
  home or mount path, and their one address is the trailer's.
- The logged run, at 2847df8: 4788 lines, sha256 4dcac003...,
  256 checks and controls as expected, 0 not, 0 FINDING
  lines, exit 0, ended 2026-12-25T00:41:32Z. Tests on both
  targets: 59 result lines, 2230 passed; `emend-calc`'s
  library 352. Every size is the one the pages cite: the
  budget 456360, `autofit` 103960 and 53856, `numfmt` 52528,
  `emend-calc` 332940 and 481428.
- The second independent check finds the diff as ruled, the
  log complete and no figure wrong. Its notes on checks that
  test less than their words stay in the record. One is
  taken up by ruling AA: the packaging command's exit status
  is printed and not checked.
- Planning's own scan of the 84 unpushed commits, messages
  and diffs, for the maintainer's address, name, the host's
  account name, a home, mount or scratch path: 0 lines. Each
  commit's author and committer is the public no-reply
  identity.

P4 is done.

## Planning ruling AA: the close-out (2026-12-25)

The release is dated 2026-12-26, so nothing is tagged or
pushed before that day in UTC.

1. The close-out is the section "Close-out push". The range
   is 6f23cdd to the tip, as an exact list printed by the
   driver.
2. The pre mode runs at the tip on 2026-12-26 UTC: the gate,
   the text check of P4 with its figures, the packaging
   commands with each one's exit status checked, the private
   content scan over the whole history, and a check that the
   changelog's date is the UTC date of the run.
3. The driver's pre mode may be tried once before that day,
   at the tip. Its date check then reads that the day has not
   come, and is the one line allowed to.
4. After the pre mode: a stop and the report. Planning reads
   the pre log and gives its word by message, naming the tip.
   The push then needs the maintainer's typed authorisation
   in the implementing session, naming the branch `main` and
   the tag `v0.4.0`. Planning's message is not that
   authorisation.
5. The lightweight tag `v0.4.0` is made on the tip after the
   word and the authorisation, on 2026-12-26 UTC, and one
   `git push origin main v0.4.0` follows. If the UTC date is
   no longer 2026-12-26 at that moment, nothing is tagged and
   planning returns to the maintainer.
6. Then the post mode, the runs of the pushed commit, and the
   record under records/logs/m12p4-close, local.
7. No command names either crate to the registry before the
   maintainer's word for P5 in the implementing session.

## Planning ruling AB: the close-out's trial (2026-12-25)

Read from primaries at 89020b5 (85 ahead of origin 6f23cdd,
tree clean, nothing tagged or pushed): the doc commit holds
the spec and the roadmap with planning's hashes. The trial of
the pre mode: 2968 lines, sha256 36171632..., 482 checks and
controls as expected, 1 not, 0 FINDING lines, 0 home paths.
The one line is the date check, as AA 3 allows. The whole
history at the tip: 1456 commits, 6553 blobs, 0 findings.

1. Confirmed: the packaging is P4's commands 1 to 3, offline.
   The command that names `emend` to the registry is left
   out, under AA 7.
2. Confirmed: the range holds two trailers, of the two models
   the implementing session ran on (9 commits and 76 at the
   trial). The message check accepts either and no other, and
   no session line.
3. This ruling's doc commit joins the driver's list; nothing
   else of the driver changes, and the trial is not repeated.
4. The pre mode proper runs at that tip on 2026-12-26 UTC,
   started by a message from planning or the maintainer. No
   other commit is made before it. AA 4 to AA 7 follow.

## Planning ruling AC: the push word (2026-12-26)

Given by message on 2026-12-26 UTC as a file outside the tree
(42 lines, sha256 404d181c...), because the tip could not move
before the push. Its seven items, as given:

1. Planning read the pre log from primaries: 3002 lines,
   sha256 7c7ea98f..., run 2026-12-26T02:33:12Z to 02:46:10Z
   at c819ec8 with the driver of sha256 b0b494de.... 491 as
   expected, 0 not, 0 FINDING lines, exit status 0. The range
   holds exactly 86 commits in a straight line from 6f23cdd.
   The changelog's date equals the run's UTC date. The gate
   prints nine PASS lines and exits 0. Packaging commands 1
   to 3 exit 0 with 92 and 49 files. The whole history is
   1457 commits and 6554 blobs with 0 findings.
2. Planning's own commands at 2026-12-26T02:48Z: tree clean,
   HEAD c819ec8, 86 ahead, the remote's main at 6f23cdd, no
   `v0.4.0` tag locally or on the remote. Planning's own scan
   of the 86 commits, messages and diffs, for private
   strings: 0 lines for each pattern. Every commit carries
   the public no-reply identity. No session line. Trailers: 9
   and 77, as ruling AB accepts.
3. The word: `main` at
   c819ec848e2b70f8d6b43c8c216c941c6b8b1b50 may be pushed with
   the lightweight tag `v0.4.0` on that commit, by one
   `git push origin main v0.4.0`, once the maintainer has
   typed the authorisation in the implementing session naming
   `main` and `v0.4.0`. The word is not that authorisation.
4. The word holds only while HEAD is c819ec8, the tree is
   clean, the remote's main is 6f23cdd and the UTC date is
   2026-12-26. All four are checked by command immediately
   before the tag. If any fails, nothing is tagged or pushed
   and the session reports.
5. Then the post mode once, and the record under
   records/logs/m12p4-close with the pre log and the post
   log. The record leaves out the raw files that hold a home
   path (pre/pkg-3, pre/lane-packaging), or takes them only
   scrubbed; the record commit's scan covers every file.
6. The first check's weak point a (the packaged README is
   compared with the commit and not read from the crate file)
   is taken up in P5: the read-back also compares each
   published crate's README.md and src files with the tagged
   commit's tree, by hash. Its points b to g change nothing
   before the push.
7. No registry command before P5.

## Planning verification: the close-out (2026-12-26)

Read from primaries at 6928fe0 (1 ahead of origin c819ec8,
tree clean) from 2026-12-26T05:16Z.

- `git ls-remote origin`: main and `refs/tags/v0.4.0` are
  both c819ec848e2b70f8d6b43c8c216c941c6b8b1b50. The tag's
  object is a commit, so the tag is lightweight. The five
  older tags are unchanged.
- The `ci` run 51899499438 and the `msrv` run 51899499382, on
  the pushed head, ended in success.
- push-output.txt: the command started at 04:41:16Z and ended
  at 04:54:01Z. It prints "four conditions hold", the hook's
  two scans (86 commits, 4111 blobs, 0 findings; 1457
  commits, 6554 blobs, 0 findings), one fast-forward of main
  from 6f23cdd and the new tag. The record's README quotes
  the test of the conditions; the single readings are not
  printed, as the second check notes.
- The maintainer's authorisation was typed in the
  implementing session before the command. The README quotes
  it; the second check read it in that session's transcript
  at 04:41:12Z. Planning did not read that transcript.
- The post mode, once: 2661 lines, sha256 11ea5073..., run
  04:57:21Z to 05:10:20Z, 465 checks and controls as
  expected, 0 not, 0 FINDING lines, exit 0, 0 home paths.
- The record commit adds nine files under
  records/logs/m12p4-close. Each file's sha256, computed by
  planning, equals the one in the commit's message, which is
  ASCII with the trailer alone. The nine files hold no home,
  mount or scratch path, no address and no byte outside
  ASCII. The raw files pre/pkg-3 and pre/lane-packaging are
  left out. The privacy scan of the commit: 0 findings.
- The second independent check finds no figure, hash or time
  wrong. Its notes stay in the record.

The close-out is done. 0.4.0 is tagged and pushed. The record
6928fe0 is local until the next push.

## Planning ruling AD: P5 (2026-12-26)

P5 runs as `specs/0066` P5, with one addition from AC 6.

1. The maintainer publishes `emend` 0.4.0 and then
   `emend-calc` 0.4.0 from their own terminal, at the tag
   `v0.4.0`. No session holds a registry token or runs a
   command that publishes.
2. The implementing session starts the read-back only on the
   maintainer's word in that session that both are published.
3. The read-back takes each crate file from the registry and
   compares it with the packaged files of the tagged commit,
   as the 0.3.0 driver did, at 0.4.0.
4. Added: for each crate, the README.md and every file under
   src in the crate file are compared by sha256 with the same
   paths in the tree of `v0.4.0`.
5. One dry run with its negative controls, then one logged
   run, the independent check, and the record under
   records/logs/m12p4-p5, local. A file that holds a home
   path is left out or scrubbed.
6. A difference between a published file and the tag is a
   finding and a stop. Nothing is published again by a
   session.

## Planning ruling AE: the word for P5's read-back (2026-12-26)

The maintainer published both crates on 2026-12-26 from their
own terminal, from a checkout of the tag `v0.4.0`, and told
the planning session so. The implementing session's context
had been cleared, and the maintainer directed planning to
pass the word on.

1. AD 2 is changed for this one case: the maintainer's word,
   given in the planning session and passed on by planning's
   message, starts the read-back. The read-back only reads
   from the registry and writes a local record, so it needs
   no authorisation of the kind a push needs.
2. Planning read the registry's index on 2026-12-26: `emend`
   0.4.0 with checksum 79f63828... and `emend-calc` 0.4.0
   with checksum d2eebd2e..., neither yanked. The read-back
   prints both checksums in full and compares each with the
   crate file it fetched.
3. AD 1 and AD 3 to AD 6 stand. No session publishes, yanks
   or holds a token.

## Planning verification: P5 (2026-12-26)

Read from primaries at b25a335 (4 ahead of origin c819ec8,
tree clean, nothing pushed).

- b034b56 holds the spec alone with planning's hash.
- The record commit adds fifteen files under
  records/logs/m12p4-p5. Each file's sha256, computed by
  planning, is in the commit's message, which is ASCII with
  the trailer alone. The files hold no home, mount or scratch
  path and no byte outside ASCII. Their token and key lines
  are the checks that none is set.
- The two logged runs, at b034b56, each end with 0 FINDING
  lines, 0 STOP lines, 0 checks not as expected and exit 0.
- Planning fetched both crate files itself. `emend` 0.4.0:
  832624 bytes, sha256 79f63828..., the index's checksum.
  `emend-calc` 0.4.0: 235062 bytes, sha256 d2eebd2e..., the
  index's checksum.
- Planning compared every file of both crate files with the
  tree of `v0.4.0` by sha256. `emend`: 93 files; 88 equal the
  same path, README.md equals the tag's root README.md, which
  the manifest names, and Cargo.toml.orig equals the tag's
  manifest. `emend-calc`: 50 files; 46 equal the same path,
  and Cargo.toml.orig equals the tag's manifest. The other
  three of each (Cargo.toml, Cargo.lock,
  .cargo_vcs_info.json) are written by cargo. Each
  .cargo_vcs_info.json names c819ec848e2b70f8d6b43c8c216c941c6b8b1b50.
  README.md and src: 79 of 79 and 43 of 43.
- The independent check's verdict is PASS. Its notes stay in
  the record.

P5 is done. The published files equal the tagged commit's.

## Planning ruling AF: P5's departures and two points (2026-12-26)

1. Accepted: two dry runs where AD 5 says one. The first
   stopped at a control carried from 0.3.0 that could not
   work at this tag, whose hash ends in the digit the control
   plants. The control was fixed and named, and both dry runs
   are in the record. The logged runs ran once.
2. Accepted: the generic user agent, and the runs of the two
   crates at the same time.
3. The four negative logs print the build account's user and
   group name in archive listings. That name is a generic
   word and no person's name, and 0.3.0's pushed logs print
   it too. The logs stay as written.
4. The check's points 1a to 1d, weak points of the script,
   change nothing. They are carried to the next release's
   read-back driver.

Part 4 is done, and with it Milestone 12. The local commits
6928fe0 to b25a335 go out with the next push.

## Planning ruling AG: the records' push (2026-12-26)

The maintainer asked on 2026-12-26 for the local commits to
be pushed. They are records and planning's documents: the
range from c819ec8 touches only records/logs/m12p4-close,
records/logs/m12p4-p5, this spec and ROADMAP.md.

1. The range is c819ec8 to the doc commit that holds this
   ruling, six commits in a straight line. No code, manifest
   or page changes, so the full close-out driver does not run
   again.
2. Before the push, at that tip, by command: the tree clean,
   the remote's main at c819ec8, the six commits listed, the
   files they touch listed and all under the four paths
   above, each message ASCII with the trailer alone, and the
   privacy scan of the range with 0 findings.
3. Planning runs its own scan of the range and gives its word
   by message, naming the tip. The push needs the
   maintainer's authorisation typed in the implementing
   session, naming `main`. Planning's message is not that
   authorisation.
4. One `git push origin main`. No tag, no force. If any
   reading of item 2 fails, nothing is pushed.
5. After the push the session reads the remote's main and the
   `ci` and `msrv` runs of the pushed head, and reports by
   message. No record commit follows; planning writes the
   result into the next spec's facts.
