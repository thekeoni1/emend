# Milestone 14 part 3, the close-out: the calls of the changelog at 0.4.0 and now (specs/0076 ruling Z 5)

`CHANGELOG.md` and `docs/calculation.md` say what `emend-calc` 0.4.0 gives for some calls. This record holds the runs those sentences rest on: 43 calls at three commits.

- `v0.4.0`, c819ec8: the published version.
- e7eda0b: main as pushed, before this part.
- c3dfea9: main after the part's last phase. The commits after it change no code.

## How they were run

`run.sh` makes one workbook, whose column B holds `IF(A1>0,<call>,0)` for each call, every one caching 999. At each commit it builds the crate's own example `recalculate` from a copy of the tree, with one change: the example also prints
each formula it keeps, with its class (`keep.py`). The example sets A1 to 1 and writes the workbook; `table.py` reads the values back from the sheet's XML, so `-0` below is what stands in the file. A refused formula still holds 999
there and is in the report; `table.py` stops if one is not. No date is given to `recalculate`. The host is x86_64 Linux; i686 was not run.

D1 of the workbook is 7. It has one sheet, `Data`, and no sheet `Gone`. E9 is empty.

## What each gave

| Call | v0.4.0 | e7eda0b | c3dfea9 |
|---|---|---|---|
| `FV(0.1,360,-100,1000)` | -1152 | -1152 | -1152 |
| `PPMT(0.1,360,400,1000)` | 15.200000000000003 | 15.200000000000003 | -10.399999999999991 |
| `PMT(-0.99,160,1000,500)` | #NUM! | #NUM! | #NUM! |
| `RATE(400,-0.029063,0.27892202581679004,448193000000000,0,0.0816)` | 0.10419757964575388 | 0.10419757964575388 | 0.10419757964575388 |
| `RATE(1,782342.4807041663,-5.459894911324844E-10,-782342.4807041655,0,0.4757717898047935)` | 0.1424384564714602 | 0.1424384564714602 | 0.1424384564714602 |
| `RATE(2,-160,64,260,0,0.3)` | 0.25000003952586697 | 0.25000003952586697 | 0.2500000151694072 |
| `RATE(240,0,-0.1163470997962509,1000000000)` | refused, IterationNotSettled | refused, IterationNotSettled | refused, IterationNotSettled |
| `PV(0.1,200,0,-1000000)` | 0.005265783142860414 | 0.005265783142860414 | 0.005265783124294592 |
| `PV(0.1,400,0,-1E20)` | -0 | -0 | 2772.847191210572 |
| `PV(0.07/12,240,-3.90604)` | 503.8108296746264 | 503.8108296746264 | 503.8108296746264 |
| `HOUR("10:30")` | refused, DateTextNotRead | refused, DateTextNotRead | 10 |
| `MINUTE("10:30")` | refused, DateTextNotRead | refused, DateTextNotRead | 30 |
| `SECOND("10:30:15")` | refused, DateTextNotRead | refused, DateTextNotRead | 15 |
| `TIMEVALUE("10:30")` | 0.4375 | 0.4375 | 0.4375 |
| `TIMEVALUE("24:00")` | refused, DateTextNotRead | refused, DateTextNotRead | 0 |
| `TIMEVALUE("10:60")` | refused, DateTextNotRead | refused, DateTextNotRead | 0.4583333333333333 |
| `TIMEVALUE("99:00")` | refused, DateTextNotRead | refused, DateTextNotRead | 0.125 |
| `TIMEVALUE("10:99")` | refused, DateTextNotRead | refused, DateTextNotRead | 0.48541666666666666 |
| `TIMEVALUE("25:60")` | refused, DateTextNotRead | refused, DateTextNotRead | refused, DateTextNotRead |
| `TIMEVALUE("10:30:60")` | refused, DateTextNotRead | refused, DateTextNotRead | refused, DateTextNotRead |
| `VALUE("10:30")` | refused, DateTextNotRead | refused, DateTextNotRead | refused, DateTextNotRead |
| `"10:30"+1` | refused, DateTextNotRead | refused, DateTextNotRead | refused, DateTextNotRead |
| `INDIRECT("Gone!A1")` | refused, CellRefused | refused, CellRefused | #REF! |
| `INDIRECT("[1]Data!D1")` | refused, CellRefused | refused, CellRefused | #REF! |
| `INDIRECT("[Book1.xlsx]Data!D1")` | #REF! | #REF! | refused, CellRefused |
| `INDIRECT("Book1.xlsx!D1")` | refused, CellRefused | refused, CellRefused | refused, CellRefused |
| `INDIRECT("D1,D1")` | refused, UnionOperator | refused, UnionOperator | #REF! |
| `SUM(INDIRECT("Gone!A1:A3"))` | refused, CellRefused | refused, CellRefused | #REF! |
| `ROWS(INDIRECT("Gone!A1:A3"))` | 3 | 3 | #REF! |
| `COLUMNS(INDIRECT("Gone!A1:B3"))` | 2 | 2 | #REF! |
| `ROW(INDIRECT("Gone!A1"))` | 1 | 1 | #REF! |
| `INDIRECT("R1C4",FALSE)` | refused, ReferenceStyleNotRead | refused, ReferenceStyleNotRead | 7 |
| `INDIRECT("R1C4",E9)` | refused, ReferenceStyleNotRead | refused, ReferenceStyleNotRead | 7 |
| `INDIRECT("R1C4",0)` | refused, ReferenceStyleNotRead | refused, ReferenceStyleNotRead | 7 |
| `PRODUCT(-1,0)` | -0 | -0 | 0 |
| `FV(0,3,0)` | -0 | -0 | 0 |
| `FV(1,60,-1000,1000)` | -0 | -0 | 0 |
| `-(A1-A1)` | -0 | -0 | 0 |
| `PV(-0.5,60,-500,1000)` | -0 | -0 | 0 |
| `PV(0.05,10,-100,500,1)` | 503.82554079402547 | 503.82554079402547 | 503.8255407940255 |
| `RATE(1,-1.97,-3.8546943414985435E-13,1.9700000000000533,0,-0.9981353420693326)` | -0.8622448642732258 | -0.8622448642732258 | -0.862140942719905 |
| `INDIRECT("'[Book1.xlsx]Data'!D1")` | refused, CellRefused | refused, CellRefused | refused, CellRefused |
| `ROWS(INDIRECT("[Book1.xlsx]Data!A1:A3"))` | #REF! | #REF! | refused, CellRefused |

