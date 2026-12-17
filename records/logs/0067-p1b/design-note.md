# specs/0067 P1b design note: office_oxide's round trip and edit

The implementing session, 2026-12-17, at 524b02c (the P1b doc commit).
Read before any code. The source was read from the published crate
(office_oxide-0.1.17.crate, sha256
d1985d384db629099807a236b6aa07f7cc8f7d0b4e821e02b8aea7175de4e164, equal
to crates.io's checksum), unpacked in scratch. The tree was resolved in
a scratch package outside the repository. Nothing has been added to the
repository.

## A. The version

- crates.io at the phase's start: newest stable 0.1.17, newest of any
  kind 0.1.17, published 2026-11-11T05:01:38Z, 36 days before
  2026-12-17. 18 versions since the first (2026-04-28); 0.1.16 came
  2026-10-30. Licence MIT OR Apache-2.0; rust-version 1.88; edition
  2024. No yanked version among the last 12.
- Pinned `office_oxide = "=0.1.17"`, default features (none). The
  features `python`, `wasm`, `parallel`, `mmap` and `default-password`
  stay off.

## B. The calls, each with its docs page

The editing API is `office_oxide::edit::EditableDocument`:

| Call | Docs |
|---|---|
| `EditableDocument::open(path)` | docs.rs/office_oxide/0.1.17/office_oxide/edit/struct.EditableDocument.html; office.oxide.fyi/docs/getting-started/rust, "Editing" |
| `EditableDocument::set_cell(sheet_index, cell_ref, CellValue)` | the same struct page; the getting-started page, "Set XLSX cells" |
| `office_oxide::xlsx::edit::CellValue::{Number, String, Boolean}` | docs.rs/office_oxide/0.1.17/office_oxide/xlsx/edit/enum.CellValue.html |
| `EditableDocument::save(path)` | the struct page |

The getting-started page says `EditableDocument` "runs read-modify-write
while preserving every unmodified OPC part (images, charts, styles,
relationships) verbatim". The struct's doc comment says "unmodified
parts are preserved verbatim on save".

`open` picks the format from the file's extension. The runner passes
`<corpus>/corpus/<id>.<ext>`, and the corpus holds xlsx 37, xlsm 1 and
xltx 1. All three map to Xlsx in `DocumentFormat::from_extension`
(src/format.rs line 70). A CFB (encrypted) file is refused at open.

## C. What `roundtrip` means here, and what save does

`roundtrip` = `EditableDocument::open(in)` then `save(out)`, with no
call between them: open and save with no change.

From the source (src/core/editable.rs, src/core/opc.rs), save does not
copy entries. It rebuilds the zip:
- Load reads every zip entry into memory, except directories,
  `[Content_Types].xml` and every relationships part (opc.rs
  `part_names`, lines 458-484). An XML part not in UTF-8 is transcoded
  to UTF-8 on load (`read_part`, lines 382-395).
- `write_to` (editable.rs lines 113-180) writes a new archive:
  - every part's bytes, sorted by name, each with Deflated compression
    (stored entries become deflated);
  - every part's `.rels`, re-serialised from the parsed relationships,
    and only for a part that was loaded and has relationships;
  - `_rels/.rels` and `[Content_Types].xml`, re-serialised from the
    parsed model.
- So the parts' uncompressed bytes are carried, but every entry is
  re-deflated, the entry order is sorted, and the `.rels` and content
  types entries are rewritten. A `.rels` whose source part is not in
  the package is not written.
- `save` writes `.<name>.<pid>.<n>.tmp` beside the output and renames
  it (editable.rs lines 197-250). With the output `out.<label>.<ext>`,
  the runner's leftover glob `.out.<label>.<ext>.*.tmp` matches it.

I make no prediction of the harness figures. The record reports what
the harness counts.

## D. The edit op

`edit` sets the cells of `scripts/openpyxl-ops.py`'s `edit` op (lines
112-114, 191-193): EDIT_NUMBER 42.5 in (M+1, A), EDIT_TEXT "emend
compare" in (M+1, B), EDIT_BOOLEAN True in (M+1, C), on
`wb.worksheets[0]` with M its `max_row`. That is three cells, not one,
the same as umya's tool in specs/0059.

