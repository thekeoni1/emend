# specs/0068 P1 design note: logic, information, counting and statistics (29)

Implementing session, 2026-12-17. At HEAD 4293234 (doc commit, local).
No code written. Authority: specs/0068 (a18fe3e9...). Paths are
repo-relative.

## 0. Terms

- "one-value place": the argument is reduced to one value by
  `eval::scalar` (an area gives one cell by implicit intersection;
  no own cell and more than one cell is refused `area`; a
  multi-cell area inside a name's text is refused `name_area`;
  no intersection is `#VALUE!`).
- "arithmetic read": `eval::number` (number; boolean 1/0; empty 0;
  a text that reads as a number, or as a date the reader reads,
  gives it; a date text Excel may read but the reader does not is
  refused `date_text_not_read`, one needing today with none given
  `today_not_given`; other text `#VALUE!`; an error is itself).
- "SUM reader": `aggregate::numbers` as it stands. Area: numbers
  only, texts/booleans/empty skipped, an error is the result.
  Direct: number; boolean 1/0; text by arithmetic read; error is
  the result; missing argument and a function's empty value are
  the number 0 (specs/0066 ruling J 6).
- "A reader" (new, for AVERAGEA, MAXA, MINA): as the SUM reader but
  in an area a text (the empty text included) is 0 and a boolean is
  1/0; empty cells are skipped.
- "array place": `eval::call`'s `as_array` (specs/0063 ruling I,
  K 2): reference forms or reference-free expressions only, else
  refused `array_argument`.
- "first error": reading order, arguments left to right, an area
  row by row; reading stops at it.

Refusal classes reachable by every function here, not repeated per
row: `argument_count` (outside the limits), `cell_refused`,
`unbounded_area` (an area read cell by cell with no extent given
and over the limit). Those named per function are in addition.

## 1. Per function

### Logic and information (11)

| Fn | Args | Takes | Errors returned | Refusals |
|---|---|---|---|---|
| OR | 1-255 | as AND (`functions::and`): direct value read as a logical (number not 0 true; boolean; empty/missing false; text TRUE/FALSE any case; other text `#VALUE!`); area (one cell included): numbers and booleans, texts and empty skipped | first error; `#VALUE!` when no logical read | - |
| ISBLANK | 1 | one-value place | never (boolean for any value) | area, name_area |
| ISTEXT | 1 | one-value place; true for any text, the empty text included | never | area, name_area |
| ISNONTEXT | 1 | one-value place; true for all but a text (empty, error included) | never | area, name_area |
| ISERROR | 1 | one-value place; any of the fifteen errors | never | area, name_area |
| ISERR | 1 | one-value place; any error but `#N/A` | never | area, name_area |
| ISNA | 1 | one-value place; `#N/A` only | never | area, name_area |
| ISLOGICAL | 1 | one-value place; a boolean only (text "TRUE" is false) | never | area, name_area |
| ISEVEN | 1 | one-value place, arithmetic read, truncated toward 0, even | the argument's error; `#VALUE!` for a text not a number (see 3.1 on booleans) | area, name_area, date_text_not_read, today_not_given |
| ISODD | 1 | as ISEVEN, odd | as ISEVEN | as ISEVEN |
| N | 1 | one-value place; number as is, boolean 1/0, error as is, text (numeric text and date text included), empty: 0 | the argument's error | area, name_area |

ISBLANK detail: true only when the argument is an area (a reference,
a name or a table reference giving one, `IF`'s branch kept as a
reference included) whose cell is empty. A `Value::Empty` given by a
function (`IFERROR(A1,0)` with A1 empty) is not a cell and gives
false, by the same reasoning as ruling J 6 (such a value is the
number 0 to SUM and AND). An implicit intersection that fails is
`#VALUE!`, so ISBLANK false, ISERROR true; the existing ISNUMBER
rule is the same. Unread choice.

ISEVEN/ISODD for magnitudes at or above 2^53 (every double there is
whole and even): `n.trunc() % 2.0`. Excel's limit, if it has one
(the Analysis ToolPak functions sometimes give `#NUM!` for large
inputs), is unread.

### Counting and statistics (18)

The table the spec asks for (5 functions; T = text, B = boolean,
E = empty cell / empty value; "ref" = in an area, one cell
included; "direct" = written as an argument or given by a
function):

