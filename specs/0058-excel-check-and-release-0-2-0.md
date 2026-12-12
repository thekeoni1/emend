# 0058: the Excel check, the documents and the release of 0.2.0

Status: APPROVED 2026-12-10 (decisions 1 to 3, each A).
Milestone 10, part 5. Working spec; rulings are appended below.

## Goal

Release 0.2.0: reference repair and autofit, each behind its
feature, checked once in desktop Excel before the publish
(Milestone 10, decision 5). Two core findings of parts 3 and 4
are fixed first. The documents say what the core does not do,
what the features add and what they leave.

## Facts at drafting (HEAD 4b0a364)

- origin `main` is e4b213b; 4b0a364 is local and goes with this
  part's push. The manifest reads 0.1.2. Tags v0.1.0, v0.1.1,
  v0.1.2.
- Sizes: format probe 989480; core budget 456264 under the
  ceiling 458752; autofit 103276 over the core, 53220 over a
  build with `read`.
- No Excel on the development machine; the Windows host's
  PowerShell is reachable (corrected by ruling D 3). The
  opener `scripts/excel-check-open.ps1` and the template
  `records/excel-check-template.md` stand from Milestone 7.
- Finding 1 (`specs/0056` ruling D 2): the core refuses, as a
  new name, some sheet name it accepts on reading.
- Finding 2 (`specs/0057` ruling H 5): the shared strings reader
  takes a part whose root element is not closed.
- Reference repair does not move table ranges or drawing and
  chart anchors when rows or columns shift.

## Decisions (maintainer, 2026-12-10)

1. A. The Excel check runs on a generated, fictional set with a
   checklist. No corpus workbook goes to the Excel machine.
2. A. Both core findings are fixed in this part, before the
   check.
3. A. Table ranges and anchors under a row or column shift are
   documented as a limit of 0.2.0 and are a candidate for a
   later milestone.

## The two core fixes (P1)

P1 opens with a measurement and a stop, before any fix.

- Finding 1. A tool mode counts, over the corpus, every sheet
  whose own name the core refuses as a new name, by the rule
  that refuses it. Rule keys and counts only; no name is
  printed. Planning then rules which rules change. The intent:
  a name the core reads, and Excel itself would hold, is
  accepted as a new name; a rule Excel enforces stays.
- Finding 2. The shared strings reader refuses a part whose
  root is not closed, with the error the core already gives for
  a part that ends early. The implementing session reads every
  other part reader for the same behaviour and reports which
  share it; planning rules on those at the stop.
- After the fixes: unit tests for each, both ways; the corpus
  passthrough and the rename run of part 3 again, with no new
  refusal and, for finding 1, the second-call refusals at 0 or
  each explained by a rule that stays; the core budget measured
  again at the fixing commit, under the ceiling; a size record.

## The set, the scripts and the stage (P2)

A tool generates the set; every value in it is fictional. For
each case the stage holds the input and emend's output. Cases:

Repair, sheets:
1. A rename where formulas, a defined name, a rule, a chart
   series and a hyperlink location name the sheet; one new name
   needs quotes, one does not, one old name was quoted.
2. A removal where a formula holds a cell reference, an area, a
   three-dimensional reference and a mixed expression on the
   removed sheet; a defined name points into it; a chart series
   reads from it.

Repair, rows and columns:
3. Insertion and deletion of rows and of columns with
   references above, inside and below; one area cut; one
   reference wholly deleted; a whole-row and a whole-column
   reference.
4. A conditional format and a data validation whose first cell
   is deleted while the range survives.

Autofit, one workbook per default font (Calibri 11, Arial 10,
Aptos Narrow 11), each column fitted by emend:
5. Text: short, long, bold, indented at levels 1 and 3, in each
   of the five families and in one substituted name.
6. General numbers: integers, long decimals, a value below
   1E-4, a negative value, a value past 11 characters.
7. Rendered formats: fixed with separators, percent, currency,
   a date, a time, a negative date serial, text format.
8. A merged cell, a wrapped cell and a rotated cell beside
   plain ones.

Core:
9. A workbook holding a sheet with the reserved name the core
   refuses as a new name (ruling A 1), unedited.

The opener gains two modes by a numbered change. Nothing is
saved on the Excel machine in any mode.

- Read mode. Opens each output and writes, per case, the
  formula text and shown value of the listed cells, the defined
  names, the rule formulas and ranges, the hyperlink locations
  and the chart series formulas, as Excel holds them after
  opening.
- Excel-does-it mode. Opens each input, makes the same edit
  through Excel (rename, delete sheet, insert, delete), reads
  the same items, and closes without saving. For the autofit
  workbooks it reads each column's stored width, asks Excel to
  fit the column, and reads the width again.

A repair prompt stops the run at that file as the template
says. The checklist file in the stage lists what only the eye
can see, each with one line to fill: each hyperlink followed
reaches the renamed sheet; each chart draws; no cell shows a
run of number signs in a fitted column except the negative
date; the removed-sheet formulas show an error value.

The stage is `<corpus>/work/excel-check-m10-<utc-date>/` with
its zip beside it; the zip's bytes and sha256 are printed. The
set is generated and fictional, so the read mode's output may
hold its texts. The scripts cannot be run here; the by-hand
fallback of the template stands for any step a script fails,
and such a failure is recorded, not a finding against emend.

## The maintainer's check and the record (P3)

As `specs/0044` "The maintainer's check (P2)": the zip carried,
Excel closed, the opener run in its three modes, the checklist
filled, the results files and the machine section brought back
under the stage. Planning assembles
`records/excel-check-m10-<utc-date>.md`; the implementing
session writes it byte for byte and commits it with the logs.

A tool compares the two modes' results per item.

Gate (each stops the part for the maintainer's choice, fix or
document as a limit):
- a repair prompt or a refusal on any output;
- a formula, name, rule, hyperlink or series that Excel reads
  to a different target than Excel's own edit gives;
- a fitted column that shows number signs, or is narrower than
  Excel's own fit by more than one digit width.

Recorded, gating nothing: a difference in text alone with the
same target (quoting, `#REF!` forms); a column wider than
Excel's fit; a width within one digit width. Each is counted by
cause, and the documents state the ones a caller would notice.

## The release texts and the manifest (P4)

- The manifest and the lock read 0.2.0; the feature list is
  checked against the documents.
- `README.md`: "Out of scope by design" is rewritten as what
  the core leaves out and what the features add; the limits
  include decision 3 A, the one-edit rule, pending edits unseen
  by autofit, the fonts' substitution, and the Excel record's
  sentence citing the record by name.
- `CHANGELOG.md`: "## 0.2.0 (<date>)" above the unchanged
  entries: reference repair for rows, columns and sheets;
  autofit; the two core fixes; the MSRV if it moved.
- The crate documents agree with the README; the docs build
  with every feature and with none.
- The packaging dry run as `specs/0053` P1; the sizes printed
  beside their records.

## Close-out push

