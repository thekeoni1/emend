**Independent check: M11 part 3 P4 (specs/0063, rulings K to R)**

Everything below was read from `<scratch>` alone. Diff line numbers are lines of the staged .diff files.

**Overall:** the code does what the rulings ask, and run.log holds every required line. The README's tables, hashes and run.log figures all match their primaries. My disagreements are small ones, in the README and in two code comments:
- 1.9 and 1.10: a stale comment, and two untested sides of the merged-range rule.
- 3.13 to 3.16: README claims with no logged primary.
- 3.17: one overstatement in the README.

**1. Does each code diff do what the spec and rulings say, and nothing else?**

1. **Scope.** Each commit stays in the crate its ruling names.
   - Code 1, code 2, code 5 and code 7 touch only crates/emend-calc (the `diff --git` headers of each diff). run.log:937-942, 980-991, 1008-1013 and 1022-1026 confirm the file lists.
   - Code 3, code 4, code 6 and code 8 touch only tools/calc-survey (diff headers; run.log:995-1006, 1015-1019, 1028-1032).
   - run.log:946-961 shows no file outside the named crate in any of the eight.
   - The doc commit touches ROADMAP.md and specs/0063 alone (doc-3421e2d.stat; run.log:926-930).

2. **Code 1 (K 1, K 2).** It does what K asks.
   - K 1, aggregate document: names SUM, AVERAGE, MIN, MAX and COUNTA, and says SUBTOTAL gives #VALUE! (code1:177-180).
   - K 1, criteria document: an error cell is matched by `<>` (code1:205-206), and the count of cells past those in use is stated (code1:213-216).
   - K 2, the narrowed array check: `read_as_array` is `reference_or_literal || holds_no_reference` (code1:74-110). Name and Structured now pass `reference_or_literal` (code1:117-118).
   - Tests (code1:186-208): `-1`, `2*3` and `(1+2)%` pass. A bare name or table reference is refused as name or table. `Rate*2`, `T[x]+0`, `ABS(-1)`, `-D1` and `-(C1)` stay array_argument.
   - Nothing else changes.

3. **Code 2 (L 3).** It does what L 3 asks.
   - The seven functions are in FUNCTIONS, now 33 entries (code2:349-361).
   - The array places are LARGE/INDEX/ROWS first and MATCH/VLOOKUP second (code2:141-147). ROWS is a choice; ruling M accepted it.
   - `holds_subtotal` defaults to false (code2:43-58). SkipSubtotals reads such a cell as empty (code2:200-232).
   - Class::ALL is one list of 12 and EVERY is gone (code2:70-96). The test pins the order (code2:1282-1316).
   - ROW() and COLUMN() with no own cell are refused as Area (code2:861-864).
   - lookup.rs's binary search and match rules agree with its module document (code2:476-510). I did not check them against Excel; that cannot be decided from the diffs.

4. **Code 3 (L 4, L 5).** It does what L 4 and L 5 ask.
   - The caller gives the own cell, the cells in use and `holds_subtotal` (code3:424-440).
   - The producer reader skips comments (code3:121-127).
   - A refused function is printed only when it is one of the 52, else `other` (code3:361-367).
   - The `by.<set>.<producer>.<outcome>` keys and `first.fn.<NAME>` keys are present (code3:340-375).
   - Shared members are translated, with off-sheet members counted (code3:378-416).

5. **Code 4 (M).** Diagnosis only, under `diag.<set>.`. The plain keys are unchanged (code4 compare.rs hunks: the diag counts are added under the `diag.{set}.` prefix only).

