# 0067 P1 design note: the ironcalc comparison program

Spec: `specs/0067-ironcalc-comparison.md`, sections "The program (P1)",
"The round trip", "The values", "Decisions" 1 and 3. Written at HEAD
09b0f5d2ebe23c5f95d9a5756b0a61783673eee6 (the doc commit, tree clean),
outside the tree. No file in the tree changed for it.

What I ran for it: a throwaway package `ic-probe` in the session's
scratch directory (not the tree), depending on `ironcalc = "=0.9.1"`
with its own `[workspace]`: `cargo generate-lockfile`, `cargo fetch`,
`cargo metadata`, `cargo tree`. Nothing was compiled. The crates'
sources were read in the cargo registry; the docs pages below were read
on docs.rs. The newest published ironcalc is 0.9.1 (crates.io API,
2026-12-17: max_stable_version 0.9.1, published 2026-10-21, not
yanked).

Sections: A the calls. B the import arguments. C what `roundtrip`
evaluates. D the `values` file. E where the comparing code lives, the
cell set, the classes and the three controls. F the runs. G licences
and build scripts. H office_oxide (decision 3). I questions.

## A. The ironcalc calls, each with the page it is read from

All pages are docs.rs at version 0.9.1 and returned 200.

1. Import: `ironcalc::import::load_from_xlsx(file_name: &str, locale:
   &str, tz: &str, language: &'a str) -> Result<Model<'a>, XlsxError>`,
   "Loads a Model from an xlsx file".
   https://docs.rs/ironcalc/0.9.1/ironcalc/import/fn.load_from_xlsx.html
2. Export: `ironcalc::export::save_to_xlsx(model: &Model<'_>,
   file_name: &str) -> Result<(), XlsxError>`, "Exports a model to an
   xlsx file".
   https://docs.rs/ironcalc/0.9.1/ironcalc/export/fn.save_to_xlsx.html
3. Evaluate: `Model::evaluate(&mut self)`, "Evaluates every formula in
   the workbook."
   https://docs.rs/ironcalc_base/0.9.1/ironcalc_base/struct.Model.html
   (`Model` is `ironcalc_base::Model`, reached as `ironcalc::base::Model`
   through the crate's `pub use ironcalc_base as base`; docs.rs has no
   separate page for the re-export, the 0.9.1 path under `ironcalc/base/`
   is 404.)
4. Reading a cell, all on the same `Model` page:
   - `get_all_cells(&self) -> Vec<CellIndex>`, "Returns a list of all
     cells, in natural order: by sheet, then by row, then by column."
   - `get_cell_formula(&self, sheet: u32, row: i32, column: i32) ->
     Result<Option<String>, String>`, "Returns the formula in (`sheet`,
     `row`, `column`) if any": a cell is a formula cell when this is
     `Ok(Some(_))`.
   - `get_cell_type(&self, sheet, row, column) -> Result<CellType,
     String>`, "Return the typeof a cell": `Number`, `Text`,
     `LogicalValue`, `ErrorValue` (and `Array`, `CompoundData`).
   - `get_cell_value_by_index(&self, sheet_index: u32, row: i32, column:
     i32) -> Result<CellValue, String>`, "Returns the cell value for
     (`sheet`, `row`, `column`)". `CellValue` is `None | String |
     Number(f64) | Boolean`; it has no error variant, so an error comes
     back as `String` holding the error's text, and the type is taken
     from `get_cell_type` (an `ErrorValue` cell's string is its error
     text).
   - `get_worksheets_properties(&self) -> Vec<SheetProperties>`,
     "Returns data about the worksheets": the sheets' names, for the
     sheet check of E 2.

Nothing else of ironcalc is called. Not used: the `mock_time` feature
(see I 2), `load_from_xlsx_bytes`, any setter.

## B. Import arguments the workbook does not carry

`load_from_xlsx` takes three: locale `"en"`, tz `"UTC"`, language
`"en"`. These are the values of the one example the published docs
give (`Model::new_empty("hello-world", "en", "UTC", "en")`, crate root
https://docs.rs/ironcalc_base/0.9.1/ironcalc_base/). The docs list no
valid values (`locale::get_supported_locales` and `get_all_timezones`
return them at run time). The dry run prints whether `"en"` is in
`get_supported_locales()` and `"UTC"` in `get_all_timezones()`; a no is
a stop. The record names the three values.

Language `"en"` also fixes the text of error values (`#DIV/0!` and so
on, read as Excel's).

