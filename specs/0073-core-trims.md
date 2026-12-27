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
| P1 | the five trims, each proved | DONE 2026-12-26 (rulings A and B; trims afc4581, e7a5eb6, 5602138, 6eaee2d; 1b not kept; the logged run 154 and 0; budget 420120, 38632 under the ceiling; record 3157dc6 local) |
| P2 | the size record and the attribution run again | DONE 2026-12-27 (rulings C and D; the logged run 131 and 0; `records/size-m13p2-2026-12-26-531c777.md`; record 603c221 local) |

## Out of scope

Candidate 2d; `read_part`'s returned type; the dependencies'
code; number parsing and float formatting; any feature's own
code beyond what a shared reader requires; a release.

## Planning ruling A: an incident, the design note, the word (2026-12-26)

The doc commit 74fe72e holds the three documents with
planning's hashes. The note read: 149 lines, sha256
53af73a5....

The incident. A trial script of the implementing session gave
a tool the corpus workbooks' own paths with a flag that
writes its first path, and all 39 were overwritten. The
session restored them from copies on the same machine and
reported it. Planning checked by its own commands: the 39
files' sha256 and byte counts equal the corpus manifest's,
the manifest is unchanged since 2026-11-05, and the four
scale files equal theirs. No content left the machine or
entered the repository. The files' modification times are
lost.

1. From now on no command gives a tool a corpus file's own
   path where the tool can write. Every run takes a copy
   outside the tree, deleted after the run. The driver checks
   the corpus against its manifest before and after, and a
   difference is a finding and a stop.
2. ASK 1, accepted: `shift_worksheet_from` takes the same
   boxed reader, in 1a's commit.
3. ASK 2, accepted: 1b boxes the one site in
   `rewrite_workbook_part`. Under 200 bytes measured it is
   not committed.
4. ASK 3: the call to sort is dropped, since the list is
   always in ascending order of id and equal ids cannot
   occur. A debug assertion states the order, and a test adds
   several custom formats and reads their order back. "The
   proof" item 3 falls away with the sort.
5. ASK 4, accepted: "the gate's samples" are the files the
   crate's tests keep, all features on, on both targets.
   Every starting name must be there with its starting hash;
   new names are listed.
6. ASK 5, accepted: the two cited round trips five times
   each, and the edit sample on tier a five times and on tier
   d three times, starting and trimmed binaries in turn, the
   medians compared.
7. ASK 6, accepted: the public API is compared by the pages
   of the documentation tool, all features on, at the
   starting and the last commit, with the limit the note
   states. `read_part` and `Archive::read` are not edited.
8. ASK 7, accepted: a probe's growth is of its own section
   bytes, start against end.
9. ASK 8, accepted: each budget is measured while writing,
   before its commit. That is not the dry run.
10. ASK 9: no changelog line in this part. The next release
    writes it from this part's record.
11. The word: the trims may be written, one commit each, and
    ONE dry run made as the note's sections 2 to 6 say with
    item 1 above. Then a stop report.

## Planning ruling B: the dry run and the word (2026-12-26)

Read from primaries at 6eaee2d (13 ahead of origin a887013,
tree clean): 3f9997c holds this spec with planning's hash;
four commits follow, one a trim, changing `package.rs`,
`styles.rs` and the tests alone. The dry run's log: 1013
lines, sha256 26a557ff..., 150 checks and controls as
expected, 0 not, 0 FINDING lines, exit 0, no home path. The
corpus equals its manifest after the run, by planning's own
command.

The budgets the log prints: 456360 at the start; 437680 after
1a (18680 less, estimated 19982); 429996 after 2a (7684 less,
5421); 424864 after 2b (5132 less, 4611); 420120 after 2c
(4744 less, 4537). The end is 38632 under the ceiling and
22632 under the target.

1. Planning read the four diffs. 1a and the shift function
   take a boxed reader and their bodies do not change. 2a
   inserts the names one by one into the same set. 2b reads
   the additions as recorded, with a debug assertion of
   strictly ascending ids; the list has one place that adds
   to it. 2c swaps the two edits when the first position is
   greater, and the list is built by two pushes at most.
2. Accepted: 1b is not committed. Measured on 1a it added 480
   bytes.
3. The two probes that grow, by 40 and by 108, are within the
   limit. P2's record names the cause as far as the
   attribution shows it.
4. The word: ONE logged run at the doc commit that holds this
   ruling, the driver changed only by that commit in its
   list. Then the independent check, which reads the four
   diffs as well as the logs, and the record under
   records/logs/m13p2-p1, local. Then stop.

## Planning verification: P1 (2026-12-26)

Read from primaries at 3157dc6 (15 ahead of origin a887013,
tree clean, nothing pushed).

- 7e8e76f holds this spec alone with planning's hash. Since
  the last trim 6eaee2d no file changed but this spec and the
  record's.
- The record commit adds seventeen files under
  records/logs/m13p2-p1. Each file's sha256, computed by
  planning, is in the commit's message, which is ASCII with
  the trailer alone. The files hold no home, mount or scratch
  path and no byte outside ASCII. No corpus workbook's
  original name is in them: planning searched for each of the
  39; six short common words match and none as a whole name.
