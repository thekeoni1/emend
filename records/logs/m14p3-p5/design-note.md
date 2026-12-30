# M14 part 3 P5: the design note (specs/0076, ruling S)

Written at 45d45a1; the last code commit is 2f15325. No code and no case file is in the tree. The corpus was not read.
P5 is the reference run over the 24, P1's 15 moved functions and P4's limits, the size, and the whole-workbook run.

In short: a draft of the case file, 648 cases over 48 names, is written outside the tree and was run once more through
the pinned LibreOffice image and through a second reference of exact values. I read no difference as a new fault. The
choices of rulings A to S have a case each but for the gaps section 4 names. Eight ASKs are at the end.

"LO" is the pinned LibreOffice image, 25.2.3. What it gives is evidence about LibreOffice, not about Excel. "Held" is an
answer of Excel in `records/logs/m12p4-excel`.

## 1. The probe

Under `<phase>/probe/`: `gen.py` writes the draft `p.txt` (a copy is `<phase>/draft-0076.txt`), `lo.sh` runs it, and
`compare.txt` is the case tool's output. `calc-survey` was built from 45d45a1. The drive had 45436 MiB free.

| | Cases |
|---|---|
| written, and read back, with the two controls | 650, 650 |
| stale, missing, mismatched | 0, 0, 0 |
| controls back at 6 | 2 of 2 |
| agree | 404 |
| of these the same double; 15 digits; by LO's two steps; an error; a text; a boolean | 169; 106; 1; 86; 31; 11 |
| differ | 208 |
| refused | 36 |
| differ or refused with no tag | 0 |

The control: with pv-4's copy value changed the counts are 403 and 209. Of the 208, 38 have an `LO-` cause (section 3) and
170 a choice's tag (section 4).

I ran the probe several times while writing it. Each rerun followed a change of the draft's cases or tags, or a mistake
of mine: one comparison read a workbook older than the draft, and one case named a sheet the workbook does not have. No
rerun followed a change of the crate, which is 2f15325's throughout.

## 2. The case file, by function

The form is `0075.txt`'s: ASCII, five fields, the two controls first, `# tags:` and `# not-sent:` lines, every value
fictional. A number of more than 15 digits stands in a cell (`specs/0075` ruling U 8); a script found none in a formula.

The 24:

| Function | Cases | Agree | Differ | Refused |
|---|---|---|---|---|
| `AREAS` | 10 | 8 | 0 | 2 |
| `CUMIPMT` | 26 | 8 | 18 | 0 |
| `CUMPRINC` | 17 | 5 | 12 | 0 |
| `DB` | 34 | 15 | 19 | 0 |
| `DCOUNTA` | 7 | 6 | 1 | 0 |
| `DDB` | 24 | 10 | 14 | 0 |
| `DGET` | 8 | 6 | 2 | 0 |
| `DOLLAR` | 17 | 12 | 5 | 0 |
| `DPRODUCT` | 9 | 8 | 1 | 0 |
| `DSTDEV` | 8 | 3 | 5 | 0 |
| `DSTDEVP` | 6 | 4 | 2 | 0 |
| `DVAR` | 7 | 2 | 5 | 0 |
| `DVARP` | 5 | 3 | 2 | 0 |
| `EFFECT` | 17 | 6 | 11 | 0 |
| `ERROR.TYPE` | 12 | 12 | 0 | 0 |
| `FIXED` | 28 | 23 | 5 | 0 |
| `ISPMT` | 13 | 11 | 2 | 0 |
| `ISREF` | 14 | 11 | 2 | 1 |
| `MIRR` | 21 | 12 | 9 | 0 |
| `NOMINAL` | 15 | 4 | 11 | 0 |
| `SLN` | 12 | 10 | 2 | 0 |
| `SYD` | 16 | 11 | 5 | 0 |
| `TYPE` | 14 | 9 | 5 | 0 |
| `XNPV` | 21 | 4 | 17 | 0 |
| 24 names | 361 | 203 | 155 | 3 |

P1's moved functions. `RATE` is one of P4's limits too:

