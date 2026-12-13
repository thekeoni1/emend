**Independent check: M11 part 3 P3 (specs/0063, rulings G to J)**

Everything was read from <scratch>. Working copies were written only to <scratch>/work: the drivers rebuilt from the logs' echoes. The only command run on the logs and drivers was sha256sum.

**Question 1. Do the three diffs do what the spec and rulings say, and nothing else?**

1. Scope of code 1 (36d1fac): yes.
   - It touches area.rs (doc only), functions.rs and functions/tests.rs (code1-36d1fac.diff lines 1, 15, 59). That is ruling G 1, 2 and 5 and nothing else, as ruling H 2 asks (spec-0063.md line 396).
   - G 2: the sub_area document names 0 rows or columns (code1 lines 10-11), and the ROUND document names `#NUM!` past the largest double (code1 line 39).
   - G 5: the IFERROR document is updated (code1 lines 24-25).
2. ROUND boundary, code 1: correct.
   - `keep > figures.len()` leaves the number unchanged; `keep == figures.len()` gives the parsed 15-digit decimal with the number's sign (code1 lines 47-55).
   - Concrete values from the test (code1 lines 75-78):
     - `ROUND(0.1+0.2,14)` gives 0.3 (keep = -1+1+14 = 14 < 15, rounded).
     - `ROUND(0.1+0.2,15)` gives 0.3 (keep 15 = 15, the decimal).
     - `ROUND(0.1+0.2,16)` gives the double above 0.3 (keep 16 > 15, unchanged).
     - `ROUND(-(0.1+0.2),15)` gives -0.3.
     - 12345678901234.56 at 1 digit: keep = 13+1+1 = 15, so the decimal branch.
   - The 14 case passing (run.log line 1441) shows `figures` holds all 15 figures; trailing zeros are not stripped.
   - Cannot decide from the diff: that `printed` is the signed or unsigned 15-digit text, and that `Value::number(f64::INFINITY)` becomes `#NUM!`. Neither function is in the diff.
3. Scope of code 2 (5aa3fe6): yes.
   - It changes ten files, all in crates/emend-calc (run.log lines 698-707), and no tool (run.log lines 709-710).
   - It holds the bound of ruling H 4 (`Cells::used`, code2 lines 20-28), the nine aggregates (code2 lines 209-226) and the five functions by criteria (code2 lines 1187-1294).
4. The MAX_UNBOUNDED boundary, code 2: correct.
   - The rule is `rows*columns > MAX_UNBOUNDED` in u64 (code2 line 852), with MAX_UNBOUNDED = 100000 (code2 line 808).
   - Tested at 99999, 100000 and 100001 (code2 lines 906-908, 768-773).
   - AND is tested at rows 1:6 = 98304 cells (read) and 1:7 = 114688 cells (refused) (code2 lines 774-779).
   - With the cells in use known, `extent` returns (0, 0) when `last_row < top` or `last_column < left`, and otherwise `min(last, bottom) - top + 1` (code2 lines 843-848). The C3:E8 test checks rows 2, 3, 4, 7, 8, 9 and columns 2, 3, 4, 6 (code2 lines 881-890).
5. Other boundaries in code 2: correct.
   - LARGE: `k < 1 || k > len` gives `#NUM!` after rounding k up (code2 lines 389-393). Tested at k = 0, 1, 4, 5, 0.5, 2.1 and 4.01 (code2 lines 621-630).
   - SUBTOTAL: the function number is truncated, then 101..=111 has 100 taken off, then it must be in 1..=11 (code2 lines 434-444). Tested at 0, 1, 11, 12, 100, 101, 111, 112 and 9.9 (code2 lines 658-675).
   - Argument counts: SUMIFS 3..255 and odd, COUNTIFS 2..254 and even (code2 lines 1552-1554, 1595-1600). Tested at fewest-1, fewest, fewest+1, most-1, most and most+1 for every function (code2 lines 717-746).
   - Cells past those in use: `count += shape - rows*columns` (code2 lines 1284-1287). Checked with `COUNTIF(A:A,"=")`. Column A is in use to row 8 and A7 is empty, so 1 inside plus 1048576-8 past gives 1048576-7, as the test expects (code2 line 1430).
6. One-pass reading (ruling H 5): followed.
   - SUM, AVERAGE, MIN, MAX, COUNTA, RANK and SUBTOTAL go through `each` (code2 lines 73-93).
   - LARGE keeps its numbers in a `Vec` (code2 line 376).
   - SUMPRODUCT (code2 lines 495-514) and the criteria functions (code2 lines 1256-1281) read their areas side by side.
   - AND now reads through the bound (code2 lines 1636-1671).
