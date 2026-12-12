# Milestone 11 part 2 P2: values and operators

Spec: `specs/0062-calc-values-and-operators.md`, "Values and operators
(P2)", with planning's rulings F and G (the brief) and H and I (the two
dry runs and the word), given 2026-12-12 by message. Rulings H and I were
drafted outside the tree, so the tree stayed clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 0228977 | M11 part 1 close-out: commit planning docs (0061 rulings C, D, P2 verification; ROADMAP) |
| P1a record (local) | ca350c8 | M11 part 2 P1a record: the boundary's run log, dry run, driver, size, check |
| doc | ca8e1a1 | M11 part 2 P2: commit planning docs (0062 rulings A to G, P1 and P1a verification; ROADMAP) |
| code | 599d5e4 | M11 part 2 P2: emend_calc::value and emend_calc::eval; ruling F's assertions |

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run: the environment, the commits, the gate, the tests on both targets, the parser's corpus proof, the core's budget, the section bytes of the lexer, parser and evaluator consumers, the end checks | 8dd3edc4ba6b664c79c2a488aad56fe6073bc80d09a4d6b24898da3d6113df00 |
| proof.txt | the parser's corpus proof's whole output: 145 lines | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p2-p2-run.sh | the driver of the second dry run and of the logged run | 884856eb42a6e9d85fd70bdecc98e4c870daf3eff8456af46e33937aa7a60c04 |
| m11p2-p2-run-dry1.sh | the driver of the first dry run | 656d688077caee1125c7d8dd018aba5ddfc3d1cb26b3028e672bb8482310c565 |
| dry1-run.log | the first dry run | 722d30e261dcc1a5982d4190be9b6e0d11b28d6ff0d5f3fc73cb22e9dad730b5 |
| dry2-run.log | the second dry run | 013c3a70f4974bdf54b7196d5eb8c2556d6bcf6528faee7dd82b92c580336e23 |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

The size record is `records/size-m11p2-p2-2026-12-12-599d5e4.md`.
proof.txt is the file the logged run wrote, copied unchanged; it is the
same bytes as `records/logs/m11p1-p2/proof.txt` (run.log line 1245).

## The drivers

`m11p2-p2-run-dry1.sh` is P1a's driver (`records/logs/m11p2-p1a/m11p2-p1a-run.sh`,
sha256 a387a778...) with these changes:
- its header, usage, log title, invocation, phase directory and tool
  guard's control name;
- the constants: P1a's record (ca350c8) as the doc commit's parent, the
  doc commit (ca8e1a1) and its two files with the brief's sha256, the
  code commit's six files, the test counts (lexer 58, emend-calc 50, and
  per module parser 17, eval 23, value 10) and the parser's 24164 from
  `specs/0061`'s record;
- the code commit's checks, in place of P1a's:
  - its parent is the doc commit, and its files are those of ruling G 2
    and ruling F;
  - in `crates/emend` only `refs/tests.rs` changed, and it lost no line;
  - ruling F's test is defined once and forms `<value>1:3`;
  - emend-calc depends on emend with `refs` alone;
  - the one `unsafe` in emend-calc is `#![forbid(unsafe_code)]`;
  - no code line of emend-calc names a corpus or opens a file;
  - `eval.rs` calls `eval_one` once and `evaluate` never;
  - the message names rulings F and G;
- the named lexer test `a_digit_after_an_open_error_value_starts_no_row_range`,
  and the emend-calc per-module counts and ten named tests;
- the reference survey and the cost of `refs` are left out: `refs.rs`
  did not change, and ruling G 5 does not list them;
- the section bytes: lexer, parser and evaluator consumers built for
  i686 in the size profile, and the evaluator's binary run once;
- controls for each new reader.

`m11p2-p2-run.sh` is `m11p2-p2-run-dry1.sh` with the fix of ruling H:
three change blocks of a plain `diff` (one hunk of `diff -u`), the
per-module count loop and its control, nothing else. The eval'd string
is held once in a local `COUNT`, read through `mod`, `want` and the test
output's path prefix `TF`, and the control's planted output is written
for both targets so that the same string reads it. Planning read this
diff with the second dry run's report and gave the word (ruling I).

## Why two dry runs

The first dry run ended 86 as expected, 3 not (dry1-run.log lines
1172-1174), 0 FINDING, exit 1. The three were the emend-calc per-module
counts. The test outputs held the right counts (parser 17, eval 23,
value 10 ok on each target; 50 passed on each), but the loop passed the
module and the count as `$1` and `$2` into a string that `check` runs
with `eval`, and inside `check` those name `check`'s own arguments. The
control ran the same grep with literal values, not through `check`, so
it did not see this. The fix (ruling H) reads the module, count and file
through named variables, and the control now runs the same string
through the same path over a planted output. The second dry run ended
89 as expected, 0 not, 0 FINDING, exit 0; 89 is 86 + 3 with the control
counted once in each run.

## The runs

- The first dry run, from 2026-12-12T23:07:07Z to 23:17:09Z: 86 as
  expected, 3 not, 0 FINDING, STOP 0, exit 1.
- The second dry run, from 2026-12-12T23:18:54Z to 23:28:58Z: 89 as
  expected, 0 not, 0 FINDING, STOP 0, exit 0.
- The logged run, on 599d5e41af12dec966159556186f606871dfd954, from
  2026-12-12T23:29:30Z to 23:39:32Z: 89 checks and controls as expected,
  0 not, 0 FINDING lines, STOP 0, script exit status 0, 0 home paths.
  - The gate printed PASS for its nine steps (line 656).
  - These tests passed on the host and on i686:
    - `refs::`, 58: the lexer's 27 (`refs::tests::`) and the repair's
      31, which the same filter takes in (counted from the run's test
      output, not printed by the log);
    - the repair (`refs::repair::`) on its own, 31;
    - emend-calc, 50: parser 17, eval 23, value 10 (lines 1178-1180);
    - calc-survey, 33;
    - ref-survey, 31.
  - The proof read 262987 formula texts, parsed 262987, printed back
    262987 equal, 0 unequal, and refused 0 (line 1241).
  - The core's budget is 456360 (line 1318).
  - Section bytes, for information (lines 1520-1522): the parser 24052
    (`specs/0061`'s record 24164, difference -112), the evaluator 60882,
    the two together 84934.
  - The evaluator's i686 binary, run on `1+2&"x"`, printed 7 and `3x`
    (line 1519).
- Before the code commit, the gate was run once by hand on the
  uncommitted change, outside any driver, and passed its nine steps. It
  is not recorded here.