## What it shows

- 0.4.0 writes a result of -0 as `-0`. Main writes `0`.
- `INDIRECT` to a sheet that is not there was refused by 0.4.0, but `ROWS`, `COLUMNS` and `ROW` of it gave a number: 3, 2 and 1. All are `#REF!` now.
- `INDIRECT("[Book1.xlsx]Data!D1")` was `#REF!` and is refused now. The quoted form was refused and is.
- The faults not fixed are in 0.4.0 too, but two of the figures differ: `PPMT(0.1,360,400,1000)`, 15.200000000000003 there and -10.399999999999991 now, and `RATE(2,-160,64,260,0,0.3)`, 0.25000003952586697 there and 0.2500000151694072 now.
  The exact values are in `records/logs/m14p3-p5/README.md` and, for `RATE` where an amount is lost, `records/logs/m14p3-p4/README.md`.
- `RATE(240,0,-0.1163470997962509,1000000000)`, whose root is 0.1, is refused at all three, and the report names it. A wrong number and a `#NUM!` are written like any other value.

An earlier run gave the same lines and values; its table was not made, since `table.py` read the class of a refusal wrongly. That was mended and the whole run again. No fresh session has read this record.

## Files

| File | What it is | sha256 |
|---|---|---|
| run.log | the run, whole | 3ac581c6d6e9b20949db2ca2d22cfed22b7c183ecee6ced52be58ca243532dd2 |
| run.sh | its script | 61088629318b051277f73aac1020a1790136dc137274a8fa7e73c14e82143e27 |
| calls.txt | the 43 calls | 10f8ad706ce215fe04e057d9faafd8c46d250d8dabfec2c6ce3e828ce0b07063 |
| make-workbook.py | makes the workbook | 27693952c50f025f6ba6a3ea858f7b375ed7d9c6c86ac7c4ec0675caf968e0d0 |
| keep.py | makes the example print what it keeps | 01b2f6d8ae771bf2e374ba90c628b3789c2e16bbac3c8063b3e143ab926285de |
| table.py | makes the table | cfeeabe7115cafda988ef910816e2d021a7199a14123d5c6baf61d3a71be5b5d |
