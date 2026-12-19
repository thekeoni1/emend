# specs/0070 P3 design note: the reference run and the size

Implementing session, 2026-12-18. At HEAD 8cc4e9a, the doc commit of
rulings G and H (local). No P3 code, no cases file and no tool change
written.

Authority:
- specs/0070 at 8cc4e9a (sha256 a3975bb5...): its "The reference run
  and the size (P3)" section and ruling H 2 to H 4;
- specs/0069 P4 as it ran (records/logs/m12p2-p4) and its rulings I to
  M.

Paths are repo-relative. <phase> is <build>/m12p3-p3.

## 1. The carried code change (ruling H 2): emend-calc

In database.rs, the criteria reader (`conditions`):
- It reads every row of the criteria area's rows in use, in order.
- A refusal met in a row is kept, not raised: a computed criterion (the
  header lookup), or a condition that `database_condition` refuses
  (date_text_not_read, today_not_given).
- After the last row: if any row has no condition, every record passes.
  Otherwise the first refusal kept, by row and then by column, is
  raised. Otherwise the rows are the conditions.
- An area past its rows in use keeps its early answer (every record
  passes), unchanged.

So no order of rows changes the answer.

A refusal met while a record is read (`matches` over a record's cell,
such as a text cell that may be a date) is not a criteria refusal. When
every record passes, no cell is read for a condition, so none arises.
This is as at 14ab172.

The module doc's paragraph on the criteria states the rule, marked
`[C]` (ruling H 2). One test, on the tests' grid:
- a header that is no field over a condition, then an empty row: 6 by
  `DCOUNT` with no field;
- the same two rows in the other order: 6;
- the same header and condition with no empty row: refused
  computed_criterion;
- the same over an area past its rows in use: 6.

Ruling H 2 works the two orders on this grid: at 14ab172 one order is
refused.

## 2. The cases file and its counts (H 4, first point)

The file is `tools/calc-survey/cases/0070.txt`, in 0069.txt's form:
- ASCII; five tab-separated fields;
- the tags in a `# tags:` header;
- the two controls first;
- every text, name and number made up for it;
- nothing from a corpus workbook.

A third test of the cases module reads it, as 0069's test does:
- it parses and the ids are unique;
- each of the 13 has six cases or more;
- every function field is one of the 13 or `control`;
- each header tag has a case;
- no tag names a cause (`LO-`) in its first form.

The counts I plan (six at least each; the file is written after the
word):

| Function | Cases | Function | Cases |
|---|---|---|---|
| PV | 8 | DSUM | 12 |
| FV | 8 | DAVERAGE | 8 |
| NPV | 10 | DCOUNT | 14 |
| IRR | 16 | DMAX | 7 |
| RATE | 16 | DMIN | 7 |
| NPER | 9 | | |
| IPMT | 8 | | |
| PPMT | 8 | | |

That is 83 financial and 48 database, 131 in all, and with the two
controls 133 case lines.

Beyond the tagged cases of section 3, each function's cases cover:
- each argument as a number, a boolean, an empty cell, a numeric text,
  another text and an error, by reference and written;
- the rate 0;
- both types;
- the order of two arguments' errors;
- the two identities of the P1 tests: `PPMT` plus `IPMT` equals `PMT`,
  and `NPV` at the `IRR` is 0 (the latter as a formula of both, under
  IRR).

## 3. A tagged case for each named choice (H 4, second point)

One tag a case; at least one case a tag. Each tag names the ruling
that accepted or made the choice.

### Financial (ruling A and its marks [C] in financial.rs's doc)

- `A2-rate-below-1`: a rate of -1 and of -2 in PV, FV, NPER, IPMT and
  PPMT, #NUM!. One case a function, as A 2 asks.
