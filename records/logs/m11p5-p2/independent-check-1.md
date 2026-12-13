I found no blocking defect against rulings C to G. I did find two value-risk doubts, two minor code points and one test gap. The README needs seven small corrections: four statements have no source in any log, output or git record, and the citations and wording need three more fixes.

All command evidence below is from read-only commands in `<repo>`.

## Question 1: does the diff do what the spec and rulings C to F say, and nothing else?

**Matches the rulings:**
- **C 1** (344bed7, a7c4745):
  - `graph.rs` counts the kept count for every node, not only read ones.
  - The stale doc line on `Node.text` is fixed and the unused `span` parameter of `table_of` is removed.
  - A qualifier that does not resolve now counts `name.spans.unknown` and is not looked up in the workbook's scope.
  - Tests: `a_kept_cell_is_counted_whether_or_not_its_text_is_read` and `a_name_whose_sheet_is_not_the_workbooks_is_not_counted_as_defined`. The graph counts are unchanged (run.log 2857, 2859).
- **D 2**: `Cells::name` and `Cells::table` each have a default that returns `None` (eval.rs; run.log 1313). `Sheet::named` and the public `Table` / `Table::new` serve D 2's "the caller gives its sheet".
- **D 3**, in eval.rs's `Expr::Reference` / `Expr::Name` arms and names.rs:
  - A name's text is parsed and evaluated at the calling cell; a reference in it gives an area.
  - A reference with no sheet in a name's text is refused as `name`.
  - A relative component is shifted by (row-1, column-1) and wraps modulo MAX_ROW / MAX_COLUMN (`area_of`). With no calling cell it is refused as `name`.
  - `MAX_DEPTH` is 16. A missing name gives `#NAME?`. A text the parser refuses gives `State::Refused`, so `name`.
- **D 4** (table.rs `form`, `list`, `area`):
  - Every listed form is read.
  - Headers with no header row, totals with no totals row, and an unknown column each give `#REF!`.
  - This row outside the data rows or on another sheet gives `#VALUE!`; with no calling cell it is refused as `table`.
  - A table the caller does not give, two items, or a qualifier are refused as `table`.
- **D 6**: `byfunction.rs` `third_set` and the `compare.rs` third-set keys. Names and tables come through emend's `metadata` and `tables` features. No name, table name or formula text is printed.
- **D 8**: no change to `crates/emend` or to any manifest or lock (run.log 1249); one dependency (1247); the only `unsafe` mention is `forbid` (1252).
- **E 1**: `Names::bound` finds each name's form once; `read_as_array` and `holds_no_reference` test a name by its form. All four required tests are in `names/tests.rs` `a_name_in_an_array_place_is_admitted_by_its_text`.
- **E 2**: `MAX_READS` is 4096; the `entered` counter is checked in the `Expr::Name` arm. The `fan(16)` test has a 5-second bound, and `fan(12)` gives 2048.
- **E 3**: the INDEX/OFFSET arm in `reference_or_literal`, plus `literal()`. Test: `lookup/tests.rs` `index_and_offset_give_a_reference_in_an_array_place`.
- **E 4a**: `checked_sub` on the calling cell, refused as `name`. Test for (0,2), (2,0) and (0,0).
- **E 4b**: cycles are found as strongly connected components (iterative Tarjan, names.rs 196-264). The ruling's exact shape is tested (`every_name_on_a_cycle_is_refused_however_the_cycle_is_met`). I traced the iterative Tarjan and it is correct.
- **F**: `dates.rs` `day_and_month` and the `LONGEST` check.
  - The out-of-range day check comes before the today check, which matches F a.
  - With today given, a day not in the month is mapped to NotRead.
  - Criteria now carry the refusal class.
  - I traced `1 - Jan`, `1 -Jan`, `Jan- 1` and `1--Jan` through the code: each falls through to NotRead (F b).
- **No recursion**: names.rs reads `names_in`, `relative` and the cycle search with explicit stacks.

