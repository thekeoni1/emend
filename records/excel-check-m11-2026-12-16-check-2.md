# Independent check 2 of the Excel-check record of Milestone 11

A fresh subagent, given only the record (records/excel-check-m11-2026-12-16.md, sha256 62fd7be250ebb26f59d0cd51295f702b1e32c0b7a4a5b3cc31c05aa2f51c6c31), the spec (specs/0066 at 40c7fa9) and the four log directories the record names, and not the conversation, answered the three questions of CLAUDE.md. Its answer follows verbatim.

---

**Independent check of records/excel-check-m11-2026-12-16.md**

I compared the record with spec 0066 at HEAD (the working copy is identical to HEAD) and with the four log directories. I modified nothing.

**1. Does the record say what the rulings say, and nothing they contradict? PARTLY.**

Almost every statement traces to a ruling:
- **Round 1:** ruling F 1, 2, 5 and 7, with F 7's six items as G 1 corrects them.
- **Fixes before round 2:** G 2 to G 5.
- **Round 2:** I 1 to I 10. The "near 0" wording follows J 1 and J 2, and the empty-argument line follows J 6.
- **P3b:** K 2 (15 cells, 1 + 1 + 13), K 5 and L 2 to L 5. The record says the cause of the size change "is read from the code and was not measured on its own", as L 5 requires.
- **Limits list:** H 6, J 4, J 5, J 9, J 10, J 13, M 1 to M 3 and M 6.
- **"Passed":** line 266 marks it "planning's own ... in no ruling", which is acceptable.

Disagreements and gaps:

a. **Line 242, "`<>` in a criterion never reads a text cell as a date; `=` does."** It is not marked unread. The P3b design note (records/logs/m11p6-p3b/design-note.md:255) says "Unread: `<>` with a date criterion over a text that reads as the same date". It also says `<`, `<=` and `>=` behave the same as `<>` (line 232). The Result section (line 265) then says "Each limit above is decided by the maintainer or stated as unread", which this item does not satisfy.

b. **Lines 63-67, the list of what gates nothing.** Ruling N 6 says this list "follows the spec". It leaves out the spec's "a difference in a formula's text alone" (spec, section P3, "Recorded, gating nothing"). This is an omission, not a contradiction.

c. **Line 116, "Of the 137 probe workbooks Excel opened 126".** This copies ruling I 2 word for word. But the set has 147 probe workbooks: p3b/run.log:3185 ("probe 147"), and round 2's rows file names 147 distinct probe-*.xlsx files. 137 is the number of probes made from round 1's ten sheets (G 7); the other 10 opened with no note. The statement holds for that subset, but read alone it gives the wrong total.

d. **Lines 214-216, "The late fixes rest on the tests and on the comparison above, by the maintainer's decision."** The maintainer decided the tests (G 9). The comparison is planning's own ruling (I 12). This is a slight over-attribution.

e. **Lines 203-212, the sizes.** The record leaves out the feature's own cost (11164 before, 11420 after) and the format probe figure (989576). Ruling L 3 and L 4 say "the record states these". In context, L most likely means P3b's record, whose README has them (m11p6-p3b/README.md:177-192). N 6's list of what the size passage must give is met.

**2. Does the record cover every result ruling I 13 and ruling N ask for, and do the logs hold its lines? YES.**

- The record covers round 1 (lines 69-102), round 2 (104-171) and P3b's comparison (173-216), as I 13 asks.
- **Ruling N 2:** records/logs/m11p6-round2 holds the seven returned files plus rows-set11.txt and a README. All eight hashes equal ruling I's (I computed them with sha256sum), and rows-set11.txt is 9f042452..., the comparison.tsv hash in ruling I. The README names each file, its hash and its source.
- **Where the record's lines are found:**
  - round 1's figures: m11p6-p3/run.log:647-648;
  - round 2's figures: m11p6-p3b/run.log:3304-3305;
  - P3b's figures: m11p6-p3b/run.log:3309-3310;
  - the departure: m11p6-p3b/run.log:3270-3293;
  - the corpus measure: m11p6-p3b/run.log:3488-3505;
  - the sizes: m11p6-p3b/run.log:3627 and 3871-3873, with "no" at line 3870;
  - corpus figures for item 4 and the merged cells: m11p6-p3a/run.log:2380-2382;
  - the checklist: m11p6-round2/checklist.txt;
  - the machine: the two machine files, byte-identical across rounds 1 and 2.
