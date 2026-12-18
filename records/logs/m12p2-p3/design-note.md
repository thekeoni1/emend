# specs/0069 P3 design note: the six lookup functions

The phase is `specs/0069-calc-functions-fourth-set.md`, "Lookup (P3)", and
planning's ruling F 7. It covers `HLOOKUP`, `LOOKUP`, `COLUMNS`, `ADDRESS`,
`HYPERLINK` and `INDIRECT`. Line numbers are at 9f8e11a, P3's carry; paths
are under `crates/emend-calc/src` unless named otherwise.

Marks:
- [D] Microsoft documents the rule.
- [C] a named choice, given a tagged case in P4.

No function code is written before planning's word.

## Argument limits and registration

| Function | Limits | `Function` variant |
|---|---|---|
| HLOOKUP | 3-4 | `HLookup` |
| LOOKUP | 2-3 | `Lookup` |
| COLUMNS | 1-1 | `Columns` |
| ADDRESS | 2-5 | `Address` |
| HYPERLINK | 1-2 | `Hyperlink` |
| INDIRECT | 1-2 | `Indirect` |

- Each is appended to `FUNCTIONS` in `eval/functions.rs`, taking the count
  from 122 to 128.
- All six dispatch to `eval/lookup.rs`'s `apply`, except `INDIRECT`: it
  needs the evaluator's machinery and lives in `eval.rs` (see `INDIRECT`
  below).
- `lookup.rs`'s module doc gains each rule and each named choice. Its
  first line says "seven" and becomes "thirteen".

### The array places

The array places are in `eval.rs` 1074-1085, `as_array`, and they follow
specs/0063 rulings I 1 and K 2. The new entries:
- `HLOOKUP`'s second argument (`i == 1`), as `VLOOKUP`'s;
- `LOOKUP`'s second and third (`i >= 1`), as `MATCH`'s second;
- `COLUMNS`'s first, as `ROWS`'s.

The doc of `Class::ArrayArgument` (`eval.rs` 332-341) lists the places and
gains these. An argument there that would need array arithmetic is
refused as `array_argument`, as today.

## HLOOKUP: the code shared with VLOOKUP

`vlookup` (`lookup.rs` 386-429) becomes `table_lookup(args, at, cells,
across)`. `VLOOKUP` calls it with `across = false`, `HLOOKUP` with `true`.
The only differences:
- the line searched is `line_of(&area, from, !across, cells)`: the first
  row when `across`;
- the index (the third argument) is checked against `area.rows()` when
  `across`, else `area.columns()`;
- the value read is `area.value(index, found)` when `across`, else
  `area.value(found, index)`.

Everything else is VLOOKUP's code as it stands:
- the argument reading;
- the matching (`search`, `Mode`);
- the errors: index below 1 is `#VALUE!` [D], past the table `#REF!` [D];
- the choices: an empty cell found gives 0, a written-empty fourth
  argument is `FALSE`, an empty lookup value is `#N/A`.

`VLOOKUP`'s tests do not change. HLOOKUP gets its own tests for each rule,
in both directions of match, plus the shared errors.

## LOOKUP: the two forms

The two forms are told apart by the count: three arguments is the vector
form, two the array form [D]. Matching is `search` with `Mode::AtMost`,
the binary search approximate `MATCH` uses [D]:
- the largest value not above the one looked up, of the same kind;
- no wildcards;
- a value below the first, or of no kind present, finds nothing and gives
  `#N/A` [D].

