# specs/0074 P1: the 31 newer functions recognised by their stored names

The record of phase 1 of `specs/0074-calc-newer-functions.md`, under
planning's rulings A to F (in the spec at 4e1e84e, 8456dcc, e639435, 0b03da2,
2665186 and cf5cb57). It holds three logged runs:

- run.log, the run before the fix. The independent check after it found a
  fault in the code ("The fault and its fix").
- run-2.log, the run with the fix. The check after it found a change of
  behaviour that nothing had stated ("A name in a branch that is not taken").
- run-3.log, the run with the test of that change. It closes P1 and is the
  one that stands.

None of the 31 is computed yet.

`<phase>` is `<home>/.cache/emend-build/m14p1-p1`; `<build>` is
`<home>/.cache/emend-build`.

## Commits (local; origin main dd3c9f7, 12 behind 17a38df)

- c667a48: planning's documents, `specs/0074` and ROADMAP.
- 4e1e84e: ruling A, the word to code.
- f920245: the code, nine files of `crates/emend-calc/src`.
- 8456dcc: ruling B. e639435: ruling C.
- 1792557: this record's first commit, with the run before the fix.
- 0b03da2: ruling D. 4e20965: the fix, `recalc.rs` and two test files.
- 2665186: ruling E.
- dc7824f: the record's second commit, with the run with the fix.
- cf5cb57: ruling F. 17a38df: its test, `recalc/tests.rs` alone.

## Files

| File | What | sha256 |
|---|---|---|
| run-3.log | the third logged run, at 17a38df; the one that stands | 0e8693bd6764742fe6f63d216182305b1bb8ee05edf28f136f1d9818e0257d69 |
| m14p1-p1-run-3.sh | its driver | 05f089e8695dcad1f6570c9d328a12bc3bef663b3e4754b347312b5ff98c6850 |
| run-2.log | the second logged run, at 2665186, code 4e20965: the run with the fix | dd14ccf4cbc059dfce5ebf92a7d3faff42a180c4d776dc80a327f3c4cee32324 |
| m14p1-p1-run-2.sh | its driver | ca8f0262e8aa1604daafb0663d186748eb52a54c28567714b115c1d76d51b652 |
| count-bare-2.py | the counting script of dry run 3 and the second and third logged runs: count-bare.py with its comment corrected | c10ee4480471c7d185c49eebfd794e165f2c15bdcbfbcfdcb9115fcf13aef782 |
| dry3-run.log | dry run 3, at 4e20965; it prints its driver, which is m14p1-p1-run-2.sh without ruling E's commit | ac701753052efbec35fa01016bfa8d8c6c8f7805813f6be38bfed9b612d584a1 |
| stop-report-3.md | the stop report of dry run 3 | c63d964561272ae8f1cdc54af1185cbbd2d50fded939c32c68072138c9355444 |
| run.log | the first logged run, at e639435, code f920245: the run before the fix | 6f6451a70a98a4b1da525b1101fb5a3d81f946d6c52e0dca77a22e757fbf6cf6 |
| m14p1-p1-run.sh | its driver | e947cbedf40c9a5f50c2264b8ce3d2a5103abb8f3c6120a00ea10b0ddaf9beb9 |
| count-bare.py | the counting script, of dry run 2 and the first logged run | 6f78974ee9787ff56e6df48c8c90641e32ea078be311adee6d6f6978caccdd7c |
| dry1-run.log | dry run 1, at f920245; failed, superseded | f39cbd4df0f3eadb261b371a3c55bc87794acb36c44b9a106ad2938106db6065 |
| m14p1-p1-run-dry1.sh | its driver, superseded | 3877f0d315f0d815db174f5103dac311029eef9771f03e750ae671aa48555585 |
| count-bare-dry1.py | its counting script, superseded; the later runs use it as a control | 030149a1f53fd331e5f3ae2a37059ecf4ba59d675c53fc743b2ddc58d6e9a097 |
| dry2-run.log | dry run 2, at 8456dcc | 049dfe2a56678066847beaa3afebd2d53012152d151f58b6fdf3e1dd1b70cc10 |
| m14p1-p1-run-dry2.sh | its driver | 7fbb9b8b576452fdd35dfdc23932f953efab6ed659b1a862fb0a9c2ad9087b10 |
| stop-report.md | the stop report of dry run 1 | 21f112fe04c2d069b78d3103f12a09755b58b404153f44c2cadcde327be56fbc |
| stop-report-2.md | the stop report of dry run 2 | 2a0ca2292527b05a91055446ff938a15c76f681e4e41183574abdd9471e3842b |
| design-note.md | P1's design note, as ruling A read it | 0faf68f1dc2f12b7d729148dc84a8fc2a09838195375a72ce163f0707326132f |
| independent-check-1.md | the first independent check, after run.log, verbatim | 6276ed8b3ea8973099d342b71a21bf3dcd3aad0243da1e00531430a7fc0f004d |
| independent-check-2.md | the second, after run-2.log, verbatim | 09c1e02b7297995130f7bd0a75559b1776a77e775eef854486a6237eef007f36 |
| independent-check-3.md | the third, after run-3.log, verbatim | (in the commit message) |

