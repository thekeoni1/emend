# M14 part 3 P3: the design note (specs/0076)

Written at 78d3e42. No code in the tree, no corpus run. The 13: `DCOUNTA`,
`DGET`, `DPRODUCT`, `DSTDEV`, `DSTDEVP`, `DVAR`, `DVARP`, `TYPE`, `ERROR.TYPE`,
`ISREF`, `AREAS`, `FIXED`, `DOLLAR`; and `MIRR` below a rate of -1 (ruling M 1).

In short:

- `MIRR`: the logarithm with the sign apart. In a trial it gave every value and
  every error right in 2003 calls. The `#NUM!` way refuses 229 of the 1166 calls
  that have a value.
- The seven database functions need no new reading of the database.
- `TYPE` and `ERROR.TYPE` see an error today: nothing changes in the evaluator
  for that. `ISREF` and `AREAS` get the reference unread today, but not one
  joined by a comma, and nothing tells them that a sheet does not exist.
- `ISREF(INDIRECT("Name!A1"))`, a usual test that a sheet exists, needs P4's
  first `INDIRECT` item. I propose to bring that item forward (ASK 1).
- No new refusal class. The core does not change. `Cells` gains one method.

Marks: [D] Microsoft's page states it (the 13 pages, read 2026-12-30,
`note-probe/pages/`, addresses in `sources.txt`). [E] ECMA-376 Part 1, 5th
edition, section 18.17.7 (`note-probe/ecma-the-13.txt`). [X] an Excel answer in
`records/logs/m12p4-excel`, by its case's name. [S] the spec. [C] a choice: a
tagged case in P5, then part 4. "LO": the pinned LibreOffice 25.2.3.2 over 167
fictional cases (`note-probe/lo/`), a second reading and not a source.

The survey `records/calc-survey-2026-12-12-674f51a.md` names none of the 13. It
does not count formulas of defined names.

## 1. MIRR below a rate of -1 (ruling M 1)

2003 calls with at least one rate below -1 (`note-probe/mirr-below.py`,
`mirr-below.txt`): 1500 flows of 2 to 60 rows and 503 of 300 to 7801, against
120-digit arithmetic. 1166 have a value and 837 an error. "Right" is within
1E-9 of (1 + |value|).

| Way | Right | Wrong number | `#NUM!` for a value | Number for an error |
|---|---|---|---|---|
| 9e78794 | 983 | 15 | 168 | 21 |
| A: logarithm, sign apart | 1166 | 0 | 0 | 0 |
| B: `#NUM!` where a step leaves the normal doubles | 937 | 0 | 229 | 0 |

**A.** The size of `1 + rate` below -1 is `1 + (-2 - rate)`, and `-2 - rate` is
exact in a double to 2^54 and above -1. So `Growth` takes it as it is. The sign
of a term is the parity of its places. Each sum is brought to its own first
value where the size is 1 or more, else to its last, so one discount is 1 and
none is above 1. The sign of the whole is the product of the signs. A whole
below 0 is `#NUM!` with three values or more, as today, and worked with two.
Trial (`note-probe/finance_more.a.rs`, outside the tree): the worst error is 6.9E-16 of
(1 + |value|); the same bits on i686 musl.

**B** was judged from the exact sizes of the steps that 9e78794 takes. It must test
each value's discount, each term, both powers and the ratio, and it loses `MIRR(A1:A325,0.1,-1.1)`.

**I propose A.** Two things follow:

- Below -1 the terms of one sum turn in sign, so they can cancel. Where the sum is under
  2^-20 of the sizes of its terms A gives `#NUM!` [C]. None of the 2003 calls met
  this; a row will.
- 373 numbers right before move, by 1.4E-15 of (1 + |value|) at most. With both
  rates above -1 the present steps stay, so no value should move; the run compares
  them with 9e78794 to show it.

One commit, the first: `mirr`, `worth`, the false sentence of the module, tests
of ruling M's call, the four others of `independent-check-2.md` K2-1, two values,
rates at -2 and a last bit to each side of -1 and -2, the cancelling sum, and
rows for each branch. The scorer gains long flows at rates below -1.

## 2. The seven database functions

They read the database, the field and the criteria by the code of the five,
with the same refusals. Each takes 3 arguments; the first and third are
array places. The count, product and spread go through `aggregate`'s `Tally`,
which `PRODUCT` and `VAR` use, so the variance is that of ec8b926. The five keep
their own sums, and no value of theirs moves.

