# Milestone 11 part 2 P1a: a boundary after #N/A and #GETTING_DATA

Spec: `specs/0062-calc-values-and-operators.md`, "The lexer fix (P1)",
with planning's rulings D and E, given 2026-12-12 by message (written
into the spec after this record commit, so the tree stayed clean for the
runs). Ruling D answers note (a) of P1's independent check
(`records/logs/m11p2-p1/independent-check-1.md`): P1 matched the two
error values that end in neither `!` nor `?` by prefix alone, so
`#N/AB2`, one literal before the fix, became `#N/A` and more text.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 0228977 | M11 part 1 close-out: commit planning docs (0061 rulings C, D, P2 verification; ROADMAP) |
| doc | 6cb7230 | M11 part 2 P1: commit planning docs (0062 spec; 0061 ruling E, close-out verification; ROADMAP) |
| P1 code | de52e66 | M11 part 2 P1: the lexer ends an error value where the value ends |
| P1 record (local) | 9c084c6 | M11 part 2 P1 record: the lexer fix's run log, dry runs, drivers, size, check |
| code | 9cda41d | M11 part 2 P1a: #N/A and #GETTING_DATA end only at a boundary |

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run: the environment, the commits, the gate, the tests on both targets, the reference survey at the code commit and at the doc commit, the parser's corpus proof, the sizes, the end checks | de61214402a019bdb2fc62314366bf5a62b49d68da063049fb2c23044867f1ec |
| survey.txt | the reference survey's whole output at the code commit: 1009 lines, 889 by workbook id, 115 total, 5 summary | 276d8cc5eb3d4c7810a3d1d626ed7a8565e099c1bf22bda3f4859be427975e84 |
| proof.txt | the parser's corpus proof's whole output: 145 lines | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p2-p1a-run.sh | the driver of the dry run and of the logged run | a387a778506451c31e64ae2accfb1c117645456a5b8f9e1eae59eba0b44a20bf |
| dry1-run.log | the one dry run | c7dd4000dd1ff164be62c4d626f7504b76f22e29df5a4462801967ccb35ea89b |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

The size record is `records/size-m11p2-p1a-2026-12-12-9cda41d.md`; it
replaces P1's size record as the source for the close-out's text commit
(ruling D 4). survey.txt and proof.txt are the files the logged run
wrote, copied unchanged. survey.txt is the same bytes as
`records/logs/m10p1-p2/survey.txt` (run.log line 1181) and as the survey
built from the doc commit's tree, before the fix (lines 1202 and 1205);
proof.txt is the same bytes as `records/logs/m11p1-p2/proof.txt` (line
1251).

## The driver

`m11p2-p1a-run.sh` is P1's driver (`records/logs/m11p2-p1/m11p2-p1-run.sh`,
sha256 d80f23b2...) with these changes; planning read the diff and
accepted them (ruling E 1):
- its header, usage, log title, invocation and phase directory;
- the constants `DOC_FULL` (6cb7230) and `P1REC` (9c084c6), the code
  commit's two files, the lexer's test count 57, and the tool guard's
  control name;
- three logic lines, because the code commit's parent is P1's record
  and no longer the doc commit:
  - the doc commit is named by hash;
  - two placing checks are added: the code commit's parent is 9c084c6,
    and 6cb7230 is an ancestor of the code commit;
  - the code commit's files are read from 9c084c6;
- the code message check names ruling D;
- the named test `an_open_error_value_needs_a_boundary`.

## The runs

- The dry run, from 2026-12-12T22:18:26Z to 22:29:22Z: 82 as expected,
  0 not, 0 FINDING, STOP 0, exit 0, 0 awk warning lines.
- The logged run, on 9cda41d8e8b44203d963b3eaccd9b4da3c8cb63b, from
  2026-12-12T22:30:01Z to 22:40:59Z: 82 checks and controls as expected,
  0 not, 0 FINDING lines, STOP 0, script exit status 0, 0 home paths, 0
  awk warning lines.
  - The gate printed PASS for its nine steps.
  - These tests passed on the host and on i686:
    - the lexer (`refs::`), 57;
    - the repair (`refs::repair::`), 31;
    - emend-calc, 17;
    - calc-survey, 33;
    - ref-survey, 31.
  - The proof read 262987 formula texts, parsed 262987, printed back
    262987 equal, 0 unequal, and refused 0.
  - The core's budget is 456360. The cost of `refs` over a build with
    `rowcol` is 58780 (P1 58700, 0060 58332), and the lexer's cost alone
    is 7236 (P1 7156, 0060 6740).
- Before the code commit, the gate was run once by hand on the
  uncommitted change, outside any driver, and passed its nine steps. It
  is not recorded here.
