# Changelog

## Unreleased

### Fixed

- `emend-calc` 0.3.0 and 0.4.0 miss an edit that a formula reads only
  through a call inside `ROW`, `COLUMN`, `ROWS` or `COLUMNS`. With
  `ROW(INDEX(D1:D4,A1))`, an edit of A1 leaves the formula's cached
  value, reports nothing and does not ask for a recalculation. A
  formula that also reads the edited cell elsewhere is computed. The
  fix is on main and ships with 0.5.0
  (`specs/0074-calc-newer-functions.md`, rulings I and J;
  `records/logs/m14p1-p2/README.md`).
- `emend-calc` 0.4.0 loses digits in `VAR`, `VARP`, `STDEV`,
  `STDEVP` and their `SUBTOTAL` forms when the numbers are far from 0
  and close together. `VAR` of 100000000.1, 100000000.2 and
  100000000.4 gives 0.023333334028720842; the value of those numbers
  is 0.02333333502213164. The fix is on main and ships with 0.5.0
  (`specs/0075-calc-math-and-statistics.md`, rulings K to S;
  `records/logs/m14p2-p2/README.md`).
- `emend-calc` 0.4.0 gives a wrong `CORREL` for very large and very
  small numbers: 0 for 1E150, -1E150, 3E150 with themselves, where
  the value is 1. `SLOPE` of ys 1, 2 and 3 over three xs of 0.1 gives
  0, where its own rule for equal xs gives `#DIV/0!`, and `INTERCEPT`
  shares that code. The fix is on main and ships with 0.5.0 (the same
  spec and record).
- `emend-calc` 0.4.0 can give -1 for `RATE` from a guess that is the
  double next above -1, as
  `RATE(0.01,100,-1000,100,0,-0.9999999999999999)`. The iteration has
  not settled there, and the formula is now refused as other runs
  that do not settle are. The fix is on main and ships with 0.5.0
  (`specs/0076-calc-financial-database-and-limits.md`, rulings B to
  D; `records/logs/m14p3-p1/README.md`).
- `emend-calc` 0.4.0 can give a rate close to -1 for `RATE` that is
  no root, from a guess close to -1 where the payment is the future
  value with its sign turned and the type is 0. A rate at -0.5 or
  below is now given only where the equation, as the doubles work
  it, changes sign within 1E-7 of it, and a rate within 2E-7 of -1
  is refused; a formula so refused keeps its cached value. One case
  is left, under the known faults below: where one amount is very
  small beside the others a rate that is no root can still be given
  there. The change refuses some true rates too,
  among them those within 2E-7 of -1 and a double root at -0.5 or
  below. The
  fix is on main and ships with 0.5.0 (the same spec, rulings Q to
  S; `records/logs/m14p3-p4/README.md`).
- `emend-calc` 0.4.0 loses digits in `PV`, `FV` and `PMT`, and in
  `IPMT` and `PPMT` through them, where (1 + rate)^-nper is small:
  `PV(0.1,200,0,-1000000)` is wrong from the ninth digit, and
  `PV(0.1,400,0,-1E20)` gives 0 where the value is
  2772.847191210572. The fix is on main and ships with 0.5.0 (the
  same spec, ruling V; `records/logs/m14p3-p5/README.md`). With it
  the last digits of these five can move for ordinary numbers too:
  one `PV` of the reference cases went from 503.82554079402547 to
  503.8255407940255.

### Known faults, not fixed

All of these faults are in 0.4.0 as well. A wrong number and a
`#NUM!` are written with no report; a formula that is refused keeps
its cached value and is reported. The figures are main's, and 0.4.0
can give others for the same calls
(`specs/0076-calc-financial-database-and-limits.md`, rulings S to Y;
`records/logs/m14p3-p5/README.md`; the runs of 0.4.0 in
`records/logs/m14p3-close/README.md`). Desktop Excel has not been
asked about these calls.

- `FV`, `PV`, `IPMT` and `PPMT` can give a wrong number at long
  terms, where two large terms cancel. `FV(0.1,360,-100,1000)` gives
  -1152, where the value is -1044.233050490026, and
  `PPMT(0.1,360,400,1000)` gives -10.399999999999991, where it is
  -2.008629832016363. For these three it goes by the growth
  (1 + rate)^periods; `PV` loses its terms at rates below 0, as
  `PV(-0.5,60,-500,1000)`, which gives 0 where the value is -1000.
  In the record's 8582 calls of `IPMT` and `PPMT` and 4500 of `FV` with
  a growth below 1E4, at rates above 0 with payments at the end of
  the period, none is off by more than 1E-10 of the payment; 30
  years at 2 percent a month is a growth of 1248. From a growth of
  1E14 on, most of the record's calls are off by more than a
  hundredth of the payment.