- The logged run, at 7e8e76f: 1020 lines, sha256 b212d90a...,
  154 checks and controls as expected, 0 not, 0 FINDING
  lines, exit 0. The budget at the end is 420120, 38632 under
  the ceiling and 22632 under the target.
- The corpus equals its manifest after the run, by planning's
  own command.
- The independent check has no disagreement about the four
  trims. Its fifteen points stay in the record. Three are
  taken up by ruling C. The record's README was corrected
  after the check and no check read the corrections.

P1 is done. The target is met.

## Planning ruling C: P2, the size record (2026-12-26)

1. P2 runs as "The record (P2)" says, at the tip: the whole
   probe ladder in the form of the Milestone 8 record, and
   the attribution again with the script's sentence corrected
   first, in a commit of its own (`specs/0072` ruling D 1).
   The split of the merged constant sections is left out.
2. From the check's point 5: the driver stops at once when
   the corpus differs from its manifest, before or after.
3. From its point 6: the first file the new-workbook sample
   writes is hashed in the log, for the starting binary and
   the trimmed one, on both targets.
4. The record says, for each feature whose cost over the core
   moved, the old and the new figure, and names the cause of
   the two probes that grew as far as the attribution shows.
   It states the three feature costs the documents now give
   lower than the code measures. The documents are not
   changed in this part.
5. No design note is needed: the forms exist. ONE dry run, a
   stop report, planning's word, one logged run, the
   independent check, the record commit local, then stop.

## Planning ruling D: P2's dry run and the word (2026-12-26)

Read from primaries at d3bdff9 (17 ahead of origin a887013,
tree clean): 0aba9f5 holds the two documents with planning's
hashes; d3bdff9 changes the attribution script's sentence and
title and adds one test case. The dry run's log: 1873 lines,
sha256 599d14b0..., 125 checks and controls as expected, 0
not, 0 FINDING lines, exit 0, no home path.

The draft's fault, found by the implementing session: it
lists five costs as lower in the documents, and two of the
five differ by 16 bytes the trims did not cause. A consumer
built outside the workspace moves by up to 48 section bytes
with the directory it is built in, and the run built the two
trees in two directories.

1. Accepted: the script's title reads "Milestone 13".
2. The ASK, accepted: both trees' consumers are built in turn
   at one and the same path; the record's text says so and
   lists the three costs; the doc commit of this ruling joins
   the driver's lists. The changed parts are tried outside
   the tree first. No second dry run.
3. The record states the limit: a consumer's cost built
   outside the workspace can move by up to 48 bytes with the
   build's directory, with the trial's figures, so a later
   reader does not take such a difference for a change in the
   code.
4. The word: ONE logged run at the doc commit that holds this
   ruling. Then the independent check, the record
   `records/size-m13p2-<date>-<sha>.md` with the attribution
   and the logs under records/logs/m13p2-p2, local. Then
   stop.

## Planning verification: P2 (2026-12-27)

Read from primaries at 603c221 (19 ahead of origin a887013,
tree clean, nothing pushed).

- 531c777 holds this spec alone with planning's hash. Since
  d3bdff9 no file changed but this spec and the record's.
- The record commit adds
  `records/size-m13p2-2026-12-26-531c777.md` and sixteen
  files under records/logs/m13p2-p2. Each file's sha256,
  computed by planning, is in the commit's message, which is
  ASCII with the trailer alone. The files hold no home, mount
  or scratch path, no byte outside ASCII and no corpus
  workbook's original name.
- The logged run, at 531c777: 1917 lines, sha256 b6ca0eb4...,
  131 checks and controls as expected, 0 not, 0 FINDING
  lines, exit 0, ended 2026-12-27T00:05:28Z.
- The record: the budget 420120, 36240 less than 456360,
  38632 under the ceiling and 22632 under the target.
- The corpus equals its manifest after the run, by planning's
  own command.
- The independent check finds every table figure right and no
  required line missing. Its twelve points stay in the
  record; the session's answers to them were read by no
  check.

P2 is done, and with it part 2 and Milestone 13: the core has
38632 bytes free under the ceiling, the public API and every
compared output unchanged. The trimmed core ships with the
next release, whose changelog and size sentences take this
record's figures.

## Planning ruling E: the push (2026-12-27)

Milestone 13's decision 3 has the trims pushed to `main`
without a release.

1. The range is a887013 to the doc commit that holds this
   ruling, in a straight line. It holds the four trims, the
   attribution script and its test, the records and
   planning's documents.
2. Before the push, at that tip, by command: the tree clean;
   the remote's main at a887013; the commits listed, no
   merge; the files changed since 531c777, where the gate
   last passed in a logged run, listed and all under
   `records`, `specs` or ROADMAP.md; each message ASCII with
   the trailer alone and no session line; every author and
   committer the public no-reply identity; the privacy scan
   of the range with 0 findings; the gate's hygiene step.
3. Planning runs its own scan of the range and gives its word
   by message, naming the tip. The push needs the
   maintainer's authorisation typed in the implementing
   session, naming `main`. Planning's message is not that
   authorisation.
4. One `git push origin main`. No tag, no force. If any
   reading of item 2 fails, nothing is pushed.
5. After the push the session reads the remote's main and the
   `ci` and `msrv` runs of the pushed head and reports by
   message. No record commit follows; planning writes the
   result into the next spec's facts.
