# Milestone 11 part 1 P2: the parser and its corpus proof

Spec: `specs/0061-calc-survey-and-parser.md`, "The parser (P2)", with
planning's ruling B (the brief) and ruling C (the word for this run),
given 2026-12-12 by message. Ruling C is written into the spec after this
record commit, so the tree stayed clean for the run.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 3f3f6b6 | 0060 close-out: commit planning docs (0060 rulings C, D, E, P2 verification; ROADMAP) |
| previous (local) | ae1ba27 | M11 part 1 P1 record: the calculation survey, run log, driver, check |
| doc | 09ad946 | M11 part 1 P2: commit planning docs (0061 rulings A and B, P1 verification; ROADMAP) |
| code | 8a3020c | M11 part 1 P2: crates/emend-calc, the parser, and the corpus proof |

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run: the environment, the commits, the gate with the new member, the tests of emend-calc and calc-survey on both targets, the proof over the corpus, the printing-rule check with its controls, the core's budget probe, the parser's section bytes, the record, the end checks | 301070b79c2ea8c19615e93a55e111250498711438c92c7efbfaddea765706cb |
| proof.txt | the proof's whole output over the corpus: 145 lines, 120 by workbook id, 16 total, 9 summary | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p1-p2-run.sh | the driver as run | 18617e324f6886a1be294a90c3f2420b156c0bb0671766ece033a3ec3ef67b15 |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

The record is `records/calc-parser-2026-12-12-8a3020c.md` (sha256
0e6f1356718a516f95e7f090d71881cb314a380b3c85b90378350368cfc5b3fa), written
by the driver during the run and copied into the tree unchanged.

## The logged run

One logged run on 8a3020c4a7e5b5547b5d4b86fae5b5a93440254c, from
2026-12-12T20:19:05Z to 20:28:21Z: 63 checks and controls as expected, 0
not, 0 FINDING lines, STOP 0, script exit status 0, 0 home paths. The gate
printed PASS for its nine steps; emend-calc passed 17 tests and
calc-survey 33 on each target. The proof read 262987 formula texts (P1's
`formula.texts`), parsed 262987, printed back 262987 equal, 0 unequal,
and refused 0. The core's budget is 456360; the parser's section bytes,
for information, are 24164. Its proof.txt and record are byte-identical
to the dry run's.

## The dry run and the hand trial build

- Dry run 1 (driver sha256
  18617e324f6886a1be294a90c3f2420b156c0bb0671766ece033a3ec3ef67b15, the
  driver of the logged run; log sha256
  428a00a76c4b84fc4fc2190c6af58190b54af9ddc3ec4d93f35aba99e0aa5d21), from
  2026-12-12T20:07:12Z to 20:16:30Z: 63 as expected, 0 not, 0 FINDING,
  STOP 0, exit 0.
- Before dry run 1, the implementing session built the two size consumers
  (the lexer and the parser consumer) once by hand, outside the driver, to
  try their manifest. Planning's ruling C 7: that build counts as no run,
  and no figure of it is used here.

## FINDING: the lexer's error-literal rule (planning's ruling C 9)

`crates/emend/src/refs.rs` (`error_end`) reads an error literal as `#`
followed by every letter, digit, `/` and `_`, with one `!` or `?` after
them. So `#N/A/2` is one text span and `#N/A/ROUND(1,0)` puts `ROUND`
inside the error's span. The parser splits the first at Excel's error
names and cannot recover the second. Two tests in
`crates/emend-calc/src/parser/tests.rs` pin the current behaviour:

- `each_literal_kind`: `#N/A/2` parses as `#N/A`, `/` and `2`;
- `each_refusal_class`: `#N/A/ROUND(1,0)` is refused as
  `unknown_character`.

No formula of the corpus meets it: the proof refused 0. No change is made
in part 1. Planning scopes the fix as part 2's first phase and tells the
maintainer.

## Other rulings (ruling C)

- C 2: the API names are accepted as proposed; part 2 may change them with
  a ruling.
- C 3: the depth limit of 64 is accepted, with the non-recursive parse,
  print-back and drop. The 64 KiB stack test stays permanently.
- C 4: the nine refusal classes are accepted; nothing goes to the
  maintainer under decision 3.
- C 5: the proof as a mode of calc-survey is accepted.
- C 6: the crate keeps the workspace's rust-version while unpublished;
  part 6 sets 1.89 and adds the crate to the msrv job before publishing.
- C 8: intersection between any two operands parses; what it evaluates to
  is part 2's matter.