| Case | `DCOUNTA` | `DGET` | `DPRODUCT` | `DVAR`, `DSTDEV` | `DVARP`, `DSTDEVP` |
|---|---|---|---|---|---|
| field left out, written empty, or an empty cell | the records that pass [D] | `#VALUE!` | `#VALUE!` | `#VALUE!` | `#VALUE!` |
| field's cell a text or a logical | counted [D] | given as it is | skipped | skipped | skipped |
| an empty cell | not counted [D] | `#VALUE!` [C], ASK 2 | skipped | skipped | skipped |
| the empty text | counted [C], as `COUNTA` | given | skipped | skipped | skipped |
| an error | counted [C], as `COUNTA` | the error | the error | the error | the error |
| no number, or no record | 0 | `#VALUE!` [D] | 0 [C] | `#DIV/0!` | `#DIV/0!` |
| one number | 1 | the value | it | `#DIV/0!` | 0 |

- "Left out" is [X] for the five: `DSUM` with an empty field gave `#VALUE!`
  (dsum-10), `DCOUNT` the records (dcount-1, dcount-2). For the seven it is [C],
  but for `DCOUNTA`, whose page says it.
- The error in a taken cell is [X] for `DSUM` and `DMIN` (dsum-12, dmin-2). `DPRODUCT` of no
  number is 0 as `PRODUCT` (product-4) and `DMAX` (dmax-3). One number is
  `#DIV/0!` as in `VAR` (var-2).
- `DGET`: two records or more give `#NUM!` [D], whatever their fields hold, an
  error too. It counts records, so its records end where `DCOUNT`'s with no field do, at
  the sheet's last row in use (dcount-9 of round 3).
- LO differs: an error for `DCOUNTA` over an error cell, and `#NUM!` for `DVAR`
  of one number.

## 3. What the evaluator hands the four today

Read by a probe in a copy (`note-probe/args.txt`, 66 forms). An argument reaches a
function as an area (sheet and corners, no cell read), a value (an error is one
too), or "written empty". No error stops a call before the function sees it.

| Argument | Handed today |
|---|---|
| `A1`, `A1:A3`, `A:A`, `(A1)`, a table reference, a table's name | the area |
| a name whose text is a reference, or an `OFFSET` | the area |
| a name whose text is a value; one that does not exist | the value; `#NAME?` |
| `OFFSET`, `INDEX`, `INDIRECT`, `IF`, `CHOOSE`, `IFS`, `XLOOKUP` giving a reference | the area |
| `OFFSET(A1,-1,0)`, `INDIRECT("nope")`, `#REF!A1`, `Data!#REF!` | `#REF!` |
| `Gone!A1`, `INDIRECT("Gone!A1")`, another workbook, a range of sheets | the area, as if it existed; refused only when a cell is read |
| `IFERROR(A1,0)` | the cell's value |
| `IFERROR(A4,A1)`, `A4` an error | the area `A1` |
| `+A1`, `A1+1`, `A1%` | a value |
| `(A1,B2)`, `A1:B2 B2:C3`, a name of such a text | refused: `union_operator`, `intersection_operator` |
| `{1,2}` | refused: `array` |

### TYPE(value)

One argument, one value: an area gives one cell by implicit intersection, as in
`ISTEXT`. No change in the evaluator, but for the array constant.

| Value | Gives |
|---|---|
| number, text, logical, error | 1, 2, 4, 16 [D] |
| an empty cell | 1 [C]; LO the same |
| an array constant | 64 [D], by its written form, before it is evaluated; one in a name stays refused |
| an area of more than one cell | the type of the cell the intersection gives; 16 where it finds none [C], ASK 3 |
| a refused argument | the formula refused, its class kept |
| linked data (128 [D]) | not known to the evaluator: its cached value's type, a stated limit |

### ERROR.TYPE(value)

- 1 to 7 as the spec lists them, and `#N/A` for a value that is no error, an
  empty cell too [D]. Read as `TYPE` reads its argument; the departure is that an
  error does not become the result.
- `#GETTING_DATA` is 8 in both texts, [D] and [E]. The spec stops at 7; I
  propose 8.
- `#SPILL!`, `#CALC!` and the later ones: the page says "Anything else", so `#N/A`
  [D]. The page's list may be older than those errors (ASK 4).
- The name: [E] lists it among the standard's own functions and nothing in our sources
  gives it a prefix, so it is stored and read as `ERROR.TYPE`. The parser reads the point
  today: the call is refused as an unknown function, not by the parser.

