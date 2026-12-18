# Independent check, specs/0070 P2

A fresh subagent was given only the files below, in one directory, and
the three questions of CLAUDE.md's "Independent check before
reporting". It was told to name no absolute path. Its answer follows
verbatim, but for one substitution: it wrote three strings with HTML
entities (`&gt;=2023-04-01`, `&lt;&gt;Cabbage` and `&lt;phase&gt;`),
given here as the characters they stand for. The answer as given here
has sha256 78915b58520b3317534c884af50bfc41c0582643a688273c153f93a3122606b2.

| File given | sha256 |
|---|---|
| spec-0070.md | 216477d188a8f6260e17c2df2501a0e3b8db11d143ffc6820d3fff734157529e |
| ruling-G-word.md | 67f1209ffecb0878cba9509a0c02d709ab29e3cc48e1e2151ea7f91406391c43 |
| diff-955d3b0-14ab172.patch | aa4901c29d1d399115a2d115299121e7567565709e07f1363b131e654c481c65 |
| run.log | 6a475671f44b37d606f0af3ea97a539a12464d25ce2c192f336f401063d1b8c4 |
| dry1-run.log | f9f3a94bfd82b7f2b89b57ee71fae92c5aa6314e61ad086c73abbf806ac220a7 |
| gate.log | ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7 |
| rule-table.md | a23ceeda935c40d4b228001e9b8a33e522f73a6b3d570fb30b41ffa2bc196f04 |
| README-draft.md | c79f4f0e2423cc28e4091cdc436eeabb21ff70f36c0ed189c8de16e95eff0a44 |

spec-0070.md is specs/0070 at 955d3b0 (ruling F). ruling-G-word.md is
planning's message giving ruling G. The diff is `git diff 955d3b0
14ab172`. README-draft.md is the README before the check's fixes.

---

## Independent check: specs/0070 P2 (the five database functions), diff 955d3b0..14ab172

### 1. Does the diff do what the spec (Database (P2), rulings E/F, and ruling G) says, and nothing else?

**YES, with three notes.**

Where these line numbers point:
- Patch line N is line N-150 of database.rs.
- database/tests.rs line numbers are the file's own. They match the rule-table.md citations, which I checked one by one: 99, 119, 131, 133, 143, 176, 186, 194, 207, 225, 254, 266, 289, 319, 348, 368, 375, 388, 436, 457.

**Scope.** The diff touches ten files (diff-955d3b0-14ab172.patch).
- database.rs and database/tests.rs are new.
- eval.rs gains `mod database`, the class `ComputedCriterion` appended last with `ALL` at 21, and the array places for arguments 0 and 2 of the five.
- criteria.rs makes `Op`, `Criterion`, `from_value` and `matches` `pub(crate)` and adds `database_condition`. It changes no existing logic.
- functions.rs adds the five as 3-to-3 entries (141), the enum variants and the dispatch.
- The 20-to-21 and 136-to-141 asserts change in dates/tests.rs, functions/tests.rs, lookup/tests.rs and eval/tests.rs.
- graph/tests.rs gets one new test.

No core file, manifest or tool changes. Ruling G orders no code change, and none was made. I found nothing outside the scope.

**Against the spec and ruling F:**
- **The field:** a name matched without case, or a position from 1, truncated. 0, out of range, not found, or the empty text gives `#VALUE!`. A logical gives `#VALUE!` and an error is returned. With no field, DCOUNT counts records and the other four give `#VALUE!` (database.rs 99-121).
- **Conditions:** read by `SUMIF`'s reader. The bare-text prefix and the exact `=text` are marked [C] in the module doc (lines 41-43; criteria.rs `database_condition`), as F 4 asks. Cells in a row are ANDed and rows are ORed. An empty cell or empty text is no condition, and an empty row takes every record (database.rs 303-331).
- **F 5:** a criteria area with fewer than 2 rows gives `#VALUE!` (database.rs 127-129).
- **F 3:** a header that is no field, or is empty, with a condition under it is refused as `computed_criterion` at the criteria token. With no condition under it, the column takes no part (database.rs 303-324).
- **F 6:** DCOUNT with a field skips an error. The other four return the first error by record (database.rs 186).
- **None taken:** DAVERAGE gives `#DIV/0!` and the others give 0.
- **Cost:** reads are bounded by rows and columns in use. DCOUNT counts the rows past the rows in use by arithmetic.
- **Graph:** the edges come from the existing array-place handling, and the graph test asserts precedents [1, 2, 3, 4, 5].
- **F 9:** 1E308 and -1E308 are tested in the field for each of the five (database/tests.rs 133).