As part 4's driver with the tag: the range from e4b213b as an
exact list, the lightweight tag `v0.2.0` on the tip created
after the pre checks pass, one `git push origin main v0.2.0`
after planning's word and the maintainer's typed authorisation
naming the branch and the tag, the whole-history private
content scan at the tag, the runs of the pushed commit, the
post mode, the record under `records/logs/m10p5-close`.

## The publication and its verification (P5)

As `specs/0053` P2 with 0.2.0: the maintainer publishes from a
clean clone of `v0.2.0` with their own token, which no session
sees. The read-back compares the crate file with the index,
every packaged file with the tag's tree, and the file modes
with 0.1.2's (ruling C 4 there); 0.1.0 to 0.1.2 still listed
and not yanked. The announcement held since Milestone 9 is then
the maintainer's to release.

## Acceptance

- Both fixes tested; no new refusal over the corpus; the core
  under its ceiling.
- The Excel record committed, its gate items all passed or each
  decided by the maintainer.
- The documents cite only records that exist.
- `v0.2.0` pushed, the runs green, the history scan at 0
  findings, the publication read back equal.

## Phases

Each phase as `specs/0001` "Rules for every phase". Target root
`<home>/.cache/emend-build/m10p5-pN/target`.

| Phase | Content | Status |
| --- | --- | --- |
| P1 | doc commit (this spec, `specs/0057`, `ROADMAP.md`); the measurement and a stop; the two fixes; tests; corpus runs; size record | DONE 2026-12-10 (fix b6bbf20, tests ee37a68, record 41f61e4, local; budget 456360) |
| P2 | the generator, the opener's two modes, the comparison tool, the checklist, the stage and its zip | DONE 2026-12-11 (code bf9a956 and 9ff0c89, record 59808e7, local; 13 outputs, 353 items) |
| P3 | after the maintainer's check: the record, the comparison, the gate items | DONE 2026-12-11 (two rounds; record 7dc860c, `records/excel-check-m10-2026-12-11.md`; no repair in round 2, each gate item fixed or decided) |
| P3a | the removal's forms as Excel writes them, the autofit General rule, the set generated again (ruling H) | DONE 2026-12-11 (code 95aded1, a023d65, 81df77a, 78faaee; record 955c26b; budget 456360 unmoved) |
| P4 | the manifest, the README, the CHANGELOG, the crate documents, the packaging dry run | DONE 2026-12-12 (version a89ad81, texts 8cfdf2d, record f19d76c, local; budget 456360, `refs` 58332, `autofit` 104040 and 54000; 87 files packaged) |
| Close | the close-out push with the tag `v0.2.0`, carrying 4b0a364 | DONE and PUSHED 2026-12-12 (e4b213b..fcc7310, 28 commits, tag `v0.2.0` lightweight on fcc7310; `ci` 48918946153 and `msrv` 48918946141 success; whole history 1077 commits, 5103 blobs, 0 findings; record a5604e0 local; ruling O) |
| P5 | the publication verified, file modes compared | DONE 2026-12-12 (doc 33b91e2, record ca5bb10, local; 88 of 88 files, 85 equal to the tag and 3 written by cargo, 0 findings; 85 files mode 0755 against the tag's 0644, as 0.1.2's, ACCEPTED by the maintainer 2026-12-12, no 0.2.1; rulings P) |

## Out of scope

Table ranges and anchors under a shift (decision 3 A); an
overlay of pending edits for autofit; calculation (Milestone
11); any corpus workbook on the Excel machine.

## Planning ruling A at P1's stop (2026-12-10)

Read: the doc commit f4e5c74 (three hashes as briefed), the
tool commit 1fbcbd9, `Stream::next` in the core's XML module,
and the measurement: 39 workbooks, 112 sheets, 111 accepted, 1
refused, under the rule key history.

1. Finding 1 closes with no change to the core. The one refusal
   is the reserved name, a rule the core keeps because Excel
   refuses that name for a sheet a user names. What Excel does
   with a workbook that already holds such a sheet is asked in
   the Excel check: the set gains a case 9, a generated
   workbook with a sheet so named, opened in read mode, and the
   record states the outcome. The control's `not_xml` rule was
   not exercised; that is noted in the log's README and is no
   failure.
2. Finding 2 is fixed in one place. `Stream::next` counts open
   elements and, at the end of input with one still open,
   returns the error the core gives for a part that ends early.
   A stream always starts at a part's first byte, so the count
   starts at 0. The readers that return before the end keep
   their behaviour. The rewriters then refuse an unclosed input
   instead of writing an unclosed part.
3. The wrong comment in `rewrite_part` is corrected in the same
   commit.
4. Tests: the stream alone on an unclosed root, an unclosed
   child and a closed document; one whole-part reader and one
   rewriter on a planted part, each refusing; a head-only
   reader on the same part, still answering.
5. The driver: the gate; the planted-part experiment as a
   check, eight parts, each read refused; the corpus
   passthrough and part 3's rename run with no refusal that
   the records of part 4 do not hold (a new refusal is a
   FINDING and a stop, since it is a corpus part with an
   unclosed root); the sheet name counts as measured; the core
   budget at the fixing commit against the ceiling 458752, with
   a size record; the README's limits unchanged unless a
   sentence there says the reader is lenient.
6. Then the dry run, the stop, planning's word, one logged run,
   the record under `records/logs/m10p5-p1`.

## Planning ruling B, the word for P1's logged run (2026-12-10)

Given by message before the logged run and written here after
the record commit. Read: the doc commit fdc38f7 (hash as
briefed), the fix b6bbf20 and the test commit ee37a68, the
driver in full (sha256 4328a983...), and the dry run: 97 as
expected, 0 not, 0 findings.

1. The fix is as ruled. The count saturates at 0 on an end tag;
   after the refusal the stream is done.
2. A stray `<` in text, which the parser reads as a tag that
   swallows the root's end tag, is now refused. `specs/0009`
   "Planning rulings during P1", item 2, accepted it; this
   ruling supersedes that item for this class and for the
   element left open. The other two classes there stand.
3. The planted-part check as a test of eight parts is accepted
   in place of a driver step.
4. "The corpus passthrough" of ruling A 5 is the runs that read
   and rewrite through the stream: part 3's rename and removal,
   part 2's round trip on both axes, part 4's fit and survey,
   each byte-identical to its record.
5. The driver's two comments that say six commits on 4b0a364
   mean five there and six on e4b213b. The driver is not
   changed for it; the log's README says so.
6. The core budget is 456360, 96 more, 2392 under the ceiling.
   The size record is written from the logged run's figures.
7. One logged run at ee37a68.

## Planning verification of P1 (2026-12-10)

Read from primaries, not from the report.

- The logged run, once, at ee37a68 with the driver 4328a983...,
  which the log prints: 97 lines as expected, 0 not, 0
  findings, exit status 0.
