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
3. No library code changes. The crate's manifest gains example
   entries and include lines alone (ruling B 4): no dependency
   and no feature changes. The crates.io page shows the new
   README with the next release; nothing is published by this
   task.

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
- The root lock file unchanged; the crate's manifest changed by
  example entries and include lines alone (ruling B 4); the
  core's budget figure unchanged (456360).
- Every record path the README cited at ca5bb10 is cited in the
  new README or the three pages, and every cited path exists.
- The gate passes on both targets; the new examples compile.
- The close-out push carries Milestone 10's three local commits.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the program, the runs, the comparison record | DONE 2026-12-12 (doc a3a1e9a, code 55269ed, record a7c8ab8, local; umya-spreadsheet 3.1.1 over the 39: 36 written, 3 panics; `records/compare-umya-2026-12-12-55269ed.md`; ruling A) |
| P2 | the README, the three pages, `CONTRIBUTING.md`, the CHANGELOG entry | DONE 2026-12-12 (doc 683834e + da7562b, code 9dac41c, record a1200ba, local; two examples added; `records/logs/0059-p2/`; rulings B, C) |
| Close | the close-out push | DONE and PUSHED 2026-12-12 (main at 490f545, eleven commits, no tag; ci and msrv success; record f6b9f7e local; rulings D, E) |

## Out of scope

Any change to the library. A new release. umya's lazy mode, and
any op beyond the round trip and the one-cell edit. A rerun of
openpyxl. The announcement, which is the maintainer's.

## Planning ruling A: P1's dry run and the word (2026-12-12)

Read from primaries: doc commit a3a1e9a (three blobs equal to the
brief's hashes), code commit 55269ed (six files; root Cargo.lock
dd7b5058... equal at both commits; crates/emend untouched), the
program (66 lines), the record script (228 lines), the driver
622f0432... (460 lines), dry d2 run.log 73533658... (914 lines, 41
as-expected, 0 no, FINDING 0, STOP 0, exit 0).

1. Version. "The newest version" of the spec reads as the newest
   stable release: 3.1.1. A pre-release is not what a user's manifest
   resolves to. crates.io read by planning: max stable 3.1.1, newest
   4.0.0-beta.1. The record names both.
2. C in the build. The stop condition is a build script that compiles
   C in the build that runs. cc 1.14.0 is in the lock file for the
   Haiku target only, is not in the host build tree, and no Compiling
   line names it. Not met. The record keeps the sentence saying so.
3. Settings. Timeout 600 and memory 4096 for all four runs stand.
4. The emend edit is emend-copy --edit-sample, as m6p6 ran it. It is
   not cell for cell the umya program's edit. Each tool's output is
   compared with its own input, and the README must word the edit
   figures with that in mind.
5. The name check that leaves out stems found in the scripts' own
   text stands: counts only, and the left-out count is printed.
6. dev-target is removed after the record commit by a generated,
   logged script, rm -r "${X:?}".
7. The word: one logged run at 55269ed, tree clean, once. A umya
   refusal, panic or timeout is a counted result. A STOP is reported,
   not re-run.

## Planning verification of P1 (2026-12-12)

Read from primaries, not from the report.

- Record commit a7c8ab8, parent 55269ed, local. Five blobs equal
  to the hashes in its message: the record 1f071d0e..., run.log
  c4ccaf11..., the driver 622f0432... (the one the word was given
  on), the log README 6e566723..., the independent check
  91ad4c3b.... Trailer only. Tree clean.
- The committed run.log equals the logged file (cmp). 1031 lines,
  38 as-expected, 0 no, FINDING 0, STOP 0, exit 0, mode logged,
  39 workbooks per run, 27 subset ids, target removed.
- No home path and no non-ASCII byte in the record, the log, the
  README or the check. The driver holds the bare home prefix
  once, the pattern of its own check, with no name after it.
- `scripts/privacy.sh --range ca5bb10..HEAD` by planning: 3
  commits, 3346 blobs, 0 findings, PASS.
- Licences: "packages 109; on this host 81; refused 0".

The record's totals over the 39, each tool's output compared with
its own input:

| run | written | panic | identical | recompressed | changed | dropped | added | LO ok | LO error |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| emend roundtrip | 39 | 0 | 1045 | 0 | 0 | 0 | 0 | 39 | 0 |
| emend edit | 39 | 0 | 1006 | 0 | 39 | 0 | 0 | 39 | 0 |
| umya roundtrip | 36 | 3 | 2 | 50 | 442 | 354 | 199 | 34 | 2 |
| umya edit | 36 | 3 | 2 | 50 | 442 | 354 | 201 | 34 | 2 |

Over the 27: emend roundtrip 870 identical, as m6p6 measured;
umya roundtrip 24 written, 3 panics, 2 identical, 26
recompressed, 324 changed, 321 dropped, 189 added. Largest peak
RSS on the roundtrip: emend 8260 kB, umya 544856 kB. Largest wall
time: emend 0.03 s, umya 7.39 s. Medians are 0.01 s for both.