**Test values worked by hand from the grid (database/tests.rs 12-25).** Every assert agrees with my arithmetic. Some examples:
- Fruit Qty gives 60/20/3/30/10, and Date 135030/45010/3/45020/45000.
- The `headers()` grid gives 11, 33, 22, 55 and 50.
- Conditions give 1, 1, 2, 3, 3, 4, 5, 1; the wildcards give 1, 1, 1.
- `>=2023-04-01` (serial 45017) gives 3.
- Prefix "A" gives 3, "ap" gives 2, "=A" gives 0.
- OR/AND gives 90 and 50; the field named twice gives 90.
- Price over all records gives DIV0, DIV0, 2, DIV0, DIV0; with `<>Cabbage` it gives 4, 2, 2, 2.5, 1.5.
- The names Base/Crit give 11, 5.5, 2, 10, 1.
- Whole columns: 1048576-7 = 1048569, 6+1048569 = 1048575, and 3+1048569 = 1048572.
- The token offsets 14, 5, 13 and 2 are right.

There are 19 `#[test]` functions, which matches "eval::database ran 19" in run.log 1173.

**Notes:**

- **(a) Array places versus the spec's wording.** The spec says anything other than an area, name or table reference "is refused as `array_argument`". The code does something else in two cases:
  - A written value gives `#VALUE!` and a written error is returned (database.rs 213-219; tests 424-428).
  - An array literal is refused as `array` (test 420-422).

  rule-table.md attributes this to the note's item 11, which ruling F 7 accepts. I cannot read the design note, so that link rests on rule-table.md alone.

- **(b) Ruling F 9's "plan of 20" cannot be checked here.** It is accepted "with item 5's case added". There are 19 database tests plus 1 graph test. Without the note I cannot confirm what the 20 were.

- **(c) Ruling G 3 is inaccurate against the code. This is a disagreement for planning.** G 3 says "a row with no condition (or an area past its rows in use) takes every record before a later row is read, while a computed criterion or an unread date text in an EARLIER row is refused."
  - That holds for an empty row: rows are read in order (database.rs 297-333).
  - It does not hold for an area past its rows in use. That check is at database.rs 287-290, before any row is read, so it returns `All` even when an earlier row holds a computed criterion or an unread date text. Those are then not refused.
  - The value is still right, since Excel ORs in the empty row. But the sentence G 3 asks P3 to write into the module doc, and its "test of both orders", would be wrong for the area case as worded.

### 2. Do the logs contain every line the spec and rulings require?

**YES.**

**Gate:**
- run.log 616-624: the nine PASS lines.
- 625-626: exit 0 and the nine-PASS check.
- gate.log 1-10: the same nine PASS lines and `exit 0`.

**Code checks:**
- 631: emend-calc depends on emend alone.
- 597: the core, the manifests and the lock file are untouched.
- 604: the one mention of unsafe.

**Tests on both targets:**
- Host: emend-calc 342, calc-survey 130, ref-survey 31 (985, 1126, 1168).
- i686-unknown-linux-musl: the same three (1541, 1682, 1724).
- By module: eval::database 19 (1173, 1729), graph 18 (1185, 1741), eval::criteria 11 (1172, 1728).

**Counts:** 141 functions and 21 classes (607-610). The FUNCTIONS length test passes on both targets (762, 1316).

**Core budget:** 989560 - 533216 = 456344, unchanged (1815-1816).