- The log's figures: the gate's nine steps; the core's tests
  546 and 1382 on both targets; the six corpus outputs each
  byte-identical to its record; sheet names 112, 111, 1; the
  format probe 989576, the budget 456360, 2392 under the
  ceiling.
- The record commit 41f61e4: five files under
  `records/logs/m10p5-p1` and the size record
  `records/size-m10p5-2026-12-11-ee37a68.md`; no home path, no
  byte outside ASCII, the one trailer line; the names file
  holds ids, rule keys and counts. Planning's privacy scan
  over ee37a68..41f61e4: 1 commit, 0 findings.
- No document was changed for the new size. The README's two
  sentences that cite 456264 are P4's: both then cite the new
  record.
- The independent check answered yes with gaps, partly,
  partly. Its points stand as the log's README lists them. Two
  go forward: the budget is measured again at the release
  manifest in P4, and the tool's name-rule keys are tied to the
  tool's own message table, which is accepted for a survey
  tool.

P1 is DONE. Local and unpushed: 4b0a364 through 41f61e4, seven
commits on origin's e4b213b.

## P2: the brief's points (planning, 2026-12-10)

1. The doc commit holds this spec and `ROADMAP.md`, rule GN.
2. The generator is a tool in the workspace, not published. It
   builds each input through emend's own calls from the
   new-workbook template, then makes the edit and writes the
   output. A case emend's calls cannot build is a stop with the
   case named; no hand-made binary fixture.
3. Two generations give byte-identical files; the driver checks
   it by sha256.
4. The stage holds a manifest, one line per item to read: case,
   file, the edit as the opener is to make it, sheet, cell or
   item kind. The opener's two new modes read the manifest and
   hold no case of their own. The open mode that stands is
   unchanged. The opener turns alerts off, saves nothing and
   closes each workbook without saving.
5. The results are tab-separated: case, item, the text Excel
   holds, the value shown; for a width, the stored width and
   the width after Excel's own fit.
6. The comparison is a script with a test: per item, equal or
   differs between the two modes; per column, the difference in
   digit widths. It classes nothing further; planning classes
   the differences in P3.
7. The driver, without Excel: the gate; the generator's tests;
   the two generations; every output opened in LibreOffice
   headless; in every output the entries the edit does not
   touch byte-identical to the input's; the stage holding
   exactly the listed files; the zip's bytes and sha256; the
   scripts' text scans. The opener cannot be run here and the
   log says so.
8. The checklist is plain text, one line to fill per item.
9. Dry run, stop, planning's word, one logged run, the record
   under `records/logs/m10p5-p2`, stop. Then the maintainer's
   check.

## Planning ruling C in P2 (2026-12-10)

The template holds one default font and no call changes it; no
call gives a sheet the reserved name. Read: the doc commit
30108d0's two hashes.

1. For the two autofit workbooks whose default font is not the
   template's, and for case 9, the generator may pass a part
   through `Package::replace_part`. The part is the template's
   own bytes with one recorded substitution: the default font's
   name and size in the styles part, or the sheet's name in the
   workbook part. The generator's test checks that the part
   differs from the template's there and nowhere else. Nothing
   else is written by hand. No core call is added.
2. The manifest marks those three inputs as built by
   substitution, and the record says so.
3. The opener opens each workbook with alerts on, as the
   standing mode does, so a repair prompt stops the run at that
   file. It turns alerts off for the edit alone, reads, closes
   without saving, and turns alerts on again. Point 4 of the
   brief is read so.

## Planning ruling D, the word for P2's logged run (2026-12-10)

Given by message before the logged run and written here after
it was interrupted (ruling E). Read: the two doc commits'
hashes, the opener in full, the comparison script in full, the
generator's structure and its substitutions, the driver, the
dry stage's manifest and checklist, and the second dry run: 107
as expected, 0 not, 0 findings.

1. The set, the manifest, the opener's two modes, the
   comparison and the checklist are as briefed. The manifest
   holds no quote character, which the opener's reading of it
   needs.
2. The manifest lists every width of a workbook before its
   cells, so in the Excel mode a cell's shown text is read
   after Excel's own fit. The comparison of shown texts rests
   on that order; the log's README says so.
3. The fact "no PowerShell on the development machine" is
   corrected: the Windows host's is reachable. The maintainer
   allowed, by answer to planning on 2026-12-10, one parse-only
   check of the opener by that PowerShell's own parser, which
   runs nothing and writes nothing on the host. It is made once
   before the logged run, outside the driver; its output, with
   the opener's sha256, goes into the record with no path in
   it. An error it reports is a stop, a fix, a new commit and a
   new dry run.
4. With no parse error: one logged run at 9ff0c89 with the
   driver 905a9c64..., the stage under the corpus's work
   directory.

## Planning ruling E: the interrupted run and build space (2026-12-11)

The machine shut down while P2's logged run was in its gate.
The implementing session ended with it. The parse check's
output stands under the phase directory; the run directory
`logged` holds a partial log and no summary.

1. The interrupted run is no result. Its directory is moved to
   `logged-interrupted` under the phase directory, kept, and
   named in the log's README with the cause. The logged run is
   then made once more at 9ff0c89 with the same driver. This is
   not a rerun of a failed check: no check of that run printed
   "no" before the stop, which the README shows by the partial
   log's own lines.
2. On the maintainer's request to planning, planning removed
   seven cargo target directories under the two phase
   directories of this part and cleaned the repository's own
   target, 31 GB, logs and scripts kept. The list is in
   `<home>/.cache/emend-build/reclaim-2026-12-11/`.
3. Standing rule from here on, for every driver:
   - a dry run and a logged run each build into their own run
     directory as before, and the driver's last step, after the
     summary's figures are read, removes that run's `target` by
     `rm -r "${TARGET:?}"`, printing its size first;
   - a phase directory keeps no `target` of its own after the
     phase's record commit;
   - before building, the driver prints the free space of the
     file system that holds the phase directory and stops if it
     is under 40 GB.
   For P2's second logged run the driver is unchanged, so the
   implementing session removes that run's `target` by hand
   after the record commit, by the same form, and says so in
   the report. The rule enters the drivers from P3.

## Planning ruling F: the run with the wrong corpus argument (2026-12-11)

The second logged run, at 9ff0c89 with the unchanged driver,
ended 106 as expected and 1 not: "the corpus's 39 workbooks
were hashed", which printed 2. The implementing session passed
the corpus's parent directory as the corpus argument. Planning's
brief named no path and so shares the cause. No check of emend
failed. Planning read the log's lines 1444 to 1449 and its
summary (sha256 305438df...).

1. The run is a recorded finding of the invocation, not of
   emend. Its directory is moved to `logged-wrong-corpus` under
   the phase directory and kept. Its stage and zip are moved,
   not removed, into `superseded-2026-12-11` beside them under
   the work directory; they are not carried to the Excel
   machine.
2. The fix is the argument: the directory that holds the 39
   workbooks. Before the next run the implementing session
   prints the count of files directly under the argument it
   will pass and goes on only at 39.