The editing API gives neither the first worksheet nor M:
- `set_cell`'s `sheet_index` is the position in the workbook's
  `<sheets>` list, chartsheets included. It fails on a chartsheet
  (src/xlsx/edit.rs lines 63-103). openpyxl's `worksheets` leaves
  chartsheets out.
- No editing call reads a row number.

QUESTION 1 for planning. The amendment says "through the library's
documented in-place editing calls alone". Finding M needs a reading
call. My proposal: read once with office_oxide's own reader,
`office_oxide::xlsx::XlsxDocument::open(in)`
(docs.rs/office_oxide/0.1.17/office_oxide/xlsx/struct.XlsxDocument.html):
- The first sheet is the first entry of `worksheets` whose
  `kind == SheetKind::Worksheet`. `worksheets` is in sheet order and
  holds chartsheets with their own kind (src/xlsx/mod.rs test at lines
  3140-3160).
- Its `sheet_index` for `set_cell` is that entry's position in
  `worksheets`. This needs `worksheets` to follow the `<sheets>` list
  one to one; the tool checks it against `workbook.sheets` by name and
  count, and exits 2 with "sheet mapping" if it does not.
- M is the largest `Row::index` in its `rows`, or 0 when there is none.
- Then `EditableDocument::open`, the three `set_cell` calls with
  `A{M+1}`, `B{M+1}`, `C{M+1}`, then `save`.
The reading call touches nothing it writes; the writing is through the
editing calls alone. The alternative is to parse the sheet's
`<dimension>` in the tool, which is not the library's call and is often
absent. If planning prefers the editing calls strictly alone, the only
option is a fixed cell, which is not openpyxl's op.

M can differ from openpyxl's `max_row` where a row holds no cells, as
umya's `highest_row` could. The record says so in one sentence.

`set_cell` writes text as an inline string (`t="inlineStr"`), so
`xl/sharedStrings.xml` is not touched. It writes a number as `<v>{n}</v>`
by Rust's `{}`, and a boolean as `t="b"` with `1`. It keeps an existing
cell's attributes (`s`, `cm`, `vm`, `ph`); a new cell has none.

## E. The program

`tools/office-oxide-roundtrip` under decision 1's terms:
- its own `[workspace]` table and Cargo.lock;
- named in the root `exclude` beside the other two;
- `publish = false`;
- built by no gate step and never packaged;
- no file under `crates/`; the root Cargo.lock gains no line.

Usage `office-oxide-roundtrip <in> <out> roundtrip|edit`. Exit status:
- 0 when the output is written;
- 2 on a usage error or an error the library returns, with
  "error: <call>: {e:?}" on stderr;
