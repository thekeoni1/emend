# M13 part 2 P1: the core's trims, each proved (specs/0073)

The record of phase P1 under planning's rulings A and B of
`specs/0073-core-trims.md`. The size record of the whole ladder is P2's.

## Result

The core's budget falls from 456360 to 420120 section bytes, 38632 under the
ceiling of 458752 and 22632 under the target of 442752.

| Trim | Commit | Budget | Less | Estimate |
|---|---|---|---|---|
| the start | 3f9997c | 456360 | | |
| 1a: one boxed reader for the worksheet rewriter, and for the shift function | afc4581 | 437680 | 18680 | 19982 |
| 1b: the workbook part's reader boxed, measured on 1a | not committed | 438160 | -480 | 318 |
| 2a: `remove_sheet`'s kept names inserted one by one | e7a5eb6 | 429996 | 7684 | 5421 |
| 2b: no sort for the custom number formats | 5602138 | 424864 | 5132 | 4611 |
| 2c: a swap for an xf's two edits | 6eaee2d | 420120 | 4744 | 4537 |

## Commits (local; origin main a887013, 14 behind 7e8e76f)

74fe72e the spec and the design-note phase; 3f9997c ruling A, the starting
commit; the four trims above; 7e8e76f ruling B.

## Files

| file | what | sha256 |
|---|---|---|
| run.log | the logged run, at 7e8e76f | b212d90a2b717a90349694343b8dca0ccc9e0bdc84d5187eeeaabfd9790add15 |
| dry1-run.log | the dry run, at 6eaee2d | 26a557ff5daaf9bdda236831fccf761482207e825d7310a4421447c8ece8db4a |
| m13p2-p1-run.sh | the driver of the logged run | 1f16cefbf4d2040a3a1b02199399da3ade49cc29edead35ca8f14c4f205f08ae |
| m13p2-p1-run-dry1.sh | the driver of the dry run: without ruling B's commit in its two lists | e45d0ca25557465ff04f898f59717d1be4a3d13f7e4071f7709b7ec076ed01bf |
| hash-corpus.sh | the corpus through every emend-copy operation that takes no value, on copies | ac64e48578c4fbc2d99100570b8fae620f51f16b127ac1bd257beb3b4001c0e6 |
| flags.txt | those 68 operations, `none` being no flag | c5d45a82103098951fc972e46fa4fc0dad5389be8c222209933269899a5cdb29 |
| keep-hash.py | names and hashes of the files the tests keep | f0184b31f98aceb3574e6eb2d5642efb368431e031e0b49929717ea241eb8f76 |
| compare-lists.py | compares two such lists | 5df495cfa67cd3cb7c564dc7baf9607711ab284e5c3d0237c78530747e5ab908 |
| doc-api.py | one hash a page of the documentation | 8ba63e58f9c802e9333b69e1951a47d22d4c6bf3ec697eb1644e823013d4fa0a |
| timing.py | the timing | 844aa75f441bdf69f57cc3ef2788eae73e01224c1feb60d447e6584304e69979 |
| step.py | the trims as edits; the driver applies 1b with it | 54272164e778a05277cebf2741cb627b8cbbd9d0e6a05f43c9af3c5328683ded |
| probes.txt | the 32 size probes and their features | 28dddf7590dc52b8d46fa271adaada9b117a4e8276f1c6b78cd2215715151de8 |
| design-note.md | the design note ruling A reads | 53af73a58b78db5eb03c1bee317b15be69a37a7b26bb2b904b1b73186cedfb11 |
| stop-report.md | the stop report after the dry run | 5531fd83e100b07bbc47e8f5ca4ad093ebe6c0ca9cbc94ecdfc383445486daaf |
| new-tests-trial.txt | after the logged run and outside it: the two new tests on broken code | 6d6b6a19d9db097d2ce982a2fb564f3b809eec83f864cd38fc4f68835a8ebe31 |
| independent-check-1.md | the independent check | (in the commit message) |

## The logged run (run.log)

