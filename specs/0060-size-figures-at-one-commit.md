# 0060: the feature size figures at one commit

Status: DONE and PUSHED 2026-12-12. APPROVED 2026-12-12 (the
maintainer, in the planning session: "One fresh run
(Recommended)").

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
| P1 | the run and the size record | DONE 2026-12-12 (doc e629446, record e2d6b51 local; ruling A) |
| P2 | the README, `docs/measurements.md`, the CHANGELOG line | DONE 2026-12-12 (doc bb0d432, code 3f1d55b, record 135d8ce local; rulings B to D) |
| Close | the close-out push | DONE and PUSHED 2026-12-12 (main at 3f3f6b6, seven commits, no tag; ci and msrv success; record 6af5463 local; rulings E, F) |

## Out of scope

Any change to the library, to a probe's source or to the ceiling.
A new release: the registry's page shows the new figures with
0.3.0.

## Planning ruling A: P1's dry run and the word (2026-12-12)

Read from primaries: doc commit e629446 (parent f6b9f7e; three
blobs equal to the brief's hashes), the driver 181a36dd... (498
lines), dry d1 run.log 024437b1... (1903 lines, 178 as-expected, 0
no, FINDING 0, STOP 0, exit 0) and its record c741c50b... (94
lines). No code commit: the driver writes the record itself.

1. The word is given for the one logged run with this driver
   unchanged.
2. Thirty-three builds. The refs probe built with `refs` alone is
   a size probe of the workspace and stays in the record, though
   no cost in the spec's list uses it. "Every size probe" is the
   goal.
3. "The fourteen costs" are the fourteen features' costs. The
   record's table has fifteen rows because `autofit` has two
   readings. No change.
4. The `refs` row names one binary twice and gives the two
   feature sets in the sentence under the table. Accepted as
   written; no second dry run for it.
5. The record is copied into `records/` under the name the logged
   run prints, byte for byte, and the record commit holds it with
   the driver, the log and the independent check.

## Planning verification: P1 (2026-12-12)

Read from primaries, not from the report.

- Record commit e2d6b51, parent e629446, four files. Each blob's
  sha256 equals the commit message's and the report's:
  - the record `records/size-0060-2026-12-12-e629446.md`,
    c741c50b..., 94 lines, the same bytes as the dry record;
  - `records/logs/0060-p1/run.log`, fd97a9a4..., 1903 lines;
  - the driver, 181a36dd..., unchanged from the dry run;
  - `independent-check-1.md`, 6fb9fd91....
- The committed log and record are byte for byte the files the
  logged run wrote (`cmp`).
- The log: 178 as-expected outside the embedded driver, FINDING
  0, STOP 0, exit status 0, the target removed.
- The record: budget 989576 - 533216 = 456360, equal to the
  gate's. Fifteen cost rows, each within 2000 of its newest
  earlier reading; the largest difference is 128 (`comments`).
  Findings: none.
- The four files hold no home path, no temporary path and no
  non-ASCII byte.
- Planning's own `scripts/privacy.sh --range f6b9f7e..HEAD`: 2
  commits, 3365 blobs, 0 findings.
- The independent check answered PASS. Its three remarks were
  taken into the draft report before the commit. Its note stands
  as a statement here: the gate log prints no `rowcol` or `read`
  cost, and the record's earlier readings 76792 and 113224 are
  subtractions of the gate log's own probe figures, which the
  run log writes out.

P1 is DONE.

## Planning ruling B: the P2 drafts (2026-12-12)

The three files are supplied whole, outside the tree, and are
committed as supplied. Each is named with its sha256 in the brief.

1. `README.md`: the twelve single-figure costs are the record's.
   Source 4 is the record alone.
2. The `refs` row gains the lexer's cost alone, 6740. The record
   lists the `refs` probe at 996316 and the core probe at 989576
   and writes no subtraction for the pair, so
   `docs/measurements.md` writes it out in the row. Milestone 10
   part 1 measured the same figure.
3. `docs/measurements.md`: every row cites the record as source
   21, added at the end so no source is renumbered. One sentence
   names the two earlier size records as earlier readings. The
   sentence about `probe-emend-fullstyles-write-xml` keeps source
   18: the description of what that probe does is there, and the
   new record lists sizes only.
4. `CHANGELOG.md`: one entry under "Unreleased", "Changed". It
   says the printed figures change by up to 2412 (`tables`),
   because the README's figure for a feature can change by more
   than its difference from the newest earlier reading.
5. P2's driver checks: every cost in the two documents equals the
   record's; the root lock file, the manifests and
   `crates/emend/src` are unchanged since e629446; the gate
   passes; the package list is unchanged. One dry run, planning's
   word, one logged run, an independent check, the record commit.

## Planning ruling C: P2's dry run and the word (2026-12-12)

Read from primaries: doc commit bb0d432 (parent e2d6b51; two
blobs equal to the brief's hashes), code commit 3f1d55b (three
files, blobs equal to the drafts' hashes), the driver e9135e19...
(310 lines, read in full) and dry d1 run.log ae3692cb... (674
lines, 74 as expected, 0 not, nine gate PASS lines, exit status
0, 0 home paths, 0 non-ASCII bytes).

1. The word is given for the one logged run with this driver
   unchanged.
2. Then the independent check and the record commit (driver, log,
   check under `records/logs/0060-p2/`), local, and STOP.

## Planning verification: P2 (2026-12-12)

Read from primaries, not from the report.

- Record commit 135d8ce, parent 3f1d55b, three files under
  `records/logs/0060-p2/`. Each blob's sha256 equals the
  report's: `run.log` 1fa0c515..., the driver e9135e19...
  (unchanged from the dry run), `independent-check-1.md`
  41915b59....
- The committed log is byte for byte the file the logged run
  wrote (`cmp`): 674 lines, 74 as expected, 0 not, nine gate PASS
  lines, exit status 0, the target removed, 0 home paths.
- The package list holds 89 files at 490f545 and at the code
  commit, and the two lists are the same.
- The three files hold no home path and no non-ASCII byte.
- Planning's own `scripts/privacy.sh --range e2d6b51..HEAD`: 3
  commits, 3371 blobs, 0 findings.
- The independent check answered PASS on its three questions.

P2 is DONE.

## Planning ruling D: the P2 check's remarks (2026-12-12)

1. The check's extracted answer held one U+2014. The committed
   file writes it as two hyphens, says so in its header and gives
   both sha256. Accepted in that form: the repository holds no
   U+2014, and the change is disclosed.
2. The sentence in `docs/measurements.md` that no cost differs
   from its newest earlier reading by more than 128 stands as
   written. Its support is the record, source 21, cited in the
   same paragraph. The record's table names each earlier reading,
   the 0.2.0 gate's log among them. No change.
3. The driver's sha256 equal to the dry run's is planning's to
   state: ruling C read e9135e19... before the word, and the
   committed driver has that sha256.

## Planning ruling E: the close-out (2026-12-12)

1. A doc commit first (rule GN): this spec and `ROADMAP.md`.
2. The close-out runs as `specs/0059`'s did: the driver's `pre`
   as one dry run, planning's word, the logged `pre`, the push of
   `main` with no tag, `post`, the record commit, local.
3. The driver prints the local clock's offset before it reads the
   CI runs (`specs/0059`, ruling E).
4. The range is 490f545 to the doc commit: f6b9f7e, e629446,
   e2d6b51, bb0d432, 3f1d55b, 135d8ce and the doc commit. `pre`
   runs the privacy scan over that range and the identity check
   over its commits.
5. The push needs planning's word after the dry run and the
   maintainer's authorisation typed in the implementing session.

## Planning ruling F: the close-out dry run and the word (2026-12-12)

Read from primaries: doc commit 3f3f6b6 (two blobs equal to the
brief's hashes, the GN lines present), the range 490f545..HEAD of
seven commits, `git ls-remote origin` (main 490f545; tags v0.1.0,
v0.1.1, v0.1.2, v0.2.0), the driver 9fcae51f... as a diff against
`records/logs/0059-close/close.sh`, which planning read in full
(constants, the range's texts and one new `clock_offset` step in
`post`), and dry1 pre.log 48f0e39a... (984 lines, 113 as
expected, 0 not, FINDING 0, exit status 0, privacy 7 commits 3377
blobs 0 findings, nine gate PASS lines, 0 home paths).

1. Planning's word is given for the logged `pre`, the push of
   `main` with no tag, `post` and the record commit, with this
   driver unchanged.
2. The saved `rate-limit-<n>` responses stay under the run
   directory and are not committed. The log's printed samples are
   the record of the offset.
3. The maintainer's authorisation is the implementing session's
   to hold: it reports the maintainer typed it there.

## Planning verification: the close-out (2026-12-12)

Read from primaries, not from the report.

- Planning's own `git ls-remote origin`: main is 3f3f6b6; the
  tags are v0.1.0, v0.1.1, v0.1.2 and v0.2.0, unchanged.
- Record commit 6af5463, parent 3f3f6b6, six files under
  `records/logs/0060-close/`. Each blob's sha256 equals the
  report's. The driver is 9fcae51f..., the one the word named.
- `pre.log`: 984 lines, 113 as expected, 0 not, FINDING 0, exit
  status 0. `post.log`: 963 lines, 120 as expected, 0 not,
  FINDING 0, exit status 0.
- The push output: the pre-push scan over the range, 7 commits,
  3377 blobs, 0 findings, then `490f545..3f3f6b6  main -> main`.
- The clock offset is printed before the workflow runs are read:
  three samples, 49.6, 49.3 and 49.0 s, the local clock behind.
- ci run 49013115680 and msrv run 49013115674 concluded success
  at 3f3f6b6; planning's own `gh run list` agrees.
- The six files hold no home path and no non-ASCII byte.
- Planning's own `scripts/privacy.sh --range 3f3f6b6..HEAD`: 1
  commit, 3374 blobs, 0 findings.
- The independent check answered yes to its three questions.

specs/0060 is DONE. The record commit 6af5463 is local and goes
with the next push.
