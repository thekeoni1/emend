# M11 part 6 P3b: design note (specs/0066 ruling I 11)

No code. For each cause of ruling I 5, I 6, I 7 and I 9: its place in
the code, the rule proposed, the round 2 cases the tests will hold,
what stays unread, and whether the fix ties to a case round 2 read
(I 12).

Written at HEAD 290264e (the doc commit of this phase). Paths are
repository-relative; `<stage>` is the stage of 2026-12-15 under the
corpus's work directory, `<phase>` this phase's build directory.

Primaries read:

- `<stage>/returned/comparison.tsv` (sha256 9f042452...dd01, as I
  gives it), `<stage>/cases.tsv`, `<stage>/edits.tsv`, and the
  set's input workbooks in `<stage>/files/input` (each read with a
  small reader of the sheet XML, `<phase>/cells.py`).
- The seven returned files' hashes were checked against I's table:
  all seven equal. The folder was not changed.
- The code at 290264e.
- For I 9 only: the private corpus, by count and class alone
  (`<phase>/ws-scan.py` and two follow-ups; outputs
  `<phase>/ws-scan*.out`). Nothing of a corpus cell is quoted here.

The 85 gate rows sort as I gives them: 27 under I 5, 4 under I 6,
54 under I 7 (2 + 2 + 4 + 2 + 3 + 2 + 16 + 4 + 3 + 3 + 1 + 1 + 1 +
1 + 2 + 1 + 2 + 4, in the order of section C below). The two `read11`
rows of I 9 gate nothing.

Three points where the data do not read as ruling I states them are
marked **For planning** below: A 1 (the near-zero boundary), C 3 (the
IFERROR cause) and D (the tab itself is unread).


## A. Results near 0 (I 5, 27 gate rows and 13 rows that gate nothing)

### A 1. What the round read, worked from the set's inputs

For each case the result r and the operands a, b of the outermost
operation are known from the inputs (R85p: A = m(1 + k eps), B = m,
m in {1, 1024, 2^-20}, k in {1, 2, 4, ..., 128}; R84p145 and R84q144
before the edit: B41 = 750.39368720538209, D41 = 750.39368720538153
as both sides read them). Worked by `<phase>/nearzero.py`, with
eps = 2^-52:

| measure | largest zeroed by Excel | smallest kept by Excel |
| --- | --- | --- |
| \|r\| / (eps * max(\|a\|, \|b\|)) | 3.9999999999999964 (R85p03) | 7.999999999999986 (R85p04) |
| \|r\| / ulp(max(\|a\|, \|b\|)) | 6 (R85g) | 8 (R85p04, p12, p20) |

**For planning.** I 5 says "within 4 units in the last place ... 5 to
7 units were not read". In units in the last place (a power of two)
two zeroed cases lie in that band: R84p145/R84q144 before the edit (5
units of 750.39...) and R85g `=1.1-1-0.1` (6 units of 0.1). The R85p
probe could not see this, since its operands are powers of two, where
a unit in the last place and eps times the operand are one number.
Measured relative to the larger operand, every read case fits one
rule with a boundary at 4: zeroed up to 4 eps times the larger
operand, kept from 8; between 4 and 8 is unread. I propose that
measure and that wording for the documents.

### A 2. Rule proposed

Where the formula's outermost operation is a `+` or `-` step of a
chain (not one in parentheses: R85p30 `=(A1-B1)` keeps the IEEE
result), and its result r and operands a, b are numbers with
|r| <= 4 * eps * max(|a|, |b|), the result is 0.

The same holds where the formula's outermost operation is `SUM` with
r the sum and a, b its two operands (R85p27 `=SUM(A1,-B1)`).

Where the outermost operation is a comparison and both operands are
numbers, they compare as equal when |a - b| <= 4 * eps * max(|a|,
|b|) (R87k `=(0.1+0.2)=0.3`, R87l `=0.1+0.2=0.3`). Read for `=` only;
I propose the near pair is Equal for all six comparison operators so
that `=` and `<>` never both hold (planning's choice: `=` alone, or
all six).

Kept as IEEE, as read: inside parentheses, under a prefix minus, under
`*1`, under `+0` (the outermost `+` then has operands r and 0, so it
keeps r), inside ABS (R85p25, 26, 28, 29, 30).