It ran from 21:56:02Z to 22:44:14Z on 2026-12-26 in mode `logged`: 154 checks
and controls as expected, 0 not, 0 FINDING lines, exit status 0. The dry run
had 150; the four more are the new commit's subject, files and message, and
the text scan of the dry run's driver, by then beside the other scripts.

- The budgets: lines 755 to 771.
- Tests, at the start and after each trim, on both targets: the workspace's
  (2230 passed at the start, 2232 at the end) and emend's with every feature
  (1408 and 1410); 0 failed.
- The files the tests keep: all 4488 starting names have their starting hash
  after each trim, on both targets. The new names are the two new tests' four.
- The public documentation: 294 pages, all equal (830); a planted public
  function is seen (833).
- The 32 size probes: `probe-emend-edit` grows by 40 and
  `probe-emend-edit-xml` by 108, within the limit of 2000 (876). No other
  grows. The cause is P2's to name (ruling B 3).
- The corpus, on copies: 39 workbooks through 68 operations, 2652 runs for
  each tree and target, every line equal to the start's (878 to 921); 2645
  exit 0 and 7 exit 2, at the start as at the end. The corpus equals its
  manifests before (448) and after (1011).
- The gate at HEAD: nine PASS (925, 928, 933, 938, 941, 944, 947, 950, 959).
  The range's privacy scan: 14 commits, 0 findings (955).
- The timing, start and end in turn (lines 984 to 1007), medians in seconds:

| Run | Host | Static target | Worst ratio |
|---|---|---|---|
| tier c roundtrip | 2.040 to 2.057 | 2.074 to 2.086 | 1.009 |
| tier d roundtrip | 0.377 to 0.353 | 0.383 to 0.380 | 0.992 |
| tier a edit | 3.794 to 3.769 | 5.391 to 5.354 | 0.993 |
| tier d edit | 58.184 to 57.894 | 85.092 to 84.650 | 0.995 |

  The limit is 1.1. Every timed output is equal, start against end. The
  one-minute load average was 6.85 when the timing began; the run's other
  stages had ended.

The lists of hashes stay outside the tree (the spec, "The proof" item 1); the
log gives each list's own sha256.

## What this does not show

- That an output not made here is unchanged: emend-copy does not turn on
  `refs`, `numfmt`, `autofit` or `cache`, whose outputs are compared only
  through the files the tests keep.
- What a caller can rely on beyond the written bounds of a returned
  `impl Read`. `read_part` and `Archive::read` were not edited.
- The documentation pages are compared as text, with every feature on: a
  change in a link's target or an attribute alone would not be seen.
- `--replace` takes a value and is not among the 68 operations.

The documents keep their older figures until the next release, as the spec
allows. The core's is now higher than the code's. Three feature costs are now
lower than the code's: `richtext` 13640 against 13672, `copy` 13508 against
13956, and `autofit` over a build with `read` 53856 against 53904. The stop
report's sentence that all are higher is wrong for these three.

## The independent check

Its answer is here verbatim. It read the four diffs as code, built both
probes again and ran the tests without features at both ends. It has no
disagreement about the trims and names no required log line as missing. Of
its fifteen points, 1, 2, 7, 8 and 14 were corrected in this file after it; no check
read these corrections. The others stand as they are:

- 5: ruling A 1 makes a corpus difference a finding and a stop. The driver
  counted a failure there, and did not stop or write a FINDING line. Neither
  check failed, so it changed nothing here. The next driver must stop.
- 6: the first file `--new-sample` writes was not hashed. After the check it
  was written with both binaries of both targets: four equal files, sha256
  ed2866084f6194cc8d84cba6db3065e026ecbc17651d5ede1682978f551bff69. No log
  holds this.
- 3, 4, 9, 10, 11: checks of the driver that prove less than their names say.
  The checker found that none hid anything here.
- 12, 13: two statements of the stop report have no log. The checker ran the
  first and found it true; the second is the rehearsal before the dry run.
- 15: `new-tests-trial.txt` is cut: thread ids and times are taken out. It
  was made after the logged run, by the implementing session's word alone.