| Fn | T ref | T direct | B ref | B direct | E ref | E direct / missing | Error ref | Error direct |
|---|---|---|---|---|---|---|---|---|
| COUNT | skipped | counted when it reads as a number (arithmetic read), else skipped | skipped | counted | skipped | counted (as 0) | skipped | skipped |
| COUNTBLANK | not blank; empty text IS blank | n/a: argument must be an area, else `#VALUE!` | not blank | n/a | blank, past the extent in use too | n/a | not blank, not returned | n/a |
| AVERAGEA | 0, counted (empty text too) | number when it reads as one, else `#VALUE!` | 1/0, counted | 1/0 | skipped | 0, counted | result | result |
| MAXA | 0, taken | as AVERAGEA | 1/0 | 1/0 | skipped | 0 | result | result |
| MINA | 0, taken | as AVERAGEA | 1/0 | 1/0 | skipped | 0 | result | result |

COUNT ignores errors in areas and as arguments (Microsoft's
documentation of COUNT: error values are not counted); no error is
ever its result. COUNT's direct text read may still be refused
`date_text_not_read` (it uses `eval::number`). MAXA/MINA of nothing
taken: 0. AVERAGEA of nothing: `#DIV/0!`.

| Fn | Args | Takes | Errors returned | Refusals (beyond 0.) |
|---|---|---|---|---|
| COUNT | 1-255 | table above | none | date_text_not_read, today_not_given (direct text) |
| COUNTBLANK | 1 | one area; cells empty or holding the empty text; cells past the extent counted as COUNTIF's tail is | `#VALUE!` when the argument is not an area | - |
| AVERAGEIFS | 3-255, odd | average area, then (criteria area, criterion) pairs; `criteria::apply` as SUMIFS, result as AVERAGEIF | `#VALUE!` (an area argument not an area; shapes unequal); first error in a matched average cell; `#DIV/0!` no number averaged | date_text_not_read, today_not_given (criteria, as SUMIFS) |
| AVERAGEA | 1-255 | A reader | first error; `#DIV/0!` none | date_text_not_read (direct text) |
| MAXA, MINA | 1-255 | A reader | first error | as AVERAGEA |
| MEDIAN | 1-255 | SUM reader, numbers sorted | first error; `#NUM!` no number | date_text_not_read (direct) |
| MODE | 1-255 | SUM reader; the most frequent number (exact double equality), first by position among ties | first error; `#N/A` none repeats or no number | as MEDIAN |
| SMALL | 2 | as LARGE (`aggregate::large`): k first (arithmetic read, its error first), array (array place, area numbers only, a value one number); k < 1 `#NUM!`; k from 1 rounded up; k > count `#NUM!` | k's error, then the array's first error; `#NUM!` | array_argument (first), date_text_not_read |
| STDEV, VAR | 1-255 | SUM reader; n - 1 | first error; `#DIV/0!` fewer than 2 | as MEDIAN |
| STDEVP, VARP | 1-255 | SUM reader; n | first error; `#DIV/0!` none | as MEDIAN |
| PRODUCT | 1-255 | SUM reader | first error; 0 when no number (as SUBTOTAL 6) | as MEDIAN |
| INTERCEPT | 2 | as SLOPE (`numeric::slope`): both array places, paired by place, pairs with a non-number skipped; mean y - slope * mean x | `#VALUE!` either argument written empty; `#N/A` cell counts differ; first error by place, ys before xs; `#DIV/0!` no pair or xs all equal | array_argument (both) |
| CORREL | 2 | as SLOPE; sum(dx dy) / sqrt(sum dx^2 * sum dy^2) | as INTERCEPT, `#DIV/0!` also when the second array's values are all equal | array_argument (both) |
| PERCENTILE | 2 | array (first, array place, as SMALL's), k (arithmetic read, not truncated); Excel's inclusive form: h = k (n - 1), v[floor h] + (h - floor h) (v[floor h + 1] - v[floor h]) | k's error first (as LARGE; unread here); array's first error; `#NUM!` k < 0 or k > 1 or no number | array_argument (first), date_text_not_read |
| QUARTILE | 2 | as PERCENTILE with k = trunc(quart) / 4 | as PERCENTILE; `#NUM!` trunc(quart) < 0 or > 4 | as PERCENTILE |

STDEV, STDEVP, VAR, VARP and PRODUCT reuse `aggregate::Tally` (the
`Kind` values exist for SUBTOTAL 6, 7, 8, 10, 11). The variance is
Welford's one-pass, as SUBTOTAL's already is; its last digits may
differ from a two-pass sum. P3 measures it; see 3.6.

## 2. Code placement, the table, the graph

### Where the code goes

- `eval/functions.rs`: OR, by generalising `and`/`and_area` to a
  fold with `all` or `any` (one reader, so OR cannot drift from
  AND). FUNCTIONS grows 52 -> 81 (the `[..; 52]` type, 29 rows, 29
  `Function` variants with doc lines); `fits` gains AVERAGEIFS
  (odd count, as SUMIFS); `apply` dispatches the new variants.
- `eval/information.rs` (new, `mod information;` private, as
  `aggregate`): the nine IS functions, ISEVEN, ISODD, N. Kept out
  of functions.rs (525 lines) so each module stays one topic.
  ISNUMBER stays where it is.
- `eval/aggregate.rs`: COUNT, COUNTBLANK, AVERAGEA, MAXA, MINA,
  PRODUCT, STDEV, STDEVP, VAR, VARP, SMALL (beside LARGE, sharing
  its k and array reading).
- `eval/statistics.rs` (new, private): MEDIAN, MODE, PERCENTILE,
  QUARTILE, over a sorted list built with `aggregate`'s readers
  (`numbers`, `area_numbers` become `pub(super)`).
- `eval/criteria.rs`: AVERAGEIFS (pair starts and shape check as
  SUMIFS, result as AVERAGEIF).
- `eval/numeric.rs`: INTERCEPT, CORREL; SLOPE's pairing moved into
  one `pairs` helper the three share, SLOPE's results unchanged
  (its tests are the check).
- `eval.rs`: `as_array` gains SMALL, PERCENTILE, QUARTILE (i == 0)
  and INTERCEPT, CORREL (all); the `Class::ArrayArgument` doc list
  names them.

Every rule chosen where Excel's behaviour is not certain goes in the
module's "Choices where Excel's behaviour was not certain" section,
as the 52 have it. See 4.1 on document sentences.

### The graph and the recalculation

No change, as planning expects. `graph::walk` makes every argument
of a listed function a precedent except ROW, COLUMN, ROWS and
OFFSET's first; each of the 29 reads its arguments' values
(ISBLANK and COUNTBLANK read the cells' values), so that default is
right. None of the 29 is volatile or reads outside the workbook,
so `recalc::RECALCULATED` and `READS_OUTSIDE` are unchanged.
`recalc::classify` reads FUNCTIONS, so a formula calling one of the
29 stops being kept as `other_function` and is evaluated; the corpus
calls none of them (specs/0068), so its counts should not move.

### Side effects of the table growing (for planning)

- `tools/calc-survey` iterates FUNCTIONS (`main.rs` 1184,
  `compare/whole.rs` 269, 293): its output gains 29 `function`
  lines and 29 x 7 `whole.fn.*` keys, all zero on the corpus. Counts
  equal, text longer. The acceptance line on the 39-workbook counts
  should be read as counts, not as a byte-equal file.
- Tests that pin the count: `functions/tests.rs` 39
  (`FUNCTIONS.len() == 52` -> 81) and `aggregate/tests.rs` 200
  (parity map gains AVERAGEIFS, odd).

## 3. Where LibreOffice and Excel differ, and where the spec looks wrong

3.1 SPEC POINT, ISEVEN and ISODD are not "IS functions" in the
spec's sense. The spec says "The IS functions take one argument and
return a boolean for any value, an error included" and lists ISEVEN
and ISODD in the same group. Excel's ISEVEN/ISODD (Analysis ToolPak
origin) return `#VALUE!` for a non-numeric argument and pass an
error argument through (Microsoft's documentation: "If number is
nonnumeric, ISEVEN returns the #VALUE! error value"). I plan the
documented behaviour (row in 1.) and ask planning to confirm the
spec's sentence means the nine ISBLANK..ISNONTEXT only. Booleans:
I believe Excel gives `#VALUE!` for ISEVEN(TRUE) and LibreOffice
reads TRUE as 1; not read by me. Plan: `#VALUE!` for a boolean,
recorded as a likely LibreOffice/Excel difference for part 4.

3.2 AVERAGEIFS and an empty criteria cell. Microsoft's
documentation of AVERAGEIFS says an empty cell in a criteria range
is treated as 0. The spec says AVERAGEIFS uses SUMIFS's criteria
reader, under which an empty cell matches only `""`, `=` and `<>`
forms. I believe the documentation sentence does not describe what
Excel does (COUNTIFS and SUMIFS do not match an empty cell with 0),
but it is unread. I implement the spec and ask for a P3 case and a
part 4 Excel case (`AVERAGEIFS(avg, crit, 0)` with an empty
criteria cell).

3.3 COUNTBLANK and the empty text. Excel counts a cell holding the
empty text (a formula giving `""`) as blank (documented).
LibreOffice's handling of an empty string result is, to my
knowledge, the same, but I have not read it. P3 case planned.

3.4 N with a multi-cell reference. I do not know whether Excel's N
takes the area's first cell or intersects implicitly; the plan is
implicit intersection (the general one-value rule). P3 case
planned; a likely candidate for part 4.

3.5 MODE, COUNT and PRODUCT with direct booleans, numeric texts and
missing arguments follow the SUM reader (COUNT: counted; PRODUCT:
a missing argument is 0, so `PRODUCT(2,)` is 0). Unread in Excel
and LibreOffice; named as choices. PRODUCT's missing-argument
result is the one I am least sure of.

3.6 Summation. LibreOffice sums with a compensated (Neumaier)
sum; emend-calc's sum is plain left to right, and the variance is
Welford's. Last-digit differences in AVERAGEA, STDEV(P), VAR(P),
INTERCEPT and CORREL are possible in P3; the agreement rule of
`docs/measurements.md` decides, and any that remain are causes to
find, not to drop.

3.7 Not in the spec, found while reading (no change planned in
P1, for planning's ruling): SUBTOTAL 2 and 102 (COUNT) read with
the SUM reader, so an error cell in the area is its result. Excel's
COUNT ignores errors; I believe SUBTOTAL(2, ...) does too. If
planning agrees, COUNT's reader would serve SUBTOTAL 2 as well;
that changes an existing function's result and so is planning's
call, not P1's by default.

Other choices (named, unread): ISBLANK of a function's empty value
false (1.); ISEVEN beyond 2^53; SMALL k rounded up as LARGE; MODE
equality exact; PERCENTILE/QUARTILE k's error before the array's.

## 4. Questions for planning

4.1 Document sentences. P1 "writes no document sentence". I read
that as the README, CHANGELOG, `docs/` and Cargo.toml's description,
and plan to leave `lib.rs`'s "evaluates the 52 functions" line and
the Cargo description ("52 Excel functions") stale until part 4.
The rustdoc rule text inside each eval module (as the 52 have) I
plan to write in P1, since it is how the code states its rules.
Please confirm both readings.

4.2 Confirm 3.1 (ISEVEN/ISODD return errors) and 3.7 (SUBTOTAL 2
left alone in P1).

## 5. Tests (both targets)

In each module's `tests.rs`, with the existing `Grid` helpers:

- Per function: each row of 1., each cell of the table in 1. (text,
  boolean, empty, error; by reference and direct), each error it
  returns, each refusal class named for it (array_argument for
  SMALL, PERCENTILE, QUARTILE, INTERCEPT, CORREL with
  `(A1:A3>0)*B1:B3`; area for the one-value functions with no own
  cell; date_text_not_read for ISEVEN and COUNT's direct text).
- OR: AND's existing cases mirrored, plus "any" over areas.
- ISBLANK: empty cell, empty text cell, `IF(TRUE,A1)`, `IFERROR(A1,0)`.
- COUNTBLANK: whole column (tail count), empty text, errors.
- AVERAGEIFS: SUMIFS's shape and pair cases, `#DIV/0!`.
- MODE: ties by position, no repeat; MEDIAN even/odd count;
  PERCENTILE at 0, 1, between, out of range; QUARTILE 0 to 4 and
  truncation; SMALL as LARGE's cases.
- INTERCEPT/CORREL: SLOPE's cases, and SLOPE's tests unchanged
  after the shared `pairs` helper.
- `every_argument_count_at_each_side_of_its_limits` covers the 29
  through FUNCTIONS; FUNCTIONS length 81.
- One recalc test: an edit to a cell ISBLANK reads recalculates it
  (graph default holds).

Run: `cargo test -p emend-calc` on the host and with
`--target i686-unknown-linux-musl`; fmt (touched files only),
clippy, the gate. Constraints kept: emend-calc depends on emend
alone, no `unsafe`, the core untouched, no new dependency, no
corpus content (all test values fictional).
