# Independent check: M11 part 5 P4a

Inputs read: `spec-0065.md` (P4 section; rulings I 12, K, M, N, O), `ruling-P.md`, `range.diff` (d135333..42594ea, 20 files), `commits.txt`, `messages.txt`, `README-draft.md`, `run.log`, `dry1-run.log`, `dry2-run.log` and `record-hashes.txt`. I ran nothing but read-only text tools and `sha256sum` over the three logs I was given. No build was run.

---

## 1. Does the diff do what the spec says, and nothing else?

**Verdict: PARTLY.** Every ruling item has code. The behaviour matches the ruling text in nearly all places. I found one place where behaviour differs from the documented classes, one place where O 3's bound semantics differ from the evaluator's, test assertions thinner than M 10 asks, and small changes to the core that the commit message says do not exist.

### 1.1 Items implemented as the rulings say

- **M 2 (K 4, L 1, K 5, L 5, L 6, L 7):**
  - The wall-clock asserts are removed: diff lines 39-49 (names fan(16)) and 305-309 (graph whole column). The fan test now asserts `(16, 16)` names asked.
  - K 5 digits keys: whole.rs `differ_digits` (diff 4325-4340), with the `print_whole` add-up check (diff 4509-4515).
  - L 5: doc text changed (diff 4282-4284).
  - L 6: `!component.cycle && component.left == 0` (diff 4370).
  - L 7: `!read_refused &&` (diff 4355).
  - Each has a test (diff 4402-4497).
- **M 3 (feature `cache`):**
  - Off by default: `cache = []` (diff 2432). run.log 1253-1255 checks that it is not a default feature.
  - The `<f>` is copied as raw tokens (`Beside::start`, diff 3168-3201).
  - The old `<v>`/`<is>` is dropped and the new `<v>` written in its place or after `<f>`.
  - Arrays and data tables are refused (`FormulaTag::Array(_) => Err(NO_FORMULA_TO_CACHE)`, diff 3184).
  - A cell with no formula is refused (diff 3080-3082, 3259-3261, 3362-3364).
  - Tests cover each case (diff 3423-3587).
- **N 2:**
  - Quiet edits go through `set_quiet` (diff 2941-2949).
  - The `cache` variant of `writes_formula` leaves quiet edits out (diff 2761-2767). A quiet formula edit on its own drops the chain only (diff 3038-3041).
  - With the feature off, the old `writes_formula` and `removed_formula |= formula` paths are kept under `#[cfg(not(feature = "cache"))]`.
  - Logged: the formula-rule tests pass with the feature off and on (run.log 4640-4645), and emend's own calls keep the rule with the feature on (diff 3748-3778).
- **M 4:** `recalculate(package, edits, today)` (diff 345-673). It builds the graph once (diff 518), runs `graph::run` once (diff 596) and returns `Report { fed, written, unchanged, kept, flag }`.
- **M 5:** `classify` (diff 787-810) and `READS_OUTSIDE` / `RECALCULATED` (diff 319-331). `spans_by_range` is at diff 884-911.
- **M 6, rule 11:** the flag is set if and only if `report.kept` is non-empty (diff 666-671). Cells that are stale, refused, cycle-left or kept are not written.
- **M 7:**
  - The book walk, the name walk and the stale propagation use explicit stacks or queues.
  - `TooManyEdges` returns before any package call (diff 518-519). The edit errors return before any package call (diff 358-383).
  - Logged at run.log 1294-1296.
