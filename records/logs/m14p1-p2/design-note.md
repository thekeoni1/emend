# M14 part 1 P2: the design note (specs/0074, ruling G 5)

Written at bbb5a8b. No code yet, no corpus run. The 14 functions: `IFS`,
`IFNA`, `XOR`, `SWITCH`, `CONCAT`, `TEXTJOIN`, `NUMBERVALUE`, `UNICHAR`,
`UNICODE`, `MAXIFS`, `MINIFS`, `XLOOKUP`, `XMATCH`, `ISFORMULA`.

In short: all 14 fit the evaluator as it is, with two additions: a method of
`Cells` that says whether a cell holds a formula, and one refusal class for
the shapes of `XLOOKUP` not computed. The graph does not change. The core is
not touched. Six ASKs are at the end.

Sources, read 2026-12-27 and saved under `note-probe/pages/`: each function's
own page on Microsoft Support ("IFS function" and so on). [M] marks a rule a
page states. [C] marks a choice where the page is silent: each gets a tagged
case in P4 and goes to part 4's Excel check. "LO" is what the pinned
LibreOffice image (25.2.3) gave for one of 288 fictional cases
(`note-probe/cases.tsv`, `note-probe/lo-read.txt`). It is evidence about
LibreOffice, not about Excel.

## 1. How a name leaves NEWER

- P2 takes the 14 names out of `NEWER` (31 to 17) and adds them to
  `FUNCTIONS` (141 to 155) under the stored name in upper case, `_XLFN.IFS`.
  `find` compares the whole name, so the bare `IFS` stays `other_function`.
- A formula calling one goes from `not_yet_computed` to computed. No other
  formula's class changes.
- The test of the 31 written out holds its list in two parts: the 14 found by
  `find`, the 17 in `NEWER`, no name in both. The tests that loop over
  `NEWER` get their new counts, and keep the 14 other forms by the list.
- The texts that say 141 (`lib.rs`, the crate's README,
  `docs/calculation.md`) stay until part 4, as in Milestone 12.

Argument counts, fewest and most; outside them `argument_count`:

| Function | Limits | From |
|---|---|---|
| `IFS` | 2 to 254, even | [M] 127 conditions |
| `IFNA` | 2 | [M] |
| `XOR` | 1 to 254 | [M] |
| `SWITCH` | 3 to 254 | [M] 126 pairs, 254 arguments |
| `CONCAT` | 1 to 254 | [M] `text1` and 253 more, as I read the page |
| `TEXTJOIN` | 3 to 254 | [M] 252 texts |
| `NUMBERVALUE` | 1 to 3 | [M] |
| `UNICHAR`, `UNICODE`, `ISFORMULA` | 1 | [M] |
| `MAXIFS`, `MINIFS` | 3 to 253, odd | [M] 126 pairs |
| `XLOOKUP` | 3 to 6 | [M] |
| `XMATCH` | 2 to 4 | [M] |

## 2. The rules

Where nothing is said, an argument follows the rules of the 141: one value by
implicit intersection, arithmetic's coercion, truncation toward 0, and the
first error in argument order as the result.

### Logic

