**Independent check of M11 part 3 P2.** I judged from the files in `<scratch>` only.

**1. Does the diff do what the spec, the brief and the rulings say and nothing else?**

**PARTLY.** Everything the spec, the brief and the rulings ask for is there, and there is no scope creep. The answer is not YES because I found one small case where the code disagrees with its own module document (item g), and two minor points (items h and i).

What matches:
- **Scope.** The code commit touches seven files, all in `crates/emend-calc` (run.log 647-656). The doc commit touches ROADMAP.md and specs/0063 alone. spec-0063.md hashes to 54af67e7..., the brief's hash.
- **Dependencies and unsafe.** emend with `refs` is the only dependency (run.log 659-660). The only mention of unsafe is `#![forbid(unsafe_code)]` (code.diff 1976; run.log 662-663).
- **The Cells trait** grows by `own_cell` alone, with a default of `None` (code.diff 129-135). calc-survey builds unchanged (run.log 1348-1350).
- **Areas** are read cell by cell. `Area` holds corners only, and `value()` asks the caller for one cell at a time (code.diff 696-726). `and_area` loops over each cell (code.diff 1220-1240).
- **Implicit intersection** in `locate()` (code.diff 731-758) matches the area.rs module document (code.diff 590-604) in every case: one cell, one column, one row, any other area, an array, and "whatever sheet".
- **The range operator.** `range()` (code.diff 393-405) matches eval.rs's document (code.diff 50-55). Union and intersection are still refused at the chain (code.diff 487-491).
- **Lazy IF, IFERROR and CHOOSE.** `call()` pushes the first argument alone; the branch is pushed only when taken (code.diff 501-536, 322-361).
- **The twelve functions** and their limits are in `FUNCTIONS` (code.diff 1077-1090). IF is 2 to 3, matching its document.
- **Refusal keys of D 6.** Function and argument_count keep the name; name, table, array, cell_refused, union and intersection are all present. Area is refused only when the own cell is unknown. RangeOperator is kept but never given, as its document says.
- **No recursion.** Calls go on the heap task stack. run.log 673-676 checks that nothing re-enters `eval_one` or `evaluate`, and I found no recursive helper by reading.
- **Module documents for the uncertain rules.** Every rule named in brief point 4 has a bullet in functions.rs (code.diff 1036-1068).

Function by function, the code agrees with its document for TRUE, FALSE, NA, NOT, ISNUMBER, ABS, MOD, AND, IF, IFERROR and CHOOSE. That covers: MOD's divisor sign and `MOD(-1E-20,1)`; AND's missing-is-FALSE, empty-value skipped, first error and no-logical `#VALUE!`; IF's FALSE with 2 arguments and empty branch 0; IFERROR's missing first argument 0; CHOOSE's truncation and arithmetic coercion.

Discrepancies:

a. **ROUND disagrees with its own document at exactly 15 digits.** The document (code.diff 1048-1050) says the number is first rounded to 15 significant digits, and that only "a rounding to more digits than 15 significant gives the number unchanged". The code returns `n` unchanged when `keep >= figures.len()`, and `figures.len()` is 15 (code.diff 1270-1272). So at exactly 15 kept digits the 15-digit rounding is skipped and the raw double is returned.
   - Example: `ROUND(0.1+0.2,15)` gives 0.30000000000000004, not 0.3.
   - The check should be `>` to match the text, or the text should say "15 or more".

b. **ROUND overflow to `#NUM!` is not in the document.** The behaviour exists and has a test (code.diff 1569-1570).

c. **`Refusal` is a public API change outside the trait.** It lost `Copy` and gained a public field `function` (code.diff 214-227). D 6 implies this, since the name must be kept, and the tool compiled. But D 3's "grown only with defaults" covers the trait only, and this change is not stated anywhere in the spec text.

d. **Refusal order is now different from part 2's.** A refused cell is found when its value is used, not when its reference is reached. So `A1+Rate`, with A1 refused, is now refused as `name` where part 2 gave `cell_refused`. This is documented in eval.rs (code.diff 73-74) and compare.txt is unchanged, but it is a semantic change to part 2's rule that the spec does not name.

e. **The `Refusal::function` document describes future behaviour.** It says "a count prints it only when it is a listed function" (code.diff 222-224). No count prints names yet; that is P4's work under ruling E 5.

f. **`sub_area` returns `None` for 0 rows or 0 columns**, which its document does not mention (code.diff 803-806).

g. **IFERROR is asymmetric.** A kept first argument is reduced to one value, but an alternative that is a reference stays an area. This is consistent with the documents and the tests (code.diff 1952), but no document says it outright.

h. **The driver's origin is worded differently from the brief.** Brief point 6 says "built from part 2 P2's and P3's". The driver header (run.log 16-19) says part 2 P2's plus "part 3 P1's comparison section". Planning read this under ruling E without objection.

**2. Do the logs contain every line the brief and rulings require?**