### A 3. Place in the code

- `crates/emend-calc/src/eval.rs`: `evaluate` (476) pushes the
  formula's top expression; `Expr::Chain` (857) pushes one
  `Task::Binary` per step. The last step of the top chain gets a mark
  (a flag on its task), and `binary` (1211) applies the rule for a
  marked `+`, `-` or comparison. `arithmetic` (1261) and
  `crate::value::compare` (value.rs 314) are not changed: `compare`
  serves criteria and lookups, which were not read for this.
- `SUM` as the formula's top expression: `Expr::Call` at the top is
  marked the same way and `aggregate::over` (aggregate.rs 245) applies
  the rule to its result against its two operands.

### A 4. Cases the tests hold

R85a to R85h, R85j to R85n (0), R85i (kept, -5.6898930012039273E-15),
R85p01 to p03, p09 to p11, p17 to p19 (0), R85p04 to p08, p12 to p16,
p20 to p24 (kept, each as Excel read it), R85p25, 26, 28, 29, 30
(kept), R85p27 (0), R87k, R87l (TRUE), R84p145 and R84q144 before the
edit (0) and after it (8.0717654782347381E-12 and 1.1754329993799502,
kept). A unit test over the R84 chain's two cells is enough for the
last; the set's whole chain is the logged run's.

### A 5. Unread

- The boundary between 4 and 8 eps of the larger operand.
- `SUM` with more than two operands or over areas, `SUM` not
  outermost, any other function outermost.
- `<>`, `<`, `<=`, `>`, `>=` with near operands.
- A name's text whose outermost operation is `+` or `-`; array
  formulas and data tables.

Ties to cases read: yes, every part but the five comparison operators
other than `=` (only if planning takes "all six").


## B. Rules read at one point (I 6, 4 gate rows)

### B 1. MOD with a large quotient (F05t012, F05t013)

- Read: `=MOD(1E15,7)` and `=MOD(1E15+1,7)` are `#NUM!` in Excel. The
  largest quotient read that gave a number is 7/3 (F05t001).
- Place: `crates/emend-calc/src/eval/functions.rs`, `modulo` (444).
- Rule proposed: `#NUM!` when |n / d| >= 1E15 / 7, the read point
  itself, so that no case below it changes. Whether n or n/d governs,
  and where the boundary lies between 7/3 and 1E15/7, are unread and
  stated so in the documents. (A round number below the read point
  would be a guess; planning may prefer one.)
- Tests: F05t012, F05t013 (`#NUM!`); F05a, F05b, F05t001 to t006
  unchanged.

### B 2. A negative number to a fractional power (R86c)

- Read: `=(-8)^(1/3)` is -1.9999999999999998 in Excel. That is
  -exp((1/3) * ln 8) worked in doubles; `8^(1/3)` by `powf` is 2.0
  exactly, and exp(ln(8)/3) is 2.0 too, so the order matters.
- Place: `crates/emend-calc/src/eval.rs`, `arithmetic`, the
  `Binary::Power` arm (1273).
- Rule proposed: a negative base l with an exponent r whose reciprocal
  is an odd whole number gives -exp(r * ln(-l)); every other negative
  base with a fractional exponent stays `#NUM!`.
- Tests: R86c; R86a `=0^0` (`#NUM!`) and R86b `=0^-1` (`#DIV/0!`)
  unchanged.
- Unread: other exponents (1/5, 2/3, 1/3 written as a decimal),
  whether "odd reciprocal" is Excel's test at all, and whether Excel
  works positive bases by exp and ln too (no positive fractional
  power was read; they stay `powf`).

### B 3. A number joined as text at 1E15 (R87b)

- Read: `="x"&1E15` is x and 16 digits in Excel; emend wrote `x1E+15`.
- Place: `crates/emend-calc/src/value.rs`, `general`, the fixed range
  `(-9..15)` (275).
- Rule proposed: the fixed form reaches decimal exponent 15, so
  numbers below 1E16 in magnitude are written in full, with 15
  significant digits and zeros after them.
- Tests: R87b; R87a `x0.333333333333333` and R87c `x0` unchanged.
- Unread: 1E16 and above; a 16-digit number not a power of ten; the
  small end (-9) was not moved.