3. One more logged run is then allowed, with the fix named in
   the log's README beside both earlier runs. This is the rule
   "a failing run is a finding to record, then fix, then run
   again with the fix named", not a run repeated until it
   passes.
4. The `target` of the wrong run is removed by the form of
   ruling E 3 before the next run starts.

## Planning verification of P2 (2026-12-11)

Read from primaries, not from the report.

- The third logged run, at 9ff0c89 with the driver 905a9c64...,
  which the log prints: 107 lines as expected, 0 not, 0
  findings, exit status 0. The corpus check reads 39.
- The zip under the work directory: 131652 bytes, mode 600,
  sha256 f02a675d..., which the log's line states and the file
  has. The earlier run's stage and zip stand in
  `superseded-2026-12-11`.
- The staged opener is the repository's at HEAD (684deed7...),
  the one the parse check read: 0 errors, with a control of 3.
- The record commit 59808e7: twelve files under
  `records/logs/m10p5-p2`, no home path, the one trailer line.
  Planning's privacy scan over 9ff0c89..59808e7: 1 commit, 0
  findings. The manifest is committed under a text name, since
  the hygiene step refuses its own extension.
- No `target` stands under the phase directory.
- The independent check answered yes, yes, partly. Its points
  stand as the README lists them.

P2 is DONE. Local and unpushed: 4b0a364 through 59808e7.

## P3: the brief's points (planning, 2026-12-11)

1. The maintainer carries `excel-check-m10-2026-12-11.zip`,
   runs the opener in read mode and in Excel mode with Excel
   closed, fills the checklist, and brings back
   `results-read.txt`, `results-excel.txt`, the checklist and
   the machine section under the stage.
2. The doc commit holds this spec and `ROADMAP.md`, rule GN.
3. The driver: the results files' hashes and line counts; the
   comparison by `scripts/excel-check-compare.py`; counts by
   result and by kind; every line that is not equal printed in
   full, since the set is fictional; the checklist's lines
   printed. It follows ruling E 3.
4. A stop with that report. Planning classes each difference by
   the gate of "The maintainer's check and the record (P3)" and
   assembles the record; gate items go to the maintainer.

## Planning ruling G: the results and the gate items (2026-12-11)

The maintainer ran the opener in both modes on a laptop and
filled the checklist. The four files stand in the stage:
`results-read.txt` 62c1f2b9..., `results-excel.txt` 353fdf26...,
`checklist-filled.txt` 4d3094a4... and `machine.txt` fc929096...
The staged blank checklist is left as it was.

Dry run d1 of the P3 driver 15da8c5a... at a8b8ddb, read by
planning from its files: 353 rows, 262 equal, 82 differs, 0
missing, 9 error. The log's two lines that read no are driver
defects (point 5).

1. Classing by the gate, from the not-equal lines themselves.
   - GATE: Excel offered a repair on the case 2 output, the
     removal, and could not open it under automation (the 9
     error rows). Two things in it still name the removed
     sheet, both left by 0056's rule on a removal: the cell
     formula `SUM(First:Gone!B2)` and the chart's series 1.
   - GATE by the letter: three hyperlink locations, one per
     rename case. emend's names the new sheet; Excel's own
     rename left the old name. The checklist says all six of
     emend's links reach the sheet.
   - GATE: ten width rows narrower than Excel's fit by more
     than one digit. Numbers B and C in all three fonts (1.15
     to 1.72): emend renders a General number to 10 characters
     and goes to scientific below 1E-4, where Excel's fit shows
     11 characters and `0.0000123` in full. Formats F in all
     three (6.72): the negative date, which Excel shows as
     number signs at any width. Layout F in Calibri (1.14).
   - Recorded only: the other 57 width rows, wider or within
     one digit; the 12 shown-text rows, which follow from the
     widths above.
2. The maintainer's decisions (2026-12-11, each the first
   option put).
   - The removal: five variants of the case 2 output are
     written and the maintainer opens each. The fix follows
     what Excel rejects, by a later ruling.
   - The hyperlinks: emend's behaviour stays and is documented
     as a difference from Excel's own rename.
   - The widths: the General rule of the autofit feature is
     fixed to Excel's, outside the core. The negative date and
     the one indented column are documented.
3. The variants. Each is the case 2 output with the named
   change and no other; every other entry keeps its bytes.
   - V0: unchanged, the control.
   - V1: Main!A5 reads `SUM(First!B2)`, Excel's own form.
   - V1b: Main!A5 reads `SUM(#REF!B2)`.
   - V2: every `c:f` of the chart part that names the removed
     sheet has `#REF!` in place of the sheet name and its `!`.
   - V3: V1 and V2 together.
   They are written by a script under the phase's scripts
   directory, the standard library alone, run by `python3 -I
   -B`. The script checks each variant entry by entry against
   V0 and prints each one's sha256. A zip of the five and a
   five-line sheet to fill (one line a variant: repair or
   clean, and the notice's words) goes beside the stage, mode
   600, never under it and never committed. The script's text
   and the hashes go into the P3 record.
4. Order. The driver's two fixes and the variants first, then
   a stop. The removal fix and the General fix come after the
   maintainer's answer, each as its own change with a dry run,
   and the cases they touch are generated and checked in Excel
   again. P3's logged run and record wait for that.
5. The word on the driver's two defects: the machine section
   is printed with each registered sign written `(R)`, a line
   saying so, and the ASCII check run on that text; the
   checklist control plants its change on the first line that
   begins `case`, found at run time. A dry run d2 follows.

## Planning ruling H: the variants' answer and the two fixes (2026-12-11)

1. The variants. The maintainer opened all five: each was
   repaired, V3 with both changes included, and each notice
   names the same two things, a named range removed from the
   workbook part and a formula removed from the first sheet's
   part. The answers stand beside the variants as
   `fill-in-filled.txt` (00e51e46...). So neither the sheet
   range nor the chart's `c:f` is what Excel named; the form
   `#REF!` followed by an address is.
2. Excel's own delete. The maintainer opened the case 2 input
   in Excel, deleted the sheet and saved; the file stands
   beside the variants (36ec3e6a...), is never committed, and
   its document properties are never read out. Read by
   planning from its parts:
   - the name reads `#REF!`, the whole reference gone;
   - `Gone!B2` reads `#REF!`, `SUM(Gone!B2:B4)` reads
     `SUM(#REF!)`, `Gone!B2+First!B3*2` reads
     `#REF!+First!B3*2`;
   - `SUM(First:Gone!B2)` reads `SUM(First!B2)`, and
     `SUM(First:Last!B2)`, the removed sheet between its ends,
     is unchanged;
   - the chart's `c:f` naming the removed sheet reads `#REF!`,
     the other series unchanged.
3. The maintainer's decision (2026-12-11, the first option
   put): the removal writes all of Excel's forms. This
   supersedes "The rule on a removal" of specs/0056 in three
   places.
   - A reference qualified by the removed sheet becomes
     `#REF!` whole, qualifier and address together, whatever
     the address is (cell, area, whole rows or columns). It
     holds for cell formulas, rule and validation formulas and
     defined names, as before.
   - A reference qualified by a sheet range. Removed sheet
     strictly between the ends: unchanged. Removed sheet at one
     end: that end moves to the neighbouring sheet toward the
     other end, in the workbook's sheet order; when the two
     ends then name one sheet the qualifier is that one sheet.
     Both ends the removed sheet: `#REF!` whole. Quoting
     follows 0056's rulings A and B. Excel was seen on the
     first two forms alone; the others are inferred and the
     set asks them (point 5).
   - A chart part's `c:f` naming the removed sheet is
     rewritten by the same rule. Its caches are left.
   Hyperlink locations naming the removed sheet stay as 0056
   left them, counted. The shift's form of 0055, the sheet
   name before `#REF!`, is unchanged: Excel opened it clean.