**YES.**
- **What part 2 P2's driver printed.** All its section headings are kept in the same order. The only addition is the comparison section. Where a printed line changed, it gained the 60882 figure.
- **Per-module test counts** are at run.log 1307-1311 (17, 31, 6, 15 and 10, totalling 79), on both targets.
- **Named tests** cover each refusal class, the stack, implicit intersection on a row and on a column, and the range operator (run.log 1312-1331).
- **Part 2's comparison** is compared with `records/logs/m11p2-p3/compare.txt` (run.log 1400-1401). I confirmed compare.txt and p2-compare.txt are byte-equal with cmp. The counts are 260730 read, 260727 evaluated, 3 refused, all area (run.log 1398-1399).
- **The parser's proof** is at run.log 1382-1386. I confirmed proof.txt and p1-proof.txt are byte-equal with cmp.
- **The core's budget** is 456360 (run.log 1473-1474).
- **The evaluator's section bytes** are 80586 beside 60882, difference 19704 (run.log 1680). The pair 104638 is at line 1681.
- **The driver.** The logged run's driver hashes to 726415e3... (run.log 12; matches the file), as ruling F names. The script echoed in run.log equals m11p3-p2-run.sh. run.log differs from dry2 only in the start time and free space.
- **The two drivers** differ at line 81 alone, the BASE constant, as ruling E 1 allows. The new BASE, 3c6dc15cb7da..., equals the hash in commits.txt.
- **Summaries.**

| Log | As expected | Not | FINDING | STOP | Exit | Home paths |
|---|---|---|---|---|---|---|
| run.log | 102 | 0 | 0 | 0 | 0 | 0 |
| dry2 | 102 | 0 | 0 | 0 | 0 | 0 |
| dry1 | 101 | 1 | 0 | 0 | 1 | 0 |

- All three logs are ASCII alone.

**3. Does every number, name and quoted string in the draft report appear in a primary?**

**PARTLY.**

What checks out:
- **Hashes.** sha256sum matches every hash in the Files table: run.log 72165c9b, compare.txt b156c3c1, proof.txt fba4668d, run.sh 726415e3, run-dry1.sh dcb7b39f, dry1 07dfd0e1, dry2 bb604f8a. The p2 driver prefix 884856eb also matches.
- **Cited lines** all hold what the draft says: 12, 643-645, 654, 656, 660, 663, 674, 676, 692, 762-1306, 1307-1311, 1310, 1382, 1386, 1397, 1399, 1401, 1473-1474, 1674, 1678, 1679-1681, 1689-1704, and dry1 638-639. The start and end times match.
- **Size table arithmetic** is correct: 417800 - 393748 = 24052; 498386 - 417800 = 80586; 80586 - 60882 = 19704; 498386 - 393748 = 104638.
- **"functions 16"** is in commits.txt; the log counts 15.
- **NOT, TRUE, FALSE, ABS, MOD and ROUND** are correctly named as uncalled by Excel-written cells (p3-p1-record-README 89-97).
- **Commit subjects** match commits.txt and run.log.

Discrepancies:

a. **Ruling D is in the tree.** The draft's first paragraph says rulings D, E and F were "given ... by message and drafted outside the tree". Ruling D is committed in specs/0063 at 3da4494 (code.diff 2086-2117). Only E and F are outside the tree (rulings.md).

b. **Rule 12's "`_xlfn.` names included"** is in no module document. functions.rs says only that a name with a qualifier (`[1]!F(...)`) is refused (code.diff 998-999). The `_xlfn.IFS` test (code.diff 1724) does not show that `_xlfn.` is treated as a qualifier. IFS is outside the set and would be refused anyway.

c. **Rule 1 (ROUND) leaves out** "one to fewer than the first gives 0" (code.diff 1050-1051). It also carries over the document's "more than 15" wording, which the code does not follow at exactly 15 (Q1 a).

d. **Rule 11's "the name compared case ignored"** comes from the doc comment of the private `same_sheet` function (code.diff 841-843), not from a module document. The draft says the rules are "written in the module documents".

e. **Two items cannot be verified from here.**
   - The draft says the twelve rules are "the twelve chosen rules" of ruling E 3. The stop report is not here, so I cannot confirm the list is the same twelve. Rules 1 to 9 correspond to functions.rs's bullets, and rules 10 to 12 to eval.rs and area.rs.
   - The Files row for independent-check-1.md has "(in the commit message)" instead of a hash.

f. **Not quite verifiable.** "The outputs are ... copied unchanged" holds only to the extent that compare.txt's and proof.txt's hashes equal those printed in run.log (lines 1353 and 1393), which they do.

**Privacy**

No concern. The logs and outputs hold only 12-hex workbook ids, keys and counts. compare.txt's 24 unusual lines are gap keys with ranges in their names, still ids, keys and counts. The draft holds listed function names, fictional test formulas and counts only. I found no file name, sheet name, cell address, formula text or cell value from the corpus, no unmasked home path, and no non-ASCII byte. The one `$HOME/emend-testing/corpus` at run.log 74 is the script's variable, not a resolved path.

**Process note:** to compare the script echoed in run.log against the driver, I wrote one temporary file, `<scratch>/echo.sh`, in the scratchpad's parent directory. That was outside the files I was told to read, though I modified nothing in the check directory.
