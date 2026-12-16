# calc-survey fixtures

## The recalculation controls (specs/0065-calc-recalculation.md, rulings R 7, S 5 and S 9)

| File | sha256 |
|------|--------|
| `recalc-control-1.xlsx` | `5e84e0cfa6f1fe32c993f31cdbcae34ad0620181688b60ba3aac03e70e8d4f4e` |
| `recalc-control-2.xlsx` | `baf661060b94a5a7d93e6a096e5624ea4196474ff244fc94cff35667f9f067f4` |
| `recalc-control-3.xlsx` | `68ac6764cc3ec8d1172107adc173530b03d30f9dd90cf1f8412f1d9be517dcc9` |

The three controls are fictional. The first two each hold one worksheet:
`A1` is 2, and `B1` holds the formula `A1*3` with the cached value 999
where 6 is right. The first does not ask for a full calculation on load.
The second does: its workbook part ends with
`<calcPr fullCalcOnLoad="1"/>`, and every other entry is the first's
bytes.

Generator: `calc-survey --recalc-controls <directory>`
(`tools/calc-survey/src/harness.rs`, `controls`), calc-survey 0.1.0 on
emend 0.2.0 at the commit that adds these files, built with
rustc 1.98.1. The test
`harness::tests::the_committed_controls_are_the_generators` checks that the
files are what the generator writes.

The harness's driver has the pinned LibreOffice image open each control,
recalculate on load, and save a copy. The second pass passes the controls
only when each copy holds 6 at `B1`. Without that the second proof counts
for nothing.

## The third control (specs/0065, ruling U 4 to U 6)

`recalc-control-3.xlsx` is fictional; every number in it is made up or
computed by the generator. It measures; it gates nothing.

- `Sheet1`: a rate 0.0045 at `B1`, 36 periods at `B2`, a principal of
  25000 at `B3`, and the payment `PMT(B1,B2,-B3)` at `B4`. Rows 6 to 41
  are one period each: `A` the period, `B` the balance (`B3`, then the
  row above's `E`), `C` the interest `B*$B$1`, `D` the principal part
  `$B$4-C`, `E` the next balance `B-D`.
- `Sheet2`: the same, with `B4` the number emend-calc computes for the
  payment, and no function.
- `Sheet3`: 0.1, 0.2 and 0.3 at `A1:C1`, and from `E2` down fourteen sums
  and differences near 0, such as `0.1+0.2-0.3`, `(0.1+0.2)-0.3` and
  `A1+(B1-C1)`. The generator works out the double IEEE arithmetic gives
  for each.

Every formula's cached value is the one emend-calc evaluates. Numbers are
written as Rust's shortest text that reads back as the same double.

Generator: `calc-survey --recalc-controls <directory>` (`control_3` in
`tools/calc-survey/src/harness.rs`), calc-survey 0.1.0 on emend 0.2.0 at
the commit that adds this file, built with rustc 1.98.1. The test
`harness::tests::control_3_is_the_committed_fixture_and_its_run_writes_both_forms`
checks that the file is what the generator writes.
Written again by the same mode at the commit of `specs/0066` ruling G 2,
which changes how emend-calc works out `PMT`: the payment at `B4` of
both sheets and the 65 cells of each that follow from it changed in
their last digits; nothing else.
Written again by the same mode at the commit of `specs/0066` ruling J 1,
by which emend-calc gives 0 for a result near 0 of a formula's outermost
`+` or `-`: on `Sheet3` thirteen of the fourteen cells near 0 (all but
`100.1-100-0.1`), and `E41` of `Sheet1` and of `Sheet2`, now hold 0;
nothing else.

The same mode also writes the run's output, `control-3-out.xlsx`, and its
manifest `control-3.tsv`. These are not committed. The run raises the
principal by 1 on `Sheet1` and `Sheet2` in one call, with no date given,
as a run does. LibreOffice copies the output, and the second pass counts
how each written cell agrees with the copy: `same_double`, `digits_15`,
or `digits_15_two_step`, where the copy's number is the double rounded
to 16 significant digits and then to 15, halves away from 0, as
LibreOffice's writer gives it (specs/0065 rulings W 3 and W 4). Each
cell near 0 is counted by whether the copy holds the IEEE double to 15
digits (`ieee_15`), the same in two steps (`ieee_15_two_step`), 0, or
another value. The values of every cell go to `control-3-values.tsv` in the
scratch directory.
