# specs/0068 P2 logs: math

specs/0068-calc-functions-third-set.md, "Math (P2)", planning's ruling C
(in the spec at be1e30b) and ruling D (in the spec at d3ba6c0), and
ruling E as planning's message gives it (planning writes E into the spec
after this record; the message is not in the repository and was handed
to the independent check as a file). `<phase>` is
`<home>/.cache/emend-build/m12p1-p2`, `<build>` is
`<home>/.cache/emend-build` and `<corpus>` is
`<home>/emend-testing/corpus`.

The commits of P2, oldest first, as the run log's `git log` prints them
(run.log 468-471, newest first there):

- be1e30b M12 part 1 P1: commit planning docs (0068 ruling B, P1 verification, ruling C; ROADMAP)
- ad0d005 M12 part 1 P2: the carry, tests alone (0068 ruling C 3)
- d3ba6c0 M12 part 1 P2: commit planning docs (0068 ruling D)
- a59bf3b M12 part 1 P2: the sixteen of math (0068 ruling D)

Their parent is bd674f9 (P1's record, local), six commits after main as
pushed, 9611f15 (run.log 480-483).

Planning's word for the logged run (ruling E item 4) named the tip
a59bf3b, a clean tree, the driver's sha256 c5b92618... and its one mode
`run`, in a fresh run directory. The log shows the run directory only
as `<run>` (line 5); the driver refuses a RUN_DIR that exists (the
script's line 66, echoed at run.log 80), so the directory was fresh. The
implementing session ran it once in `<phase>/logged`, which the log
cannot show.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run | 90753dedc365d7a1aec96df37860407edc16abe4d6558493ef618af71d61d1cf |
| dry1-run.log, the dry run at a59bf3b | bc8533e9466732952a4b46f78ea7ef0263c73ad0c999fffb1e36ff0fd2d00b1e |
| m12p1-p2-run.sh, the driver of both runs (the dry run's copy is byte-equal) | c5b92618a4248b11c7d6ff5f4a8bebe6657929b9d481f1d6de6aa27a202cd2f3 |
| design-note.md, the design note planning accepted by ruling D | ff560ff77a867fa88dd4fc9dfb2aa7b31c40a04644db0f1fe934121d1f332c41 |
| independent-check-1.md, the independent check | (in the commit) |

## The dry run

It ran once at a59bf3b from 2026-12-18T00:41:08Z to 2026-12-18T00:53:50Z
(dry1-run.log 2 and 1604) and ended with exit 0: 99 checks and
controls as expected, 0 not, 0 FINDING lines, no home path
(dry1-run.log 1601-1608). Planning's ruling E read it and gave the word
for the logged run.

## The logged run

It went from 2026-12-18T00:54:43Z to 2026-12-18T01:07:24Z (run.log 2
and 1604) and ended with exit 0 (line 1607). The summary (lines
1601-1605): 99 checks and controls as expected, 0 not, 0 FINDING lines,
"run log checks all as expected: yes". No line holds a home path (line
1608).

- The commits (lines 466-518): the chain a59bf3b, d3ba6c0, ad0d005,
  be1e30b, bd674f9; the file lists (two files in be1e30b, one in ad0d005,
  one in d3ba6c0, five in a59bf3b) and the doc files' sha256 against the
  briefs; the carry adds lines and removes none; each message is ASCII,
  with the Co-Authored-By line as its one trailer and no Claude-Session
  line.
- Ruling D 2: functions/tests.rs changes from bd674f9 to a59bf3b only in
  the table's count, a comment and its assertion, so ROUND's tests are
  unchanged, with a control over a planted change to a ROUND assertion
  (lines 507-508).
- The core, the manifests, Cargo.lock and the tools are untouched from
  bd674f9 to a59bf3b; emend-calc's one mention of unsafe is lib.rs's
  forbid; no U+2014 and no non-ASCII byte in the commits' files;
  lib.rs's "52" stays (ruling A 4) (lines 510-518).
- The gate exits 0 with PASS on its nine steps; emend-calc depends on
  emend alone (lines 519-536).
- The tests on both targets: emend-calc 264, calc-survey 118, ref-survey
  31, on the host (lines 812, 941, 983) and on i686-unknown-linux-musl
  (lines 1276, 1405, 1447); each of emend-calc's 18 modules at its
  count on each target, eval::math at 10 (lines 984-1001 and
  1448-1465).
- The core's budget: 989560 - 533216 = 456344, unchanged (lines
  1536-1537).
- The counts over the 39 (ruling D 7): calc-survey --whole exits 0 with
  nothing on stderr and reads 39 workbooks (lines 1558-1577). Written by
  Excel: read 1640, agree 1633, differ 3, kept 2, refused 2, stale 0;
  all: read 263528, agree 263043, differ 175, kept 277, refused 3, stale
  30 (lines 1578-1579). Both rows are the emend-calc rows of
  records/compare-ironcalc-2026-12-17-f7d5939.md (lines 1580-1586).
- The line comparison with P1's logged --whole output
  (`<build>/m12p1-p1/logged/whole.txt`, sha256 1307bfcc..., as
  records/logs/m12p1-p1/run.log line 1503 prints it, outside the
  repository): the fresh output gains exactly 128 lines for the 16 (16
  x 7 total lines and 16 function lines), each 0 or "unproven", and the
  rest is that output byte for byte (lines 1590-1596). Its sha256 is
  5ce12903... (line 1558).

The logged log differs from the dry log only in the run's times, the
free space (two lines), the order cargo printed the tests and its
Compiling lines in, and the build and test timings.

## The independent check

independent-check-1.md holds the answer verbatim: PARTLY, YES, PARTLY.
After it this README was changed only at the statements its question 3
named in items a to d (the dry and logged logs' differences, the line
range of the commits, the record comparison's lines, the run directory).
Item e: records/logs/m12p1-p1/run.log line 1503 prints sha256
1307bfcc..., in the repository. Its points on the code are not changed
in this record and go to planning: the tests sweep every kind of value
for INT and SIGN alone, not for each function as the note's section 5
said; no test of a returned error argument for TRUNC, FLOOR, SQRT, EXP,
LN or LOG10, of `#NUM!` past the largest double for the three roundings,
or of SUMSQ's `unbounded_area`; and a refusal in a later argument comes
before an earlier argument's error, which is the order MOD and ROUND
read in (`next(cells)?` on both, then `number`).

## Not done in P2

No document sentence (ruling A 4); the reference run with LibreOffice,
the cases ruling D 4 and D 5 name, and the size are P3's.
