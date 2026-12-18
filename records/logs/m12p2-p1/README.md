# specs/0069 P1 logs: the fourteen text functions

These logs cover `specs/0069-calc-functions-fourth-set.md`, "Text (P1)",
under planning's ruling A (in the spec at 616fbb5) and ruling B. Ruling B
reached this session as a file outside the tree, sha256 e41e950b...; it
goes into the spec after this record, and it was handed to the
independent check as that file.

- `<phase>` is `<home>/.cache/emend-build/m12p2-p1`.
- `<build>` is `<home>/.cache/emend-build`.
- `<corpus>` is `<home>/emend-testing/corpus`.

## The commits

Oldest first; their parent is 11d5812, main as pushed at `specs/0068`'s
close-out. The run log prints the last six (run.log 463-469) and checks the
chain (lines 473-476) and origin's main (line 479).

- 953ca91: planning's documents (specs/0068 ruling K, the close-out
  verification, specs/0069, ROADMAP).
- 4fbb582: the carry of `specs/0068` ruling J 1, tests alone.
- 616fbb5: planning's ruling A.
- 27da055: the fourteen text functions.

Ruling B item 3 gave the word for the logged run: the tip 27da055, the
driver's sha256 ae52ceed..., and a new run directory. The log prints the
invocation and the driver's sha256 (run.log 11 and 13). The run directory
shows only as `<run>`, and the driver refuses one that exists.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run at 27da055 | 3e5843505a09ed59a2754d9df07657ed8c38ddc1dcc031dc88cb87ff1600243a |
| dry1-run.log, dry run 1 at 27da055 | 7e252a8e13755156b34316c9393fdfeee67888a5dfba96779ec2453545eebbe3 |
| m12p2-p1-run.sh, the driver of both runs | ae52ceedf07e568af1ca6eb4a4a327e55280123fd8b0bb1eb742d67b3c7ef6fd |
| design-note.md, the P1 design note planning read for ruling A | 48bb49986292150fd5c92df396e9c87bc49465cb242f2f8f325ca295d9a4f164 |
| independent-check-1.md, the independent check | (in the commit) |

The driver's header (its lines 2-4) says it was made from `specs/0068`
P1's (records/logs/m12p1-p1/m12p1-p1-run.sh), as ruling A 8 asks.

## Dry run 1

- Ran at 27da055 from 2026-12-18T12:49:59Z to 13:02:54Z (dry1-run.log
  2 and 1648).
- 99 checks and controls as expected, 0 not, 0 FINDING lines, exit 0,
  no home path (dry1-run.log 1645-1652).
- Ruling B read it and gave the word.

## The logged run

It ran from 2026-12-18T13:03:49Z to 13:16:43Z (run.log 2 and 1648) and
exited 0 (line 1651). Summary: 99 checks and controls as expected, 0
not, 0 FINDING lines, "run log checks all as expected: yes" (lines
1645-1649). No line holds a home path (line 1652).

- The commits (lines 463-504):
  - the code commit is HEAD and the tree is clean (470, 472);
  - the chain (473-476) and origin's main (479);
  - the four messages (480);
  - each doc commit's files and the briefs' sha256 (483-486, 492-493);
  - the carry's two files, which add lines alone (487, 491);
  - the code commit's eight files (494);
  - the core, the manifests, the lock file and the tools untouched since
    11d5812 (496);
  - one mention of unsafe (499);
  - ASCII with no U+2014 (500);
  - lib.rs's "52" kept (504).
- The gate exits 0 with PASS on its nine steps (lines 516-517), and
  emend-calc depends on emend alone (line 522).
- Tests:
  - on the host: emend-calc 283, calc-survey 124, ref-survey 31 (lines
    817, 952, 994);
  - on i686-unknown-linux-musl, the same (lines 1306, 1441, 1483);
  - emend-calc's tests by module: aggregate 22, math 13, statistics 6,
    text 26, and the other modules as the driver's CALC_MODS states them
    (lines 995-1012 and 1484-1501), checked on each target.
- The core's budget: 989560 - 533216 = 456344, unchanged (lines
  1572-1573).
- The counts over the 39:
  - --whole read 39 workbooks (line 1613);
  - written by Excel 1640 1633 3 2 2 0, and all 263528 263043 175 277 3
    30, as read, agree, differ, kept, refused and stale (lines
    1614-1615); both rows equal the record's (lines 1621-1622);
  - against `specs/0068` P3's logged output, the fresh output gains 118
    lines: 14 x 7 total lines, 14 function lines, and the new class's 6
    (lines 1628-1629). Each is 0 or unproven (line 1638), and the rest
    is the base byte for byte (line 1640).
- The new class `code_page_not_read` (ruling A 2) is 0 in each of its six
  lines (lines 1630-1637): whole.refused, by excel, other and absent, and
  the two precedent lines.

The function count, 111, is fixed by emend-calc's test
`the_functions_are_found_in_any_case_with_their_limits`
(`FUNCTIONS.len()`), which passed on both targets.

Apart from times, free space and timings, and the order of the test
result and Compiling lines that cargo prints in parallel, the logged
log's lines match dry run 1's.

## The independent check

independent-check-1.md holds the answer verbatim: PARTLY, YES, PARTLY.
After it, this README was changed only at the three statements its
question 3 named:
- the modules not touched by P1 are cited to the log's module lines
  rather than called unchanged;
- the driver's origin is cited to its own header;
- the comparison with dry run 1 names the order of cargo's lines.

Its points on the code go to planning, unchanged in this record:
- SEARCH still costs the text's length times the pattern's when the
  head holds a `?`, or when a long fixed segment follows a `*`;
- `CODE` of U+0000 gives 0, where the module doc says from U+0001;
- the `SUBSTITUTE` length tests land at 32766 and 32768, not at 32767.

## Not done in P1

The reference run of the 14 against LibreOffice and their tagged cases
are part 2's P4, and the Excel check is part 4's. P1 writes no document
sentence.
