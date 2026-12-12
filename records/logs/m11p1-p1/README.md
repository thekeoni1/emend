# Milestone 11 part 1 P1: the calculation survey

Spec: `specs/0061-calc-survey-and-parser.md`, "The survey (P1)", with
planning's ruling A given 2026-12-12 by message (written into the spec
after this record commit, so the tree stayed clean for the run).

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 3f3f6b6 | 0060 close-out: commit planning docs (0060 rulings C, D, E, P2 verification; ROADMAP) |
| previous (local) | 6af5463 | 0060 close-out record: pre and post logs, driver, push output, check |
| doc | 9d39a10 | M11 part 1 P1: commit planning docs (0061 spec; 0060 ruling F, close-out verification; ROADMAP) |
| code | 674f51a | M11 part 1 P1: tools/calc-survey, the calculation survey |

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run: the environment, the commits, the gate, the survey's tests on both targets, the survey over the corpus, the printing-rule check with its controls, the agreement with Milestone 10 part 1, the record, the end checks | 32cbbd9d25f60a740e2bb07c572576f2b29f347b7ceba01ae24b8999e592c5bc |
| survey.txt | the survey's whole output over the corpus: 1254 lines, 12 rule, 1081 by workbook id, 154 total, 7 summary | d6b96f2cb8a1d8b3fb9635dc567c2b2c38c8f525b896062352b12d4c04f09ce9 |
| m11p1-p1-run.sh | the driver as run | 4dc7f5d47497e6b953191e13444d15f5ea622552d61724b4481060bcd3528786 |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

The record is `records/calc-survey-2026-12-12-674f51a.md` (sha256
f0ffa1d2124512f0e6cf4318ee0b96485024246df893cbb71d17b4efb1db5124), written
by the driver during the run and copied into the tree unchanged.

## The logged run

One logged run on 674f51a9218095208b2c5f9a69ef2e53eb63727e, from
2026-12-12T19:36:26Z to 19:45:10Z: 49 checks and controls as expected, 0
not, 1 FINDING line, STOP 0, script exit status 0, 0 home paths. Its
survey.txt and record are byte-identical to the second dry run's.

## The two dry runs (planning's ruling A 2)

The brief named one dry run; there were two.

- Dry run 1 (driver sha256
  1a052e4adbee4f7d0eff0c98d0c1fc74753d3403f1c372a27d5b48ad30544b06, log
  sha256 f3ef609650e81a732380df6f44e14e2ef2f2986af14fb836b80e45b5f2f32437):
  45 as expected, 3 not. The three faults below were all the driver's;
  fault 1 gave two of the `no` lines (the parent check and the doc
  commit's file list) and faults 2 and 3 together gave the third (the
  record check):
  1. it checked the doc commit's parent against 3f3f6b6, but the doc
     commit follows the local 6af5463; the driver now checks 6af5463 as
     the parent and 3f3f6b6 as its parent, and lists the doc commit's
     files from 6af5463;
  2. the record's tables left out the `plan.`, `sheet.` and `workbook.`
     groups;
  3. the check that every `total` line is in the record compared counts
     of lines; it now requires each key and count as an exact record row.
- Dry run 2 (driver sha256
  4dc7f5d47497e6b953191e13444d15f5ea622552d61724b4481060bcd3528786, the
  driver of the logged run; log sha256
  ad0006f081c0c249a761f67eb438a336ff8228418a5fac36734423008d688e4e): 49
  as expected, 0 not, 1 FINDING, STOP 0. Its survey.txt is the same
  bytes as dry run 1's.

## The FINDING line (planning's ruling A 3)

The log's one FINDING: the survey's `calls.function` (worksheet cells
alone) is 5665, and Milestone 10 part 1's `spans.function` (every formula
place) is 6568. The two do not count the same thing. Planning amended the
acceptance to: cell formulas 262987 agree; the cells' function calls
(5665) are at most 6568. The FINDING line stays as the driver wrote it,
with no stop, and the survey is not extended to other places.

## Other rulings

- A 4: the counting rules 1 to 12, as the tool prints them, are accepted
  as written.
- A 5: `zip` as a dev-dependency of the tool, pinned as the core pins it
  and already in the lock file, is accepted.
