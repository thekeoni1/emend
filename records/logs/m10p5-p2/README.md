# Milestone 10 part 5 P2: the Excel set, the opener's modes, the stage

Spec: `specs/0058-excel-check-and-release-0-2-0.md`, "The set, the scripts
and the stage (P2)", "P2: the brief's points" and planning's ruling C
(committed in 08cabe4). Planning's word for the logged run came as ruling
D by message, and rulings E and F followed after the interruption and
the wrong-argument run (below). Planning writes rulings D, E and F into
specs/0058 after this record commit.

| Role | Commit | Subject |
|---|---|---|
| base | 41f61e4 | M10 part 5 P1 record: gate log, driver, sheet name counts, size record, check |
| doc | 30108d0 | M10 part 5 P2: commit planning docs (0058 ruling B, P1 verification, P2 brief; ROADMAP) |
| doc | 08cabe4 | M10 part 5 P2: commit planning docs (0058 ruling C) |
| tool | bf9a956 | M10 part 5 P2: the Excel set generator, tools/excel-set (points 2 to 4, ruling C) |
| opener, comparison | 9ff0c89 | M10 part 5 P2: the opener's read and excel modes, the comparison and its test |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the logged run on 9ff0c89: the environment; the four commits on 41f61e4; the gate; the generator's and the comparison's tests; two generations; every output against its input; every output opened by LibreOffice; the stage and its zip; the text scans and the privacy scan; the tree at the start and the end | a7c223db5a4d6a1f9c890fc4880750eb339cb4e1beb619003f07954d44609f12 |
| m10p5-p2-verify.sh | the driver as run | 905a9c64ecf4ea3d9861b89f6a8ea45c09655305f1d20f8d1ec3933181119d32 |
| manifest.txt | the stage's `manifest.tsv`, byte for byte (renamed: the gate's hygiene step refuses a tracked path ending `.tsv`) | 43f90e5cbdc3871a35496096ac79fd5f85b4a81b8b814c5da77d5e3e949e9473 |
| checklist.txt | the stage's `checklist.txt`, byte for byte | 5eb230106867899d1c67e36d96a3abe7688e03c1f4b0a3125f9e7c455933c269 |
| parse-check.txt | the parse-only check of the opener (ruling D 3), its output and its control, with the opener's sha256 and no path | 41afb1a5cb76ea5463583a4d47aa47ca5cc1fe650fb508aed414359368e179ab |
| manifest-order.py, manifest-order.txt | a reader of the manifest and its output: in each output file every width row precedes every cell row (ruling D 2) | 37fcec8b408db72a4de7b3a412c6d4976b347b82cde6b35fdd149ed157fbb965, aeec195b5a95925e74ae62fe9267119a57cc6d89ba0a67e47d4b928f5b90d116 |
| pre-run.txt | the checks printed just before the logged run (ruling F 2, planning's word) | 87e8fe278edb52b6b65d9c828c3bf839a0de9712d46d5e02a87c44d0f4e20d1e |
| remove-target-wrong-corpus.sh, remove-target-wrong-corpus.log | the removal of the wrong-argument run's build target (ruling F 4) and its output | cd3cf1a3f801f3de9f393284ba79be4a45a1e0a2be8f879928d79a8aa10189cb, 2c7ac348cf2d91401732f5b54fbe0244b5b71413813648db36fcc812f635b7c7 |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | named in the commit message |

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots are declared in the log's first lines.

## Three runs, one recorded

All three ran the driver `m10p5-p2-verify.sh` (sha256 905a9c64...,
unchanged) at 9ff0c89 with RUN_DIR `<phase>/logged`; only the third is
this record's `gate.log`. The two set-aside logs are kept under the phase
directory and are not committed.

1. Interrupted (ruling E). Started 2026-12-11T02:23:21Z. The machine
   shut down while the run was in its gate. Its log, now
   `<phase>/logged-interrupted/gate.log` (sha256 4ec2056a08581b368f0d31820b457158d295b4228c402c2fcd6deda2909085fa, 562 lines), ends at
   the line `$ CARGO_TARGET_DIR=<target-root> scripts/check.sh` with no
   summary. After the driver's print of itself it holds 32 lines ending
   "as-expected", none ending ": no" and no FINDING line, so no check of
   that run had failed when it stopped.
2. Wrong corpus argument (ruling F). Started 2026-12-11T17:15:54Z, ended
   17:25:57Z, "gate log checks all as expected: no". Log
   `<phase>/logged-wrong-corpus/gate.log`, sha256 305438df8cd7504c52f8e18a66d6c740f138fcedcdb36b026901bd295d6647a8. The one
   failing check is its line 1447, "# the corpus's 39 workbooks were
   hashed: no", where the hashing command printed 2: the implementing
   session passed the corpus's parent directory as `<corpus>`. So the
   next check (line 1448, no staged file is a corpus workbook) was
   compared against two hashes that are not the corpus's, and is no
   evidence. No check of emend failed. The run's stage and zip were moved,
   not removed, into `superseded-2026-12-11` under the stage root and are
   not carried to the Excel machine. Its build target was removed by
   `remove-target-wrong-corpus.sh` (3550105770 bytes before, in
   `remove-target-wrong-corpus.log`). The maintainer confirmed that
   removal in the implementing session.
3. This record. The fix is the argument: `<corpus>` is now the directory
   that directly holds the corpus workbooks. Before the run,
   `pre-run.txt` printed 39 files directly under it, no m10 name under
   the stage root, mount propagation "shared", one keepalive sleep and
   218G free. The maintainer made the mount shared and the implementing
   session started the keepalive at the maintainer's instruction; both
   were missing after the restart.

## The summary

gate.log: started 2026-12-11T17:28:14Z (line 2), ended 17:38:18Z (line
1485), "gate log checks all as expected: yes" (line 1486), "FINDING
lines: 0" (line 1483), "checks and controls not as expected: 0" (line
1484), "script exit status: 0" (line 1487). After the driver's print of
itself, 107 lines end "as-expected", 5 of them controls; none ends ": no".
The driver as run has sha256 905a9c64... (line 11), equal to
`m10p5-p2-verify.sh` here.