4. The General rule of the autofit feature (ruling G 2). Excel
   fitted `9.87654321098765` as `9.876543211`, `0.0000123` and
   `0.00004567` in full; emend rendered 10 characters and went
   to scientific. The implementing session states the rule it
   will write, with its source, before coding it, and tests it
   on these three values.
5. The set. Case 2's input gains formulas for the inferred
   forms: a range starting at the removed sheet, a range of
   the removed sheet alone, a whole-column reference and a
   rule or validation formula naming it. The Numbers sheet
   gains General probes: a negative, twelve and more integer
   digits, a value below 1E-9, one at 11 characters exactly.
   The whole set is generated again under a new stage name and
   the maintainer runs both modes and a checklist once more.
6. Shape. One phase, P3a: the doc commit by rule GN; the
   removal change and the General change as two commits with
   their tests; the set's additions; a driver on P2's lines
   (host and i686 tests, the set, LibreOffice opening every
   output, the stage and zip) that also measures the format
   probe, so the budget is shown unmoved, and the `refs` and
   `autofit` costs; a dry run; a stop; planning's word; one
   logged run; the record. The corpus removal runs of 0056 P3
   are history and are not rewritten; the driver runs the
   removal over the corpus again and prints counts alone.
   P3's own logged run and record follow the second check and
   cover both rounds.

## Planning ruling I: P3a's design (2026-12-11)

The doc commit d3604d5 holds both files at the hashes sent.
The design note of the first stop is accepted as written, with
these points.

1. A span qualified by the removed sheet that is not a
   reference (a sheet-scoped name, an error literal, a call):
   `#REF!` whole, the one rule. Inferred, not seen in Excel;
   the set asks it with a name scoped to the removed sheet and
   one cell that uses it.
2. The sheet order for a range's moved end counts worksheets
   alone when the sheet list already tells a worksheet from a
   chartsheet or a dialog sheet; an end never moves onto a
   sheet that holds no cells. If telling them apart needs a
   new read, the plain order is used and the report says so.
   Inferred either way, and not asked of Excel in this set.
3. The General rule as the note states it, rules 1 to 5. Rule
   4's cut and the eight predictions are inferred; the second
   check answers them, and a prediction Excel contradicts is a
   finding, fixed with the fix named.
4. Both 11-character probes are in. The set's additions are as
   the note lists them, with point 1's name and cell and the
   one new checklist line.
5. The negative date and the indented column are documented in
   P4, not here.
6. A chart rewrite alone does not set `fullCalcOnLoad`, as
   proposed. The report's counts are renamed as proposed and
   the crate's documentation follows in the same commit.
7. This ruling is committed by rule GN before the first code
   commit, so the tree is clean for the dry run.

## Planning ruling J: P3a's second stop and the word (2026-12-11)

Read by planning: the driver 1b7d73c6... in full, the dry log
fff1cbf5... (186 as expected, 0 not, 0 findings; the probe
989576, the budget 456360 unmoved; `refs` 58332, 2720 over its
record; `autofit` 104040 over the core and 54000 over `read`),
and the diffs of the removal rule, the package pass and the
General rule.

1. One addition before the run: case 2's input gains
   `SUM(Gone!B2:Gone!B4)`, two references to the removed sheet
   joined by the range operator, which the rule writes as two
   `#REF!` with the colon between. Whether Excel writes and
   accepts that is not known; the set asks it, and the manifest
   and the driver's constants follow.
2. The word for one logged run is given with it, on these
   terms: the driver changes only in its constants for that
   addition, the commit list and the subject; a dry run d3
   reads all as expected with no finding; the diff of the
   driver from d2's is in the report. Anything else is a stop.
3. The set carries the conditional format alone; no validation
   is added, the rule being one call for both.
4. The development build under the phase directory is removed
   after the record commit by the form of ruling E 3.

## Planning verification of P3a (2026-12-11)

Read from primaries, not from the report.

- Six commits on a8b8ddb: d3604d5 and bca3e19 the documents,
  95aded1 the removal, a023d65 the General rule, 81df77a the
  set's additions, 78faaee the cell of ruling J 1 with its
  unit test. The rule writes that cell `SUM(#REF!:#REF!)`.
- The logged run at 78faaee with the driver 53b7ac4f..., which
  the log prints: 190 lines as expected, 0 not, 0 findings,
  exit status 0; gate log 19cc03fe... The driver's lines that
  differ from d2's are the constants ruling J 2 allowed.
- Tests 1389 on the host and on i686. The probe 989576 and the
  budget 456360, unmoved. `refs` 58332, 2720 over its record;
  `autofit` 104040 over the core and 54000 over `read`. The
  size record is `records/size-m10p5-2026-12-11-78faaee.md`.
- The set: 407 items, 25 checklist lines; LibreOffice opened
  13 of 13 outputs. The removal over the corpus: 112 tried, 99
  written, 13 refused at the call, no text lost, 11 chart
  formulas rewritten; LibreOffice opened 99 of 99.
- The zip beside the new stage: 137785 bytes, mode 600, sha256
  a9632da2..., which the log's line states and the file has.
- The record commit 955c26b: seven files, no home path but the
  scan's own pattern, the one trailer line. Planning's privacy
  scan over 78faaee..955c26b: 1 commit, 0 findings.
- No `target` stands under the phase directory.
- The independent check answered partly, yes, partly; its
  points stand as the README lists them.

P3a is DONE. Local and unpushed: 4b0a364 through 955c26b. The
second check is the maintainer's: the new zip, both modes, the
checklist of 25 lines.

## Planning ruling K: the second check's results (2026-12-11)

The maintainer ran both modes on the P3a stage and filled the
25 lines. The files stand in that stage: `results-read.txt`
236849a1..., `results-excel.txt` 7d6c0f10...,
`checklist-filled.txt` b140e507..., and `machine.txt`, the
first round's file (fc929096...), the machine being the same.

1. Read by planning from the files: the checklist's last line
   reads no, so no output was repaired; read mode has one
   message, on case 2's second series, and Excel mode none.
