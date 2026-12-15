# M11 part 6 P3a: design note (no code)

For planning, with P3's stop report. Brief: planning's P3 message, item 5;
spec: `specs/0066`, ruling F (in 01d0893). Item numbers are F's.

Sources. [rows]: `records/logs/m11p6-p3/rows-set11.txt` (9b7b0c4e), the
logged run's rows file. [stage]: the stage's `cases.tsv`, `edits.tsv`,
results files and generated workbooks (the set is generated and fictional,
so its formulas and values are quoted). [code]: `crates/emend-calc` and
`scripts/` at 01d0893, cited by file and line. [scratch]: a script outside
any driver, kept with its output under `<phase>/note-scripts` (sha256
prefixes below); a [scratch] figure is not a primary until P3a's logged
run measures it. [corpus]: a [scratch] count over the private corpus; only
counts are given.

| Script | sha256 (16) | What it measures |
|---|---|---|
| r84.py | 03463321d3417888 | R84's chain in IEEE double from the input workbook, Excel's B4 carried, against Excel's pre values |
| r84b.py | 1bcffecc8c32f942 | the same for the post values (B3 = 25001) |
| pmt.rs | 4b6882dec7cf6bef | PMT in emend-calc's present form and the proposed form, built for the host and i686-unknown-linux-musl |
| host.txt, i686.txt | 72d3de81dbc53adf (both) | pmt.rs's output on each target |
| parts.py | 05ad9fa84b245db9 | the sheet name of each part Excel named in the checklist |
| merged2.py | 39aca91ab8d24783 | [corpus] formulas that are a reference to exactly a merged range |
| thisrow.py | (inline count, kept) | [corpus] `[@` and `[#This Row]` in stored formulas |

## a. F 7: the differences Excel proved

### R84: PMT, not R85's cause (refutes planning's guess for 10 of 12)

- [rows] R84's 12 pre_differ rows: 10 on Sheet1 (D16, D17, D31, D34,
  E37, B38, C40, E40, B41, C41) and E41 on Sheet1 (R84p145) and on Sheet2
  (R84q144). Its after_pre_differ rows are 15; the other 13 of the 28 are
  R85's post rows.
- [rows] B4 = `PMT(B1,B2,-B3)` (R84p001) is digits_15, not a same double:
  pre emend 753.7704587978059, Excel 753.77045879780576; post emend
  753.8006096161578, Excel 753.80060961615766. Sheet2's B4 is a constant,
  emend's 753.7704587978059 [stage].
- [scratch r84.py, r84b.py] With Excel's B4 carried, the plain IEEE
  chain gives Excel's double in every pre cell of Sheet1 except E41, and
  in every post cell. On Sheet2 (B4 the constant) the only pre cell that
  differs is E41. So the 10 Sheet1 differences are PMT's last place
  carried down the chain; only E41 (both sheets) is R85's cause.
- [scratch, Python decimal at 60 digits] Excel's two PMT values are the
  correctly rounded doubles of the exact payment (753.770458797805760...,
  753.800609616157672...); emend's are one unit in the last place above.
- Cause [code `eval/numeric.rs:78-85`]: emend forms `growth = less_one +
  1`, then `-(rate*(future + present*growth)) / ((1 + rate*type) *
  less_one)`; the rounded `growth` and the extra products cost a unit.
- Proposed fix: divide numerator and denominator by the growth:
  `shrink_less_one = exp_m1(-periods * ln_1p(rate))`, `shrink =
  shrink_less_one + 1`, payment `-(rate*(future*shrink + present)) /
  ((1 + rate*type) * -shrink_less_one)` (the rate-0 and rate <= -1
  branches unchanged). [scratch pmt.rs] It gives 753.7704587978058 and
  753.8006096161577, Excel's two doubles, on the host and on i686 (the two
  outputs are the same bytes).
- Test: `PMT(0.0045,36,-25000)` and `PMT(0.0045,36,-25001)` equal those
  two doubles bit for bit; the existing PMT tests rerun (the 1E-9 case
  gives 100.00000065 exactly in the new form [scratch]).
