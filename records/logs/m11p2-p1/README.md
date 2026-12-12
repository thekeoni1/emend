# Milestone 11 part 2 P1: the lexer's error-literal rule

Spec: `specs/0062-calc-values-and-operators.md`, "The lexer fix (P1)",
with planning's rulings A, B and C, given 2026-12-12 by message (written
into the spec after this record commit, so the tree stayed clean for the
runs).

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 0228977 | M11 part 1 close-out: commit planning docs (0061 rulings C, D, P2 verification; ROADMAP) |
| previous (local) | 73c9552 | M11 part 1 close-out record: pre and post logs, driver, push output, check |
| doc | 6cb7230 | M11 part 2 P1: commit planning docs (0062 spec; 0061 ruling E, close-out verification; ROADMAP) |
| code | de52e66 | M11 part 2 P1: the lexer ends an error value where the value ends |

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run: the environment, the commits, the gate, the tests on both targets, the reference survey at the code commit and at the doc commit, the parser's corpus proof, the sizes, the end checks | ac831be60fb6ffbd295a72896f53d8700fcf9cb5296d228d4d47cc3b4dc92dfd |
| survey.txt | the reference survey's whole output at the code commit: 1009 lines, 889 by workbook id, 115 total, 5 summary | 276d8cc5eb3d4c7810a3d1d626ed7a8565e099c1bf22bda3f4859be427975e84 |
| proof.txt | the parser's corpus proof's whole output: 145 lines | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p2-p1-run.sh | the driver of dry run 2 and of the logged run | d80f23b29db2adf2b304b6a630c9ee6973b69f56989165532571252bcaa693d0 |
| m11p2-p1-run-dry1.sh | the driver of dry run 1 | 57b5500d8bebef12be8112f0be8f0812ebe1fb0a9f237cca4dd86b1da4d46d0a |
| dry1-run.log | dry run 1 | 86a3c63085dec30c3fd3b58cf95981e0ee2fc79bcb61007fa9df86f6dc28f8af |
| dry2-run.log | dry run 2 | eef0b7a6f9ddd1cf327dec4cb9344a46b60401b1cb7ca645ba21c12099981bc9 |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

The size record is `records/size-m11p2-p1-2026-12-12-de52e66.md`.
survey.txt and proof.txt are the files the logged run wrote, copied
unchanged. survey.txt is the same bytes as
`records/logs/m10p1-p2/survey.txt`, and proof.txt the same bytes as
`records/logs/m11p1-p2/proof.txt` (run.log lines 1173 and 1243). The
survey built from the doc commit's tree, before the fix, wrote the same
bytes too (lines 1194 and 1197); that file is not committed.

## The logged run

One logged run on de52e668bedc66704b6aa8aa2643e354084c023f, from
2026-12-12T21:51:19Z to 22:02:16Z: 79 checks and controls as expected,
0 not, 0 FINDING lines, STOP 0, script exit status 0, 0 home paths, 0
awk warning lines.
- The gate printed PASS for its nine steps.
- These tests passed on the host and on i686:
  - the lexer (`refs::`), 56;
  - the repair (`refs::repair::`), 31;
  - emend-calc, 17;
  - calc-survey, 33;
  - ref-survey, 31.
- The proof read 262987 formula texts, parsed 262987, printed back
  262987 equal, 0 unequal, and refused 0.
- The core's budget is 456360. The cost of `refs` over a build with
  `rowcol` is 58700 (58332 before, +368), and the lexer's cost alone is
  7156 (6740 before, +416).

## The two dry runs (planning's ruling B)

- Dry run 1, driver 57b5500d...: 78 as expected, 1 not, 0 FINDING,
  exit 1.
  - The one `no` was a driver fault: the control "a planted output with
    a text count, a spaced key and a free line reads exactly 3" did not
    read 3. The log does not print the value; the same awk over the same
    planted lines, run by hand afterwards, reads 2.
  - The driver passed its key patterns to awk with `-v`, and awk reads
    escape sequences in such a value. So `\.` became `.`, matching any
    character, and the planted key with a space passed. awk printed
    four warning lines into the log.
  - The real checks over the survey and the proof ran under that looser
    rule. Planning and the implementing session each checked both
    outputs under the strict pattern by hand (no log holds those checks):
    0 lines outside the form. The logged run's strict checks over the
    same bytes agree.
- The fix (ruling B 1): `[.]` in place of `\.` in `SURVEY_KEY_RE` and
  `PROOF_KEY_RE`, lines 268 and 269. Nothing else in the driver changed.
- Dry run 2, driver d80f23b2...: 79 as expected, 0 not, 0 FINDING, exit
  0, 0 awk warning lines. Its survey and proof outputs are the same
  bytes as dry run 1's and as the logged run's.

There are two dry runs because nothing is re-run until it passes: the
failing run is recorded, the fault fixed and named, and the next run
made with the fix.

## Other rulings

- A: the emend-calc test line that pinned the old rule now asserts that
  `#N/A/ROUND(1,0)` parses to `(#N/A/ROUND<1|0>)` and prints back equal.
  The comment in `parser.rs` that described the old lexer rule is
  corrected; no parser logic changed. emend-calc's test count stays 17.
- C 3: the README's feature table and `docs/measurements.md` keep 58332
  and 6740 until the text commit of this part's close-out.
- Before the code commit, the gate was run by hand twice on the
  uncommitted change, outside any driver. The first run failed `fmt` on
  `crates/emend/src/refs/tests.rs` alone; rustfmt was run on that one
  file and the second run passed all nine steps. Neither run is
  recorded here.
