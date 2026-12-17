# 0067: the ironcalc comparison

Status: APPROVED 2026-12-17 (the maintainer, typed in the planning
session: "great lets go for ironcalc", to planning's proposal of
two measurements by the method of `specs/0059`, a record, a short
update of the README and `docs/measurements.md`, and a docs-only
push with no release).

Why: 0.3.0 added `emend-calc`. A reader who knows the Rust
spreadsheet crates will ask how it relates to ironcalc, the
known calculation engine, and the README says nothing measured.
A count on crates.io on 2026-12-17 showed ironcalc as the one
widely used crate beside the three the README compares that both
writes a workbook and calculates. formualizer and office_oxide
are not measured (see "Out of scope").

## Goal

1. ironcalc's round trip is measured on the test corpus with the
   harness that measured openpyxl and umya-spreadsheet.
2. ironcalc's calculated values are compared with the values each
   corpus workbook cached, over the formula cells and by the
   agreement rule that `calc-survey --whole` uses for
   `emend-calc`.
3. One record is committed. The README and
   `docs/measurements.md` gain a short measured comparison that
   says what each crate is for.
4. No library code changes. No release.

## Decisions (the maintainer, 2026-12-17, by the approval above)

1. The measuring program links ironcalc, under decision 1 of
   `specs/0059`: a package of its own under
   `tools/ironcalc-compare`, with its own `[workspace]` table and
   lock file, named in the root manifest's `exclude`, built by no
   gate step, never packaged. The root lock file gains no line.
2. The texts state the difference in aim beside the figures:
   ironcalc is a full engine with a far larger function set;
   `emend-calc` computes the 52 functions this corpus uses, after
   an edit, and leaves the rest of the file as it was. The corpus
   chose `emend-calc`'s function set, so the calculation figures
   favour it, and the texts say so.
3. formualizer is named in `docs/measurements.md` as not
   measured. office_oxide is not named unless P1's reading of its
   published documentation shows it edits a workbook in place;
   then planning asks the maintainer.

## The program (P1)

`tools/ironcalc-compare` takes a mode, an input path and an
output path. It uses ironcalc's documented import, evaluation and
export calls alone; the design note names each call and the page
of the published documentation it is read from. The ironcalc
version is the newest published at the phase's start (0.9.1 on
2026-12-17), pinned exactly; the record names it and the lock
file's sha256.

Before the build, the record lists the licence of every crate in
its dependency tree. A licence outside `CLAUDE.md`'s permissive
list, or a build script that compiles C, is a stop and a question
to planning.

Modes:

- `roundtrip`: import the workbook, export it. No evaluation
  call beyond what the import or export makes itself; the design
  note says which it is.
- `values`: import the workbook, evaluate it whole, and write one
  line per formula cell to the output path: the sheet's index,
  the cell, the value's type and the value. This file holds
  corpus content. It stays in the phase's scratch directory and
  is never committed, printed or quoted.

Any argument the import needs that the workbook does not carry
(a locale, a time zone) is fixed in the design note and named in
the record.

## The round trip

The runner is `scripts/passthrough-run.sh` with a label
`ironcalc` added: the same timeout, memory cap, diff tool and
LibreOffice open check as the openpyxl and umya comparisons.
Host only.

- ironcalc `roundtrip` over the 39 workbooks of the corpus
  manifest.
- emend's `roundtrip` over the same 39 at the phase's HEAD.

The record gives, per tool: files, outcomes, entries identical,
recompressed, changed, dropped and added, LibreOffice's verdicts,
median and largest wall time, median and largest peak RSS. Each
total is given over the 39 and over the 27 of
`records/compare-m6p6-2026-10-24-d88f735.md`.

## The values

For each workbook the comparison reads the formula cells that
`calc-survey --whole` reads, takes each cell's cached value from
the input, and classes ironcalc's value against it by the rule
of `docs/measurements.md` ("Calculation"): the same double, the
same in 15 significant digits, or the same text, boolean or
error.

Classes, counted per workbook and summed: `read`; `agree`;
`differ`; of `differ`, `differ.error` where ironcalc gives an
error and the cache holds none; `absent` where ironcalc holds no
value for a formula cell the input has. A workbook ironcalc does
not import counts its formula cells as `unread`.

The totals are given twice, as in
`records/logs/m11p6-p4/README.md`: over the workbooks Excel
wrote, and over all 39. `emend-calc`'s row beside them is a
fresh `calc-survey --whole` run at the phase's HEAD.

