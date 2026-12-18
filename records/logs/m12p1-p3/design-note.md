# specs/0068 P3 design note: the reference run and the size

Implementing session, 2026-12-18. At HEAD f654383 (P3's carry, local).
No P3 code written. Authority: specs/0068 at 12db462 (sha256
210ae129...), its "The reference run and the size (P3)" section and
ruling F; rulings A 2, A 3, A 6, D 4 and D 5 for the named choices.
Paths are repo-relative; <phase> is <build>/m12p1-p3.

## 1. Where the cases live (ruling F 3, first point)

One committed text file, `tools/calc-survey/cases/0068.tsv`, ASCII,
every value fictional and typed by hand. One case a line, five fields
separated by tabs; `#` starts a comment line:

    id  function  formula  inputs  tag

- id: `<function>-<n>` (`roundup-3`), unique, `[a-z0-9-]+`.
- function: the one of the 45 the case is counted under.
- formula: the formula without `=`, where `$1` to `$9` name the case's
  input cells and `$1:$4` an area of them.
- inputs: up to nine values separated by `|`, written into the case's
  own row from column C: a number (`2.675`), `TRUE` or `FALSE`, a text
  in double quotes (`"4"`, `"x"`, `""`), an error (`#N/A`), or nothing
  (an empty cell).
- tag: `-`, or the named choice the case states (`A6-isblank-empty`,
  `D4-int-trunc`, `D5-mround-half`, `A2-averageifs-empty`,
  `A3-subtotal-error`, ...), one tag a case, the tag list fixed in the
  file's header comment.

Example lines (fictional):

    roundup-3   ROUNDUP   ROUNDUP($1,$2)   2.675|2   -
    int-6       INT       INT($1)          2.9999999999999996   D4-int-trunc
    subtotal-4  SUBTOTAL  SUBTOTAL(102,$1:$4)   1|#N/A|"x"|2   A3-subtotal-error

Why this shape and not a free list of cells: a case on one row reads
only its own row's cells, so no case can read another's inputs, the
file stays one line a case, and the generator needs no layout rule
beyond "row = line". What it cannot express: a whole column, an
unbounded area, a second sheet, a name, and a reference to the
formula's own row by implicit intersection beyond the row itself;
those rules are emend-calc's own refusals or are covered by the unit
tests, and are not part of the comparison. If planning prefers the
cells named literally (`C5=2.675`), the generator takes that with the
same row rule; I chose placeholders because they keep the formula
readable and make a misplaced reference impossible.

The workbook is generated at run time and not committed, as planning
expects: `calc-survey --cases-write <cases.tsv> <out.xlsx>` builds it
by emend's own calls (`Package::new()`, one worksheet part replaced, as
`harness::controls` does at tools/calc-survey/src/harness.rs line
1738). Row r holds line r's case: A the id as text, B the formula,
C onward the inputs. Every formula cell is written with the cached
text `stale` (t="str"), a value no case can give (section 2).

## 2. LibreOffice recalculating on load, and the controls that prove it

The route of specs/0065 P4b (records/logs/m11p5-p4b/m11p5-p4b-run.sh,
`lo_copy`, line 712): the pinned image (by image id, as P4b pins it),
no network, `--userns=keep-id`, input mounted read only, the image's
macro `Standard.Corpus.Convert` loading the workbook with the image
profile's OOXMLRecalcMode 0 (always recalculate an xlsx on load),
calling `calculateAll`, and storing a copy with the filter "Calc MS
Excel 2007 XML"; one run under a timeout, never run again. The
generated workbook carries no `fullCalcOnLoad`, so the recalculation
is the profile's.

Controls of recalculation:

1. Every case cell caches `stale`. A copy cell that still reads
   `stale` was not recalculated: counted, and each is a finding.
2. Two control lines at the file's head, `ctl-1` `$1*3` over 2 and
   `ctl-2` `SUM($1:$3)` over 1|2|3, are written caching 999 (a number,
   wrong on purpose) instead of `stale`; each must come back 6 in the
   copy (planning's "a case stored wrong on purpose must come back
   right").

## 3. How the two are compared

`calc-survey --cases-compare <cases.tsv> <generated.xlsx> <copy.xlsx>`:

- emend-calc's side: the generated workbook opened by emend and
  recalculated by `emend_calc::recalc` as `--whole` does (every
  formula cell, since every cached value is stale); each case's value,
  or its refusal class.
- LibreOffice's side: the copy's cached value at the same cell, read
  by emend.
- Agreement: the rule of docs/measurements.md "Calculation" (line
  431: the same double, the same in 15 significant digits, or the
  same text, boolean or error), with the two-step 15-digit rounding
  LibreOffice's writer applies (`agreement_lo`, harness.rs, specs/0065
  ruling W 3 and W 4), as P4b compared LibreOffice's copies.