7. Doc against code: one statement is too broad, with no effect at f3051e1.
   - The aggregate document says an empty value given by a function "is skipped by every aggregate" (code2 lines 182-183).
   - That holds for SUM, AVERAGE, MIN and MAX (code2 line 306) and for COUNTA (code2 line 361).
   - SUBTOTAL gives `#VALUE!` for any argument that is not an area (code2 lines 462-464), which its own rule also states (code2 lines 192-193).
   - LARGE turns a non-area first argument into a number with `to_number` (code2 line 383). For an empty value that presumably gives 0 rather than skipping it; I cannot confirm, because `to_number` is not in the diff.
   - After code 3, a call in LARGE's first argument is refused as array_argument (code3 lines 48-58), so the LARGE path cannot be reached. The SUBTOTAL wording conflict remains. Neither case is tested.
8. Doc wording, criteria (minor). "An error cell matches nothing else" (code2 line 967) reads against the code: an error cell is matched by every `<>` criterion and by `<>` alone (code2 lines 1103-1104, 1108, 1113, 1119, 1094). Rule 8 at code2 line 961 says so, so the meaning is recoverable, but the sentence is loose.
9. Commit messages against the code: they match.
   - Code 2's message gives test counts aggregate 11, criteria 8 and area 1 more (msg-5aa3fe6.txt line 22). The test functions number 11 (code2 lines 564-780), 8 (code2 lines 1347-1498) and 1 (code2 lines 873-912).
   - The SUM-to-NOPE renames (code2 lines 1740-1799) are only test-fixture changes forced by SUM joining the set. The offset change 6 to 7 at code2 line 1777 follows from NOPE being one character longer than SUM.
10. Scope of code 3 (f3051e1): ruling I 1 to 3 alone.
    - It changes six files in crates/emend-calc (run.log lines 735-740).
    - I 1: the array_argument check runs at call time, after the argument count (code3 lines 47-58). `reference_or_literal` uses its own stack, not recursion (code3 lines 70-88). The class is in EVERY, not ALL (code3 lines 23-31). It is tested with the own cell unknown and known, for SUMPRODUCT and LARGE (code3 lines 131-164).
    - I 2: a text cell is read as a number only under `=` and `<>` (code3 line 191). Tests at, below and above the value: `">1.999"` and `"<2.001"`, and the text "5" against `">0"`, `"=5"`, `"<>5"` and `">=5"` (code3 lines 220-233).
    - I 3: the SUBTOTAL limit now names filtered rows (code3 lines 115-119).
    - The narrower rule was not implemented, as ruling J 2 says.
11. Points I cannot decide: whether these follow ruling I 1's intent.
    - `reference_or_literal` accepts only Reference, Number, Text, Boolean, Error, Group and a range-only Chain (code3 lines 74-84).
    - So a defined name, a table reference, an array constant, a prefixed literal such as `-1` (if the parser keeps it as a prefix) and a reference-giving function used in a range (`INDEX(...):A9`) are all refused as array_argument when SUMPRODUCT or LARGE's first argument holds them.
    - Before code 3 they were refused under name, table or array, or evaluated. This moves some refusal counts between classes in P4 and part 5.
    - It is safe, and the ruling's wording ("anything but a reference ...") permits it. Whether a name counts as "a reference" is planning's call.
12. Ruling H 4 says "a loop over more than a stated number of cells is refused". The code applies the limit per area (code2 lines 852-856), and the module document says so (code2 lines 795-798). So SUMPRODUCT with two 100000-cell areas, or SUM with 255 such areas, still reads well over 100000 cells when the cells in use are unknown. It matches the document; whether "a loop" means per area is a reading I cannot settle.
13. No defect found in the wildcard matcher (code2 lines 1153-1184), the criterion parsing order (code2 lines 1050-1085), or the SUMIF sum-area corner via `sub_area` (code2 lines 1224-1231). The tests cover each: code2 lines 1386-1409, 1448-1467 and 1455-1456.

**Question 2. Do the logs contain every line the spec and rulings require?**

1. The commits' checks are all present.
   - The parent chain: run.log lines 674-677.
   - The base is an ancestor: line 678.
   - Messages are ASCII and end with the Co-Authored-By line: line 679.
   - Doc commit, two files with the brief's sha256 and rule GN: lines 683-685.
   - Code 1's files and ruling G: lines 690, 696.
   - Code 2's files and ruling H: lines 708, 733.
   - Code 3's files and ruling I: lines 741-742.
   - No tool change: line 710.
   - Depends on emend with refs alone: line 714.
   - No unsafe: line 717.
   - No recursion: lines 730, 732.
   - No U+2014 and no non-ASCII byte: line 758.
