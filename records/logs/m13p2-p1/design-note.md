# specs/0073 P1: design note

2026-12-26, the implementing session, outside the tree. Doc commit 74fe72e.
No trim is written or tried. The trials below ran on unchanged code of
74fe72e, in copies outside the tree. "ASK n" marks a departure or a question.

## 0. An error of mine during the trials

My first corpus script gave emend-copy the corpus files' own paths and ran
every flag. `--new-sample` WRITES its first path, so all 39 corpus workbooks
were overwritten with a blank one. Each was restored from a copy on this
machine whose sha256 equals the manifest's: 39 of 39 equal, the four scale
files were not touched. The files' modification times are lost. The script now
copies each workbook for each run and holds the corpus against its manifest
before and after; the driver will do the same. The figures below are from
after the restore.

## 1. The five trims

1a, `package.rs:16855-16874` and the calls at 12659 and 12662.
`rewrite_worksheet_from(input: Box<dyn Read + '_>, ...)`; `rewrite_worksheet`
passes `Box::new(archive.read(index)?)`, the two others
`Box::new(BLANK_WORKSHEET)`. The body does not change.
- Estimate 19982. Against it: a boxed `skip_element` (about 318), a boxed
  `Stream::new` (up to 613), and what the candidates note did not name: the
  other `Read` methods of `&[u8]`, which a `dyn Read` table needs. Today only
  `read` is linked. I have no figure for them.
- ASK 1. `shift_worksheet_from` (`package.rs:24100`, feature `rowcol`) has the
  same two callers' types. Left alone, a `rowcol` build keeps the whole
  `&[u8]` stream (6686) and its own second copy, so its probe falls less than
  the core's and its printed COST over the core rises. I propose the same
  change of signature there, in the same commit: it is the same shared
  reader. Otherwise it stays, and P2's record explains the row.

1b. In a core build two functions call `skip_element` on a `ZipFile` stream:
the worksheet rewriter (1a) and `rewrite_workbook_part` (`package.rs:15001`).
- ASK 2. I propose to box that one site only. It is the last user of the
  `ZipFile` copy (318). At every other site boxing removes no compiled copy,
  since the probe keeps `Stream<ZipFile>` through `read_part`, and each adds
  an allocation and code. Net of its own box this may fall under the spec's
  200, and is then not committed.

2a, `package.rs:12219`. An empty `BTreeSet`, then one `insert` for each name
of `reachable`. The set is only asked `contains`. Estimate 5421.

2b, `package.rs:12740-12741`. A private function in `package.rs` that orders a
`&mut [(u32, String)]` by id: each entry moves left while its left neighbour's
id is GREATER, so equal ids keep their order. Estimate 4611, less the loop.
- A finding: the list is always in order already. The one push
  (`package.rs:9455`) records an id that `prepared_style` made greater than
  every id in the part and every id added before. So the loop makes one
  comparison for each entry and moves nothing, and equal ids cannot occur.
- ASK 3. Keep the sort as the spec says (my proposal: it guards a later
  change), or drop the call and assert the order in debug builds (smaller).

2c, `styles.rs:590`. With two edits, swap when the first position is greater;
equal positions stay. Estimate 4537. Tests at `package/tests.rs:7585-7606`
cover both children. I check that one puts `protection` before `alignment`
in the base and one adds both at one position, and add what is missing.

## 2. The outputs' hashes

Taken once at the starting commit, then after each trim, in one format.

- The corpus. 39 workbooks, each with no flag and with the 67 flags of
  emend-copy that take no value: 2652 runs. A line is id, flag, exit, output
  bytes, output sha256, sha256 of the printed counts, and whether the input
  copy was left alone. Trial: two passes over the same binary gave the same
  2652 lines; 2645 runs exit 0, 7 exit 2 (`--printarea-sample` 6,
  `--copy-sample` 1). Those refusals are compared too. Two passes at once took
  2 min 25 s. Outputs are hashed and deleted; no name or content is printed.
