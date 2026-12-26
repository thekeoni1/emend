# Independent check 1 of specs/0073 P1

Inputs: `<home>/.cache/emend-build/m13p2-p1/ic`, all 34 files equal to
`inputs.sha256`, before and after. Repository at 7e8e76f, tree clean, only
read. The four `trim-*.patch` files and the range patch equal `git show` and
`git diff` of the same commits; both spec files equal those at HEAD.

Short answer: the four trims do what the spec and rulings ask, and I found no
input that gives another output, error or panic. The log holds what the spec
requires for P1. The report's figures are right, but one of its sentences is
false for three published figures, and several statements and checks are
looser than they read. The numbered list is at the end.

## 1. The trims

**1a, the boxed readers.** `rewrite_worksheet_from` and `shift_worksheet_from`
(`package.rs`) change `impl Read` to `Box<dyn Read + '_>`. In the diff only the
signatures, the five calls and doc comments change; the bodies do not.

- All callers are changed: the archive's entry and the blank worksheet, with
  and without `rowcol`. The `?` on `archive.read(index)` still runs first, so
  an open error comes at the same place, before a temporary file is made.
- `Stream::new` calls `read` alone, one byte at a time for the mark. After it,
  `Tee` implements only `read` (`xml.rs:141-147`). `Box` forwards `read`, so
  byte counts, `Interrupted` and other errors pass as before.
- Drop: the reader is still owned by `stream` and dropped with it. `ZipFile`'s
  own `Drop` does work for streaming readers only, and runs through the box.