The design note says where the comparing code lives. It may be
a mode of `calc-survey` that reads the `values` file, or code in
the new program. Either way:

- Control 1: the same classifier, fed `emend-calc`'s own values
  for the same cells, reproduces the agree and differ counts of
  the fresh `calc-survey --whole` run. A classifier that does
  not is a stop.
- Control 2: a planted wrong value in a copy of one `values`
  file moves exactly one cell from `agree` to `differ`.
- Control 3: the fictional control workbook
  `recalc-control-1` under `tools/calc-survey/tests/fixtures`
  gives 1 read, 0 agree, 1 differ, 0 absent, and its `values`
  file holds the number 6 for the formula cell (ruling A 1).

The record may name a listed standard function and a count
where it helps explain a `differ` total. It names no sheet, no
cell, no formula text and no value.

A refusal, panic or timeout of ironcalc on a workbook is a
result, counted and recorded. It is not fixed and not retried.
A difference that looks like ironcalc's fault is reported as a
count. Nothing is filed upstream by either session.

## The record

`records/compare-ironcalc-<utc-date>-<shortsha>.md`, with the
program's source and lock file committed beside the other tools.
Corpus rules hold: ids, counts and hashes only. The record
states decision 2's caution about the corpus in its own first
section.

## The documents (P2)

Planning supplies the texts outside the tree after P1's record,
with P1's figures in them; the brief gives each file's sha256.
The implementing session commits them verbatim.

- `README.md`: the comparison with other crates gains ironcalc,
  in the words decision 2 requires. A sentence with a figure
  cites the record by a number in "Sources".
- `docs/measurements.md`: the round-trip figures beside
  openpyxl's and umya's, and the values figures beside
  `emend-calc`'s, with the formualizer line of decision 3.
- `CHANGELOG.md`: an "Unreleased" entry naming the record.

## Acceptance

- The record committed, its figures from the run directories,
  with the program's source and lock file.
- The three controls in the log, each as expected.
- The root lock file unchanged. No file under `crates/` changed.
  The core's budget figure unchanged (456344).
- No `values` file, and no line of one, in the tree, the log or
  the record; the privacy scan passes.
- Every record path the texts cite exists. The gate passes on
  both targets.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the program, the runs, the three controls, the record | DONE 2026-12-17 (docs 09b0f5d, 998fd15, f9d7f81; code f2435df, 3790d2a, f7d5939; record 2c0108f, local; ironcalc 0.9.1 over the 39: 38 written, 1 import error; `records/compare-ironcalc-2026-12-17-f7d5939.md`; rulings A to C) |
| P1b | office_oxide: the program, the runs, the record (Amendment 1) | DONE 2026-12-17 (docs 524b02c, 839c78a, 107d8ff; code 1f7ee82, df82441; record 3b0a8a9, local; office_oxide 0.1.17 over the 39: 39 written, none dropped; `records/compare-office-oxide-2026-12-17-df82441.md`; rulings D to F) |
| P2 | the README, `docs/measurements.md`, the CHANGELOG entry | DONE 2026-12-17 (docs 8d904c9, ec12f78, 4a2e826, f2e20e4, 6601cab; texts e863e9e, b10718a, 8e415dc; records 4af271c, 6ea3cbc, local; run 2 failed at the driver and is recorded; run 3: gate 9 PASS; `records/logs/0067-p2/`; rulings G to L) |
| Close | the close-out push, no tag | DONE and PUSHED 2026-12-17 (main at 9611f15, 24 commits, no tag; ci 50167258676 and msrv 50167258727 success; ruling M) |

Each phase follows the usual order: doc commit, design note, code,
one dry run, stop report, planning's word, one logged run, the
independent check, the record commit, stop. The first doc commit
carries `specs/0066`'s ruling X, uncommitted since 2026-12-17.

## Out of scope

Any change to the library. A new release. ironcalc's speed or
memory in calculation. Any op beyond the round trip and the
whole evaluation. A measurement of formualizer or office_oxide.
A rerun of openpyxl or umya-spreadsheet. The announcement, which
is the maintainer's.

## Planning ruling A: P1's design note (2026-12-17)

Read: the doc commit 09b0f5d (three files at the brief's hashes,
ASCII, one trailer, tree clean) and the design note (sha256
304209f7..., 287 lines) with its two licence lists. Nothing was
compiled. The note is accepted with these points.

1. Control 3 was planning's slip: the fixture caches 999 where 6
   is right, so a correct engine differs. The expectation is 1
   read, 0 agree, 1 differ, 0 absent, and the control's `values`
   file is printed in the log and holds the number 6. The file is
   fictional, so its line may be printed. The spec's text is
   corrected above.