- **M 8:** numbers are written through `number_text` (cache.rs diff 2536). `unchanged` is counted (diff 643-648). Tests: `a_number_reads_back_as_the_double_computed` and `a_value_equal_to_the_cached_one_is_still_written_and_counted`.
- **N 4 fixture cases:** `a_new_formula_drops_the_chain_and_not_the_flag` (diff 2170) and `a_formula_replaced_by_a_value_drops_the_chain_and_not_the_flag` (diff 2189). Each asserts that the chain's three places change and that `WORKBOOK` does not.
- **O 3:** `NameTexts::feed_all` / `slot` (diff 681-754). It is tested by the three tests O 3 names (diff 2295-2335).
- **O 4:**
  - Filled nodes: diff 467-496. Stale on a reached anchor: diff 573-580. Readers fed through `fills_of`: diff 565-571.
  - An unreadable range: `fills: Err(())` makes the formula fed by every edit, and its sheet is stale (diff 442-446, 497-507, 543-548, 999).
  - `MAX_FILLED = 1 << 20` with a `u64` product (book.rs diff 1212, 1327).
  - Test: `a_reader_of_a_cell_an_array_formula_fills_is_stale_when_the_edit_reaches_it` (diff 2337-2372) covers both the edge reader and the OFFSET reader.
- **O 5:** the `State::Pending if !fed[i] && filled[i].is_none()` arm (diff 1078-1080), with a test (diff 2404-2417). The L 6 test comment (diff 4410, "OFFSET's first argument gives no edge") supports the claim that A8 has no edge to B9.

### 1.2 Where behaviour differs from the ruling text or from the code's own documents

1. **A data table, or an array with empty `<f>` text, is never reported as `data_table` or `array`.**
   - book.rs sets `text = Err("empty_text")` whenever `formula.text.is_empty()` (diff 1310). It sets `kept = Some("data_table")` separately (diff 1299).
   - `classify` returns at once on `Err(why)` with `(None, Some(why), true)` (diff 790). So the class becomes `Kept("empty_text")`, and the cell is fed by every edit.
   - Excel writes data tables with empty `<f>` text (the shape the cache test builds at diff 3574). In practice, then:
     - `Class::Kept("data_table")`, which the doc lists at diff 234, is unreachable for them;
     - every edit to such a workbook makes the data table stale, together with its filled cells and their readers;
     - every edit sets the flag.
   - Feeding by every edit is defensible: there is no edge to the r1/r2 input cells, and it sits under M 5's "a kept formula whose text does not parse". But the reported class is wrong against the documented class list. The README states no limit for data tables. Limit 4 (O 7) covers it only if "empty text" is read as "does not parse".
2. **O 3's "within the evaluator's bounds" is not the evaluator's bound.**
   - `feed_all` counts *distinct* names (`entered` is a set keyed on name, diff 702 and 717-721). It uses one visited set over a depth-first stack, so a name first met on a short path is never re-entered from a longer path. `depth + 1 > MAX_DEPTH` therefore does not measure the longest chain.
   - The evaluator counts texts *entered with repetition*. The names test says fan(13) gives "8191 texts: refused" and fan(16) "65535 texts: refused once MAX_READS are entered" (diff 34-43).
   - Consequence: a formula the evaluator refuses for its name bound may not be marked fed by every edit. I found no wrong value from this, because every name text is still walked once for OFFSET, TODAY, range operators and the kept functions. But the doc at diff 124 and 697-699, and README rule 1 ("names deeper than 16 or more than 4096, feed by every edit"), claim parity with the evaluator's bounds that the code does not have.
3. **N 2 "the report says why the flag was set":** `Flag::Set { not_computed: usize }` (diff 258-261) holds only a count. The reasons are in `report.kept`, so this is arguably satisfied. Nothing in `Flag` itself names a reason.

### 1.3 Ruling items not tested, or tested less fully than asked

- **M 10, "Each test asserts the values written, the cells not written, the report and the flag":** several tests do not assert all four.
  - `a_number_reads_back_as_the_double_computed` (diff 2223) and `a_text_value_and_a_text_result` (diff 2259): no flag, no `kept`, no `fed`.
  - `a_cycle_that_reads_another_cell_is_computed` (diff 2105): no `kept` and no `fed`.
  - `a_name_inside_a_name_is_looked_into` (diff 2311): no `kept`, no `fed`, no output check.
  - `the_formulas_fed_by_every_edit`, second call (diff 2166-2167): only B5's class.
  - `offset_reaching_a_formula_the_edit_does_not_feed_reads_its_cached_value` (diff 2405): no `kept` and no `fed`.
  - `a_name_whose_text_does_not_parse...` (diff 2331-2332): matches `Refused(_)` and `Set { .. }` loosely, not the class or the count.