- `FV`, `PV`, `PMT`, `IPMT` and `PPMT` give `#NUM!` for some
  ordinary values, where a step passes the range of a double:
  `PMT(-0.99,160,1000,500)`, whose value is -495.
- `RATE` can give a rate that is no root, or refuse a formula that
  has one, in three cases. At a long term with a future value of
  about a million times the present value or more:
  `RATE(400,-0.029063,0.27892202581679004,448193000000000,0,0.0816)`
  gives 0.10419757964575388, where the roots are 0.1006236524968714
  and 0.102. Where one amount is very small beside the others:
  `RATE(1,782342.4807041663,-5.459894911324844E-10,-782342.4807041655,0,0.4757717898047935)`
  gives 0.1424384564714602, where the root is 0.4925328527812386. At
  a double root above -0.5 it gives about eight digits:
  `RATE(2,-160,64,260,0,0.3)` gives 0.2500000151694072, where the
  root is 0.25.

### Changed

- With those two fixes, `VAR`, `VARP`, `STDEV`, `STDEVP`, their
  `SUBTOTAL` forms, `CORREL`, `SLOPE`, `INTERCEPT`, `COVARIANCE.P`
  and `COVARIANCE.S` can differ from 0.4.0 beyond the fixed cases
  (`records/logs/m14p2-p2/README.md`):
  - In the last digits, for ordinary numbers too. `VAR` of 3.96, 5.15
    and 6.32 was 1.3924333333333343 and is 1.3924333333333336.
  - A result that is only a remainder of rounding can move by more,
    or become 0. Over numbers with decimals, a result that is 0 as
    the numbers are written can be 0 in 0.4.0 and a small number
    now, or the other way. The largest the record counts is 3.7E-14.
  - Where the numbers of one list lie more than about 10^30 apart, a
    small true value can be given as 0. `CORREL` of 1, -1, 1E-40,
    -1E-40 with 0, 0, 1, -1 is 0 now and 1E-40 in 0.4.0.
  Desktop Excel has not yet been asked about these cases; the check
  before 0.5.0 asks it.
- `EXP`, `LN`, `LOG`, `LOG10`, `POWER`, the operator `^`, `PV`, `FV`,
  `PMT`, `NPER`, `IPMT`, `PPMT`, `NPV`, `IRR` and `RATE` no longer
  call the platform's math library. `emend-calc` computes them by its
  own routines, which give the same bits on both targets tested,
  x86_64 and i686 Linux
  (`specs/0076-calc-financial-database-and-limits.md`, rulings A to
  H; `records/logs/m14p3-p1/README.md`). Against 0.4.0:
  - Last digits can differ. `RATE(2,230,-100,-362,0,0.05)` was
    0.1000000000000067 and is 0.09999999999999952.
  - `LOG` with a base written other than 2 is the quotient of two
    logarithms, for a base of 10 too: `LOG(1000,10)` was 3 and is
    2.9999999999999996, which is what Excel gave. `LOG(1000)` is 3.
  - One exponential, logarithm or power takes about 1 to 2
    microseconds, where it took under 0.1. A function that iterates
    takes several.
- `HOUR`, `MINUTE`, `SECOND` and `TIMEVALUE` read more texts that are
  times. `HOUR("10:30")` was refused and is 10, as Excel gave.
  `TIMEVALUE("24:00")` and `TIMEVALUE("10:60")` were refused and are
  0 and 0.4583333333333333, as Excel gave; hours and minutes to 99
  are read by the same rule, one part past its range at most.
  Arithmetic on such a text, and `VALUE` of it, stay refused
  (`specs/0076-calc-financial-database-and-limits.md`, ruling Q;
  `records/logs/m14p3-p4/README.md`).
- `INDIRECT` gives `#REF!`, as Excel gave, for a sheet the workbook
  does not have, for another workbook by its number and for two
  references joined by a comma; all three were refused. With a
  second argument of `FALSE` or an empty cell it reads the R1C1
  style, which was refused. A text that names a workbook by its file
  name with no quotes, as `INDIRECT("[Book1.xlsx]Data!D1")`, was
  `#REF!` and is refused, as the quoted form was and is.
  `ROWS(INDIRECT("Gone!A1:A3"))` gave 3 in 0.4.0 for a sheet that is
  not there and is `#REF!` (the same spec, rulings N, O and Q;
  `records/logs/m14p3-p3/README.md`, the record above and
  `records/logs/m14p3-close/README.md`).
