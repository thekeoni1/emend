# 0059: the umya-spreadsheet comparison and the docs restructure

Status: APPROVED 2026-12-12 (the maintainer, typed in the planning
session: the docs layout "docs/ pages (Recommended)"; the page
and sentence rules "great, i agree"; the measurement "okay, lets
go"). Milestone 10's local commits a5604e0, 33b91e2 and ca5bb10
go with this task's push.

The maintainer's complaints, 2026-12-12: the README is hard to
read, and its comparison with the other Rust crates undersells
why a reader would pick emend. The one row of that comparison
that rests on a source reading (`records/decision-architecture.md`)
is umya-spreadsheet's.

## Goal

1. umya-spreadsheet's round trip and one-cell edit are measured
   on the test corpus with the harness that measured openpyxl,
   and the record is committed.
2. The README is restructured: what emend is and when to use it,
   install, three examples, a feature table, one limits list,
   short measured claims, a numbered sources list. The long
   reference text moves whole to three pages under `docs/`.
3. No library code changes. No manifest change in the crate. The
   crates.io page shows the new README with the next release;
   nothing is published by this task.

## Decisions (the maintainer, 2026-12-12)

1. The measuring program links umya-spreadsheet. `CLAUDE.md`'s
   rule ("never a linked dependency") is read as the crate's and
   the workspace's: the program is a package of its own under
   `tools/umya-roundtrip`, with its own `[workspace]` table and
   lock file, named in the root manifest's `exclude`, built by no
   gate step, and never packaged. The root lock file gains no
   line.
2. Evidence leaves the sentence. A README sentence about
   fidelity, speed or size still cites a record (`CLAUDE.md`),
   by a bracketed number resolved in the README's "Sources"
   list. Plain brackets, no footnote syntax.
3. The README links the `docs/` pages by full repository URL, so
   the links work on the registry's page.

## The measurement (P1)

The program takes an input path and an output path. Its two
modes: `roundtrip` reads the workbook and writes it; `edit` reads
it, sets the same cell to the same value as the `edit` op of
`scripts/openpyxl-ops.py`, and writes it. It reads the workbook
in the library's default (eager) mode. The umya-spreadsheet
version is the newest published at the phase's start, pinned
exactly in the program's manifest; the record names it and the
lock file's sha256. Before the build, the licences of its whole
dependency tree are listed in the record; a licence outside
`CLAUDE.md`'s permissive list, or a build script that compiles
C, is a stop and a question to planning.

The runner is `scripts/passthrough-run.sh` with a label `umya`
added, the same timeout, memory cap, diff tool and LibreOffice
open check as the openpyxl comparison. Runs, host only:

- umya `roundtrip` and `edit` over every workbook of the corpus
  manifest (39).
- emend's `roundtrip` and `edit` over the same 39 at the phase's
  HEAD, beside them.

The record, `records/compare-umya-<utc-date>-<shortsha>.md`,
gives per op and tool: files, outcomes, entries identical,
recompressed, changed, dropped and added, LibreOffice's verdicts,
median and largest wall time, median and largest peak RSS. It
gives each total twice: over the 39, and over the 27 workbooks
of `records/compare-m6p6-2026-10-24-d88f735.md`, so the README
can set umya beside openpyxl on the same files. Corpus rules
hold: ids, counts and hashes only.

A refusal, panic or timeout of umya on a workbook is a result,
counted and recorded. It is not fixed and not retried.

## The documents (P2)

Planning supplies the texts outside the tree after P1's record,
with P1's figures in them; the brief gives each file's sha256.
The implementing session commits them verbatim.

- `README.md`: the restructured text. Its two new examples
  (reference repair, autofit) are compiled before the commit, as
  doc tests of `crates/emend/src/lib.rs` under their features or
  as examples; planning rules which at the brief.
- `docs/reference-repair.md`, `docs/autofit.md`,
  `docs/measurements.md`: the README's present reference and
  measurement text, moved whole. Every limit, every figure and
  every record citation in the README at ca5bb10 is in the new
  README or in one of the three pages; the run log checks this
  by a list of the cited record paths and of the figures, before
  and after, with a control.
- `CONTRIBUTING.md`: gains the README's "Building and testing".
- `CHANGELOG.md`: an "Unreleased" entry naming the README's
  restructure and the comparison record.
- `crates/emend/src/lib.rs`: doc comment only, and only if the
  examples are added there as doc tests.

The gate's README checks that read fixed phrases (P4's driver of
`specs/0058`) are not carried; the run log's checks are this
spec's.

## Acceptance

- The comparison record committed, its figures from the run
  directories, with the program's source and lock file.
- The root lock file and the crate's manifest unchanged; the
  core's budget figure unchanged (456360).
- Every record path the README cited at ca5bb10 is cited in the
  new README or the three pages, and every cited path exists.
- The gate passes on both targets; the new examples compile.
- The close-out push carries Milestone 10's three local commits.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the program, the runs, the comparison record | not started |
| P2 | the README, the three pages, `CONTRIBUTING.md`, the CHANGELOG entry | not started |
| Close | the close-out push | not started |

## Out of scope

Any change to the library. A new release. umya's lazy mode, and
any op beyond the round trip and the one-cell edit. A rerun of
openpyxl. The announcement, which is the maintainer's.