The drivers call their counting script `count-bare.py`, the name it had when
they ran. The word for each logged run came as a message, which was handed to
its independent check as a file, sha256
b3a28398e838731de540df2b2e3dffb51e2c779c3cd08d7d81d0ea9672007929 for the
first, 72a682a2ae5a570a596a2ca740dfe7b3c88d053c8f15e6997f077ff7b6ced4c0 for
the second and
498d65ec902e7b94e567dd1e605092ebe059b02b22cc1526ff48b0943231a60a for the
third. None is in the record; rulings C 3, E 2 and F 5 hold the words.
The pages and probe workbooks the note names are not committed (ruling C 4).

## What the code does

- `NEWER` (`eval/functions.rs`) holds the 31 names as a file stores them, in
  upper case: 29 with `_XLFN.`, and `NETWORKDAYS.INTL` and `WORKDAY.INTL`
  without a prefix. `XMATCH`'s form is taken without a Microsoft source, and
  part 4's Excel check confirms it (ruling A 1).
- A call of one is refused as `not_yet_computed`, the 23rd class, before its
  arguments are counted or read. The table and the class leave in P3.
- A function is known by its whole written name. A newer name in its other
  form, and a prefix on a name of the standard's list (`_xlfn.SUM`), are kept
  as `other_function` wherever the call stands in the formula's own text; a
  call in a defined name's text is not looked at (below). 0.4.0 refused `_xlfn.SUM`
  where evaluation reached it, and computed the formula where it did not
  (ruling F 2).
- For three purposes the names a formula calls are still read without the
  prefix, as in 0.4.0: the two lists of functions fed by every edit, so
  `_xlfn.RANDARRAY` is fed as before, and, since the fix, the mark on a cell
  that holds a `SUBTOTAL`.

## The runs

| Run | At | Started, ended | As expected, not, FINDING, exit |
|---|---|---|---|
| dry run 1 | f920245 | 19:49:43Z, 20:01:26Z | 82, 2, 1, 1 |
| dry run 2 | 8456dcc | 20:03:50Z, 20:15:08Z | 90, 0, 0, 0 |
| first logged run | e639435 | 20:16:07Z, 20:27:59Z | 94, 0, 0, 0 |
| dry run 3 | 4e20965 | 20:35:21Z, 20:46:25Z | 123, 0, 0, 0 |
| second logged run | 2665186 | 20:47:33Z, 20:58:36Z | 127, 0, 0, 0 |
| third logged run | 17a38df | 21:04:31Z, 21:16:21Z | 145, 0, 0, 0 |

Dry run 1 failed on its counting script, which stopped on a corpus part that
begins with the bytes FF FE and does not decode as UTF-16. Its FINDING line,
"a bare name is called in the corpus", is false as worded. stop-report.md has
the cause and the fix; ruling B accepted the fix.

The third logged run had no dry run before it, since its commit holds a test
alone (ruling F 5).

The driver changed before each run after the first:

- Dry run 2: the fix, ruling B's commit in the chain, the check that the spec
  alone differs from the code commit, and the control on the old script
  (ruling C 2). A form with the fix alone, f5e164e7... in stop-report.md, was
  extended before this run and never run on the corpus; it is not in the
  record.
- First logged run: ruling C's commit in the chain and its sha256.
- Dry run 3: the chain, the code commit, the expected tests (358, six new
  ones by name), the two checks of ruling D 4 and the fix's test on the code
  before the fix.
- Second logged run: ruling E's commit in the chain and its sha256.
- Third logged run: the chain and ruling F's sha256, the code commit, and the
  expected tests (359, the seventh new one by name).

Before each run the driver was tried with its slow lanes left out, by the
implementing session's account; those trials are not in the record. The third logged run's
took two seconds, between the commit of 17a38df and the run. In that run the
check that only the spec differs from the code commit says nothing, since the
two are one commit (323).

## The third logged run (run-3.log), which closes P1

- The chain from dd3c9f7: twelve commits, each with exactly its files, the
  documents at planning's hashes, nothing pushed (284 to 331).
- The gate: nine PASS (368 to 375 and 387). `emend-calc` depends on emend
  alone, over every feature and target, with build and test dependencies
  (382). Its one mention of `unsafe` forbids it (365).