Reading notes for P2's texts:

1. The three panics are the same three ids in both ops. They are
   counted, not examined.
2. "LO error" is the open check not reaching a result: on two of
   umya's outputs the conversion was killed. LibreOffice opened
   the same two inputs. The README says "did not open", with the
   runner's word given in the Measurements page.
3. The figures are for 3.1.1 with its default reader. The README
   names the version.
4. Independent check: Q2 yes; Q1 and Q3 partly, each statement
   given a source in the log README before the commit, two left
   as written because no log can show them.

## P2: the brief's points (planning, 2026-12-12)

The maintainer read the drafts and said "great, lets go"
(2026-12-12). Planning's texts are outside the tree, named in the
brief with their sha256s. They go in as written. A text that
cannot go in as written (an example that does not compile, a gate
step that reads the README's old shape) is a stop with the reason,
not an edit by the implementing session.

1. `README.md` is replaced whole. `docs/reference-repair.md`,
   `docs/autofit.md` and `docs/measurements.md` are new.
   `CONTRIBUTING.md`'s "Building and testing" section is replaced
   by the supplied section. `CHANGELOG.md` gains the supplied
   "Unreleased" block above the 0.2.0 heading.
2. Doc tests or examples: examples. Two example programs,
   `repair_rows` and `autofit_columns`, are added under the
   crate's `examples`, each with `required-features` naming the
   features its README section names. Each holds the README's
   code block for its section, byte for byte, and a `main` that
   takes an input and an output path as `edit_cell` does. The
   driver checks that each of the README's three Rust blocks is
   found whole in its example file, with a control.
3. No file under the crate's `src` changes. The root lock file
   does not change. The budget figure is not measured again.
4. The driver's checks, each with a control where it counts:
   every record and spec path the old README cites is in the new
   README, the three pages or `CONTRIBUTING.md`; every figure of
   three digits or more in the old README is there too; every
   path the new texts cite exists in the tree; the three page
   links of the README name files of this commit; no byte outside
   ASCII in the changed texts; the gate; the package list, which
   holds the two examples and no file under `docs` or `tools`;
   the privacy scan over the range.
5. One dry run, the stop report, planning's word, one logged run,
   the record commit with the independent check, and stop.

## Planning ruling B: P2's stop before the driver (2026-12-12)

The implementing session stopped with three stop conditions met
and one conflict. Doc commit 683834e holds the three files of the
brief. Nothing else is committed.

1. The first README block and `edit_cell`. The example takes the
   README's block and a `main` that calls it, the shape of the two
   new examples. Its usage and what it does stay.
2. rustfmt. The three README blocks take rustfmt's chain form for
   the line that reads the first sheet's part, as `edit_cell` has
   it. The README draft is changed by planning; a new sha256 goes
   with the word.
3. The gate reads one "with Rust <version>" in the README. The
   README's sentence becomes "emend builds with Rust 1.89 and
   later". The gate does not change.
4. The conflict is planning's slip. "Goal" 3 and "Acceptance" say
   the crate's manifest does not change; the examples need two
   example entries with `required-features` and two include
   lines. The brief stands. Those two sentences now read: no
   dependency, no feature and no file under the crate's `src`
   changes; the manifest gains the example entries and include
   lines alone.
5. The README's Excel bullet says "five differences from Excel",
   since three of the five compare with Excel's AutoFit and two
   with Excel's own edits.
6. Nine feature costs are cited from the size record of Milestone
   6 part 6, as the README at the tag cites them, where the size
   record of Milestone 8 part 2 holds later readings. Each figure
   is supported by the record it cites. Moving them to the later
   readings is not in this task.

## Planning ruling C: P2's dry run and the word (2026-12-12)

Read from primaries: doc commit da7562b (specs/0059 alone, blob
cc850200...), code commit 9dac41c (ten files; README 457e1519...,
docs/autofit.md bd5e02d7..., docs/measurements.md 3856b7e2...,
docs/reference-repair.md 1d7513ac..., each equal to its draft;
both drafts for CONTRIBUTING and CHANGELOG found whole in the
committed files; no change under crates/emend/src, to the root
Cargo.lock or the root manifest since a7c8ab8), the three examples'
diffs, the driver 1d7f3c90... (482 lines), dry d2 run.log
36180c21... (428 lines, 59 as-expected, 0 no, STOP 0, exit 0, nine
PASS lines of the gate, 0 home paths, 0 bytes outside ASCII).

1. The word is given for the one logged run with this driver.
2. One change to the driver is allowed before it: the description
   of the manifest check says "1 blank line" and the check counts
   2. The description is corrected to "2 blank lines". No other
   byte changes; the record names the new sha256 and this point.
3. The manifest's three comment lines are accepted under ruling
   B 4: they name the entries' purpose and change no build input.
4. repair_rows printed "0 formulas changed" because the generated
   workbook holds no formula. The run shows that the example
   builds, runs and writes. The repair itself is measured by the
   specs/0055 records. The record says so in those terms.
5. Dry d1 stopped on a wrong expected file name in the driver, a
   fault of the driver and not of the tree. The record names it.
6. After the logged run: the independent check, the record commit
   (local), the logged prune of the dev target, then stop. Nothing
   is pushed.

## Planning verification of P2 (2026-12-12)

Read from primaries: record commit a1200ba (parent 9dac41c; four
files under `records/logs/0059-p2/`, each blob equal to the hash the
report gave: run.log 4f0cdaf7..., the driver 059cfd36..., README
eb29b2a3..., independent-check-1 5de15d1a...). The committed run.log
equals the file the run wrote. The committed driver differs from
d2's in the one description of ruling C 2 and nothing else.

- The log: 428 lines, 59 as-expected, 0 no, STOP 0, exit 0, nine
  PASS lines of the gate with host and i686 among them.
- Carried over: 64 paths and 102 figures of the README at ca5bb10,
  0 missing. Cited: 90 paths, 0 absent. Three page links in the
  tree. Three Rust blocks found whole in their examples.
- The package list: 87 files, then 89; the two examples added, no
  file removed, none under `docs/` or `tools/`.
- No home path, no temporary path and no byte outside ASCII in
  the four committed files.
- Planning's own scan, `scripts/privacy.sh --range ca5bb10..HEAD`:
  7 commits, 3364 blobs, 0 findings, PASS.

The independent check answered "partly" twice. On its second
question: "The documents (P2)" asks for a list of the cited paths
and figures before and after, and the log prints counts and any
missing item. Ruled: the counts with 0 missing and a control that
names a planted missing path and figure meet the point; the lists
are derivable from the two commits by the driver's own script. On
its third question the implementing session amended the record's
README at the eight statements before the commit; planning read the
committed README and found no statement without a primary but the
ones it labels as its own findings.

P2 is DONE. The close-out push carries a5604e0, 33b91e2, ca5bb10,
a3a1e9a, 55269ed, a7c8ab8, 683834e, da7562b, 9dac41c, a1200ba and
the doc commit of this text.

## Planning ruling D: the close-out's dry run and the word (2026-12-12)

Read from primaries: doc commit 490f545 (parent a1200ba; ROADMAP
622d8c1a... and specs/0059 98ea5f45..., both blobs equal to the
brief's hashes and named in the message by rule GN), the driver
fb027c00... (641 lines by `wc -l`; the report said 637), dry run
dry1 pre.log 2afc2800... (1031 lines, 129 as-expected, 0 no,
FINDING 0, exit 0; range 11 commits; identity 11 compared, 0
differ; privacy 11 commits, 3370 blobs, 0 findings; nine PASS
lines of the gate; 0 home paths in the log).

1. Planning's word is given for the push of main at 490f545: the
   eleven commits fcc7310..490f545, no tag, no force.
2. The push also needs the maintainer's typed authorisation in the
   implementing session. This ruling is not that authorisation.
3. Order: the logged pre run with this driver unchanged, the push,
   the post run once the ci and msrv runs of the pushed head have
   finished, the record commit (local, goes with the next push),
   stop.
4. A workflow run that does not conclude success is a FINDING and
   a stop. No rerun.
5. The record states the driver's line count as `wc -l` prints it.

## Planning verification of the close-out (2026-12-12)

The maintainer typed the authorisation in the implementing session
(its report; the word is not in a file). Read from primaries:

- `git ls-remote origin`: main is 490f545; the tags are the four
  of before, v0.1.0 to v0.2.0.
- Record commit f6b9f7e (parent 490f545, local): seven files under
  `records/logs/0059-close/`, each blob equal to the hash the
  report gave. The driver is fb027c00..., unchanged from dry1.
- pre.log 0c848960...: 1031 lines, 129 as-expected, 0 no, FINDING
  0, exit 0; privacy 11 commits, 3370 blobs, 0 findings.
- post.log 45b0ae04...: 1000 lines, 130 as-expected, 0 no, FINDING
  0, exit 0; ci run 49000764401 and msrv run 49000764377 each
  completed with success, one job each.
- The push output: the pre-push scan 11 commits, 3370 blobs, 0
  findings, then "fcc7310..490f545  main -> main".
- Planning's own read with `gh run list` for the pushed head: ci
  and msrv completed, success.
- No home path and no byte outside ASCII in the seven files.

Ruling E, the post run's start time. The post log's local start
(16:59:34Z) is earlier than the jobs' completion times as GitHub
gives them (16:59:53Z and 17:00:13Z). The local clock was measured
after the run at about 49 seconds behind GitHub's
(`clock-offset.txt`). Ruled: no deviation from ruling D 3 that
changes a result. The post log itself reads both runs as completed
with success, which it could not do before they finished, and
planning's later read agrees. Nothing is rerun. A later close-out
driver prints the offset in the log before it reads the runs.

The close-out is DONE and PUSHED. specs/0059 is DONE. The record
f6b9f7e and the doc commit of this text go with the next push.