- The refusal class `reference_style_not_read` is gone: `Class` has
  22 variants, 23 before, and `Class::ALL` 22 entries.
- The trait `Cells` has one method more, `holds_sheet`, with a
  default that answers "not known", so an implementor compiles as it
  is. Without it `INDIRECT` cannot give `#REF!` for a sheet that is
  not there.
- A formula's result that is 0 has no sign. 0.4.0 wrote a result
  of -0 to the sheet as `-0`, as for `PRODUCT(-1,0)`
  (`records/logs/m14p3-p4/README.md`; the run of 0.4.0 in
  `records/logs/m14p3-close/README.md`).

## 0.4.0 (2026-12-26)

### Changed

- `emend` and `emend-calc` read 0.4.0.
- `recalc::recalculate`'s date is now the caller's date and time:
  `NOW` takes it whole, to the millisecond, and `TODAY` its date
  alone. Its signature is unchanged
  (`specs/0069-calc-functions-fourth-set.md`, ruling D 1).
- A formula that calls `NOW` or `INDIRECT` is fed by every edit, as
  one that calls `OFFSET` or `TODAY` is; neither keeps a formula any
  longer (`specs/0069-calc-functions-fourth-set.md`, ruling D 1 and
  "Lookup (P3)").

### Added

- `emend-calc` evaluates 89 more functions, 141 in all: logic and
  information, counting and statistics, math
  (`specs/0068-calc-functions-third-set.md`); text, date and time,
  lookup (`specs/0069-calc-functions-fourth-set.md`); financial and
  database (`specs/0070-calc-functions-fifth-set.md`). Desktop Excel
  checked them before the release: 72 agree in every case, and 17 have a
  case that differs or is refused, each a stated limit
  (`specs/0071-excel-check-and-release-0-4-0.md`,
  `records/excel-check-m12-2026-12-24.md`). `docs/calculation.md` lists
  each with what proves it.
- Five refusal classes: `code_page_not_read` and
  `reference_style_not_read` (`specs/0069`), `iteration_not_settled`
  and `computed_criterion` (`specs/0070`), `split_character`
  (`specs/0071`, ruling K 5).
- The comparison with `ironcalc` 0.9.1, run again at this release's
  code (`records/compare-ironcalc-2026-12-25-299ff15.md`). Every count
  is the one of the first run.
- Measured comparisons with `ironcalc` 0.9.1 and `office_oxide`
  0.1.17 over the test corpus, in the README and in
  `docs/measurements.md`
  (`records/compare-ironcalc-2026-12-17-f7d5939.md`,
  `records/compare-office-oxide-2026-12-17-df82441.md`). The
  measuring programs, `tools/ironcalc-compare` and
  `tools/office-oxide-roundtrip`, are outside the workspace and are
  not part of the published crates. The comparisons changed no
  library code (`specs/0067-ironcalc-comparison.md`).

### Changed to follow Excel before the release

The Excel check of 0.4.0 changed these functions, all new in 0.4.0
(`specs/0071-excel-check-and-release-0-4-0.md`, rulings G, K and O):

- `N` of an area gives `N` of its first cell.
- `INT` gives the next whole number when the number, at 15 digits, is
  that whole number.
- `PRODUCT` passes over a missing argument.
- `FLOOR(0,0)` is 0.
- `MODE` gives `#VALUE!` for a missing argument.
- `SMALL` drops the fraction of `k`, and gives `#NUM!` where `k` is
  under 1 or over the count.
- `MROUND` gives `#VALUE!` for a logical, in a cell or written. It
  rounds the quotient of the two doubles half away from 0, and takes a
  shortfall from a half of up to 2^-48 as a half.
- `REPT` gives `#VALUE!` for a count of 2147483648 or more, whatever the
  text.
- `FIND` and `SEARCH` count their start and their result in UTF-16
  units. `SEARCH` counts a question mark as one unit, and gives
  `#VALUE!` for an empty text to find where the start is one past the
  text's end.
- `MID` and `REPLACE` count in UTF-16 units, and refuse a piece that
  begins or ends inside a two-unit character.
- `WEEKNUM` takes a missing type as 1. `WEEKNUM` and `YEARFRAC` give
  `#VALUE!` for a logical.
- `TIMEVALUE` refuses a text whose minute or second is 60 or over,
  where it gave `#VALUE!`.
- `ADDRESS` quotes a sheet name for a full stop only when the name
  begins with it.
- `PV` and `FV` compute their formula at a rate of -1 and under. `PV` at
  -1 with a count of periods above 0 is `#DIV/0!`.