2. The P3 driver takes both rounds: the first stage with its
   results as the round that found the gate items, the P3a
   stage with its results as the round that answers them. It
   prints each round's comparison, counts and not-equal lines,
   both checklists and the machine section once. The record is
   one, `records/excel-check-m10-<date>.md` with the log beside
   it.
3. The order: this document committed by rule GN; the driver's
   change; a dry run; a stop with the second round's not-equal
   lines; planning's classing and word; one logged run; the
   record.

## Planning ruling L: the second round's classing and the word (2026-12-11)

Read by planning: the two-round driver 56131851... in full,
the dry log 5adabf0c... (70 as expected, 0 not, 0 findings),
and round 2's comparison: 407 items, 302 equal, 104 differ, 1
error.

1. No output was repaired. No gate item is new: the four
   widths past one digit are the negative date's column in the
   three fonts and the one indented column in Calibri, both
   decided in ruling G 2.
2. Recorded only: the three hyperlink lines; the removal
   output's 11 lines, the shown value the same on both
   sides; the series Excel drops on loading, which is the one
   read-mode message; 92 width items.
3. In Calibri and Aptos Narrow two probe columns are 0.43 and
   0.58 digits narrow and Excel shows the General number
   shortened to the column, `5E-10` as `0`. Inside the gate.
   The maintainer's decision (2026-12-11, the first option
   put): documented, not fixed.
4. The word for one logged run of the driver as it stands. The
   record is `records/excel-check-m10-2026-12-11.md`, planning's
   text written byte for byte, with the log, the driver and the
   independent check under `records/logs/m10p5-p3`.
5. The logged run was made once on this word: results log
   efe9d9b7..., 70 lines as expected, 0 not, 0 findings. The
   record's text was revised twice before its commit, on the
   implementing session's and the independent check's reading:
   it had stated inferences as read and drawn on sources it
   did not name. The text committed (cfef63e2...) names its
   sources at its head, these rulings among them, marks what
   is inferred, and says for which cells Excel's saved form
   was read. This ruling is committed with the record.

## Planning verification of P3 (2026-12-11)

Read from primaries, not from the report.

- The logged run at 4665078 with the driver 56131851..., which
  the log prints: 70 lines as expected, 0 not, 0 findings, exit
  status 0; results log efe9d9b7... Round 1: 353 items, 91 not
  equal. Round 2: 407 items, 105 not equal.
- The record commit 7dc860c: `records/excel-check-m10-2026-12-11.md`
  and twelve files under `records/logs/m10p5-p3`; no workbook
  and no zip; no home path but the scan's pattern and prose
  naming it; ASCII alone; the one trailer line. Planning's
  privacy scan over 955c26b..7dc860c: 3 commits, 0 findings.
- Two corrections to ruling L 5. The ruling went in at 91645ae,
  before the record, not with it. The record committed is the
  fourth text, 758aa084..., not the third the ruling names:
  the second independent check read the third and named nine
  statements and a home path in the first check's answer; the
  fourth text answers the nine and the path is written `<home>`
  in both answers under a header note. No check read the fourth
  text, two a phase being the limit; planning read its blob
  against the log and the rulings.
- The checks answered yes, yes, partly and partly, yes, partly.

P3 is DONE. The Excel check passes for 0.2.0: no output of
round 2 repaired, each gate item fixed or decided. Local and
unpushed: 4b0a364 through 7dc860c.

## P4: the brief's points (planning, 2026-12-11)

1. The doc commit holds this spec and `ROADMAP.md`, rule GN.
2. The manifest and the lock read 0.2.0. The budget is measured
   again at that manifest, as `specs/0053` P1 did, and the
   `refs` and `autofit` costs with it; a size record holds them.
3. `README.md`.
   - "Out of scope by design" becomes two things: what the
     core leaves out, and what the features `refs`, `rowcol`
     and `autofit` add on top.
   - The limits, each one sentence or two: tables and drawing
     or chart anchors are not moved by a row or column shift
     (decision 3); one shift or one sheet edit and no other
     edit per write with the repair on; autofit does not see
     pending edits; widths are measured on substitute fonts;
     hyperlink locations naming a removed sheet are left.
   - The removal paragraph states Excel's forms as ruling H 3
     has them and cites `records/logs/m10p5-p3a`. The sentences
     that say emend keeps the cell after `#REF!`, and the one
     that leaves a point to part 5's check, are rewritten from
     the Excel record.
   - The Excel sentence cites
     `records/excel-check-m10-2026-12-11.md` by name and carries
     that record's five documented items in plain words.
   - The two size sentences cite the figures of point 2 and
     their record.
4. `CHANGELOG.md`: "## 0.2.0 (<date>)" above the unchanged
   entries, the date the release commit is made, in UTC. Added:
   reference repair for rows and columns, for a sheet's rename
   and removal, and autofit, each with its feature. Changed:
   a part whose root is never closed, or with a stray `<` in
   text, is refused by the rewriters (P1). Measured: the
   budget, the costs, the Excel record.
5. The crate's documents agree with the README; the docs build
   with every feature and with none.
6. The packaging dry run as `specs/0053` P1, no token in any
   session; the listed files against the tree.
7. Prose is plain: short sentences, no dash used as a pause,
   every number with the record it comes from, no claim the
   records do not hold.
8. A driver on `specs/0053` P1's lines, following ruling E 3;
   a dry run; a stop with the report and the whole diff of the
   README, the changelog and the crate's documents for
   planning's reading. Then planning's word, one logged run,
   the record.

## Planning ruling M: P4's dry run and the word (2026-12-11)

Given before the logged run and drafted outside the tree, so
that the tree stayed clean; written here after the record.

Planning read from primaries: the doc commit c8bcda3 (both
blobs match), a89ad81 (the two version lines alone), 8cfdf2d
(the whole diff of the README, the CHANGELOG and three crate
sources, doc comments alone), the driver in full (474 lines,
sha256 5e1561dd...) and dry d1's log (sha256 e8e06942..., 120
as expected, 1 not, 0 FINDING).

1. The one "no" of d1 is a driver defect: the phrase `part 5`
   matched an unrelated, correct README sentence. The fix, two
   narrower phrases, is the whole diff between the two drivers.
   Accepted without a second dry run.
2. The figures at the 0.2.0 manifest are 456360, 58332, 104040
   and 54000, unmoved. The texts cite this phase's gate log, as
   `specs/0053` ruling A allowed; the record commit holds that
   log at that path, and a size record beside the others.
3. The README's "from the size record" sentence stays. The
   lexer's `Sheets::Deleted` comment stays: it names a form the
   lexer reads, not one emend writes. The dev target is removed
   with the record by ruling E 3's form.
4. The case 4 sentence holds: the round 2 comparison's three
   case 4 items read equal in text and in range.
5. The word: one logged run at 8cfdf2d with driver 5e1561dd.

## Planning verification of P4 (2026-12-12)

Read from primaries, after the implementing session's report.

