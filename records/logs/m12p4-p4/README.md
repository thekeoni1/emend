# M12 part 4 P4: the release run of 0.4.0 (specs/0071)

The record of P4 up to its logged run, which has not run yet and will extend
this page: the dry run at d9a9cb5 and the `ironcalc` comparison run again,
under planning's rulings W, X and Y of
`specs/0071-excel-check-and-release-0-4-0.md`.

## Files

| file | what | sha256 |
|---|---|---|
| dry1-run.log | the dry run, at d9a9cb5 | eea7afa9f29eee1a85036d09888156ef36c7f7f0c0416782ac4c2eb3cb9cd163 |
| functions.txt | the cases of each of the 141 functions over Excel's three rounds, from the dry run (ruling W 3) | 531543e2f154773852531fed77ee58ef729c72e92563ad485c019fc3fa1d246c |
| ironcalc-run.log | the `ironcalc` comparison run alone, at 299ff15 | 4287111460918fce85c876d0a8c99e47686524084bb15054f5d07457f871384a |
| ironcalc-dry1-replaced.md | the dry run's `ironcalc` record, REPLACED | 5e693a5423fdf0b7776c45ac76bb209701012db28049642699cb73cf08ed79e6 |

The record of the run alone is
`records/compare-ironcalc-2026-12-25-299ff15.md`, sha256
5d7e9bdce15a8120c92761643e30269dc51ebe4dffb69f02316057f0ec2a1f06.

## The dry run (dry1-run.log)

It ran from 23:41:26Z on 2026-12-24 to 00:05:23Z on 2026-12-25: 203 checks as
expected, 0 not, 12 FINDING lines, script exit status 1. The findings are five
sizes that were not the ones the pages cited, and the seven places in the
README and `docs/measurements.md` that held them.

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
manifests gave core probes of 989560 and 989576. The cause of the other four
moves is untested.

## The ironcalc comparison

The dry run's rerun, `ironcalc-dry1-replaced.md`, is replaced: it ran beside
other work on a loaded machine, and its largest wall time is `ironcalc`'s, so
the pages would have held a time that may be raised to the other library's
cost (ruling X 2). The comparison ran once more, alone, from
2026-12-25T00:11:56Z to 00:23:13Z: 74 checks as expected, 0 not. The load over
1 minute was 0.20 at its start and 1.35 at its end, on 16 cores.

| run | commit | largest wall time | largest peak RSS |
|---|---|---|---|
| the first, `records/compare-ironcalc-2026-12-17-f7d5939.md` | f7d5939 | 3.04 s | 300452 kB |
| the dry run's, replaced | d9a9cb5 | 3.80 s | 300712 kB |
| the one the pages cite | 299ff15 | 2.97 s | 300512 kB |

Every count of the three is the same.
