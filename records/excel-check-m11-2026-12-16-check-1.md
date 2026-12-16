# Independent check 1 of the Excel-check record of Milestone 11

A fresh subagent, given only the record (records/excel-check-m11-2026-12-16.md, sha256 ca97b7f8b8539bead44b2c1e91c72650987090360c3c0317d8e1d0b169aa2e27), the spec (specs/0066 at the working tree of 0b94c94) and the four log directories the record names, and not the conversation, answered the three questions of CLAUDE.md. Its answer follows verbatim.

---

I found no wrong number in the record. Six statements need planning's attention: one is wrong, the rest go beyond a ruling or leave something out. The three answers are PARTLY, YES and YES.

**1. Does the record match the spec's rulings and say nothing they contradict? PARTLY.**

These match the rulings:
- Round 1 matches ruling F 1, F 2 and F 7, with G 1 to G 6 for the four fixes and the two items held for round 2.
- Round 2, points 1 to 7, match ruling I 2 to I 10, with the near-0 measure as J 1 corrected it.
- The P3b section matches K 2, K 5 and L 4.
- The documented limits match J 2 to J 13 and M 1 to M 3, AVERAGEIF included (M 6).

Disagreements:
- **a. A wrong statement (lines 243-245).** "No workbook was repaired or refused apart from the formulas Excel itself does not load" is false. The fifth eye file, eye-R68.xlsx, lost its table, not a formula. The checklist says "Removed Feature: Table from /xl/tables/table1.xml part (Table)", and ruling I 3 lists it apart from the four formula removals. The record's own line 122 says so too.
- **b. A conclusion no ruling states (lines 248-249).** "planning reads the Excel check as passed for 0.3.0" is not in any ruling from F to N. Round 2's gate was 85. The gate is now 0 only through tests and one comparison, which G 9, I 12 and K 5 accept. It is a fair reading, but it is a new statement of planning's and should be marked as one.
- **c. A corpus count left out (lines 211-212).** The `name_area` bullet does not say that two corpus cells that agreed are now refused. Ruling H 6 says "The limits state both counts", and the P3a verification, item 1, repeats it. The merged-range bullet does give its three cells.
- **d. The writer's cost is simplified (lines 197-199).** "costs 272 bytes in a build with the feature `cache` on" leaves out three things in ruling L:
  - 272 is the cost with the feature's calls not linked; with them linked it is 256 (L 2, L 3).
  - The size check that came out "no" is not mentioned (L 3).
  - The cause is read from the code, not measured (L 5).

  L's duties fall on the P3b record, and its README meets them, so this is a simplification and not a contradiction.
- **e. The gate list is slightly off (lines 61-63).** "recorded and gate nothing" leaves out the spec's "a difference in a formula's text alone". It adds the refused cases, which come from the comparison's classes, not from the spec's "Gate" list.
- **f. A source list one ruling short (line 14).** It names "rulings F to M". Ruling N, which orders this record, is not named. This is minor.

**2. Does the record cover everything the one record must, and do the logs hold the lines it relies on? YES.**

- **Both rounds:** both are there. Round 1's figures are on lines 67-98 and are printed in `m11p6-p3/README.md` and `run.log`. Round 2's are on lines 102-167 and are in `m11p6-round2/rows-set11.txt` and ruling I.
- **P3b's comparison:** lines 169-204 match `m11p6-p3b/README.md` ("The comparison of the new results against the same returned files", the class changes, the corpus measure and the size figures).
- **Ruling N 2:** `m11p6-round2` holds the seven returned files plus `rows-set11.txt`, and each matches ruling I's sha256 (I computed them). The README holds the same hashes.
- **Rows file recount:** recounting `rows-set11.txt` reproduces every round 2 class tally in both modes (excel11 sums to 1383, read11 to 1045). It also confirms:
  - 85 gate rows, splitting 27 / 4 / 54 exactly as I 5, I 6 and I 7 list them;
  - 11 `not_loaded` and 5 `eye` rows;
  - R41a to R41e `same` in both modes; R72a refused, R72b and R72c agreeing;
  - exactly two read11 rows that differ (F26b and F26t005, the leading tab);
  - 137 probes from the ten sheets plus 10 new probe workbooks, 147 in all, which fits the P3a README's 137 and 42.
- **The 15 changed cells:** `inputs.py`'s output in the P3b README lists them: 1 + 1 + 13 in recalc-R84.xlsx, 0 formula changes, nothing outside the cells.

**3. Does every number, hash and quoted string appear in a primary? YES.**

None of them differs from its primary. Each one I checked:
- **Machine:** 16.0, build 17932, NT 10.00, en-US, `.` and `,`, iteration False, xlCalculationAutomatic. Round 2's machine files are byte-identical to round 1's (checked with cmp), so "the same bytes in both rounds" holds.
- **Round 1:** 1341 rows, gate 653; 1003, gate 0; 614 open errors; 389 read; ten sheets; six differences.
- **Round 2:** every class figure above, gate 85; 175 workbooks, 1045 cases, 18 edits, dd9cb97 (P3a README); 18 controls (ruling I); 137 / 126 / 11 (I 2); the 28 payment cases (G 2, and line 165 of the P3a README).
- **P3b:** "Thirteen commits on 7dd00e1, to b0a48f4": `git log 7dd00e1..b0a48f4` gives 13, the two doc commits included. 174 of 175 inputs. The new excel11 figures (1051 / 11 / 263 / 40 / 5 / 2 / 11, gate 0) and read11 figures (687 / 221 / 40 / 32 / 13 / 36 / 5 / 11, gate 0) match the README and sum to 1383 and 1045.
- **Corpus measure:** 263156 and 263528 (run.log lines 3398 and 3420), with every transition 0.
- **Sizes:** 272 is 874372 - 874100. 456360 is 989576 - 533216. 2392 is 458752 - 456360.
- **Dates:** 2026-12-15 and 2026-12-16 match F, I and the run logs.
- **Quoted formulas:**
  - The eleven not-loaded forms and four eye forms match I 2 and I 3.
  - `=MOD(1E15,7)` is the case text in `m11p6-p3a/stage-cases.txt` line 107 and in the design note line 123. The comparison rows show Excel's re-written form `=MOD(1000000000000000,7)`.
  - `(-8)^(1/3)`, `"(1)"+0`, `"$1"+0` and the 32767 cut are in the rows file and design note.
  - "1E15 / 7" is in the design note line 126 and J 4.
  - "reciprocal is an odd whole number" is in the design note lines 141-142.

The record itself gives no file hashes and no commit id other than 7dd00e1, b0a48f4 and dd9cb97, all three in git log. The only figures that live in the spec alone, not in a log directory, are 126/137, the 18 controls and the 28 payment cases. That fits the record's line 14, which names the spec as a source.

What planning needs to change: correct (a); mark (b) as planning's own reading; consider adding (c) and the 256 / "read from the code" wording in (d). Items (e) and (f) are minor.
