# office_oxide comparison, specs/0067 P1b

Written by `scripts/compare-office-oxide-record.py` from the run directories' summary and run files (`specs/0067-ironcalc-comparison.md`, Amendment 1 and planning's ruling D). Counts, times and bytes only; ids, never a name. Each tool's output is compared with its input by `xlsx-diff`; the two tools' outputs are never compared with each other. Wall time and peak RSS are the process's own, as `scripts/passthrough-run.sh` measures them. Medians are over the rows that hold a value. A refusal (error), panic or timeout is a result, counted, not fixed and not retried.

## What the library says its save does, and what its source does

The documentation says: "EditableDocument runs read-modify-write while preserving every unmodified OPC part (images, charts, styles, relationships) verbatim." (office.oxide.fyi, `/docs/getting-started/rust`, its section "Editing"), and "The document is loaded in its entirety (all OPC parts) so that unmodified parts are preserved verbatim on save." (docs.rs, `office_oxide::edit::EditableDocument`, 0.1.17).

The rest of this section is the implementing session's reading of the 0.1.17 source (`src/core/editable.rs` and `src/core/opc.rs`), not a measurement; the tables below are the measurement. Opening reads every zip entry into memory except directories, `[Content_Types].xml` and the relationships parts, and an XML part not in UTF-8 is transcoded to UTF-8 as it is read. Saving writes a new archive: every part's bytes in name order, each compressed with Deflate; each part's relationships, `_rels/.rels` and `[Content_Types].xml` serialised again from the parsed model; a relationships part whose source part is not in the package is not written. Nothing here is a conclusion about the figures.

The edit (planning's ruling D 1 and 2): the cells of the `edit` op of `scripts/openpyxl-ops.py`, 42.5 in column A, "emend compare" in B and true in C of the row below M, written with `EditableDocument::set_cell` and `save`. The first worksheet and M are found by one read with the library's own reader, `office_oxide::xlsx::XlsxDocument::open`: the first sheet of kind worksheet, and M the largest row number among its rows. That read writes nothing. M can differ from openpyxl's `max_row` where a row holds no cell.

## Facts

- mode: logged
- commit (the phase HEAD): df824418d9c0c6c679c3a620822890808d45c9d7
- office_oxide: 0.1.17, pinned exactly (=0.1.17), default features (none); crates.io at the run: newest stable 0.1.17, newest of any kind 0.1.17
- tools/office-oxide-roundtrip/Cargo.lock sha256: 3bdb1536547d4d028a9722e7cbc659f86501af5396a39825a8187baac1d2c024
- tools/office-oxide-roundtrip/Cargo.toml sha256: 1bd5f6620d08177208004ce508a27c08d6e1cc36149869ed0180c0e218ecc0ae
- tools/office-oxide-roundtrip/src/main.rs sha256: 27c45fa47a4189b4d1969ae7ab74eb08d47ab25c21ee0966179267319699e0e1
- root Cargo.lock sha256: f094e5b8857f8b092216cc59378052e8844ed877869c2e26970983585343e63d, equal to the ruling D doc commit 839c78a
- office_oxide roundtrip: EditableDocument::open, then save; no call between them
- office_oxide edit: XlsxDocument::open to find the first worksheet and M (the sheet mapping checked); EditableDocument::open; set_cell for 42.5 in (M+1, A), "emend compare" in (M+1, B), true in (M+1, C), as the edit op of scripts/openpyxl-ops.py; save
- emend edit: emend-copy --edit-sample, as records/compare-m6p6-2026-10-24-d88f735.md ran it
- settings: timeout 600 s and memory 4096 MiB, as the openpyxl comparison ran, for all four runs; host, LibreOffice image localhost/emend-lo:25.2.3-2-deb13u6, lo-timeout 600 s
- rustc: rustc 1.98.1 (48a229cea 2026-09-01)
- C in the build: no cc, cmake or bindgen in the tree for any target; office_oxide has no build script; no Compiling line of the build names cc
- workbooks: 39 per run; the second totals over 27 of the 27 ids of records/compare-m6p6-2026-10-24-d88f735.md

## Totals over all 39 workbooks of the corpus manifest

| op | tool | label | files | ok | error | timeout | panic | crash | identical | recompressed | changed | dropped | added | lo ok | lo fail | lo error | lo - | lo_in ok | lo_in fail | lo_in error | lo_in - | wall median s | wall largest s | peak RSS median kB | peak RSS largest kB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| roundtrip | emend | host | 39 | 39 | 0 | 0 | 0 | 0 | 1045 | 0 | 0 | 0 | 0 | 39 | 0 | 0 | 0 | 39 | 0 | 0 | 0 | 0.01 | 0.03 | 8060.00 | 8236 |
| edit | emend | host | 39 | 39 | 0 | 0 | 0 | 0 | 1006 | 0 | 39 | 0 | 0 | 39 | 0 | 0 | 0 | 39 | 0 | 0 | 0 | 0.01 | 4.16 | 8072.00 | 8252 |
| roundtrip | office_oxide | office-oxide | 39 | 39 | 0 | 0 | 0 | 0 | 2 | 745 | 298 | 0 | 0 | 39 | 0 | 0 | 0 | 39 | 0 | 0 | 0 | 0.01 | 0.87 | 8088.00 | 69788 |
| edit | office_oxide | office-oxide | 39 | 39 | 0 | 0 | 0 | 0 | 2 | 706 | 337 | 0 | 0 | 39 | 0 | 0 | 0 | 39 | 0 | 0 | 0 | 0.01 | 2.07 | 8068.00 | 263952 |

## Totals over the 27 workbooks of records/compare-m6p6-2026-10-24-d88f735.md

| op | tool | label | files | ok | error | timeout | panic | crash | identical | recompressed | changed | dropped | added | lo ok | lo fail | lo error | lo - | lo_in ok | lo_in fail | lo_in error | lo_in - | wall median s | wall largest s | peak RSS median kB | peak RSS largest kB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| roundtrip | emend | host | 27 | 27 | 0 | 0 | 0 | 0 | 870 | 0 | 0 | 0 | 0 | 27 | 0 | 0 | 0 | 27 | 0 | 0 | 0 | 0.01 | 0.03 | 8064.00 | 8236 |
| edit | emend | host | 27 | 27 | 0 | 0 | 0 | 0 | 843 | 0 | 27 | 0 | 0 | 27 | 0 | 0 | 0 | 27 | 0 | 0 | 0 | 0.01 | 4.16 | 8072.00 | 8244 |
| roundtrip | office_oxide | office-oxide | 27 | 27 | 0 | 0 | 0 | 0 | 2 | 625 | 243 | 0 | 0 | 27 | 0 | 0 | 0 | 27 | 0 | 0 | 0 | 0.01 | 0.87 | 8080.00 | 69788 |
| edit | office_oxide | office-oxide | 27 | 27 | 0 | 0 | 0 | 0 | 2 | 598 | 270 | 0 | 0 | 27 | 0 | 0 | 0 | 27 | 0 | 0 | 0 | 0.01 | 2.07 | 8068.00 | 263952 |

## The changed entries, split by part

Each changed count of the totals above, split by the entry's name (planning's ruling E): the content types part `[Content_Types].xml`; the relationships parts, whose names end `.rels`; every other part. A changed entry's uncompressed bytes differ from the input's; a recompressed one holds the same uncompressed bytes under other compression.

