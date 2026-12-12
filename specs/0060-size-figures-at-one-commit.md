# 0060: the feature size figures at one commit

Status: APPROVED 2026-12-12 (the maintainer, in the planning
session: "One fresh run (Recommended)").

The README's feature table and the size table of
`docs/measurements.md` cite three records taken at three commits
(`specs/0059`, ruling B 6). Ten costs are cited from the size
record of Milestone 6 part 6. The size record of Milestone 8
part 2 reads nine of them differently, and the 0.2.0 gate reads
`read` and `rowcol` differently again. Each figure is supported
by the record it cites, and the table as a whole describes no
one commit.

## Goal

1. Every size probe is measured once at the commit the run
   starts from, and the record is committed.
2. The fourteen feature costs in the README and in
   `docs/measurements.md` are that record's, and both cite it.
3. No library code changes. The core's budget figure is expected
   unchanged at 456360.

## The measurement (P1)

- The probes are the size probes of the workspace, built stripped
  for `i686-unknown-linux-musl` as the earlier size records built
  them: the twenty-nine of Milestone 8 part 2's record and the
  probes Milestone 10 added (`rowcol` with `refs`, `autofit`,
  `autofit` with `read`).
- The record, `records/size-0060-<date>-<commit>.md`, lists each
  probe's file bytes, section bytes and `.text` bytes, then the
  fourteen costs, each with its subtraction written out:
  - `dates` over the styles probe;
  - `refs` over a build that has `rowcol`;
  - `autofit` over the core probe and over a build that has
    `read`;
  - every other feature over the core probe.
- The core's budget figure (the core probe over `probe-zip-xml`)
  is printed and compared with 456360. A different figure is a
  FINDING and a stop: no library code changed since the gate
  that measured it.
- Each cost is compared with its newest earlier reading (the
  0.2.0 gate for `rowcol`, `read`, `refs` and `autofit`; the
  Milestone 8 part 2 record for the rest). A difference above
  2000 section bytes is a FINDING, recorded and not fixed.
- One dry run, planning's word, one logged run, an independent
  check, the record commit.

## The documents (P2)

Planning drafts the changed lines from the record after P1 is
verified. The implementing session commits them as supplied.

- `README.md`: the Cost column of "Features" and source 4.
- `docs/measurements.md`: the Cost and Record columns of the size
  table and its sources. The two earlier size records stay cited
  in one sentence as the earlier readings.
- `CHANGELOG.md`: one line under "Unreleased".
- The gate passes. The package list is unchanged.

## Acceptance

- The size record committed, each cost's subtraction in it.
- Every cost in the two documents equal to the record's.
- The root lock file, the manifests and `crates/emend/src`
  unchanged.
- The close-out push carries f6b9f7e and the doc commits before
  it.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the run and the size record | not started |
| P2 | the README, `docs/measurements.md`, the CHANGELOG line | not started |
| Close | the close-out push | not started |

## Out of scope

Any change to the library, to a probe's source or to the ceiling.
A new release: the registry's page shows the new figures with
0.3.0.
