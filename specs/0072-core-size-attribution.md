# 0072: where the core's bytes go

Status: written 2026-12-26 by planning under Milestone 13's
decisions (the maintainer, 2026-12-26). Milestone 13, part 1.
Follows `specs/0071-excel-check-and-release-0-4-0.md`. Working
spec; rulings are appended below.

## Goal

Say where the core's 456360 section bytes go, and list what
could be trimmed with an estimate for each. No core code
changes in this part. Part 2 trims from this part's list.

## Facts at drafting (HEAD a887013)

- origin `main` is a887013, level with local. The tag `v0.4.0`
  is on c819ec8. Both crates are published at 0.4.0 and read
  back equal to the tag (`records/logs/m12p4-p5`).
- The records' push of `specs/0071` ruling AG: one
  `git push origin main` on 2026-12-26, c819ec8 to a887013,
  six commits, the hook's scan 0 findings; the `ci` run
  51991173428 and the `msrv` run 51991173426 ended in success.
  Planning read the remote and both runs itself.
- The budget is the core probe `probe-emend-format-write-xml`
  over `probe-zip-xml`, in section bytes of the stripped
  `i686-unknown-linux-musl` build under the `size` profile:
  989576 less 533216, 456360, which is 2392 under the ceiling
  of 458752 (`records/logs/m12p4-p4/README.md`).
- The core probe turns on none of the crate's features.
- The core's sources are 35384 lines; `package.rs` holds
  25513 of them.
- The last size record with the whole probe ladder is
  `records/size-m8p2-2026-11-10-8065795.md`. There
  `probe-zip-xml-write` is 72788 section bytes over
  `probe-zip-xml`: the `zip` crate's writer and the deflate
  compressor, which the budget counts and the core cannot
  trim.

## Decisions this part rests on

Milestone 13's three, taken 2026-12-26:

1. The goal is to trim. The ceiling of 458752 stays. The
   target is at least 16000 bytes free, a budget of 442752 or
   less, so a trim of 13608 or more. If this part shows the
   target cannot be reached within decision 2, planning
   returns to the maintainer with the figures.
2. Trims are internal: no change to the public API and none
   to behaviour.
3. No release of its own. The trimmed core ships with the
   next release.

## The measurement (P1)

1. The two probes are built for `i686-unknown-linux-musl`
   under the `size` profile twice: stripped, as the budget is
   measured, and with symbols kept. The build with symbols
   must give the same section bytes for the sections the
   budget counts; a difference is printed and the attribution
   then says by how much it is off.
2. Each symbol of the core probe is given to one owner: the
   core by module and by type or function family, `zip`,
   `quick-xml`, the compressor, the standard library, and
   what is left. The same is done for `probe-zip-xml`, so the
   record shows what the core adds in each owner, the
   dependencies' and the standard library's bytes among
   them.
3. Read-only data is attributed as far as symbols allow. The
   record says how many bytes it could not attribute.
4. The record lists: the largest 40 symbols the core adds; a
   generic function instantiated more than once, with the
   count and the bytes together; formatting and panic
   machinery the core pulls in; the ladder of core probes
   from `probe-emend-copy` to the core probe, each step's
   growth.
5. The tool is a script under `scripts` with a test, reading
   the symbol table with the toolchain's own tools or by
   itself. No new crate, no installed program.
6. From the lists the implementing session proposes trim
   candidates in a note outside the tree: what, where, the
   estimated bytes, and the risk to behaviour. It estimates
   and does not try them in the tree.

## Acceptance

- The stripped budget reads 456360, unchanged, at the commit
  measured.
- The owners' bytes sum to the probe's section bytes, with
  the unattributed part stated.
- The gate passes on both targets. No file under
  `crates/emend/src` changes.
- The record is `records/size-attribution-m13-<date>-<sha>.md`
  with the logs under `records/logs/m13p1-p1`. It names no
  home path.

## How each phase runs

