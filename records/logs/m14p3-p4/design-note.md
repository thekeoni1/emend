# specs/0076 P4: design note, the limits

Implementing session, 2026-12-29, at d1bd53e. No code is in the repository.

Marks: [X] an answer of Excel held in records/logs/m12p4-excel; [D] Microsoft's
page, read 2026-12-29; [LO] the pinned LibreOffice 25.2.3.2, 832 formulas
(note-probe/lo/lo-read.txt); [C] a choice with no primary, a tagged case in P5
and then part 4's Excel; ASK a question for planning. LibreOffice is no primary
of Excel: it is quoted where it shows that two readings are possible.

## Commits, in order

0. P3's leftovers (ruling P 1).
1. Time texts: `eval/dates.rs`.
2. `INDIRECT`: `eval.rs`, a small module for the R1C1 text.
3. `RATE`: `eval/financial.rs`.
4. The 0 with a sign: `eval.rs`.

Each with its tests and its rows of changed rules, then one trial of all rows and
lanes, the dry run, and planning's word for the logged run.

## 0. P3's leftovers

- The limit of `DPRODUCT`, `DSTDEV`, `DSTDEVP`: one sentence in the module, as
  `PRODUCT` and `STDEV` where a step leaves the doubles.
- Rows for the fewest arguments of `TYPE`, `ERROR.TYPE`, `ISREF`, `AREAS`;
  `ERROR.TYPE()` beside `TYPE()` in the test.
- Rows for calc-survey's three new rules; a test that a sheet that is no
  worksheet answers "not known".
- The comment in `worth`: TAKEN OUT and replaced. Worked: a discount there is a
  power of |1 + rate| of at most 1 (0 when it is below the doubles), so each term
  is at most its value in size and finite. The sums can pass the doubles, but a
  sum that is an infinity stays that infinity when a finite term is added, so
  "not a number" cannot come up. Two cases do: `sizes` an infinity and `sum`
  finite, which does not hold and gives none; both an infinity, which holds and
  goes on as an infinity. The new comment says these two, and a test holds what
  `MIRR` gives for each.
- The branch for an empty `ISREF` or `AREAS`: TAKEN OUT. Worked: a call reaches
  it with exactly one argument, since the count is refused first; the parser
  gives one empty argument no form of its own (`ISREF()` has none); and `joined`
  of an expression gives at least that expression. The code after it takes a
  count of 0 with no index, so nothing there can panic.

## 1. A text that is a time

### What Excel answered [X]

| Case | Formula | Excel | Now |
|---|---|---|---|
| hour-6 | `HOUR("10:30")` | 10 | refused |
| timevalue-1 | `TIMEVALUE("10:30")` | 0.4375 | equal |
| timevalue-2 | `TIMEVALUE("10:30:15")` | 0.43767361111111108 | equal |
| timevalue-3 | `TIMEVALUE("10:30 PM")` | 0.9375 | equal |
| timevalue-4 | `TIMEVALUE("2027-03-09 06:00")` | 0.25 | equal |
| timevalue-5 | `TIMEVALUE("24:00")` | 0 | refused |
| timevalue-6 | `TIMEVALUE("10:60")` | 0.45833333333333331 | refused |
| timevalue-7, -8 | `"abc"`, `0.5` | `#VALUE!` | equal |
| timevalue-10 | `TIMEVALUE("0:00:01")` | 1.1574074074074073E-05 | equal |

No answer is held for `MINUTE` or `SECOND` of a time text (minute-5 is `"x"`,
`#VALUE!`), nor for arithmetic or `VALUE` of one. The pages: `TIMEVALUE` takes
"any one of the Microsoft Excel time formats", gives 0 to 0.99988426 and ignores
the date [D]; `HOUR` takes "text strings within quotation marks (for example,
"6:45 PM")" [D]. No page gives a largest hour, minute or second.

### The rule

`TIMEVALUE`: the seconds are hour x 3600 + minute x 60 + second, taken modulo a
day. That one rule gives both held answers.

| Part | Read now | After | Still refused |
|---|---|---|---|
| hour, no AM/PM | 0 to 23 | 0 to 99, one or two digits | three digits up |
| hour, AM/PM | 1 to 12 | the same | 0, 13 and up |
| minute, no AM/PM | 00 to 59 | 00 to 99, two digits | one digit, three up |
| minute, AM/PM | 00 to 59 | the same | 60 and up |
| second | 00 to 59 | the same | 60 and up, fractions |

- At most one part is past its range: `24:60` stays refused. Excel was asked of
  one part at a time.
- Held: hour 24, minute 60. Hours 25 to 99 and minutes 61 to 99 are [C], by the
  same rule; LibreOffice agrees (`25:00` 1/24, `10:99` 0.48541...). A second of
  60 up has no held neighbour, so it stays refused.
