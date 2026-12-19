# M12 part 4 P1: the tool and the set (specs/0071)

The record of P1 of `specs/0071-excel-check-and-release-0-4-0.md`, "The
tool and the set (P1)", under planning's rulings A, B and C. It holds the
logged run, the two dry runs, the drivers, the design note, the gate of
the tool commit, the stage's three text files and the independent check.
It does not hold the three workbooks or the zip (ruling C 4).

## Commits (local; origin main 6f23cdd)

- 7c9b5fd: the doc commit of specs/0071 (778b9ebf...), specs/0070
  (df7239fe...) and ROADMAP (81d00ce3...).
- 39e8464: the doc commit of ruling A (specs/0071 33e04ee6...).
- 6a11143: the cases tool. `tools/calc-survey/cases/0070.txt`,
  `src/cases.rs`, `src/cases/tests.rs`, `src/main.rs`:
  - the five carried points of specs/0068 ruling J 2;
  - the modes `--cases-manifest`, `--cases-excel` and `--cases-results`;
  - irr-18, `IRR(TRUE)` under `E5-irr-text`, after irr-17;
  - 12 tests.
- 41b23f4: the opener's change 3, `scripts/excel-check-open.ps1`
  (`-Mode cases12`).
- 58b7fcf: the doc commit of ruling B (specs/0071 d8ae92e1...).

The logged run ran at 41b23f4 with HEAD at 58b7fcf, which changes the spec
alone (run.log 782-785).

## Files

| file | what | sha256 |
|---|---|---|
| run.log | the logged run | 74ccd57f79fd2023c5f2c6cab072bef0e12f8713509a265ca0282307d420cade |
| dry2-run.log | dry run 2 | ee25ff576cd3da2f0929759b9d14c5aaefc775b59cbfd2b9b32614fdfefc6255 |
| dry1-run.log | dry run 1 | 9274a8762760a2a754e47d6c212f77e0949fadb1f4c6bd54012798dedf994e51 |
| m12p4-p1-run.sh | the driver of dry run 2 and of the logged run (a byte copy) | 5392049e9602261d03293e3d682a12a9b3ee9c343a38185436d17c194d4a013e |
| m12p4-p1-run-dry1.sh | the driver of dry run 1 | 74f60690e92743eb6b7b20493514604aaf99b4cf7dee792c8a00e938a37d4c87 |
| design-note.md | P1's design note, as ruling A read it | 797ac343edcc762212fd56759ba4bf2e6e7b95a3d2872fbb91564ecab603ed57 |
| gate-code1.log | the gate on the tree at 6a11143, before the opener's commit (the log holds no commit id) | ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7 |
| stage-README.txt | the staged README.txt | 6adf1719ca97129f9bcb3ebef923569e955c7bfaaa8850e93705974e16cc7407 |
| stage-checklist.txt | the staged checklist.txt | b5ba6bfd006dd0423a597a9020672a08e3ff83deea4f5812a67127b1f85cac33 |
| stage-manifest.txt | the staged manifest.tsv, byte for byte (the repository's `.gitignore` ignores `.tsv` names, so the record's copy is named `.txt`) | 4b68839a60c63f21848854bee1152f906294b75524671aa3211df799412f7e1e |
| independent-check-1.md | the independent check | (in the commit message) |

## The logged run (run.log)

It ran from 03:46:36Z to 04:00:09Z on 2026-12-19, in mode `run`, and ended
with 187 checks as expected, 0 not, 0 FINDING lines, script exit status 0
and 0 home paths (run.log 3827-3834).

- The gate: 9 PASS, exit 0 (846-847).
- Tests on host and i686 (1207, 1363, 1405, 1406, 1780, 1936, 1978,
  1979):
  - emend-calc 343, unchanged;
  - calc-survey 145, 27 of them in the cases module;
  - ref-survey 31.
- The core's budget: 989560 - 533216 = 456344, unchanged (2070-2071).
- The counts over the 39 are the record's, and the `--whole` output is
  specs/0070 P2's (m12p3-p2) byte for byte (2119-2126).
- LibreOffice, keyed by case id, each file whole, with stale, not read,
  mismatched, not reported and missing all 0 and both controls 6:

  | file | written | agree | differ | refused | untagged | lines |
  |---|---|---|---|---|---|---|
  | 0068 | 387 | 317 | 68 | 0 | 0 | 2298, 2300 |
  | 0069 | 281 | 224 | 44 | 11 | 0 | 2455, 2457 |
  | 0070 | 137 | 79 | 47 | 9 | 0 | 2588-2592 |

  - The workbooks of 0068 and 0069 are byte-equal to their logged runs'
    (2136, 2310).
  - irr-18 is a tagged difference: emend-calc gives `#NUM!`, LibreOffice
    `#VALUE!`, as for irr-17 (2590-2591).
  - The npv-9 plant gives one more difference (2619-2620).