Shared rules:
- The lookup value is read as `VLOOKUP` reads it: an error is itself; an
  empty value is `#N/A` [C, as MATCH's choice].
- An empty cell found in the result gives 0 [C, as VLOOKUP's choice].
- A value written in place of a vector or array is an array of one
  (`as_area`, `lookup.rs` 134), as `MATCH` takes it.

### The vector form, LOOKUP(value, lookup_vector, result_vector)

- **Lookup vector shape:** one row or one column. Its positions are the
  positions in use (`line_of`, `extent_of`), as `MATCH`'s are. A lookup
  vector of more than one row and more than one column is `#N/A` [C, as
  MATCH's choice for such an array].
- **Result vectors of another direction or length:** the result vector is
  read along its own direction, whatever the lookup vector's is [D: "the
  same size", direction free]. The position found picks the cell at that
  place from its first cell.
- **A result vector shorter than the position:** [C] the cell at that
  place counted on past its end, along its direction, is read, as Excel
  reads it. The cell is taken with `Area::sub_area`, which gives `#REF!`
  past the sheet's edge.
  - A result vector of values (an array constant, not cells) that is too
    short is `#N/A`.
  - A result vector of more than one row and column takes its first
    column, or its first row when it is wider than tall [C].
  - The alternative, `#N/A` for any position past the end, is the simpler
    choice; I propose Excel's reading, tagged.

### The array form, LOOKUP(value, array)

- When the array has more columns than rows, the search is along its
  first row and the result is from its last row; otherwise (as tall or
  taller) along its first column, with the result from its last column
  [D].
- The shape is the area's own size (`rows()`, `columns()`), not the
  positions in use. The search runs over the positions in use of the line
  searched.
- A square array searches its first column [D, "as tall or taller"].

## COLUMNS

`COLUMNS` is `ROWS` across columns. The `Function::Rows` arm (`lookup.rs`
111-116) takes both:
- `area.columns()` for `COLUMNS`;
- a value that is not an area gives 1;
- an error is itself;
- a missing argument is `#VALUE!`.

`ROWS`'s tests do not change.

The graph (`graph.rs` 641) gives no edge for `ROWS`'s argument, since it
reads no value. `COLUMNS` joins that list, and `graph.rs`'s doc (lines
20-23) names it.

## ADDRESS(row, column, abs_num, a1, sheet_text)

Reading the arguments:
- The numbers are read as arithmetic reads them and truncated [C, as
  INDEX's].
- `abs_num` missing or written empty is 1 [D].
- `a1` is read as a logical; missing is TRUE [D].
- The first error, in argument order, is the result.

The kinds of reference [D]:

| abs_num | A1 style | R1C1 style |
|---|---|---|
| 1 | `$C$2` | `R2C3` |
| 2 | `C$2` | `R2C[3]` |
| 3 | `$C2` | `R[2]C3` |
| 4 | `C2` | `R[2]C[3]` |

- R1C1 writes the row and column numbers given, bracketed when relative,
  as Excel's documented example `ADDRESS(2,3,1,FALSE)` = `R2C3` does.
- `abs_num` outside 1 to 4 is `#VALUE!` [D].

Out of range [D]:
- a row below 1 or above 1048576 is `#VALUE!`;
- a column below 1 or above 16384 is `#VALUE!`.

The column letters are `emend::CellRef::a1`'s (`crates/emend/src/cells.rs`
428), through the public API.

### The sheet name

The sheet name is quoted as emend's reference repairer writes a qualifier:
`refs/repair.rs` `qualifier_text` and `bare` (`crates/emend/src/refs/
repair.rs` 333-360). Those are private and the core is untouched, so
`emend-calc` writes the same rule itself in `lookup.rs`, using emend's
public lexer (`emend::refs::spans`) for its last step.

The rule: the name is bare when
- it is non-empty, its first character is not numeric, and every
  character is `_` or alphanumeric;
- it does not read as an A1 or an R1C1 reference;
- it is not `TRUE` or `FALSE`, ASCII case ignored;
- `name!A1` lexes as one unquoted qualifier of one sheet.

Otherwise the name is between apostrophes, each apostrophe in it doubled.

emend has a second rule, `package.rs` 3767-3784 `sheet_in_formula`, for
print titles. It leaves a name with `.` bare. I propose the repairer's,
since its writer is the one that writes references in formulas. A name
with `.` is therefore quoted [C].

Other cases:
- **A non-text sheet value:** a number or boolean takes its text as `&`
  reads it [C].
- **An empty text:** gives `!` and the reference (`!$A$1`) [C].
- **A text starting `[`:** the workbook part up to its `]` is kept as
  written. When the name after it needs quoting, the whole text is
  quoted. So `[Book1]Sheet1` gives `[Book1]Sheet1!R2C3`, as Microsoft's
  example does [D], and `[Book1]My Sheet` gives `'[Book1]My Sheet'!$A$1`
  [C].

The result is a text. ADDRESS reads no cell and gives no reference.

## HYPERLINK(link, friendly_name)

Each argument is read as one value (`scalar`); an area is reduced as any
one-value place reduces it. No link is followed, and no part of the
package (relationships, hyperlinks) is touched: the recalculation writes
the cell's value alone, as for any formula.

- **One argument:** the link's value as it is. A text stays a text, a
  number a number [D: the cell shows the link text].
- **Two arguments:** the friendly name's value as it is [D]. A
  written-empty second argument gives 0, as an empty value in a formula
  gives [C].
- An error in either argument is itself: the first in order is the
  result [C].

## INDIRECT(ref_text, a1)

### Forms read, and by which code

The text is read by `parser::parse` (`parser.rs` 360), which lexes with
`emend::refs::spans`. No other reading is done [the spec]. It is
accepted when its expression is a reference form, checked by a new
`reference_form(expr)` in `eval.rs`:
- a reference (`Expr::Reference`) of any `Form`: a cell `B2`, an area
  `B2:D4`, whole columns `B:D`, whole rows `2:4`, each with or without
  `$`, with or without a sheet qualifier, quoted or not;
- a defined name (`Expr::Name`), with or without a sheet qualifier;
- those joined by the range operator (`Expr::Chain` of `Binary::Range`
  steps), or in parentheses.

Anything else is `#REF!` [D: "not a valid reference"]:
- a text the parser refuses;
- a number, a literal, a call, any other operator;
- an empty text;
- a text starting `=`.

An accepted text is evaluated by the evaluator's own machine. `evaluate`
(`eval.rs` 507) is split so that a new `evaluate_item(formula, cells) ->
Result<Item, Refusal>` runs the task loop and returns the last item.
`evaluate` becomes `evaluate_item` then `scalar`, and its behaviour does
not change. So:
- a reference gives `area_of`'s area (`eval.rs` 1237);
- a name is resolved by `Names::resolve`, with all of names.rs's rules:
  scope, the depth and reads limits, a relative reference read at the
  calling cell, a refused qualifier;
- the range operator between two references gives what it gives today;
- union and intersection are refused as `union_operator` and
  `intersection_operator`, as written ones are.

### Results and refusals

| Text read | Result |
|---|---|
| A reference with no sheet | the calling formula's sheet (`Cell.sheet` `None`), as a written one is [D] |
| A name whose text gives a value, not an area | `#REF!` [C] |
| A name the caller does not give | `#REF!` [D: invalid reference]; the evaluator alone would give `#NAME?` |
| Another workbook (`[1]Sheet1!A1`, `[Book.xlsx]Sheet1!A1`) | `#REF!` [C]. emend reads one file; Excel gives `#REF!` when that workbook is not open |
| A range of sheets (`Sheet1:Sheet3!A1`) | `#REF!` [C]; Excel's INDIRECT reads no 3-D reference |
| A deleted sheet (`#REF!A1`) | `#REF!`, as today |
| A sheet the workbook does not hold | a written reference's path: the caller gives no value, the cell is refused (`cell_refused`). Excel gives `#REF!` [C]. `Cells` has no "does this sheet exist" call; adding one widens the public trait, and I do not propose it |

The second argument, `a1`, is read as a logical:
- missing or TRUE: the A1 style;
- an error is itself;
- FALSE (the R1C1 style) is refused under a new class,
  `reference_style_not_read`, appended last to `Class::ALL` (18 to 19)
  [C].
  - The spec allows `#REF!` or a counted refusal. Excel reads R1C1 texts,
    so `#REF!` would be a wrong value where a refusal is honest.
  - The new class gives the survey's 6 lines, as P1's
    `code_page_not_read` did.

`ref_text` is read as one value:
- an error is itself;
- a text is read as above;
- a number or boolean takes its text and so is `#REF!` [C];
- an empty value is `#REF!`.

### No INDIRECT inside INDIRECT's reading

Before evaluating the text, every name it reaches, at any depth, is
checked: it must not call `INDIRECT`. The texts are already parsed in the
nested `Names`, and each is looked at once. If one does, the call is
refused as `name` [C]. This bounds the nesting to one level, so a name
`X` whose text is `INDIRECT("X")` cannot recurse.

A name whose text calls another function (`OFFSET`, `INDEX`) is read.
`INDIRECT` called directly in a formula's text, or in a name the formula
reads, is evaluated in the outer formula as any call; only the reading of
its own text is limited.

### As a value and inside another call

`INDIRECT` gives `Item::Area`, as `OFFSET` does.
- **As a formula's value or in a one-value place:** `scalar` reduces it as
  any reference: one cell is its value; more cells use implicit
  intersection with the calling cell, or `#VALUE!`, as today.
- **Inside a call that reads areas** (`SUM(INDIRECT("A1:A3"))`,
  `ROWS(...)`, `INDEX(INDIRECT(...),2)`): the area.
- **In an array place:** `reference_or_literal` (`eval.rs` 1172-1219)
  admits a call of `INDEX` or `OFFSET` whose first argument is a
  reference form. It also admits a call of `INDIRECT` [C], since INDIRECT
  always gives a reference or an error. Without this,
  `INDEX(INDIRECT(...),2)` would be refused as `array_argument`.

## OFFSET's treatment: each place, and how INDIRECT joins it

1. **`recalc.rs` 243-251 `READS_OUTSIDE`:** `INDIRECT` leaves it (6 to 5)
   [the spec].
2. **`recalc.rs` 254 `RECALCULATED`:** `INDIRECT` joins `OFFSET`, `TODAY`
   and `NOW` (3 to 4) [the spec]. Its two readers need no code change:
   - `recalc.rs` 753 (a formula's own calls) makes such a formula fed by
     every edit;
   - `recalc.rs` 690 (`NameTexts::slot`, a name's text) does the same for
     a formula reading a name whose text calls it.
3. **`recalc.rs` 19-26, the module doc:** it names the lists and changes
   to match. `recalc.rs` 637, `NameTexts::feed_all`'s doc, names "OFFSET
   or TODAY". That has been stale since P2 (NOW). It becomes "a function of
   [`RECALCULATED`]" so it cannot fall behind the list again. P2's miss,
   fixed here.
4. **`graph.rs` 641:** `OFFSET`'s first argument gives no edge. INDIRECT's
   argument does: it is a text, and `INDIRECT(B1)` reads B1's value. So
   no code change: the cells the text names give no edge, as the cells
   OFFSET reaches give none. `graph.rs` 22-27, the doc, names INDIRECT
   beside OFFSET.
5. **`recalc.rs` 1040-1044, `Evaluated::value`:** a formula cell read
   before it is computed:
   - in the reader's component, it waits;
   - in another, it is refused (`refuse("order")`).

   This is how a cell OFFSET reaches is refused [the spec]. INDIRECT's
   reads go through the same `Cells::value`, so they join with no code
   change.
6. **`tools/calc-survey/src/compare/whole.rs` 510 and 877:** the
   survey's own copy of that rule, counted as `whole.order`. INDIRECT
   joins it the same way; the doc at 36-38 names INDIRECT beside OFFSET.
7. **A cycle through INDIRECT:** `A1 = INDIRECT("A1")+1` has no edge to
   itself, so the graph does not mark it. Evaluating it reads A1, pending
   in its own component: it waits on itself (`graph.rs` 307-314), is
   never done, and is left. `left` (`recalc.rs` 1003) refuses it as
   `cycle`. This is what happens to a cell that reads itself through
   OFFSET (`whole.rs` 46-47).

   A test states it, and a two-cell cycle through INDIRECT (A1 reads B1
   by INDIRECT, B1 reads A1 by an edge) is tested too.

The recalculation tests gain a formula fed through INDIRECT:
- `B1 = INDIRECT("A1")*2`, with A1 edited, is computed;
- INDIRECT reaching a fed formula of a later component is refused as
  `order`;
- the cycle cases above.

## Each place INDIRECT is named today, and what changes

| Place | What changes |
|---|---|
| `recalc.rs` 25 (module doc) and 244 (`READS_OUTSIDE`) | leaves the list; the doc changes (above) |
| `recalc/tests.rs` 375 and 382, `the_formulas_fed_by_every_edit` | E5 `INDIRECT("G2")` was kept as `other_function` and fed. It is now fed and computed, 10. The test changes: E5 is written, the kept map loses E5, `not_computed` goes 2 to 1 with a date and 3 to 2 without. Its comment changes |
| `tools/calc-survey/src/analyse.rs` 18 and `main.rs` 164 | stay: Excel's volatile list, a fact about Excel |
| `tools/ref-survey/src/functions.rs` 176 and `main.rs` 118, 128, 681 | stay: the standard's list and the survey's keys |
| `tools/excel-set/src/m11/items.rs` 1452 (R82a) and 1835 (R80a) | M11's Excel check set uses INDIRECT as its example of a kept formula. It is the record of 0.3.0's check and is not changed. Remade after P3, those two cells get values; its tests (`src/m11/tests.rs`) check the set's form, not those values, and the gate's test run shows it |
| `docs/calculation.md` 157-160 | names `NOW` and `INDIRECT` among the kept. Stale since P2 for NOW, and after P3 for INDIRECT. A document sentence, so part 4's change. I name it so it is not missed |
| `README.md` 340, `docs/reference-repair.md` 77, `docs/measurements.md` 284, `records/compare-ironcalc-2026-12-17-f7d5939.md` 75 | stay: reference repair does not repair INDIRECT; the comparisons describe their runs |

## The corpus

- **How many of the 39 call INDIRECT: none.**
  `records/logs/m10p1-p2/survey.txt`, the reference survey over the 39,
  gives `total calls.INDIRECT 0` and `total calls.ADDRESS 0`. Its function
  lines name none of HLOOKUP, LOOKUP, COLUMNS, ADDRESS, HYPERLINK or
  INDIRECT; `function.other` is 207 names outside the standard's list.
- `records/logs/m11p3-p1/survey.txt` has no `volatile.INDIRECT` line,
  only `volatile.TODAY`.

### The dry run's rule, as ruling D 5 has it for NOW

- The six's lines are taken out first.
- With INDIRECT moved, and the six now evaluated where a formula calling
  one was kept as `other_function`, a count may change only in a workbook
  that calls one of the six. That is shown by its line
  `<id> whole.fn.<F>.read` above 0 in the fresh output.
- Each changed line is printed: id or kind, key, before, after, and the
  function the workbook calls.
- A changed line elsewhere is a FINDING, and a total must be the sum of
  such changes.

I propose the six, not INDIRECT alone: a workbook calling HLOOKUP would
also change its counts. Planning may keep D 5's form (INDIRECT alone). By
the records both read no change. The new class adds 6 lines, each 0.

## The cost

- **INDIRECT:**
  - `refs::spans` and the parser read the text once each, so they are
    linear in its length.
  - Name resolution is bounded by `MAX_NAMES` (4096), `MAX_READS` (4096)
    and `MAX_DEPTH` (16), as for any formula.
  - The check against INDIRECT in names looks at each resolved name's
    parsed text once.
  - No text makes the reader walk more than its length plus the names it
    reaches, and the nesting is one level.
- **ADDRESS:** constant work, plus one lex of `name!A1` for the quoting:
  linear in the sheet name.
- **LOOKUP and HLOOKUP:** `search`'s binary search over the positions in
  use. LOOKUP's result reads one cell. No walk past the extent.
- **COLUMNS and HYPERLINK:** constant.

## Tests, on the host and i686-unknown-linux-musl

- Each rule and choice above, each error, and the argument limits at
  each side.
- 1E308 and -1E308 in each number argument:
  - HLOOKUP's index;
  - ADDRESS's row, column and abs_num;
  - INDIRECT and HYPERLINK have no number argument; LOOKUP has no number
    argument but its value, which is not a count.
- HLOOKUP against VLOOKUP on a transposed table.
- LOOKUP's two forms, each shape, a short result vector and the value
  below the first.
- ADDRESS's 8 kinds and the quoting cases, among them a name with a space,
  an apostrophe, `.`, one that reads as a cell, `TRUE`, and `[Book1]`.
- INDIRECT:
  - each accepted form;
  - each `#REF!` case;
  - the R1C1 refusal;
  - a name in INDIRECT and one calling INDIRECT;
  - as a value, in SUM, and in INDEX's array place.
- The recalculation tests named above.
- The function count test at 128 and `Class::ALL` at 19.