- Not exact in general (F 10): [scratch] of 8 argument sets the new form
  is the correctly rounded double in 6, the present form in 2; at rate
  -0.5 the new form is one unit off where the present form is not, and
  with type 1 both are one unit off. Excel matched the correctly rounded
  value in 2 of 2 cases read. Round 1 read no other PMT case: 28 more are
  in the set [stage cases.tsv: functions.xlsx 23, rules.xlsx 5], all
  unread. If any of them still differs after the fix, PMT is named for
  the maintainer.

### R85: Excel's zero near 0 (no rule I can state as Excel's)

- [rows] Excel gave 0 for each R85 case but R85i, pre and post (13 cases,
  26 rows), and for R84's E41 pre on both sheets.
- [scratch] The last operation of each is `+` or `-`. Its result against
  the larger operand's magnitude: R85a, b, d 1.850e-16 (2^-52.26); R85c,
  f 2.776e-16 (2^-51.68); R85e, h 1.388e-16 (2^-52.68); R85g 8.327e-16
  (2^-50.09); E41 pre 7.575e-16 (2^-50.23), 5 units in the last place of
  750. Excel KEPT the IEEE result where the ratio was 1.076e-14 (2^-46.40,
  E41 post, 8.0717654782347381E-12) and 5.690e-14 (2^-44.00, R85i,
  =100.1-100-0.1).
- What I can state: in round 1, Excel returned 0 when the result of a
  formula's last `+` or `-` was at most 2^-50.09 of its larger operand,
  and the IEEE result when it was 2^-46.40 or more. The threshold lies
  somewhere in that range; round 1 does not place it more closely. It
  does not show whether the rule applies to a `+` or `-` that is not the
  last operation (every R85 case ends in one), inside a function's
  argument, to SUM, or how the ratio is taken (larger operand, result's
  exponent, or a count of units). I have no primary for Excel's own rule
  and do not present one.
- Cause in emend-calc: [code] its `+` and `-` are IEEE, with no such
  rule.
- Proposed: round 2 probes in their own workbook, inputs written as exact
  doubles: `=A1-B1` with A1 = 1 + k units of 1 and B1 = 1, for k = 1, 2,
  4, ..., 128 (ratios 2^-52 to 2^-45); the same at magnitude 1024 and
  2^-20; and the places `=(A1-B1)*1`, `=ABS(A1-B1)`, `=SUM(A1,-B1)`,
  `=-(A1-B1)`, `=A1-B1+0`, `=(A1-B1)`. The fix then zeroes a last `+` or
  `-` under the threshold round 2 brackets, in the places round 2 shows,
  with tests holding round 2's values. Its threshold is exact only to the
  probes' step: F 10, named for the maintainer.

### R41: an area exactly a merged range

- [rows] R41a (D5) and R41b (C2), `=Sheet2!A1:B2` with Sheet2!A1:B2
  merged, A1 "m": emend "m", Excel `#VALUE!`; Excel's formula2 is
  `=@Sheet2!A1:B2`. R41c (A1:B3, not the merged range) agrees, `#VALUE!`.
  In `read11` Excel shows emend's cached "m" (no calculation).
