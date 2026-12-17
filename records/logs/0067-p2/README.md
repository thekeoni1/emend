# specs/0067 P2 logs: the texts and the gate

specs/0067-ironcalc-comparison.md, planning's rulings G and H, with
ruling I as planning's message gives it (planning writes I into the spec
after this record; the message is not in the repository). `<phase>` is
`<home>/.cache/emend-build/0067-p2`.

The commits of P2, oldest first (run.log lines 15-20):

- 8d904c9 specs/0067 P2: commit planning docs (0067 ruling F, P1b verification, ruling G; ROADMAP)
- ec12f78 specs/0067 P2: commit planning docs (0067 ruling H)
- 4a2e826 specs/0067 P2: commit planning docs (0067 ruling H 8)
- e863e9e specs/0067 P2: the ironcalc and office_oxide comparisons in the texts
- f2e20e4 specs/0067 P2: commit planning docs (0067 ruling H 9)
- b10718a specs/0067 P2: docs/measurements.md gives the parts, not their sums (ruling H 9)

The three texts are planning's, committed verbatim: README.md,
docs/measurements.md and CHANGELOG.md, each at the sha256 run.log lines
35-43 show. Before any dry run, the implementing session read every
added sentence against the two records, and raised each doubt with
planning (rulings H 1 to 9) instead of editing. Ruling H 9 came from a
by-hand trial of the driver's number check, made outside the driver
before d1: it found 310, a sum of three record figures, in neither
record. That trial is not logged.

Planning's word for the logged run (ruling I 2, by message) named the
tip b10718aa1a48a776c1e9ec1fe058c8d9a0648364, the driver's sha256 and
the mode `logged`. The logged run was made once, with the working tree
clean at b10718a.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run | 541543389667de36b3931960bb95c40f265b93f8ea967fbf0db26083fb0aef0b |
| 0067-p2-run.sh, the driver of d1 and of the logged run (`<phase>/0067-p2-run.sh`) | 67088164ab74f65706f335c7d2b86a0887913c577b62f1669c3a4afdc1ed1f7e |
| dry-d1-run.log, dry run d1 at b10718a | 546a550966e2a927c386b000c631f69982daf1aff922422a385a32645efe04f3 |

d1 ran the same steps at the same tip and ended the same way (21 as
expected, 0 "no", 0 FINDING, 0 STOP, exit 0); its log differs from the
logged run's only in the run's name and times.

## The logged run

It went from 2026-12-17T20:08:29Z to 2026-12-17T20:19:29Z (run.log
lines 2 and 109) and ended with exit 0 (line 111). The summary (lines
101-104): FINDING lines 0; checks and controls not as expected 0; STOP
lines 0; "run log checks all as expected: yes" (line 110). 21 lines end
": as-expected" and none ends ": no".

- The commit (lines 11-33): HEAD descends from the ruling H 9 doc
  commit f2e20e4 (line 22); f2e20e4..HEAD changes the three texts
  alone (line 25); 3b0a8a9..HEAD changes the three texts, specs/0067
  and ROADMAP.md alone (line 32); a planted list with a fourth file is
  refused (line 33).
- The texts (lines 34-43): each at planning's sha256, ASCII.
- The record paths (lines 44-57): README 10, docs/measurements.md 42,
  CHANGELOG 21 cited, 0 missing; a planted path is found.
- The numbers (lines 58-71): README 29 added lines and 20 numbers,
  docs/measurements.md 136 and 69, CHANGELOG 14 and 3; 0 in neither
  record nor the text before; a planted number is found.
- The removed lines (lines 72-84): README 2, both inside the additions;
  0 in the others; a planted removed line is refused.
- The gate (lines 85-100), ruling G 3: scripts/check.sh with
  CARGO_TARGET_DIR in the run; PASS host, i686, fmt, clippy, doc,
  native, licences, hygiene, privacy; 9 PASS, 0 FAIL; exit 0; the tree
  clean after.
- `<run>/target`, 4.5G, removed last (lines 107-108).

## Findings of the independent check, recorded and not fixed

The answer is in independent-check-1.md. The implementing session had
read every added sentence before d1 and missed the first of these; all
go to planning with this record (ruling G 4), the texts unchanged:

- docs/measurements.md line 303, "in the other 22 the cached value is
  what another producer saved": 22 is derived (17 + 5, or 39 - 17) and
  is in no record; the number check passed it by unrelated occurrences
  of 22 in the records' per-workbook rows. The same class as the sum
  ruling H 9 removed.
- Sentences no record supports: "read many Office formats" (README
  table row); "`office_oxide` is the nearest to emend's job" (README);
  "the same two ops over the same 39 workbooks as the
  `umya-spreadsheet` comparison" (docs/measurements.md; Amendment 1
  says so, no record); "a small cell edit on the first sheet" for
  emend's sample (docs/measurements.md); the CHANGELOG's "outside the
  workspace and ... not part of the published crates" (spec decision
  1, no record).
- docs/measurements.md gives the roundtrip's largest wall times and
  both ops' largest peak RSS, but not the edit's largest wall time,
  where emend's (4.16 s) is above office_oxide's (2.07 s).
- Wording: "formula cells in all 39 workbooks" (the record counts the
  cells calc-survey --whole reads); "evaluated each workbook whole"
  (one was not imported).
- The driver: the files-changed control exercises the BASE..HEAD check
  only, not the exact five-file comparison; the number check's known
  set includes digit runs of ids and hashes.

## Limits of the checks, recorded

- A number counts as found when it occurs anywhere in either record or
  in the text before, so a small number can pass by an unrelated
  occurrence; the check proves presence, not that the figure is the
  one the sentence means. The reading of each sentence against the
  records is the implementing session's and planning's, not the
  driver's.
- The gate's own step logs are not kept; the log holds its PASS lines.