### ISREF(value)

It never reads a cell, and departs from the error rule: an error gives `FALSE`.

| Argument | Gives |
|---|---|
| an area | `TRUE` [D] |
| a value, any error | `FALSE` [D]: the page's `XYZ1`, a name that does not exist |
| a name, a table reference, `OFFSET`, `INDIRECT` | as what they give: an area `TRUE`, else `FALSE` |
| references joined by a comma | `TRUE` when each is an area [C]; LO the same |
| a sheet the workbook does not have, another workbook, a range of sheets: written | refused as `cell_refused`, as when read |
| the same inside `INDIRECT` | `FALSE`: `INDIRECT` is `#REF!` there (indirect-9, indirect-10), ASK 1 |
| `+A1` | `FALSE` [C]; LO `TRUE` |
| `IFERROR(A1,0)`, `IFNA(A1,0)` | ASK 5 |

### AREAS(reference)

| Argument | Gives |
|---|---|
| an area | 1 [D] |
| `(A1:B2,C3,D4:E5)`, parentheses inside too | the number of its references [D], one named twice counted twice [C] |
| an error | that error [C]; LO `#VALUE!` for `#REF!` |
| a value | `#VALUE!` [C]; [E] says `#NUM!` for "no areas" |
| a sheet not there | as `ISREF`: refused, and `#REF!` through `INDIRECT` |
| references joined by a space | refused as `intersection_operator`, ASK 6 |
| a name whose text joins references, as a print area of two parts | refused as `union_operator`, a stated limit |

### What must change

1. **The comma.** In the argument of `ISREF` and `AREAS` alone, parentheses
   taken off, a chain of `,` is given to the function as that many arguments, each
   evaluated as today. No new kind of operand, and `(A1,B2)` stays refused
   everywhere else.
2. **The sheet.** `Cells` gains `holds_sheet(&Sheet) -> Option<bool>`, `None` by
   default, so no caller breaks. `ISREF` and `AREAS` ask it of an area that
   names a sheet, and refuse where it is not `Some(true)`. The callers in
   `recalc` and `calc-survey` answer it, and the wrapper `SkipSubtotals` passes it on.
3. **The array constant** in `TYPE`, above.

Neither `ISREF` nor `AREAS` is an array place: `AREAS(IF(B1,A1,C1:D2))` works.

### The graph

| Function | Depends on |
|---|---|
| `TYPE`, `ERROR.TYPE` | every cell of the argument, as `ISTEXT` today; no change |
| `ISREF`, `AREAS` | not the cells of a written reference, a table reference or a name's reference, joined by commas too: they join `ROW`, `COLUMN`, `ROWS` and `COLUMNS` (`specs/0074` ruling I). Everything else in the argument gives its edges: `IF`'s condition, the text `INDIRECT` reads, `OFFSET`'s numbers |

So `ISREF(A1)` in `A1` is no cycle, and a stale `A1` does not make it stale. The
"unread" mark must pass through a chain of commas; today every chain drops it.
A formula with `INDIRECT` or `OFFSET` is fed by every edit already.

Tests of `recalculate`: an edit of a number to a text and to an error reaches
`TYPE` and `ERROR.TYPE`; an edit of `B1` from `Data!A1` to `nope` changes
`ISREF(INDIRECT(B1))`; an edit of `B1` changes `AREAS(IF(B1,A1,1/0))`; `ISREF(A1)`
in `A1` and `AREAS((A1,B2))` in `B2` are computed; an edit of `A1` does not feed `ISREF(A1)`.

## 4. FIXED(number, decimals, no_commas) and DOLLAR(number, decimals)

The number is rounded by `ROUND`'s code (`decimal_round`) [E, S], and the
15-digit decimal of the result is written with that many decimals, zeros after
its digits. One writer for both, in `text.rs`; `numfmt` is not used.