- Cause [code `eval.rs:587-603`, `eval/area.rs:22-27`]: a rule added at
  specs/0063 ruling O 2: where one value is needed, an area that is
  exactly a merged range gives its top-left cell, wherever the formula is.
  By ordinary implicit intersection both cells are `#VALUE!` (D5's row
  and C2's column are outside A1:B2), which is Excel's answer.
- Conflict with recorded evidence: ruling O 2 rests on three cells of a
  workbook Excel wrote whose cached text is the merged range's top-left.
  [corpus merged2.py] There are 3 such cells; by ordinary intersection all
  3 are `#VALUE!` (none has its own cell in the range, none is an array
  formula, none is itself merged; the workbook has no AppVersion). So the
  same Excel family left a cached top-left value there and calculated
  `#VALUE!` here. Round 1 does not say why (a cached value from an older
  calculation, another version, or a context round 1 lacks).
- Proposed fix (decision 3, follow Excel): remove the merged-range rule;
  ordinary implicit intersection applies. Test: R41a and R41b give
  `#VALUE!`; R41c unchanged. Consequence: the 3 Excel-written corpus
  cells then differ from their cached values. That makes it an F 10 item
  for the maintainer: follow round 1 and state the 3 cells as a limit, or
  keep the rule. Probe for round 2: the corpus's shape rebuilt in
  fiction (a formula outside the range's rows and columns naming exactly
  a merged range, on its own sheet and on another), read in both modes.

### R66, R67: this row from outside the table

- [rows] R66a `=Sales[@]` at Sheet1!D3 (Sales is Sheet1!A1:B4, data rows
  2 to 4, so D3 is in a data row, outside the columns); R67a
  `=Sales[@Qty]` at Sheet2!B3. emend `#VALUE!`; Excel `#REF!` with the
  formula `=#REF!` in both modes, so Excel rewrote it on load, before any
  calculation.
- Cause [code `eval/table.rs:30-32, 168, 310-319`]: this row is `#VALUE!`
  when the calling cell is on another sheet or outside the data rows
  ("whatever its column", ruling D 4 of specs/0065); D3's case reaches
  the area A3:B3 and implicit intersection at D3 gives `#VALUE!`.
- Two readings round 1 cannot separate: (A) Excel's loader turns the `@`
  form into `#REF!` wherever it stands. [corpus thisrow.py] Stored
  formulas in the corpus hold `[@` 0 times and `[#This Row]` 293 times in
  5 workbooks: Excel writes the long form to a file, and the generator
  wrote the short one. (B) Excel gives `#REF!` for a this-row reference
  from a cell outside the table's columns, or on another sheet. Round 1
  has no this-row case inside the table to tell them apart.
- Proposed: round 2 probes, each its own workbook: `=Sales[[#This
  Row],[Qty]]` at D3 and at Sheet2!B3; `=Sales[#This Row]` at D3; a third
  table column whose cells hold `=Sales[@Qty]` and `=Sales[[#This
  Row],[Qty]]`; the long form below the table (A6). The fix follows the
  reading round 2 proves: under (B), this row from outside the columns or
  from another sheet gives `#REF!`, tests R66a and R67a `#REF!`; under
  (A), the `@` form is a formula Excel does not load, F 10's first
  question. I cannot name a fix as Excel's rule from round 1 alone.

### R71: a name inside a global name's text

- [stage] `Y` is a workbook name, `X*10`; `X` is a sheet name on Sheet1
  (1) and on Sheet2 (2); there is no workbook `X`. [rows] `=Y` on each
  sheet: emend 10 and 20, Excel `#NAME?` (formula2 `=@Y`).
- Cause [code `eval/names.rs:16-18`]: a name inside a name's text is
  asked with the calling cell's sheet, so the sheet's `X` is found.
  Excel looks the inner name up in the scope of the name whose text holds
  it: for a workbook name, the workbook's names alone.
- Proposed fix: an unqualified name inside a name's text is asked in the
  holding name's scope (a workbook name: the workbook's names only; a
  sheet name: that sheet's, then the workbook's). The caller's question
  gains that scope. Test: R71's workbook, `=Y` on both sheets `#NAME?`;
  a workbook name inside a workbook name still resolves. The sheet-name
  half is not proven by round 1: round 2 probe, a Sheet1 name `Z` =
  `X*10` called from Sheet1 and from Sheet2.

### R72: a name over an area, one value needed

- [stage] `Dbl` = `Sheet1!$E$1:$E$3*2`, E1:E3 = 1, 2, 3; F2 `=Dbl`.
  [rows] emend 4 (E2*2), Excel 2 (E1*2, the first value of {2;4;6});
  Excel's formula2 is `=@Dbl`.