- New: one small allocation a call. Only a failed allocation could differ.
- Ruling A 2 (the shift function in 1a's commit) is met.

**2a, the kept names.** `remove_sheet` inserts what `reachable` returns into
the same `BTreeSet`. An error of `reachable` still returns at the same point,
before any record. The set is only asked `contains`. `reachable` returns no
name twice (its `seen` set), and duplicates would not matter to a set.

**2b, the number formats.** The claim of strictly ascending ids holds.

- `git grep num_fmt_additions`: one writer, the push at `package.rs:9455` in
  `record_style`. Nothing truncates, sorts, replaces or removes from the list.
  `self.edits` and `self.styles` are not reassigned under a recorded list.
- `record_style` has two callers (9261, 9313). Each calls `prepared_style`
  once (9249, 9301) and records that result, with no other record between. Two
  prepared styles never wait together, so two cannot hold one id.
- The new id is the largest of 164 and every id plus one, over the part's ids
  and the recorded ones (9352-9362). So it is above every recorded id.
- Overflow: `checked_add` refuses with `STYLE_OUT_OF_RANGE` once an id is
  4294967295. Nothing is recorded then. An id of 4294967295 can be given once.
- An equal code reuses its id and records nothing.
- So the dropped sort was an identity, and the debug assertion cannot fire.
  The list is now borrowed and not cloned; `rewrite_styles` reads it.

**2c, the two edits.** `derived_xf` (`styles.rs`) has two pushes, each under
one `if let`, so at most two edits. With two, the swap is made only when the
first position is greater. Equal positions stay, which is what the stable sort
did. With none or one the slice pattern does not match. Both new children at
the start, and a new alignment at the position of the base's protection, are
the equal cases, and older tests cover the first.

**The tests.** Both are sound. I ran them in exported copies, each with its own
target directory (`cargo test --locked -p emend --lib`):

| Code | order test (2b) | protection-first test (2c) |
|---|---|---|
| 7e8e76f | ok | ok |
| 3f9997c with the new tests | ok | ok |
| the swap never made | ok | FAILED, tests.rs:7586 |
| codes recorded at the front | FAILED, package.rs:12750 | ok |
| the same without the assertion | FAILED, tests.rs:3845 | ok |

They pass on the starting code, so they pin old behaviour and not new.

**The core without features.** The gate and the kept files build emend with
features on, so the `not(rowcol)` line of 1a was compiled for the size probe
but its outputs were not compared. I did that on the host: 547 tests at
3f9997c, 549 at 7e8e76f, 0 failed; 496 kept files at the start, all with equal
sha256 at the end, and four new ones, the new tests'.

**The budget.** I built both probes again at both commits for the static
target: core 989576 and 953336, zip-xml 533216 in both. That is 456360 and
420120, as reported.

**The public API is not touched.** All changed functions are private, no `pub`
line is in the diff, and `read_part`, `Archive::read`, `Core::read` and
`Stream` are unedited.

**Nothing else.** The range changes `package.rs`, `package/tests.rs`,
`styles.rs` and the spec. 1b is not in the code. No document changed.

## 2. The logs

| Required | run.log |
|---|---|
| Starting budget, and the budget and fall after each trim beside the estimate | 755-771 |
| 1b measured and not kept (ruling A 3) | 760-761 |
| Tests on both targets at the start and after each trim | 656-753 |
| Kept files against the start, both targets (ruling A 5) | 773-811 |
| Public API by documentation pages, with a control (ruling A 7) | 823-837 |
| Every probe, start against end, limit 2000 (ruling A 8) | 841-876 |
| Corpus, each tree and target, on copies | 877-922 |
| Corpus against its manifests before and after (ruling A 1) | 448, 1011 |
| The gate, nine steps, and the range's privacy scan | 923-963 |
| Timing, 5, 5, 5 and 3 runs in turn (ruling A 6) | 981-1010 |
| Target reached (Acceptance) | 771-772 |

No required line is missing. "The proof" item 3 fell away with the sort
(ruling A 4). The log's own count is right: 154 lines "as-expected", none
"no", no FINDING line; the dry run has 150.

The script printed in the log equals `m13p2-p1-run.sh`. The two drivers differ
by two lines: the subject and the file list of 7e8e76f. That is what ruling
B 4 allows. The dry run and the logged run agree on all budgets, probes that
grew, `emend-copy` hashes and timed outputs' hashes.

Checks that can pass while the thing they name is false are items 3 to 10. For
each I say whether it hid something here. None did.

## 3. The report

- All 15 file hashes in the table recomputed: equal. The table's own row for
  this file has none, as it says.
- All medians and ratios recomputed from `run-files/timing`: equal, the worst
  ratios 1.009, 0.992, 0.993, 0.995 included. `timing` and `probes` equal the
  log's lines 984-1007 and 841-872.
- Every cited line number holds what the report says it holds.
- `kept-s0-*`, `kept-2c-*` and the `api-*` lists: the counts 4488, 4492 and 294
  are right; the only difference is the four new names. The host's and the
  static target's lists are equal.
- 14 commits from a887013 to 7e8e76f: right. The four checks more than the dry
  run's are the four named.
- Stop report: figures equal `dry1-run.log`; its driver hash is that of
  `m13p2-p1-run-dry1.sh`. Its 1.026 is the host's tier c roundtrip.
- `new-tests-trial.txt`: I reproduced all four results and all line numbers.

## The disagreements

**Report**

1. **Wrong in part.** README.md:93-94 and stop-report.md:71: the documents'
   size figures "are now higher than the code". Three published feature costs
   are now lower than the code's, by the log's own probes (lines 855-872):

   | Published cost | Documents | Now |
   |---|---|---|
   | `richtext` | 13640 | 967008 - 953336 = 13672 |
   | `copy` | 13508 | 967292 - 953336 = 13956 |
   | `autofit` over a build with `read` | 53856 | 1120240 - 1066336 = 53904 |

   `dates` over the styles probe is equal, 4824. The core's figure and the
   other costs I checked are higher in the documents. The limit of 2000 is not
   touched, since ruling A 8 reads a probe's own bytes.
2. **Loose.** README.md:93: these sentences "cite 0.4.0's records". Most rows
   of the cost table in `docs/measurements.md` cite [21] at e629446, and
   others [22] and [24], which are older. The spec uses the same words.

**Driver and scripts**

3. **Loose.** Driver line 153, "neither read_part's nor Archive::read's body or
   signature is touched". The pattern does not hold `read_part`'s body,
   `self.archive.read(index)`, so a change to that line would pass. Nothing
   was touched; I read the diff.
4. **Loose.** `corpus_intact` (103-108) checks the files a manifest lists. Its
   name says "39 files and 4 scale files", but no check counts the four scale
   rows, and a file not in a manifest is not noticed. The 39 follow from the
   2652 runs.
5. **Loose.** Ruling A 1 makes a corpus difference "a finding and a stop". The
   driver's own checks before and after print "no" and count a failure, but
   write no FINDING line, and the one before does not stop the run.
   `hash-corpus.sh` does refuse to run.
6. **Loose.** `--new-sample` writes two files. Only the second is hashed; for
   the first the list says "changed" and no more. So 39 written files a pass
   are not compared, though the check says "every corpus output". The second
   is made from the first, which makes a hidden difference unlikely.
7. **Loose.** README.md:33 says "each operation of emend-copy" and the driver
   "every operation". `--replace` is left out, because it takes a name. The
   design note says so (line 77); the report does not.
8. **Loose.** `doc-api.py` strips every tag, so a change only in a link's
   target or an attribute is not seen, and it reads the pages with all
   features on. The report does not state this limit. The diff shows no
   public change.
9. **Cosmetic.** "The new names are the two new tests' alone" (318) drops a new
   name that does not fit its pattern, for example one not ending in `.xlsx`.
   `compare-lists.py` prints 40 new names at most. Here the count is 4 and all
   4 are printed.
10. **Cosmetic.** The control "a budget one byte over the target fails the
    acceptance" (347) compares two constants. It does not run the check at
    line 310.
11. **Cosmetic.** The driver is scanned twice, as itself and among the scripts
    (log lines 969 and 977), so 154 counts one check twice, and 150 too.

**Statements with no primary in the inputs**

12. **Loose.** stop-report.md:60, "Both pass on the starting code too": no log
    shows it. It is true; I ran it.
13. **Loose.** stop-report.md:66-68, the rehearsal with 5 probes and 4
    operations and the fault it showed: no log. I cannot confirm it.
14. **Cosmetic.** README.md:80 gives the cause of the load average, 6.85, as
    "the stage just ended". The log gives the figure, not a cause.
15. **Cosmetic.** `new-tests-trial.txt` shows edited output: the thread ids and
    the times after "finished" are cut, without a note. It has no time of its
    own to show that it came after the logged run.

## What I did not check

- The private corpus: I did not read, list or run anything on it. Its lists of
  hashes are not in the inputs, so for it I rely on the log.
- I did not run the gate, the timing, the other 30 probes, the documentation
  build, the all-features tests or the static target's tests again.
- The intermediate trees 1a, 2a and 2b, and 1b's -480: from the log alone.
- The estimates' origin, the candidates note, is not in the inputs. The
  estimates equal those in the spec.
- The incident of ruling A, and the design note's trial figures.
- That origin's main is a887013 today; the log shows it for the run.
