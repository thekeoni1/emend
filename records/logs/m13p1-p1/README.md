# M13 part 1 P1: where the core's bytes go (specs/0072)

The logs behind `records/size-attribution-m13-2026-12-26-ac2758a.md`, under
planning's rulings A, B and C of `specs/0072-core-size-attribution.md`.

## Commits (local; origin main a887013, 6 behind ac2758a)

- 92f0e64 the spec and the roadmap; 65a9ecb ruling A; f3d0df2 ruling B;
  617075c ruling C.
- a7c1e26 `scripts/size-attribution.py` and its test.
- ac2758a the fix of ruling C 2 and its test case.

## Files

| file | what | sha256 |
|---|---|---|
| run.log | the second logged run, at ac2758a: the record's | 6e1a36c6f5014142adb50226bc71e1fc9cae2dd08d875edd6c3370d01cf2e62a |
| logged1-superseded-run.log | the first logged run, at f3d0df2: SUPERSEDED, see below | 7f86a2ad43f74f9914f9c27377d8c58ae817c9a24ef40a6aaede94e1d04d81cb |
| dry1-run.log | the dry run, at a7c1e26: carries the same fault | 13f4462406ce94825ecdd4c337dcd839a40ad5e9648e614717b5677c90dc4e94 |
| units.txt | every piece of the core probe: section, bytes, unwind bytes, owner, name; the second logged run's | 58f10cf70c0e65a5368e94ec78a7194b3eaf1323ef67e3a401dc4614d0dd2da8 |
| m13p1-p1-run.sh | the driver of the second logged run | e2229ae5f8cd3f17ab429e9cecd88c6c5e6f4603d1c4d319e7148bbc62ca1849 |
| m13p1-p1-run-logged1.sh | the driver of the first logged run | 9fbf17c3fa05ffd1a456b7a7bc603f20573a3bd4e34b74302d94223a8c17fa3d |
| m13p1-p1-run-dry1.sh | the driver of the dry run | eb3f1049c118777057667e986b9f593051381ba7911cb24609f32f619232f683 |
| design-note.md | the design note ruling A accepts | 82c9ef37dd65a7500b2dffb54f045f56d940cea0360c0d78b51a377ddfaf5201 |
| stop-report.md | the stop report after the dry run; its figures carry the fault | aa8489d114a814e6530e2215e10d144f71fa6046503cbdc23e7173e3be5b175e |
| proof-1-committed-script.txt | ruling C 2: the new test on the script of a7c1e26, FAIL | a67e2b3369e3a586f7c94e0eb5b2ba02c7b2481ea866bdb46324d9355b1591ed |
| proof-2-fixed-script.txt | ruling C 2: the new test on the fixed script, PASS | f05d07d9f77ef91f0f89c1acb9f2ff0076e1d5c86d00af311f0386eb16e9aa61 |
| independent-check-1.md | the independent check of the second logged run, of this record's draft and of the candidates' note's | (in the commit message) |
| independent-check-2.md | the same checker's check of the corrections | (in the commit message) |

## The second logged run (run.log)

It ran from 20:15:08Z to 20:28:07Z on 2026-12-26 in mode `logged`: 94 checks
and controls as expected, 0 not, 0 FINDING lines, exit status 0.

- The budget: 989576 - 533216 = 456360, 2392 under the ceiling, unchanged
  (line 614).
- In both probes every section of the build with symbols equals the stripped
  build's, by size and by content, the build id's content apart (636-637).
- The owners sum to both probes' section bytes; the driver added the printed
  rows again (1071).
- The gate: nine PASS (1090, 1093, 1099, 1105, 1108, 1111, 1114, 1117, 1127).
- The script's test: 48 ok.
- The planted controls: a changed byte, a removed map line, the other
  probe's map, a renamed crate, a budget and a ladder one byte off, a planted
  path and a planted address, each caught.

## The proof of ruling C 2

Each file is the output of `python3 -I -B scripts/size-attribution-test.py`
with ac2758a's test, before that commit: proof-1 with a7c1e26's script, exit
1, two FAIL lines; proof-2 with the fixed script, exit 0, 48 ok.

## The independent check

Its answer is here verbatim. It read the draft; the record's last two
sections and this file were corrected after it (its D2, D3, D8, D9 and D10).
The script's own output was not changed, so the sentence D2 calls wrong still
stands in the record's "The owners", with the correction in its last section.
D1 and D4 to D7 are about the candidates' note, which stays outside the tree
and was corrected.

The second answer, verbatim too, is on those corrections. It found no wrong
number and five loose or open points (E1 to E5). E2, E4's `crc32fast` and E5
were then corrected here, E1 and E3 in the candidates' note. No check read
these last changes. E4's other point, the status lines of the roadmap and the
spec, is planning's.

## The first logged run, superseded

It ended with exit status 0, 87 as expected and 0 FINDING lines: its checks
do not see the fault. The cause and the figures it had wrong are in the
record, "The runs this record replaces". No record was committed from it. The dry run carries
the same fault. No dry run was made between the fix and the second logged
run (ruling C 3).

The linker's maps hold home paths and are not here; the record gives the
second logged run's two by sha256.