- The record commit f19d76c (parent 8cfdf2d, local) adds five
  files and nothing else: the gate log (sha256 3be7338f...),
  the driver (5e1561dd...), the README (57474f5f...), the
  independent check (cee126d1...) and
  `records/size-m10p5-2026-12-11-8cfdf2d.md` (cc9b37b8...).
  Each blob's sha256 is the reported one. The committed gate
  log is the logged run's file byte for byte.
- The gate log: 5355 lines, 122 ending "as-expected", none
  ending "no", "FINDING lines: 0", exit status 0; the driver's
  sha256 on its line 10; the run's target, 5079199744 bytes,
  removed last.
- Sizes on its lines 4934 to 4944: the format probe 989576,
  the budget 456360, 2392 under the ceiling; `refs` 58332;
  `autofit` 104040 over the core and 54000 over `read`.
- "PASS msrv 1.89"; the docs built with every feature and with
  none; 87 files packaged, 12 names added since v0.1.2, each a
  source file added; the three warnings of `specs/0053` ruling
  B and no error; privacy 3 commits, 3326 blobs, 0 findings.
- Planning's own scan of 8cfdf2d..f19d76c: 1 commit, 3324
  blobs, 0 findings. No home path and no byte outside ASCII in
  the commit. No target remains under the phase's directory.