| Function | Cases | Agree | Differ | Refused |
|---|---|---|---|---|
| `EXP` | 13 | 13 | 0 | 0 |
| `FV` | 12 | 7 | 5 | 0 |
| `IPMT` | 6 | 4 | 2 | 0 |
| `IRR` | 7 | 2 | 4 | 1 |
| `LN` | 11 | 9 | 2 | 0 |
| `LOG` | 18 | 14 | 4 | 0 |
| `LOG10` | 10 | 8 | 2 | 0 |
| `NPER` | 9 | 7 | 2 | 0 |
| `NPV` | 10 | 9 | 1 | 0 |
| `PMT` | 7 | 7 | 0 | 0 |
| `POWER` | 27 | 22 | 5 | 0 |
| `PPMT` | 6 | 4 | 2 | 0 |
| `PV` | 12 | 5 | 7 | 0 |
| `RATE` | 18 | 4 | 7 | 7 |
| `^` | 17 | 14 | 3 | 0 |
| 15 names | 183 | 129 | 46 | 8 |

P4's other limits:

| Function | Cases | Agree | Differ | Refused |
|---|---|---|---|---|
| `HOUR` | 12 | 8 | 0 | 4 |
| `INDIRECT` | 45 | 34 | 7 | 4 |
| `MINUTE` | 8 | 5 | 0 | 3 |
| `SECOND` | 8 | 5 | 0 | 3 |
| `TIMEVALUE` | 23 | 15 | 0 | 8 |
| 5 names | 96 | 67 | 7 | 22 |

Four names carry a ruling's case and no more, and have fewer than five:

| Function | Cases | Agree | Differ | Refused |
|---|---|---|---|---|
| `PRODUCT` | 3 | 3 | 0 | 0 |
| `STDEV` | 1 | 1 | 0 | 0 |
| `TRIMMEAN` | 1 | 1 | 0 | 0 |
| `VALUE` | 3 | 0 | 0 | 3 |
| 4 names | 8 | 5 | 0 | 3 |

- 246 cases have no tag: a page's own examples, whole numbers, two decimals, exact results, both ends of the
  doubles, one error passed on and one text a function.
- The older files hold cases of P1's functions and of the time functions already. I repeat a held input three times on
  purpose, `LOG` by 0 or 1, `NPER(0,0,100)` and `RATE(0,-200,8000)`, so that a cause rests on Excel's answer.
- `# not-sent:` lists isref-13 and areas-10, `ISREF(A1,B2)` and `AREAS(A1,B2)`: as I know Excel, it does not take a
  formula with an argument too many. I hold no source for that.
- A new test in `cases/tests.rs`, on the 0075 test's model: 44 names at five cases or more, the four others by name with
  their counts, no further name, every listed tag used, the `LO-` tags being the four of section 3. The test's search for
  `NAME(` does not fit `^`, nor the two forms of `VALUE`'s that are arithmetic; it names those three exceptions.

The commit's own count is the one that stands. I expect it to be this one.

## 3. LO causes

| Tag | Cases | LO gives | The rule and its source |
|---|---|---|---|
| `LO-error-kind` | 28 | another error, mostly `#VALUE!` | `CUMIPMT` 7, `CUMPRINC` 4, `EFFECT` 2, `NOMINAL` 3, `XNPV` 1, `DGET` 1: the page names `#NUM!` for the case. `MIRR` 2: the page names `#DIV/0!`. `LN` 2, `LOG` 3, `LOG10` 1, `NPER` 1, `RATE` 1: held, by ln-7, ln-8, log-3, log-11, log-12, log10-8, nper-4 and rate-16 |
| `LO-no-error` | 4 | a number | `EFFECT` at a rate of 0 is `#NUM!`; `XNPV`'s date before the first is `#NUM!`, and a number that is no valid date `#VALUE!` |
| `LO-type` | 2 | 1 and 8 | `TYPE`'s table: a logical value is 4 |
| `LO-blank-condition` | 4 | the records of the other row alone | "To perform an operation on an entire column in a database, enter a blank line below the column labels in the criteria range." |

Held inputs differ from the case's in form for two: log-3 is `LOG` of an empty cell where the case is `LOG(0)`, and the
criteria of the last row hold a blank line after another line, where the page speaks of a blank line alone (ASK 1).

A rule that rests on ECMA-376 alone never gets an `LO-` tag (ruling J 2). Its tag is `J2-standard`.

## 4. Every choice of rulings A to S, with its case