- The Excel route, with emend-calc's own values standing in for Excel's
  and sumsq-1 planted:
  - manifest.tsv: 805 case lines (3433).
  - results-cases12.txt: 805 lines (3443), naming the manifest's
    (case, file, row) in order (3444).
  - `--cases-excel`, each file whole:
    - 0068 agree 384, differ 1, refused 0;
    - 0069 agree 268, differ 0, refused 11;
    - 0070 agree 126, differ 0, refused 9.
  - The one difference is sumsq-1, untagged, 25.0 against 26.0 (3546,
    3555).
  - two_step, implicit, array and unknown_lines are 0 in each file. The
    refusals equal LibreOffice's.
  - With sumsq-1's line dropped, the case is missing and the comparison
    is not whole (3780).
- The opener:
  - Each of the five lifted functions has its body at 7c9b5fd
    (3785-3789).
  - With change 3 taken out, the file is the one at 7c9b5fd byte for
    byte (3793).
  - The parser was not run (3796, ruling B 4 and ruling C 3).
- The stage and its zip (3797-3825):
  - The stage is `<corpus>/work/excel-check-m12-2026-12-19/`, `<corpus>`
    as the spec uses it. The log's roots differ: its `<work>` is
    `<home>/emend-testing/work` (run.log 10), the spec's `<corpus>/work`,
    and its own `<corpus>` is `<home>/emend-testing/corpus` (run.log 9).
  - The zip is `<corpus>/work/excel-check-m12-2026-12-19.zip`, 50010
    bytes, sha256
    892627b27579522029921244d2a96103d32d5938af1fa6a9a36d4b2233faa5d2.

The staged files, with their sha256 (3800-3806):

| file | sha256 |
|---|---|
| README.txt | 6adf1719ca97129f9bcb3ebef923569e955c7bfaaa8850e93705974e16cc7407 |
| checklist.txt | b5ba6bfd006dd0423a597a9020672a08e3ff83deea4f5812a67127b1f85cac33 |
| excel-check-open.ps1 | cc797d5e7a531cfe0a6abf1741f0bca03b4afb8fa5edb92e440bbbcd7276f256 |
| files/cases-0068.xlsx | 6da751d4a27c3927fda329226f79b51a26623e120ca3940038961b85484666a4 |
| files/cases-0069.xlsx | 73b15d3b67e34bc1480118474f885e5b59725d714c30955b2734ee57736b93fd |
| files/cases-0070.xlsx | 88939508bbddfac17673ae8aaddfbf5e1cf3b1e6142fdab97ee7bfcaface9316 |
| manifest.tsv | 4b68839a60c63f21848854bee1152f906294b75524671aa3211df799412f7e1e |

These are equal to both dry runs' staged files. Each zip's sha256 differs
(dry 1 e1cdc493..., dry 2 9c553a4c..., logged 892627b2...) because the
zip stores each file's modification time.

## The dry runs

- Dry run 1 (dry1-run.log): 182 checks as expected and 3 not, all three
  the driver's. The cases module's test count was written 24 where the
  module has 27 (dry1-run.log 1386, 1959). The third file's check read a
  positional parameter its inner shell does not have (2572-2573).
  Ruling B 1 and 2 name the fix.
- Dry run 2 (dry2-run.log): the two fixes, the chain gaining the doc
  commit of ruling B, and the parser stated as not run (ruling C 2): 187
  as expected, 0 not, 0 FINDING.

## Notes

- Things that differ from the design note, accepted in ruling B 3:
  - The table's name in the checklist is Tbl, since T1 reads as a cell
    reference and the core refuses it.
  - The zip is made by Python's standard library, as no zip program is
    installed.
- The logs hold one line with a character outside ASCII, LibreOffice's
  value for the fictional case char-5 (`CHAR(200)`,
  `tools/calc-survey/cases/0069.txt` line 108, refused by emend-calc under
  `A2-code-page`): run.log line 2409. The record of specs/0069 P4
  (`records/logs/m12p2-p4/run.log`) holds such lines too.
- The independent check's residual risk on the opener (the shared block
  now runs before the m11 mode's setup lines): at 7c9b5fd the moved lines
  (180-233) name none of `$here`, `$manifest`, `$editsPath`, `$results`,
  `$cycles`, `$machine`, `$text`, `$lines` or `$edits` (a grep over
  them finds none), so moving them does not change what they read.
- The zip did not go to the maintainer from the implementing session
  (ruling C 5).

## The independent check

The check's answer is in `independent-check-1.md`, verbatim, under a
header giving its inputs' sha256. It answers YES, YES and PARTLY. This
README was fixed at its question 3 points: the gate log's commit, the
stage's roots, the source of `CHAR(200)`, the line citations (2590-2591,
2619-2620, 3546, 3797) and "specs/0070 P2's". Two points stay as notes for
planning. The design note's full sha256 is not in the check's inputs; it
is the file in this record. The word's time: ruling C's message arrived
before the logged run was started, and its file was written at 03:46:34Z,
two seconds before the run's start (run.log 2).
