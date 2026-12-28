# M14 part 1 P3: the design note (specs/0074, ruling K 5)

Written at 986fb58. No code yet, no corpus run. The 17 functions: `STDEV.S`,
`STDEV.P`, `VAR.S`, `VAR.P`, `MODE.SNGL`, `PERCENTILE.INC`, `QUARTILE.INC`,
`RANK.EQ`, `RANK.AVG`, `COVARIANCE.P`, `COVARIANCE.S`, `CEILING.MATH`,
`FLOOR.MATH`, `ISOWEEKNUM`, `DAYS`, `NETWORKDAYS.INTL`, `WORKDAY.INTL`.

In short: eight are an older function under a second name; nine need code, most
of it in readers the crate has. No new refusal class. The graph and the core do
not change. `NEWER` and `not_yet_computed` leave. Six ASKs are at the end.

Sources, read 2026-12-27 and saved under `note-probe/pages/`: each function's
own page on Microsoft Support, and those of `CEILING` and `FLOOR`. [M] marks a
rule a page states. [C] marks a choice: each gets a tagged case in P4 and goes
to part 4's Excel check. [X] marks a rule Excel gave for the older function
(`specs/0066`, `specs/0071`), unread for the newer name. "LO" is what the pinned
LibreOffice image (25.2.3) gave for one of 233 fictional cases
(`note-probe/cases.tsv`, `note-probe/lo-read.txt`): evidence about LibreOffice,
not about Excel.

## 1. Names, limits, and what each shares

| Function | Arguments | Code |
|---|---|---|
| `STDEV.S`, `STDEV.P`, `VAR.S`, `VAR.P` | 1 to 254 [M] | `STDEV`, `STDEVP`, `VAR`, `VARP` |
| `MODE.SNGL` | 1 to 254 [M] | `MODE` |
| `PERCENTILE.INC`, `QUARTILE.INC` | 2 [M] | `PERCENTILE`, `QUARTILE` |
| `RANK.EQ` | 2 to 3 [M] | `RANK` |
| `RANK.AVG` | 2 to 3 [M] | `RANK`'s pass, which also counts the ties |
| `COVARIANCE.P`, `COVARIANCE.S` | 2 [M] | new sums over `SLOPE`'s reader of pairs |
| `CEILING.MATH`, `FLOOR.MATH` | 1 to 3 [M] | `CEILING`'s and `FLOOR`'s `multiple` |
| `ISOWEEKNUM` | 1 [M] | `WEEKNUM`'s type 21 |
| `DAYS` | 2 [M] | new, on `DATEVALUE`'s text reader |
| `NETWORKDAYS.INTL`, `WORKDAY.INTL` | 2 to 4 [M] | the older two's code, given the weekend |

