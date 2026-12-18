# specs/0070 P2 design note: DAVERAGE, DSUM, DCOUNT, DMAX, DMIN

Written for planning's reading under ruling E 6 and the brief of
2026-12-18. No function code is written before the word.

Marks, as in P1's note:
- [D] Microsoft's documentation gives the rule. I give the page by
  name. I have not re-read the pages in this session, and no web
  read was made. Each [D] is what I hold the page to say, and
  planning may check it.
- [S] specs/0070's "Database (P2)" states the rule.
- [C] a named choice: stated by a test, given a tagged case in P3,
  and decided by part 4's Excel values.
- [R] the rule the 128 already follow (coercion, array places, an
  error argument returned).

## 1. Shape and placement

- **The module.** One new module, eval/database.rs, with its tests
  in eval/database/tests.rs. Dispatch is from functions.rs.
- **The functions.** FUNCTIONS has 141 entries after P2.
- **The argument counts.** Each of the five takes exactly 3
  arguments, (database, field, criteria) [D: each function's
  page]. DCOUNT's field may be written empty, as in
  DCOUNT(db,,crit) (section 3).
- **The database and the criteria.** Both are array places: as_array
  gives i == 0 and i == 2 for the five (section 6).
- **The criteria reader.** It reuses criteria.rs's Criterion, which
  is SUMIF's reader. It needs a crate-visible constructor and
  matcher, `Criterion::from_value` and `matches`; no rule in it
  changes. The one difference, the bare text, is a wrapper in
  database.rs (section 4.2).
- **No copy.** The database and the criteria are read cell by cell
  over the cells in use, as SUMIF does. Nothing is copied but the
  criteria, which are parsed once (section 8).

## 2. The database

- **The areas.** The database is an area. Its first row holds the
  field names, and each row below it is a record [D: the
  database-function pages, "Database functions (reference)"].
- **Records past the cells in use.** The records are rows 2 to the
  area's last row. The rows read are 2 to min(the area's rows, the
  rows in use), from extent_of, as SUMIF reads. A record past the
  extent is an empty row. It adds nothing to DSUM, DAVERAGE, DMAX,
  DMIN, or DCOUNT with a field: an empty cell is no number. For
  DCOUNT with no field see section 5.
- **A database of the header row alone** (one row): no record.
  DSUM 0, DCOUNT 0, DMAX 0, DMIN 0, DAVERAGE #DIV/0! [C].
- **A database of one cell** is a header row alone, one field.

## 3. The field

The field is read as any scalar argument is [R]: an area there gives
one cell by implicit intersection, an error is returned, and a
missing argument is Item::Missing.

By its value:

- **A number.** It is a column position from 1 [D]. A fraction is
  truncated toward 0 [C]. After truncation, a position below 1 or
  above the database's columns is #VALUE! [S]. This covers 0, any
  negative number, 1E308 and -1E308: each is a comparison, with no
  walk and no allocation by the number.
