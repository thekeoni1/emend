# specs/0074 P1: the 31 newer functions recognised by their stored names

The record of phase 1 of `specs/0074-calc-newer-functions.md`, under
planning's rulings A, B and C (in the spec at 4e1e84e, 8456dcc and e639435):
the code, two dry runs, the first of which failed, and the one logged run.
None of the 31 is computed yet.

`<phase>` is `<home>/.cache/emend-build/m14p1-p1`; `<build>` is
`<home>/.cache/emend-build`.

## Commits (local; origin main dd3c9f7, 5 behind e639435)

- c667a48: planning's documents, `specs/0074` and ROADMAP.
- 4e1e84e: ruling A, the word to code.
- f920245: the code, nine files of `crates/emend-calc/src`.
- 8456dcc: ruling B. e639435: ruling C.

## Files

| File | What | sha256 |
|---|---|---|
| run.log | the logged run, at e639435 | 6f6451a70a98a4b1da525b1101fb5a3d81f946d6c52e0dca77a22e757fbf6cf6 |
| m14p1-p1-run.sh | its driver | e947cbedf40c9a5f50c2264b8ce3d2a5103abb8f3c6120a00ea10b0ddaf9beb9 |
| count-bare.py | the counting script, of dry run 2 and the logged run | 6f78974ee9787ff56e6df48c8c90641e32ea078be311adee6d6f6978caccdd7c |
| dry1-run.log | dry run 1, at f920245; failed, superseded | f39cbd4df0f3eadb261b371a3c55bc87794acb36c44b9a106ad2938106db6065 |
| m14p1-p1-run-dry1.sh | its driver, superseded | 3877f0d315f0d815db174f5103dac311029eef9771f03e750ae671aa48555585 |
| count-bare-dry1.py | its counting script, superseded; the logged run uses it as a control | 030149a1f53fd331e5f3ae2a37059ecf4ba59d675c53fc743b2ddc58d6e9a097 |
| dry2-run.log | dry run 2, at 8456dcc | 049dfe2a56678066847beaa3afebd2d53012152d151f58b6fdf3e1dd1b70cc10 |
| m14p1-p1-run-dry2.sh | its driver | 7fbb9b8b576452fdd35dfdc23932f953efab6ed659b1a862fb0a9c2ad9087b10 |
| stop-report.md | the stop report of dry run 1 | 21f112fe04c2d069b78d3103f12a09755b58b404153f44c2cadcde327be56fbc |
| stop-report-2.md | the stop report of dry run 2 | 2a0ca2292527b05a91055446ff938a15c76f681e4e41183574abdd9471e3842b |
| design-note.md | P1's design note, as ruling A read it | 0faf68f1dc2f12b7d729148dc84a8fc2a09838195375a72ce163f0707326132f |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

The word for the logged run came as a message, which was handed to the
independent check as a file, sha256
b3a28398e838731de540df2b2e3dffb51e2c779c3cd08d7d81d0ea9672007929. It is not
in the record; ruling C 3 holds the word. The pages and probe workbooks the
note names are not committed (ruling C 4).

## What the code does

- `NEWER` (`eval/functions.rs`) holds the 31 names as a file stores them, in
  upper case: 29 with `_XLFN.`, and `NETWORKDAYS.INTL` and `WORKDAY.INTL`
  without a prefix. `XMATCH`'s form is taken without a Microsoft source, and
  part 4's Excel check confirms it (ruling A 1).
- A call of one is refused as `not_yet_computed`, the 23rd class, before its
  arguments are counted or read. The table and the class leave in P3.
- A function is known by its whole written name. A newer name in its other
  form, and a prefix on a name of the standard's list (`_xlfn.SUM`), are kept
  as `other_function`; `_xlfn.SUM` was refused before.
- The two lists of functions fed by every edit still read a name without its
  prefix, so `_xlfn.RANDARRAY` is fed as before.

## The runs

| Run | At | Started, ended | As expected, not, FINDING, exit |
|---|---|---|---|
| dry run 1 | f920245 | 19:49:43Z, 20:01:26Z | 82, 2, 1, 1 |
| dry run 2 | 8456dcc | 20:03:50Z, 20:15:08Z | 90, 0, 0, 0 |
| logged run | e639435 | 20:16:07Z, 20:27:59Z | 94, 0, 0, 0 |

Dry run 1 failed on its counting script, which stopped on a corpus part that
begins with the bytes FF FE and does not decode as UTF-16. Its FINDING line,
"a bare name is called in the corpus", is false as worded. stop-report.md has
the cause and the fix; ruling B accepted the fix.

The driver changed twice between runs. A form with the fix alone, f5e164e7...
in stop-report.md, was extended before dry run 2 and never run on the corpus;
it is not in the record. For dry run 2: the fix, ruling B's commit in the
chain, the check that the spec alone differs from the code commit, and the
control on the old script (ruling C 2). For the logged run: ruling C's commit
in the chain and its sha256, two lines. Before each run the driver was tried
with its slow lanes left out; those trials are not in the record.

## The logged run (run.log)

- The chain from dd3c9f7: five commits, each with exactly its files, the
  documents at planning's hashes, nothing pushed (265 to 288).
- The gate: nine PASS (306 to 313 and 325). `emend-calc` depends on emend
  alone (320), and its one mention of `unsafe` forbids it (303).
- Tests, on each of the two targets: emend-calc 356, calc-survey 149,
  ref-survey 31 (710, 871, 914, 1297, 1458, 1501). emend-calc's were 352
  before P1; the four new ones ran on both (916 to 919, 1503 to 1506).
- The core's budget: 953336 - 533216 = 420120, unchanged (1573).
- The corpus calls `NETWORKDAYS.INTL` 0 times and `WORKDAY.INTL` 0 times,
  over copies of the 39 workbooks (1594 to 1596). The script searches every
  part, in any case and with any prefix. It would miss a name in UTF-16
  without a byte order mark, one written with character references, or one
  inside an embedded package; the script's own comment says less.
- The counts over the 39: the `--whole` output, less the new class's six
  lines, each 0 (1646), is Milestone 12's last logged output byte for byte
  (1648; that output is `records/logs/m12p4-p3/run.log` line 2621).
- The corpus equals its manifest before and after (1578, 1650), and the
  copies are deleted (1654).

## Open: a cell that calls `_xlfn.SUBTOTAL`

Found by the independent check, after the logged run, and not fixed here.
`recalc.rs` line 385 also reads the names a formula calls, to mark the cells
that hold a `SUBTOTAL`, which an outer `SUBTOTAL` skips. f920245 made those
names whole, so a cell calling `_xlfn.SUBTOTAL` is no longer marked and its
cached value is counted. The note and the stop reports did not say so.

A trial outside the record, one fictional workbook with the code of dd3c9f7
and of f920245: `SUBTOTAL(9,A1:A3)` over 1, a cell `_xlfn.SUBTOTAL(9,D1:D2)`
caching 100, and 2 gave 3 before and gives 103 now. No test covers it. No
count over the 39 changed. Planning rules on it.

## Notes

- The tests take the 31 names from `NEWER` itself, so they would not see a
  misspelled one. The independent check compared the 31 with the spec's list
  and the note's table; all match.
- "no home path in the log" is read after the driver has replaced the paths.
  Ruling C 5's scan of these files was run before the commit, apart from the
  log.

- `docs/calculation.md` says 22 classes. It stays so until P3, when the 23rd
  leaves (ruling B 5).
- The driver does not run LibreOffice and does not measure `emend-calc`'s
  size; both are P4's.
