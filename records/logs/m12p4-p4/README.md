# M12 part 4 P4: the release run of 0.4.0 (specs/0071)

The record of P4, the documents and the release run of 0.4.0: the dry run at
d9a9cb5, the `ironcalc` comparison run again at 299ff15, and the one logged
run at 2847df8, under planning's rulings V to Z of
`specs/0071-excel-check-and-release-0-4-0.md`.

## Commits (local; origin main 6f23cdd, 83 behind 2847df8)

- Doc commits of specs/0071: fda2130 (ruling W), e074e05 (X), 2847df8 (Y and
  Z).
- The documents, manifests, comments and record script of 0.4.0: e5e4476,
  02adf0d, ac5725f, c769804, b26a718, c21f911, 0cb89dd, d9a9cb5, 3016f98,
  299ff15, 35125dd.
- 022f2b8, the record files the pages cite.

## Files

| file | what | sha256 |
|---|---|---|
| run.log | the logged run, at 2847df8 | 4dcac003df4625b50985ec3e96c412e8ce89ed08df259b830af1f94e32700474 |
| m12p4-p4-run.sh | its driver | 9173baa5f9f3ac94ac9cd5ea3172857163feff1a01a6fd287dcc98f67e869a62 |
| texts.py | the driver's checks of the documents against their records | 74fa811c866eb70fedfdfb46d230f7a90331112b79f39be9d0b748a16c0668e9 |
| functions.py | the driver's count of the cases by function | 036d4af04e718d5fdbd8d2bb735c270fbf6888011f83a7561add261aa208942f |
| apply-docs.py | applies the accepted note to the texts at 59d5e63, for texts.py | bd21482f1048cd1dd534771fc7ae69406a8c9d682be1f3f497d5ca1c37e6e896 |
| m12p4-p4-ironcalc-run.sh | the driver of the `ironcalc` run alone | 22fe68fc581dccef87a76b7d96eb9d4c3863ea6d947c20e98c2aca18f3aca3e7 |
| stop-report-dry1.md | the dry run's stop report, with the first independent check verbatim | b8d2199f66917a77b870c5cd808b295eacd9347934d56a6a94b447d3403c5139 |
| design-note.md | the note ruling W accepts, which apply-docs.py and texts.py read | 610f4755c4cd7425050ee45cffad6d245daa69633e9e65d7023bf98da6d0ba6c |
| budget-trial.txt | the section sizes of the trial with both manifests: the core probe and the zip-xml probe at 0.3.0, then at 0.4.0 | 7f016ad7bda4d6e4756679c73f74bdc5530493eaac18d3191719d01599fd7279 |
| ironcalc-load.txt | the machine's load during the `ironcalc` run alone | 785e058a8cbca4068186fbc70caf655a67fbab1f852d795c77b8f6e6c877d977 |
| independent-check-2.md | the independent check of the logged run | (in the commit message) |
| dry1-run.log | the dry run, at d9a9cb5 | eea7afa9f29eee1a85036d09888156ef36c7f7f0c0416782ac4c2eb3cb9cd163 |
| functions.txt | the cases of each of the 141 functions over Excel's three rounds, from the dry run (ruling W 3) | 531543e2f154773852531fed77ee58ef729c72e92563ad485c019fc3fa1d246c |
| ironcalc-run.log | the `ironcalc` comparison run alone, at 299ff15 | 4287111460918fce85c876d0a8c99e47686524084bb15054f5d07457f871384a |
| ironcalc-dry1-replaced.md | the dry run's `ironcalc` record, REPLACED | 5e693a5423fdf0b7776c45ac76bb209701012db28049642699cb73cf08ed79e6 |

The record of the run alone is
`records/compare-ironcalc-2026-12-25-299ff15.md`, sha256
5d7e9bdce15a8120c92761643e30269dc51ebe4dffb69f02316057f0ec2a1f06.

## The logged run (run.log)