- 101 on a panic.
office_oxide's lib target lists `crate-type = ["rlib", "cdylib",
"staticlib"]`. As a dependency, cargo builds only its rlib; the build
log will show it.

Runner label `office-oxide`, added to scripts/passthrough-run.sh's
USAGE and case as `ironcalc` was. Runs, at the phase's HEAD:
- office_oxide roundtrip and edit, over the 39;
- emend roundtrip and edit (`--edit-sample`), beside them;
- timeout 600 s, memory 4096 MiB, LibreOffice
  localhost/emend-lo:25.2.3-2-deb13u6, lo-timeout 600 s;
- totals over the 39 and over the 27 of
  records/compare-m6p6-2026-10-24-d88f735.md.

## F. Licences and C

The tree from `cargo metadata` in the scratch package (its lock sha256
80c52599ab72cf3acad321d69db7499a610fc7cf78da8badf568267a351a40e8): 54
packages besides the scratch package for every target, 43 in this
host's build tree. Every licence expression has a choice in CLAUDE.md's
list:

| Package | Licence |
|---|---|
| atoi_simd 0.18.1 | MIT OR Apache-2.0 |
| bitflags 2.13.2 | MIT OR Apache-2.0 |
| bumpalo 3.20.4 | MIT OR Apache-2.0 |
| cfg-if 1.0.5 | MIT OR Apache-2.0 |
| cfg_aliases 0.2.2 | MIT |
| constant_time_eq 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| core_detect 1.0.0 | MIT/Apache-2.0 |
| crc32fast 1.5.6 | MIT OR Apache-2.0 |
| debug_unsafe 0.1.4 | MIT OR Apache-2.0 |
| encoding_rs 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| equivalent 1.0.3 | Apache-2.0 OR MIT |
| fast-float2 0.2.4 | MIT OR Apache-2.0 |
| flate2 1.1.11 | MIT OR Apache-2.0 |
| getrandom 0.4.4 | MIT OR Apache-2.0 |
| hashbrown 0.17.2 | MIT OR Apache-2.0 |
| indexmap 2.15.0 | Apache-2.0 OR MIT |
| itoa 1.0.19 | MIT OR Apache-2.0 |
| js-sys 0.3.107 | MIT OR Apache-2.0 |
| libc 0.2.191 | MIT OR Apache-2.0 |
| log 0.4.35 | MIT OR Apache-2.0 |
| memchr 2.8.4 | Unlicense OR MIT |
| multiversion_no_op 1.0.0 | Apache-2.0 OR MIT |
| nix 0.32.0 | MIT |
| office_oxide 0.1.17 | MIT OR Apache-2.0 |
| proc-macro2 1.0.107 | MIT OR Apache-2.0 |
| quick-xml 0.42.0 | MIT |
| quote 1.0.47 | MIT OR Apache-2.0 |
| r-efi 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| rustversion 1.0.23 | MIT OR Apache-2.0 |
| scopeguard 1.2.0 | MIT OR Apache-2.0 |
| serde 1.0.230 | MIT OR Apache-2.0 |
| serde_core 1.0.230 | MIT OR Apache-2.0 |
| serde_derive 1.0.230 | MIT OR Apache-2.0 |
| serde_json 1.0.157 | MIT OR Apache-2.0 |
| simd-adler32 0.3.10 | MIT |
| simdutf8 0.1.5 | MIT OR Apache-2.0 |
| syn 2.0.119 | MIT OR Apache-2.0 |
| syn 3.0.10 | MIT OR Apache-2.0 |
| thiserror 2.0.21 | MIT OR Apache-2.0 |
| thiserror-impl 2.0.21 | MIT OR Apache-2.0 |
| typed-path 0.13.0 | MIT OR Apache-2.0 |
| unicode-ident 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| wasm-bindgen 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-macro 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-macro-support 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-shared 0.2.130 | MIT OR Apache-2.0 |
| windows-link 0.2.1 | MIT OR Apache-2.0 |
| windows-sys 0.61.2 | MIT OR Apache-2.0 |
| zeroize 1.9.2 | Apache-2.0 OR MIT |
| zeroize_derive 1.5.0 | Apache-2.0 OR MIT |
| zip 9.9.0 | MIT |
| zlib-rs 0.6.10 | Zlib |
| zmij 1.0.23 | MIT |
| zopfli 0.8.4 | Apache-2.0 |

C in the build:
- `cargo tree -i` finds no cc, cmake or bindgen for any target.
- office_oxide has no build script (`build = false`). Its flate2 uses
  the `zlib-rs` backend, which is pure Rust.
- The host tree has 13 build scripts: constant_time_eq, crc32fast,
  encoding_rs, getrandom, libc, proc-macro2, quote, rustversion, serde,
  serde_core, serde_json, thiserror and zmij. Read in full, their
  `Command::new` calls all run rustc for its version, except two in
  libc's: `freebsd-version` and `emcc -dumpversion`, for FreeBSD and
  Emscripten targets.
- None compiles C.
The driver lists the licences again from the program's own lock file
before the build, with P1's stops.

## G. The record script

scripts/compare-umya-record.py (228 lines) reads the runner's summary
and run files. Its tables (outcomes, entries, LibreOffice, wall time,
RSS, over all and the subset) name no tool. A renamed copy,
scripts/compare-office-oxide-record.py, fits. The changes would be:
- title, spec reference and package path;
- the fixed sentences about what save does (C above);
- the M sentence (D above).
The umya script stays untouched.

## H. Questions for planning

1. D: the reader call for the first worksheet and M, beside the
   editing calls (my proposal), or something else.
2. The runner label `office-oxide`.
