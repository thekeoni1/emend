# ironcalc comparison, specs/0067 P1

## What the figures can and cannot say

ironcalc is a full calculation engine with a far larger function set than `emend-calc`. `emend-calc` computes 141 functions, 52 of them the ones this test corpus uses, after an edit, and leaves the rest of the file as it was. The corpus chose those 52 and calls none of the other 89, so the calculation figures below favour `emend-calc` (`specs/0067-ironcalc-comparison.md`, decision 2). `TODAY` and `NOW`: ironcalc reads the system clock on the run day named in the facts, while `calc-survey --whole` takes the day from each workbook; this difference in the day's source favours `emend-calc` too (planning's ruling A 2).

Written by `scripts/compare-ironcalc-record.py` from the run directories' summary and run files and calc-survey's totals (`specs/0067-ironcalc-comparison.md`, "The round trip" and "The values"). Counts, times and bytes only; ids, never a name. Each tool's output is compared with its input by `xlsx-diff`; the two tools' outputs are never compared with each other. Wall time and peak RSS are the process's own, as `scripts/passthrough-run.sh` measures them. Medians are over the rows that hold a value. A refusal (error), panic or timeout is a result, counted, not fixed and not retried.

## Facts

- mode: rerun, every step over all 39 workbooks, for the documents of 0.4.0 (specs/0071 ruling W 6)
- commit (the phase HEAD): d9a9cb564724fb02359887d152ac0518457bf40c
- ironcalc: 0.9.1, pinned exactly (=0.9.1); crates.io at the run: newest stable 0.9.1, newest of any kind 0.9.1
- tools/ironcalc-compare/Cargo.lock sha256: 17de317126ad4f4b5c0a84dc601ed469ca0bda3561cbd13eb4d359e6b1a169d7
- tools/ironcalc-compare/Cargo.toml sha256: 391040abaacb6130cd7afa5f74f04c6b63c803efa19b89a1e3195db0f09703b4
- tools/ironcalc-compare/src/main.rs sha256: f5f5a2f1c547fbe820788bbcb62ca63f8dec992411de0d687c9370b929182097
- root Cargo.lock sha256: 5505134d018a58a0fc019d8c01abba71e302e45daf0fdc5d4b9fecb0bb142975, equal to commit 0cb89dd, the last of specs/0071 P4 that touches crates/
- import arguments: locale "en", time zone "UTC", language "en" (ironcalc::import::load_from_xlsx); both in ironcalc's lists at the run
- round trip: load_from_xlsx then save_to_xlsx; no evaluation call
- values: load_from_xlsx, Model::evaluate once, each cell get_cell_formula gives
- run day (UTC), the day ironcalc read for TODAY and NOW: 2026-12-25
- settings: timeout 600 s and memory 4096 MiB for the round trips and the values runs; host, LibreOffice image localhost/emend-lo:25.2.3-2-deb13u6, lo-timeout 600 s
- emend-calc: calc-survey --whole at the phase HEAD, fresh
- refused workbooks (id, the call, the error variant ironcalc returned; ruling B 3): 75387404b8af import Zip
- rustc: rustc 1.98.1 (48a229cea 2026-09-01)
- C in the build: cc is in the tree only as a build dependency of iana-time-zone-haiku, for the Haiku target; not in this host build tree, and no Compiling line of the build names cc
- workbooks: 39 per round-trip run, 39 for the values; the second round-trip totals over 27 of the 27 ids of records/compare-m6p6-2026-10-24-d88f735.md

## Totals over all 39 workbooks of the corpus manifest

| op | tool | label | files | ok | error | timeout | panic | crash | identical | recompressed | changed | dropped | added | lo ok | lo fail | lo error | lo - | lo_in ok | lo_in fail | lo_in error | lo_in - | wall median s | wall largest s | peak RSS median kB | peak RSS largest kB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| roundtrip | emend | host | 39 | 39 | 0 | 0 | 0 | 0 | 1045 | 0 | 0 | 0 | 0 | 39 | 0 | 0 | 0 | 39 | 0 | 0 | 0 | 0.01 | 0.03 | 7928.00 | 8144 |
| roundtrip | ironcalc | ironcalc | 39 | 38 | 1 | 0 | 0 | 0 | 0 | 0 | 397 | 589 | 344 | 38 | 0 | 0 | 1 | 39 | 0 | 0 | 0 | 0.01 | 3.80 | 8936.00 | 300712 |