- `IRR` gives `#VALUE!` for an error among its values and for a guess of
  -1 or less, and `RATE` for a guess of -1 or less.
- A database function reads `TRUE` as its first column, written or in a
  cell, and its records end at the sheet's last row in use.

## 0.3.0 (2026-12-17)

### Changed

- `emend` and the new crate `emend-calc` read 0.3.0. Both build with
  Rust 1.89 and later, and the msrv check now covers both
  (`specs/0066-excel-check-and-release-0-3-0.md`, ruling A 11).
- The feature `autofit` turns on the new feature `numfmt`, whose
  renderer gives the text a number shows; the renderer moved there
  from `autofit` (`specs/0064-calc-functions-second-set.md`,
  decision 1 and ruling F 3).
- The README is shorter and task-first. The full description of
  reference repair, of column autofit and of every measurement moved
  to `docs/reference-repair.md`, `docs/autofit.md` and
  `docs/measurements.md`, and the build and test commands to
  `CONTRIBUTING.md`. No library code changed
  (`specs/0059-umya-comparison-and-docs.md`).
- The feature costs in the README and in `docs/measurements.md` are
  now one run's, measured at one commit
  (`records/size-0060-2026-12-12-e629446.md`). Ten of them were cited
  from the oldest of three records, and the printed figures change by
  up to 2412 bytes (`tables`). Against each cost's newest earlier
  reading the largest difference is 128 bytes. The `refs` row was
  measured again after the lexer's fix; its figures are in the `refs`
  bullet under Fixed. The `refs` row now also gives the lexer's cost
  alone. No library code changed
  (`specs/0060-size-figures-at-one-commit.md`).

### Added

- The crate `emend-calc`: formula calculation for emend.
  `recalc::recalculate` applies a list of edits to a workbook, computes
  every formula cell they feed, and records each value beside its
  formula; a formula it does not compute keeps its cached value, is
  reported, and makes the workbook ask Excel to recalculate on open. It
  evaluates the 52 functions a test corpus uses, each proved by that
  corpus or by a check in desktop Excel. `docs/calculation.md` lists
  them with the limits (`specs/0061-calc-survey-and-parser.md` to
  `specs/0066-excel-check-and-release-0-3-0.md`). The example
  `recalculate` is packaged with it.
- The feature `numfmt`: `numfmt::render(code, value, epoch)`, the text a
  number shows under a number format code. It turns on `dates`
  (`specs/0064-calc-functions-second-set.md`, decision 1 and ruling
  F 3).
- The feature `cache`: `Package::set_cached_value`,
  `Package::set_formula_with_value` and `Package::replace_formula`
  write a formula cell's cached value beside its formula, and a formula
  edit that drops the calculation chain without setting
  `fullCalcOnLoad`. A cached text with white space at either end is
  written with `xml:space="preserve"`
  (`specs/0065-calc-recalculation.md`, rulings M 3 and N 2;
  `specs/0066-excel-check-and-release-0-3-0.md`, ruling J 13).
- `docs/calculation.md`, and a section on calculation in the README and
  in `docs/measurements.md`.
- A measured comparison with `umya-spreadsheet` 3.1.1 over the test
  corpus (`records/compare-umya-2026-12-12-55269ed.md`). The measuring
  program, `tools/umya-roundtrip`, is outside the workspace and is not
  part of the published crate.
- Two example programs, `repair_rows` and `autofit_columns`, which the
  README's reference repair and autofit examples are taken from.

### Fixed

- `numfmt`, and so `autofit`: a number under a percent sign or a
  scaling comma is rounded to 15 significant digits after it is scaled
  and before it is rounded to the code's places, so 0.285 under a whole
  percent code shows `29%` as in Excel, where it showed `28%`
  (`specs/0064-calc-functions-second-set.md`, ruling G 1).
- `emend-calc`'s `PMT`, fixed twice before this release, agrees with
  Excel in every payment case the Excel check read. The second fix
  divides the numerator and the denominator by the growth; before it,
  the value was one unit in the last place above Excel's in the first
  round's cases (`specs/0065-calc-recalculation.md`, ruling V 3;
  `specs/0066-excel-check-and-release-0-3-0.md`, ruling G 2).
- `cargo doc -p emend` with warnings denied and no feature failed on a
  link to an item of the feature `cache`; the docs now build with every
  feature and with none.