- **N 6** says both independent-check answers are to be committed with the record. That is a commit-time item, outside this record's text.

**3. Does every number and quoted string appear in a primary? YES.**

- **Round 1:**
  - "1341 rows, gate 653" and "1003 rows, gate 0": I recomputed both from m11p6-p3/rows-set11.txt, and they match run.log:647-648.
  - 614 and 389 (1003 - 614): ruling F 1 and F 2.
  - Ten sheets: F 1. The 28 payment cases: G 2.
- **Round 2:** I recounted every class tally from m11p6-round2/rows-set11.txt:
  - excel11: 1383 rows; same_double 993, digits_15 11, same 223, differ_value 38, differ_kind 32, pre_differ 15, refused 40, after_pre_differ 13, eye 5, created 2, not_loaded 11; gate 85.
  - read11: 1045 rows; same_double 751, same 240, differ_value 2, refused 36, eye 5, not_loaded 11; gate 0.
  - All match. The 18 controls are in ruling I.
  - The gate groups add up: 27 + 4 + 54 = 85 (I 5 to I 7).
  - 126 and 11: I 2. The 11 repaired probes and the 5 open-error `eye` files are the only rows with open or repair notes in the rows file.
  - The two read11 differ_value rows are F26b and F26t005, a leading tab. The eleven quoted formulas, the four `eye` formulas and the merged-range and payment closures match I 2, I 3 and I 8.
- **P3b:** I recounted comparison-set11.txt:
  - excel11: same_double 1051, digits_15 11, same 263, refused 40, eye 5, created 2, not_loaded 11; gate 0.
  - read11: same_double 687, same 221, differ_value 40, differ_kind 32, recalc_differ 13, refused 36, eye 5, not_loaded 11; gate 0.
  - All match.
  - The claim that read11's rows changed class exactly where emend's value changed holds: 83 rows changed class, 83 changed value, and they are the same set.
  - Refused rows all have gate "no" (40 and 36).
- **Inputs:** 175 inputs, 174 same and 1 different; 15 cells (1 + 1 + 13); 0 formula changes; cases, edits and manifest byte for byte (run.log:3251-3253, 3290).
- **Commits:**
  - git log shows 13 commits in 7dd00e1..b0a48f4.
  - dd9cb97, 7dd00e1 and b0a48f4 exist with the subjects the record implies.
- **Corpus:** 263156 and 263528 cells, with every transition count 0.
- **Sizes:**
  - 874100, 874372 and 875036 - 874780 = 256 are in the run log.
  - 272 is in ruling L 2 and the P3b README:187, not printed in run.log.
  - 863616 at both commits, and the budget of 456360, 2392 under the ceiling 458752 (run.log:3627).
- **Dates:** 2026-12-15 (F) and 2026-12-16 (I, and run.log:3897).
- **Machine:** 16.0, 17932, "Windows (64-bit) NT 10.00", en-US, `.`, `,`, iteration False and xlCalculationAutomatic all appear in both machine files.
- **Other references:** specs/0062 decision 1 (spec line 141), the script names (spec lines 36-38) and the `xml:space="preserve"` primary (design-note.md:427-454).
- The record gives no file hashes of its own, so no hash in it can differ.

No number in the record differs from a primary. Item 1c is a number used in a sense narrower than the set's total (137 against 147), inherited from ruling I 2. Item 1a is an unmarked unread boundary, not a false number.

Wrong numbers or false statements found: 0