- With a date before it the same reader is used and the date dropped:
  `2027-03-09 24:00` is 0 [C].
- Still `date_text_not_read`: all in the last column, `10 PM`, `10:5`, `10:`,
  `-10:30`, `10:30.5`, a date with no year and a time.

`HOUR`, `MINUTE`, `SECOND`: a text that is no number and no date is read as a
time; a time inside its ranges gives its own hour, minute, second, from the whole
seconds and not through a fraction. A date and a time give the time's (from
timevalue-4 [C]). `MINUTE` and `SECOND` follow `HOUR`; I found no reason against.
A time with a part past its range stays refused for these three: LibreOffice
gives 11:00 to `TIMEVALUE("10:60")` and `#VALUE!` to `HOUR("10:60")`, so the two
readers can differ, and Excel's `HOUR` was not asked.

### Readers

The change is in the branch of these three functions and in `time_value`. The
shared `number()` is not touched, so nothing else moves:

| Reader | A time text, before and after |
|---|---|
| arithmetic, percent, minus; every numeric argument of other functions | refused `date_text_not_read` |
| `VALUE` | refused |
| `DATEVALUE`, `DAYS`, `DATE` parts, `NETWORKDAYS`, `WORKDAY`, their holidays | refused |
| criteria (`COUNTIF` and its kin, databases) | refused |
| comparison (specs/0062), `MATCH` and lookups | a text, compared as text |
| `SUM` and kin over cells | a text, not counted |

LibreOffice gives 0.4375 for `"10:30"+0` and `VALUE("10:30")`. Excel was not
asked; P5 should ask, and any move is a later ruling.

Tests: each form and each limit on both sides (23/24/99/100; 59/60/99/100); all
86400 times of a day for the three functions against their own parts; the table
of readers, one test per line; the held cases. The held refusals of `VALUE` and
`1+VALUE("10:30")` stay as they are.

**ASK 1.** Hours to 99 and minutes to 99 as [C], or only the two values Excel was
asked, 24 and 60? Mine: to 99.
**ASK 2.** `HOUR("24:00")` and `HOUR("10:60")` refused until Excel answers? Mine: yes.

## 2. INDIRECT

### What Excel answered [X]

| Case | Formula | Excel | Now |
|---|---|---|---|
| indirect-11 | `INDIRECT("C"&ROW(),FALSE)`, row 281 | 0 | refused |
| indirect-14 | `INDIRECT("C"&ROW(),D284)`, D284 empty, row 284 | 0 | refused |
| indirect-13 | `SUM(INDIRECT("C"&ROW()&",D"&ROW()))` | `#REF!` | refused |
| indirect-9, -10 | a sheet not held; another workbook | `#REF!` | `#REF!` |

Why 0. In R1C1 the text `C281` is the whole of column 281. As a formula's result
an area gives the cell on the formula's own row; that cell is empty, and an empty
result is 0. So is `C284`. Neither is cell C281 of the A1 style, which held a
number. indirect-14 also shows that an empty cell as the second argument is
FALSE.

### The rules

- **Comma.** A text whose reference form has a comma, at any depth and in
  parentheses, is `#REF!`: [X] for the plain one, [C] for `(D1,E1)` and
  `D1:D2,E1`, LibreOffice the same. The space operator stays refused under
  `intersection_operator`. A defined name that is itself two areas stays refused
  under `union_operator`: Excel was not asked. `ISREF` gives FALSE and `AREAS`
  `#REF!`, as for any other text that is no reference.
- **Second argument.** Read as now (`functions::logical`): FALSE, 0, the text
  `FALSE`, an empty cell [X] and one written empty (`INDIRECT(t,)`) [C] are R1C1;
  another text is `#VALUE!`; an error is itself, after the first argument's.
- **R1C1 forms**, case ignored, an optional sheet before them in the A1 reader's
  own grammar:

| Text | Reference |
|---|---|
| `R2C3`, `R[1]C[-1]`, `RC`, `R2C[1]` | a cell; brackets and nothing count from the formula's cell |
| `R`, `R2`, `R[1]` | a whole row |
| `C`, `C3`, `C[-1]` | a whole column |
| two of these with `:` | the area that holds both, as the A1 style's `:` gives |

- A row past 1048576, a column past 16384, 0, or a relative one that leaves the
  sheet is `#REF!` [D for the limits; C for leaving above or left, no wrapping].
- A text that is no R1C1 form is read for a name or a table, as the page's list
  allows ("a name defined as a reference") [D]; an A1 reference (`D1`) and any
  other text is `#REF!` (LibreOffice the same).
