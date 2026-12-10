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
- No Excel and no PowerShell on the development machine. The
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
| P1 | doc commit (this spec, `specs/0057`, `ROADMAP.md`); the measurement and a stop; the two fixes; tests; corpus runs; size record | not started |
| P2 | the generator, the opener's two modes, the comparison tool, the checklist, the stage and its zip | not started |
| P3 | after the maintainer's check: the record, the comparison, the gate items | not started |
| P4 | the manifest, the README, the CHANGELOG, the crate documents, the packaging dry run | not started |
| Close | the close-out push with the tag `v0.2.0`, carrying 4b0a364 | not started |
| P5 | the publication verified, file modes compared | not started |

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