- `general` serves `&` and every text function's reading of a
  number (`Value::to_text`); calc-survey's `diag.rs` 579 also calls
  it.

Ties to cases read: B 1 to B 3, yes; each is the read point and the
boundary is stated unread, as the maintainer decided.


## C. Differences with one plain cause each (I 7, 54 gate rows)

The first value is emend's, the second Excel's, as I 7 gives them.

### C 1. UPPER of the sharp s (F25a, F25t002)

- Place: `crates/emend-calc/src/eval/text.rs` 97 (`to_uppercase`).
- Rule: a character whose upper case is more than one character is
  kept as written; others take their upper case.
- Tests: F25a, F25t002 (`STRA\u00DFE`); F25t003, LOWER control Cv
  unchanged.
- Unread: other characters with a multi-character upper case; LOWER
  of a character with a multi-character lower case (not changed).

### C 2. MOD of a tiny negative (F05t014, R2a)

- Read: `=MOD(-1E-20,1)` is 0 in Excel; emend's `r + d` rounds to 1.
- Place: `modulo` (functions.rs 444).
- Rule: a result equal to the divisor is 0.
- Tests: F05t014, R2a (0); F05t002 to t004 unchanged.
- Unread: other quotients just below a whole number.

### C 3. IFERROR over an empty cell (F07t005, F10t002, R3e, R14c)

- What separates the cases: the place the value goes. As an argument
  of AVERAGE, COUNTA and AND, Excel takes it as the number 0
  (`AVERAGE(IFERROR(A4,0),4)` 2, `COUNTA(...)` 2, `AND(TRUE,
  IFERROR(A9,0))` FALSE; A4 and A9 are empty in the inputs). Under
  `&` it is the empty text: R7b `="x"&IFERROR(A1,1)` is `x` in Excel
  and agreed; R7a `=IFERROR(A1,1)` is 0 and agreed.
- **For planning.** I 7 says "Excel passes the number 0 on". If
  IFERROR itself gave 0, R7b would become `x0` and differ. So the
  cause is in the receivers, not in IFERROR.
- Place: the three receivers that now skip an empty value given as a
  value, not as a cell: `aggregate::numbers` (aggregate.rs 203),
  `counta` (263), `and` (functions.rs 397).
- Rule: in those three, an empty value given as an argument (not a
  cell of an area) is the number 0.
- Tests: F07t005, F10t002, R3e, R14c; R7a, R7b unchanged.
- Unread: other sources of such a value (a prefix `+` on an empty
  cell, `=SUM(+A4)`); MIN, MAX, SUM over it (same function as
  AVERAGE, so they change with it); every other function.

### C 4. LARGE (F11t010, F11t013)

- Read: k = 0.5 is `#NUM!` (k = 2.1 gives the third, agreed, so k is
  rounded up only from 1); a text k over an area holding `#N/A`
  (B1:B3: 10, `#N/A`, 30) is `#VALUE!`, so k's error comes before
  the area's. Over C1:C4 (no error) both gave `#VALUE!`.
- Place: `large` (aggregate.rs 277): k read before the area; `k < 1`
  tested before `ceil` (295).
- Tests: F11t010 (`#NUM!`), F11t013 (`#VALUE!`); F11t003 to t009,
  t011, t012, t014, F11t001, t015, t016, R15a, R15b unchanged.
- Unread: k an error with the area also an error (R15c is refused).

### C 5. COUNTIF with a text cell that reads as the criterion's date (F14t045, F14t046, F14t050)

- What separates the cases: the inputs are A1 43845, A2 43846, A3 the
  text `15 Jan 2020`. Excel counts A3 for each of `"2020-01-15"`,
  `"15 Jan 2020"` and `"43845"` (2), so with `=` a text cell that the
  date reader reads as the criterion's number matches it, as a text
  reading as the number does already (R30b, F14t002, agreed). With
  `<`, `<=`, `>=` and `<>` the text cell is not read as a date
  (F14t047 to t049 agreed).
- Place: `Criterion::matches`, the `Number` arm (criteria.rs 205).
- Rule: with `=`, a text cell is read as a number, else by the date
  reader; a text the date reader does not read but Excel may read as
  a date refuses the cell as `DateTextNotRead` (`matches` then returns
  a result, and the callers pass the refusal on).
