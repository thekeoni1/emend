# 0073: the core's trims

Status: written 2026-12-26 by planning under Milestone 13's
decisions (the maintainer, 2026-12-26). Milestone 13, part 2.
Follows `specs/0072-core-size-attribution.md`. Working spec;
rulings are appended below.

## Goal

Bring the core's budget to 442752 section bytes or less, at
least 16000 under the ceiling of 458752, by internal trims
that change no public API and no behaviour.

## Facts at drafting (HEAD 5f48fdc)

- origin `main` is a887013; local is 7 ahead with part 1's
  commits. The tag `v0.4.0` is on c819ec8.
- The budget is 456360, 2392 under the ceiling. The needed
  trim is 13608 or more.
- `records/size-attribution-m13-2026-12-26-ac2758a.md`: of
  the budget the core's own code and unwind records are
  233054 and the standard library's 123325.
- The candidates note of `specs/0072` (86 lines, sha256
  7509d8d5...) gives estimates from the list of pieces. None
  was tried. Its figures: 1a 19982; 1b's smaller form 318;
  2a 5421; 2b 4611; 2c 4537.
- `rewrite_worksheet_from` is compiled twice, for the
  archive's entry and for the blank worksheet of an added
  sheet. `cells::Walk` already reads through a boxed reader.

## Decisions this part rests on

Milestone 13's three (2026-12-26) and `specs/0072` ruling D:
the public `read_part` is not changed, and candidate 2d is
held back.

## The trims

Each is one commit, in this order.

1. 1a: `rewrite_worksheet_from` takes one boxed reader, so
   one compiled copy remains.
2. 1b, the smaller form: the crate's other readers of a part
   give the stream the same boxed reader, where that removes
   a compiled copy. `Stream` stays public and generic.
3. 2a: `remove_sheet` builds its set of names by inserting
   them one by one.
4. 2b: the custom number formats a write adds are ordered by
   a stable insertion sort.
5. 2c: the list of at most two edits is ordered by a
   comparison and a swap, the first staying first when the
   two are equal.

A trim that saves less than 200 bytes when measured, or grows
the budget, is not committed; the report says so.

## The proof

1. Before the first trim, at the starting commit: the budget;
   the gate's samples and every corpus round trip, each
   output's sha256 kept outside the tree; the time of the
   scale fixtures' runs the documents cite.
2. After each trim: the budget, and its fall against the
   note's estimate; the tests on both targets; the same
   outputs' sha256 equal to the starting ones, every one.
3. For 2b, a test with enough custom formats to show the
   order and the stability; the time of a write that adds
   2000 formats before and after, printed.
4. After the last trim: the scale fixtures' times again,
   beside the starting ones. A time worse by more than a
   tenth is a finding and a stop.
5. The public API is shown unchanged by the API listing the
   repository already keeps, equal before and after.
6. A corpus output that differs from its starting sha256 is a
   finding and a stop; the trim that caused it is not kept.
   Corpus results are entry names, byte counts, hashes and
   pass or fail, nothing else.

## The record (P2)

The size record with the whole probe ladder, in the form of
`records/size-m8p2-2026-11-10-8065795.md`, and the
attribution run again at the last trim's commit, with the
script's sentence corrected first (`specs/0072` ruling D 1).
The record is `records/size-m13p2-<date>-<sha>.md` with logs
under `records/logs/m13p2-p2`.

## Acceptance

- The budget is 442752 or less. If it is not after the five,
  the session stops and reports; planning then rules on 2d or
  returns to the maintainer.
- Every starting output is reproduced byte for byte.
- The API listing is unchanged. The gate passes on both
  targets. No feature's probe grows by more than 2000.
- The documents' size sentences are not changed: they cite
  0.4.0's records until the next release.

## How each phase runs

As `specs/0072`: a doc commit (rule GN), a design note, the
code, ONE dry run, a stop report, planning's reading,
planning's word, one logged run, the independent check, the
record commit local, STOP. A failed dry run needs a named fix
before another. A message check runs in its own command
before a commit. A record commit's message lists each file's
sha256. A ruling's items in a message are the spec's.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the five trims, each proved | not started |
| P2 | the size record and the attribution run again | not started |

## Out of scope

Candidate 2d; `read_part`'s returned type; the dependencies'
code; number parsing and float formatting; any feature's own
code beyond what a shared reader requires; a release.
