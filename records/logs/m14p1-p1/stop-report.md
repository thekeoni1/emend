# specs/0074 P1: stop report after the dry run

2026-12-27, the implementing session. The ONE dry run FAILED: 82 checks and
controls as expected, 2 not, 1 FINDING, exit 1. The fault is in my counting
script, not in the code. The two counts ruling A 3 asks for were NOT read.
Nothing is pushed; origin main is dd3c9f7, local is 3 ahead, the tree clean.

Log `<phase>/dry1/run.log`, 1638 lines, sha256
f39cbd4df0f3eadb261b371a3c55bc87794acb36c44b9a106ad2938106db6065. It ran at
f920245 from 19:49:43Z to 20:01:26Z.

## Commits

- 4e1e84e: ruling A, specs/0074 at planning's hash.
- f920245: the code, nine files of `crates/emend-calc/src`.

## The failure

- Not as expected: "39 workbooks read" and "both counts are 0" (log 1574 and
  1575). `count-bare.py` decodes a part that begins with the bytes FF FE as
  UTF-16. A part of a corpus workbook begins so and does not decode, and the
  script ended with a UnicodeDecodeError (log 1568 to 1573).
- The FINDING of line 1576 ("a bare name is called in the corpus") is false
  as worded: the driver gives it for any output but two zeros, a crash
  included. Whether a corpus formula calls either name is not known.
- The trial before the run used fictional workbooks with no such part.

The named fix, not run on the corpus:

1. `count-bare.py` replaces what does not decode and also searches the part's
   bytes as they are, so the counts can still only be too high.
2. The driver tells a script that failed from a count that is not 0.
3. The planted workbook gains a UTF-16 part with a call, which must be
   counted, and a binary part that begins FF FE and does not decode. The
   script of the dry run crashes on this workbook as it did in the run; the
   fixed one gives 2 and 2, as planted.

The fixed scripts: `<phase>/scripts/m14p1-p1-run.sh` f5e164e7... and
`count-bare.py` 6f78974e.... Those of the dry run are kept beside them as
`m14p1-p1-run-dry1.sh` 3877f0d3... and `count-bare-dry1.py` 030149a1....

## What the dry run did show

- The gate: nine PASS (log 288 to 295 and 307).
- Tests, on each of the two targets: emend-calc 356 (352 before), calc-survey
  149, ref-survey 31. The four new tests ran on both.
- The core's budget: 953336 - 533216 = 420120, unchanged (1555).
- The counts over the 39, on copies: the `--whole` output, less the new
  class's six lines, each 0, is Milestone 12's last logged output byte for
  byte (1626).
- The corpus equals its manifest before and after (1560, 1628); the copies
  are deleted.
- `emend-calc` depends on emend alone and its one mention of `unsafe` is the
  line that forbids it.

## The code

As the note's sections 3 and 5: `NEWER` with the 31 stored names,
`Class::NotYetComputed` as the 23rd class, `classify` on the whole written
name, the bare name kept for `RECALCULATED` and `READS_OUTSIDE`.
`_xlfn.SUM` is now kept as `other_function`. A newer function is refused
before its arguments are counted or read.

## Said plainly

- `docs/calculation.md` line 384 says 22 classes; the code has 23 until P3.
  Part 1 writes no document sentence, so I left it.
- No one but me has read the code. The independent check comes after the
  logged run, as the spec says.

## Asked

1. The word for a second dry run with the fix above.
2. If a count is then not 0, the phase stops for your ruling, as ruling A 3
   says. The `--whole` output did not change, so your ruling would be on what
   P3 expects, when the two names are computed.