- Tests: F14t045, t046, t050 (2); F14t047 to t052, R62a unchanged.
- Unread: SUMIF, SUMIFS, COUNTIFS, AVERAGEIF over such cells (the
  same code); a time in such a text. The refusal may refuse corpus
  cells that now agree: the logged run's corpus measure prints it.

### C 6. COUNTIF with `<>` (F14t013, F14t042)

- What separates the cases: A1:A8 holds 1, 2, the text `2`, `apple`,
  `Banana`, TRUE, an empty cell and an empty text (A1:A20 adds empty
  cells). Excel's 7 and 19 leave out the number 2 alone: with `<>` a
  text that reads as the number is not equal to it, though with `=`
  it is (F14t002 `=COUNTIF(A1:A8,2)` 2, agreed).
- Place: `Criterion::matches` (criteria.rs 205): `text_to_number` for
  `Op::Equal` only.
- Tests: F14t013 (7), F14t042 (19); R20a, R23c, F14t049, F14t018,
  t025, t036, t039 unchanged.
- Unread: `<>` with a date criterion over a text that reads as the
  same date (F14t049's text is another date's form).

### C 7. A boolean as a date or a month count (16 rows)

- What separates the cases: nothing but the boolean. A6 is TRUE in
  the inputs of F19/F20/F21 `t-dates1900`, so the literal and the
  cell give the same `#VALUE!`, in every argument: EDATE's start and
  months, EOMONTH's start and months, NETWORKDAYS's start, end and
  one-value holidays (F21t030). A boolean in a holidays area was
  already `#VALUE!` (F21t026 agreed).
- Place: `dates::apply` (dates.rs 468, the loop that reads numbers)
  for EDATE and EOMONTH; `network_days` (568) for its start, end and
  a holidays value.
- Rule: in EDATE, EOMONTH and NETWORKDAYS a boolean argument is
  `#VALUE!`.
- Tests: F19t017 to t020, F20t011 to t015, F21t004 to t007, F21t030,
  R47a, R47b.
- Unread: DATE, DAY, MONTH, YEAR, WEEKDAY with a boolean (not
  changed).

### C 8. The first two months of 1900 (F19t021, F20t009, R45a; F20t010)

- Read: EDATE and EOMONTH take February 1900 as 28 days
  (`EDATE(DATE(1900,1,31),1)` and `EOMONTH(DATE(1900,1,15),1)` are
  59), and `EOMONTH(0,0)` is 31, so serial 0 is read as a day of
  January 1900. `EDATE(0,1)` 31, `EDATE(60,1)` 89 and the 1904 cases
  agreed.
- Place: `months_on` (dates.rs 539): its own month length for
  (1900, 2) in the 1900 system, and serial 0 taken as civil (1900, 1,
  0) (the `Some((1900, 1, 0)) => (1899, 12, 31)` arm removed). The
  module's choices 3 and 4 are withdrawn. `month_days` (187) stays as
  it is for DATEVALUE (choice 7).
- Tests: F19t021, F20t009, R45a (59), F20t010 (31); F19t022, F19t023,
  R46a, F20v002, F19v002 unchanged.
- Unread: `EDATE(60,0)`, `EOMONTH(60,0)`, `EDATE(0,0)`.

### C 9. LEFT over a character outside the basic plane (F23t012, F23t013, R51a)

- Read: LEFT counts such a character as one (`LEFT("\uD83D\uDE00x",2)` is the
  whole; the character written here as the set writes it), while LEN counts two (F24b, F24t005: 3, agreed).
- Place: `left` (text.rs 119): count characters, not UTF-16 units.
- Tests: F23t012, R51a (the character), F23t013 (the whole); F23t014,
  F24b, F24t005 unchanged.
- Unread: other text functions over such characters.

### C 10. PMT with a rate of -1 or below (F27t015, F27t017, R56b)

- Place: `pmt` (numeric.rs 76): the `else` arm for a rate of -1 and
  below becomes `#NUM!`.
- Tests: F27t015, F27t017, R56b (`#NUM!`); F27t016, R84p001
  unchanged.
- Unread: a rate below -2.

### C 11. R35a `=SUM(INDEX(A1:B2,2))`

- Read: INDEX on an area of two rows and two columns with only a row
  given is `#REF!`.