- `A2-nper-div0`: NPER(0,0,100), #DIV/0!.
- `A2-nper-negative`: NPER whose result is negative, given as it is.
- `A2-per-fraction`: IPMT and PPMT with per 1.5.
- `A2-ipmt-type1`: IPMT type 1 at per 1 (0) and at per 2.
- `A2-nper-zero`: PV and FV with nper 0, and with nper -2 and 2.5.
- `A3-npv-area-error`: NPV over an area holding an error, the error
  returned.
- `A3-npv-text`: NPV with a written text that is no number, #VALUE!.
- `A3-npv-rate-1`: NPV at a rate of -1, #DIV/0!.
- `A3-npv-none`: NPV whose area holds no number, 0.
- `A3-irr-error`: IRR over an area holding an error.
- `A5-not-settled`: refused iteration_not_settled:
  - IRR of -100, 300, -300 (no root);
  - RATE(3,-100,1000) (no positive root).
- `A6-guess-empty`: IRR($1:$3,) and RATE(..., ) with the guess written
  empty (read as 0).
- `A6-guess-below-1`: a guess of -1 and of -1.5, #NUM!.
- `A6-rate-nper`: RATE with nper 0 and with nper -3, #NUM!.
- `A7-other-root`: IRR of -100, 230, -132 (roots 0.1 and 0.2) from the
  guesses 0.05, 0.15 and 0.3, and RATE with two roots (from the P1
  tests) from two guesses.
- `B3-half-way`: a case whose first Newton step goes below -1 and that
  settles by the half-way step (from the P1 tests).
- `C3-false-root`: RATE(48,-200,8000,0,0,-0.9999999), refused at a
  rate where the function is not near 0.
- `D3-long-flow`: IRR over -100 then 240 of 1, and RATE(240,1,-100),
  from the default guess (refused) and from 0.01 (settled). Also the
  same at 120 periods, -100 then 120 of 1 and RATE(120,1,-100), from
  both guesses.
- `E5-irr-text`: IRR($1:$3) of numbers where the array place is given
  the written text "x" and TRUE: `IRR("x")` and `IRR(TRUE)`, #NUM!
  (ruling E 5).

### Database (ruling F 3 to F 7 and the P2 note's section 12; G 5)

- `F4-bare-prefix`: a bare text condition matching as a prefix ("Ap"
  over Apple and Apricot).
- `F4-eq-exact`: "=Ap" matching nothing, "=apple" matching Apple.
- `F5-header-alone`: a criteria area of the header row alone, and of
  one cell, #VALUE!.
- `F6-dcount-error`: DCOUNT with a field over records holding an error,
  skipped.
- `F3-computed`: a criteria header that is no field over a condition,
  and an empty header over one, refused computed_criterion. Also the
  same header with nothing under it, which takes no part (a value).
- `F7-fraction`: the field 3.9.
- `F7-number-text`: the field "3" naming a header 3, and "2" naming
  none.
- `F7-logical-field`: the field TRUE, #VALUE!; DSUM with the field left
  out, #VALUE!.
- `F7-header-kinds`: a header TRUE found by "true", an error header
  found by nothing, the first of two equal headers.
- `F7-max-none`: DMAX and DMIN with no number taken, 0.
- `F7-written-value`: a written value in the database place and in the
  criteria place, #VALUE!.
- `F7-past-extent`: DCOUNT with no field over a database area that runs
  past the sheet's rows in use, an empty record passing.
- `G5-empty-text`: the empty text as a condition.
- `G5-headers`: a logical header and a number header, named in a
  criteria header.
- `G5-whole-column`: DCOUNT with no field over whole columns, its
  criteria passing an empty record.
- `H2-row-order`: ruling H 2's two orders, the area past its rows in
  use, and the refused case with no empty row (section 1).

### Choices that cannot be planted

One stays with its unit test, named as a limit in the record, as
specs/0069's three were: G 4 (b), a defined name in an array place.
The generated workbook defines no name.

## 4. The several-row form for the cases tool (H 4, third point; the P2 note's section 11)