As `specs/0071`: a doc commit (rule GN), a design note, the
script, ONE dry run, a stop report, planning's reading,
planning's word, one logged run, the independent check, the
record commit local, STOP. A failed dry run needs a named fix
before another. A message check runs in its own command
before a commit. A record commit's message lists each file's
sha256. A ruling's items in a message are the spec's.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the attribution script, the record, the candidates note | DONE 2026-12-26 (rulings A to D; script a7c1e26, fix ac2758a; the second logged run 94 and 0; record 5f48fdc local; budget 456360, the core's own 233054) |

## Out of scope

Any change to the core's code; the features' sizes;
`emend-calc`; the documents' size sentences, which stay at
0.4.0's figures until the next release.

## Planning ruling A: P1's design note and the word (2026-12-26)

The doc commit 92f0e64 holds this spec and the roadmap with
planning's hashes. The note read: 194 lines, sha256
82c9ef37.... Its trial figures are not a record.

1. ASK 1, accepted: the script also reads the linker's map
   and the kept relocations and calls `c++filt` of the
   installed binutils. The build with symbols is the one the
   note names, with no manifest, profile or environment
   change. The map holds home paths and stays outside the
   tree; the record gives its sha256.
2. ASK 2, accepted: a standard library function instantiated
   with another crate's type is the row "std for <crate>".
3. ASK 3, accepted: the probe's `main` is one row, not split,
   and the record states its bytes in both probes and that
   core code is inlined into it.
4. ASK 4, accepted: the ladder is the eleven probes without
   a feature; the dates probe is left out.
5. ASK 5, accepted: the driver runs the script's test; the
   gate is not changed.
6. The section comparison is by size and by content, the
   build id apart, as the note's section 1 says. A content
   difference is a FINDING.
7. The 40 largest symbols are taken over every owner, the
   standard library's among them, since the list is of what
   the core adds.
8. The word: the script, its test and the driver may be
   written, and ONE dry run made, as the note's sections 1
   to 7 say. Then a stop report. No file under
   `crates/emend/src` changes.

## Planning ruling B: P1's dry run and the word (2026-12-26)

Read from primaries at a7c1e26 (3 ahead of origin a887013,
tree clean): 65a9ecb holds this spec with planning's hash;
a7c1e26 adds the script and its test and nothing else; no
file under `crates` changed since a887013. The dry run's log:
1127 lines, sha256 13f44624..., 83 checks and controls as
expected, 0 not, 0 FINDING lines, exit 0, no home path. Its
draft record sums to 989576 and 533216, with the budget
456360 and 7813 added bytes not attributed.

1. Accepted: the rehearsal on the trial files before the dry
   run. It built nothing and the dry run stayed one.
2. Accepted: `miniz_oxide` in the standard library's group,
   since the probe's dependency tree does not list it.
3. Accepted: the five largest functions of each probe beside
   `main`, and the sentence on the 38 relocations the script
   does not follow.
4. The ASK, accepted: the list of every piece with its owner
   and bytes goes under records/logs/m13p1-p1 with the log.
   It names no path.
5. The word: ONE logged run at the doc commit that holds this
   ruling, the driver changed only by that commit in its
   list. Then the independent check, the record
   `records/size-attribution-m13-<date>-<sha>.md` with the
   logs and the driver under records/logs/m13p1-p1, local,
   and the candidates note outside the tree. Then stop.

## Planning ruling C: a finding in the script, the second run (2026-12-26)

The implementing session found, during the first logged run,
that the script reads a compiler's label (a symbol whose name
begins ".L") in a merged constant section as a name, and so
gives 612 bytes of the core probe and 360 of the zip-xml
probe to the standard library that are shared. The sums, the
budget and the core's own rows do not change. The dry run
carries the fault: its 7813 added bytes not attributed and
its 83686 for the standard library are wrong by 252.

1. The first logged run is a finding. It runs to its end, its
   log is kept in the record as superseded, with this cause.
   No record is committed from it.
2. The fix as proposed: a symbol whose name begins ".L" is no
   name, in any section. One commit holds the script's change
   and the new test case. Before the commit the new case is
   shown to fail on the committed script and pass on the
   fixed one, each in its own command.
3. No dry run between. The fix is named and its effect was
   measured on the dry run's files.
4. The driver changes by the two commits in its list (this
   ruling's doc commit and the fix) and the count of the
   test's lines, and by nothing else.
5. The word: ONE second logged run at the fix commit. Then
   ruling B 5's steps. The record says which figures the dry
   run and the first run had wrong and by how much.
6. If the second run shows a finding, it stops and reports.

The first run has ended, at f3d0df2: 1134 lines, sha256
7f86a2ad..., 87 as expected, 0 not, 0 FINDING lines, exit 0.
Its checks do not see the fault and its tables carry it.

## Planning verification: P1 (2026-12-26)

Read from primaries at 5f48fdc (7 ahead of origin a887013,
tree clean, nothing pushed).

- 617075c holds this spec alone with planning's hash. ac2758a
  changes the script and its test alone. No file under
  `crates` changed since a887013.
- The record commit adds
  `records/size-attribution-m13-2026-12-26-ac2758a.md` and
  fourteen files under records/logs/m13p1-p1. Each file's
  sha256, computed by planning, is in the commit's message,
  which is ASCII with the trailer alone. The files hold no
  home, mount or scratch path and no byte outside ASCII.
- The second logged run, at ac2758a: 94 checks and controls
  as expected, 0 not, 0 FINDING lines, exit 0. The first
  run's log is kept as superseded.
- The record: the core probe 989576, the zip-xml probe
  533216, the budget 456360, unchanged. Added: the core's own
  233054; the standard library 123325, of it 83434 under its
  own name; not attributed 8065. The rows sum to the budget.
- The two independent checks' answers are in the record. The
  last corrections after them were read by no check; planning
  read the record's sums and the candidates' figures against
  the list of pieces' totals as far as stated here.

P1 is done, and with it part 1.

## Planning ruling D: the record's two points, the candidates (2026-12-26)

The candidates note read: 86 lines, sha256 7509d8d5....

1. The script's sentence on rows below 0 is wrong as printed
   and right in the record's last section. The script's
   sentence is corrected in part 2, before the script next
   writes a record.
2. The four merged constant sections counted as shared whole:
   the record's upper bound stands. The script may split them
   in part 2; nothing is rerun for it now.
3. Candidate 1b's larger form, a boxed reader returned by the
   public `read_part`, is out. The written signature would
   stay, but the returned type's properties a caller can rely
   on would not, and decision 2 allows no such change. The
   smaller form inside the crate stays a candidate.
4. Part 2 takes candidates 1a, 1b's smaller form, 2a, 2b and
   2c. Candidate 2d is held back: it runs on every open and
   the target does not need it.
5. Part 2 is `specs/0073-core-trims.md`.