Over all 39 workbooks:

| op | tool | label | files | changed | content types | relationships | other |
| --- | --- | --- | --- | --- | --- | --- | --- |
| roundtrip | emend | host | 39 | 0 | 0 | 0 | 0 |
| edit | emend | host | 39 | 39 | 0 | 0 | 39 |
| roundtrip | office_oxide | office-oxide | 39 | 298 | 39 | 259 | 0 |
| edit | office_oxide | office-oxide | 39 | 337 | 39 | 259 | 39 |

Over the 27 workbooks of records/compare-m6p6-2026-10-24-d88f735.md:

| op | tool | label | files | changed | content types | relationships | other |
| --- | --- | --- | --- | --- | --- | --- | --- |
| roundtrip | emend | host | 27 | 0 | 0 | 0 | 0 |
| edit | emend | host | 27 | 27 | 0 | 0 | 27 |
| roundtrip | office_oxide | office-oxide | 27 | 243 | 27 | 216 | 0 |
| edit | office_oxide | office-oxide | 27 | 270 | 27 | 216 | 27 |

## The runs

| op | tool | label | run directory | commit | timeout s | memory MiB | lo timeout s | tool sha256 | xlsx-diff sha256 | tool args | started | ended |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| roundtrip | emend | host | 2026-12-17-df82441-0067-logged-roundtrip-emend | df824418d9c0c6c679c3a620822890808d45c9d7 | 600 | 4096 | 600 | a887b8f4c327c303351fa5e258e48506f31b569e668c01a9a31cc059b79f5f29 | 1445523df9522bff56d4f0e03d7bde2ab333bac294020da256de42c01ef71f6b | - | 2026-12-17T19:05:53Z | 2026-12-17T19:09:29Z |
| edit | emend | host | 2026-12-17-df82441-0067-logged-edit-emend | df824418d9c0c6c679c3a620822890808d45c9d7 | 600 | 4096 | 600 | a887b8f4c327c303351fa5e258e48506f31b569e668c01a9a31cc059b79f5f29 | 1445523df9522bff56d4f0e03d7bde2ab333bac294020da256de42c01ef71f6b | --edit-sample | 2026-12-17T19:09:29Z | 2026-12-17T19:13:24Z |
| roundtrip | office_oxide | office-oxide | 2026-12-17-df82441-0067-logged-roundtrip-office_oxide | df824418d9c0c6c679c3a620822890808d45c9d7 | 600 | 4096 | 600 | 26b2d00dfca3a89480f681b3deb743776987dd885dd4f32786d48d4ed1e4c9cb | 1445523df9522bff56d4f0e03d7bde2ab333bac294020da256de42c01ef71f6b | roundtrip | 2026-12-17T19:13:24Z | 2026-12-17T19:17:04Z |
| edit | office_oxide | office-oxide | 2026-12-17-df82441-0067-logged-edit-office_oxide | df824418d9c0c6c679c3a620822890808d45c9d7 | 600 | 4096 | 600 | 26b2d00dfca3a89480f681b3deb743776987dd885dd4f32786d48d4ed1e4c9cb | 1445523df9522bff56d4f0e03d7bde2ab333bac294020da256de42c01ef71f6b | edit | 2026-12-17T19:17:04Z | 2026-12-17T19:20:57Z |