It ran from 00:28:21Z to 00:41:32Z on 2026-12-25 in mode `logged`: 256 checks
and controls as expected, 0 not, 0 FINDING lines, script exit status 0.

- The gate: PASS for each of its nine steps (4768). Privacy over the 15
  commits: 0 findings (4764).
- Tests: 59 result lines and 2230 passed on the host (1829) and on i686
  (1839); emend-calc's library 352 on each (1830, 1840).
- msrv: both crates at 1.89 (2695).
- The sizes are the ones the pages cite: the core's budget 456360, 2392 under
  the ceiling (2644); `autofit` 103960 and 53856 (2654, 2655); `numfmt` 52528
  (2656); `cache` 11420 (2657); `emend-calc` 332940 and 481428 (2658, 2659).
- The counts over the 39: 1633 of the 1640 cells of the workbooks Excel wrote
  agree (3968), and 263043 of all 263528 (3969).
- Excel's three rounds read again: 872 cases, 828 agree, 21 differ, 23 refused
  (4149); the cases by function are functions.txt byte for byte (4296).
- Packaging: both crates package in an archive of HEAD, and the publish dry
  run of emend passes (4608, 4634).
- The documents: no text check is not as expected and no figure is a finding
  (4752).
- The `ironcalc` comparison is left out (ruling X 6); the pages are checked
  against its committed record.

The independent check found no wrong figure. It names places where the driver's
checks test less than they seem to; the exit status of the command that
packages both crates is one, printed as 0 and not checked. After it, this page
gained design-note.md, budget-trial.txt and ironcalc-load.txt, the words
"controls" and "comments and record script", and this paragraph.

## The dry run (dry1-run.log)

It ran from 23:41:26Z on 2026-12-24 to 00:05:23Z on 2026-12-25: 203 checks and
controls as expected, 0 not, 12 FINDING lines, script exit status 1. The
findings are five sizes that were not the ones the pages cited, and the seven
places in the README and `docs/measurements.md` that held them.

## The sizes at the 0.4.0 manifests

Section bytes, i686 musl, profile size, at d9a9cb5. "Before" is what the pages
cited.

| figure | before | the dry run | dry1-run.log |
|---|---|---|---|
| the core's budget, under the ceiling of 458752 | 456344, 2408 under | 456360, 2392 under | 3186 |
| `autofit` over the core probe | 103976 | 103960 | 3196 |
| `autofit` over a build that has `read` | 53872 | 53856 | 3197 |
| `numfmt` over a build that has `dates` | 52544 | 52528 | 3198 |
| `cache` | 11420 | 11420 | 3199 |
| `emend-calc` without `recalculate` | 332940 | 332940 | 3200 |
| `emend-calc` with `recalculate` | 481412 | 481428 | 3201 |

The manifests' change alone moves the budget by 16 bytes: in a trial beside
the dry run, one source built with the 0.3.0 manifests and with the 0.4.0
manifests gave core probes of 989560 and 989576
(budget-trial.txt). The cause of the other four
moves is untested.

## The ironcalc comparison

The dry run's rerun, `ironcalc-dry1-replaced.md`, is replaced: it ran beside
other work on a loaded machine, and its largest wall time is `ironcalc`'s, so
the pages would have held a time that may be raised to the other library's
cost (ruling X 2). The comparison ran once more, alone, from
2026-12-25T00:11:56Z to 00:23:13Z: 74 checks as expected, 0 not. The load over
1 minute was 0.20 at its start and 1.35 at its end, on 16 cores
(ironcalc-load.txt).

| run | commit | largest wall time | largest peak RSS |
|---|---|---|---|
| the first, `records/compare-ironcalc-2026-12-17-f7d5939.md` | f7d5939 | 3.04 s | 300452 kB |
| the dry run's, replaced | d9a9cb5 | 3.80 s | 300712 kB |
| the one the pages cite | 299ff15 | 2.97 s | 300512 kB |

Every count of the three is the same.