- ASK 4. "The gate's samples": the gate has no step of that name. I read it as
  the pairs the crate's tests keep under `EMEND_KEEP_DIR`. Trial: with all
  features on the host 1408 tests kept 4488 files, and two runs gave equal
  sha256 for every one. A new test adds files, so the comparison is: every
  starting name is there with its starting hash; new names are listed.
- `--replace` takes a name and is left out. emend-copy does not turn on `refs`,
  `numfmt`, `autofit` or `cache`; the kept pairs cover those.
- Both targets: the i686 binary and tests make their own starting set.
- Controls: one changed byte in a list, one missing line, and a corpus copy
  with one byte changed, each to be caught.

## 3. Timing

What the documents cite (`docs/measurements.md` [8] and [9], README):

| Run | Host | Static target | Reaches a trimmed line |
|---|---|---|---|
| roundtrip, tier c | 2.30 s | 3.60 s | no |
| roundtrip, tier d | 0.40 s | 0.40 s | no |
| the 24 samples of `records/scale-m3p1`, as MB/s | 2.9 to 4.8 | 1.9 to 3.2 | some |

- ASK 5. The two roundtrips copy entries and never enter the worksheet
  rewriter, so they cannot show 1a's cost. I propose them, 5 times each, plus
  `--edit-sample`, which does, on tier a 5 times (recorded 3.70 s and 5.81 s)
  and on tier d 3 times (58.08 s and 90.73 s). Not all 24 samples again.
- Starting and trimmed binaries are kept side by side and run in turn, alone
  on the machine, in one sitting; an old record's time is not the baseline.
  The medians are compared. From the recorded times this is about 18 minutes.
  The tier d 0.40 s runs may vary by a tenth on their own: I print every
  time, and a median worse by more than a tenth is a finding and a stop as
  the spec says.
- 2b: a test-only program outside the tree adds 2000 custom formats and
  writes, on the starting and the trimmed code, 5 times each, printed. Adding
  them is quadratic already (`prepared_style` reads the whole list for each).

## 4. The public API

- ASK 6. The repository keeps no current listing. The last is
  `records/api-review-m6p6-2026-10-24-7ac8b74.md` (844 rows), older than
  `refs`, `autofit`, `numfmt` and `cache`, and its program is not a script in
  the tree. I propose rustdoc's own pages: `cargo doc -p emend --all-features
  --no-deps` at the starting and the last commit, source links and tags taken
  out, one sha256 a page, the lists equal. They hold each public signature,
  its text and its auto traits.
- Trial: 294 pages. Moved lines and a new private function: 0 pages differ,
  while 12 raw files do. A new `pub fn`: caught (one new page, two changed).
- A limit: it cannot show what a returned `impl Read` can do beyond its
  written bounds. `read_part` and `Archive::read` are not edited.

## 5. What expects 456360

- No gate step and no file under `scripts/`, `tools/`, `crates/` or `.github`
  holds 456360 or 458752.
- Documents: README.md lines 307 to 312, `docs/measurements.md` lines 40 to
  51, CHANGELOG.md's release entries. Not changed, as the spec says.
- The driver of 0072 P1 holds it as a constant. It is a record and is not run
  again. This part's driver takes the starting figure from its own first
  build and checks it against 456360 once.

## 6. The driver and its order

1. At the starting commit: budget, both sets of hashes on both targets, the
   doc pages, and all size probes.
2. After each of the commits, at that commit's own tree: budget and its fall
   beside the estimate; the tests on both targets; the hashes on both.
3. At the last commit: the timings, the doc pages, all probes, the gate, the
   privacy scan of the range, no file changed outside `crates/emend/src`.
- Commits are built in exported copies with separate target directories, so
  independent parts run side by side and the tree is not switched.
- ASK 7. "No feature's probe grows by more than 2000": I read it as the
  probe's own section bytes, start against end, not its cost over the core
  probe, which can rise when the core falls. All probes in
  `tools/size-probe` are measured in P1 for this; P2 records them.
- ASK 8. A trim under 200 bytes is found only by measuring, so I measure each
  budget while writing, before its commit. That is not the dry run.
- ASK 9. No CHANGELOG line in this part; the release writes it. Say if you
  want one under an unreleased heading now.
- The script's wrong sentence (0072 ruling D 1) is corrected in P2.