## Totals over the 27 workbooks of records/compare-m6p6-2026-10-24-d88f735.md

| op | tool | label | files | ok | error | timeout | panic | crash | identical | recompressed | changed | dropped | added | lo ok | lo fail | lo error | lo - | lo_in ok | lo_in fail | lo_in error | lo_in - | wall median s | wall largest s | peak RSS median kB | peak RSS largest kB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| roundtrip | emend | host | 27 | 27 | 0 | 0 | 0 | 0 | 870 | 0 | 0 | 0 | 0 | 27 | 0 | 0 | 0 | 27 | 0 | 0 | 0 | 0.01 | 0.03 | 7920.00 | 8100 |
| roundtrip | ironcalc | ironcalc | 27 | 26 | 1 | 0 | 0 | 0 | 0 | 0 | 280 | 531 | 246 | 26 | 0 | 0 | 1 | 27 | 0 | 0 | 0 | 0.01 | 3.80 | 9276.00 | 300712 |

## The values

Each formula cell `calc-survey --whole` reads, classed by `calc-survey --values` against the value the workbook cached, by the rule of `docs/measurements.md` ("Calculation"). ironcalc: agree, differ, absent (ironcalc holds no value for the cell), unread (the workbook's values were not written: ironcalc refused, panicked or timed out). emend-calc: the fresh `--whole` run's outcomes; kept, refused and stale cells have no computed value.

| workbooks | count | tool | read | agree | differ | absent | unread | kept | refused | stale |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| written by Excel | 17 | ironcalc 0.9.1 | 1640 | 892 | 533 | 0 | 215 | - | - | - |
| written by Excel | 17 | emend-calc | 1640 | 1633 | 3 | - | - | 2 | 2 | 0 |
| all | 39 | ironcalc 0.9.1 | 263528 | 262042 | 1271 | 0 | 215 | - | - | - |
| all | 39 | emend-calc | 263528 | 263043 | 175 | - | - | 277 | 3 | 30 |

ironcalc, beside the classes (all workbooks):

- `values.differ.error`: 588
- `values.differ.error_text`: 5
- `values.differ.fn.TODAY`: 68
- `values.differ.fn.NOW`: 0
- `values.extra`: 0
- `values.unread.refused`: 215
- `values.unread.panic`: 0
- `values.unread.timeout`: 0
- `values.unread.crash`: 0
- `values.unread.missing`: 0
- `values.unread.sheets_differ`: 0
- `values.unread.malformed`: 0

`values.differ.error` counts the cells where ironcalc gives an error and the cache holds none. `values.differ.fn.TODAY` and `.NOW` count the cells whose own formula calls the function; a cell that reads such a cell is not in those counts.

The cached value is the oracle for both tools: each tool's value is compared with the value the workbook's producer saved. Of the 39 workbooks, Excel wrote 17; 17 were written by another producer and 5 name no producer, and their cached values are what that producer saved, not Excel's.

## The cells that differ, split (planning's ruling B 2)

Each split is made the same way for both tools: ironcalc's values and `emend-calc`'s own, read by `calc-survey --values`. A differing cell is root when no formula cell it reads directly (by a reference, a name or a table) differs or is unread, and dependent when one does, so a dependent cell may differ only because what it reads differs. A reference made while the formula is evaluated (OFFSET, INDIRECT) is not an edge, so a cell that reads another only that way counts as root. Near means the two numbers agree to a relative 1e-9; far means they do not.

| workbooks | tool | differ | root | dependent | number near | number far |
| --- | --- | --- | --- | --- | --- | --- |
| written by Excel | ironcalc 0.9.1 | 533 | 85 | 448 | 0 | 79 |
| written by Excel | emend-calc | 3 | 3 | 0 | 0 | 0 |
| all | ironcalc 0.9.1 | 1271 | 508 | 763 | 347 | 174 |
| all | emend-calc | 175 | 145 | 30 | 131 | 1 |

Cells whose workbook's graph was not built (too many edges), neither root nor dependent: 0.

By the pair of types, the cache's and the tool's (a column for each pair counted):

| workbooks | tool | error / error | number / boolean | number / error | number / number | text / error | text / text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| written by Excel | ironcalc 0.9.1 | 25 | 0 | 364 | 79 | 58 | 7 |
| written by Excel | emend-calc | 0 | 0 | 0 | 0 | 3 | 0 |
| all | ironcalc 0.9.1 | 25 | 40 | 519 | 521 | 69 | 97 |
| all | emend-calc | 0 | 40 | 0 | 132 | 3 | 0 |

The root cells by each listed standard function the formula calls; `unlisted` when it calls a function outside the list, `none` when it calls none, `unparsed` when it does not parse. A cell that calls two functions counts under both, so a row's counts can add up to more than its root cells. The counts name what a formula calls, which is not proof of the cause of the difference.

| function | Excel: ironcalc 0.9.1 | Excel: emend-calc | all: ironcalc 0.9.1 | all: emend-calc |
| --- | --- | --- | --- | --- |
| AVERAGE | 0 | 0 | 1 | 1 |
| DATE | 24 | 0 | 114 | 0 |
| FALSE | 0 | 0 | 14 | 14 |
| IFERROR | 0 | 0 | 106 | 88 |
| LARGE | 0 | 0 | 4 | 0 |
| NETWORKDAYS | 0 | 0 | 2 | 0 |
| PMT | 0 | 0 | 2 | 0 |
| SUBTOTAL | 0 | 0 | 1 | 1 |
| SUM | 2 | 0 | 6 | 4 |
| TEXT | 2 | 0 | 92 | 0 |
| TODAY | 68 | 0 | 68 | 0 |
| TRUE | 0 | 0 | 26 | 26 |
| YEAR | 25 | 0 | 115 | 0 |
| none | 15 | 3 | 23 | 11 |
| unlisted | 0 | 0 | 93 | 0 |

## The runs

| op | tool | label | run directory | commit | timeout s | memory MiB | lo timeout s | tool sha256 | xlsx-diff sha256 | tool args | started | ended |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| roundtrip | emend | host | 2026-12-24-d9a9cb5-0071p4-rerun-roundtrip-emend | d9a9cb564724fb02359887d152ac0518457bf40c | 600 | 4096 | 600 | de122c9bfeb3cdcbf5d962301cebd6b081058f8f0e1a2472453ce9e74d63cab3 | 1445523df9522bff56d4f0e03d7bde2ab333bac294020da256de42c01ef71f6b | - | 2026-12-24T23:55:01Z | 2026-12-25T00:00:24Z |
| roundtrip | ironcalc | ironcalc | 2026-12-24-d9a9cb5-0071p4-rerun-roundtrip-ironcalc | d9a9cb564724fb02359887d152ac0518457bf40c | 600 | 4096 | 600 | 2c48a872d97c9dfe7afb6a39bc0c3ea53965fcd87c0bfa4e1e3087f3103bcb25 | 1445523df9522bff56d4f0e03d7bde2ab333bac294020da256de42c01ef71f6b | roundtrip | 2026-12-25T00:00:24Z | 2026-12-25T00:04:47Z |

## Every workbook, every run

| id | in subset | op | tool | outcome | exit | wall s | peak RSS kB | identical | recompressed | changed | dropped | added | lo | lo_in |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 054df34b1472 | yes | roundtrip | emend | ok | 0 | 0.01 | 7888 | 25 | 0 | 0 | 0 | 0 | ok | ok |
| 054df34b1472 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 9528 | 0 | 0 | 15 | 10 | 8 | ok | ok |
| 0d7a34c16e9d | no | roundtrip | emend | ok | 0 | 0.01 | 7784 | 10 | 0 | 0 | 0 | 0 | ok | ok |
| 0d7a34c16e9d | no | roundtrip | ironcalc | ok | 0 | 0.00 | 8148 | 0 | 0 | 10 | 0 | 7 | ok | ok |
| 0fbf4e5e3be9 | yes | roundtrip | emend | ok | 0 | 0.01 | 7888 | 21 | 0 | 0 | 0 | 0 | ok | ok |
| 0fbf4e5e3be9 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 9104 | 0 | 0 | 11 | 10 | 7 | ok | ok |
| 15205770ae5c | no | roundtrip | emend | ok | 0 | 0.01 | 8144 | 15 | 0 | 0 | 0 | 0 | ok | ok |
| 15205770ae5c | no | roundtrip | ironcalc | ok | 0 | 0.01 | 8936 | 0 | 0 | 8 | 7 | 9 | ok | ok |
| 16c3be622455 | yes | roundtrip | emend | ok | 0 | 0.01 | 7936 | 13 | 0 | 0 | 0 | 0 | ok | ok |
| 16c3be622455 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 9088 | 0 | 0 | 12 | 1 | 7 | ok | ok |
| 18d1e8ba72b5 | yes | roundtrip | emend | ok | 0 | 0.01 | 7908 | 82 | 0 | 0 | 0 | 0 | ok | ok |
| 18d1e8ba72b5 | yes | roundtrip | ironcalc | ok | 0 | 0.02 | 10012 | 0 | 0 | 8 | 74 | 22 | ok | ok |
| 2adafe76df11 | no | roundtrip | emend | ok | 0 | 0.01 | 7996 | 9 | 0 | 0 | 0 | 0 | ok | ok |
| 2adafe76df11 | no | roundtrip | ironcalc | ok | 0 | 0.00 | 8348 | 0 | 0 | 9 | 0 | 8 | ok | ok |
| 3084c0591814 | yes | roundtrip | emend | ok | 0 | 0.01 | 7992 | 48 | 0 | 0 | 0 | 0 | ok | ok |
| 3084c0591814 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 9836 | 0 | 0 | 8 | 40 | 11 | ok | ok |
| 40d747fb5d9e | yes | roundtrip | emend | ok | 0 | 0.01 | 7928 | 28 | 0 | 0 | 0 | 0 | ok | ok |
| 40d747fb5d9e | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 8668 | 0 | 0 | 8 | 20 | 10 | ok | ok |
| 453a166dcdfe | no | roundtrip | emend | ok | 0 | 0.02 | 7900 | 24 | 0 | 0 | 0 | 0 | ok | ok |
| 453a166dcdfe | no | roundtrip | ironcalc | ok | 0 | 0.02 | 9672 | 0 | 0 | 9 | 15 | 9 | ok | ok |
| 495c7b79b183 | no | roundtrip | emend | ok | 0 | 0.01 | 7920 | 22 | 0 | 0 | 0 | 0 | ok | ok |
| 495c7b79b183 | no | roundtrip | ironcalc | ok | 0 | 0.01 | 8512 | 0 | 0 | 11 | 11 | 7 | ok | ok |
| 4bd861696651 | no | roundtrip | emend | ok | 0 | 0.01 | 8068 | 11 | 0 | 0 | 0 | 0 | ok | ok |
| 4bd861696651 | no | roundtrip | ironcalc | ok | 0 | 0.01 | 8240 | 0 | 0 | 10 | 1 | 7 | ok | ok |
| 63e820d98612 | yes | roundtrip | emend | ok | 0 | 0.01 | 7900 | 11 | 0 | 0 | 0 | 0 | ok | ok |
| 63e820d98612 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 8520 | 0 | 0 | 11 | 0 | 7 | ok | ok |
| 6778a242d1f9 | yes | roundtrip | emend | ok | 0 | 0.01 | 7896 | 43 | 0 | 0 | 0 | 0 | ok | ok |
| 6778a242d1f9 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 9428 | 0 | 0 | 8 | 35 | 13 | ok | ok |
| 6e0be3d0f2b1 | no | roundtrip | emend | ok | 0 | 0.02 | 7992 | 20 | 0 | 0 | 0 | 0 | ok | ok |
| 6e0be3d0f2b1 | no | roundtrip | ironcalc | ok | 0 | 0.03 | 9684 | 0 | 0 | 14 | 6 | 10 | ok | ok |
| 7055450ada76 | no | roundtrip | emend | ok | 0 | 0.02 | 7976 | 12 | 0 | 0 | 0 | 0 | ok | ok |
| 7055450ada76 | no | roundtrip | ironcalc | ok | 0 | 0.01 | 8360 | 0 | 0 | 9 | 3 | 8 | ok | ok |
| 75387404b8af | yes | roundtrip | emend | ok | 0 | 0.01 | 7892 | 59 | 0 | 0 | 0 | 0 | ok | ok |
| 75387404b8af | yes | roundtrip | ironcalc | error | 2 | 0.02 | 7980 | - | - | - | - | - | - | ok |
| 7935c5119065 | yes | roundtrip | emend | ok | 0 | 0.01 | 8000 | 51 | 0 | 0 | 0 | 0 | ok | ok |
| 7935c5119065 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 9276 | 0 | 0 | 8 | 43 | 12 | ok | ok |
| 80adab651c77 | yes | roundtrip | emend | ok | 0 | 0.02 | 7920 | 16 | 0 | 0 | 0 | 0 | ok | ok |
| 80adab651c77 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 9472 | 0 | 0 | 13 | 3 | 7 | ok | ok |
| 885819a9642e | yes | roundtrip | emend | ok | 0 | 0.02 | 7896 | 22 | 0 | 0 | 0 | 0 | ok | ok |
| 885819a9642e | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 9048 | 0 | 0 | 11 | 11 | 7 | ok | ok |
| 8aaebea134fb | yes | roundtrip | emend | ok | 0 | 0.02 | 7992 | 98 | 0 | 0 | 0 | 0 | ok | ok |
| 8aaebea134fb | yes | roundtrip | ironcalc | ok | 0 | 0.02 | 10256 | 0 | 0 | 8 | 90 | 16 | ok | ok |
| 90a5b01f9541 | no | roundtrip | emend | ok | 0 | 0.01 | 7776 | 11 | 0 | 0 | 0 | 0 | ok | ok |
| 90a5b01f9541 | no | roundtrip | ironcalc | ok | 0 | 0.01 | 8572 | 0 | 0 | 9 | 2 | 10 | ok | ok |
| 9132ce5303d8 | yes | roundtrip | emend | ok | 0 | 0.03 | 7932 | 10 | 0 | 0 | 0 | 0 | ok | ok |
| 9132ce5303d8 | yes | roundtrip | ironcalc | ok | 0 | 3.01 | 282256 | 0 | 0 | 10 | 0 | 7 | ok | ok |
| 91d2bdffa46a | no | roundtrip | emend | ok | 0 | 0.01 | 7972 | 11 | 0 | 0 | 0 | 0 | ok | ok |
| 91d2bdffa46a | no | roundtrip | ironcalc | ok | 0 | 0.01 | 8396 | 0 | 0 | 8 | 3 | 9 | ok | ok |
| 9956034c4326 | no | roundtrip | emend | ok | 0 | 0.01 | 7772 | 13 | 0 | 0 | 0 | 0 | ok | ok |
| 9956034c4326 | no | roundtrip | ironcalc | ok | 0 | 0.00 | 8400 | 0 | 0 | 10 | 3 | 7 | ok | ok |
| 9ada43d71c80 | yes | roundtrip | emend | ok | 0 | 0.02 | 7708 | 19 | 0 | 0 | 0 | 0 | ok | ok |
| 9ada43d71c80 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 8708 | 0 | 0 | 14 | 5 | 8 | ok | ok |
| 9de2ee20fc6a | no | roundtrip | emend | ok | 0 | 0.02 | 8028 | 17 | 0 | 0 | 0 | 0 | ok | ok |
| 9de2ee20fc6a | no | roundtrip | ironcalc | ok | 0 | 0.01 | 8300 | 0 | 0 | 10 | 7 | 7 | ok | ok |
| a72460f992a8 | yes | roundtrip | emend | ok | 0 | 0.01 | 7988 | 12 | 0 | 0 | 0 | 0 | ok | ok |
| a72460f992a8 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 8528 | 0 | 0 | 11 | 1 | 7 | ok | ok |
| ab0e6a529465 | yes | roundtrip | emend | ok | 0 | 0.03 | 8100 | 11 | 0 | 0 | 0 | 0 | ok | ok |
| ab0e6a529465 | yes | roundtrip | ironcalc | ok | 0 | 3.80 | 300712 | 0 | 0 | 10 | 1 | 7 | ok | ok |
| ae7e17525a35 | yes | roundtrip | emend | ok | 0 | 0.01 | 8068 | 12 | 0 | 0 | 0 | 0 | ok | ok |
| ae7e17525a35 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 9308 | 0 | 0 | 12 | 0 | 7 | ok | ok |
| bdfe649d5b97 | yes | roundtrip | emend | ok | 0 | 0.01 | 7828 | 21 | 0 | 0 | 0 | 0 | ok | ok |
| bdfe649d5b97 | yes | roundtrip | ironcalc | ok | 0 | 0.00 | 8276 | 0 | 0 | 11 | 10 | 7 | ok | ok |
| d8245b84086f | yes | roundtrip | emend | ok | 0 | 0.01 | 7872 | 15 | 0 | 0 | 0 | 0 | ok | ok |
| d8245b84086f | yes | roundtrip | ironcalc | ok | 0 | 0.02 | 9300 | 0 | 0 | 13 | 2 | 7 | ok | ok |
| ed2fbd304d51 | yes | roundtrip | emend | ok | 0 | 0.01 | 7856 | 18 | 0 | 0 | 0 | 0 | ok | ok |
| ed2fbd304d51 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 8732 | 0 | 0 | 14 | 4 | 8 | ok | ok |
| ed4c55f07c69 | yes | roundtrip | emend | ok | 0 | 0.01 | 7708 | 24 | 0 | 0 | 0 | 0 | ok | ok |
| ed4c55f07c69 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 8916 | 0 | 0 | 8 | 16 | 11 | ok | ok |
| f2ba081da509 | yes | roundtrip | emend | ok | 0 | 0.02 | 7972 | 22 | 0 | 0 | 0 | 0 | ok | ok |
| f2ba081da509 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 8388 | 0 | 0 | 11 | 11 | 7 | ok | ok |
| f3a462783621 | yes | roundtrip | emend | ok | 0 | 0.01 | 8036 | 71 | 0 | 0 | 0 | 0 | ok | ok |
| f3a462783621 | yes | roundtrip | ironcalc | ok | 0 | 0.05 | 11856 | 0 | 0 | 8 | 63 | 13 | ok | ok |
| f56906d42e0a | yes | roundtrip | emend | ok | 0 | 0.01 | 7980 | 18 | 0 | 0 | 0 | 0 | ok | ok |
| f56906d42e0a | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 8696 | 0 | 0 | 14 | 4 | 8 | ok | ok |
| f8459281d739 | yes | roundtrip | emend | ok | 0 | 0.01 | 7860 | 26 | 0 | 0 | 0 | 0 | ok | ok |
| f8459281d739 | yes | roundtrip | ironcalc | ok | 0 | 0.01 | 9704 | 0 | 0 | 15 | 11 | 8 | ok | ok |
| f9efcac9808f | yes | roundtrip | emend | ok | 0 | 0.01 | 7984 | 74 | 0 | 0 | 0 | 0 | ok | ok |
| f9efcac9808f | yes | roundtrip | ironcalc | ok | 0 | 0.02 | 10268 | 0 | 0 | 8 | 66 | 14 | ok | ok |

## The program's dependency tree and its licences

Every package of `tools/ironcalc-compare/Cargo.lock` for every target, from `cargo metadata`; "host" yes for a package in this host's build tree (`cargo tree -e normal,build`).

| package | version | licence | host |
| --- | --- | --- | --- |
| aho-corasick | 1.1.5 | Unlicense OR MIT | yes |
| android_system_properties | 0.1.7 | MIT OR Apache-2.0 | no |
| approx | 0.5.1 | Apache-2.0 | yes |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | no |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | yes |
| bitcode | 0.6.9 | MIT OR Apache-2.0 | yes |
| bitcode_derive | 0.6.9 | MIT OR Apache-2.0 | yes |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | no |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | yes |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | yes |
| cc | 1.14.0 | MIT OR Apache-2.0 | no |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | yes |
| cfg_aliases | 0.2.2 | MIT | no |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 | yes |
| chrono | 0.4.46 | MIT OR Apache-2.0 | yes |
| chrono-tz | 0.10.4 | MIT OR Apache-2.0 | yes |
| constant_time_eq | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | yes |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | no |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | yes |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | yes |
| csv | 1.4.0 | Unlicense/MIT | yes |
| csv-core | 0.1.13 | Unlicense/MIT | yes |
| either | 1.19.0 | MIT OR Apache-2.0 | yes |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | yes |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | no |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | yes |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | no |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | no |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | no |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | yes |
| glam | 0.34.3 | MIT OR Apache-2.0 | no |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | yes |
| iana-time-zone | 0.1.65 | MIT OR Apache-2.0 | yes |
| iana-time-zone-haiku | 0.1.2 | MIT OR Apache-2.0 | no |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | yes |
| ironcalc | 0.9.1 | MIT OR Apache-2.0 | yes |
| ironcalc_base | 0.9.1 | MIT OR Apache-2.0 | yes |
| itertools | 0.15.0 | MIT OR Apache-2.0 | yes |
| itoa | 1.0.19 | MIT OR Apache-2.0 | yes |
| js-sys | 0.3.107 | MIT OR Apache-2.0 | no |
| libc | 0.2.191 | MIT OR Apache-2.0 | yes |
| libm | 0.2.16 | MIT | yes |
| log | 0.4.35 | MIT OR Apache-2.0 | yes |
| memchr | 2.8.4 | Unlicense OR MIT | yes |
| nix | 0.32.0 | MIT | no |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | yes |
| phf | 0.12.1 | MIT | yes |
| phf_shared | 0.12.1 | MIT | yes |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | no |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | yes |
| quick-xml | 0.42.0 | MIT | yes |
| quote | 1.0.47 | MIT OR Apache-2.0 | yes |
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | no |
| rand | 0.10.5 | MIT OR Apache-2.0 | yes |
| rand_core | 0.10.1 | MIT OR Apache-2.0 | yes |
| regex | 1.13.2 | MIT OR Apache-2.0 | yes |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | yes |
| regex-lite | 0.1.9 | MIT OR Apache-2.0 | no |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | yes |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | yes |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | yes |
| serde | 1.0.230 | MIT OR Apache-2.0 | yes |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | yes |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | yes |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | yes |
| shlex | 2.0.1 | MIT OR Apache-2.0 | no |
| simd-adler32 | 0.3.10 | MIT | yes |
| siphasher | 1.0.5 | MIT OR Apache-2.0 | yes |
| slab | 0.4.12 | MIT | no |
| statrs | 0.19.1 | MIT | yes |
| syn | 2.0.119 | MIT OR Apache-2.0 | yes |
| syn | 3.0.10 | MIT OR Apache-2.0 | yes |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | yes |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | yes |
| typed-path | 0.13.0 | MIT OR Apache-2.0 | yes |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | yes |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 | no |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 | no |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 | no |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 | no |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | no |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | no |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | no |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | no |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | no |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | no |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | no |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | yes |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT | yes |
| zip | 9.9.0 | MIT | yes |
| zlib-rs | 0.6.10 | Zlib | yes |
| zmij | 1.0.23 | MIT | yes |
| zopfli | 0.8.4 | Apache-2.0 | yes |