The last column counts the cases LO differs on and those we refuse. A choice LO shares is tagged too. An id such as
exp-12-13 stands for exp-12 to exp-13. "note" in the first column is a choice of a design note that no item numbers.

### P1 (rulings A to I)

| Item | The choice | Tag | Cases | Differ, refused |
|---|---|---|---|---|
| A 2 | `PV`, `FV`, `PMT`, `NPER`, `NPV` keep the formulas of 0.4.0: a small rate | `A2-small-rate` | pv-8-9 fv-8-9 pmt-7 nper-8-9 npv-6-7 | 4, 0 |
| A 2 | a long term | `A2-long-term` | pv-10-11 fv-10-11 | 3, 0 |
| A 2 | a term that is not whole | `A2-part-term` | pv-12 fv-12 | 1, 0 |
| A 3 | `LOG` with a base is the quotient; a base of 2 exact | `A3-log-base` | log-11-18 | 0, 0 |
| A 4 | a root of a number below 0 keeps Excel's double | `A4-negative-root` | power-22-24 operator-power-15 | 0, 0 |
| A 7 | a result below 2.2E-308 is kept | `A7-below-2E-308` | exp-12-13 power-17-18 operator-power-16 | 3, 0 |
| A 8 | exact powers of 1024 and 0.25 | `A8-exact-base` | power-1-2 | 0, 0 |
| C 1, I 5 | `IRR` and `RATE` from a guess next above -1 are refused | `I5-guess-beside-1` | irr-6 rate-6 | 0, 2 |
| D 2 | `IRR` over -1E308 and 1E308 | `D2-far-apart-1E308` | irr-7 | 1, 0 |
| E 1 | 2^-1075 is 0 | `E1-half-least` | power-19 | 1, 0 |
| E 3 | a square to 2.5 on a middle far down | `E3-square-far-down` | power-25 | 1, 0 |
| F 1, F 6 | a square to a power not whole, on a middle | `F6-square-on-middle` | power-20-21 operator-power-17 | 0, 0 |
| G 2 | a 0 with a sign as a base | `G2-zero-sign` | power-26-27 | 1, 0 |
| H 1 | a discount of exactly 2^-1075 is 0 | `H1-discount-at-half-least` | npv-10 | 0, 0 |
| H 1 | one beside it, inside the claim's exception, is the least double | `H1-near-the-middle` | npv-8 | 1, 0 |
| I 2 | a mean on a middle under `TRIMMEAN` | `I2-mean-on-middle` | trimmean-1 | 0, 0 |

- A 5: irr-5's other root and the long flows have their cases in `0070.txt` (`A7-other-root`, `D3-long-flow`); not
  repeated. C 3's call is there too, rate-17, which Excel answered.
- D 2 says `IRR` over -1E308 and 1E308 "is 0". It gives 3.8277556198403516E-17, and its test accepts a value near 0.
  Nothing is wrong; the words are loose.
- Item B 3 has the case of I 5.

### P2 (rulings J to M)