## What the log shows

- ANTHROPIC_API_KEY unset (line 433); the tree clean at the start (line
  444); 41f61e4..HEAD holds exactly 4 commits (line 450).
- The gate printed PASS for each of its nine steps (line 573).
- The generator's tests, 5 passed (line 590); the comparison's test,
  PASS, 19 ok and no FAIL (line 617).
- Generation 1: 8 inputs (3 by substitution), 13 cases, 13 outputs, 353
  manifest items (line 638); the two generations hold the same 23 files,
  byte for byte (line 690); the manifest marks exactly the three inputs of
  ruling C 1 as built by substitution (line 700); the checklist holds 24
  lines to fill (line 726).
- Every output against its input with tools/xlsx-diff: each of the 13
  touches exactly its listed entries, every other entry identical
  (lines 772 to 1374, one line per output; the last, c09-history-unedited,
  touches none).
- LibreOffice headless opened every output, 13 ok (line 1383).
- The stage holds exactly the 24 listed files (line 1417); the staged
  opener is the repository's at HEAD (line 1444); the corpus's 39
  workbooks were hashed (line 1447) and no staged file has a corpus
  workbook's sha256 (line 1448); the zip holds every staged file once,
  stored, and tests clean (line 1454).
- The privacy scan over 41f61e4..HEAD scanned 4 commits with 0 findings
  (line 1474); the tree clean at the end (line 1478); HEAD did not move
  (line 1479); no NUL warning in any output (line 1481).

The stage, never committed: `<stage-root>/excel-check-m10-2026-12-11/`
and its zip, 131652 bytes, sha256 f02a675d24741a69baed9d475646fa10012c2d2bc2a0adcfdc38331d517b7307 (line 1456). This is what the
maintainer carries to the Excel machine for P3. The run's UTC date was
2026-12-11 throughout.

## The manifest's order (ruling D 2)

The manifest lists every width of a workbook before its cells, so in the
Excel mode a cell's shown text is read after Excel's own fit, and the
comparison of shown texts between the two modes rests on that order.
`manifest-order.txt`: 353 rows; 13 output files, 3 with width rows; 0
files where a width row follows a cell row; the control, the same
function on a planted width after a cell, counts 1. The kind counts
there (cell 254, width 72 and the rest) equal the log's (lines 717 to
723).

## The parse check (ruling D 3)

`parse-check.txt`: the opener at 9ff0c89 (sha256 684deed76631e6d60b26c524a28183b28cd4aa406d4875b232b854a5d3a5dd98) parsed by the
Windows host's PowerShell parser alone, before the interrupted run,
"parse errors: 0"; its control, a broken three-line script, gives 3
errors. It was made once, outside the driver, and is not repeated for
this run: the opener has not changed since (the staged opener is the
repository's at HEAD, line 1444, and 9ff0c89 is the commit that last
touched it).

## After this commit

The logged run's build target under `<phase>/logged` is removed by the
form of ruling E 3 after this record commit, its size printed first; the
report to planning gives the figures. The maintainer confirmed that
removal in the implementing session.

## Independent check

`independent-check-1.md` holds the answer of a fresh subagent, verbatim
under a short header: Q1 YES (two notes), Q2 YES, Q3 PARTLY. After it,
this record changed in two places only: this paragraph, and the
citation of the per-output entry checks (its gap 1), which now reads
lines 772 to 1374 in place of line 1374. Its other points stand for
planning:

- The opener's sha256 684deed7... is in no file of the check's inputs;
  gate.log checks that the staged opener equals HEAD's (line 1444) and
  does not print the hash. The implementing session took it from
  `git show 9ff0c89:scripts/excel-check-open.ps1 | sha256sum`, which no
  log prints.
- The base commit's subject is in no primary of the check.
- Resting on the implementing session's account alone: the parse check's
  time (from emend-8a's session transcript), the maintainer's
  confirmation of the target removals, the move of the wrong run's stage
  and zip into `superseded-2026-12-11`, and who fixed the mount and the
  keepalive.
- Notes on the diff: case 5 uses Verdana to stand in for DejaVu Sans on
  the Excel side, a choice ruling D 1 accepted; the comparison has two
  operational outcomes, missing and error, beside equal and differs,
  which class no difference.