- **recalc/tests.rs module doc overclaims.** Diff 1771-1772 says each test asserts "that every entry but the ones the design changes is byte for byte the input's". Only 8 of the 18 tests call `assert_untouched`, plus one whole-map equality at diff 2256. The other 9, including all six O 3 to O 5 tests, check no entries.
- **Quiet edits on a workbook with no calculation chain:** untested in both crates. Every quiet-formula test uses `chain_with_formula()` or `fixture(.., true)`. The claim that only the sheet changes there rests on `drop_calc_chain_once` being a no-op with no chain, which the diff does not show.
- **M 7 `TooManyEdges` path:** no recalc test (not explicitly required).
- **Limit 1's error identity:** `an_array_formula_whose_range_cannot_be_read_makes_its_sheet_stale` asserts only `write_to(..).is_err()` (diff 2401). It does not check that the error is `IN_SHARED_OR_ARRAY`, which the README names.
- **The array test's second call depends on order.** Diff 2366-2370: with edit A2, N7 reads the filled node K7, which is `Pending`. The O 5 arm excludes filled nodes, so N7 is written only if K7 is attempted before N7. This is ruling P 3's second point, already given to P4b.

### 1.4 Not stated as a limit

- A computed text holding a character XML forbids is accepted by the call and reported as written. `write_to` then refuses the whole package through `Cached::check` (diff 2513-2515). The call's doc mentions "a text a cell cannot hold" only for edits (diff 337-340). The record states no limit for a *computed* value making the write fail.

### 1.5 Changes outside what the rulings ask

- **Ungated changes to the core.**
  - `cells.rs`: `text_escaped` becomes `pub(crate)` with no `cfg` (diff 2587-2588).
  - `package.rs`: the token-drop test is refactored into the ungated `drops()` (diff 3133-3140 and 3383-3384).
  - Both are behaviour-neutral with the feature off. The budget is unchanged at 456360 (run.log 4894-4895).
  - But commit f6e8245's message says "Every change to the core is behind the feature" (messages.txt 99). Read literally, that is not true.
- **New `pub` API beyond `recalculate`:** `To`, `Edit`, `Class`, `At`, `Flag`, `Report`, `Error` (run.log 1300-1307). These are the call's own types and are accepted as such by the driver (run.log 1308).
- emend-calc now always enables emend's `metadata`, `tables` and `cache` (diff 21). This is needed by M 4 and N 2, but every user of emend-calc now gets those features.
- Nothing else outside the rulings was found. The 20 files match the eight commits (run.log 1329-1351).

---

## 2. Do the logs contain every line the spec and ruling P require?

**Verdict: YES, with one point that is derivable but not stated.**

| Requirement | Where (run.log) |
|---|---|
| P 1: 218 as expected | 5444 |
| P 1: 0 not | 5445 |
| P 1: 0 FINDING, STOP 0 | 5446, 5447 |
| P 1: exit 0 | 5458 |
| P 1: whole.txt sha256 49eaa611... | 4780 (full hash matches record-hashes.txt) |
| P 1: budget 456360 | 4894 ("989576 - 533216 = 456360"), 4895 |
| P 1: driver 2cbc9556 at 42594ea | 10, 12, 1139 |
| M 14 / I 12: byte equality to P3's record | proof 4738, compare 4750, criteria 4755, survey 4760, functions 4765, graph 4775, whole less the K 5 keys 4803 |
| M 14: K 5 keys listed with totals and per id | 4785, 4787-4798; add-up 4800; P3 has none 4784 |
| M 13 sizes at 42594ea | 241022 (5431), 396966 (5432), 10484 (5434), 836 (5435), 11320 (5436) |
| Tests on both targets | lexer 1406/1443; repair 1483/1523; autofit 1573/1623; emend off 2180/2737; emend on 3304/3871; emend-calc 219 4101/4331; calc-survey 91 4433/4535; ref-survey 31 4577/4619; per-module counts 4620-4634 |
| N 2 with the feature off and on | 4640-4645 (six formula-rule tests, off and on, both targets); 4636 (no feature test runs with it off); 4637 (556 = 546 + 10); i686 core consumer gives the same output off and on, 5420-5424 |
| The feature's ten tests by name | 4646-4655 |
| The 18 recalc tests by name | 4656-4673 |
| Gate: nine PASS, exit 0 | 1357-1367 |
| emend alone, no `unsafe`, lock unchanged | 1226-1227, 1266, 1272, 1275 |
| No clock (M 2) | 1328 |
| No recursion (M 7) | 1294-1296 |
| Messages ASCII, single trailer | 1154-1168 |
| No U+2014 | 1352 |
| 0 home paths | 5459 |

