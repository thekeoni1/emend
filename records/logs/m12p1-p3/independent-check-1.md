# specs/0068 P3: independent check 1

A fresh subagent, given only these files in a directory outside the
repository, and none of the conversation: the spec at 69c7dda (spec.md),
planning's ruling I as its message gives it (ruling-i.md), the diff from
4983987 to c786015 (diff.patch), the design note, the logged run's log
and both dry runs' logs, both drivers, the logged run's comparison
output (compare-logged.txt) and the draft of this record's README. It
was asked the three questions of CLAUDE.md's independent check. Its
answer follows verbatim (sha256 of the answer text, from the line after
the rule below to the end: 31c530b6b9e5068e919b59c1259060e7b7e19c2c7c3030ff6266888e9280b68f).

---
1. **YES**, with small departures, none of which changes a result.

- **The carry is tests alone.** diff.patch 89-220 touches only `crates/emend-calc/src/eval/math/tests.rs` (hunk `@@ -250,3 +250,127 @@`, 124 lines added, none removed). run.log 699-700 shows numstat `124 0`, and run.log 698 shows the carry holds that one file. It covers what ruling F 1 asks for:
  - the 14 functions times 6 kinds of first argument, by reference and written (diff 132-191);
  - ROUNDUP past the largest double, with ROUNDDOWN and TRUNC unable to pass it (diff 193-214);
  - SUMSQ refused over an unbounded area (diff 216-220).