- Cause [code `eval/names.rs:6-7`, `eval.rs:22-24`]: the name's text is
  read at the calling cell as if written there, so implicit intersection
  takes E2 inside the text. Excel evaluated the text as an array and took
  its top-left value.
- The evaluator has no array arithmetic [code `eval.rs:308`], so it
  cannot give 2 by a rule that holds beyond this case. Proposed: inside a
  name's text, an area of more than one cell that would be reduced to one
  value is refused under a new counted class; aggregates and other whole
  readings unchanged. Test: R72's `=Dbl` refused, never 4. That holds no
  wrong value but not Excel's 2: F 10, named for the maintainer (refuse,
  or build array arithmetic for name texts). Probe for round 2: a name
  whose whole text is `Sheet1!$E$1:$E$3`, called from F2 and from F5.

## b. F 4: the probe group

[scratch parts.py] Planning's reading of the part names holds, in input
and output alike: functions sheet38 `F06 t-ev`, sheet48 `F12
t-aggregate`, sheet51 `F14 t-criteria`, sheet66 `F18 t-lookup`; rules
sheet14 R14, 16 R16, 17 R17, 28 R28, 37 R37, 63 R86.

Counts by sheet, by this command over the P2 record's copy of
`cases.tsv`:

```
awk -F'\t' 'NR>1 && (($3=="functions.xlsx" && ($4=="F06 t-ev"||$4=="F12 t-aggregate"||$4=="F14 t-criteria"||$4=="F18 t-lookup")) || ($3=="rules.xlsx" && ($4=="R14"||$4=="R16"||$4=="R17"||$4=="R28"||$4=="R37"||$4=="R86"))) {c[$3" | "$4]++; t++} END {for (k in c) print c[k], k; print t, "total"}' records/logs/m11p6-p2/stage-cases.txt | sort -k3
137 total
24 functions.xlsx | F06 t-ev
12 functions.xlsx | F12 t-aggregate
44 functions.xlsx | F14 t-criteria
32 functions.xlsx | F18 t-lookup
4 rules.xlsx | R14
3 rules.xlsx | R16
6 rules.xlsx | R17
2 rules.xlsx | R28
3 rules.xlsx | R37
7 rules.xlsx | R86
```

So 137 probe workbooks; `functions.xlsx` keeps 448 - 112 = 336 cases,
`rules.xlsx` 166 - 25 = 141. Plan:

- Group `probe`, one file per case, `probe-<case>.xlsx`, one sheet named
  as the case's sheet was, holding that sheet's input cells and the one
  case formula at its cell. Of the 137 formulas, 4 hold a `!`, and none
  names another sheet: three are error literals (`#N/A`, `#DIV/0!`) and
  R86g is `=#REF!A1` [scratch awk over the 137].
- A generator test: no probe formula reads a cell that holds another
  case's formula (else that formula is carried too and the test says
  which).
- The five `eye` files stay one file each and join the list of formulas
  Excel does not load (F 8); with item c they are opened again with
  repair.
- Rows: a probe Excel opens only with repair, its case cell left with no
  formula, is `not_loaded` ("Excel does not load this formula", its
  formula in the row); a probe that does not open even with repair is
  `not_loaded` too, with both messages. `not_loaded` gates nothing by
  itself (F 4) and is counted.
- The probes enter the set's tables (manifest, cases, results-emend) as
  every file does. The 1003 cases stay; the workbooks become 28 + 137,
  and item a's new probes are added on top of both.

## c. F 5: the opener's repair retry

- Where [code `scripts/excel-check-open.ps1:284-288`]: when
  `Workbooks.Open($file, 0, $true)` fails, the opener keeps the message,
  sets `DisplayAlerts` off, and calls `Workbooks.Open` once more with
  `CorruptLoad` = 1 (xlRepairFile; its 15th argument, the 11 between
  given as `[Type]::Missing`), then sets `DisplayAlerts` back.
- If the retry opens it: the file is read as any other (excel11
  calculates and makes its edits, read11 reads), and every row of that
  file carries the message `repaired; first: <the first open's message>`.
  A case cell with no formula after the repair is the formula Excel
  removed; its formula column is empty in the row.