- **P 1, "the outputs as dry run 2 gave them":** no line of run.log compares this run's outputs with dry run 2's. It holds only if the two logs are read side by side. I diffed them: apart from timestamps, free space, the order of test and compile lines, build times and `du` figures, they are identical, including every sha256 and size line (dry2-run.log 4705-4780, 5431-5436).
- Both logs have 5459 lines. Their embedded drivers (lines 14-1104) are identical.
- Minor: the title line of run.log and dry2-run.log reads "planning's rulings M and N". It does not mention O.

---

## 3. Does every number and quoted string in README-draft.md appear in a primary?

**Verdict: PARTLY.** Most figures check out exactly. The mismatches and unsupported statements are listed first.

### Mismatches

1. **README line 87-88, "218, 0, 0, exit 0 (run.log lines 5449 and 5458)":** 218, 0 and 0 are at run.log **5444, 5445 and 5446**. Line 5449 is "# run log checks all as expected: yes". Exit 0 at 5458 is correct.
2. **README limit 3, "(rule 7)", against README rule 7's text:**
   - Limit 3 says a set inside an array's range is refused at the write "(rule 7)", which matches O 6's description of rule 7.
   - README rule 7 (lines 169-171) instead says "An edit to a cell holding a shared, array or data table formula returns an error and records nothing...".
   - Rule 7 as written in the README does not contain what limit 3 cites it for.
3. **README line 199, limit 1, "(`IN_SHARED_OR_ARRAY`)":** no primary ties the unreadable-range refusal to that error. The test asserts only `is_err()` (diff 2401), and no log line names the error.
4. **README lines 127-128, "the 328 more come from emend's features unified under emend-calc":** run.log 5431 gives only "difference 328". The cause is the implementer's explanation and is in no primary.
5. **README lines 147 and 138-148 (rule 1), "names deeper than 16 or more than 4096":** the values 16 and 4096 appear only in commit message 42594ea (messages.txt 10-11). The diff uses `names::MAX_DEPTH` and `names::MAX_READS` without values. Per 1.2 item 2, the "4096" in this rule counts distinct names, not the evaluator's reads.
6. **README lines 220-222 (the check's inputs):** the README says the check was given "the spec (with ruling P's text), the diff..., this README in draft and the three logs". In fact I was also given `commits.txt`, `messages.txt` and `record-hashes.txt`, and ruling P came as a separate file.
7. **README line 12 and line 23:** the base row's "Subject" cell is "(part 4 close-out)", which is not a `git log --format=%s` subject. Line 23 claims the subjects are copied from git log. Trivial.

### Checked and found to agree

- **Commit subjects:** the nine rows d135333 to 42594ea match commits.txt / run.log 1130-1138 character for character. The base 8bd8b75 "(main, pushed)" matches run.log 1150-1152.
- **sha256 in the Files table:**
  - The seven outputs and three drivers match record-hashes.txt in full.
  - run.log `0d4bb365...`, dry1-run.log `64bacdd0...` and dry2-run.log `64b2253b...` match `sha256sum` of the files I was given.
  - Those three are not in record-hashes.txt. 64bacdd0 is cited in ruling O and 64b2253b in ruling P. 0d4bb365 is in no text primary, only in my own hash.
