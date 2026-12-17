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
| P1 | the program, the runs, the three controls, the record | not started |
| P1b | office_oxide: the program, the runs, the record (Amendment 1) | not started |
| P2 | the README, `docs/measurements.md`, the CHANGELOG entry | not started |
| Close | the close-out push, no tag | not started |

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