2. The gate's nine PASS: run.log lines 762-770, with the counted check at line 772.
3. Tests on both targets: host and i686 for refs, repair, emend-calc, calc-survey and ref-survey (run.log lines 842 to 1428). Per module "on each target": lines 1429-1435. 22 named tests on both targets: lines 1436-1457, including the new array test at line 1451.
4. The parser's proof: lines 1508-1510, and the same bytes as its record at line 1512.
5. Part 2's comparison: producers 17/17/5 (lines 1522-1523); the counts with the three areas refused (lines 1524-1525); the same bytes as its record (line 1527).
6. The core's budget, 456360 and unchanged: lines 1599-1600.
7. The refusal keys, including array_argument: lines 743-757.
8. Section bytes beside 80586: lines 1809-1811.
9. The end counts: 114 / 0 / 0 / STOP 0 / yes (lines 1819-1824), exit 0 (line 1833), 0 home paths (line 1834).
10. dry1-run.log and dry2-run.log carry the same summary lines:
    - dry1: lines 1794-1797, 1808, 1809.
    - dry2: lines 1819-1822, 1833, 1834.
    - Both compare.txt hashes equal the logged run's: dry1 line 1494, dry2 line 1519.
11. Two notes:
    - The section-bytes header cites "ruling G 5" (run.log line 1601), but specs/0063's ruling G 5 is about IFERROR (spec-0063.md lines 387-389). It probably refers to another spec's ruling G 5; I cannot place it.
    - Ruling I 5 limits dry2's driver changes to "the new commit, its test counts and the new key alone" (rulings-I-J.md line 11). The driver diff also adds one named test (m11p3-p3-run.sh line 305 against dry1 line 295). That is outside the strict wording, though the report states it.

**Question 3. Does every number, hash and quoted string in draft-report.md appear in a primary at the line it cites?**

All seven sha256 values match the staged files I hashed. compare.txt and proof.txt match run.log lines 1519 and 1479. Rebuilding dry1's driver from its log echo gives 88c8beb0... exactly; rebuilding from run.log and dry2-run.log gives 8f5557dd.... The drivers differ in 48 diff lines, as the report says. Every log line the report cites holds what it says, except these mismatches:

1. draft-report.md line 12: the subject of the base commit, "M11 part 2 close-out: the size paragraph names the refs row's record", appears in no primary. 3c6dc15 itself is at run.log line 678 and in the driver's BASE.
2. draft-report.md line 99: the figure 104638 is cited to line 1811, but run.log line 1811 holds only 128274. 104638 is at spec-0063.md line 363.
3. draft-report.md line 97: the column is headed "Part 3 P2's record", but run.log line 1809 labels the parser's 24052 as "part 2 P2's record". The figure 24052 itself is right, and also appears at spec-0063.md line 361.
4. draft-report.md lines 57-59: "line 12 gives its sha256 ... and the lines after it give its text, each prefixed". Line 13 (dry1-run.log) is the header "# this script, as run:"; the driver text starts at line 14.
5. draft-report.md line 134: the quoted `LARGE(x,2.1)` is not in any primary. The module document says `LARGE(x,1.2)` is the second largest (code2 line 186); the test has `LARGE(C1:C4,2.1)` (code2 line 628).
6. draft-report.md line 123 claims the module documents hold all 18 rules. Rule 17, that cells past those in use are counted when every criterion matches an empty cell, is not in either module document in the diffs. It is in msg-5aa3fe6.txt line 16, a code comment (code2 lines 1282-1283) and a test (code2 line 1430).
7. Not in any primary I was given:
   - draft-report.md line 7: the date 2026-12-13 for rulings I and J. rulings-I-J.md carries no date.
   - draft-report.md lines 40-46: the generator script and its use of `git rev-parse`.
   - draft-report.md line 56: the scratch copy of dry1's driver.
   - draft-report.md lines 116-117: the content of the proposed narrower rule, "also accept an argument that holds no reference at all".
   - draft-report.md line 32: the independent-check-1.md row.
8. draft-report.md lines 125-126 call rules 1 to 17 "the implementing session's choices, accepted ... in ruling I 4". Ruling I 4 speaks of "[C] ones" (rulings-I-J.md line 10). The [C] markings are not in any primary, so the mapping cannot be checked. Rule 1 also sits beside the "As Microsoft's documentation ... states" list (code2 lines 134-144), not in the "Choices" list.

No privacy concern: the staged files hold no cell contents and no home paths (run.log line 1834).

Summary 1: Partly. The diffs stay in scope and every boundary checked is correct; the open points are one doc sentence that is too broad (no effect at f3051e1), one loose doc sentence, and a class-precedence question I cannot settle.
Summary 2: Yes. Every required line is present; the "ruling G 5" label is unexplained, and the driver adds one named test beyond ruling I 5's wording.
Summary 3: Partly. All hashes and almost all numbers match; there are four citation or label mismatches (items 1-4), one wrongly quoted string (item 5), one rule not in the documents (item 6), and several statements with no primary.