6. **Code 5 (N 4).**
   - Rule: `RowState` has the states Shown (default), Filtered and HiddenByHand (code5:24-44). SkipSubtotals reads a cell as empty when its row is Filtered, or HiddenByHand with 101 to 111 (code5:104-112). `row_state` is forwarded (code5:118-121). The module document's limit is replaced (code5:55-60).
   - Boundaries, worked with A1:A4 = 1, 2, 3, 4 (code5:172-181):
     - Row 1 filtered: 9 and 109 give 9; 3 and 103 give 3.
     - Row 1 hidden by hand: 9 gives 10, 109 gives 9; 3 gives 4, 103 gives 3.
     - Row 4 filtered: 6, 6, 3, 3.
     - Row 4 hidden by hand: 10, 6, 4, 3.
     - Row 5 (just past the area): 10, 10, 4, 4 in both states.
   - All of these are arithmetically correct.
   - Only function numbers 3, 9, 103 and 109 stand for the two sets. Other function numbers are not tested against row states.

7. **Code 6 (N 4, N 5).**
   - Tool: Filtered when the row is hidden and lies within `first..=last` of the first autoFilter's rows (code6:41). That is N 4 as briefed.
   - The three N 5 diag keys are present (code6:540-555).
   - Code 8 later supersedes the filter rule.

8. **Code 7 (O 2).**
   - Rule: in `scalar`, a multi-cell area that the caller says is exactly merged is read at (1, 1), before `locate` (code7:64-76).
   - Single-cell areas are skipped: `(top, left) != (bottom, right)` (code7:72).
   - SkipSubtotals forwards `is_merged` (code7:85-102). Aggregates are unchanged.
   - Boundaries:
     - Exact B2:C3, own cell outside (9,9), inside (3,3) and (2,2), and unknown: all give "m", on the own sheet and on Data (code7:215-219).
     - One more row or column on each of the four sides (B2:C4, B2:D3, B1:C3, A2:C3) gives #VALUE! (code7:221-224).
     - One less: only B2:C2 and B2:B3 are tested, the bottom row and right column removed (code7:226-229). B3:C3 and C2:C3 (top row or left column removed) are not tested.
     - Unknown own cell with B2:C4 is refused as area.
   - The code compares the exact tuple, so the untested sides behave the same. This is a test gap, not a defect.