The P2 note's section 11 proposed several `;` in the inputs, each a
further row at r + 10000, r + 10001 and so on. Read again, it does not
work: case n's second row would be case n + 1's first further row.

A database also needs rows that nothing else writes, and `G5-whole-column`
needs whole columns that hold nothing but its table. Proposed instead,
in the cases module alone:

- **A block.** The inputs field may end with `^` and a block: rows
  separated by `;`, each row up to nine cells separated by `|`, cells
  read as inputs are. At most 300 rows, so a flow of 241 values fits.
  The part before `^` is the field as it is now (`-` for none, one `;`
  for the second row).
- **Its place.** The k-th case with a block, in file order, has columns
  27 + 10(k - 1) to 35 + 10(k - 1) (from AA), row 1 down. No case's
  row inputs reach column 27 (C to K), so a block's columns hold
  nothing else, and a whole column of a block is that block alone. At
  most 1600 blocks.
- **Markers in the formula:**
  - `#a:b.h` names block columns a to b, rows 1 to h (an area, such as
    `AA1:AD7`);
  - `#a.r` names the block's cell at column a, row r;
  - `#a:b` names whole columns (`AA:AD`).

  A database and its criteria are two areas of one block, the criteria
  at columns after the database's and a gap column. `#` followed by a
  digit names a block; an error literal is `#` followed by a letter.
- **Compatibility.**
  - The block is read from the inputs field alone. No inputs field of
    0068.txt or 0069.txt holds `^`; the two `^` of 0068.txt are the
    power operator in two formulas, int-8 and trunc-11. Neither file
    holds `#` followed by a digit. So both read as before. A quoted
    input text may not hold `^`, as it may not hold `|` or `;` now. A
    test states it: the same cases, formulas and inputs as now.
  - The file's test checks that no marker sits inside a text literal, as
    ruling J 2 carries for `$` and `@`.
  - --cases-write writes the blocks; --cases-plant and --cases-compare
    do not change.

A criteria area past the sheet's rows in use: the sheet's rows in use
run to the last case's row or the tallest block (241), so
`F7-past-extent` and the area case of `H2-row-order` name 1000 rows.

The alternative, if planning prefers no tool change: the database cases
read one-row tables alone (a header row over one record, at r and r +
10000 with a gap of 9999 empty rows between), which plants no criteria
area of two rows and no whole column. I do not recommend it: most of
ruling F's choices could not be planted.

## 5. An iterated value's last digits under the comparison of 15 digits (H 4, fourth point)

The comparison (`harness::agreement_lo`) takes:
- the same double;
- the same 15 significant digits;
- the copy's number equal to the double's 15 digits by LibreOffice's
  two-step rounding.

emend-calc's IRR and RATE settle at a change of 1e-7. They then take up
to three more steps while each change is smaller and not 0 (ruling A
4), so the rate is the root to within a few units in the last place of
a double.

LibreOffice's method is not read here, and its stop is not known to
this session. If its last step is about 1e-7, then by Newton's
quadratic convergence its value lies within about the square of that
step, times the function's curvature over its slope, of the root. That
is near 1e-14 for these flows, and the 14th or 15th digit may then
differ.

So:
- Each IRR and RATE case with a value is compared as it is. The spec's
  rule stands.
- Of the value cases, five IRR and five RATE also have a twin
  `ROUND(<formula>,12)` under the same function, untagged.