- Place: `index` (lookup.rs 180, `None => (row, 0.0)`).
- Rule: with the column not given, an area of more than one row and
  more than one column gives `#REF!`.
- Tests: R35a; R35b to R35d, Ck, R31a, R10d unchanged.
- Unread: the column written empty (`INDEX(A1:B2,2,)`); row 0; an
  array constant.

### C 12. R43a `=DATE(2020,-0.5,1)`

- Read: 43770, 1 November 2019: the month is taken down to -1, not
  toward 0.
- Place: `date` (dates.rs 502): the month floored, not truncated.
- Tests: R43a; Cp, R44a, R44b, F19t010 to t012 unchanged.
- Unread: a negative fraction for the year or the day (left as
  truncated).

### C 13. R58b `=SLOPE(A1:A3,)`

- Place: `slope` (numeric.rs 143): a missing argument is `#VALUE!`
  before the shapes are compared (149).
- Tests: R58b; F28a, F28t002 to t014, R58a unchanged.
- Unread: the first argument missing.

### C 14. R28b `=SUMIF(A1:A2,">0",B1048576)`

- Read: 0 where emend gave `#VALUE!`. A1, A2 are 1 and 2, so both
  match; the sum area is B1048576 (empty) and one row past the grid.
- Place: criteria.rs 341 (`sub_area` returning `None`).
- Rule: the sum area is cut at the grid's edge; cells past it sum
  nothing.
- Tests: R28b (0); Ci unchanged.
- Unread: a number in the part inside the grid; AVERAGEIF the same
  way; columns past XFD.

### C 15. R87g `="(1)"+0` and R87h `="$1"+0`

- Read: -1 and 1.
- Place: `crate::value::text_to_number` (value.rs 208) is shared by
  arithmetic's reading of a text and by criteria. I propose a new
  reader for arithmetic alone (`Value::to_number`, value.rs 179, and
  `eval::number`, eval.rs 1188) that takes a number in parentheses as
  its negative and a leading `$` as nothing; criteria keep
  `text_to_number` as it is (not read with these forms).
- Tests: R87g, R87h; R87d to R87f unchanged.
- Unread: `($1)`, `$(1)`, `-$1`, `$ 1`, `1$`, other currency signs,
  `$1,000`; these forms as criteria.

### C 16. R87m, a long text joined to one more character

- Read: A1 holds 32767 characters; Excel's `=A1&"x"` is 32767
  characters, the `x` dropped.
- Place: `binary`, `Binary::Concatenate` (eval.rs 1223).
- Rule: a joined text over 32767 UTF-16 units is cut to its first
  32767 (not `#VALUE!`).
- Tests: R87m.
- Unread: a cut that falls inside a surrogate pair; the other places
  that check `MAX_TEXT`.

### C 17. R71c, R71d: a name inside a sheet's name's text

- Read: Z (Sheet1's, text `X*10`), with X Sheet1's (1) and Sheet2's
  (2) and no workbook X: `#NAME?` from Sheet1 and from Sheet2. So
  inside a sheet's name's text, as inside a workbook name's (R71a,
  R71b), a name with no qualifier is looked up among the workbook's
  names alone.
- Place: `crates/emend-calc/src/eval/names.rs` 254 to 262: the
  `Some(true)` arm gives `(Scope::Workbook, None)`. Every name's text
  then has one scope, so `Cells::name_is_the_sheets` and the
  `Scope::Unknown` refusal are no longer needed; I propose removing
  both, with their graph and recalc callers (planning's choice:
  remove, or keep the question unused).
- Tests: R71c, R71d (`#NAME?`); R71a, R71b unchanged.
- Unread: a qualified `Sheet1!X` inside a name's text.

### C 18. R66a, R67a, R66e, R67b: tables

- What separates the cases: the text stored in the file. Where the
  stored formula uses `@` (R66a `Sales[@]`, R67a and R66e
  `Sales[@Qty]`), Excel loaded the formula as `=#REF!` (its formula
  column reads `=#REF!`, in both modes). Where it stores
  `[#This Row]` (R66b to R66d, R66f, R67b), Excel loaded it and shows
  it with `@`. The cell's place does not separate them: R66e (inside
  the table) and R66f (same cell, long form) differ only in the
  stored text.