- `refs`: an error value followed directly by an operator, as in
  `#N/A/A1`, ends where the value ends, so the reference or function
  after it is found; before, the lexer read `/` and the letters and
  digits after it as part of the error literal
  (`specs/0062-calc-values-and-operators.md`, "The lexer fix"). The
  feature now costs 7236 alone and 58780 over a build that has
  `rowcol` (`records/size-m11p2-p1a-2026-12-12-9cda41d.md`).

### Measured

- The core's budget at the 0.3.0 manifest is 456344 section bytes,
  2408 under the ceiling of 458752. The feature `numfmt` costs
  52544 over a build that has `dates`, `autofit` 103976 over
  the core probe and 53872 over a build that has `read`, and
  `cache` 11420 (`records/logs/m11p6-p4/README.md`).
- In desktop Excel, on a generated, fictional set of 1045 cases in its
  second round, every difference from `emend-calc` was fixed or is a
  stated limit (`records/excel-check-m11-2026-12-16.md`).

## 0.2.0 (2026-12-12)

### Added

- With the features `rowcol` and `refs`, reference repair for a row or
  column insertion or deletion: `Package::set_reference_repair(true)`
  makes the shift rewrite the references that point at the cells it moves,
  in cell, rule and validation formulas and in defined names
  (`specs/0054-reference-lexer.md`,
  `specs/0055-reference-repair-rows-columns.md`).
- With the same two features and the repair on, reference repair for a
  sheet's rename and removal. A rename rewrites each qualifier naming the
  sheet to the new name, in formulas, defined names, hyperlink locations,
  chart series formulas and pivot cache sources. A removal writes Excel's
  own forms, `#REF!` whole for a reference to the removed sheet
  (`specs/0056-reference-repair-sheets.md`;
  `specs/0058-excel-check-and-release-0-2-0.md`, ruling H 3).
- With the feature `autofit`, which turns on `dates` and `read`, a
  column's width fitted to what its cells show, measured from a table of
  advance widths of five openly licensed font families
  (`specs/0057-autofit.md`).

### Changed

- A part whose root element is never closed, or whose text holds a stray
  `<`, is refused by the rewriters with the error the core gives for a
  part that ends early, where before the part was written unclosed
  (`specs/0058-excel-check-and-release-0-2-0.md`, rulings A and B;
  `records/logs/m10p5-p1/README.md`).

### Measured

- The core's budget at the 0.2.0 manifest is 456360 section bytes, 2392
  under the ceiling of 458752, 96 more than the 0.1.2 manifest's 456264
  (`records/logs/m9p3-p1/gate.log`). The
  feature `refs` costs 58332 over a build that has `rowcol`, and
  `autofit` 104040 over the core probe and 54000 over a build that has
  `read` (`records/logs/m10p5-p4/gate.log`).
- In desktop Excel, on a generated, fictional set, the second of two
  rounds offered no repair on any output. Five differences from Excel's
  own edits are documented in the README
  (`records/excel-check-m10-2026-12-11.md`).

## 0.1.2 (2026-11-24)

### Added

- Two example programs under `crates/emend/examples/`, `edit_cell` and
  `new_workbook`, and `CONTRIBUTING.md`. Both are in the repository and
  outside the package (`specs/0052-launch-prep.md`).

### Changed

- The crate declares Rust 1.89, the lowest version it builds and passes its
  tests with, where 0.1.1 declared 1.98.1 (`specs/0051-msrv.md`,
  `records/logs/m9p1-p1/README.md`).
- The README opens with what the crate is for and when to use it
  (`specs/0050-newcomer-intro.md`).
- The README's size sentence cites the budget at the 0.1.2 manifest, 456264
  section bytes, 2488 under the ceiling of 458752, 16 more than at the 0.1.1
  manifest with the library's code unchanged
  (`records/logs/m9p3-p1/gate.log`).

### Measured

- The library's code is unchanged from 0.1.1, and the outputs its tests keep
  with all features are byte-identical to 0.1.1's: 4254 files on the host and
  4254 on `i686-unknown-linux-musl` (`records/logs/m9p3-p1/run.log`).

## 0.1.1 (2026-11-13)

### Added

- With the feature `rowcol`, an insertion or deletion that grows or cuts a
  shared formula group, or deletes its master, unshares the group, each
  member written with its own translated formula text, where before the
  insertion or deletion was refused. A member written before its master
  refuses with "a shared formula member precedes its master", and a
  member whose translated text would hold a reference below row or column
  1 or past the grid with "an unshared formula would leave the grid"
  (`specs/0048-the-two-refusals.md`, "The unshare").