- If a direct case differs and its twin agrees, the difference is in
  the last digits. The stop report lists it for planning to tag by
  cause after the run (ruling J 4's order).
- If the twin differs too, it is a difference of value: a finding.
- No case is rounded in place of being compared.

## 6. LibreOffice causes I expect

These are listed, not tagged, as ruling J 4 has it. A cause is tagged
only after a run has shown the difference and planning has ruled.
Each would be a reading of the two values.

- `F4-bare-prefix`: LibreOffice's option "search criteria = and <> must
  apply to whole cells" is on by default. If it holds in the copy, the
  bare text matches whole cells there and these cases differ. The
  choice tag covers them.
- `A2-rate-below-1`: LibreOffice may compute PV and FV at a rate below
  -1 (the formulas are finite there). The choice tag covers them.
- The refusals (`A5-not-settled`, `C3-false-root`, `D3-long-flow`'s
  default-guess cases, `F3-computed`, `H2-row-order`'s refused case):
  LibreOffice gives a value or an error. Each is listed with the copy's
  value.
- `F5-header-alone`, `G5-whole-column`, `F7-past-extent`: LibreOffice's
  rule is not known. The choice tag covers them.
- The last digits of section 5.

## 7. A case emend refuses

As 0069's: emend-calc's side keeps the cell and --cases-compare prints
a `refused` line. A refused case with a tag is listed; one with no tag
is a FINDING.

The refusals the file holds, each tagged:
- iteration_not_settled (A5-not-settled, C3-false-root, D3-long-flow);
- computed_criterion (F3-computed, H2-row-order);
- date_text_not_read (H2-row-order, a date text in a criteria row).

## 8. The size (H 4, fifth point)

As specs/0068 ruling I 3 and specs/0069 P4 ran it
(records/logs/m12p2-p4/m12p2-p4-run.sh, calc_size). The four consumers
of records/logs/m11p6-p4/m11p6-p4-run.sh are written into
<run>/consumers with the repository's `[profile.size]`, and each is
built with:

    (cd <run>/consumers && CARGO_TARGET_DIR=<size-root>/consumers-<key> \
      cargo build --offline --bin <bin> --features <feat> \
      --profile size --target i686-unknown-linux-musl)
    size -A <run>/size/<key>

<key> <bin> <feat> is one of:
- c-lexer lexer refs
- c-eval eval calc
- c-edit edit refs
- c-recalc recalc calc

The section bytes of the stripped binaries give:
- without `recalculate`: c-eval - c-lexer;
- with it: c-recalc - c-edit.

Each is set beside part 2's 312200 and 460964 at 95f27a9, with the
change. The checks as there:
- each build exits 0 with no warning;
- every consumer package is at the repository's locked version;
- the eval consumer gives `7 3x` for `1+2&"x"`;
- the recalc consumer runs.

The core's budget is read as before and must stay 456344.

## 9. The counts over the 39

P3 changes emend-calc (section 1) and calc-survey's cases module. No
workbook calls one of the 13 (P1 and P2 runs: 0 workbook lines), so the
fresh --whole output must equal P2's logged one byte for byte (sha256
02ff07cf..., records/logs/m12p3-p2/run.log 1837) and the record's rows
(1640 1633 3 2 2 0 | 263528 263043 175 277 3 30). Any changed line is
printed with its counts and is a FINDING.

## 10. Commits and the driver

The commits after the word:
1. emend-calc: ruling H 2's change, its doc paragraph and its test.
2. calc-survey: the cases file 0070.txt, the block form of section 4
   and the module's tests.

Planning may want them as one commit; H 3 says "P3's code commit"
carries the tagged cases. I propose two, so the emend-calc change is
read alone. A fix a run finds is its own commit, named.

The driver is made from specs/0069 P4's
(records/logs/m12p2-p4/m12p2-p4-run.sh). It covers:
- the chain from e17b4d4;
- the gate;
- the tests on both targets: emend-calc 343 by plan (one more test), and
  calc-survey 130 plus the new tests;
- the budget;
- the counts over the 39 against P2's logged output;
- the generation, LibreOffice's one run by the same route, the controls
  and the table by function;
- the differences and refusals split tagged and untagged;
- the tagged cases that agree, by tag;
- the size.

ONE dry run, then the stop report: the table by function, agree, differ
and refused each split tagged and untagged, the two sizes, the budget
and the tests.

Constraints kept: no corpus content, ASCII, no `unsafe`, the core
untouched, no new dependency. No code, cases file or run before
planning's word.