- Tests, on each of the two targets: emend-calc 359, calc-survey 149,
  ref-survey 31 (775, 936, 979, 1368, 1529, 1572). emend-calc's were 352
  before P1; the seven new ones ran on both (981 to 987, 1574 to 1580).
- The fix's test fails on f920245's `recalc.rs`, 103 for 3 (1608 to 1620).
- The core's budget: 953336 - 533216 = 420120, unchanged (1686).
- The corpus calls `NETWORKDAYS.INTL` 0 times and `WORKDAY.INTL` 0 times,
  over copies of the 39 workbooks (1707 to 1709). The script searches every
  part, in any case and with any prefix. It would miss a name in UTF-16
  without a byte order mark, one written with character references, or one
  inside an embedded package.
- The counts over the 39: the `--whole` output, less the new class's six
  lines, each 0 (1759), is Milestone 12's last logged output byte for byte
  (1761; that output is `records/logs/m12p4-p3/run.log` line 2621). This
  tests the evaluator and the graph as `calc-survey --whole` uses them. It
  does not test `recalc.rs`: that mode has its own kept rule
  (`compare/whole.rs` 603 to 609) and never calls `recalculate`. By that rule
  a cell that calls one of the 31 is still `other_function`, so the six
  zeros say little.
- The corpus equals its manifest before and after (1691, 1763), and the
  copies are deleted (1767).

## The second logged run (run-2.log), with the fix

127 checks as expected, 0 not. The gate, the budget, the two counts and the
counts over the 39 were the same as in the third (run-2.log 349 to 368, 1662,
1683 to 1685, 1737); emend-calc had 358 tests (754, 1345).

## The first logged run (run.log), before the fix

94 checks as expected, 0 not. The gate, the budget, the two counts and the
counts over the 39 were the same as in the third (run.log 306 to 325, 1573,
1594 to 1596, 1648); emend-calc had 356 tests (710, 1297). No check of it
could see the fault.

## The fault and its fix

`recalc.rs` line 385 also reads the names a formula calls, to mark the cells
that hold a `SUBTOTAL`, which an outer `SUBTOTAL` skips. f920245 made those
names whole, so a cell calling `_xlfn.SUBTOTAL` was no longer marked and its
cached value was counted. The first independent check found it by reading; the
note, the first two stop reports and planning's reading of the diff had not.

4e20965 gives that reader the name without its prefixes again (ruling D 1).
Its test holds a fictional workbook where the outer `SUBTOTAL` is 3, and 103
without the fix. The readers of what P1 changed are listed in
stop-report-3.md; `recalc::calls` has three. What Excel gives there is part
4's question (ruling D 2).

## A name in a branch that is not taken

Found by the second independent check. `IF`, `IFERROR` and `CHOOSE` evaluate
only the branch they take, and `classify` decides before that whether a
formula is kept. So f920245 changed three things that no ruling, note or stop
report had said. Ruling F 1 accepts them as they are:

- One of the 31, in its stored form, in such a branch: the formula was kept,
  and is now computed and written.
- A prefixed name of the standard's list there (`_xlfn.SUM`): the formula was
  computed, and is now kept, and the workbook asks for a recalculation.
- A cell that calls one of the 31 can be stale or left on a cycle. This is
  by reading alone; no test holds it.

"Was" is a trial outside the record, of one fictional workbook with the code
of dd3c9f7. "Is now" is held by 17a38df's test,
`a_name_in_a_branch_not_taken_is_kept_unless_the_set_or_newer_has_it`: the
first two forms and a newer name written bare, which is kept, each in `IF`,
`IFERROR` and `CHOOSE`, with the result and whether the workbook asks for a
recalculation. No log runs it on older code.

The third independent check read two things more, and a second trial outside
the record, one fictional workbook at dd3c9f7 and at 17a38df with A1 set to
1, shows both:

- A name's text. `classify` does not look into it, so a formula reading a
  defined name whose text is `_xlfn.SUM(1)` is refused as `function` where
  the call is reached and computed where it is not, as in 0.4.0. Ruling F 2's
  "anywhere in its text" and the test's "wherever they stand" hold for the
  formula's own text alone. No test holds the class.
- The cells that read an affected cell follow it: computed after the first
  form, where they were stale; stale after the second, where they were
  computed.

## Notes

- The 31 stored names are written out in a test and compared with `NEWER`
  (ruling D 3).
- The path check of the log is made after the driver has replaced the paths,
  and since dry run 3 it looks for a temporary path too. The scan of these
  files before each record commit is in no log.
- `tools/excel-set` describes `_xlfn.CONCAT` as refused as a function. It is
  0.3.0's set and stays as written (ruling E 4).
- `docs/calculation.md` says 22 classes. It stays so until P3, when the 23rd
  leaves (ruling B 5).
- The driver does not run LibreOffice and does not measure `emend-calc`'s
  size; both are P4's.