| Item | The choice | Tag | Cases | Differ, refused |
|---|---|---|---|---|
| J 2 | a rule of ECMA-376 where the page is silent | `J2-standard` | syd-1-4 db-12-17 ddb-11-16 effect-1-5 nominal-1-5 cumipmt-18-19 cumprinc-12 mirr-1-4 xnpv-1-2 | 22, 0 |
| J 3 | the cumulative two over a long loan | `J3-long-loan` | cumipmt-14-15 cumprinc-10 | 3, 0 |
| J 3 | over a dear loan | `J3-dear-loan` | cumipmt-16-17 cumprinc-11 | 3, 0 |
| J 4 | a logical is `#VALUE!` in the five | `J4-logical` | effect-12-13 nominal-12-13 cumipmt-22-23 cumprinc-15 xnpv-20 | 8, 0 |
| J 4 | and 1 or 0 in the other six | `J4-logical-number` | sln-6 syd-16 db-34 ddb-24 ispmt-9 mirr-18 | 0, 0 |
| J 5 | a period or life not whole: used as given, or truncated | `J5-part-period` | syd-5-6 db-18-20 ddb-17-18 cumipmt-20 cumprinc-13 ispmt-5-6 | 1, 0 |
| J 5 | a period out of range: `#NUM!` in `SYD`, computed in `ISPMT` | `J5-period-range` | syd-7-9 ispmt-7-8 | 3, 0 |
| J 5 | a salvage above the cost: computed in `DB`, 0 in `DDB` | `J5-salvage-above-cost` | db-28 ddb-21 | 2, 0 |
| J 6 | `XNPV` at 0, -0.5, -1 and -2 is `#NUM!` | `J6-rate-0-or-below` | xnpv-3-6 | 4, 0 |
| J 7 | an empty cell in `XNPV`'s areas is `#VALUE!` | `J7-empty-cell` | xnpv-13-14 | 2, 0 |
| J 7 | and a text or a logical | `C-not-a-number` | xnpv-15-16 | 2, 0 |
| J 8 | `XNPV` of one sign, or of one pair, is computed | `J8-one-sign` | xnpv-18-19 | 1, 0 |
| J 9 | `MIRR` at -1 is `#DIV/0!` | `J9-rate-1` | mirr-9-10 | 2, 0 |
| J 9, M 1 | below -1 it is worked | `J9-below-1` | mirr-11-13 | 0, 0 |
| M 1 | the same over a long flow | `M1-long-below-1` | mirr-21 | 0, 0 |
| L 1 | a long flow whose income is late | `L1-long-flow` | mirr-17 | 1, 0 |
| L 3 | amounts near 1E308 are `#NUM!` | `L3-near-1E308` | npv-9 sln-10 syd-14 cumipmt-26 mirr-19 | 1, 0 |
| K 2 | `DB`'s rate rounded to 15 places, then to 3 | `K2-db-half` | db-29-31 | 3, 0 |
| note | a life of 0 is `#DIV/0!` in `SLN`, `DB`, `ISPMT`, `#NUM!` in `SYD`; `DB`'s cost of 0 | `C-life-0` | sln-7 syd-10 db-26-27 ispmt-10 | 3, 0 |
| note | a life below 0: computed in `SLN`, `#NUM!` in `SYD` | `C-life-below-0` | sln-8 syd-11 | 1, 0 |
| note | `DB`'s period of 0 or past the life | `C-db-period` | db-21-25 | 4, 0 |
| note | `DDB`'s | `C-ddb-period` | ddb-19-20 | 2, 0 |
| note | the cumulative two with an end above the nper | `C-end-above-nper` | cumipmt-21 cumprinc-14 | 2, 0 |
| note | `ISPMT`'s formula | `C-ispmt-formula` | ispmt-1-4 | 0, 0 |
| note | `EFFECT` and `NOMINAL` at a huge count | `C-huge-count` | effect-14-15 nominal-14 | 3, 0 |
| note | a step under the doubles: `EFFECT(1E-17,1E307)` is 0 | `O3-step-under-doubles` | effect-16 | 0, 0 |
| note | an argument written empty is 0 (`DOLLAR`, `FIXED` too) | `C-empty-argument` | sln-9 db-32 ddb-22 cumipmt-24 cumprinc-16 fixed-16-17 dollar-12 | 5, 0 |
| note | the first argument's error is the result | `C-error-order` | sln-11-12 syd-15 db-33 ddb-23 effect-17 nominal-15 cumipmt-25 cumprinc-17 ispmt-13 mirr-20 xnpv-21 fixed-28 dollar-17 | 14, 0 |
| note | an error in an area: `MIRR` `#VALUE!` as `IRR` (held, irr-14); the others give it | `C-area-error` | mirr-8 xnpv-17 dproduct-8 dstdev-7 dvar-7 | 5, 0 |


### P3 (rulings N to P)