- If the retry fails too: every row is `open-error` with the message
  `<first message>; repair: <second message>`, as now an error that
  gates (or `not_loaded` in group `probe`, item b).
- Nothing new is read from the Windows machine (no repair log file: its
  path is in the user's temp folder).
- The parse-only check: yes, I ask for one. The retry is new PowerShell
  that cannot run here; a parse error would cost round 2 as the large
  workbooks cost round 1. The same form as ruling E 2 (the parser alone,
  the opener's sha256, a broken three-line control), once, before the
  logged run. It does not test the retry's behaviour, which only round 2
  shows.

## d. F 6: the two comparison fixes, each with planted controls

`scripts/excel-check-compare.py` `classify` [code lines 227-294]:

1. A cell an edit creates. Today a key in Excel's results alone is
   `missing` (line 249). The set11 modes gain `--edits <edits.tsv>`.
   An Excel `pre` row of a cell an edit of kind `f` sets, with no `pre`
   row from emend, is `created` when Excel's value is empty (apart,
   gating nothing, counted); any other value stays `missing`. Controls in
   `set11-controls`: R82a's `pre` row as returned (empty) is `created`;
   the same row given the number 1 is `missing`; a `pre` row of a cell no
   edit sets, removed from emend's side, is still `missing`.
2. A cycle cell both sides leave. Today the sentinel test (line 256)
   comes before the refused test (line 258). In group `cycle` alone, a
   cell emend refused or left stale (emend's kind `-`) where Excel holds
   the sentinel is `refused`. Controls: R79c's row as returned is
   `refused`; a cycle cell emend wrote, Excel at the sentinel, stays
   `not_calculated`; a refused cell outside group `cycle` with Excel at
   the sentinel stays `not_calculated`.
3. With item c and b: a row whose message begins `repaired` is `repaired`
   (apart, counted), or `not_loaded` in group `probe` when its formula is
   empty; controls for each and for a probe row that repaired and kept
   its formula (classed by value as any other).

The comparison's own test gains a case for each new class.

## e. Readings that differ from F, or that F does not state

1. F 7 R84 "12 pre cases, and the 28 post rows that follow them": the 28
   after_pre_differ rows are 15 of R84 and 13 of R85 [rows]. Of R84's 12
   pre cases, 10 are PMT's (item a) and 2 (E41 on each sheet) R85's.
2. F 7 R41 does not mention ruling O 2's corpus evidence; following
   Excel here turns 3 Excel-written corpus cells into differences (item
   a). I read that as needing the maintainer before the fix.
3. F 7 R66, R67 states the item as a position rule; round 1 equally fits
   the `@` form being refused on load (item a, reading A).
4. F 7 R72: a fix that holds Excel's 2 needs array arithmetic the
   evaluator does not have; I propose a refusal and name it (F 10).
5. F 3 is planning's guess, as marked; the probes test it. It is not
   contradicted by the six R sheets: each holds at least one formula of
   its shapes (R14d `=SUBTOTAL(9,IFERROR(A4,0))`, R16b `=RANK(3,5)`,
   R17e `=SUBTOTAL(9,5)`, R28a `=SUMIF(5,">0")`, R37c `=OFFSET(5,0,0)`,
   R86g `=#REF!A1`) [stage cases.tsv]. Round 1 cannot say which formula
   of a sheet Excel refused; I did not check the four F sheets.
6. F 1's sheet names: confirmed (item b).

## F 10: for the maintainer, in my reading

- PMT (R84): exact for the 2 values read; not proven beyond.
- R85: the threshold is known only within 2^-50.09 to 2^-46.40 now, and
  to round 2's step after it.
- R41: follow round 1 and state 3 corpus cells as a limit, or keep the
  rule.
- R72: refuse, or build array arithmetic for names.
- R66, R67 if reading A holds: what emend-calc does with a formula Excel
  does not load (F 10's first question).