- The independent check: partly, yes, yes with a caveat (the
  dry run's figures stand in no committed primary; planning
  read them in the phase's directory, ruling M).

P4 is DONE. The check's points on the texts are ruling N's.

## Planning ruling N: the check's points, the close-out (2026-12-12)

The check found no false sentence. Four of its points are
amended in the close-out doc commit, in `README.md` and
`CHANGELOG.md` alone; no source file changes after 8cfdf2d, so
the gated code is the tagged code.

1. README, the removal paragraph's citation reads "rulings H 3
   and I" where it read "ruling H 3" (the worksheet order and
   the chart rewrite setting nothing are ruling I's).
2. README, same paragraph: "when `Data` is the worksheet next
   after `First`" where it read "when `Data` follows `First`".
3. README: "as Excel does" becomes "as Excel's own saved
   removal did in the cells read", citing the Excel record.
4. CHANGELOG, Measured: the 96 names its source, 0.1.2's
   456264 beside `records/logs/m9p3-p1/gate.log`.
5. The limits list and the Excel paragraph stay: their
   sentences repeat records and specs the README cites nearby.
   The crate document's "follows" stays; the sentence before
   it names the neighbouring worksheet.
6. The CHANGELOG heading takes the UTC date of the close-out
   doc commit, as `specs/0053` "Close-out" ruled for 0.1.2.

The close-out, as "Close-out push" above and `specs/0053`
"Close-out":

7. The doc commit (rule GN) holds this spec, `ROADMAP.md`,
   `README.md` and `CHANGELOG.md`. Its diff of the two texts
   against 8cfdf2d is points 1 to 4 and 6 and no other line.
8. The pre mode checks: the range from e4b213b as an exact
   list; the manifest's version 0.2.0; the heading "## 0.2.0
   (<date>)" equal to the doc commit's UTC date above an
   unchanged 0.1.2 entry, with a control; no source, manifest
   or lock change since 8cfdf2d; P4's text checks at the tip,
   every cited record now present with no exception; the gate
   at the tip with ruling E 3; the packaging list and the
   publish dry run as P4's; no token; the range's privacy scan
   and the whole-history scan, its counts beside the last
   whole-history run's; the repository's visibility. The pre
   mode creates no tag.
9. One dry run of the pre mode, a stop, planning's word, the
   logged pre run, one independent check. Then the
   maintainer's typed authorisation in the implementing
   session, naming main and the tag `v0.2.0`; the lightweight
   tag on the tip; one `git push origin main v0.2.0`.
10. The post mode: the remote's main and the tag at the same
    commit; the tags v0.1.0, v0.1.1, v0.1.2 and v0.2.0 alone;
    the `ci` and `msrv` runs of the pushed head read by `gh run
    view --json`; the scans again. The record is under
    `records/logs/m10p5-close`, local.

## Planning ruling O: the close-out's pre dry run and the word (2026-12-12)

Given before the logged pre run, drafted outside the tree (the
doc commit fcc7310 must stay the tip that is tagged); written
into the spec after the push, with the verification.

Read from primaries: fcc7310 (parent f19d76c; four blobs match:
spec bbcbeabd..., ROADMAP c878bacf..., README a25596f5...,
CHANGELOG 5b7a21ec...); its diff of the two texts against
8cfdf2d is ruling N's points 1 to 4 and 6 and no other line; the
close driver in full (851 lines, sha256 b61fd8a3...); dry1's pre
log (sha256 388f04e4..., 1884 lines, 267 as expected, 1 not, 0
FINDING).

1. The one "no" (line 1871) is a driver defect: the NUL-warning
   scan read the extracted archive, whose committed records quote
   the warning. The fix, excluding that directory, is the whole
   diff between the two drivers. Accepted, no second dry run.
2. Range 28 commits, privacy 0 findings; whole history at HEAD
   1077 commits, 5103 blobs, 0 findings (966 and 4731 at v0.1.2).
3. The word: the logged pre run with driver b61fd8a3, one
   independent check, then a stop. The tag and the push need this
   word and the maintainer's typed authorisation naming main and
   v0.2.0.
4. The logged pre run: pre.log sha256 37eb6a6b..., 1878 lines,
   268 as expected, 0 not, 0 FINDING, exit 0. Planning's own
   range scan: 28 commits, 3375 blobs, 0 findings; its own count
   of the maintainer's name, email domain and user paths in the
   range's diff: 0; one identity over the range, e4b213b's. The
   drivers' diff also widens the shown command's text; display
   alone (the check's note on item 1). The word for the push is
   given; the maintainer's typed authorisation is theirs.

## Planning verification of the close-out (2026-12-12)

Read from primaries after the implementing session's report:
`git ls-remote origin`, `git cat-file -t v0.2.0`, `gh run view
--json` of both runs, the record commit a5604e0 and its six
files, planning's own scan of that commit.

1. The remote: main and `refs/tags/v0.2.0` both name fcc7310;
   the tags are v0.1.0, v0.1.1, v0.1.2 and v0.2.0 alone. The
   tag's object is a commit, so the tag is lightweight.
2. The push, from `push-output.txt` (sha256 4500ccc1...): one
   command; the hook's scan of main's range 28 commits, 3375
   blobs, 0 findings; of the tag's whole history 1077 commits,
   5103 blobs, 0 findings; "e4b213b..fcc7310 main -> main" and
   the new tag. No force.
3. The authorisation, as the record's README quotes it: the
   maintainer typed "push main and origin"; the session asked
   whether the tag was meant, having reported the 28 commits
   and the tag `v0.2.0` on fcc7310 as what would be pushed; the
   maintainer typed "push main and tag". Accepted as naming
   main and the tag: the one tag in question was `v0.2.0`, and
   the session asked before acting on words that did not name
   it.
4. The runs, read by planning: `ci` 48918946153 and `msrv`
   48918946141, each a push event on fcc7310, completed,
   success; jobs `check` and `msrv` success.
5. The post run: `post.log` sha256 1fda83b6..., 1543 lines,
   driver b61fd8a3; "FINDING lines: 0", "checks and controls
   not as expected: 0", exit 0; the range's scan 28 commits, 0
   findings; the whole history at the tag 1077 commits, 5103
   blobs, 0 findings beside 966 and 4731 at v0.1.2.
6. The record a5604e0 (parent fcc7310, local): six files under
   `records/logs/m10p5-close`, each blob's sha256 equal to the
   message's; `pre.log` 37eb6a6b... is the logged pre run's;
   the commit holds no home path and no non-ASCII byte; the
   trailer alone ends the message. Planning's own scan of
   fcc7310..a5604e0: 1 commit, 3330 blobs, 0 findings.
7. Nothing was published by a session and no token was seen.
   The publication of 0.2.0 is the maintainer's, from a clean
   clone of the tag `v0.2.0`. P5 follows it.

The close-out is DONE and PUSHED. This ruling, this verification
and the `ROADMAP.md` rows are uncommitted and go with P5's doc
commit.

## P5: the brief's points (planning, 2026-12-12)

The maintainer told planning 0.2.0 is published. Planning's own
read of the registry and the index the same day: 0.2.0 listed,
yanked false, rust_version 1.89, crate file 820441 bytes, cksum
7174df80...; 0.1.0 (8e0aae29...), 0.1.1 (170be41f...) and 0.1.2
(aad8fe0f...) listed, yanked false.

1. The doc commit (rule GN) holds this spec and `ROADMAP.md` as
   they stand in the tree: ruling O, the close-out's
   verification, these points.
2. The driver is `specs/0053` P2's, with 0.2.0 for 0.1.2 and
   that spec's ruling C: the client name "emend-verify", `curl
   -q`, no credentials; the registry page read kept; the two
   examples alone unpackaged, with the control.
3. The reads: the crate file's sha256 equal to the index's
   cksum for 0.2.0, yanked false, rust_version 1.89; 0.1.0,
   0.1.1 and 0.1.2 each one line, yanked false, cksums equal
   to `records/logs/m9p3-p2/verify.log`'s; the keywords and
   categories.
4. Every packaged file against the tree of `v0.2.0` by bytes:
   88 files expected (the close-out's 87 and
   `.cargo_vcs_info.json`); the files cargo writes named.
5. New by ruling C 5 there: the mode of each packaged file is
   read and compared with the tag's tree, and with 0.1.2's
   published crate file (73 files 0755, cargo's three 0644).
   A mode differing from the tag's is printed as a count and a
   list, a NOTE and not a FINDING or a STOP: the maintainer
   accepted 0.1.2's modes and decides on 0.2.0's. The counts
   of the planted-file controls are printed; the STOP line is
   worded for the controls that still run after it.
6. A byte difference, a cksum difference, a missing or yanked
   version is a FINDING and a stop.
7. One dry run with its negative (one changed byte gives one
   FINDING, exit 1), a stop, planning's word, one logged run on
   a clean tree, one independent check, the record under
   `records/logs/m10p5-p5`, local. No push, no token.

## Planning ruling P: P5's dry run and the word (2026-12-12)

Given before the logged run, drafted outside the tree; written
into the spec after the record commit.

Read from primaries: the doc commit 33b91e2 (parent a5604e0; the
two blobs 58be9b62... and 178c9184...); the driver (sha256
825fcbeb..., 794 lines) as its whole diff against the 0.1.2
driver f9509ff3..., which planning read in full on 2026-11-26;
the logged wrapper (6a812211...); dry d2's two logs.

1. Dry d2 positive: sha256 fe2c5658..., 2347 lines, 101 as
   expected, 0 not, 0 FINDING, 0 STOP, exit 0; "compared: 88 of
   88; equal 85; differing 0"; 0.1.2's modes "644:3 755:73";
   75 NOTE lines. Negative: e2686ca8..., 1486 lines, one
   FINDING, one STOP at sec_compare, exit 1.
2. The dry package was built locally (all 644), so the dry run
   says nothing of the published file's modes. The logged run
   reads them.
3. The implementing session reported no network during the dry
   run. Before logged.sh it makes one reachability read of the
   index with the same client name, outside the log. If that
   fails it does not start the logged run, changes no proxy
   setting, and reports.
4. The word for the one logged run is given.

## Planning verification of P5 (2026-12-12)

Read from primaries: the record commit ca5bb10 (parent 33b91e2,
local), its four files, the logged run's own log file, planning's
scan of a5604e0..ca5bb10.

1. The four blobs under `records/logs/m10p5-p5` hash as the
   message gave them: `verify.log` 9d1eab26..., the driver
   825fcbeb..., `README.md` bd5e809d..., the check 85bfc978....
   The committed log equals the logged file byte for byte. No
   home path, no non-ASCII byte, the trailer alone.
2. `verify.log`: 2362 lines, 101 as expected, 0 not, "FINDING
   lines: 0", "STOP lines: 0", exit 0. The crate file's sha256
   7174df80... is the index's cksum for 0.2.0, yanked false;
   0.1.0, 0.1.1 and 0.1.2 one line each, yanked false, with the
   recorded cksums. "compared: 88 of 88; equal 85; differing 0;
   outside the tag's tree 0; written by cargo 3".
3. Modes, a NOTE and no finding: the package reads "644:3
   755:85", the tag "644:87"; against the tag "0 85 3 0",
   against 0.1.2's crate file "76 0 12 0". The 85 files copied
   from the tag are 0755 in the published file, as 0.1.2's 73
   were; their bytes equal the tag's. The cause is not
   measured. The decision is the maintainer's, as it was for
   0.1.2.
4. Planning's own scan of a5604e0..ca5bb10: 2 commits, 3334
   blobs, 0 findings. Planning's own read of the registry and
   the index before the brief printed the same four lines.
5. The independent check answered yes, yes, partly; the four
   statements it named were given a source in the record's
   README before the commit.

0.2.0 is PUBLISHED and read back equal. Part 5 is DONE but for
the maintainer's word on the modes. The local commits a5604e0,
33b91e2 and ca5bb10, and the doc commit that carries this
section, go with the next push.

## The file modes: the maintainer's decision (2026-12-12)

The maintainer accepted the published 0.2.0 as it is: 85 files
carry mode 0755 where the tag has 0644, the bytes are equal, and
no 0.2.1 is published for it. The cause is not measured. Before
the next publish the maintainer runs `stat -c %a Cargo.toml` in
the clean clone; 644 is expected, and 755 means the clone sits on
a file system that does not keep modes.

Part 5 and Milestone 10 are DONE, PUSHED and PUBLISHED.