2. `TODAY` and `NOW`: no `mock_time`. ironcalc reads the system
   clock and `calc-survey --whole` takes the day from the
   workbook, which favours `emend-calc`. The record names the run
   day and says so. The mode counts, among `differ`, the cells
   whose own formula calls `TODAY` or `NOW`, as
   `values.differ.fn.TODAY` and `values.differ.fn.NOW`. The
   record says that a cell reading such a cell is not in those
   counts.
3. The `CALC_SURVEY_VALUES` sink on `--whole` and the `sheet`
   lines of the `values` file are accepted. One more check: the
   fresh `--whole` run with the sink on gives the counts of
   `records/logs/m11p6-p4/README.md` (written by Excel 1640,
   1633, 3, 2, 2, 0; all 263528, 263043, 175). A difference is a
   stop.
4. The record script is a renamed copy,
   `scripts/compare-ironcalc-record.py`. The umya script is not
   touched.
5. The licences are accepted: every expression has a choice in
   `CLAUDE.md`'s list, and no build script in the host tree
   compiles C. `ironcalc_base`'s build script runs `git describe`
   in its registry directory; accepted. The record's licence
   list gives name, version and licence alone, with no path.
6. The import arguments "en", "UTC", "en", the argument order,
   the exit statuses, the sheet mapping with its hash check and
   the comparing mode in `calc-survey` are accepted as written.
7. office_oxide's documentation says it edits a workbook in
   place and keeps the parts it does not modify. Under decision
   3 planning asks the maintainer. P1 does not wait for the
   answer and does not touch office_oxide.

## Amendment 1: office_oxide is measured (the maintainer, 2026-12-17)

Decision 4 (the maintainer, 2026-12-17, in the planning session, to
the question under ruling A 7: "Measure it too (Recommended)").
office_oxide's round trip and one-cell edit are measured on the
corpus in this task, as umya-spreadsheet's were in `specs/0059`.
Decision 3's office_oxide sentence is replaced by this.

Phase P1b, after P1's record:

- A package of its own, `tools/office-oxide-roundtrip`, under the
  terms of decision 1, the newest published version pinned
  exactly, the licences of its tree listed before the build with
  the same stops.
- Modes `roundtrip` and `edit`, through the library's documented
  in-place editing calls alone. `edit` sets the same cell to the
  same value as the `edit` op of `scripts/openpyxl-ops.py`. The
  design note names each call and says what `roundtrip` can mean
  for a library that edits in place (open and save with no
  change).
- The runner, the 39 workbooks, emend's two ops beside it at the
  phase's HEAD, the record's columns and the two totals are those
  of `specs/0059` "The measurement (P1)".
- The record is `records/compare-office-oxide-<utc-date>-<shortsha>.md`.
- A refusal, panic or timeout is a result. Nothing is filed
  upstream.

P2's texts carry office_oxide's figures beside umya's. If its
round trip keeps as many entries as emend's, the texts say so
plainly.

## Planning ruling B: P1's dry run d1 (2026-12-17)

Read: the code commit f2435df (ten files, none under `crates/`,
the root lock file unchanged, the root manifest's `exclude`
alone changed), the driver (sha256 95140f38...), the log of d1
(sha256 49e59b1e..., 1011 lines, summary 72 as expected, 0
FINDING, 0 STOP, no home path) and the draft record in it. The
three controls and ruling A 3's check read as expected.

No word for the logged run yet. The figures cannot be published
as they stand: over the workbooks Excel wrote, ironcalc differs
in 533 of 1640 cells and the log does not say why. One cell
with an error can make every cell that reads it differ, and a
total that counts those as 533 separate disagreements would be
unfair to ironcalc.