- **Driver lengths "1091, 1091 and 1071":** the embedded scripts are 1091 (run.log), 1091 (dry2) and 1071 (dry1) lines. "Each log's line 12 gives its driver's sha256" is correct for all three.
- **M 14 table line numbers** 4738, 4750, 4755, 4760, 4765, 4775 and 4803 are all correct.
- **K 5 totals** 121 / 1 / 40 / 2 / 208, with the other ten 0, match run.log 4785. They sum to 372. Line 4800 (add-up) and line 4787 (15205770ae5c, `1_to_12.yes 3`) are correct.
- **Runs table:**
  - dry1: 202 / 3 / 0 / exit 1 (dry1-run.log 5394-5396, 5408), driver a29c4d3d, at 806313b (dry1 line 10).
  - dry2 and logged: 218 / 0 / 0 / 0.
- **dry1 detail:** the "no" lines at dry1 1152, 1161 and 4591 are correct. "the ten tests passed by name" holds: there are 10 by-name passes in dry1. 213 → 219 (dry1 4063, run 4101) and recalc 12 → 18 (dry1 4590, run 4634) are correct.
- **Test-count table:** every count and every line pair is correct (see question 2). The module list for lines 4620-4634 is correct and sums to 219. "556 = 546 + 10 (line 4637)", "lines 4640 to 4645" and "lines 4646 to 4655" are correct.
- **Gate** "lines 1366 and 1367" and **budget** "989576 - 533216 = 456360 (lines 4894 and 4895)" are correct.
- **Sizes table:**
  - 634770, 393748 → 241022 at line 5431.
  - 1260614, 863648 → 396966 at line 5432.
  - 873908, 863424 → 10484 at line 5434.
  - 874744, 873908 → 836 at line 5435.
  - 874744, 863424 → 11320 at line 5436.
  - 240694 / 328 at line 5431.
  - dry1 385430 is at dry1-run.log 5382; 396966 - 385430 = 11536 is correct.
  - The i686 recalc consumer line is 5200 ("1 0 Number(12.0) untouched" at 5199).
- **Rules:**
  - The [C] marks on rules 1, 3, 6 (formula with no value) and 13 match O 6 and M 5.
  - Rules a to c match the code: `<= MAX_FILLED` at diff 1327, `taken` at diff 471-486, the name walk at diff 717.
  - Rule 12's "0.30000000000000004" is at diff 2233.
- **Limits** 1 to 5 correspond to P 4's five items. "15205770ae5c has 3 differ cells" is at run.log 4787.

---

## Points for the planning session

1. **Data tables report the wrong class.** A data table (or array) with empty `<f>` text is classed `Kept("empty_text")`, never `data_table`, and is fed by every edit (book.rs diff 1310 with recalc.rs diff 790). Any workbook holding an Excel data table therefore has the flag set, and the data table's filled cells and their readers made stale, on every edit. Decide whether to correct the class and whether the README gets a stated limit for this.
2. **The name walk's bounds are not the evaluator's.** `feed_all` counts distinct names with one global visited set, while the evaluator counts reads with repetition and real depth. README rule 1 and the docs at diff 124 and 697 claim parity, and the 16/4096 values appear only in a commit message. Correct the wording, or align the walk.
3. **M 10 is not met by every test.** Nine of the 18 recalc tests omit one or more of the four assertions M 10 asks for, and the module doc's "every entry... byte for byte" claim is false for 9 tests. The `IN_SHARED_OR_ARRAY` identity behind limit 1 is not asserted.
4. **Quiet edits on a workbook with no chain are untested** in both emend and emend-calc.
5. **A computed text with a character XML forbids fails the whole write** after the call has reported it written. No limit is stated.
6. **Commit f6e8245's message overclaims.** It says "Every change to the core is behind the feature", but `text_escaped` became `pub(crate)` and `drops()` was added with no `cfg`. Both are binary-neutral (budget 456360).
7. **README corrections:**
   - cite run.log 5444-5446 for 218/0/0, not 5449;
   - fix rule 7's text, or limit 3's reference to it;
   - drop or source the "328 from unified features" cause;
   - list the check's actual inputs;
   - the base row's subject cell is not a subject.
8. **P 1's "outputs as dry run 2 gave them"** holds by comparing the two logs. No run.log line states it.