- R67b: the long form from Sheet2's B3 is 7, the Qty of the table's
  row 3: this row is taken by the calling cell's row on any sheet.
  R66d (below the data, same sheet) stays `#VALUE!`; R66c (the whole
  row from outside the columns) stays `#VALUE!`.
- Place: `crates/emend-calc/src/eval/table.rs`: `form` (168, the
  `strip_prefix('@')` branch) gives a spec whose area is `#REF!`;
  `area`, `Part::ThisRow` (315): the `table.sheet.is_none()` test
  removed.
- Tests: R66a, R67a, R66e (`#REF!`), R67b (7); R66b, R66c, R66d,
  R66f unchanged.
- Unread: other `@` forms in a stored text (`[@[Qty]:[Price]]`,
  `[@[Unit Price]]`, `[@]` with no table name); this row from another
  sheet outside the data rows, or of the whole row.
- The module's doc and specs/0065's ruling D 4 wording change with
  it ("on the table's sheet").

Ties to cases read: C 1 to C 18, yes, each to the rows named.


## D. The writer: a cached text with white space at either end (I 9)

### D 1. The primary

The private corpus, by count and class alone (`<phase>/ws-scan.py`,
`ws-scan2`, `ws-scan3`; 39 files by the manifest's producer: 17
excel-win, 17 libreoffice, 5 google-sheets):

- excel-win: 129 formula cells with a cached text (`t="str"`). 51 of
  them have a `<v>` whose text begins or ends with white space, in 1
  file: 49 end with a space, 2 begin with one. All 51 carry
  `xml:space="preserve"` on `<v>`, and no other excel-win `<v>` of a
  cached text carries it (51 with the attribute, 51 with white space).
- excel-win shared strings: 42 `<t>` with white space at either end
  (53 ends: 52 a space, 1 a line feed), in 9 files, each with
  `xml:space="preserve"`.
- libreoffice and google-sheets: no cached text with white space at
  either end; their shared strings with it (28 strings, 56 ends; 1
  string, 1 end) carry the attribute too.
- No file of any producer holds a tab at either end of a `<v>` or a
  shared `<t>`.

So Excel itself stores such a text raw, with `xml:space="preserve"`
on `<v>`, and only then.

**For planning.** No primary in reach shows a tab: neither how Excel
stores a cached text beginning with a tab nor whether it reads one
back from a `<v>` that carries the attribute. Round 2 read only the
form without the attribute (F26b, F26t005: the tab dropped). The fix
below follows Excel's own form for a space; that it keeps the tab is
unread. By I 12 this is a fix that cannot be tied to a case round 2
read for its effect. Planning's call (or the maintainer's, by I 9):
accept it on the corpus's form, or read it in a third round.

### D 2. Place and rule

- `crates/emend/src/cache.rs`, `Cached::element` (103): for
  `Cached::Text` whose first or last character is a space, tab, line
  feed or carriage return, the start tag is `<v xml:space="preserve">`.
  The test of white space is that of `comment_t` (package.rs 21316).
  Every writer of a cached text goes through `element`
  (`set_cached_value`, `set_formula_with_value`).
- The reader: `<v>`'s attribute must not change what the reader
  gives; a test reads back such a cell. (Not yet checked in the
  reader's code; the test decides.)
- Size: the code is inside the Cargo feature `cache`, off by default,
  so the core's default build should not change. Ruling I 9 asks for
  the measure against the ceiling all the same; it goes in the logged
  run.

### D 3. Tests

A unit test of `element` for a text beginning with a tab, one ending
with a space, and one with neither (no attribute, bytes as now); a
round trip of F26b's value (`\ta` as `TRIM("\ta ")` gives it) through
the writer and the reader.


## E. I 12 in one list

Fixes tied to a case round 2 read, for their effect: A (all but the
comparison operators other than `=` if planning takes "all six"), B 1
to B 3, C 1 to C 18.

Not tied, for their effect: D (the tab kept by Excel after the fix),
and in A the five comparison operators other than `=` (only under the
"all six" choice).

Points for planning's ruling: A 1 (the boundary's measure and the
documents' wording), A 2 (`=` alone or all six), B 1 (the read point
or a round number), C 3 (the cause is in the receivers), C 15 (the
arithmetic reader apart from criteria's), C 17 (remove the question
or keep it), D 1 (accept the corpus's form for a tab, or a third
round).