- With the feature `comments`, on a sheet with a threaded comments
  relationship a cell a threaded comment names refuses every comment edit
  with "a cell has a threaded comment", and every other cell is edited as
  on any sheet, the threaded parts, the persons part and their
  relationships never written; a threaded comments part that cannot be
  read refuses with "a threaded comments part cannot be read"
  (`specs/0048-the-two-refusals.md`, "Threaded comments").

### Changed

- `remove_sheet` refuses a sheet a pivot cache sources with "a pivot cache
  sources the sheet": in the core, a cache whose worksheet source names the
  sheet by its `sheet` attribute; with the feature `tables`, by the name of
  a table on the sheet; with the feature `metadata`, by a defined name
  qualified with the sheet. A cache part that cannot be read refuses with
  "a pivot cache cannot be read". `package::PIVOT_CACHE_DEFINITION`,
  public before with the feature `read` alone, is public with no feature,
  the core's sheet removal reading it (`specs/0048-the-two-refusals.md`,
  "The pivot cache source", and Amendment 1).
- The README's size sentence cites the budget at the 0.1.1 manifest, 456248
  section bytes, 2504 under the ceiling of 458752
  (`records/logs/m8p3-p3/gate.log`); Milestone 8 part 2's size record measured
  456264 before the version changed (`records/size-m8p2-2026-11-10-8065795.md`);
  the 0.1.0 entry below cited Milestone 3 part 7's 436992 and stands as
  released.

### Measured

- Excel: after Milestone 8's changes, Microsoft Excel was asked to open the
  4848 files of Milestone 8 part 3's check, eight samples' outputs over the 39
  workbooks and the outputs the crate's tests keep with their inputs: on the
  corpus 311 passed and 1 needed a repair, the documented limit of a removed
  sheet's references, opened by hand with a repair offered; of the kept outputs
  1905 passed and 363 were refused, and of their inputs 1907 passed and 361
  were refused (`records/excel-check-m8-2026-11-12.md`).

### Not supported by design

- A removal does not undo a namespace declaration, or an emptied
  relationships part, that an earlier addition wrote; the result is valid
  (`specs/0049-excel-check-and-release.md`, ruling F).

## 0.1.0 (2026-10-29)

### Added

- The zip layer: an archive opened, every entry indexed with `u64` offsets, and
  the archive written back with every untouched entry byte for byte in its
  original place (`specs/0008-zip-layer.md`).
- The package layer: a part's XML streamed token by token with the exact input
  bytes each token covers, so a rewrite copies what it does not change
  (`specs/0009-package-layer.md`).
- Reading cells: the shared strings table and a streaming read of one
  worksheet's cells (`specs/0010-reading-cells.md`).
- Editing cells: a cell set to a number, a text or a boolean, or cleared, the
  worksheet part rewritten by streaming with every token the edit does not touch
  copied from the input (`specs/0011-editing-cells.md`).
- Styles: the number formats and cell formats read, and a cell format derived
  with a new number format; the feature `dates` adds a civil date and time to
  and from the serial number a cell holds (`specs/0012-styles.md`).
- Formulas: a formula written into a cell with no cached value, the calculation
  chain dropped and a full calculation asked for on load; nothing is evaluated
  (`specs/0013-formulas.md`).
- A new workbook from a fixed, fictional template carried in the crate, and
  sheets added, renamed, moved and removed
  (`specs/0016-new-workbook-and-sheets.md`).
- The fuller styles: a cell given a font, a fill, a border, an alignment and a
  protection without renumbering any style the workbook already has
  (`specs/0017-fuller-styles.md`).
- Rows and columns, with the feature `rowcol`: row and column insertions and
  deletions (`specs/0018-rows-and-columns.md`).
- Names, links, properties and protection, with the feature `metadata`: defined
  names, hyperlinks, document properties and protection
  (`specs/0019-names-links-properties-protection.md`).
- Validations and conditional formats, with the feature `rules`
  (`specs/0020-validation-and-conditional-formatting.md`).
- Tables, with the feature `tables` (`specs/0021-tables.md`).
- Comments and images, with the features `comments` and `images`
  (`specs/0022-comments-and-images.md`), grown by
  `specs/0028-images-and-comments-second-half.md` (removal, anchors, the comment
  box).
- Rich text, with the feature `richtext`: runs with their own font in a cell,
  and with `comments` in a comment (`specs/0024-rich-text.md`).
- Sheet and print settings, with the feature `sheetprops`: the tab colour, the
  sheet view, the print options, margins, page setup, headers and footers
  (`specs/0025-sheet-and-print-settings.md`).
- Grouping and line styles, with the feature `rowcol`: outline levels on rows
  and columns with their hidden and collapsed flags, and a style on a whole row
  or column (`specs/0026-grouping-and-line-styles.md`).