1. The unread reason `crash` is accepted.
2. `calc-survey --values` gains three splits of `differ`, each
   given over the workbooks Excel wrote and over all:
   a. by the pair of types, the cache's and the tool's (number,
      text, boolean, error, other);
   b. for number against number, `near` where the two agree to
      a relative 1e-9, and `far` otherwise;
   c. `root` and `dependent`: a differing cell is `dependent`
      when a cell its formula reads directly also differs or is
      unread, and `root` otherwise. For the `root` cells, a
      count by each listed standard function the formula calls,
      with `unlisted` for a name outside the list and `none`
      for a formula that calls no function. A cell that calls
      two functions counts under both; the record says so.
   The same splits are printed for `emend-calc`'s own values
   (control 1's input), so the two rows are made the same way.
3. The one refused workbook: the record gives the variant name
   of the error ironcalc returned, and nothing of its message.
4. The record's values section says, in one sentence each, what
   `root` and `dependent` mean and that the function counts
   name what a formula calls, which is not proof of the cause.
5. Then a second dry run, d2, of the values steps and the three
   controls alone. The round trip is not repeated in d2. The
   fix it tests is this item 2 and 3; it is not a rerun of d1.
   Then the stop report.
6. The record states no percentage and draws no conclusion
   about ironcalc's correctness. The cached value is the
   oracle for both tools, and the record says where a producer
   other than Excel wrote it.

## Planning ruling C: P1's dry run d2 and the word (2026-12-17)

Read: the doc commit f9d7f81 (both files at the brief's hashes),
the code commit 3790d2a (three files, none under `crates/`, the
root lock file unchanged), the driver (sha256 4db230ae...; its
difference from d1's driver, 49 lines, read), the log of d2
(sha256 ba2941b3..., 930 lines, 0 FINDING, 0 STOP, exit 0, no
home path) and the draft record in it (sha256 915f4152..., no
percent sign).

1. The splits are accepted as built: the sum check
   `differ_splits_add_up`, the unit test, the same splits for
   both tools. `root.fn.unparsed` and the statement that dynamic
   references are not edges are accepted; the record says the
   second in one sentence.
2. The refused workbook's line "import Zip" is accepted.
3. The word: one logged run with the driver at sha256
   4db230aeef501cc69b1e7d8155cda6282f5e0fa3afb005c156aff86d5918b8e4,
   mode `logged`, at the tip 3790d2a with a clean tree. Round
   trips and values over all 39.
4. A figure that differs from d2's values figures is reported in
   the stop report, not a stop: the run day is the same, so none
   is expected.
5. Then the independent check and the record commit:
   `records/compare-ironcalc-<utc-date>-3790d2a.md`, the run
   directory's logs and the driver under `records/logs/0067-p1`.
   Then stop. No push. P1b waits for planning's brief.

6. (Added the same day.) The sentence of item 1 needs a change to
   `scripts/compare-ironcalc-record.py`. Route (a) is taken: one
   sentence in the root and dependent paragraph, one commit, the
   driver unchanged at 4db230ae. Item 3's tip becomes that
   commit. Planning reads its diff before the run; the word is
   then given for that tip by name.

7. The commit f7d59397ebc8751683b4bfe466399b6fb57eedde is read:
   parent 3790d2a, one file, one sentence in one string. The word
   of item 3 is given for the tip f7d5939, the driver 4db230ae,
   mode `logged`. The record is
   `records/compare-ironcalc-<utc-date>-f7d5939.md`.

## Planning verification of P1 (2026-12-17)

Read from primaries at the record commit 2c0108f.

- The tree is clean; main is 7 commits ahead of the remote. The
  record commit holds 9 files, and each file's sha256 is in the
  commit message. The message is ASCII with one trailer.
- The committed run log is byte-equal to the phase directory's
  (sha256 de87ae51..., 1086 lines): 0 FINDING, 0 STOP, exit 0,
  run 18:06:12Z to 18:17:48Z at the tip f7d5939.
- The record (sha256 48cd7280...) holds no percent sign, no home
  path, no address and no U+2014. Each log holds one values
  line of the form checked, control 3's fictional one.
- Round trip over the 39: emend 39 written, 1045 entries
  identical, none changed, dropped or added. ironcalc 38 written
  and 1 error; 0 identical, 397 changed, 589 dropped, 344 added;
  LibreOffice opened the 38. Over the 27: emend 870 identical;
  ironcalc 26 written, 280 changed, 531 dropped, 246 added.
- Values, written by Excel: ironcalc read 1640, agree 892,
  differ 533 (root 85, dependent 448), unread 215; `emend-calc`
  1633, 3, kept 2, refused 2. All: ironcalc agree 262042, differ
  1271 (root 508, dependent 763; number near 347, far 174),
  unread 215; `emend-calc` agree 263043, differ 175 (root 145,
  dependent 30; near 131, far 1). Of ironcalc's 85 roots in the
  workbooks Excel wrote, 68 call `TODAY`.
- The independent check answers yes, yes and partly. Its two
  notes (the displayed record command omits one argument that
  the command run passes; the unread sentence omits `crash`,
  count 0) are recorded as findings in the record's README and
  stand. Its three unsourced statements were attributed in the
  README.
- The check's remark that no gate run is in these logs is right.
  The acceptance line "the gate passes on both targets" is met
  by the close-out's logged gate, not by P1.

P1 is DONE. The commits stay local until the close-out.

## Planning ruling D: P1b's design note (2026-12-17)

Read: the doc commit 524b02c (both files at the brief's hashes,
tree clean) and the design note (sha256 4542cb37..., 238 lines).
Nothing was added to the repository. The note is accepted.

1. The reading call is accepted. The tool reads once with the
   library's own documented reader to find the first worksheet
   and its last row, checks the sheet mapping, and writes through
   the editing calls alone. Amendment 1's "editing calls alone"
   is read as: nothing is written by any other call.
2. The edit is the `edit` op of `scripts/openpyxl-ops.py`, which
   sets three cells. Amendment 1's "one-cell edit" and "the same
   cell" name that op, as `specs/0059` did.
3. The runner label `office-oxide` and the renamed record
   script `scripts/compare-office-oxide-record.py` are accepted.
4. The licences are accepted: every expression has a choice in
   `CLAUDE.md`'s list, and nothing compiles C for any target.
5. The record's sentences about what the library's save does
   are marked as a reading of the 0.1.17 source, apart from the
   measured figures. The record quotes the documentation's
   "verbatim" claim beside them and draws no conclusion; the
   entry counts are the measurement.
6. Then code, one dry run, the stop report.

## Planning ruling E: P1b's dry run d1 (2026-12-17)

Read: the doc commit 839c78a, the code commit 1f7ee82 (six
files, none under `crates/`, the root lock file and the umya
script unchanged, the runner changed by the label alone), the
driver (sha256 688c18d7...; 200 lines differ from the driver of
`specs/0059` P1) and the log of d1 (sha256 7baaeaa5..., 650
lines, 0 FINDING, 0 STOP, exit 0, no home path). Over the 5
workbooks office_oxide's round trip gave 0 entries identical,
59 recompressed, 24 changed, none dropped, none added.

No word for the logged run yet, for one reason. "Changed" as a
single count would be read as changed data, and the source
reading says the entries rewritten are the relationships parts
and the content types part. The record must show which it is.

1. `scripts/compare-office-oxide-record.py` splits each
   `changed` count three ways, for each tool and op, over the 39
   and over the 27: the content types part; relationships parts
   (a name ending `.rels`); every other part. These are package
   names fixed by the format, not corpus content. If the run
   files do not carry the entry names the split needs, stop and
   say what they carry.
2. The same split is printed for emend's rows.
3. The change is one commit to that script alone, checked on
   d1's files outside the driver. No second dry run of the
   corpus is needed. Then report the commit and stop; planning
   reads the diff and gives the word for that tip by name.
4. P2's texts will say plainly that office_oxide dropped no
   entry in this measurement and carried most parts' content
   under new compression, if the logged run shows the same.

## Planning ruling F: the word for P1b's logged run (2026-12-17)

Read: the doc commit 107d8ff (the spec at the brief's hash) and
the commit df824418d9c0c6c679c3a620822890808d45c9d7 (parent
107d8ff, one file, 52 insertions and 6 deletions: the entry
class by name, the sum check against each summary row, the new
section with one table over all and one over the 27). Over d1's
5 workbooks office_oxide's round trip changed 24 entries: 5
content types, 19 relationships, 0 other.

1. The split is accepted as built. The by-hand control is not in
   a log; the logged run's own sum check stands in for it.
2. The word: one logged run at the tip df82441 with a clean
   tree, the driver at sha256
   688c18d72dcc5aa12958ee043c4df47b3f2d5c024eb4b02cb6df25e8ffbc163a,
   mode `logged`, over all 39.
3. Then the independent check and the record commit:
   `records/compare-office-oxide-<utc-date>-df82441.md` and
   `records/logs/0067-p1b`. Then stop. No push.

## Planning verification of P1b (2026-12-17)

Read from primaries at the record commit 3b0a8a9.

- The tree is clean; main is 13 commits ahead of the remote. The
  record commit holds 8 files, each file's sha256 in the commit
  message. The message is ASCII with one trailer.
- The committed run log is byte-equal to the phase directory's
  (sha256 6326e05c..., 828 lines): 0 FINDING, 0 STOP, exit 0,
  run 19:04:18Z to 19:20:57Z at the tip df82441.
- The record (sha256 9bc90ddd...) holds no percent sign, no home
  path, no address and no U+2014.
- office_oxide 0.1.17 over the 39: every run written, no error,
  panic or timeout; LibreOffice opened every output.
  Round trip: 2 entries identical, 745 recompressed, 298 changed
  (39 content types, 259 relationships, 0 other), none dropped,
  none added. Edit: 2, 706, 337 (39, 259, 39), none dropped,
  none added.
- emend beside it: round trip 1045 identical; edit 1006
  identical and 39 changed, each the edited sheet.
- Over the 27: office_oxide's round trip 2 identical, 625
  recompressed, 243 changed (27, 216, 0); edit 2, 598, 270 (27,
  216, 27). emend 870 identical; edit 843 and 27.
- The independent check answers yes, yes and partly. Its notes
  are recorded as findings in the record's README and stand.

P1b is DONE. For P2, ruling E 4 applies: office_oxide dropped no
entry, and in a round trip changed no part but the content types
and relationships parts.

## Planning ruling G: P2's brief (2026-12-17)

1. Planning's three texts are outside the tree, each the file at
   3b0a8a9 with additions alone: `README.md` (two table rows,
   three passages, one bullet, sources 12 and 13),
   `docs/measurements.md` (the sections "Comparison with
   office_oxide" and "Comparison with ironcalc", sources 31 and
   32) and `CHANGELOG.md` (an "Unreleased" entry). The brief
   gives each file's sha256. They are committed verbatim.
2. The driver checks, with a control each: every record path the
   three texts cite exists; every number in the added lines
   appears in one of the two records or in a text line that was
   there before; the diff of each text from 3b0a8a9 removes no
   line but the ones the additions rewrap; no file but the three
   changed.
3. The full gate runs in the driver, logged, on both targets.
   This is the acceptance line that P1's check found unlogged.
4. The texts state decision 2's caution, the day source and the
   unread workbook beside the values figures, and say what
   office_oxide kept (ruling E 4). A sentence the implementing
   session finds unsupported by a record is a stop and a question,
   not an edit.
5. One dry run, the stop report, planning's word, one logged
   run, the independent check, the record commit under
   `records/logs/0067-p2`, stop.

## Planning ruling H: P2's stop on the texts (2026-12-17)

The implementing session read each added sentence against the two
records and stopped on seven points before the driver (ruling
G 4). Each is right, and each was planning's wording. The texts
are corrected outside the tree and the brief gives new hashes.

1. "Split by cause" contradicted the record's own caution. The
   README now says the cells that differ are split into root and
   dependent cells.
2. "Each part's content" was wrong for the relationships parts,
   which are parts and are counted as changed. The README's row
   and passage now except the content types part and the
   relationships parts, as `docs/measurements.md` does.
3. "None of them is a fault of ironcalc" is removed. The record
   says nothing of fault, and the third item is ironcalc's own
   refusal.
4. "The edited sheet" is removed. The record's split names no
   part; the sentence says each tool changed one more part per
   workbook.
5. The values table gives "-" for `emend-calc`'s unread, as the
   record does, with a sentence that the class does not apply.
6. "Where the cache holds a value" becomes "where the cache
   holds none", the record's words.
7. The README's values bullet now carries all three cautions:
   the function set, the day source and the unread workbook.

8. (Added the same day, on a second stop.) "A cell that reads a
   differing cell usually differs too" claimed a frequency no
   record measures. The sentence now reads "A cell may differ
   only because a cell it reads differs", the record's sense.

9. (Added the same day, on a third stop.) The sums 4 and 310
   are in no record. The sentence gives the parts the record
   prints: 2, 2 and 0 in the workbooks Excel wrote, and 277, 3
   and 30 in all. Ruling G 2's number check stays strict.

## Planning ruling I: P2's dry run and the word (2026-12-17)

Read: the commits f2e20e4 (the spec at the brief's hash), e863e9e
and b10718a (the three texts at planning's hashes: README
23888f2e..., `docs/measurements.md` ca13f68b..., CHANGELOG
b591de76...), the driver (sha256 67088164...) and the log of d1
(sha256 546a5509..., 111 lines, 0 FINDING, 0 STOP, exit 0, no
home path; the gate 9 PASS, 0 FAIL). From 3b0a8a9 to the tip
five files changed: the three texts, this spec and the ROADMAP.

1. The driver's step 2 as changed is accepted: one text at
   least from BASE, and the exact five from 3b0a8a9.
2. The word: one logged run at the tip b10718a with a clean
   tree, the driver at sha256
   67088164ab74f65706f335c7d2b86a0887913c577b62f1669c3a4afdc1ed1f7e,
   mode `logged`.
3. Then the independent check and the record commit under
   `records/logs/0067-p2`. Then stop. No push.

## Planning ruling J: P2's independent check (2026-12-17)

Read: the record commit 4af271c and the check's five points. The
logged run stands as run: 0 FINDING, the gate 9 PASS. Its texts
do not stand; the check found what planning's reading and the
implementing session's both missed.

1. Point 1 is right: 22 is a sum in no record. The sentence
   gives the record's figures: Excel wrote 17, another producer
   17, and 5 name none.
2. Point 3 is right and is the gravest: the text gave every
   time and memory figure but the one where emend is slower. It
   now gives the edit's largest wall time, 4.16 s for emend and
   2.07 s for office_oxide.
3. Point 2. "The nearest to emend's job" is a judgement and is
   replaced by what the library does: it also sets cells in an
   existing workbook. "The same two ops over the same 39
   workbooks as the umya-spreadsheet comparison" becomes "two
   ops over the 39 workbooks", and the edit sentence says which
   edit is whose. "Read many Office formats" stands: it
   describes the crate from its documentation, quoted in
   `records/logs/0067-p1/design-note.md`, as the table's other
   rows describe theirs. The CHANGELOG's sentence about the
   tools stands: the root manifest's `exclude` shows it, and
   the 0.3.0 entry says the same of the umya tool.
4. Point 4: "formula cells read in the 39 workbooks", and
   "evaluated each workbook it imported".
5. Point 5 stands as two recorded limits of the driver: the
   five-file comparison has no control of its own, and the
   number check proves presence alone.
6. The corrected texts are committed as one text commit. The
   driver's text hashes and BASE change and nothing else in it.
   Report the commit and the driver's diff, then stop; planning
   reads both and gives the word for a second logged run, named
   run 2, whose fix is this ruling's items 1 to 4. Its log is
   added to `records/logs/0067-p2` beside the first, with a
   second independent check on the changed sentences alone.

## Planning ruling K: the word for P2's run 2 (2026-12-17)

Read: the doc commit 6601cab (the spec at the brief's hash), the
text commit 8e415dc (README 41946932... and
`docs/measurements.md` f192747e..., two files changed from
6601cab) and the driver (sha256 83293250...), whose whole
difference from run 1's driver (67088164...) is three constants:
BASE and the two text hashes.

1. The stale label "ruling H 9 doc commit" in the driver's step 2
   stands and is named in the record's README. It prints the
   right hash.
2. Run 1's directory is moved aside to `<phase>/logged-1` by the
   implementing session before run 2; nothing in the tree or
   the driver changes.
3. The word: one logged run, run 2, at the tip 8e415dc with a
   clean tree, the driver at sha256
   832932503358c6b2dd9e076a95385f53c784a5b0e252b3ba7c698c00862b472f,
   mode `logged`. Its fix is ruling J's items 1 to 4.
4. Then the second independent check, on the changed sentences
   alone, and one record commit adding run 2's log, the driver,
   the check and the README's update to `records/logs/0067-p2`.
   Then stop. No push.

## Planning ruling L: run 2's failure (2026-12-17)

Run 2 stopped at step 2 with exit 1 after one second (log sha256
737f74ec..., 51 lines). The check that the diff from 3b0a8a9
holds five files alone met run 1's record commit 4af271c, whose
five files lie in that range. No text check and no gate ran. The
finding is the driver's, and planning's too: planning read the
three-line diff and gave the word without asking what the range
now held.

1. The run is recorded, not repeated: its log is committed with
   the record as `run-2-failed.log`.
2. Fix (a): the check from 3b0a8a9 also allows run 1's five
   record paths under `records/logs/0067-p2`, named one by one,
   and no other. Its control plants a sixth path there and must
   be refused. That gives the five-file comparison the control
   the first independent check found missing.
3. The implementing session reports the driver's diff and
   stops. Planning reads it and gives the word for run 3 at the
   same tip, 8e415dc.
4. The fixed driver (sha256 a2af3edc...) is read: its difference
   from run 2's is the header comment, the allowed list of ten
   paths and the planted-sixth control. Planning listed the
   files 3b0a8a9..8e415dc itself; they are those ten. The word:
   run 3, one logged run at the tip 8e415dc with a clean tree,
   the driver at sha256
   a2af3edc443057d79c384039b7c876b7de33c54d68a1130deebbb0797b5b738e,
   mode `logged`. Then ruling K 4, with `run-2-failed.log` and
   the three drivers in the record.

## Planning verification of P2 (2026-12-17)

Read from primaries at 6ea3cbc, tree clean, 23 commits ahead of
the remote main, nothing pushed.

- The record commit 6ea3cbc adds six files under
  `records/logs/0067-p2` and nothing else. Each file's sha256
  equals the one in the commit message: `run-3.log` 98437006...,
  `run-2-failed.log` 737f74ec..., `0067-p2-run-2.sh`
  83293250..., `0067-p2-run-3.sh` a2af3edc...,
  `independent-check-2.md` 44afc66b..., `README.md` bf59eeff....
  The message is ASCII with one trailer.
- `run-3.log` (121 lines) is byte-equal to the phase directory's
  log, and the committed driver to the one that ran. The run is
  at the tip 8e415dc, exit 0, with 0 FINDING and 0 STOP lines.
- Step 2 lists the ten files of the range from 3b0a8a9 and both
  controls refuse (the planted sixth path, the fourth file).
- Record paths cited: README 10, `docs/measurements.md` 42,
  CHANGELOG 21, none missing. Numbers in the added lines: 20, 71
  and 3, none outside a record or the text before.
- The gate prints 9 PASS and 0 FAIL, host and i686 among them,
  and the tree is clean after it.
- The second independent check answers yes to question 1: the
  six changed hunks map to ruling J's items 1 to 4, each changed
  sentence has a record line, and its own reading found no
  number missing from a record.
- Its disagreements 1 and 2 and its "cannot verify" on question
  3 come from one cause: rulings K and L were given by message
  before the runs and were not in the spec it was handed. They
  are written above now. K names the driver 83293250... and L
  names a2af3edc..., the step 2 change and run 3. The check is
  not repeated: what it could not see is in this file, and what
  it did see (run 2 stopped at step 2 on run 1's five record
  files, exit 1, no target built) is what ruling L says.
- Its disagreement 3 is the stale label "ruling H 9 doc commit"
  beside 6601cab, which ruling K 1 let stand.
- Planning's slip, for the next phase with a ruling given by
  message: the implementing session gets the message as a file
  for the independent check, as check 1 had.

P2 is DONE. The commits stay local until the close-out.

## Planning ruling M: the word for the close-out push (2026-12-17)

Read: the doc commit 9611f15 (the spec 568c4b57... and ROADMAP
a843b2c2..., two files). The range 208e5e5..9611f15 holds 24
commits and changes 47 files. Its messages are ASCII with no
session line, its one identity is the noreply address, and the
three added lines that hold a home pattern are the drivers' own
generic grep.

1. This is planning's word for one `git push origin main`, no
   tag, carrying the 24 commits 208e5e5..9611f15. It is not the
   authorisation. The push runs only after the maintainer types
   the authorisation in the implementing session.
2. Preconditions, checked in the same script before the push:
   the tip is 9611f1583d1561110723ee9bf412e0818b537be2, the tree
   is clean, the remote main is
   208e5e5fb3d55e9cc834b182d1cce45da55b5d55, and the privacy
   scan of `scripts/privacy.sh` over the range 208e5e5..9611f15
   (identities, messages, paths, blobs) prints 0 findings. Any
   other result is a stop, with no push.
3. No gate run is added: run 3's gate passed at 8e415dc, and the
   two commits since change records and planning docs alone.
4. After the push: read back the remote main (9611f15), the tag
   `v0.3.0` still on abe0c19, and the `ci` and `msrv` runs for
   9611f15 to their conclusion.
5. No new commit. The pre and post output stays in a phase
   directory outside the tree (`<scratch>/0067-close`); report
   the files' sha256 and the run ids. No independent check is
   needed: no product changes after P2's.

## Planning verification of the close-out (2026-12-17)

- The maintainer typed "push" in the implementing session at
  21:51:41Z, read in that session's transcript.
- The push log (sha256 a9f4a55b...) shows the tip, the clean tree
  and the remote main as ruling M 2 names them, the privacy scan
  over 24 commits and 3821 blobs with 0 findings, the pre-push
  hook's scan with 0 findings, and "208e5e5..9611f15 main ->
  main" with exit 0. The pre log is cfc2ce1e... and the post log
  990a3bed....
- Read by planning from the remote: main is
  9611f1583d1561110723ee9bf412e0818b537be2 and the tag `v0.3.0`
  is still abe0c19. The `ci` run 50167258676 and the `msrv` run
  50167258727 for 9611f15 both completed with success.
- The tree is clean and main is level with the remote.

The close-out is DONE and the task is complete. This section and
ruling M are committed locally and go with the next push.