- **A text.** It is a field name [D: "Enter the column label
  enclosed between double quotation marks ... or a number (without
  quotation marks) that represents the position"]:
  - A name matches a header cell case-ignored, with no wildcard [S:
    "matched without case"]. Case is ignored as the criteria ignore
    it, by Unicode's lower case. Leading and trailing spaces count
    [C].
  - A text that reads as a number, such as "2", is still a name. It
    matches a header whose text is "2" and gives #VALUE! where none
    is [C]. It is not taken as a position, because the page asks for
    a number "without quotation marks" for that.
  - The empty text "" matches no header and gives #VALUE! [C].
  - A name found in no header is #VALUE! [S].
- **A logical.** #VALUE! [C].
- **An error.** It is returned [R].
- **Written empty or left out** (DCOUNT(db,,crit)): Item::Missing, or
  an empty cell given by a reference.
  - DCOUNT counts the records that pass, whatever their cells hold
    [D: DCOUNT's page, "If field is omitted, DCOUNT counts all
    records in the database that match the criteria"].
  - DSUM, DAVERAGE, DMAX and DMIN give #VALUE! [C].
  - A reference to an empty cell reads as empty, and I treat it as
    written empty [C].

The header cells, as the field and the criteria headers match them
(section 4.1):

- **A text** is matched as it is.
- **A number** is matched by its text as the evaluator writes a
  number as text (value.rs `to_text`, `general`): a header 2023
  matches the field "2023" [C]. The field 2023, a number, is a
  position, not a name.
- **A logical** is matched by "TRUE" or "FALSE", case ignored [C].
- **An empty cell** matches no name [C].
- **An error cell** matches no name [C]. It is not returned: a
  header is a label, not a value taken.
- **Duplicate headers**: the first from the left is the field [C].

## 4. The criteria

The criteria area is a row of headers over one row or more of
conditions [D, S]. Rows are alternatives (OR). The cells of one row
all hold (AND) [D, S].

### 4.1 Headers

- **Matching.** Each criteria column's header (row 1 of the
  criteria area) is matched to a database field by section 3's name
  rule, case ignored. A header cell that is a number, a logical, an
  empty cell or an error is read as section 3 reads a database
  header.
- **Duplicate criteria headers** each give their own column. Two
  conditions on one field in one row both hold, so `Salary >1000`
  and `Salary <2000` in one row is a range [D: the "Examples of
  complex criteria" page for the Advanced Filter, which the database
  functions' pages point to for criteria].
- **A header that matches no field** (the computed criterion of
  Excel, whose header must differ from every field name):
  - If any condition cell under it is not empty, the call is REFUSED
    under a new class, `computed_criterion`, appended last. That
    makes 21 classes, and no existing key moves [S: "refused under a
    counted class the design note names"].
  - If every cell under it is empty, the column takes no part [C].
  - Why a new class rather than an existing one. The existing
    classes name a reference form (area, name, table, union...), an
    argument rule (argument_count, array_argument), a text the
    readers do not read (date_text_not_read, format_code_not_read,
    code_page_not_read, reference_style_not_read), the evaluator's
    order (cycle, cell_refused), or an iteration. A computed
    criterion is a formula in a cell that must be evaluated once per
    record, with its relative references moved to the record's row.
    That is a feature the evaluator lacks, not a form it does not
    read. A count under its own key also tells planning how often
    part 4 meets it.
  - An empty header cell with a non-empty condition under it is
    also a computed criterion, and is refused the same way: Excel's
    page says a computed criterion's header may be empty.

### 4.2 The conditions

Each condition cell is read by criteria.rs's Criterion::from_value, as
SUMIF reads a criterion [S: "read by the code SUMIF's criteria
use"]:
- a number matches an equal number, or a text reading as it;
- comparison operators;
- wildcards in a text compared for equality;
- a date text read as SUMIF reads it, refused as date_text_not_read
  or today_not_given as SUMIF refuses it;
- booleans and errors as SUMIF's.

One difference, marked:

- **A bare text** (no operator written) matches a text that BEGINS
  with it, case ignored, wildcards kept [D: the Advanced Filter
  criteria page, "Typing text ... finds rows that begin with" it].
  It is made by appending `*` to the pattern of an equality
  Criterion::Text, so "Ab" is read as SUMIF reads "Ab*". A bare
  text that reads as a number, a date, a logical or an error is not
  a text criterion, and is read as SUMIF reads it.
- **A text written with `=`**, such as the cell text "=Ab", matches
  equal texts only, wildcards kept, exactly as SUMIF's "=Ab" [D:
  the same page's ="=text" form for an exact match]. A cell written
  ="=Ab" holds the text "=Ab", which is this form.
- **`<>`, `<`, `>` and the others** are SUMIF's.
- **LibreOffice.** By default LibreOffice matches whole cells in
  database criteria ("Search criteria = and <> must apply to whole
  cells"). So the prefix rule is expected to differ from LibreOffice
  on a bare text that is a proper prefix of a record's text. P3's
  case for it would be tagged after a run shows the difference, as
  the rulings require.

Empty conditions:

- **An empty condition cell** holds for every record [S].
- **A condition cell holding the empty text** "" (from a formula)
  holds for every record, as an empty cell does [C]. SUMIF reads
  the criterion "" as matching an empty cell, but a database
  condition cell that shows nothing is taken as no condition here.
- **A criteria row whose cells are all empty** (by the two rules
  above) takes every record [S].
- **A criteria area of the header row alone** (one row): there is no
  condition row. It is read as one all-empty row, so every record
  passes [C].
- **A criteria area of one cell** is a header row alone, as above.
  Its one header is still matched: a header that is no field, with
  no condition under it, takes no part.
- **Condition rows past the criteria area's cells in use are empty
  rows.** If the criteria area runs past its extent (such as
  C1:D1000 with two rows used), it has an all-empty row, so every
  record passes [S, as the all-empty row]. This is found by
  comparing the area's rows with the extent, not by reading the
  empty rows.

Records:

- **An error in a record's cell under a condition** matches only an
  error criterion or a `<>` one, as in SUMIF. It is not returned
  [C, SUMIF's rule].

## 5. The records the five take

A record passes when one criteria row holds for it. Of the field's
cell in each record that passes:

| Cell | DSUM | DAVERAGE | DMAX, DMIN | DCOUNT (field given) |
|---|---|---|---|---|
| number | summed | summed, counted | compared | counted |
| text (a number text too) | skipped | skipped | skipped | skipped |
| logical | skipped | skipped | skipped | skipped |
| empty | skipped | skipped | skipped | skipped |
| error | returned | returned | returned | skipped |

- **Number, text, logical, empty** [S for the four that take numbers:
  "A text or a logical in the field is skipped"; an empty cell is no
  number].
- **An error in a record that passes** is returned for DSUM,
  DAVERAGE, DMAX and DMIN. It is the first in reading order, by
  record row [S].
- **DCOUNT** counts the numbers as COUNT does, so an error is not a
  number and is not counted [C]. The spec's sentence on an error
  returned I read as for the four that take the numbers. If
  planning reads it as for DCOUNT too, DCOUNT returns it instead.
- **An error in a record that does not pass** is not read: the field
  cell is read only after the record passes [C].
- **With no number taken**: DSUM 0, DCOUNT 0 [D: a count/sum of none],
  DMAX 0 and DMIN 0 [C, as MAX and MIN of an area with no number],
  DAVERAGE #DIV/0! [S].
- **DCOUNT with the field omitted or written empty** counts the
  records that pass, whatever their field cells hold [D]. Records
  past the database's cells in use are empty rows. They pass if
  some criteria row holds for an all-empty record (every condition
  in it matches an empty cell, or the row is all empty). They are
  then counted by arithmetic, (area rows - 1) - rows read, as
  COUNTIF counts cells past its extent: no walk. So
  DCOUNT(A:C,,crit) with an all-empty criteria row gives 1048575
  less nothing [C, as COUNTIF's rule, specs/0063 ruling K 1].

## 6. The array places and their refusals

- **The database (argument 1) and the criteria (argument 3)** are
  array places [S]. The shared rule (read_as_array) applies:
  - a reference, a name or a table reference passes;
  - an expression that holds a reference or a call is refused as
    array_argument [R];
  - an array literal is refused as array, where it is evaluated [R].
- **A written value or a missing argument in either place** (DSUM(5,
  1,A1:B2), DSUM(A1:B5,1,"x")) reaches the function as a value, not
  an area: #VALUE! [C]. That is the answer criteria.rs gives SUMIF
  for a criteria area that is not an area.
- **The field (argument 2)** is not an array place [R].
- **An unbounded area**, whose extent cannot be read, is refused
  unbounded_area at the area's token, as SUMIF's are (extent_of).
- **A cell refused while read** is cell_refused at its area's token
  [R].

## 7. The graph's edges

The graph gives an edge to each formula cell inside any area a
formula names (graph.rs's module doc). The database and the criteria
are areas in the call, so each formula cell of both areas, the whole
of each, is a precedent. This includes the cells past the records
read and the header rows. No change to graph.rs is needed [S: "The
graph gives an edge to each formula cell of both areas"]. A test
states it: a criteria cell holding a formula, and a database record
holding one, are computed before the D-function's cell.

## 8. The cost

- **The criteria** are parsed once into rows of (field column,
  Criterion). Their count is at most the criteria area's cells in
  use: rows by its extent, columns by its extent.
- **Each record read** costs, at most, the criteria cells in use
  plus one field cell.
- **The records read** are at most the database's rows in use, by
  extent.
- **Header matching** reads the database's header row up to its
  columns in use, once per name matched: one for the field and one
  per criteria column. Each is bounded by the cells in use.
- **No argument makes the function walk or allocate by its size.** A
  field of 1E308 or -1E308 is one comparison and #VALUE!. Whole
  columns (A:C) are read to their extent. Records past it are counted
  by arithmetic (section 5).
- **No copy of the database** is made.

## 9. Refusal classes reached, and the count after

Reached by the five:
- argument_count;
- array_argument;
- array;
- unbounded_area;
- cell_refused;
- date_text_not_read and today_not_given, through the shared
  Criterion;
- computed_criterion, NEW.

The count goes 20 to 21. The new key is appended last, after
iteration_not_settled; no key moves. The count tests (eval/tests.rs,
dates/tests.rs, lookup/tests.rs) go to 21, as P1's went to 20.
calc-survey reads Class::ALL, so its outputs gain the new class's
lines with no tool change. In the --whole output these are 6 total
lines, as in P1.

## 10. The test plan

In eval/database/tests.rs, on both targets, over one fictional grid:
- a database A1:E7: a header row Name, Kind, Qty, Price, Date, then
  six records with numbers, texts, a logical, an empty cell, an
  error and a number text in the field columns;
- criteria areas beside it (G..L), one per test group.

| # | Test | States |
|---|---|---|
| 1 | each_function_by_field_name | the five over one criteria, by name, case ignored [S] |
| 2 | each_function_by_field_number | the same by position; 1 and the last column [D] |
| 3 | the_field_out_of_range_or_not_found | 0, -1, columns+1, 1E308, -1E308, "nope", "" give #VALUE! [S][C] |
| 4 | a_fractional_field_is_truncated | 2.9 is 2 [C] |
| 5 | a_number_text_field_is_a_name | "3" matches a header 3, else #VALUE! [C] |
| 6 | a_logical_or_error_field | TRUE #VALUE!; #N/A returned [C][R] |
| 7 | dcount_with_no_field_counts_records | DCOUNT(db,,crit); with a cell; others #VALUE! [D][C] |
| 8 | header_cells_of_each_kind | a number header, a logical, empty, error, duplicates [C] |
| 9 | each_form_of_condition | number, <, <=, >, >=, <>, =, wildcard, date text, boolean, error [S] |
| 10 | a_bare_text_is_a_prefix_and_eq_text_is_exact | "Ab" vs "=Ab" [D] |
| 11 | rows_are_or_and_cells_are_and | two rows; two conditions in a row; one field twice [D][S] |
| 12 | empty_conditions | an empty cell, the empty text, an all-empty row, the header row alone, one cell, past the extent [S][C] |
| 13 | a_computed_criterion_is_refused | a header no field with a condition; empty header with one; the column ignored when empty [S][C] |
| 14 | what_each_takes_from_a_record | the section 5 table: text, logical, empty, error passing and not [S][C] |
| 15 | none_taken | DSUM 0, DCOUNT 0, DMAX 0, DMIN 0, DAVERAGE #DIV/0! [S][C] |
| 16 | a_database_of_the_header_row_alone | and of one cell [C] |
| 17 | the_array_places | an expression refused array_argument, a literal array refused array, a value #VALUE!, a name and a table pass [R][C] |
| 18 | whole_columns_are_read_to_their_extent | A:E and G:H, with DCOUNT's arithmetic past it [C] |
| 19 | formula_cells_of_both_areas_are_precedents | the graph's order (recalc) [S] |
| 20 | the_class_keys | 21 keys, computed_criterion last (the existing count tests) |

The stop report will hold the table of P1's form: each function and
each rule, with its mark ([D], [S], [C] or [R]) and the test's name
and line. It will also hold the 1E308 and -1E308 rows for the field:
the only number argument, since the other two are array places.

## 11. P3's planting (for the record; P3's work)

A database case needs a table of several contiguous rows, and the
cases tool gives a case its row r and one second row at r + 10000
(specs/0069 ruling J 3). Two rows do not make a contiguous database
and criteria. P3 would need one more form in the cases module alone:
several `;` in the inputs, each a further row at r + 10000, r +
10001, ..., and a marker in the formula (such as `#D` and `#K`) that
names the block's area. I state the need here; the change is P3's,
for planning to rule on with P3's note.

## 12. Choices for planning's ruling, in brief

1. A fraction in the field is truncated.
2. A number text in the field is a name, not a position.
3. A logical field is #VALUE!; DSUM, DAVERAGE, DMAX and DMIN with no
   field are #VALUE!.
4. Header matching: a number header by its general text, logicals by
   TRUE or FALSE, empty and error headers match nothing, the first
   duplicate wins.
5. The bare text in a condition is a prefix match [D as I read it],
   expected to differ from LibreOffice.
6. The empty text in a condition cell is no condition.
7. A criteria area of the header row alone passes every record.
8. A header that is no field: refused, under the NEW class
   computed_criterion (21), when a condition is under it; ignored
   when not.
9. DCOUNT with a field skips errors (COUNT's rule).
10. DMAX and DMIN with none are 0.
11. A written value in the database or criteria place is #VALUE!.
12. Records past the extent are empty rows; DCOUNT with no field
    counts them by arithmetic when an all-empty record passes.