- Read-back, with the feature `read`: a cell's format, the column and row
  formats and the sheet's settings read as the types the writers take
  (`specs/0027-read-back.md`).
- The worksheet copy, with the feature `copy`: a sheet copied within its
  workbook, its comments carried with `comments` too
  (`specs/0028-images-and-comments-second-half.md`).
- Read breadth, with the feature `read`: the named styles, the differential
  styles and the default font read as the types the writers take, and a colour
  resolved to the RGB the workbook defines for it through the palette and the
  theme (`specs/0032-read-breadth-styles.md`).
- Read breadth, with the feature `read`: the part kinds a package holds and the
  parts each sheet relates, counted; the pivot tables read with their caches'
  sources and field names; and the external links read with their targets as
  written (`specs/0033-read-breadth-survey.md`).
- Charts read, with the feature `charts`: each chart a sheet's drawing anchors,
  with its plots and their series references, its title, axes, legend, pivot
  source and style (`specs/0034-charts-read.md`).
- Charts write, with the feature `charts`: a bar, column, line, pie, scatter
  or area chart added to a sheet from series references the caller names, with
  its title, axis titles and legend, anchored as an image is
  (`specs/0035-charts-write-first-set.md`).
- Charts write, the second set, with the feature `charts`: doughnut, radar,
  bubble and stock charts, the 3D bar, line, pie and area charts, combined
  charts with a second plot on a secondary axis, series colours, data labels
  and axis number formats, and a chart removed from a sheet with the parts only
  it reaches (`specs/0036-charts-write-second-set.md`).
- Chartsheets, with the feature `charts`: a chartsheet's chart read as a
  worksheet's; a chartsheet added holding one chart; its chart removed and
  another added; and a chartsheet renamed, moved and removed with the sheet
  calls (`specs/0038-chartsheets.md`).
- Chart kinds and formatting, with the feature `charts`: the surface, 3D
  surface and of-pie charts, and on a chart's series a marker, a line's width
  and dash, and formatted data points, each where the kind takes it
  (`specs/0039-chart-kinds-and-formatting.md`).
- Analytic chart elements, with the feature `charts`: a series' trendline and
  error bars, a chart's drop lines, high-low lines and up-down bars, and its
  axes' scaling, units, label and tick mark skips and a date category axis,
  each where the kind takes it (`specs/0040-analytic-chart-elements.md`).
- Chart text and in-place edits, with the feature `charts`: a written chart's
  title, axis titles, axis labels, data labels and legend given a size, bold,
  italic, a colour and a typeface, and the chart a style value; a kept chart's
  title and a kept series' name and references changed in place, every other
  byte of its chart part kept (`specs/0041-chart-text-and-edits.md`).
- Gradient fills and named styles: a cell format's or a differential style's
  fill given a linear or path gradient of stops, written and read typed; a
  named style added to the styles part by name, and a cell format naming it
  (`specs/0042-gradient-fills-and-named-styles.md`).

### Changed

- `SharedStringItem`, formerly `Item` (`specs/0030-carries-and-api-changes.md`).
- `SharedStringItems`, formerly `Items`
  (`specs/0030-carries-and-api-changes.md`).
- `CellKind`, formerly `Kind`, the crate root's re-export following the rename
  (`specs/0030-carries-and-api-changes.md`).
- `ContentTypeDefault`, formerly `Default`
  (`specs/0030-carries-and-api-changes.md`).
- `HyperlinkTarget`, formerly `Target`
  (`specs/0030-carries-and-api-changes.md`).
- `Archive::prefix_len` made crate-private, compiled for the crate's own tests
  only (`specs/0030-carries-and-api-changes.md`).

### Fixed

- An image or chart added to a sheet whose drawing part has a self-closing
  `<xdr:wsDr/>` root: the shared drawing writer reads the root as an empty
  drawing and appends to it, where it refused before, "a drawing part or its
  relationship cannot be read" (`specs/0037-measurement-and-close.md`,
  decision 3 A).
- A sheet or chartsheet added to a workbook whose root binds no prefix for the
  relationships namespace, as openpyxl writes it: the new `<sheet>` element
  declares the namespace itself, as openpyxl's do, where the add refused before,
  "the workbook root binds no prefix for the relationships namespace"
  (`specs/0043-measurement-and-close.md`, decision 3 A).
- An of-pie plot with no split: no `splitType` element is written, the schema's
  default being `auto`, where `auto` was written and Excel refused the chart
  (`specs/0045-publish.md`, fix 1; `records/excel-check-m7-2026-10-26.md`).