## Every workbook, every run

| id | in subset | op | tool | outcome | exit | wall s | peak RSS kB | identical | recompressed | changed | dropped | added | lo | lo_in |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 054df34b1472 | yes | roundtrip | emend | ok | 0 | 0.01 | 8236 | 25 | 0 | 0 | 0 | 0 | ok | ok |
| 054df34b1472 | yes | edit | emend | ok | 0 | 0.01 | 8092 | 24 | 0 | 1 | 0 | 0 | ok | ok |
| 054df34b1472 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8164 | 0 | 17 | 8 | 0 | 0 | ok | ok |
| 054df34b1472 | yes | edit | office_oxide | ok | 0 | 0.01 | 8012 | 0 | 16 | 9 | 0 | 0 | ok | ok |
| 0d7a34c16e9d | no | roundtrip | emend | ok | 0 | 0.01 | 8060 | 10 | 0 | 0 | 0 | 0 | ok | ok |
| 0d7a34c16e9d | no | edit | emend | ok | 0 | 0.01 | 7740 | 9 | 0 | 1 | 0 | 0 | ok | ok |
| 0d7a34c16e9d | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8148 | 0 | 7 | 3 | 0 | 0 | ok | ok |
| 0d7a34c16e9d | no | edit | office_oxide | ok | 0 | 0.01 | 7964 | 0 | 6 | 4 | 0 | 0 | ok | ok |
| 0fbf4e5e3be9 | yes | roundtrip | emend | ok | 0 | 0.01 | 8064 | 21 | 0 | 0 | 0 | 0 | ok | ok |
| 0fbf4e5e3be9 | yes | edit | emend | ok | 0 | 0.01 | 8072 | 20 | 0 | 1 | 0 | 0 | ok | ok |
| 0fbf4e5e3be9 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8244 | 0 | 14 | 7 | 0 | 0 | ok | ok |
| 0fbf4e5e3be9 | yes | edit | office_oxide | ok | 0 | 0.01 | 8060 | 0 | 13 | 8 | 0 | 0 | ok | ok |
| 15205770ae5c | no | roundtrip | emend | ok | 0 | 0.01 | 7972 | 15 | 0 | 0 | 0 | 0 | ok | ok |
| 15205770ae5c | no | edit | emend | ok | 0 | 0.01 | 8108 | 14 | 0 | 1 | 0 | 0 | ok | ok |
| 15205770ae5c | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8068 | 0 | 11 | 4 | 0 | 0 | ok | ok |
| 15205770ae5c | no | edit | office_oxide | ok | 0 | 0.01 | 8196 | 0 | 10 | 5 | 0 | 0 | ok | ok |
| 16c3be622455 | yes | roundtrip | emend | ok | 0 | 0.01 | 8188 | 13 | 0 | 0 | 0 | 0 | ok | ok |
| 16c3be622455 | yes | edit | emend | ok | 0 | 0.01 | 8040 | 12 | 0 | 1 | 0 | 0 | ok | ok |
| 16c3be622455 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 7956 | 0 | 10 | 3 | 0 | 0 | ok | ok |
| 16c3be622455 | yes | edit | office_oxide | ok | 0 | 0.01 | 7980 | 0 | 9 | 4 | 0 | 0 | ok | ok |
| 18d1e8ba72b5 | yes | roundtrip | emend | ok | 0 | 0.01 | 8128 | 82 | 0 | 0 | 0 | 0 | ok | ok |
| 18d1e8ba72b5 | yes | edit | emend | ok | 0 | 0.01 | 7984 | 81 | 0 | 1 | 0 | 0 | ok | ok |
| 18d1e8ba72b5 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8108 | 0 | 60 | 22 | 0 | 0 | ok | ok |
| 18d1e8ba72b5 | yes | edit | office_oxide | ok | 0 | 0.02 | 8164 | 0 | 59 | 23 | 0 | 0 | ok | ok |
| 2adafe76df11 | no | roundtrip | emend | ok | 0 | 0.01 | 8108 | 9 | 0 | 0 | 0 | 0 | ok | ok |
| 2adafe76df11 | no | edit | emend | ok | 0 | 0.01 | 8252 | 8 | 0 | 1 | 0 | 0 | ok | ok |
| 2adafe76df11 | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8136 | 0 | 6 | 3 | 0 | 0 | ok | ok |
| 2adafe76df11 | no | edit | office_oxide | ok | 0 | 0.01 | 8212 | 0 | 5 | 4 | 0 | 0 | ok | ok |
| 3084c0591814 | yes | roundtrip | emend | ok | 0 | 0.01 | 8072 | 48 | 0 | 0 | 0 | 0 | ok | ok |
| 3084c0591814 | yes | edit | emend | ok | 0 | 0.01 | 8048 | 47 | 0 | 1 | 0 | 0 | ok | ok |
| 3084c0591814 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8056 | 0 | 35 | 13 | 0 | 0 | ok | ok |
| 3084c0591814 | yes | edit | office_oxide | ok | 0 | 0.01 | 8136 | 0 | 34 | 14 | 0 | 0 | ok | ok |
| 40d747fb5d9e | yes | roundtrip | emend | ok | 0 | 0.01 | 8028 | 28 | 0 | 0 | 0 | 0 | ok | ok |
| 40d747fb5d9e | yes | edit | emend | ok | 0 | 0.01 | 7968 | 27 | 0 | 1 | 0 | 0 | ok | ok |
| 40d747fb5d9e | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8080 | 0 | 20 | 8 | 0 | 0 | ok | ok |
| 40d747fb5d9e | yes | edit | office_oxide | ok | 0 | 0.01 | 7872 | 0 | 19 | 9 | 0 | 0 | ok | ok |
| 453a166dcdfe | no | roundtrip | emend | ok | 0 | 0.01 | 8104 | 24 | 0 | 0 | 0 | 0 | ok | ok |
| 453a166dcdfe | no | edit | emend | ok | 0 | 0.01 | 8028 | 23 | 0 | 1 | 0 | 0 | ok | ok |
| 453a166dcdfe | no | roundtrip | office_oxide | ok | 0 | 0.02 | 7920 | 0 | 17 | 7 | 0 | 0 | ok | ok |
| 453a166dcdfe | no | edit | office_oxide | ok | 0 | 0.02 | 8136 | 0 | 16 | 8 | 0 | 0 | ok | ok |
| 495c7b79b183 | no | roundtrip | emend | ok | 0 | 0.01 | 7824 | 22 | 0 | 0 | 0 | 0 | ok | ok |
| 495c7b79b183 | no | edit | emend | ok | 0 | 0.01 | 8112 | 21 | 0 | 1 | 0 | 0 | ok | ok |
| 495c7b79b183 | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8096 | 0 | 16 | 6 | 0 | 0 | ok | ok |
| 495c7b79b183 | no | edit | office_oxide | ok | 0 | 0.01 | 8144 | 0 | 15 | 7 | 0 | 0 | ok | ok |
| 4bd861696651 | no | roundtrip | emend | ok | 0 | 0.01 | 8164 | 11 | 0 | 0 | 0 | 0 | ok | ok |
| 4bd861696651 | no | edit | emend | ok | 0 | 0.01 | 7836 | 10 | 0 | 1 | 0 | 0 | ok | ok |
| 4bd861696651 | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8036 | 0 | 8 | 3 | 0 | 0 | ok | ok |
| 4bd861696651 | no | edit | office_oxide | ok | 0 | 0.01 | 8036 | 0 | 7 | 4 | 0 | 0 | ok | ok |
| 63e820d98612 | yes | roundtrip | emend | ok | 0 | 0.01 | 8068 | 11 | 0 | 0 | 0 | 0 | ok | ok |
| 63e820d98612 | yes | edit | emend | ok | 0 | 0.01 | 8104 | 10 | 0 | 1 | 0 | 0 | ok | ok |
| 63e820d98612 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8124 | 0 | 8 | 3 | 0 | 0 | ok | ok |
| 63e820d98612 | yes | edit | office_oxide | ok | 0 | 0.01 | 8056 | 0 | 7 | 4 | 0 | 0 | ok | ok |
| 6778a242d1f9 | yes | roundtrip | emend | ok | 0 | 0.01 | 7852 | 43 | 0 | 0 | 0 | 0 | ok | ok |
| 6778a242d1f9 | yes | edit | emend | ok | 0 | 0.01 | 8076 | 42 | 0 | 1 | 0 | 0 | ok | ok |
| 6778a242d1f9 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8028 | 0 | 31 | 12 | 0 | 0 | ok | ok |
| 6778a242d1f9 | yes | edit | office_oxide | ok | 0 | 0.01 | 8252 | 0 | 30 | 13 | 0 | 0 | ok | ok |
| 6e0be3d0f2b1 | no | roundtrip | emend | ok | 0 | 0.01 | 8148 | 20 | 0 | 0 | 0 | 0 | ok | ok |
| 6e0be3d0f2b1 | no | edit | emend | ok | 0 | 0.01 | 8104 | 19 | 0 | 1 | 0 | 0 | ok | ok |
| 6e0be3d0f2b1 | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8088 | 0 | 13 | 7 | 0 | 0 | ok | ok |
| 6e0be3d0f2b1 | no | edit | office_oxide | ok | 0 | 0.01 | 8068 | 0 | 12 | 8 | 0 | 0 | ok | ok |
| 7055450ada76 | no | roundtrip | emend | ok | 0 | 0.01 | 8052 | 12 | 0 | 0 | 0 | 0 | ok | ok |
| 7055450ada76 | no | edit | emend | ok | 0 | 0.01 | 8140 | 11 | 0 | 1 | 0 | 0 | ok | ok |
| 7055450ada76 | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8068 | 0 | 8 | 4 | 0 | 0 | ok | ok |
| 7055450ada76 | no | edit | office_oxide | ok | 0 | 0.01 | 8240 | 0 | 7 | 5 | 0 | 0 | ok | ok |
| 75387404b8af | yes | roundtrip | emend | ok | 0 | 0.01 | 8060 | 59 | 0 | 0 | 0 | 0 | ok | ok |
| 75387404b8af | yes | edit | emend | ok | 0 | 0.01 | 8052 | 58 | 0 | 1 | 0 | 0 | ok | ok |
| 75387404b8af | yes | roundtrip | office_oxide | ok | 0 | 0.02 | 8216 | 0 | 44 | 15 | 0 | 0 | ok | ok |
| 75387404b8af | yes | edit | office_oxide | ok | 0 | 0.02 | 8048 | 0 | 43 | 16 | 0 | 0 | ok | ok |
| 7935c5119065 | yes | roundtrip | emend | ok | 0 | 0.01 | 8040 | 51 | 0 | 0 | 0 | 0 | ok | ok |
| 7935c5119065 | yes | edit | emend | ok | 0 | 0.01 | 8048 | 50 | 0 | 1 | 0 | 0 | ok | ok |
| 7935c5119065 | yes | roundtrip | office_oxide | ok | 0 | 0.02 | 8244 | 0 | 37 | 14 | 0 | 0 | ok | ok |
| 7935c5119065 | yes | edit | office_oxide | ok | 0 | 0.02 | 8196 | 0 | 36 | 15 | 0 | 0 | ok | ok |
| 80adab651c77 | yes | roundtrip | emend | ok | 0 | 0.01 | 8132 | 16 | 0 | 0 | 0 | 0 | ok | ok |
| 80adab651c77 | yes | edit | emend | ok | 0 | 0.01 | 8168 | 15 | 0 | 1 | 0 | 0 | ok | ok |
| 80adab651c77 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8052 | 0 | 12 | 4 | 0 | 0 | ok | ok |
| 80adab651c77 | yes | edit | office_oxide | ok | 0 | 0.01 | 8132 | 0 | 11 | 5 | 0 | 0 | ok | ok |
| 885819a9642e | yes | roundtrip | emend | ok | 0 | 0.01 | 8164 | 22 | 0 | 0 | 0 | 0 | ok | ok |
| 885819a9642e | yes | edit | emend | ok | 0 | 0.01 | 8168 | 21 | 0 | 1 | 0 | 0 | ok | ok |
| 885819a9642e | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8000 | 0 | 15 | 7 | 0 | 0 | ok | ok |
| 885819a9642e | yes | edit | office_oxide | ok | 0 | 0.01 | 8124 | 0 | 14 | 8 | 0 | 0 | ok | ok |
| 8aaebea134fb | yes | roundtrip | emend | ok | 0 | 0.01 | 8080 | 98 | 0 | 0 | 0 | 0 | ok | ok |
| 8aaebea134fb | yes | edit | emend | ok | 0 | 0.01 | 8048 | 97 | 0 | 1 | 0 | 0 | ok | ok |
| 8aaebea134fb | yes | roundtrip | office_oxide | ok | 0 | 0.02 | 8052 | 0 | 68 | 30 | 0 | 0 | ok | ok |
| 8aaebea134fb | yes | edit | office_oxide | ok | 0 | 0.03 | 8136 | 0 | 67 | 31 | 0 | 0 | ok | ok |
| 90a5b01f9541 | no | roundtrip | emend | ok | 0 | 0.01 | 8096 | 11 | 0 | 0 | 0 | 0 | ok | ok |
| 90a5b01f9541 | no | edit | emend | ok | 0 | 0.01 | 7920 | 10 | 0 | 1 | 0 | 0 | ok | ok |
| 90a5b01f9541 | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8052 | 0 | 7 | 4 | 0 | 0 | ok | ok |
| 90a5b01f9541 | no | edit | office_oxide | ok | 0 | 0.01 | 8104 | 0 | 6 | 5 | 0 | 0 | ok | ok |
| 9132ce5303d8 | yes | roundtrip | emend | ok | 0 | 0.03 | 8040 | 10 | 0 | 0 | 0 | 0 | ok | ok |
| 9132ce5303d8 | yes | edit | emend | ok | 0 | 4.08 | 8220 | 9 | 0 | 1 | 0 | 0 | ok | ok |
| 9132ce5303d8 | yes | roundtrip | office_oxide | ok | 0 | 0.87 | 69788 | 0 | 7 | 3 | 0 | 0 | ok | ok |
| 9132ce5303d8 | yes | edit | office_oxide | ok | 0 | 2.04 | 263952 | 0 | 6 | 4 | 0 | 0 | ok | ok |
| 91d2bdffa46a | no | roundtrip | emend | ok | 0 | 0.01 | 8028 | 11 | 0 | 0 | 0 | 0 | ok | ok |
| 91d2bdffa46a | no | edit | emend | ok | 0 | 0.01 | 7900 | 10 | 0 | 1 | 0 | 0 | ok | ok |
| 91d2bdffa46a | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8192 | 0 | 7 | 4 | 0 | 0 | ok | ok |
| 91d2bdffa46a | no | edit | office_oxide | ok | 0 | 0.01 | 8028 | 0 | 6 | 5 | 0 | 0 | ok | ok |
| 9956034c4326 | no | roundtrip | emend | ok | 0 | 0.01 | 8052 | 13 | 0 | 0 | 0 | 0 | ok | ok |
| 9956034c4326 | no | edit | emend | ok | 0 | 0.01 | 8020 | 12 | 0 | 1 | 0 | 0 | ok | ok |
| 9956034c4326 | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8120 | 0 | 9 | 4 | 0 | 0 | ok | ok |
| 9956034c4326 | no | edit | office_oxide | ok | 0 | 0.01 | 8004 | 0 | 8 | 5 | 0 | 0 | ok | ok |
| 9ada43d71c80 | yes | roundtrip | emend | ok | 0 | 0.01 | 7836 | 19 | 0 | 0 | 0 | 0 | ok | ok |
| 9ada43d71c80 | yes | edit | emend | ok | 0 | 0.01 | 8052 | 18 | 0 | 1 | 0 | 0 | ok | ok |
| 9ada43d71c80 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8200 | 0 | 14 | 5 | 0 | 0 | ok | ok |
| 9ada43d71c80 | yes | edit | office_oxide | ok | 0 | 0.01 | 8052 | 0 | 13 | 6 | 0 | 0 | ok | ok |
| 9de2ee20fc6a | no | roundtrip | emend | ok | 0 | 0.01 | 8048 | 17 | 0 | 0 | 0 | 0 | ok | ok |
| 9de2ee20fc6a | no | edit | emend | ok | 0 | 0.01 | 8088 | 16 | 0 | 1 | 0 | 0 | ok | ok |
| 9de2ee20fc6a | no | roundtrip | office_oxide | ok | 0 | 0.01 | 8088 | 0 | 11 | 6 | 0 | 0 | ok | ok |
| 9de2ee20fc6a | no | edit | office_oxide | ok | 0 | 0.01 | 8048 | 0 | 10 | 7 | 0 | 0 | ok | ok |
| a72460f992a8 | yes | roundtrip | emend | ok | 0 | 0.01 | 7996 | 12 | 0 | 0 | 0 | 0 | ok | ok |
| a72460f992a8 | yes | edit | emend | ok | 0 | 0.01 | 8244 | 11 | 0 | 1 | 0 | 0 | ok | ok |
| a72460f992a8 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8088 | 0 | 9 | 3 | 0 | 0 | ok | ok |
| a72460f992a8 | yes | edit | office_oxide | ok | 0 | 0.01 | 8060 | 0 | 8 | 4 | 0 | 0 | ok | ok |
| ab0e6a529465 | yes | roundtrip | emend | ok | 0 | 0.02 | 7908 | 11 | 0 | 0 | 0 | 0 | ok | ok |
| ab0e6a529465 | yes | edit | emend | ok | 0 | 4.16 | 8076 | 10 | 0 | 1 | 0 | 0 | ok | ok |
| ab0e6a529465 | yes | roundtrip | office_oxide | ok | 0 | 0.85 | 69720 | 0 | 8 | 3 | 0 | 0 | ok | ok |
| ab0e6a529465 | yes | edit | office_oxide | ok | 0 | 2.07 | 263836 | 0 | 7 | 4 | 0 | 0 | ok | ok |
| ae7e17525a35 | yes | roundtrip | emend | ok | 0 | 0.01 | 8028 | 12 | 0 | 0 | 0 | 0 | ok | ok |
| ae7e17525a35 | yes | edit | emend | ok | 0 | 0.01 | 7968 | 11 | 0 | 1 | 0 | 0 | ok | ok |
| ae7e17525a35 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8164 | 0 | 9 | 3 | 0 | 0 | ok | ok |
| ae7e17525a35 | yes | edit | office_oxide | ok | 0 | 0.01 | 8064 | 0 | 8 | 4 | 0 | 0 | ok | ok |
| bdfe649d5b97 | yes | roundtrip | emend | ok | 0 | 0.01 | 8012 | 21 | 0 | 0 | 0 | 0 | ok | ok |
| bdfe649d5b97 | yes | edit | emend | ok | 0 | 0.01 | 7988 | 20 | 0 | 1 | 0 | 0 | ok | ok |
| bdfe649d5b97 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8028 | 1 | 13 | 7 | 0 | 0 | ok | ok |
| bdfe649d5b97 | yes | edit | office_oxide | ok | 0 | 0.01 | 8092 | 1 | 12 | 8 | 0 | 0 | ok | ok |
| d8245b84086f | yes | roundtrip | emend | ok | 0 | 0.01 | 8024 | 15 | 0 | 0 | 0 | 0 | ok | ok |
| d8245b84086f | yes | edit | emend | ok | 0 | 0.01 | 8076 | 14 | 0 | 1 | 0 | 0 | ok | ok |
| d8245b84086f | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8196 | 0 | 11 | 4 | 0 | 0 | ok | ok |
| d8245b84086f | yes | edit | office_oxide | ok | 0 | 0.01 | 8068 | 0 | 10 | 5 | 0 | 0 | ok | ok |
| ed2fbd304d51 | yes | roundtrip | emend | ok | 0 | 0.01 | 8152 | 18 | 0 | 0 | 0 | 0 | ok | ok |
| ed2fbd304d51 | yes | edit | emend | ok | 0 | 0.01 | 8084 | 17 | 0 | 1 | 0 | 0 | ok | ok |
| ed2fbd304d51 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 7852 | 0 | 13 | 5 | 0 | 0 | ok | ok |
| ed2fbd304d51 | yes | edit | office_oxide | ok | 0 | 0.01 | 8096 | 0 | 12 | 6 | 0 | 0 | ok | ok |
| ed4c55f07c69 | yes | roundtrip | emend | ok | 0 | 0.01 | 8136 | 24 | 0 | 0 | 0 | 0 | ok | ok |
| ed4c55f07c69 | yes | edit | emend | ok | 0 | 0.01 | 8044 | 23 | 0 | 1 | 0 | 0 | ok | ok |
| ed4c55f07c69 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 7756 | 0 | 17 | 7 | 0 | 0 | ok | ok |
| ed4c55f07c69 | yes | edit | office_oxide | ok | 0 | 0.01 | 8064 | 0 | 16 | 8 | 0 | 0 | ok | ok |
| f2ba081da509 | yes | roundtrip | emend | ok | 0 | 0.01 | 8040 | 22 | 0 | 0 | 0 | 0 | ok | ok |
| f2ba081da509 | yes | edit | emend | ok | 0 | 0.01 | 8116 | 21 | 0 | 1 | 0 | 0 | ok | ok |
| f2ba081da509 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8068 | 1 | 14 | 7 | 0 | 0 | ok | ok |
| f2ba081da509 | yes | edit | office_oxide | ok | 0 | 0.01 | 8124 | 1 | 13 | 8 | 0 | 0 | ok | ok |
| f3a462783621 | yes | roundtrip | emend | ok | 0 | 0.01 | 8084 | 71 | 0 | 0 | 0 | 0 | ok | ok |
| f3a462783621 | yes | edit | emend | ok | 0 | 0.01 | 8156 | 70 | 0 | 1 | 0 | 0 | ok | ok |
| f3a462783621 | yes | roundtrip | office_oxide | ok | 0 | 0.02 | 8048 | 0 | 54 | 17 | 0 | 0 | ok | ok |
| f3a462783621 | yes | edit | office_oxide | ok | 0 | 0.02 | 7944 | 0 | 53 | 18 | 0 | 0 | ok | ok |
| f56906d42e0a | yes | roundtrip | emend | ok | 0 | 0.01 | 7920 | 18 | 0 | 0 | 0 | 0 | ok | ok |
| f56906d42e0a | yes | edit | emend | ok | 0 | 0.01 | 8044 | 17 | 0 | 1 | 0 | 0 | ok | ok |
| f56906d42e0a | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8072 | 0 | 13 | 5 | 0 | 0 | ok | ok |
| f56906d42e0a | yes | edit | office_oxide | ok | 0 | 0.01 | 8172 | 0 | 12 | 6 | 0 | 0 | ok | ok |
| f8459281d739 | yes | roundtrip | emend | ok | 0 | 0.01 | 8092 | 26 | 0 | 0 | 0 | 0 | ok | ok |
| f8459281d739 | yes | edit | emend | ok | 0 | 0.01 | 7960 | 25 | 0 | 1 | 0 | 0 | ok | ok |
| f8459281d739 | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8012 | 0 | 18 | 8 | 0 | 0 | ok | ok |
| f8459281d739 | yes | edit | office_oxide | ok | 0 | 0.01 | 7828 | 0 | 17 | 9 | 0 | 0 | ok | ok |
| f9efcac9808f | yes | roundtrip | emend | ok | 0 | 0.01 | 8148 | 74 | 0 | 0 | 0 | 0 | ok | ok |
| f9efcac9808f | yes | edit | emend | ok | 0 | 0.01 | 8184 | 73 | 0 | 1 | 0 | 0 | ok | ok |
| f9efcac9808f | yes | roundtrip | office_oxide | ok | 0 | 0.01 | 8140 | 0 | 54 | 20 | 0 | 0 | ok | ok |
| f9efcac9808f | yes | edit | office_oxide | ok | 0 | 0.02 | 8040 | 0 | 53 | 21 | 0 | 0 | ok | ok |