The eight in the first four rows are entries of `FUNCTIONS` that name the
older `Function` value: `("_XLFN.STDEV.S", Function::Stdev, 1, 254)`. So they
cannot differ from the older ones, and take their array places with them. The
other nine get a `Function` value each. Every name is stored with `_xlfn.` but
the last two (P1's note). `COVAR`, `COVARIANCE.P`'s older name, is not in the
crate; part 2 adds it as an entry naming the same value.

One effect: `graph.rs`'s `function_name` gives the first name in the table, so
an edge under a call of `STDEV.S` is labelled `STDEV`. The label is read by
`calc-survey`'s counts alone (`compare/whole.rs` 948).

## 2. The rules

Where nothing is said, an argument follows the rules of the 155: one value by
implicit intersection, arithmetic's coercion, the first error in argument order
as the result.

### Statistics

- The eight: the older function's rules, whole. One page statement is not
  followed: `STDEV.S`'s and its three siblings' pages say an error value in a
  reference is ignored, and two lines below that an error value causes an
  error. Excel gave `#N/A` for `STDEV` over cells holding one (stdev-5, and
  var-5 for `VAR`), so the cell's error is the result [X].
- `RANK.AVG`: `RANK`'s rank plus half of the ties less one, [M] by
  `RANK.EQ`'s page, which gives the correction. Its errors are `RANK`'s:
  `#N/A` when the number is not there, `#VALUE!` when `ref` is no area.
- `COVARIANCE.P` is the sum of the products of the differences from the two
  means, over n [M]; `COVARIANCE.S`, over n - 1.
  - Different numbers of cells: `#N/A` [M].
  - No pair: `#DIV/0!` [M]. One pair: 0 to `.P`, `#DIV/0!` to `.S` [M].
  - A pair with a text, a boolean or an empty cell on either side is left out
    whole. The pages say such values "are ignored" [C, as `SLOPE`; LO the
    same for a text and an empty cell, but it counts a boolean].
  - The first error by place is the result; an argument written empty is
    `#VALUE!` [C, as `SLOPE`].
  - As many cells in another shape pair by place [C, as `SLOPE`; LO
    `#VALUE!`].

### CEILING.MATH and FLOOR.MATH

The significance's sign is not used: s below is its size [C; LO the same]. The
pages say only that it is 1 by default, "-1 for negative numbers". m is the
mode: 0 when not given or written empty [C], any other number, a fraction or a
negative one included, is "not 0" [M by the examples with -1; C for 0.5].

| n | s | m | `CEILING.MATH` | `FLOOR.MATH` |
|---|---|---|---|---|
| above 0 | above or below 0 | any | up, away from 0 [M] | down, toward 0 [M] |
| below 0 | above or below 0 | 0 | up, toward 0 [M] | down, away from 0 [M] |
| below 0 | above or below 0 | not 0 | down, away from 0 [M] | up, toward 0 [M] |
| 0 | any | any | 0 | 0 |
| any | 0 | any | 0 [C; LO] | 0 [C; LO] |

- [M] in the table is for s above 0; s below 0 is the [C] just stated.
- `FLOOR.MATH`'s page contradicts itself: "By using 0 or a negative number as
  the Mode argument, you can change the direction". Its own default (mode not
  given rounds -6.7 to -7) and its example ("a non-zero Mode") say not 0. The
  note takes not 0. LO the same.
- `FLOOR(5,0)` is `#DIV/0!` in Excel, so 0 for `FLOOR.MATH(5,0)` is a real
  question for part 4.
- A significance written empty is not given, so 1 [C; LO]. A reference to an
  empty cell is 0, so the result is 0 [C; LO].
- The figures are `CEILING`'s: the quotient's and the product's 15-digit
  decimals, so `CEILING.MATH(0.3,0.1)` is 0.3. A quotient past the doubles is
  `#NUM!`. A result of 0 is never -0.
- In code: `multiple(n, s, f)` for n above 0 or mode 0, `multiple(n, -s, f)`
  for the third row, after s = 0 is answered. `multiple` does not change.

### Dates

- `ISOWEEKNUM`: Monday begins the week, and week 1 holds the year's first
  Thursday (ISO 8601). A date below 0 or past the last is `#NUM!` [M], a text
  that is no date `#VALUE!` [M]. A date text is read, and refused where the one
  reader does not read it. Before 1 March 1900 it follows the serial's days, as
  `WEEKNUM` does.
- `DAYS(end, start)`:
  - Numbers: the whole day of each, then the difference, so
    `DAYS(10.1,3.9)` is 7 [C; LO 6.2. The page says "EndDate-StartDate" and
    "the number of days"].
  - A text is `DATEVALUE` of it [M], through `text_to_date`: `DAYS("5",3)` is
    `#VALUE!` [LO 2], and a text with a time is refused as
    `date_text_not_read`, as `DATEVALUE` refuses it.
  - A number outside the system's days is `#NUM!` [M], found after both
    arguments' errors [C]. A missing argument and an empty cell are 0 [C; LO].
