# specs/0068 P1 logs: logic, information, counting and statistics

specs/0068-calc-functions-third-set.md, "Logic, information, counting
and statistics (P1)", planning's ruling A (in the spec at 8cdfb85), and
ruling B as planning's message gives it (planning writes B into the spec
after this record; the message is not in the repository and was handed
to the independent check as a file). `<phase>` is
`<home>/.cache/emend-build/m12p1-p1`, `<build>` is
`<home>/.cache/emend-build` and `<corpus>` is
`<home>/emend-testing/corpus`.

The commits of P1, oldest first, as the run log's `git log` prints them
(run.log 452-455):

- 4293234 M12 part 1: commit planning docs (specs/0068; ROADMAP Milestone 12)
- 8cdfb85 M12 part 1 P1: commit planning docs (0068 ruling A)
- 9a21e67 M12 part 1 P1: OR and the ten functions of information (0068 ruling A)
- d18fe25 M12 part 1 P1: the eighteen of counting and statistics (0068 ruling A)

Their parent is df63265 (specs/0067 ruling M's doc commit, local), one
commit after main as pushed, 9611f15 (run.log 456-457, 465-467).

Planning's word for the logged run (ruling B item 4, by message) named
the tip d18fe25, a clean tree, the driver's sha256 ef9704bb... and "mode
logged". The driver has one mode, `run` (m12p1-p1-run.sh line 48); it
was run unchanged with that mode (run.log 11), so this record's word is
ruling B's with that mode, a departure planning is asked to accept. The
log shows RUN_DIR only as `<run>`, a directory under `<phase>` (run.log
5); the implementing session ran it in `<phase>/logged`, once, which the
log cannot show.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run | e1e7fe90992b2ba941693bcdd36b0237f78fcff80d92f2e3e573f549cc7714db |
| m12p1-p1-run.sh, the driver of the logged run | ef9704bb523c80ea9dbe9f9c5ce8e51fcf1ce88ded9566641bef57cb562208e8 |
| dry1-run.log, the dry run at d18fe25 | 35c312528c855c0c8d9f34119edbdf3dcffe0092359d6eca1c5024a2f3bb8a91 |
| m12p1-p1-run-dry1.sh, the driver of the dry run | 3148bc4a7309f5f50dace4a08b6efb455fcfc0f401db8ef7907cba9dcf3f8ccb |
| design-note.md, the design note planning accepted by ruling A | b94482f2f36fc1163b6a58d5c9accd42a613ad00f0d82262e4358a755269c443 |
| independent-check-1.md, the independent check (its answer's sha256 in its header) | (in the commit) |

## The dry run

It ran once at d18fe25 and ended with exit 1: 93 checks and controls as
expected, 1 not, 0 FINDING, no home path (dry1-run.log 1543-1550). The
one "no" was the driver's: it expected the core's budget at 456360, a
stale figure from part 6 P3b, and measured 989560 - 533216 = 456344, the
figure last recorded (records/logs/m11p6-p4/README.md line 141). The
named fix sets the expected figure to 456344 with a comment citing that
line; the two drivers differ in those lines alone. Planning's ruling B
accepted the fix with no second dry run.

## The logged run

It went from 2026-12-18T00:14:34Z to 2026-12-18T00:27:11Z (run.log 2
and 1549) and ended with exit 0 (line 1552). The summary (lines
1546-1550): 94 checks and controls as expected, 0 not, 0 FINDING lines,
"run log checks all as expected: yes". No line holds a home path (line
1553).

- The commits: the chain, the file lists (two doc commits, five files in
  9a21e67, twelve in d18fe25), the doc files' sha256 against the briefs,
  and each message (ASCII, the Co-Authored-By line its one trailer, no
  Claude-Session line) (lines 458-477).
- The core, the manifests, Cargo.lock and the tools are untouched from
  df63265 to d18fe25; emend-calc's one mention of unsafe is lib.rs's
  forbid; no U+2014 and no non-ASCII byte in the commits' files;
  lib.rs's "52" stays (ruling A 4) (lines 478-487).
- The gate exits 0 with PASS on its nine steps; emend-calc depends on
  emend alone (lines 489-505).
- The tests on both targets: emend-calc 253 (each of its 17 modules at
  its count), calc-survey 118, ref-survey 31, on the host (lines 770,
  899, 941) and on i686-unknown-linux-musl (lines 1222, 1351, 1393).
- The core's budget: 989560 - 533216 = 456344, unchanged (lines
  1481-1482).
- The counts over the 39 (ruling A 5): calc-survey --whole exits 0 with
  nothing on stderr and reads 39 workbooks (lines 1503-1522). Written by
  Excel: read 1640, agree 1633, differ 3, kept 2, refused 2, stale 0;
  all: read 263528, agree 263043, differ 175, kept 277, refused 3, stale
  30 (lines 1523-1524). Both rows are the emend-calc rows of
  records/compare-ironcalc-2026-12-17-f7d5939.md (lines 1530-1531).
- The line comparison with specs/0067 P1's logged --whole output
  (`<build>/0067-p1/logged/whole.txt`, sha256 3073be68..., outside the
  repository): the fresh output gains exactly 232 lines for the 29 (29 x
  7 total lines and 29 function lines), each 0 or "unproven", and the
  rest is that output byte for byte (lines 1535-1541). The output is
  compared by counts, not as a file (ruling A 5); its sha256 is
  1307bfcc... (line 1503).

## The independent check

independent-check-1.md holds the answer verbatim: PARTLY, YES, PARTLY.
After it this README was changed only at the statements its question 3
named (the dry run's summary lines, the RUN_DIR statement, two line
ranges). Its points on the code are not changed in this record and go
to planning: CORREL's extra `#DIV/0!` is for the first argument all
equal, where the design note's text said the second (the code's rule is
the one that adds a case; the second all equal is already `#DIV/0!` by
SLOPE's rule); the shared readers are `numbers`, `second` and `array`,
not `numbers` and `area_numbers` as the note said; STDEVP and VARP have
no test of a returned error, and MINA none from an area; and ruling B's
"mode logged" was run as the mode `run`.

## Not done in P1

No document sentence (ruling A 4); the reference run with LibreOffice,
the cases ruling A 3 and A 6 name, and the size are P3's.
