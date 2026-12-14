# calc-survey fixtures

## The recalculation controls (specs/0065-calc-recalculation.md, rulings R 7, S 5 and S 9)

| File | sha256 |
|------|--------|
| `recalc-control-1.xlsx` | `5e84e0cfa6f1fe32c993f31cdbcae34ad0620181688b60ba3aac03e70e8d4f4e` |
| `recalc-control-2.xlsx` | `baf661060b94a5a7d93e6a096e5624ea4196474ff244fc94cff35667f9f067f4` |

Both are fictional. Each holds one worksheet: `A1` is 2, and `B1` holds the
formula `A1*3` with the cached value 999 where 6 is right. The first does
not ask for a full calculation on load. The second does: its workbook part
ends with `<calcPr fullCalcOnLoad="1"/>`, and every other entry is the
first's bytes.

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