**Counts over the 39 against the record:** 39 workbooks (1856). The written-by-Excel and all rows (1857-1858) equal the record's (1859-1864).

**Counts against P1's logged output:**
- The base is d3f3eaa5... (1866-1868).
- The fresh output gains the five's 40 lines (1870-1912), each 0 or unproven (1914).
- There are 0 workbook lines (1913), and no workbook calls one of the five (1923).
- With the five's and the new class's lines taken out, 0 lines changed (1924-1926), and the rest equals the base byte for byte (1927-1928).

**The new class:** 6 lines, each a total of 0 (1916-1922).

**Ruling E 3's label** reads "for the five" (1871). The controls are present (1929-1935).

**Summary:** 111 as expected, 0 not, 0 FINDING, exit 0, 0 home paths (1937-1944).

**dry1-run.log** matches what ruling G 1 states: 1944 lines, sha256 f9f3a94b..., 111/0/0, 0 home paths (1937-1944).

### 3. Does every number and quoted string in README-draft.md appear in a primary?

**PARTLY.** Most figures check against the primaries:
- All sha256 values except the design note's. I recomputed run.log, dry1-run.log, gate.log and rule-table.md; they equal the README's figures, and the driver's equals run.log 13.
- Every run.log line citation except the one in item 2 below.
- The start and end times, and 1990 + 40 + 6 = 2036 (1990 is from ruling-G-word.md line 4).
- My own comparison agrees with the README's claim that the logged and dry logs are equal once times and timings are masked and the lines sorted. After masking, the only difference is the free-space figure (lines 699 and 830).

These do not check, or are wrong:

1. **README 30-33, 41 and 70 (the drivers' names). This one is wrong, or at least unsupported.** The README says the logged run's file m12p3-p2-run.sh is a byte copy of the dry run's driver m12p3-p2-run-dry1.sh. But dry1-run.log line 11 shows the dry run was also invoked as `<phase>/scripts/m12p3-p2-run.sh run 14ab172`, the same as run.log 11. No log names m12p3-p2-run-dry1.sh. The equal sha256 (line 13 in both logs) supports the content being identical. It does not support the names, or the "changed only in its name" account.
2. **README 114-115.** "5 x 7 total lines and 5 function lines (line 1871)": that text is on run.log 1870. Line 1871 is the as-expected line.
3. **README 29-30.** "Ruling G item 2 gave the word for the logged run: 14ab172, with the dry run's driver changed only in its name": item 2 names no commit (item 1 gives 14ab172). Item 2 also says "and what a logged run must change", which the README leaves out.
4. **README 47-55.** What changed from P1's driver (the listed constants, "two added checks" at 587 and 601) cannot be checked, because P1's driver is not among the primaries. Only the header claim (run.log 16-18) and the controls naming DCOUNTA and DSUMX (1929) check.
5. **README 49.** "for the 6": the spec (ruling E 3) quotes the label as "the 6", not "for the 6".
6. **README 42.** The design note's full sha256 bf773ad1a1755b89...: only the prefix bf773ad1... appears (spec ruling F). The note is not a primary here.
7. **README 58-59.** "Its sha256 is that of P1's gate.log": P1's gate.log is not a primary, so this cannot be checked.
8. **README 61-62.** "written before the code commit's message", and that rule-table.md is the table from the stop report: this cannot be checked.
9. **README 144-147.** The contents given for notes (a), (b) and (c) are not in ruling-G-word.md, which says only that they "are accepted as written". The stop report is not a primary. The tests are consistent with them: database/tests.rs 380 (C1), 429-432 (names that carry a sheet) and 311-315 (an area past its rows in use).
10. **README 136-140.** This repeats ruling G 3 faithfully, but G 3's clause on "an area past its rows in use" contradicts database.rs 287-290 (see note (c) under question 1).
11. **README 156.** "docs/calculation.md" appears in no primary.
12. **README 103-104.** "eval::criteria 11, unchanged": 11 is at run.log 1172 and 1728. "Unchanged" is inferred from line 601 (the criteria test file did not change), not printed as a count comparison. This is minor.