**Doubts and defects:**
- **D1 (value risk, existing rule now reached often).** Name texts must carry a sheet (D 3), so every name's area is sheet-qualified. `area.rs` `same_sheet(None, Some(_))` returns false, so the range operator between an unqualified reference to the formula's own sheet and a name pointing at that same sheet gives `#VALUE!`. Example: a formula on sheet Data writing `B1:Amounts`, where Amounts = `Data!$A$1:$A$3`. Excel gives the range. The tests only use `Data!$B$1:Amounts` (names/tests.rs line 38). No ruling covers this case. It is a wrong value, not a refusal; the corpus hit none (third set: 0 differ among Excel-written cells).
- **D2 (value risk, within ruling E 3's text).** In an array place, INDEX's and OFFSET's other arguments are still read by implicit intersection (`lookup.rs` `index`: `whole(...)` goes through `scalar`). So `SUMPRODUCT(INDEX(A1:A5,B1:B2))` gives a single-value result where Excel reads an array. E 3 says "read as before", so this is not against the ruling, but it is the same class of wrong value that E 1 fixed.
- **D3 (work bound).** `Names::resolve` does a linear `entries.iter().any(...)` per queue item, with a key allocation each time (names.rs 157-160). `index()` is also linear and is used for every child in `bound` and for every `get`/`form` during evaluation. MAX_NAMES caps the entries, but not the queue: 4096 texts that each name thousands of names give on the order of 10^10 comparisons. E 2 bounded the evaluator, not this.
- **D4 (overflow on caller-given data).** In `table.rs` `area`: `table.top + u32::from(table.header)` overflows when top is `u32::MAX`; `table.right - table.left + 1` overflows when left is 0 and right is `u32::MAX`; `table.left + i` can also overflow. These panic in a debug build. `Table::new` is public and does not check that rows and columns start at 1.
- **D5 (test gap, F 4).** For the month-first order, the test checks 0, 1 and 3 spaces (`"Jan   1"`), not 2 as F 4 lists. The day-first order has 0, 1 and 2.
- **D6 (small changes not asked for, each justified).**
  - `graph.rs` `mod tests` became `pub(crate) mod tests`, so compare/tests.rs can reuse `workbook` and `row`.
  - Existing tests were renamed from `Rate` to `Bad`, and existing date cases gained a `" x"` suffix. Both follow from D and F.

## Question 2: do the logs contain every line the spec and rulings require?

Yes. In run.log:
- Check counts: 307 as expected, 0 not, 0 FINDING, STOP 0 (3349-3352); script exit status 0.
- The gate's nine PASS lines (1342-1350).
- Six test sets, each on both targets (1391 to 2266); 21 new emend-calc tests (2362-2382) and 3 new calc-survey tests (2402-2404).
- Comparisons with the records: proof 2460, compare 2516, criteria 2556, survey 2597, functions 2602, graph 2859.
- The third set by producer, class, function and workbook id (2605-2689), with the PMT limit check at 2717.
- The 82 and 216 cells' outcomes by id and class (2690-2716).
- Table forms (2862-2873).
- Sizes beside 186846 and 210898 (3203, 3205).
- 0 home paths (3364).

dry2 has the same content, and its output sha256s equal the logged run's. The drivers and outputs hold no home path either. One note: the 82- and 216-cell outcomes are given per workbook, not per cell subset; since each of those workbooks agrees in full, that is sufficient.

## Question 3: does every number and quoted string in the README appear in a primary?

All nine sha256 values match `sha256sum`. All ten subjects match `git log`. Every cited line number holds what the README says, except as listed:

1. README 158: the shape `` `-PMT(x/x,x*x,x)` `` appears in no primary. Only `holds.prefix_minus` and `holds.other` exist (compare.txt 1881-1882).
2. README 263-264: the 33/1 split by spaces is in no primary. Ruling F gives 34 cells with "one or two spaces", and dry1 has 34 for 3084c0591814.
3. README 140-141 ("joins an operator to a name that now gives a serial") and 169-170 ("names whose texts build a day and a month name"): no primary shows either. criteria.txt only shows `refused.name` moving to `text.number`.
4. README 248-250: the stated cause for dry1's fault does not reproduce 17. The per-commit counts through the tool commit are 2+2+9+6 = 19 with 16 unique; counting each of the three shared files twice gives 19, not 17.
5. README 225-233: run.log 2872's keys are `all column_range data not_read other`. Per graph.rs lines 40-45, `other` means two or more special items, and an item with columns is counted under the item's own key. So neither "no special item with a column range" nor "a special item with one column is in the corpus, under the headers and the totals" can be read from the log.
6. Citations off by a line:
   - README 27: the doc commit's parent check is at 1155 and "holds eight commits" at 1158, outside the cited 1148-1154.
   - README 30: "each named with the brief's sha256" is line 1181, not 1180.
   - README 54: "all 20 files" comes from line 1335, not 1337.
7. README 242-243: "I ran the check ... in one command" is a statement about the process with no primary.

## Verdicts

1. Yes, with points D1 to D6.
2. Yes.
3. No: seven mismatches, all small.

## Numbered points

1. D1: a range between an unqualified own-sheet reference and a name to the same sheet gives `#VALUE!` where Excel gives a range (`area.rs` `same_sheet`, with D 3's mandatory sheet).
2. D2: INDEX/OFFSET's non-first arguments are read by implicit intersection in an array place, a possible wrong value (within E 3's wording).
3. D3: names.rs lookups and dedupe are linear per call, so `resolve` and `bound` are quadratic, with no work bound beyond MAX_NAMES entries.
4. D4: `table.rs` `area` has unchecked `u32` arithmetic on caller-given `Table` fields.
5. D5: F 4's "2 spaces" is not tested for the month-first order.
6. D6: `graph/tests` made `pub(crate)`; test renames and date-case suffixes follow from D and F.
7. README: the PMT shape is not in any primary.
8. README: the 33/1 split is not in any primary.
9. README: the "serial" and "names whose texts build a day and a month name" explanations are not in any primary.
10. README: dry1's stated fault cause does not give 17 (it gives 19).
11. README: the unproven-forms list and the "special item with one column" sentence are not supported by line 2872 or by the survey's keys.
12. README: three citations are off (lines 27, 30, 54).
13. README: the "one command" process statement has no primary.