- Output: per function, cases read, agree, differ, refused; per
  agreement kind; then each differing case by id, tag, emend-calc's
  value and LibreOffice's (both fictional, so printed), and each
  refused case by id, class and LibreOffice's value. Every line is
  ids, function names, keys, counts and the cases' own values; no
  path, no corpus content (no corpus is read).

## 4. The spec's P3 controls (and ruling F 5's handling)

- A case with a wrong expected value is counted a difference: the
  compare mode also runs over a planted copy in which `--cases-write`
  has changed one named case's LibreOffice value (the copy rewritten
  by emend's `set_formula_with_value`, feature `cache`); the differ
  count must rise by exactly 1 and that id must be listed.
- The count of cases the run reads equals the count the generator
  wrote: the compare prints both and each id once; the driver checks
  them equal to the file's case lines.
- The `stale` count is 0 and the two controls read 6 (section 2).
- Ruling F 5, by the driver: a differing case with a tag is listed for
  part 4's Excel set with both values, not decided; a differing case
  with no tag is a FINDING, and the phase stops for planning with its
  cause named. The run fixes nothing; ruling A 3's SUBTOTAL fix, if
  due, is its own commit with the corpus counts before and after.

## 5. The cases (ruling F 4)

At least five a function for each of the 45, and beyond that:

- each argument rule of P1 and P2: a number, a boolean, an empty cell,
  a numeric text, another text, an error, by reference and written,
  in the one-value places; areas with texts, booleans and errors in
  the number places (COUNT, the A functions, the statistics);
- each error the notes name (#DIV/0!, #NUM!, #VALUE!, #N/A, an error
  read through) and the order of two arguments' errors;
- one tagged case at least for every named choice: A 6 (ISBLANK of a
  function's empty value, N of an area, COUNT and PRODUCT with a
  missing argument, MODE's equality, PERCENTILE's and QUARTILE's error
  order, ISEVEN at or above 2^53, COUNTBLANK and the empty text);
  A 2 (AVERAGEIFS with an empty criteria cell); A 3 (SUBTOTAL 2, 3,
  102 and 103 over an area with an error cell); D 4 (INT and TRUNC
  just below a whole number); D 5 (the quotient's 15-digit decimal in
  CEILING, FLOOR and MROUND; MROUND at a binary half; LOG's three
  ways; FLOOR(0,0); ROUNDUP and ROUNDDOWN past the 15-digit decimal;
  LOG with a base written empty).

I expect about 330 cases. The file's header lists the tags; a unit test
checks the file parses, the ids are unique, each of the 45 has five
cases or more, and each tag of the list has a case.

Known places LibreOffice is likely to differ from emend-calc and
Excel (each a tagged case, so listed, not decided): INT just below a
whole number (approxFloor), MROUND at a binary half, CEILING and FLOOR
with a negative number and a positive significance (LibreOffice's own
mode rules), COUNT with an error argument, ISBLANK of "".

## 6. The size (spec "Size")

The consumers of records/logs/m11p5-p4b (the evaluator, lexer, edit
and recalc consumers), built from the tree at the phase's commit as
records/logs/m11p6-p4 built them, i686-unknown-linux-musl, profile
`size`, section bytes of the stripped binaries. The two figures are set
beside the last recorded ones, records/logs/m11p6-p4/README.md lines
146-147: emend-calc without `recalculate` 249828 (eval consumer 643576
- lexer consumer 393748) and with `recalculate` 403416 (recalc consumer
1267064 - edit consumer 863648). The core's budget is read as before
(456344, records/logs/m12p1-p2/run.log line 1536) and must not change.

## 7. Code, commits, and what the driver checks

- tools/calc-survey: two modes (`--cases-write`, `--cases-compare`), a
  module `cases.rs` with its tests, and the case file. emend-calc and
  the core are untouched; no new dependency (calc-survey already
  takes emend with `cache`, and emend-calc).
- Commits: the cases and the tool in one commit; a fix found by the run
  in its own commit, named.
- The driver (one mode `run`): the commits; the gate; the tests on both
  targets; the budget; the counts over the 39 (unchanged, since no
  corpus formula calls a new function); the generation, LibreOffice's
  run, the controls of sections 2 and 4, the table by function, the
  differences split tagged/untagged; the size beside the record.

Constraints kept: no corpus content, ASCII, no `unsafe`, the core
untouched. No dry run before planning reads this note (ruling F 6).