| Case | Gives |
|---|---|
| decimals not given; written empty | 2 [D]; 0 [C], as `DB`'s month (LO 2 for `FIXED`, 0 for `DOLLAR`) |
| decimals not whole | truncated, [E] for `DOLLAR`, [C] for `FIXED` |
| decimals to 127; 128 and up | written; `#VALUE!` [C]: the page says "as large as 127" |
| decimals below 0 | rounded left of the point, none written [D]; any size, 0 past the number [C] |
| past 15 digits | zeros: `FIXED(1/3,20)` is `0.33333333333333300000` [C], from the page's "never more than 15" |
| commas | in threes, unless `no_commas` is `TRUE`; it is read as `IF` reads a condition, not given or empty `FALSE` |
| a negative number, `FIXED` | `-1,234.57`; the page's `-1230` [D] |
| a negative number, `DOLLAR` | `($1,234.57)` [D], by the page's format; LO `-$1,234.57` |
| a positive number, `DOLLAR` | `$1,234.57`, no space after [E]; the page's format has one |
| a negative number that rounds to 0 | `0.00` and `$0.00` [C], since `ROUND` gives 0 |
| a text, a logical, an empty cell as the number | as arithmetic reads it: a number or `#VALUE!`, 1 or 0, 0 |
| errors | the first argument's first |

`DOLLAR` always writes `$`, the comma and the point, the form of a machine set to
English (United States). Excel takes the machine's: a stated limit, as `TEXT`'s.
`FIXED(1.005,2)` is `1.01`, as `ROUND`; LO gives `1.00`.

## 5. The code, and its readers

| Changed | Its readers | After |
|---|---|---|
| `FUNCTIONS` (230 to 243), `find` | `eval::call`, `reference_or_literal`, `graph`, `functions::known`, `calc-survey` | 13 entries more |
| `known` | `recalc::classify` | a cell calling one of the 13 is evaluated, where it was kept as `other_function` |
| `eval::call` | every call | the array places of the seven; the commas of `ISREF` and `AREAS`; `TYPE`'s array constant |
| `graph::walk` | `build` | two functions more with an unread argument; the mark through commas |
| `Cells` | its seven implementors under `crates`, tests among them, and six under `tools` | one method, with a default |
| `database::apply` | the five | the same values: their tests and the case file `0070` |
| `aggregate::Tally` | `aggregate` | also read by `database`; unchanged |
| `decimal_round` | `ROUND` and its like | unchanged |
| `mirr`, `worth` | `MIRR` | section 1 |
| `indirect`, if ASK 1 is yes | `INDIRECT` | `#REF!` for a sheet not there and another workbook |

No file is new. `ISREF` and `AREAS` go in `information.rs` with `TYPE` and
`ERROR.TYPE`. Counts of arguments: 1 for the four; `FIXED` 1 to 3; `DOLLAR` 1 to 2.

## 6. Tests and the run

On both targets: each line of the tables above, limits at the limit and one step
to each side, each page's and the standard's examples, the first error in
argument order, the argument counts. Of `recalculate`: each of the 13 computed,
written and fed by an edit in each argument, and section 3's tests. Each new
branch gets a row that fails its named test, and the rows are tried before the run.

The second implementation compares values, for each function, with a control that
changes that function's answers (ruling M 2). It covers the seven over random
tables, texts of `FIXED` and `DOLLAR` over random numbers and both ends of the
doubles, and `MIRR` below -1. The four are held by a table of forms with its expected answers.

Commits: `MIRR`; then `holds_sheet` and `INDIRECT` if ASK 1 is yes; then the 13.

## 7. ASKs

No primary I have answers 2 to 5.

1. `INDIRECT` to a sheet not there, or to another workbook, gives `#REF!` in Excel
   (indirect-9, indirect-10), which P4 brings. May P3 bring those two, in a commit
   of its own? Without them `ISREF(INDIRECT("Name!A1"))` is refused just where its
   answer matters. I propose yes. The comma and R1C1 stay in P4.
2. `DGET` of one record whose field is empty: `#VALUE!`, which LO gives, or 0, as a
   reference to an empty cell? I propose `#VALUE!`: a 0 would look like an amount.
3. `TYPE` of an area of more than one cell: the intersection, as `ISTEXT`, or 64?
   [E] speaks of a single cell only. I propose the intersection. `N` took the
   first cell (n-8), so functions of this group do not all intersect: it needs its case in part 4.
4. `ERROR.TYPE` of `#SPILL!`, `#CALC!` and the later errors: `#N/A` by the page's
   words, or a refusal until Excel is asked? I propose the page.
5. `ISREF(IFERROR(A1,0))`: our `IFERROR` gives the value, so `FALSE`; LO `TRUE`. I
   know no answer of Excel. I propose `FALSE`, with a case in part 4.
6. `AREAS(B2:D4 B2)` is 1 on Microsoft's page. The space is refused in every
   formula today, and working it means a new operator. I propose to leave it
   refused, a stated limit, with the page's example named.
