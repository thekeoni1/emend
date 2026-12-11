# Milestone 10 part 5 P3: the Excel check's results, two rounds

Spec: `specs/0058-excel-check-and-release-0-2-0.md`, P3, planning's rulings
G to L (committed; K in 4665078, L in 91645ae). Planning's classing of the
results and its word for the logged run are ruling L; the logged run was
made on 4665078, before L was committed. The record of the check itself is
`records/excel-check-m10-2026-12-11.md`, planning's fourth text copied byte
for byte (sha256 758aa0849d12c8ce659c1969ebffb9bc597e0655d2dbb6ce4c5a11aabf6aca3b).

The record went through four texts. The first was stopped by the
implementing session's own pass; check 1 read the second; check 2 read the
third. The fourth was written by planning after check 2 and answers its
points as follows: (a), (b) and (i), the head's list of sources now names
the spec itself (its decisions, its P3 section for the gate, its Phases
table and verifications for the commits) beside rulings G to L; (c), the
defined name has its own bullet (emend writes `#REF!`, Excel reads it back
as `=#REF!#REF!`); (d), the 11 lines are split into nine of text alone and
two of the chart; (e), the form Excel repairs is given as ruling H 1's
conclusion; (f), four variants say repair and the fifth's field is empty,
ruling H 1 reading it as repaired; (g), the negative date reworded to what
the log shows; (h), the result stated as planning's reading. No independent
check has read the fourth text (two checks per phase, planning's ruling);
planning verifies it from primaries.

Round 1 is the stage P2 wrote at 9ff0c89 (`excel-check-m10-2026-12-11`),
the round that found the gate items. Round 2 is the stage P3a wrote at
78faaee (`excel-check-m10-p3a-2026-12-11`, record `records/logs/m10p5-p3a`),
the round that answers them. The maintainer ran the opener in both modes
on both stages and filled each checklist; the machine section is the same
file for both rounds.

## Files

| File | What it holds | sha256 |
|---|---|---|
| results.log | the logged run on 4665078: the free space, HEAD and the tools; for each round the stage against its zip, the files brought back, the lines with a message, the comparison with counts by result and by kind and every line not equal, the checklist as filled; the machine section once; the scans and the tree at the end | efe9d9b7e5261f948d4b1087896c1ac29b155827aec2157d47ef7afa85d1da25 |
| m10p5-p3-verify.sh | the driver as run | 56131851b62d0c3fc3deebaad23f4c4e2e98cceb560996315da71891172bca36 |
| compare-round1.txt | round 1's `compare.tsv` as the run wrote it, byte for byte (renamed: the gate's hygiene step refuses a tracked path ending `.tsv`) | 3bc6bfd31a59563e495d0ed3b0170c460419e8bf91e6efdce26a59528b77a73e |
| compare-round2.txt | round 2's `compare.tsv`, the same way | 72d86f9f4737dc491eda421ff571e8f50592b9b40b8565c097a53f6770fdd53d |
| checklist-filled-round1.txt | round 1's `checklist-filled.txt`, byte for byte | 4d3094a41fe31072b67152cb0c419aa346c748b58e16e6e5ed2ba09cb23e3672 |
| checklist-filled-round2.txt | round 2's `checklist-filled.txt`, byte for byte | b140e50724180bc31a3422e52851f18543170ae4dc0d9a7944a08d584ac1896d |
| m10p5-p3-variants.py | the script that wrote the five variants of round 1's removal output (ruling G 3) | 3bb5b1065c821a550cc5d36d671b760209d8f6a49c0eda946d8f44e523962977 |
| variants-run.txt | that script's output as kept from its one run | c14e99f4ff91ad2f05b82ee5d03f180215aeccbc2f5b703aa59ee4472a968f67 |
| fill-in-filled.txt | the maintainer's answers on the five variants, byte for byte (ruling H 1) | 00e51e4651bc5bad29def959360e408de4530a8e37e31b2625720ab391d4e602 |
| independent-check-1.md | the first independent check's answer on the second text, verbatim but for one path written `<home>/...` (the header says so and gives both hashes) | 2c934f469356214ddd71efcc094bb31e62d3be53c0f91f63d577bb6adbd0c605 (the answer as committed) |
| independent-check-2.md | the second check's answer on the third text, the same way | 718aa779adca64f09a60c05cd92e8eff2c0b6904d0d386206990e802d99e6265 (the answer as committed) |

Not committed: any workbook (the set, the variants, Excel's own delete of
case 2's input, read by planning under ruling H 2) and the three zips. All
file names in these files are of the generated, fictional set.

In `fill-in-filled.txt` the V3 line leaves "repair or clean" empty and gives
the notice's words; ruling H 1 records V3 as repaired.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by that
command's own output; every line the driver prints begins `# `. The roots
are declared in the log's first lines. No file here holds a home path.
The string `/home/` stands only as the driver's text-check pattern (the
driver's one line and its copy in the log) or in prose naming that
pattern: this paragraph and lines of the two checks' answers.

## What the log shows

- The environment and the tools (lines 460 to 475): 217 GiB free, over the 40 GiB stop; HEAD
  4665078, the tree clean; the opener and the comparison unchanged since
  9ff0c89.
- Round 1 (lines 476 to 734): the stage and its zip as P2's log gives
  them; 353 items, 262 equal, 82 differ, 9 error; 91 lines not equal; 24
  checklist lines filled.
- Round 2 (lines 735 to 1001): the stage and its zip as P3a's log gives
  them; 407 items, 302 equal, 104 differ, 1 error; 105 lines not equal; 25
  checklist lines filled; one line with a message, in read mode.
- The machine section once, round 2's the same bytes as round 1's (lines
  1002 to 1008).
- The end (lines 1009 to the end): no target, the tree clean, HEAD
  unmoved; 0 checks or controls not as expected, 0 FINDING, exit status 0.

## Dry runs, one logged run

Three dry runs went before the logged one, under the phase directory, not
committed:

1. d1, driver 15da8c5a8ee7a0da8f01f55503bdb4f97bc43269c192fa02c8d68d2f9db03aae
   at a8b8ddb, round 1 alone, log
   65f1ce9e2e3f5217c56bfae29a8c9fa58fc619c14f2cddb79f5d01ab03ee0f5d: 2 not
   as expected, both the driver's (the machine section's registered signs;
   a checklist control that changed a blank line). Fixed under ruling G 5.
2. d2, driver 53a4d754db5f03307c5ebee146789a8a55c3ec8776b131a8a7f9e50b4adf7e5e
   at a8b8ddb, round 1 alone, log
   d671e5e87bbeba2980af376f7b9bd3419767079d744b40ce6e6a052704668014: 2 not
   as expected, the tree not clean at the start and the end (the
   uncommitted spec).
3. d3, driver 56131851... (this one; taking both rounds, ruling K 2) at
   4665078, log 5adabf0c9087c33efef6dd6f7868df4de817cb25bd8f10622bd0510e05ec511f:
   0 not as expected, 0 FINDING, exit 0.

The logged run, once, on planning's word: the same driver and arguments as
d3, log efe9d9b7...; both rounds' `compare.tsv` are byte-identical to d3's.