## C. Whether `roundtrip` evaluates

It does not. From the 0.9.1 source:
- `load_from_xlsx` reads each formula cell's cached `t`/`v` into the
  model as the cell's value (`import/worksheets.rs`, the
  `FormulaValue::Boolean/Number/Text/new_error` arms) and calls
  `Model::from_workbook`, which parses the formulas and runs
  `evaluate_conditional_formatting` (conditional formatting rules into a
  cache; it writes no cell value). No `evaluate` call.
- `save_to_xlsx` writes each formula cell's held value; it calls no
  evaluation, and panics with "Model needs to be evaluated before
  saving!" on a cell whose value is `Unevaluated`. The import sets no
  cell `Unevaluated` that I found, so the round trip writes the cached
  values back. Such a panic, if it happens, is a result (exit 101,
  the runner's `panic`).
- `save_to_xlsx` refuses a path that exists; the runner removes the
  output before each run (`scripts/passthrough-run.sh` line 216).

So `roundtrip` is import, then export, of the cached values.
The program's argument order is `<in> <out> <mode>`, as
`tools/umya-roundtrip`'s, because the runner passes `<in> <out>` and the
mode by `--tool-arg`.

## D. The `values` file

`values` imports with A 1, calls `evaluate` once, and walks
`get_all_cells`. For each cell whose `get_cell_formula` is `Ok(Some(_))`
it writes one line:

`<sheet>\t<row>\t<column>\t<type>\t<value>`

- sheet: ironcalc's worksheet index from 0; row, column: 1-based, as
  ironcalc and emend both count.
- type: `number`, `text`, `boolean`, `error`, `none` (`CellValue::None`)
  or `other` (`Array`, `CompoundData`, which the comparison then
  classes as `differ`).
- value: a number by Rust's `{}` for f64 (the shortest text that reads
  back to the same double); text with `\`, tab, CR and LF escaped as
  `\\`, `\t`, `\r`, `\n`; a boolean `TRUE`/`FALSE`; an error its text.

Before the cells, one line per worksheet, `sheet\t<index>\t<hash>`, the
hash the 64-bit FNV-1a of the name in lower case, the form of
`tools/calc-survey/src/cells.rs` (see E 2). Exit status: 0 written; 2
an error ironcalc returns (message on standard error); 101 a panic.
Every values file is written under the phase's scratch directory, one
per workbook id, and is never copied into the tree, printed or quoted.

## E. The comparing code, the cell set, the classes, the controls

1. Where. In calc-survey, a new mode `--values <corpus dir> <values
   dir>`. The comparison then needs no copy of the reading code:
   ironcalc-compare only writes values, and calc-survey (in the root
   workspace, linking no ironcalc) reads them. The new mode does not
   touch `--whole`'s keys or outputs. The mode prints its counts to
   standard output in calc-survey's `key\tid\tvalue` form.

2. The cell set. The mode calls the same `compare::load` that
   `--whole` calls and walks the same `Loaded.all`, so the cells are
   `--whole`'s by construction: every formula cell of every worksheet,
   members included, a workbook emend's reader refuses counted as
   `--whole` counts it. The run checks it: `values.read` must equal the
   fresh `--whole` run's `whole.read`, per workbook and in total.
   The sheet: `whole::Cell.sheet` is the index in the workbook's
   `<sheets>`, chartsheets included; ironcalc's index counts worksheets
   only (`import/worksheets.rs` loads a sheet when its relationship
   type ends `worksheet`). The mode maps emend's k-th worksheet to
   ironcalc's index k, and checks that the `sheet` lines' hashes equal
   emend's names' hashes in that order. A workbook whose lists differ
   counts `values.sheets_differ` and all its cells `unread` (expected
   0; a nonzero is reported, not fixed).

3. Classes, per workbook and summed: `read`; `agree` (with the four
   parts the rule gives: `same_double`, `digits_15`, `text`,
   `boolean`, `error`); `differ`; of `differ`, `differ.error` (ironcalc
   an error, the cache none); `absent` (no line for the cell, or type
   `none`); `unread` (the workbook has no values file because ironcalc
   refused, panicked or timed out; each by its own count,
   `values.unread.<refused|panic|timeout|sheets_differ>`). The rule is
   the one `--whole` applies, called, not copied: `compare::compare`
   decides agree and differ for the parsed value against the cell's
   cached value. A cell whose cached value does not read is classed as
   `compare` classes it. `read = agree + differ + absent + unread`, a
   check in the log. Lines for cells outside the set are counted
   `values.extra` (not a class). Totals twice: over the workbooks Excel
   wrote (the producer field the `--whole` run uses) and over all 39.

4. Control 1. `--whole` gains one output: with `CALC_SURVEY_VALUES`
   naming a directory, it writes for each workbook a values file, in
   D's form, of emend-calc's own computed value for every cell it
   evaluated to a value (`agree.*` and `differ`), with emend's
   worksheet ordinals and the same `sheet` lines. Nothing else of
   `--whole` changes; it is off without the variable, as the cells
   sink is. The fresh `--whole` run writes them; `--values` over them
   must give agree = the sum of `whole.agree.*` and differ =
   `whole.differ`, in total and per workbook. A mismatch is a stop.
5. Control 2. A copy of one `values` file (the first id in the
   manifest's order whose file holds an agreeing number cell) with the
   first agreeing number x changed to x + max(1, |x|), which differs
   from x in the first significant digit for every finite x:
   `--values` over a directory holding only that copy
   moves exactly one cell from `agree` to `differ`, all else equal. The
   copy is made by the driver in scratch; nothing of it is printed.
6. Control 3. ironcalc-compare `values` over
   `tools/calc-survey/tests/fixtures/recalc-control-1.xlsx`, then
   `--values` over it: see I 1 for the expected figures.

## F. The runs

- Round trip: `scripts/passthrough-run.sh --label ironcalc --tool-arg
  roundtrip`, the label added beside `umya` with the same timeout,
  memory cap, diff tool and LibreOffice check; over the 39; and the
  host `--label host` emend roundtrip at HEAD over the 39. The record
  script: `scripts/compare-umya-record.py` is umya's by name and text;
  I propose a copy-and-rename `scripts/compare-ironcalc-record.py`, its
  headings and package names changed, the tables the same.
- Values: a driver runs `ironcalc-compare <in> <scratch>/values/<id>.tsv
  values` per workbook under the same `timeout --signal=KILL` seconds
  and memory cap as the round trip, keeping each exit status; then
  `calc-survey --whole` (fresh, with `CALC_SURVEY_VALUES`), the three
  controls, and `calc-survey --values`. The log holds counts and exit
  statuses by id only.
- Build: `tools/ironcalc-compare` with its own `[workspace]` and lock
  file, `ironcalc = "=0.9.1"`, `publish = false`, named in the root
  manifest's `exclude` beside `tools/umya-roundtrip`; no gate step
  builds it. The root `Cargo.lock` gains no line (checked by hash). The
  calc-survey change is under `tools/`; no file under `crates/`
  changes.

## G. Licences and build scripts

The probe's lock file holds 94 packages, 93 besides the probe
(sha256 of the probe's lock c2355c87081258aeed81f9a3d378350a6c8ab76f36bf94e591d44a427d025895;
the tool's own lock will be made fresh and its hash given in the
record). For this Linux host (`cargo tree --target
x86_64-unknown-linux-gnu -e normal,build`) 63 packages. Every
licence expression in the whole tree has a permissive choice:

- MIT OR Apache-2.0 (64), Apache-2.0 OR MIT (6), MIT (11), Apache-2.0
  (2), Unlicense OR MIT (2), Unlicense/MIT (2, `csv`, `csv-core`), Zlib
  (1, `zlib-rs`), Zlib OR Apache-2.0 OR MIT (1, `bytemuck`).
- To note, none a stop by my reading: `ryu` Apache-2.0 OR BSL-1.0;
  `constant_time_eq` CC0-1.0 OR MIT-0 OR Apache-2.0; `unicode-ident`
  (MIT OR Apache-2.0) AND Unicode-3.0; `r-efi` MIT OR Apache-2.0 OR
  LGPL-2.1-or-later (UEFI targets only, not in the host tree).
- Full lists, name, version, licence: scratch `licences-all-targets.txt`
  and `licences-host.txt`; the record carries them by
  `cargo metadata` as specs/0059's did.

C: no build script in the host tree compiles C. `cc` 1.14.0 is in the
lock only as a build dependency of `iana-time-zone-haiku` (Haiku
target; `cargo tree -i cc` on the host target prints nothing). The host
tree's 18 build scripts were grepped for `cc::`, `.compile(`, `gcc`,
`clang`, `.c"` and `Command::new`: the commands they run are `rustc`
(version probes in cpufeatures, crc32fast, libc, proc-macro2, quote,
rustversion, serde, serde_core, thiserror, zmij), `freebsd-version` and
`emcc` in libc (FreeBSD and Emscripten only), and `git` in
`ironcalc_base` (`git describe --tags`, run in the crate's registry
directory, for its `INFO("release")` text; it falls back to "unknown").
`ironcalc`'s own build script generates test code from its tests
folder into OUT_DIR. `zlib-rs` is pure Rust.

## H. office_oxide (decision 3)

office_oxide 0.1.17 (crates.io API: newest, 2026-11-11, MIT OR
Apache-2.0). Its published docs say it edits an .xlsx in place:

- https://docs.rs/office_oxide/latest/office_oxide/ : "Writing and
  editing cover DOCX, XLSX and PPTX".
- https://docs.rs/office_oxide/latest/office_oxide/edit/index.html :
  "Document editing API: modify existing DOCX/XLSX/PPTX files
  in-place." and "Provides a read-modify-write workflow that preserves
  all unmodified parts (images, charts, custom XML, etc.) through the
  `EditablePackage`."
- https://docs.rs/office_oxide/latest/office_oxide/xlsx/edit/index.html :
  "In-place editing of existing XLSX files. XLSX editing via raw XML
  manipulation." and "Uses the `EditablePackage` from core to preserve
  all parts, modifying individual cells in worksheet XML."
- `xlsx::edit::EditableXlsx`: `open`, `from_reader`, `set_cell(&mut
  self, sheet_index: usize, cell_ref: &str, value: CellValue)`, `save`,
  `write_to`. `CellValue` is `Empty | String | Number | Boolean`: no
  formula setter is documented. Nothing is said about calculation, or
  whether a save rewrites parts it did not change.

By decision 3 this is the case where planning asks the maintainer
whether office_oxide is named.

## I. Questions for planning

1. Control 3's expectation. `recalc-control-1.xlsx` holds `B1 =
   A1*3` with A1 2 and the cached value 999 where 6 is right
   (`tools/calc-survey/tests/fixtures/README.md`). A correct ironcalc
   computes 6, so the class rule gives 1 read, 0 agree, 1 differ, not
   the spec's "1 read and 1 agree". (`--whole` on the same file gives
   differ too.) I propose the expectation 1 read, 1 differ, 0 agree,
   0 absent: it shows ironcalc evaluated (a non-evaluating import keeps
   999 and agrees). Or did the spec mean a different fixture?
2. TODAY and NOW. ironcalc reads the system clock for them; its
   `mock_time` is a `cfg(test)` or feature hook, not a documented
   call, and I propose not to use it. `--whole` takes today from the
   workbook's saved day. So a cell that reads TODAY or NOW may differ
   for that reason alone. Propose: the run day is named in the record,
   and the mode counts `values.differ.fn.TODAY` and `.NOW` (the record
   may name a listed function and a count). Yes or no?
3. The `--whole` values sink (E 4) and the `sheet` lines (D, E 2) go
   beyond the spec's line form. Accepted?
4. The record script as a renamed copy of `compare-umya-record.py`
   (F), or a `--tool` argument added to the existing script?
5. Decision 3: office_oxide's docs say it edits in place (H). For the
   maintainer.