- `IFS`. Conditions are read left to right by `IF`'s reader of a logical, so
  a number not 0 is TRUE and a text that is not TRUE or FALSE is `#VALUE!`
  [M]. The first TRUE takes its value, given as `IF`'s branch is: a reference
  stays one, one written empty is 0 [C; LO `#N/A`; the page says "Can be
  empty"]. None TRUE is `#N/A` [M]. A condition's error is the result.
- `SWITCH`. The values are compared with the expression left to right, and the
  first equal takes its result. An argument left over is the default [M]; with
  none, `#N/A` [M]. "Equal" is the operator `=`: case ignored, no wildcard, a
  text is not a number, an empty cell equals 0, "" and FALSE [C; LO matches 1
  with "1"]. Numbers are compared as doubles, without the operator's rule near
  0, which holds for a formula's outermost operation alone [C]. An error in
  the expression is the result; so is one in a value reached before a match
  [C; LO goes on to the next value].
- How the two take only their branch: each gets a task of its own in the
  evaluator, as `IF` has. `IFS` evaluates condition 1; the task pushes either
  its value or condition 2. `SWITCH` evaluates the expression, holds it in the
  task, and evaluates value 1, and so on. What follows a match is never
  reached, so an error or a refusal there does not count.
- `IFNA`. `IFERROR`'s task with one more field: it catches `#N/A` alone [M].
  Any other error is the result. An empty cell follows `IFERROR`'s rule: 0 as
  the formula's value, "" in `&`. The page says "an empty string"; Excel's
  own result for `IFERROR` was read in `specs/0066` ruling J 6.
- `XOR`. `AND`'s reader; TRUE when the logicals that are TRUE are odd in
  number [M]. No logical read is `#VALUE!` [M].

### Text

- `CONCAT`. The texts of the arguments, an area row by row [M], each value as
  `&` writes it; an empty cell adds nothing. An error met is the result. Past
  32767 UTF-16 units the result is `#VALUE!` [M], given when the limit is
  passed, so an error after that point is not seen [C]. `CONCATENATE` cuts
  there instead, and stays as it is.
- `TEXTJOIN`. As `CONCAT`, with the delimiter between the items. An area of
  delimiters is used in turn, row by row, and starts again at its end ([M],
  by example 3). A delimiter is spent only on an item that is joined [C; LO
  the same]. `ignore_empty` TRUE skips empty cells and empty texts; written
  empty it is FALSE [C; LO the same]. With FALSE, the empty cells of an area
  past those in use still add delimiters: they are counted by arithmetic, not
  walked, so a whole column ends at the limit, in `#VALUE!`, at no cost. An
  error in a delimiter that is not reached is not seen [C].
- `NUMBERVALUE`. The argument is taken as text first. In order:
  1. Spaces (U+0020) are removed, inside too [M]. An empty text is 0 [M].
  2. Trailing `%` signs are counted, and each divides by 100 [M].
  3. A second decimal separator, or a group separator after it, is `#VALUE!`
     [M]. A group separator before it is removed [M].
  4. The rest must be a number as criteria read one: a sign, digits, an
     exponent. A currency sign, parentheses, a date, a time, a `%` elsewhere,
     a text with no digit, and a group separator in an exponent are
     `#VALUE!` [C].

  Only the first character of a separator counts [M]. With none given they
  are `.` and `,`: the page says the current locale's, and `emend-calc` reads
  every text as en-US. An empty separator is `#VALUE!` [C], as are two given
  alike [C]. A decimal separator `,` given alone leaves no group separator
  [C]. A number is written as `&` writes it and then read, so
  `NUMBERVALUE(2.5,",",".")` is 25 [C; LO 2.5]. A boolean is `#VALUE!` [C].
- `UNICHAR`. The character of the code point.

  | Number | Result |
  |---|---|
  | 0, below 0, above 1114111 | `#VALUE!` [M] |
  | 55296 to 57343, a surrogate | `#N/A` [M] |
  | 65534, 65535 | `#N/A` [C; "data types that are not valid"] |
  | any other | the character; a control character XML cannot carry is computed, and `recalculate` reports the cell as unwritable, as for `CHAR(5)` today |

- `UNICODE`. The code point of the first character, a pair counted whole. The
  empty text is `#VALUE!` [C; LO the same]. No text here can hold half a pair.

### By criteria

- `MAXIFS`, `MINIFS`. `SUMIFS`'s code with its maximum and minimum: numbers
  alone; the first error in a matched cell is the result; no number is 0 [M
  for no match]; areas of unequal shape are `#VALUE!` [M]; a criterion that is
  an empty cell is 0 [M].

### Lookup and information

- `XLOOKUP`, shapes. The lookup area is one row or one column. The return
  area has the same rows and columns, on any sheet. The result is that one
  cell, given as a reference, so an empty one is 0 (or "" in `&`), and the
  page's example 6, `SUM(XLOOKUP(...):XLOOKUP(...))`, computes. Refused under
  the new class `lookup_shape`, before the search: a lookup value of more
  than one cell, a lookup area of rows and columns, a return area of another
  shape. LO gives `#VALUE!` for unequal lengths and for a column against a
  row. See ASK 1.
- `XMATCH`. The position, from 1. The same shapes of the lookup value and
  area, and the same modes.
- Match modes, for both:

  | Mode | Finds |
  |---|---|
  | 0, the default | the first value equal, case ignored, no wildcard [M] |
  | -1 | an equal value, else the largest below [M] |
  | 1 | an equal value, else the smallest above [M] |
  | 2 | a text by `*`, `?` and `~` [M]; a value that is not a text, as mode 0 |

  Only values of the lookup value's kind are compared, as in `MATCH` [C]. An
  error cell matches nothing. Of several equally near, the first in the
  search's direction [C; LO the same].
- An empty lookup value, omitted or an empty cell, finds the first empty cell
  ([M] for omitted; [C] for a cell, where LO gives `#N/A`). The cells past
  those in use count, so a whole column finds the first one after its data.
- Search modes: 1, the default, first to last; -1 last to first; 2 and -2
  binary, ascending and descending [M]. The binary ones use `MATCH`'s search
  as it is: type 1 for 2, type -1 for -2. Its result is taken when equal;
  else mode -1 or 1 takes it or its neighbour on the side asked for, and mode
  0 is `#N/A`. Of equal values it finds the last [C; LO the first].
- An unsorted area under 2 or -2 gives whatever those steps reach. The page
  says "invalid results will be returned", so no rule can be right (ASK 3).
- Any other mode is `#VALUE!` [C], as is 2 with a binary search [C; LO the
  same]. An optional argument written empty is taken as not given [C].
- `if_not_found` is evaluated with the other arguments and used only when
  nothing is found: its error then is the result, and otherwise is not seen.
  With none, `#N/A` [M]. An error in another argument is the result.
- `ISFORMULA`. TRUE when the cell holds a formula, whatever its value [M]. An
  area gives one cell by implicit intersection. A value that is no reference
  is `#VALUE!` [M; LO FALSE]; an error is itself [C].

## 3. ISFORMULA: where the evaluator learns it

- A new method of `Cells`, beside `holds_subtotal`:
  `fn holds_formula(&mut self, cell: &Cell) -> Option<bool>`, with the default
  `None`, not known. A caller that does not give it gets the refusal
  `cell_refused`, never a guess. The default keeps the trait's other
  implementers compiling.
- `recalculate` gives it from the formula cells after the edits: a formula
  replaced by a value is none, a value replaced by a formula is one. A cell
  that an array formula or a data table fills holds one [C]. A cell of
  another workbook, or of a sheet not there, is not known.
- The graph keeps the argument's edge, though no value is read. An edit that
  replaces a formula by a value must feed the cells that test it, and the
  edge is what feeds them. Two consequences:
  - `ISFORMULA` of its own cell is on a cycle in the graph, but the run
    finds a cycle by what is read, so it computes TRUE.
  - A cell that tests a kept or refused cell the edits feed is stale, though
    its value could be known. This is safe, and a stated limit.
- `calc-survey`'s callers are not changed and take the default. No corpus
  formula calls `ISFORMULA`, and P4's proof runs through `recalculate`.

## 4. What changes, and its readers (ruling D 6)

| Changed | Its readers | After |
|---|---|---|
| `FUNCTIONS`, `find` | `eval::call`; `eval::reference_or_literal`, two places; `functions::known`; `graph`'s walk and `function_name` | `find` as it is, 14 names more. In `graph` the 14 are plain functions. `reference_or_literal` still admits `INDEX`, `OFFSET` and `INDIRECT` alone |
| the same, in the tools | `calc-survey`: `main.rs` 1204; `compare/whole.rs` 269 and 293 | eight more lines a function in the `--whole` output; a cell calling one of the 14 is evaluated there, no longer `other_function` |
| `NEWER` | `eval::call`, `known`, tests | 17 names |
| `known` | `recalc::classify` | the same answer for all 31 |
| `fits` | `eval::call` | `IFS` even; `MAXIFS`, `MINIFS` odd |
| `call`'s array places | itself | `XLOOKUP`'s second and third arguments, `XMATCH`'s second |
| `IFERROR`'s task | `call`, `evaluate_item` | a field: any error, or `#N/A` alone |
| `functions::and` | `functions::apply`, for `AND` and `OR` | a third way to join; the two unchanged |
| `criteria::apply` | `functions::apply` | two more functions; the six unchanged |
| `Cells` | implemented by `recalc::Evaluated`, `recalc::book::Caller`, `aggregate::SkipSubtotals`, `graph::At`, `calc-survey`'s three, the tests' | the first three give the new method; the others take the default |
| `Class::ALL` | `calc-survey`: `compare.rs` 195, `compare/whole.rs` 254, `proof.rs` 33; tests | 23 to 24 |

`lookup::search` is called and not changed.

The corpus comparison: the `--whole` output gains 14 times 8 lines, each 0 or
`unproven`, and 6 for the class `lookup_shape`, beside the 6 of
`not_yet_computed`. The driver takes away exactly these, checks each is 0 or
`unproven`, and compares the rest with Milestone 12's bytes. It proves the
141 unchanged in the evaluator and the graph, and says nothing of
`recalculate` (ruling F 4).

## 5. Which test proves which rule (ruling F 4)

A test of the evaluator, on both targets: every rule of section 2, each
argument rule and each error; that `IFS`, `SWITCH` and `IFNA` do not reach a
refused call after their branch; and `ISFORMULA` over a caller that gives
TRUE, FALSE and nothing.

A test of `recalculate`:

- each of the 14 in its stored form computed and written, and its bare form
  kept as `other_function`;
- one of the 17 in a branch that `IFS`, `SWITCH` and `IFNA` do not take:
  written, no recalculation asked; `_xlfn.SUM` there: kept, and asked;
- `ISFORMULA`: a formula edited to a value, a value edited to a formula, its
  own cell, a cell on another sheet, a cell an array formula fills, and one
  that is kept;
- `XLOOKUP` of a cell computed in the same run; two joined by the range
  operator, fed by an edit between them;
- `UNICHAR(5)` reported as unwritable;
- ruling G 2: a formula reading a defined name whose text is `_xlfn.SUM(1)`,
  refused as `function` where reached and written where not. The comment of
  17a38df's test is corrected in the same commit.

## 6. For P4

- `NUMBERVALUE`'s cases must name both separators. With one argument LO gave
  `#VALUE!` even for "3.5%", the page's own example.
- Where section 2's choice differs from LO, P4 will count a difference and
  record it for part 4. Known now: `IFS` and `SWITCH` with a value written
  empty; `SWITCH` of 1 and "1", of an empty cell and 0, and past an error;
  `IFNA(,5)`; `XOR("TRUE")`; `CONCAT` and `TEXTJOIN` past the limit; a boolean
  in `CONCAT`, `TEXTJOIN`, `NUMBERVALUE` and `UNICODE`; `NUMBERVALUE` of
  numbers, of "%", of an empty text and with an empty group separator;
  `UNICHAR` of 0, of a surrogate and of 65534; `MINIFS` over a boolean;
  `XLOOKUP` of a number text, of an empty cell and of an error, its modes out
  of range, and binary over equal values; `ISFORMULA` of a value or an error.

## 7. ASKs

1. `XLOOKUP`'s shapes. The spec says "a return area one row or one column
   wide beside a lookup area of the other shape". Read by the letter, that
   pairs a column with a row, which LO refuses with `#VALUE!`. I propose the
   same shape for both, as in the page's examples. Areas of unequal length
   are refused too, not `#VALUE!`, since the page does not say. Accepted?
2. The new class `lookup_shape`. The classes are then 24 in P2 and 23 after
   P3, where the acceptance recorded for P3 is 22. Accepted?
3. The binary search modes over an unsorted area: `MATCH`'s steps, with no
   check. The alternative is to read the whole line and refuse when it is not
   sorted. That never writes a value Excel may not give, but it refuses where
   `MATCH` computes. I propose `MATCH`'s steps, for one rule in the crate.
4. `ISFORMULA`: the new method with `None` as its default, refused as
   `cell_refused`, and the graph's edge kept with its stated limit. Accepted?
5. `CONCAT` and `TEXTJOIN` over an expression on areas,
   `CONCAT(A1:A3&"x")`. I propose `SUM`'s rule: the area inside gives one cell
   by implicit intersection. Refusing it as `array_argument`, as for
   `SUMPRODUCT`, would also refuse `CONCAT(A1&"x",B1)`. What Excel does with
   one stored as a plain formula goes to part 4. Accepted?
6. `if_not_found` evaluated whether or not it is needed: a refused call in it
   refuses the formula even when a match is found. Making it lazy needs a
   third task in the evaluator, and the spec asks that of `IFS` and `SWITCH`
   alone. I propose to leave it. Accepted?
