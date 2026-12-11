# M10 part 5 P3: independent check 1

A fresh subagent given only specs/0058 (P3, rulings G to K, the P3a
verification), planning's brief for this step, the staged diff, the draft
report and the logged run's results.log, read-only. It read the record's
second text (sha256 df02d5d06d8c3045624320bb6cdda42bc660d0ef7a8c2ddf1d466c68f34942a4),
which this commit does not hold. Its answer follows verbatim, extracted
from its transcript, but for one change (planning's ruling on A, 2026-12-11):
each occurrence of the absolute path of the planning drafts directory is
written <home>/.cache/emend-planning, 1 replacement. The answer's sha256 as
extracted is 1cce161c979512f519ca4b2faeb8e8615b16441252970f6da741ce6be9ebe590;
as committed below, 2c934f469356214ddd71efcc094bb31e62d3be53c0f91f63d577bb6adbd0c605.

---

1. Does the diff do what the spec and brief say, and nothing else?

YES, with one note.
- staged.diff is byte-identical to `git diff --cached`. It adds 11 files under records/ and changes nothing else. The working tree has no unstaged change.
- The record, records/excel-check-m10-2026-12-11.md, is 6951 bytes with sha256 df02d5d06d8c3045624320bb6cdda42bc660d0ef7a8c2ddf1d466c68f34942a4. That equals <home>/.cache/emend-planning/excel-check-m10-record.md, and the staged blob ca95d3b4 hashes to the same value. The -v1 file stands beside it and was not used.
- Every file required by brief message 1, step 3, is present in records/logs/m10p5-p3. Each hash matches its source, recomputed:
  - README.md
  - results.log: efe9d9b7..., equal to logged/results.log
  - m10p5-p3-verify.sh: 56131851..., equal to the phase copy and to the hash the log prints
  - compare-round1.txt: 3bc6bfd3..., equal to logged/r1/compare.tsv and to dry-d3/r1
  - compare-round2.txt: 72d86f9f..., equal to logged/r2/compare.tsv and to dry-d3/r2
  - checklist-filled-round1.txt: 4d3094a4..., equal to logged/r1/checklist-filled
  - checklist-filled-round2.txt: b140e507..., equal to logged/r2/checklist-filled
  - m10p5-p3-variants.py: 3bb5b106...
  - variants-run.txt: c14e99f4...
  - fill-in-filled.txt: 00e51e46...
- Nothing forbidden is present: no .xlsx, no zip, no Excel-saved file. All modes are 100644.
- Names pass hygiene: OFFICE_RE at scripts/check.sh:303 refuses .tsv, and none of the names match it. No path contains emend-testing. File names in the files are those of the fictional set.
- All files are ASCII only, with no CR, no U+2014 and no address. `/home/` appears only at m10p5-p3-verify.sh:155, results.log:166 and README.md:42 (prose describing the pattern).
- The README's line ranges (460-475, 476-734, 735-1001, 1002-1008, 1009-end) and its d1/d2/d3 driver and log hashes check out against the dry-run logs.
- Note: README lists independent-check-1.md "named in the commit message", but that file is not in the diff yet. That is expected, since it is this check.

2. Does the log contain every line the spec and brief require?

YES.
- **Comparison, both rounds:** the comparison test PASS and the rows line ("rows 353; equal 262, differs 82, missing 0, error 9" and "rows 407; equal 302, differs 104, missing 0, error 1").
- **Counts by result and by kind, both rounds:** results.log 560-582 and 812-834 or nearby; both blocks are printed in full.
- **Not-equal lines:** the lines after the awk command at 600 and 852 are byte-identical to `awk 'NR==1 || $5!="equal"'` over each compare file. That is 91 and 105 lines plus the header, each followed by its count line.
- **Message lines:** 9 in round 1 and 1 in round 2 ("Parameter not valid"), plus excel mode 0 in both rounds.
- **Both checklists in full:** with fill_counts 24/24 and 25/25.
- **Machine section:** printed once (1002-1008), with round 2 checked byte-identical to round 1 and the (R) replacement applied.
- **Checks and controls per round:** zip compare plus control, text checks plus 5 controls, the checklist test plus 3 controls.
- **Scans:** script text clean, tree clean at the end, HEAD unmoved, no target, no NUL warning.
- **Summary:** 91 and 105, FINDING lines 0, not as expected 0, exit status 0.
- 70 lines end ": as-expected". The only line ending ": no" is checklist line 992, a filling. The 7 FINDING matches are 6 lines of script text and the summary "FINDING lines: 0".

3. Does every number and quoted string in the draft report appear in a primary, and does every statement in the record rest on the allowed sources?

PARTLY.

The draft report's numbers all verify:
- The driver hash, HEAD 4665078, and the invocation identical to d3's.
- results.log: its sha256, 1025 lines, 70 as expected, 0 not as expected, 0 FINDING, exit 0.
- Round 1 is 353 = 262 + 82 + 9 with 91 not equal; round 2 is 407 = 302 + 104 + 1 with 105 not equal.
- The compares are identical to d3's.
- The record is 6951 bytes, df02d5d0..., and the blob matches.
- The opener closes with Close($false) at 9ff0c89 lines 214 and 290.
- The V3 line in fill-in-filled.txt leaves "repair or clean" empty.
- The five hash prefixes match, and hygiene refuses .tsv.

Two problems in the draft report:
- (a) "/home/ only as the driver's text-check pattern (one line, and its copy in the log)" leaves out README.md:42, which also contains `/home/`.
- (b) "Every statement checked against results.log, fill-in-filled.txt, spec 0058 ruling H and the opener" is not borne out. The record statements below rest on none of those four.

Record statements that rest on none of the four sources:
1. Header: "The set is generated and fictional (`tools/excel-set`); no corpus workbook left the development machine." Neither the log, fill-in-filled.txt, ruling H nor the opener says this.
2. Round 1, points 2 and 3, the maintainer's decisions on the hyperlinks (stays, documented) and on the widths (General rule fixed, negative date and indented column documented). These rest on ruling G 2, not H.
3. "General numbers" (round 1, point 3) and "one indented column" / "the indented column" (round 1 point 3, round 2 point 1, the documents list). "indent" appears nowhere in the log, fill-in-filled.txt or ruling H. It comes from ruling G 1/G 2 and the P2 set description (spec line 88). The log prints only the width rows: column F of Layout at -1.14 and columns B and C of Numbers at -1.15 to -1.72.
4. "the set of P3a at 78faaee" (What was done) and "commit 95aded1" (The removal). Neither hash is in the log or ruling H. Both come from "Planning verification of P3a".
5. Round 2, point 3, first bullet: "where the saved form and emend's are `#REF!` whole: six cells, the rule and the name". Ruling H 2 read Excel's saved delete of the round-1 input only. That covers Gone!B2, SUM(Gone!B2:B4), Gone!B2+First!B3*2 and the name (cells A2, A3, A6). Cells A9, A10 and A12 are additions from H 5 and J 1, and the rule is also an H 5 addition. None of them was in the file planning read, so no source gives Excel's saved form for them. The log shows only Excel's unsaved form (for example `#REF!B2`).
6. Round 2, point 3: "a name scoped to the removed sheet". The log shows only GoneLocal and Excel's workbook-qualified form. The scope comes from ruling I 1.
7. Round 2, point 4: "Of the eight probes". "Eight" comes from ruling I 3. The probe cells F1 to M1 are equal in Arial, so the log never prints them, and the number cannot be counted from lines the log prints. It can be counted only from compare-round2.txt.
8. Round 2, point 4, the decision on the two probe columns: "Decision (maintainer, 2026-12-11): documented, not fixed." This rests only on planning's brief, message 1. Ruling L is not yet in the spec.
9. "What 0.2.0 documents" and "Result" ("every gate item is fixed or decided") depend on items 2 and 8, that is on rulings G 2 and H 3 and the brief.
10. Minor:
    - The Gate paragraph restates the spec's P3 section, not one of the four sources.
    - "The inferred forms of ruling H 3": the list of forms is in H 5. H 3 only points to it.

Every count I checked otherwise matches the log or is countable from it:
- Round 1: 10 narrow columns, 57 (67 - 10), 12 cells, 9 errors, six links.
- Round 2: the 11 lines of case 2, 92 of 96 (84 + 12, four below -1.00), 0.43 and 0.58, 6.72 and 1.14.
- Quoted strings in the log: "Parameter not valid", `#REF!B2`, `SUM(#REF!:#REF!)`, `0`, `1.2346E-05`, `5E-10`, `1.23457E-05`, and the machine lines.
- `SUM(First:Gone!B2)` and `SUM(First!B2)` are in ruling H 2.
- The two notice items are in fill-in-filled.txt.
- "closes each workbook without saving" is in the opener at 9ff0c89.