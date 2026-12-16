# emend-calc

emend-calc recalculates the formulas of an .xlsx workbook that an edit
feeds. It reads the workbook through `emend`, applies your edits, works
out the value of every formula cell they reach, and records each value
beside its formula, so the file opens with the new results.

It evaluates the 52 functions a test corpus of real workbooks uses. A
formula it cannot evaluate keeps its cached value and is named in the
report. The full description, the list of functions with what proves
each one, and the limits are in `docs/calculation.md` in the repository:
<https://github.com/thekeoni1/emend/blob/main/docs/calculation.md>.

## Install

```toml
[dependencies]
emend = "0.3"
emend-calc = "0.3"
```

emend-calc builds with Rust 1.89 and later. It depends on `emend` and
nothing else, and turns on the `emend` features it needs (`refs`,
`dates`, `numfmt`, `metadata`, `tables`, `cache`).

emend-calc's interface uses types of `emend`, such as `Package` and
`CellRef`. Before 1.0, a minor release of either crate may change the
interface.

## Licence

Licensed under either the MIT licence (`LICENSE-MIT`) or the Apache
licence (`LICENSE-APACHE`), at your option.