- Leading zeros (`R01C04`) and `R[+1]` are read [C, LO reads both]; `R[]`,
  `R[1.5]`, `R-1` are `#REF!`.
- Spaces around the text are dropped, as our A1 reader does [C]; LibreOffice gives
  `#REF!`.
- With no own cell given (`Cells::own_cell` none) a relative form is refused under
  `area`, as `ROW()` is.
- **A workbook by its file name with no quotes** (`[Book1.xlsx]Data!A1`, ruling
  O 4). The parser takes no such text, so today it is `#REF!`. It is recognised by
  `[`, a name that is not all digits, `]`, a sheet and `!`, then read as the text
  with the quotes written, one path with `'[Book1.xlsx]Data'!A1`: refused
  `cell_refused` where the cell is read. `[1]Data!A1` stays `#REF!`. Both styles.
  `ISREF` and `AREAS` then answer as they do for the quoted text (P3's K3-7).

**The class.** Nothing is refused under `reference_style_not_read` after this, so
it goes. The spec says 21 are left. The code holds 23 now, since specs/0074 added
`lookup_not_computed` and P1 to P3 none, so it is 22. The two sentences of
`docs/calculation.md` (391 and 436) are part 4's.

**Graph.** No change: `INDIRECT` is on `RECALCULATED` by its name, whatever its
second argument, so every edit feeds it. The cells it reads in R1C1 join the same
run-time reading.

Readers: `INDIRECT` alone makes such text; its area goes to every function that
takes one, as now.

Tests: every form of the table absolute and relative, from two own cells; each
limit on both sides; the sheet before it, held, not held, quoted; the errors; the
second argument's kinds; the held cases with their rows; each refusal; the class
count; in `recalculate`, a cell fed through `INDIRECT("R1C1",FALSE)` and through
a relative one, and a chain of two such cells.

**ASK 3.** 22 classes, not 21?
**ASK 4.** Two forms of different kinds (`R1C4:C5`, `R1C4:R2`): read as the area
that holds both, as our A1 style reads `D1:E:E`, or `#REF!` as LibreOffice? Mine:
read, tagged.
**ASK 5.** `Book1.xlsx!Name`, a name of a workbook with no brackets, is `#REF!`
today and could be the formula's own workbook. Ruling O 4 speaks of the file name;
refuse it too? Mine: yes, when the part before `!` ends in a file extension of
Excel's; no sheet of the workbook may bear that name.

## 3. RATE's rate that is no root

### The fault

`settle` takes a rate as a root when the rest is at most 1E-8 of the sum of the
terms' sizes. With a payment equal to minus the future value (type 0) the terms in
(1 + r)^-n cancel, and their sizes stay large. `RATE(2,230,100,-230,0,g)` with g a
step above -1 gives about -1, where the function has no root.

[X] The held RATE cases: rate-14 `RATE(3,100,100)`, -16 and -17 (guess
-0.9999999) are `#NUM!`, -18 (guess -1) `#VALUE!`; the rates held are 0.0030 to
0.2. The IRR cases the same way: irr-15, -17, -18 `#NUM!`; irr-21 (guess -0.99)
0.1306... No held rate is below -0.5. The page: the results must "converge to
within 0.0000001 after 20 iterations", else `#NUM!` [D].

### The rule proposed (5 in the counts)

A settled rate at or below -0.5 is given only when the function changes sign
between the rate less 1E-7 and the rate plus 1E-7 (the page's own measure), the
lower end kept above -1. The function is written in e = 1 + r, exact in doubles
there, with the terms that cancel joined first. Any other is refused as
`iteration_not_settled`. Above -0.5 nothing changes, and no rate given is altered.

**The alternative (6):** the same, or the rest at most 1E-8 of the sizes after the
terms are joined.

### Counts

A root here: the function in 400 digits has a change of sign within 1E-7 of the
rate, or a double root (note-probe/rate-near.py, .txt). "wide" is a set of my own
of planted roots near -1, cancelling terms and double roots; the others are P1's.

| Set | Calls | Rates now | Of them no root | Rule 5: no root kept / roots refused | Rule 6 |
|---|---|---|---|---|---|
| calls | 2304 | 14 | 14 | 0 / 0 | 0 / 0 |
| near | 6600 | 415 | 128 | 0 / 0 | 0 / 0 |
| sweep | 6000 | 3716 | 0 | 0 / 0 | 0 / 0 |
| fin | 1000 | 940 | 0 | 0 / 0 | 0 / 0 |
| wide | 18702 | 4190 | 323 | 7 / 830 | 55 / 42 |

- Rule 5's 830: 754 are double roots, where the function touches 0 and does not
  change sign; the 76 others I did not look into one by one.
- Rule 6's 55: the four printed all have one period and a present value many
  orders below the payment, a function nearly flat.
- Four other rules were tried: the rest alone (1), a change of sign within 1E-6 of
  1 + r (2), one Newton step (3), 1 or 2 (4). Each refuses 6 roots of "near";
  rule 1 also refuses 3 of "sweep".
- P1's own instrument (records, edges.py) measures within 1E-6 of 1 + r. By it
  "near" has 134 that are no root now and 6 after: those 6 have a root within
  1E-7 of the rate, which is what the page's measure asks.

I propose 5: a wrong rate is worse than a refusal, and its rule is one sentence. 6
is right where a double root matters more.

### What it does not do

It does not find a root the iteration missed, and does not turn a refusal into
`#NUM!`. The 7 rates it keeps in "wide" are wrong still.

### Readers

`settle` is shared with `IRR`; the check is in `rate()` alone. `IRR` on P1's edge
sets gives 252 rates, none of them no root, so it stays. Held Excel answers: the
18 RATE and 22 IRR lines are byte for byte the same before and after, under all
six rules; the four long flows we refuse (irr-8, irr-11, rate-8, rate-11) stay
refused.

Tests: the fault's calls refused; a root just above -1 kept; a rate on each side
of -0.5; type 0 and 1; the held cases; the call of "sweep" that rule 1 loses,
`RATE(12,-4930.62,19114.61,5000,0,-0.99)`, about -0.986124; and P1's sets run
again in the logged run with the counts above.

**ASK 6.** Rule 5 or rule 6? Mine: 5.

## 4. A result that is a 0 with a sign

### Where it comes from

Every function but `RAND` and `RANDBETWEEN` was called over 19 arguments of my
choice (up to 16380 calls each, in full to 4000 and at random past it), and each
arithmetic operator over all pairs. 14 names and operators make one:

| Gives a 0 with a sign | Example |
|---|---|
| `*`, `/`, `^` | `0*-1`, `0/-1`, `-1E-300^3` |
| minus before a value | `-A1` with A1 0 or empty |
| `PRODUCT`, `POWER`, `MOD`, `LOG` | `PRODUCT(-1,0)`, `MOD(-1,1)`, `LOG(1,0.3)` |
| `PV`, `FV`, `PMT`, `IPMT`, `PPMT`, `NPER` | `PV(0,3,0)`, `FV(3,1,0)` |

One more, `OFFSET`, only handed on a cell. A 0 with a sign that is given to them
is handed on by `SQRT`, `INT`, `MEDIAN`, `LARGE`, `N`, `IF`, `IFERROR`, `CHOOSE`,
`INDEX`, `LOOKUP`, `MAX` of a cell, `VALUE("-0")`, and a reference to a cell whose
file text is `-0`. A sample shows what makes one, not that no other does; the fix
does not rest on the list.

### What recalculate writes

`<v>-0</v>`: seen in the sheet's bytes for `PRODUCT(-1,A2)` with A2 edited to 0.
The text writers already give no sign: `&`, `TEXT`, `FIXED`, `DOLLAR` give 0.

No held Excel answer is a 0 with a sign; the printed zeros of product-4, ipmt-4,
ipmt-5, power-3, ppmt-5, ppmt-8 and log-2 are `0`. The reader that printed them
may drop a sign, so this is no proof of the stored bits.

### The rule

A formula's result that is 0 has no sign. One place: the end of `eval::evaluate`,
beside the rule that an empty result is 0. `recalculate`, calc-survey and any
caller take their results there, and a computed cell that another formula reads has
passed it.

- Inside one formula the sign stays, and changes no answer: with a cell holding -0
  in place of 0, the calls above that read that cell (lookups and `OFFSET` left
  out, since they answer by place) gave the same values but for the sign of a 0
  (`1/-A1` is `#DIV/0!`, `ATAN2(-1,-A1)` is pi). The two functions that differed,
  `SUMIF` and `AVERAGEIF`, did so because the third argument's cell had moved.
- A constant `-0` in a file is not a result: emend passes it as it is.
- The alternative, in `Value::number`: more places, and the constructors that do
  not pass it (a cell's value, `VALUE`) would still give one.

Readers: every result. A value moves only from -0 to 0, equal as numbers.

Tests: each line of the table ends in 0 with no sign; the handed-on ones; `=A1` of
a cell with `-0`; `recalculate` writes `<v>0</v>`; a test over all 243 names with a
small pool, no result with a sign. Tests that hold a sign today are listed in the
commit and changed there.

No question.

## Files of the note (outside the tree, <phase>/note-probe)

rate-near.txt 0df903d3...a97b44, rate-score.txt 12e90d9c...f7e4da, zeros.out
61a261fa...5e9c, lo/lo-read.txt b6beaa9b...17fd, pages/ (seven of Microsoft's).