9. **Code 8 (O 1, O 2 tool side).**
   - Filter answer: Filtered only when `raw.filter_criterion && row > first && row <= last` (code8:45-48).
   - The test (code8:252-271) uses filter rows (2,4) with rows 2, 4 and 5 hidden:
     - Without a filterColumn, all three rows are hidden by hand.
     - With one, row 2 (the filter's first row) is by hand, row 4 (its last) is Filtered, and row 5 (past it) is by hand.
   - That matches O 1.
   - `is_merged` reads `mergeCell` ranges. Exact 1,1,2,2 is true; 1,1,2,3 and 1,1,3,2 are false. `A1:B2*7` agrees (code8:291).
   - Things I could not settle:
     - (a) The two O 1 diag keys are counted per SUBTOTAL **call** (code8:141), while O 1 says per **cell**. A cell with two calls would count twice.
     - (b) `filter_criterion` is read only inside the first autoFilter element (code8:132). `filter_rows` comes from the first autoFilter whose `ref` parses. These could differ if the first autoFilter has no readable ref.
     - (c) The self-closing test `attrs.last() != Some(&b'/')` depends on how `attrs` is sliced, which the diff does not show (for example `<autoFilter ... />` with a space before the slash).
   - Stale comment: code4:119 says the raw part is read "for the diagnosis alone". Since code 6 and code 8, the raw part also feeds `row_state` and `is_merged`, so plain counts depend on it. No later commit corrects the comment.

10. **Size.** The evaluator figure 115962 is the same in dry1 (at 1b68a62) through dry6 and the logged run, although code 5 and code 7 changed emend-calc. That is plausible, because the size consumer's `Cells` uses only the trait defaults, which constant-fold. I cannot verify it from the diffs.

**2. Do the logs contain every line the spec and rulings require?**

1. **Commits.** run.log has the parent chain for all eight code commits and the doc commit (run.log:911-920). It has a "message names ruling" line for each code commit (run.log:944, 994, 1001, 1007, 1014, 1020, 1027, 1033). It has the doc commit's file, sha256 and GN checks (run.log:926-930), and the unsafe, dependency and corpus-name checks (around run.log:962-980).
2. **Message-check controls (P 1, P 2)** are present (run.log:921-925):
   - the ruling P 1 check line itself;
   - the "word: " control passes;
   - two trailers in the last paragraph fail;
   - a Claude-Session line fails;
   - a failing subshell check counts one "no" and the script keeps running.
3. **Gate.** The nine PASS lines are at run.log:1058-1066, with the checks at 1067-1069.
4. **Test counts on both targets:**
   - emend-calc 112 (run.log:1409, 1532);
   - calc-survey 63 (run.log:1607, 1682);
   - refs 58, repair 31 and ref-survey 31 (run.log:1138, 1206, 1246, 1286, 1724, 1766);
   - per-module emend-calc counts (run.log:1767-1774), which sum to 112.
5. **L 5:**
   - part 2 against P3's record (run.log:1878-1919): 20 changed lines, only in f3a462783621 and the totals;
   - P1's totals 320, 354 and 274 (run.log:1923).
6. **O 3:** against dry3 under the three-workbook filter, 77 lines change and 0 fall outside (run.log:2222-2225).
7. **P 3:** part 2 Excel-written cells are 148 read, 148 agree (text 16), 0 differ, 0 refused (run.log:2304-2305).
8. **Q:** first set, other producer, differ 46 (run.log:2306-2307); the sums check is at run.log:2308.
9. **Size lines:** budget 456360 (run.log:2466-2467); parser 24052, evaluator 115962, together 140014, and over refs 140014 against 84934 (run.log:2680-2683).
10. **Summary block** (run.log:2691-2706): 167 as expected, 0 not, 0 FINDING, STOP 0, script exit status 0, 0 home paths. Re-counting the as-expected lines after the driver echo gives 167.
11. **No required line is missing.** The log has no non-ASCII byte, and the driver sha256 at run.log:12 equals sha256sum of m11p3-p4-run.sh.
12. **Dry-run logs agree with rulings M to R:**
    - dry1: 447f6d4b, 2188 lines, 132/0/0, exit 0.
    - dry2: 31ea87c4, 2313 lines, 138/0/0.
    - dry3: eed0e58c, 2549 lines, 149 as expected, 3 not, 1 FINDING, exit 1.
    - dry4: 95adf530, 895 lines, no summary.
    - dry5: 6526057a, 2706 lines, 166 as expected, 1 not (dry5-run.log:2307), exit 1.
    - dry6: 912c7edf, 2706 lines, 167/0/0, exit 0.
    - run.log differs from dry6 only from line 2 on (timestamps and following text). The two drivers differ in two lines each side, the 45 to 46 change.

**3. Does every number and quoted string in draft-README.md appear in a primary?**

What checks out:

1. **sha256 table** (draft-README.md:31-46). Every hash equals sha256sum of the staged file of that name: run.log, compare.txt, proof.txt, tables.awk, the six drivers and the six dry logs. independent-check-1.md is excepted.
2. **Tables** (draft-README.md:91-125). Running `awk -F'\t' -f <scratch>/tables.awk <scratch>/compare.txt` gives byte-identical table rows.
   - Caveat: in tables.awk, "N 3 last digits" is the remainder of `b.equal_at_cached_digits.no` after COUNTIF and SUBTOTAL.
   - The check column is therefore 0 whenever every difference has a b or c key. It does not prove the remainder is last digits.
   - For part 2's 14 cells, the N 3 label rests on ruling N 3 and specs/0062. No d key exists for set part2.
3. **Commit subjects:** the doc commit and codes 1 to 8 match their diffs; P3's record matches run.log:906.
4. **"The logged run"** (draft-README.md:61-66): 2706 lines, 06:59:09Z to 07:09:43Z (run.log:2, 2695), and 167/0/0, STOP 0, exit 0 and 0 home paths (run.log:2691-2706). The citations to lines 1068, 1409, 1532, 1607, 1682 and 2466 all hold.
5. **"The comparison"** (draft-README.md:68-82): 1096 lines (run.log:1870; wc agrees), lines 1875, 1878 and 1923, 77 and 0 (run.log:2223-2225), 148/148/16/0 (run.log:2304-2305), and 46, 807, 137, 260712 and 18 (run.log:2306) are all correct.
6. **compare.txt sha256** at line 1870 is the same 8a0c05ba... in run.log, dry5-run.log and dry6-run.log.
7. **Causes** (draft-README.md:133-153):
   - 91, 88, 1, 1, 1 and part 2's 3 and 1 match the diag b lines (run.log:2287-2320) and compare.txt.
   - 26 and 14 match `c.boolean_number.true/false.yes` (run.log near 2297-2298). minus_26, computed_zero and range.number 40 are in diag e. Function 9, autofilter yes, hidden_rows 1, filter_criterion no, hidden_row_is_filter_first no and band 1e-3_to_1 are in diag f.
   - The four SUM cells match the diag d lines in 80adab651c77 and d8245b84086f, and 16c3be622455 7 and ae7e17525a35 7 match the part 2 b.no lines.
8. **Merged-range paragraph** (draft-README.md:157-166): dry3's diag a lines (dry3-run.log, f3a462783621 lines) give error.value, shape.block, qualified.yes, own row and column not inside, merged_range.yes, cached_cell_top_left.yes and others_empty.yes, each 3. The producer is excel (compare.txt).
9. **Filter paragraph** (draft-README.md:172-179): `f.filter_criterion.no` totals 2 (run.log diag lines). d8245b84086f had `f.autofilter.yes` in dry3. dry3's FINDING is in dry3-run.log, and the swap is in run.log:2226-2275.
10. **Refusals** (draft-README.md:183-184): 4, with 0fbf4e5e3be9 2 and 885819a9642e 2, both other, class array (compare.txt).
11. **Size** (draft-README.md:188-197): 24052, 115962, 104222, +11740, 140014, 84934 and +55080 are at run.log:2680-2683. The same figures appear in dry1, dry2, dry3, dry5 and dry6.
12. **Dry runs** (draft-README.md:252-274): the commits, driver hashes and counts all match the logs. The dry5 "not" line is at dry5-run.log:2307.

Not found in any primary:

13. draft-README.md:11. The base commit's subject, "M11 part 2 close-out: the size paragraph names the refs row's record", is not in any staged primary. run.log names 3c6dc15 without a subject.
14. draft-README.md:138-139. The quoted "whose cause the counts could not determine" is not in any staged primary. Ruling R 2 says "no cause", and specs/0062 is not staged.
15. draft-README.md:262-263. dry4 "with exit 1": dry4-run.log has no exit-status line. The figure follows from the dry4 driver (`|| exit 1` in a bare eval, then `rc=${PIPESTATUS[0]}`), but no log records it.
16. draft-README.md:276-279. "That figure was inferred from the two SUBTOTAL cells changing places and was not read from the output, which said 46" is not in any primary. Rulings P 3 and Q 1 mention only an unrecorded build's figure.
17. Inferred rather than read:
    - draft-README.md:143: "counts TRUE over 40 of those cells". The keys give a boolean criterion, a call of TRUE and 40 number cells in the criteria area. No key says those 40 are the boolean_number cells.
    - draft-README.md:269 overstates: "every shell-text check runs in a subshell". m11p3-p4-run.sh:427 and :436 still use `eval "$COUNT"`. Those evaluate only `same ...` and cannot exit, so P 2 is met in substance, but the sentence as written is not accurate.

Imprecise or incomplete:

18. draft-README.md:56. "echoes itself into its log from line 13": line 13 is the header "# this script, as run:", and the echoed driver starts at line 14 (each dry log).
19. draft-README.md:281. "46 in dry2, dry3, dry5, dry6 and the logged run" leaves out dry1, which also shows `by.first.other.differ 46` (dry1-run.log totals). This is not wrong, just incomplete.
20. draft-README.md:285-287. The list of what the check was given leaves out the doc stat, the drivers, compare.txt, proof.txt and tables.awk, which were also staged.

No other number or quoted string in the README was missing from a primary or disagreed with one.
