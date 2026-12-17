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

## Runs 2 and 3 (rulings J, K and L)

Ruling J (in the spec) read run 1's record 4af271c: the run stands as
run, its texts do not. Planning corrected the texts (J items 1 to 4:
the derived 22 replaced by 17 and 5, the edit's largest wall times
given, three sentences reworded, two wordings narrowed). Two commits
followed:
- 6601cab, rulings I and J;
- 8e415dc, the corrected README.md and docs/measurements.md.
Rulings K and L were given by planning's messages and are written into
the spec after this record.

- Run 2 (ruling K 3): tip 8e415dc, the driver 0067-p2-run-2.sh
  (83293250...), whose diff from run 1's driver is BASE and the two
  text hashes alone. Before it, run 1's directory was moved to
  `<phase>/logged-1` (K 2). It stopped at step 2 with exit 1
  (run-2-failed.log line 41, "3b0a8a9..HEAD changes the three texts,
  specs/0067 and ROADMAP.md alone: no"): the range from 3b0a8a9 now
  held run 1's record commit and its five files under
  records/logs/0067-p2. The five-file comparison had no control
  (independent check 1), and the implementing session's by-hand trial
  before run 2 covered the text checks but not step 2. The run was
  recorded, not repeated (ruling L 1), and its directory moved to
  `<phase>/logged-2-failed`.
- Run 3 (ruling L 4): tip 8e415dc, the driver 0067-p2-run-3.sh
  (a2af3edc...). Its diff from run 2's driver is the fix of ruling L
  2: the check from 3b0a8a9 also allows run 1's five record paths,
  named one by one, with a control that refuses a planted sixth. The
  changed step 2 was run by hand outside the driver first. Run 3 went
  from 2026-12-17T20:43:23Z to 2026-12-17T20:54:20Z (run-3.log lines 2
  and 119), exit 0 (line 121). There were 22 lines ending
  ": as-expected" and none ending ": no"; 0 FINDING and 0 STOP (lines
  112-114). Its checks:
  - step 2 and both its controls (lines 25-43);
  - the texts at their sha256 (lines 44-53);
  - paths 10, 42 and 21 cited, 0 missing (lines 56-59);
  - numbers 20, 71 and 3, 0 missing (lines 70-73);
  - removed lines: README's 2 are rewraps (lines 84-87);
  - the gate's nine steps, host and i686 among them (lines 97-106);
  - each check with its control, and the target (4.5G) removed
    (lines 117-118).
- The stale label (ruling K 1): run-3.log lines 25 and 29 name BASE,
  6601cab, as "the ruling H 9 doc commit"; it is the rulings I and J
  doc commit. Ruling K let the label stand.

| File | sha256 |
|---|---|
| run-2-failed.log | 737f74ec09a1039dd8780e65d34cc90dc44096607f6e4925d71bfb6aadfe2b74 |
| run-3.log | 984370062af1a1dfae7a11c61c2bbfb3ad0019be8828963916b5e736c97472da |
| 0067-p2-run-2.sh, run 2's driver | 832932503358c6b2dd9e076a95385f53c784a5b0e252b3ba7c698c00862b472f |
| 0067-p2-run-3.sh, run 3's driver | a2af3edc443057d79c384039b7c876b7de33c54d68a1130deebbb0797b5b738e |
| independent-check-2.md | its header names the answer's sha256 |

Independent check 2 (independent-check-2.md) answers yes on the changed
sentences: each does what ruling J says and nothing else, each is
supported by a record line, and no number in them is in no record as
written. Its other disagreements follow from the briefing omission its
header names.