| Item | The choice | Tag | Cases | Differ, refused |
|---|---|---|---|---|
| N 1 | `DCOUNTA` counts an error and an empty text | `N1-empty-text-or-error` | dcounta-7 | 1, 0 |
| N 2 | `MIRR`: terms of one sum that cancel are `#NUM!` | `N2-cancel` | mirr-16 | 1, 0 |
| O 6 | a whole below 0 with three values or more is `#NUM!` | `O6-whole-below-0` | mirr-14-15 | 0, 0 |
| N 3 | a sheet not there, another workbook by number: `#REF!` | `N3-no-sheet` | isref-8-9 indirect-44-45 | 1, 0 |
| N 4 | `DGET` of an empty field is `#VALUE!` | `N4-empty-field` | dget-6 | 0, 0 |
| N 5 | `TYPE` of an area is 64 | `N5-area-64` | type-12-13 | 2, 0 |
| N 5 | an area of one cell gives the cell's type | `N5-area-one` | type-14 | 0, 0 |
| N 7 | `ISREF(IFERROR(A1,0))` is `FALSE` | `N7-iferror` | isref-10 | 1, 0 |
| N 8 | `AREAS` over a space is refused | `N8-space` | areas-9 | 0, 1 |
| N 9 | two arguments are refused | `N9-two-arguments` | isref-13 areas-10 | 0, 2 |
| O 3 | a step past the doubles or under them in the database three, `STDEV`, `PRODUCT` | `O3-step-past-doubles` | dproduct-9 dstdev-8 dstdevp-6 stdev-1 product-3 | 0, 0 |
| O 4 | `INDIRECT` to a workbook by its file name is refused | `O4-file-name` | indirect-40-42 | 0, 3 |
| note | the field left out: `#VALUE!` for the six | `C-field-left-out` | dget-7 dproduct-7 dstdev-6 dstdevp-5 dvar-6 dvarp-5 | 0, 0 |
| note | no number, or one: `DPRODUCT` 0, the spreads `#DIV/0!` | `C-no-number` | dproduct-5-6 dstdev-3-5 dstdevp-4 dvar-3-5 dvarp-4 | 8, 0 |
| note | `DGET` of an error is the error | `C-dget-error` | dget-8 | 1, 0 |
| note | `TYPE` of an empty cell is 1 | `C-type-empty` | type-10-11 | 0, 0 |
| note | `TYPE` of a cell that holds the empty text is 2 | `C-type-empty-text` | type-7 | 1, 0 |
| note | `ERROR.TYPE` over an area takes the cell on its row or column | `C-error-type-area` | error-type-12 | 0, 0 |
| note | `ISREF` of a reference with a plus is `FALSE` | `C-isref-plus` | isref-11 | 1, 0 |
| note | of two joined by a comma `TRUE` | `C-isref-comma` | isref-12 | 0, 0 |
| note | of `IF` over references `TRUE` | `C-isref-if` | isref-14 | 0, 0 |
| note | `AREAS`: one named twice counts twice | `C-areas-twice` | areas-6 | 0, 0 |
| note | of a text that names nothing, the error | `C-areas-value` | areas-7-8 | 0, 0 |
| note | at most 127 decimals | `C-most-decimals` | fixed-18-19 dollar-13-14 | 2, 0 |
| note | zeros after 15 digits | `C-15-digits` | fixed-20-22 dollar-15 | 2, 0 |
| note | no sign on a number that rounds to 0 | `C-rounds-to-0` | fixed-23-25 dollar-16 | 0, 0 |
| note | `no_commas` as a text and as a number | `C-no-commas` | fixed-26-27 | 0, 0 |
| note | a half in decimals: `FIXED(1.005,2)` is 1.01 | `C-round-decimal` | fixed-8 | 1, 0 |
| note | `DOLLAR` below 0 in parentheses, the form of English (US) | `C-dollar-negative` | dollar-10-11 | 2, 0 |

### P4 (rulings Q to S)