## The program's dependency tree and its licences

Every package of `tools/office-oxide-roundtrip/Cargo.lock` for every target, from `cargo metadata`; "host" yes for a package in this host's build tree (`cargo tree -e normal,build`).

| package | version | licence | host |
| --- | --- | --- | --- |
| atoi_simd | 0.18.1 | MIT OR Apache-2.0 | yes |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | no |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | yes |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | yes |
| cfg_aliases | 0.2.2 | MIT | no |
| constant_time_eq | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | yes |
| core_detect | 1.0.0 | MIT/Apache-2.0 | yes |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | yes |
| debug_unsafe | 0.1.4 | MIT OR Apache-2.0 | yes |
| encoding_rs | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | yes |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | yes |
| fast-float2 | 0.2.4 | MIT OR Apache-2.0 | yes |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | yes |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | yes |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | yes |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | yes |
| itoa | 1.0.19 | MIT OR Apache-2.0 | yes |
| js-sys | 0.3.107 | MIT OR Apache-2.0 | no |
| libc | 0.2.191 | MIT OR Apache-2.0 | yes |
| log | 0.4.35 | MIT OR Apache-2.0 | yes |
| memchr | 2.8.4 | Unlicense OR MIT | yes |
| multiversion_no_op | 1.0.0 | Apache-2.0 OR MIT | yes |
| nix | 0.32.0 | MIT | no |
| office_oxide | 0.1.17 | MIT OR Apache-2.0 | yes |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | yes |
| quick-xml | 0.42.0 | MIT | yes |
| quote | 1.0.47 | MIT OR Apache-2.0 | yes |
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | no |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | yes |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | yes |
| serde | 1.0.230 | MIT OR Apache-2.0 | yes |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | yes |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | yes |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | yes |
| simd-adler32 | 0.3.10 | MIT | yes |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | yes |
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
| windows-link | 0.2.1 | MIT OR Apache-2.0 | no |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | no |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | yes |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT | yes |
| zip | 9.9.0 | MIT | yes |
| zlib-rs | 0.6.10 | Zlib | yes |
| zmij | 1.0.23 | MIT | yes |
| zopfli | 0.8.4 | Apache-2.0 | yes |