- **The tags commit changes only the tag field.** run.log 704-822 shows the diff of 413d090 to 3658172. Every removed case line has tag `-`. Each added line differs only in field 5. There are 53 of each (check at 822; driver lines 293-295). The commit holds the case file alone (run.log 704; ruling I's "the cases file alone").
  - The header comment and the `# tags:` line also change (run.log 706-710). That is needed for the new tags to parse (diff 1047-1049 rejects a tag the header does not list), but strictly it goes beyond "the tag field".
  - The driver's check compares fields 1-4 only (`cut -f1-4`, driver 294). It does not itself prove each added line has exactly five fields. `parse` enforces that (diff 1009-1011), and the file test passed on both targets (run.log 1186, 1690).
- **The SUBTOTAL fix.** diff 43-58: function number 2 (and 102 through the same `plain` match) now returns `#VALUE!` for any argument that is not an area, and otherwise calls `count(&args[1..], at, &mut SkipSubtotals(cells, by_hand))`. That is COUNT's own code, so an error cell is skipped. `Kind::Count` is removed (diff 27-41). The test is at diff 63-88: SUBTOTAL 2, SUBTOTAL 102 and COUNT give 2 over [1, #N/A, "x", 2, TRUE]; 3 and 103 give 5; 9 still returns #N/A.
  - Test gaps: nothing tells 2 from 102 (rows hidden by hand), and nothing checks that 2 still skips a nested SUBTOTAL.
  - `by_hand` and the 3/103 branch are context the diff does not show. I could not confirm that 102 hides rows by hand the way 103 does.
- **emend-calc and the core are otherwise untouched.** Under crates, only math/tests.rs, aggregate.rs and aggregate/tests.rs change. The core, the manifests, the lock file and the other tools are untouched (run.log 824-828). `emend-calc` depends on emend alone (run.log 853-856). The only `unsafe` is `forbid` (run.log 829-831). harness.rs changes visibility only (diff 1638-1677). main.rs adds the modes and usage text only (diff 1678-1784).
- **The cases module against the note.**
  - Generator: diff 1105-1166 builds the workbook with `Package::new` and one replaced sheet part. Cases cache `stale` with t="str", controls cache 999, and it refuses if the template has `fullCalcOnLoad` (1156). This matches note section 1 and section 2.
  - Plant: diff 1193-1216 changes a number n to n+1, anything else to 12345, through `set_formula_with_value`. Note section 4 had `--cases-write` doing the plant. The code adds a third mode, `--cases-plant`, although note section 7 says "two modes" (design-note 162). This departs from the letter of the note; the function is the same.
  - Compare: diff 1269-1401 uses `harness::agreement_lo` (LibreOffice's two-step rounding, note section 3). It prints summary, control, function, agree, differ and refused lines.
  - The case file is `0068.txt`, not the note's `.tsv`; ruling H 1 accepted this.
- **Coverage (ruling F 4).** I counted the final file (diff 437-833): 387 lines, 2 controls, each id prefix matching its function field, every line with 5 fields.
  - Every one of the 45 has at least 5 cases; PI is lowest at 5. SUBTOTAL's 4 cases sit outside the 45.
  - Named choices: A 2 (averageifs-6), A 3 (subtotal-1..4).
  - A 6: isblank-8/9, n-8, count-4, product-3, mode-4, percentile-8/9, quartile-8, iseven/isodd-11/12, countblank-2/5.
  - D 4: int-8, int-9, trunc-11.
  - D 5: ceiling-13..15 and floor-14 (quotient), mround-15/16 (binary half), log-7..10 (LOG's three ways), floor-13 (FLOOR(0,0)), roundup-11/12 and rounddown-10 (past the 15-digit decimal), log-13 (empty base).
  - The unit test enforces at least 5 per function and a case for each tag (diff 1479-1505).
  - One case cannot test what its tag names. mode-4 (A6-mode-equality) gives emend #N/A against LibreOffice #VALUE!: both sides found no repeat, so the difference is LibreOffice's error kind (the same as mode-2), not a reading of the equality choice. Part 4 will need Excel for it.
- **Tool risks I found (none makes this run's counts wrong).**
  - (a) diff 1298-1306: a copy cell that still reads `stale` is counted read and stale, and is then also tallied as agree or differ. It is double-reported, but any stale cell makes the result not whole (1401), and stale is 0 here.
  - (b) diff 1242-1249: emend-calc's side is keyed by row alone. That is safe only because the edits touch only column B.
  - (c) A case recalc does not report is counted refused `not_reported` (diff 1351-1362). It fails loudly, never silently.
  - (d) The test's check that each case calls its function (diff 1502) is a substring test: `N(` would match `MIN(` or `LN(`. The id-to-function check I ran found no mismatch.
  - (e) The driver counts case lines with `grep -c -v '^#'` (driver 442) and hard-codes 2 controls (driver 461-462). A blank line would make `parse` fail, so it cannot silently skew the count.
  - (f) `expand` would also substitute `$k` inside a string literal (diff 1081-1097). No case has one.
  - (g) The driver's header still says "It checks the four commits" (m12p1-p3-run.sh 7-8). The comment is stale; the checks cover seven.
- **The fix moved exactly two cases.** Against dry 1, the logged comparison differs only in SUBTOTAL (4 2 2 0 to 4 4 0 0), same_double (151 to 153) and the removal of subtotal-1 and subtotal-3 (dry1-run.log 1840, 1919). Every other value is identical.

2. **YES.**

- **Commits.** run.log 666-838: the chain and its parents (674-683); 11 commits from 9611f15 (684-686); the messages (687-697); files and sha256 of each commit (698-706, 823); the tags check (822); ASCII (832-833); the case file not ignored (834-835); lib.rs's "52" kept (838).
- **Clean tree, tip and driver.** Tree clean at 675-676, tip at 11, driver sha256 at 13 (equal to ruling I's).
- **Gate.** run.log 840-851: nine PASS lines, host and i686 among them, exit 0.
- **Tests on both targets.** Host: 1136 (emend-calc 268), 1271 (calc-survey 124), 1313 (ref-survey 31), 1314 (cases module 6). i686: 1611, 1746, 1788, 1789.
- **Budget.** run.log 1878-1879: 989560 - 533216 = 456344, unchanged.
- **Counts over the 39.**
  - Against the record: 1919-1933, both rows equal.
  - Byte for byte P2's output: 1934.
  - Before and after the fix: 1935-1940, against dry 1's output at 413d090.
  - This is shown at the level of counts. Ruling I 2's "no corpus cell changes" rests on the --whole output being identical, not on a cell-by-cell diff.
- **Reference-run controls.** run.log 1958-1968 and 2089-2094: cases read 387 equal to written 387, stale 0, controls_right 2 (both 6.0 at 2042-2043). Planted copy: 2096-2122 shows one difference more, sumsq-1 (25.0 to 26.0).
- **Totals.** run.log 2175-2176: agree 317, differ 68, refused 0, untagged 0/0. Tagged list at 2178-2245; no FINDING lines (2246-2247).
- **Size.** run.log 2594-2595: 273880 (recorded 249828, +24052) and 427424 (recorded 403416, +24008), cited to m11p6-p4. These match ruling I 3.
- **Summary.** run.log 2598-2605: 136 as expected, 0 not, 0 FINDING lines, exit 0, home paths 0.

3. **PARTLY.** Every line reference checks out. The table by function matches compare-logged.txt exactly: all 46 rows, the totals 385/317/68/0, and the agreements 69/23/72/153. All 68 differences match it, by id, function, both values and tag group, with tag counts of 2, 1, 1, 1, 1, 2, 5, 1, 1, 9, 10, 3, 20, 2, 1, 1, 4, 3. compare-logged.txt equals run.log 1958-2088 byte for byte. The README's file hashes equal sha256sum of the given files. The dry-run times, counts and lines are right (dry1-run.log 2, 2007, 2430-2438; dry2-run.log 2, 2598-2605). Its claim that the logged log differs from dry 2 only in times, free space, printing order, timings and the copy's sha256 holds: I diffed the two logs.

Statements that are wrong or have no primary behind them:
- **README 224-299: the labels "G1" to "G9"** in "(ruling H 4, G1)" and so on appear in no primary. Ruling H 4's groups are unnumbered, and "G1" reads like ruling G item 1. They should be dropped or defined.
- **README 224:** "LibreOffice has no boolean type" is not in any primary. Ruling H 4 says only "a boolean cell counted as a number by LibreOffice".
- **README 261:** "LibreOffice's copy writes #VALUE! for another error" claims a cause (the writer) that no primary establishes. Ruling H 4 says "LibreOffice's #VALUE! where the documented error is #NUM!, #DIV/0! or #N/A". power-8 (LibreOffice #NUM!) shows the copy does write other errors.
- **README 299:** "SMALL's k rounded up" is not in a primary. Ruling H 4 says "a k that is not whole ... follows LARGE's rule of specs/0066 ruling J 7". The values (5.0 against 3.0) fit it, but specs/0066 was not given to me.
- **README 34:** "ran it once in `<phase>/logged`" is the implementing session's own statement, and the README says the log cannot show it. No primary supports it.
- **README 75-76:** "its cases module 6" cites lines 1136, 1271 and 1313, but the 6 is at run.log 1314 and 1789.
- **README 16:** the subject line of 12db462 is not in run.log. It is in dry1-run.log 631.