- A workbook element the rewrite creates, `workbookProtection`, `definedNames`
  or `calcPr`: it goes immediately before the next main-namespace child in
  schema order, or before the root's end tag, so an element of another namespace
  that Excel wrote after `workbookPr` stays before it, where the created element
  went before that one and Excel refused the order (`specs/0045-publish.md`, fix
  2, decision 1 A; `records/excel-check-m7-2026-10-26.md`).
- A new scatter plot of `ScatterStyle::None`: `add_chart` and `add_chartsheet`
  refuse it, "a new scatter plot takes a scatter style other than none", where
  the style was written and Excel refused it; the reader keeps `None`
  (`specs/0045-publish.md`, fix 3, decision 2 A;
  `records/excel-check-m7-2026-10-26.md`).
- A chartsheet's only chart: a write that would leave a chartsheet's drawing
  with no chart frame is refused, "a chartsheet keeps its chart", where the
  empty drawing was written and Excel refused it; a removal and an addition in
  one write replace the chart (`specs/0045-publish.md`, fix 4;
  `records/excel-check-m7-2026-10-26.md`).
- A moving-average trendline's period: a period outside 2 to 255 is refused, "a
  moving-average period is 2 to 255", where 65535 was written and Excel refused
  it (`specs/0045-publish.md`, fix 5; `records/excel-check-m7-2026-10-26.md`).

### Measured

- Fidelity: each of the four editing samples (copy a sheet, move an image's
  anchor, remove an image, size a comment box) ran over the 27 workbooks of the
  private test corpus, and on the host all 27 outputs were written and opened in
  LibreOffice, as were all 27 inputs
  (`records/m3p6-p4-copy-2026-10-08-9cfd92e.md`,
  `records/m3p6-p4-anchor-2026-10-08-9cfd92e.md`,
  `records/m3p6-p4-removeimage-2026-10-08-9cfd92e.md`,
  `records/m3p6-p4-commentbox-2026-10-08-9cfd92e.md`).
- In the copy sample, 784 of the 917 zip entries on the host came back byte for
  byte: the entries the copy did not touch
  (`records/m3p6-p4-copy-2026-10-08-9cfd92e.md`).
- Of the 1093 output files the crate's and the copy tool's tests keep,
  LibreOffice opened 1082; the record's own sections explain the eleven it did
  not (`records/m3p6-open-2026-10-08-9cfd92e.md`).
- Size: the core's budget figure, the core probe over a binary that links only
  `zip` and `quick-xml`, is 436992 section bytes, 21760 under the ceiling of
  458752 (`records/size-m3p7-2026-10-09-09d2e0f.md`).
- Speed and memory: on generated workbooks up to a 5025024826-byte sheet entry,
  the streaming samples peaked between 7400 and 8004 kB on every tier they
  completed, and throughput ran from 2.9 to 4.8 MB/s on the host and from 1.9 to
  3.2 MB/s on the static target, the largest tier's figures including the
  raw-copy samples, whose rewriting samples ran at 1.8 to 3.7 MB/s
  (`records/scale-m3p1-2026-10-02-6578925.md`).
- Excel: Microsoft Excel was asked to open the 6018 files of Milestone 7 part
  1's check, every sample's outputs on the private test corpus and the outputs
  the crate's tests keep with their inputs: on the corpus 1528 passed and 32
  needed a repair, of the kept outputs 1864 passed and 365 were refused, and of
  their inputs 1874 passed and 355 were refused; Milestone 7 part 2 fixed five
  of the causes and documented the rest as limits
  (`records/excel-check-m7-2026-10-26.md`).
- After the fixes, Microsoft Excel was asked to open the 4640 files of Milestone
  7 part 2's check, six samples' outputs over the 27 workbooks and the outputs
  the crate's tests keep with their inputs: on the corpus 159 passed and 3
  needed a repair, the two documented limits' three outputs, opened by hand with
  a repair offered; of the kept outputs 1878 passed and 361 were refused, and of
  their inputs 1881 passed and 358 were refused
  (`records/excel-check-m7p2-2026-10-28.md`).

### Not supported by design

- emend does not evaluate formulas (it stores formula strings and reads cached
  values), does not render, does not autofit, and does not fix up references on
  row or column insertion.
- A cell edit on a table's header row changes the cell and not the table's
  column name; the two must be kept in step by the caller, or Excel repairs the
  file (`specs/0045-publish.md`).
- A sheet removed leaves every reference to it, and to its tables, in other
  sheets' formulas and defined names as they were, as insertions and deletions
  leave references (`specs/0045-publish.md`).