| Item | The choice | Tag | Cases | Differ, refused |
|---|---|---|---|---|
| Q 2 | `TIMEVALUE`: hours to 99 | `Q2-hour-to-99` | timevalue-6-9 | 0, 0 |
| Q 2 | minutes to 99 | `Q2-minute-to-99` | timevalue-10-12 | 0, 0 |
| Q 2 | two parts past their range are refused | `Q2-two-past-range` | timevalue-13-14 | 0, 2 |
| Q 2 | seconds of 60 are refused | `Q2-second-60` | second-8 timevalue-15 | 0, 2 |
| Q 2 | an hour of 100 is refused | `Q2-hour-100` | timevalue-16 | 0, 1 |
| Q 2 | a date before the time | `Q2-date-and-time` | hour-8 minute-5 second-5 timevalue-17-18 | 0, 0 |
| note | forms not read are refused | `Q2-form-not-read` | timevalue-19-22 | 0, 4 |
| note | a date that does not exist: `#VALUE!` in `TIMEVALUE`, refused in `HOUR` (the check's K3-6) | `C-no-such-date` | hour-12 timevalue-23 | 0, 1 |
| Q 3 | `HOUR`, `MINUTE`, `SECOND` of a part past its range are refused | `Q3-part-past-range` | hour-9-11 minute-6-8 second-6-7 | 0, 8 |
| Q 4 | arithmetic on a time text, and `VALUE`, are refused | `Q4-arithmetic-on-time` | value-1-3 | 0, 3 |
| Q 6 | a range of two kinds of R1C1 form | `Q6-mixed-kinds` | indirect-22-24 | 3, 0 |
| Q 7 | a file name with no brackets is refused | `Q7-file-name-no-brackets` | indirect-43 | 0, 1 |
| Q 8 | spaces round the text are dropped | `Q8-spaces` | indirect-25 | 1, 0 |
| note | a plus and leading zeros are read | `C-plus-and-zeros` | indirect-18-19 | 0, 0 |
| note | no wrapping past the sheet's edge | `C-no-wrapping` | indirect-16-17 | 0, 0 |
| note | row 0, and past the last row or column | `D-off-the-sheet` | indirect-13-15 | 0, 0 |
| note | the second argument written empty | `C-empty-style` | indirect-20 | 0, 0 |
| note | the second argument an empty cell | `X-empty-cell-style` | indirect-21 | 0, 0 |
| P 2 | references joined by a comma are `#REF!` | `Q1-comma` | indirect-37-39 | 0, 0 |
| R 2 | a bracket after no form | `R2-bracket` | indirect-26-28 | 0, 0 |
| Q 9 | `RATE` at -0.5 or below: the sign must change | `Q9-near-1` | rate-7-9 | 0, 0 |
| Q 9 | no root there, refused | `Q9-no-root` | rate-10 | 0, 1 |
| R 3 | 1 + rate at most 2E-7 is refused | `R3-within-2E-7` | rate-11-12 | 0, 2 |
| R 5 | a double root: refused at -0.5 or below, given above | `R5-double-root` | rate-13-14 | 1, 1 |
| R 5 | an amount lost, a rate that is no root | `R5-amount-lost` | rate-15 | 1, 0 |
| S 1 | two roots close together are refused | `S1-near-roots` | rate-16 | 0, 1 |
| S 1 | a single root where an amount is lost is refused | `S1-lost-refused` | rate-17 | 0, 1 |
| S 2 | above -0.5, a rate that is no root where an amount is lost | `S2-amount-lost` | rate-18 | 1, 0 |
| S 3 | an R1C1 text in parentheses is `#REF!` | `S3-parentheses` | indirect-29 | 0, 0 |
| S 3 | spaces round its colon | `S3-spaces-at-colon` | indirect-30 | 0, 0 |
| S 3 | three forms | `S3-three-forms` | indirect-31 | 0, 0 |
| S 3 | a sheet on each side | `S3-sheet-each-side` | indirect-32 | 0, 0 |
| S 3 | the same four in the A1 style, for the contrast | `S3-a1-like` | indirect-33-36 | 2, 0 |
| Q 11 | no 0 with a sign | `Q11-zero-sign` | product-1-2 | 0, 0 |

LO reads two of S 3's four A1 forms as we do and gives `#REF!` for the parentheses and for three references.

### Older choices the cases met

`C-log-base-below-0` and `C-log10-below-0` (`LOG(8,-2)`, `LOG10(-10)` `#NUM!`), `C-rate-1` (`NPER(-1,...)` `#NUM!`),
`C-per-range` (`IPMT` past the nper, `PPMT` at 0), `C-irr-one-sign` (`#NUM!`), `C-operator-0` (`0^0` `#NUM!` and `0^-1`
`#DIV/0!`: Excel gave these for `POWER`, and the operator was not asked), `C-rest` (`XNPV` of -100 and 110 at 0.1 is 0, and
-1.4E-14 to LO), `K2-last-digit` (15 cases where LO differs in digit 12 to 15; section 5 says which is nearer).

### Gaps: a choice with no case

1. N 6: `#GETTING_DATA` as 8, and the refusal of `#SPILL!`, `#CALC!` and their like. The case file reads the seven older
   errors alone. Held by the tests of `information.rs`.
2. N 3's other half: a reference written in a formula to a sheet that is not there stays refused. I would not send Excel
   such a workbook, since it may ask to repair it. Held by a test.
3. The choice for an own cell that is not known, and for a caller that does not know its sheets: no such state in a
   workbook. Held by tests, the fourth of section 7 among them.
4. `INDIRECT` to a sheet that is no worksheet: the tool writes one worksheet.
5. A 8's whole range of exact powers, 1078 reciprocals and C 5: committed tests; two cases stand for them here.
6. A 10: the core's `numfmt` and its `powi`. No formula reaches it alone; it stays on part 4's list.

## 5. The second reference

`probe/exact.py`, a trial of the tool the driver will hold: whole-number fractions where they serve, else decimals at 700
digits; the root of `IRR` and `RATE` is the one nearest the rate given. It is written apart from the crate, and takes
from the rules only which numbers are read and `DB`'s rounding of its rate.

| | Cases |
|---|---|
| numbers compared | 265 |
| the nearest double | 204 |
| off | 61 |
| of these by 1, 2, 3 to 8, more last bits | 38, 3, 8, 12 |
| numbers not compared: counts, places, types, hours, times | 89 |

Control: with pv-4's last bit changed, 203 and 62.

The formulas round P1's powers are plain doubles and carry no bound (ruling A 1), so an off by up to 8 last bits is by
design. Each of the 12 has a cause that is known:

| Case | Off by | Cause |
|---|---|---|
| nper-8, nper-9 | right to 8 and to 13 digits | A 2: the formula of 0.4.0 at a small rate |
| npv-8 | twice the value | H 1: a discount beside the middle, times 1E300 |
| irr-7 | 3.8E-17 for 0 | D 2 |
| rate-14 | 0.2500000151694072 for 0.25 | a double root above -0.5: half the digits |
| rate-15 | -0.862140942719905 for -0.8617511520737328 | R 5, a stated limit |
| rate-18 | 0.1424384564714602 for 0.4925328527812386 | S 2, the fault |
| ddb-5 | 20 last bits | the last balance less the salvage cancels |
| effect-16, dstdev-8, dstdevp-6 | 0 for a small number | O 3 and the module's steps under the doubles |
| xnpv-11 | 0 for -5.0E-16 | the rest of 1.1 as a double |

rate-14 is a third thing the module does not say: above -0.5 a double root is given, to about eight digits, where the
module's words are about -0.5 and below (ASK 2).

In the run the reference also takes the 89: a time as its seconds over 86400, a count or a place worked from the case.
Every miss is listed with its cause in a file made before the run; one with no cause is a FINDING. Texts (`FIXED`,
`DOLLAR`) are compared with the decimal text worked from the exact number.

## 6. The controls of the run

1. Cases read equal cases written, and both `control` cases come back at 6 from 999.
2. One copy value changed (`--cases-plant`) is counted a difference: agree less 1, differ plus 1.
3. One last bit of `emend-calc`'s changed is counted a miss by the second reference.
4. A case with its tag taken out must be found: untagged differences are 0, and 1 in the changed copy.
5. An `LO-` case that agrees is a FINDING; there is none in the probe.
6. Older files `0068` to `0075` at e7eda0b and at the last code commit. The moves must be those P4's logged run lists, and
   the results P4's logged ones, byte for byte.
7. The corpus's controls of P4's lane: one line of the output changed; one copy with a byte added.
8. One container run with no network, the cases mounted read only, not run again.

## 7. The first commit (ruling S 1 to S 3)

Comments and tests alone; no line of code. Three files under `crates/emend-calc/src/eval/` and their tests.

- `financial.rs`: the module's "Three stated limits" become five. Two more kinds of true root are refused at -0.5 or
  below: one of two roots up to about 1E-7 apart, and a single root where an amount is lost. The size of a lost amount
  goes from "about 1E-9" to the check's figure, about 3.7E-7. And the sentence of S 2: above -0.5 a rate can be given with
  no root there where an amount is lost beside the others, as in 0.4.0, with the call.
- `r1c1.rs`: the four forms of S 3 as `#REF!`, marked `[C]`.
- Four tests for K2-6, each with its row in the driver:

| Rule, changed so | The test |
|---|---|
| `NEAR` from -0.5 to -0.6 | a rate between them that is no root is refused |
| type 0's terms not joined, `future * r - payment` | a true root that form refuses is given |
| the end of a quoted sheet's name found from the left | a sheet whose name holds `'!` is read |
| `!= Some(true)` as `== Some(false)` | `Book1.xlsx!A1` from a caller that does not know its sheets is refused |

I try the four rows in a trial before the commit. The inputs of the first two are not chosen yet: I take them from the
check's sets, with the root worked in exact arithmetic.

Then the second commit: `tools/calc-survey/cases/0076.txt` and its test. A row there too: a listed tag with no case, and a
case with a tag not listed, each fail the test.

## 8. The size

The consumers script of `records/logs/m13p2-p2/consumers.sh`, cut to four, i686 musl, profile `size`, at e7eda0b and at the
last code commit, in one run at one path. The figures must lie within 48 bytes of these or the run stops:

| Code | Not linked | Linked | Source |
|---|---|---|---|
| e7eda0b | 385384 | 517608 | `records/logs/m14p3-p1/run-5.log` |
| 2f15325 | 410712 | 542876 | `records/logs/m14p3-p4/run.log` |
| part 3 | 25328 | 25268 | the difference |

The core's budget of 420120 is checked as in each phase.

## 9. The whole-workbook run over the 39

P4's lane as it is: the corpus against its manifest, copies outside the tree, `--whole` over the copies, the manifest again,
the copies deleted. The records take counts alone.

What I expect, from P4's logged run at 2f15325 against part 2's last output:

- 192 lines more, 8 for each of the 24 names, and every count in the 168 of them that are counts is 0; 24 say `unproven`.
- 6 lines of `reference_style_not_read` fewer, each a count of 0.
- No other line differs: 0 moved by the 24, 0 by the moved functions, 0 by the limits.
- Since the first commit changes comments and tests alone, the output is P4's byte for byte, sha256
  370b21e68ba2040b7d3b058f1b6da3986382fd0374dd562f519b76ed7218d06f. Another sha is a FINDING.

So the corpus proves that nothing older moved, and nothing about the values of the 24. The cases carry that.

## 10. The run

The driver is P4's with these lanes: the gate; the scan; the tests on both targets, the budget and the search for the
platform's routines; the rows of section 7; the reference run of sections 5 and 6; the older files; the size; the corpus.
P4's lane of values is not run again, since no code changes; the driver checks that outside comments and tests
`crates/` is 2f15325's.

The order: planning's word; the first commit; the case file; all rows and lanes in a trial; ONE dry run and the stop
report; planning's word; ONE logged run; the independent check; the record commit. Nothing is pushed.

## 11. For part 4

- The case file whole, but for the two not sent. First, by ruling N 5: `TYPE` over an area.
- As I know Excel, a formula of a file that gives an area where one value is wanted can be opened with an `@`, which
  asks another question. `type-12`, `type-13` and `error-type-12` are such. The opener records `Formula2`, and the
  comparison lists `implicit`: an answer under an `@` does not settle N 5. I hold no source for how Excel opens them.
- `0^0` as an operator; the gaps 1, 2 and 6 of section 4.
- `specs/0075` ruling W 2's four tag changes wait for part 4 and are not touched here.

## 12. ASKs

1. Two causes of section 3 rest on a near case: `LOG(0)` on Excel's `LOG` of an empty cell, and `LO-blank-condition` on the
   page's sentence, which speaks of a blank line below the labels and not of one after another line. I hold the first
   sure. Does the second stay a cause, or become a choice?
2. Does the first commit also say that above -0.5 a double root is given to about eight digits? I propose one sentence, in
   the same place.
3. "The last code commit" for the size and the corpus: the first commit of P5, which changes comments and tests under
   `crates/`. I propose that commit, with the driver's check that no code differs from 2f15325's. Accepted?
4. "Once" for the corpus: in the logged run alone, with the lane proved in a trial on fictional copies, or in the dry run
   too, as P1 to P4 had it? I propose the logged run alone.
5. About 648 cases: accepted, or a limit?
6. `J2-standard` holds 35 cases of six functions under one tag. One tag, or one a function? I propose one: the function
   field says which.
7. The gaps of section 4: is any to get a case by a change of the case tool (the newer errors, a second sheet)? I
   propose none now, and that part 4 asks 1 in a workbook of its own.
8. A case where a rate is a stated fault (rate-18) agrees with no reference by intent. In the second reference it is a miss
   with the cause S 2, and it goes to Excel. Accepted?