- The weekend of the two `.INTL` functions, by value:

  | Weekend | Days off |
  |---|---|
  | not given, written empty [C; LO], 1 | Saturday, Sunday |
  | 2, 3, 4, 5, 6, 7 | Sunday and Monday, then each pair one day on, to Friday and Saturday [M] |
  | 11 to 17 | Sunday alone, then each day one on, to Saturday alone [M] |
  | a text of seven 0s and 1s | the days marked 1, from Monday [M] |

  | Bad form | Result |
  |---|---|
  | any other number: 0, 8 to 10, 18 up, below 0 | `#NUM!` ([M] for 0 in `WORKDAY.INTL`; [C] for the rest and for the other function; LO `#VALUE!`) |
  | a text of another length, the empty text, or another character | `#VALUE!` [M]; so `"1"` and `"11"` are not the numbers |
  | `"1111111"` | 0 to `NETWORKDAYS.INTL` [M]; `#VALUE!` to `WORKDAY.INTL` ("an invalid string" [M]; the error [C]), for 0 days too [C; LO] |
  | a reference to an empty cell | 0, so `#NUM!` [C; Excel gave it for `WEEKNUM`'s type] |
  | a boolean | `#VALUE!` (ASK 4) |
  | an error | itself |

  A number is truncated toward 0, so 1.9 is 1 [C; LO `#VALUE!`].
- The order of errors in the two [C]: start, then end or days, then the
  weekend, a bad form included; then a date out of range; then the holidays,
  whose rules are the older functions'.
- In code: `network_days`, `work_day` and `add_working` take the seven days
  off, where they now hold Saturday and Sunday. A week has 7 less those days
  that work, so whole weeks are still jumped and a count of any size costs no
  walk; with one working day the walk is at most seven days. The older two
  pass Saturday and Sunday.

## 3. How NEWER and not_yet_computed are removed

- The 17 names move to `FUNCTIONS` (155 to 172) and `NEWER` is deleted.
  `known` becomes `find(..).is_some()`; `classify`'s answer is the same for all
  31.
- `eval::call` loses the branch that gives the class. `Class::NotYetComputed`,
  its key and its place in `ALL` are deleted: 24 to 23, `lookup_not_computed`
  the last. Neither name is in the tag v0.4.0, so no published version loses
  one.
- Four tests loop over `NEWER`: two in `functions/tests.rs`, one in
  `parser/tests.rs`, one in `recalc/tests.rs`. The written list of the 31
  becomes one list in the tests, and each keeps what it proves: the stored form
  is found, read as one call, and computed; the other form is kept as
  `other_function`. Two more name the class or count 24 (`eval/tests.rs`,
  `dates/tests.rs`), and `lookup/tests.rs` counts 24.
- The module comments of `functions.rs` and `eval.rs` that describe the list
  go. The documents' figures (141, 22) stay until part 4 (ruling K 4), when
  they become 172 and 23, before part 2's and 3's additions.

## 4. What changes, and its readers (ruling D 6)

| Changed | Its readers | After |
|---|---|---|
| `FUNCTIONS`, `find` | `eval::call`; `reference_or_literal`, two places; `graph`'s walk and `function_name`; `functions::known` | 17 entries more; `reference_or_literal` still admits `INDEX`, `OFFSET` and `INDIRECT` alone; in `graph` the 17 are plain functions |
| the same, in the tools | `calc-survey`: `main.rs` 1204, `compare/whole.rs` 269 and 293 | eight more lines a name; a cell calling one is evaluated |
| `known` | `recalc::classify` | the same answer |
| `call`'s array places | itself | both arguments of the two `COVARIANCE`s; the first of `PERCENTILE.INC` and `QUARTILE.INC` with the shared value |
| `aggregate::rank` | `RANK`, `RANK.EQ` | counts ties; the two unchanged |
| `numeric::line` or a sibling, over `pairs` | `SLOPE`, `INTERCEPT`, `CORREL` | unchanged; two functions more |
| `math::apply` | the sixteen | unchanged; two functions more, whose optional arguments are told from 0 |
| `dates::week_num` | `WEEKNUM` | unchanged; `ISOWEEKNUM` calls it |
| `dates::network_days`, `work_day`, `add_working` | `NETWORKDAYS`, `WORKDAY` | the days off as an argument; both unchanged, held by their present tests |
| `Class::ALL` | `calc-survey` `compare.rs` 195, `compare/whole.rs` 254, `proof.rs` 33; tests | 24 to 23 |

`recalc.rs` and `graph.rs` do not change.

The corpus comparison: against Milestone 12's bytes the `--whole` output has 31
times 8 lines more and 6 for `lookup_not_computed`, 254, each 0 or `unproven`,
and none of `not_yet_computed`. P1 counted 0 corpus calls of the two names
stored bare, so no count can move for them.

## 5. Which test proves which rule (rulings F 4, K 2 and K 3)

A test of the evaluator, on both targets: every rule and error of section 2;
the table of signs and modes row by row; each weekend number and each bad form;
each of the eight equal to its older name over one list of argument sets; both
date systems for the four date functions; a large `WORKDAY.INTL` count against
a day-by-day walk, for each of the 14 numbers.

A test of `recalculate`:

- each of the 17 in its stored form computed and written, and its other form
  kept as `other_function`;
- a cell calling one, fed by an edit in each of its arguments (a holiday, a
  weekend text in a cell);
- `DAYS` of a text not read reported as `date_text_not_read`, and the
  recalculation asked for.

P2's six tests (ruling K 2) go in the first code commit, in the files of the
functions they test, named as P2's. The driver shows that the first fails with
`XLOOKUP`'s and `XMATCH`'s array places removed.

For ruling K 3 the driver removes, one at a time in a copy, each new argument
place and each new check, and shows the named test fail: the `COVARIANCE`s'
array places; the shared place of `PERCENTILE.INC` and `QUARTILE.INC`; the
weekend's number, length and character checks; the all-ones check; the text
branch of `DAYS`. The stop report names each pair.

## 6. For P4

Where these rules differ from LO, P4 will count a difference. Known now:

- LO gives `#VALUE!` where the rules give another error: `MODE.SNGL` with no
  number twice (`#N/A`); a `k` or `quart` out of range and an empty array
  (`#NUM!`); `COVARIANCE` of unequal counts (`#N/A`), of no pair, or of one
  pair to `.S` (`#DIV/0!`); a bad weekend number, and a date out of range
  (`#NUM!`).
- LO computes where the rules give an error: `RANK.EQ(5,5)` and
  `RANK.AVG(5,5)`; `MODE.SNGL(1,1,)`; `ISOWEEKNUM`, `DAYS`, `WORKDAY.INTL` and
  `NETWORKDAYS.INTL`'s end past the system's days; a holiday below 0; a boolean
  to the two `.INTL`.
- The rules compute where LO gives an error: a number written as text in
  `STDEV.S` and `MODE.SNGL`; `QUARTILE.INC` with -0.5; pairs in another shape;
  a weekend of 1.9.
- LO counts a boolean in an area: `STDEV.S(K1:K5)` over one number and one
  boolean, where the rules give `#DIV/0!`, and the same in the `COVARIANCE`s.
- Different values: `DAYS` of fractions, of "5" and of a text with a time;
  -0 from `CEILING.MATH(-0.5)`.

## 7. ASKs

1. The eight as second names of one `Function` value, with the graph's label
   as its one effect. Accepted?
2. `DAYS` of numbers with fractions: the whole day of each. The other reading
   of the page is the plain difference. Accepted as a choice?
3. `DAYS` of a text by `DATEVALUE` to the letter, so `"5"` is `#VALUE!` where
   every other date argument of the crate reads 5. Accepted?
4. Booleans, on which every page is silent. Excel gave `#VALUE!` for
   `NETWORKDAYS`, `WORKDAY` and `WEEKNUM`. I propose `#VALUE!` in the two
   `.INTL`, the weekend included, and in `ISOWEEKNUM`, whose page gives
   `#VALUE!` for "not a valid date type"; and 1 or 0 in `DAYS`, as `DAY` and
   `WEEKDAY` read one. Accepted as choices?
5. A bad weekend number is `#NUM!` in both functions, though Microsoft shows it
   for 0 in `WORKDAY.INTL` alone. Accepted?
6. `FLOOR.MATH`'s mode by its default and its example, against its remark.
   Accepted, with a case for part 4?
