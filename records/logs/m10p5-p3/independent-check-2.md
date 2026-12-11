# M10 part 5 P3: independent check 2

A fresh subagent given only specs/0058 at 91645ae (with ruling L),
planning's three briefs for this step, the staged diff, the second draft
report and the logged run's results.log with the two comparison files,
read-only. It read the record's third text (sha256
cfef63e215f2d3f71a85c4e49d3e4fbd3dec553594e32e6523282a1b91c292fd), which
this commit does not hold. Its answer follows verbatim, extracted from its
transcript, but for one change (planning's ruling on A, 2026-12-11): each
occurrence of the absolute path of the planning drafts directory is written
<home>/.cache/emend-planning, 2 replacements. The answer's sha256 as
extracted is 0f5e562ef307443a0dfa601f3037c4d18c7fc9d813661d5709fdbaae209f4cff;
as committed below, 718aa779adca64f09a60c05cd92e8eff2c0b6904d0d386206990e802d99e6265.

---

1. Does the diff do exactly what the spec and the briefs say, and nothing else?

PARTLY. Everything required is there and correct, but one committed file holds a full home path that the README and the draft report do not mention.

- **Diff and index.** staged-2.diff is byte-identical to `git diff --cached`. The diff adds 12 files, all mode 100644, all new, under records/ and nothing else. HEAD is 91645ae; it changes only specs/0058, whose sha256 is d32cd0dc848e571a5992fd38f0dc67891b703a5fcca4373cea4105778a636f3d, as brief 3 point 2 names. Its message ends with the one Co-Authored-By line.
- **The record.** The index blob of records/excel-check-m10-2026-12-11.md is 7371 bytes with sha256 cfef63e215f2d3f71a85c4e49d3e4fbd3dec553594e32e6523282a1b91c292fd. That is identical to <home>/.cache/emend-planning/excel-check-m10-record.md (7371 bytes, same hash).
- **Required files, all present, each recomputed:**
  - results.log efe9d9b7..., cmp-identical to logged/results.log
  - m10p5-p3-verify.sh 56131851..., identical to the phase scripts copy
  - compare-round1.txt 3bc6bfd3..., identical to logged/r1/compare.tsv
  - compare-round2.txt 72d86f9f..., identical to logged/r2/compare.tsv
  - checklist-filled-round1.txt 4d3094a4..., identical to logged/r1/checklist-filled
  - checklist-filled-round2.txt b140e507..., identical to logged/r2/checklist-filled
  - m10p5-p3-variants.py 3bb5b106...
  - variants-run.txt c14e99f4..., cmp-identical to the phase copy
  - fill-in-filled.txt 00e51e46...
  - the README
  - independent-check-1.md
- **Forbidden files.** None present: no .xlsx, no zip, no Excel-saved file.
- **File-name hygiene.** No staged name matches OFFICE_RE (scripts/check.sh line 303, which refuses .tsv) or contains emend-testing. All 12 blobs are ASCII alone, with no CR and no U+2014.
- **independent-check-1.md.** The header (lines 1 to 11, ending `---`) names 1cce161c979512f519ca4b2faeb8e8615b16441252970f6da741ce6be9ebe590. The body from line 13 hashes to exactly that value and is cmp-identical to the scratchpad ic-answer.txt.
- **Finding: a home path in a committed file.** independent-check-1.md line 17, inside the verbatim answer, reads "That equals <home>/.cache/emend-planning/excel-check-m10-record.md". That is a full home path in a committed record. It is not the scan's pattern. The log itself writes such paths as `<home>`, and the P3a verification standard was "no home path but the scan's own pattern". Lines 31 and 64 of the same file also hold the string `/home/`. Planning should rule on this, because keeping the answer verbatim and keeping home paths out conflict here.
- **README accuracy.**
  - These all check against primaries: the hashes; "K in 4665078, L in 91645ae"; the line ranges 460-475, 476-734, 735-1001, 1002-1008 and 1009-end; "217 GiB"; the counts; and the dry-run hashes d1 65f1ce9e..., d2 d671e5e8..., d3 5adabf0c... (recomputed from the phase directory).
  - Two inaccuracies:
    - (a) README lines 42 to 44 say the driver's one line and its copy in the log hold `/home/`. The README's own line 43 holds it too, and so do independent-check-1.md lines 17, 31 and 64. Line 17 is a real path.
    - (b) README line 31 lists independent-check-2.md, which is not yet in the diff. That is expected at this step.
- **A wording point in the spec (outside the diff).** Ruling L 5 says "This ruling is committed with the record". Under brief 3 point 2 it was in fact committed before the record, in 91645ae.

2. Does the log contain every line the spec and briefs require?

YES.

- **Results files.** The sha256, bytes and line count of each file brought back, for both rounds: round 1 log lines around 519 to 525, round 2 likewise.
- **Comparison.** The comparison's own test ends PASS in both rounds. Its rows lines are "rows 353; equal 262, differs 82, missing 0, error 9" and "rows 407; equal 302, differs 104, missing 0, error 1".
- **Counts.** Counts by result and by kind are printed for both rounds.
- **Not-equal lines.** Every line not equal is printed under the header: 91 in round 1 and 105 in round 2, each followed by its count line.
- **Message lines.**
  - Round 1: 9 in read mode, 0 in Excel mode.
  - Round 2: 1 in read mode ("Parameter not valid"), 0 in Excel mode.
- **Checklists.** Both are printed in full, with fill counts 24/24 and 25/25.
- **Machine section.** Printed once, with round 2 checked identical to round 1 and the (R) replacement applied (K 2, G 5).
- **Ruling E 3 points.** Free space 233511649280 bytes (217 GiB) against the 40 GiB stop. "ANTHROPIC_API_KEY is unset". No target. The tree clean at start and end. HEAD unmoved.
- **Summary.** The summary shows 91 and 105, then FINDING lines 0, checks and controls not as expected 0, and script exit status 0. logged-exit also reads "exit 0".
- **Counts I made myself.** `wc -l` gives 1025 lines. 70 lines end ": as-expected".

3. Do the draft report's numbers and quoted strings all appear in a primary, and does every statement in the record rest on a listed source?

PARTLY.

**The draft report.** Every hash, count and commit in it matches a primary:
- d32cd0dc... is HEAD's spec blob.
- The commit subject of 91645ae is correct.
- The driver is 56131851...
- results.log is efe9d9b7... with 1025 lines, 70 as expected, 0, 0, exit 0, and invocation head 4665078.
- The comparison counts are 353 / 262 / 82 / 9 / 91 and 407 / 302 / 104 / 1 / 105.
- The record is 7371 bytes and cfef63e2..., with a matching blob.
- The prefixes 4d3094a4, b140e507, 3bb5b106, c14e99f4, 00e51e46 and 1cce161c all match.
- The driver's /home/ line is 155 and the log's is 166.

One statement in it is wrong: "/home/ in three places". There are six lines in four files: driver line 155, results.log line 166, README line 43, and independent-check-1.md lines 17, 31 and 64. Line 17 is a real home path.

**The record, statement by statement.**

Almost every statement rests on the listed sources:
- **Round 1:**
  - 353/262/82/9, the 9 errors, and the checklist's last line naming c02-remove.xlsx.
  - The three link lines, one per case, and the six "yes" lines.
  - Ten columns past one digit: Numbers B and C in three fonts, -1.15 to -1.72; Formats F, -6.72; Calibri Layout F, -1.14.
  - 57 = 67 - 10 width items, and 12 cell items.
  - The decisions, from G 2.
- **The removal:** H 1, H 2 and H 3, and the commit 95aded1 from the P3a gate.log, line 667.
- **Round 2:**
  - 407/302/104/1, the last checklist line "no", and the one message.
  - Four widths past one digit, with fit 8.43 equal to stored 8.43 for the negative date.
  - 11 case-2 lines (A2, A3, A6, A9, A10, A11, A12, the rule, the name, series 1:1 and 1:2).
  - The six cells, the rule and the name.
  - `SUM(#REF!:#REF!)`.
  - GoneLocal and its scope, from I 1.
  - The series lines and the inference, which is marked as such.
  - The inferred forms of H 3 and H 5: A8 is equal, and the file opened with no repair.
  - Eight probes F1 to M1, all equal in Arial and six in Calibri and Aptos (from compare-round2.txt).
  - Narrowness 0.43 and 0.58; the shown values `0` and `1.2346E-05`; the decision from L 3.
  - 92 of 96 widths, where 96 = 84 + 12.
- **What was done:**
  - "Closes each workbook without saving": the opener at 9ff0c89, lines 214 and 290, `Close($false)`.
  - 78faaee and `tools/excel-set`: the P3a gate.log, lines 670 and 791.

**The correction about Excel's saved form is right.** H 2 read Excel's saved delete of the round 1 input. In round 2's terms it covers:
- Gone!B2, which is A2;
- SUM(Gone!B2:B4), which is A3;
- Gone!B2+First!B3*2, which is A6;
- the name, `#REF!` whole in each.

A9, A10, A12 and the rule came in P3a (H 5, J 1), so their saved form was not read, which is what the record says at lines 116 to 119.

**Statements that rest on none of the listed sources, or go beyond them, in the record's own words:**
- (a) "the set of P2 at 9ff0c89" (line 42). The P2 commit comes only from the spec's Phases table and P2 verification (lines 208 and 474), which are outside rulings G to L. The log says only that the opener and the comparison scripts at 9ff0c89 are what "P2's and P3a's stages and logs used". The P3a record does not name 9ff0c89.
- (b) The paragraph under "The gate" (lines 53 to 58) restates the spec's P3 section. That section is cited at line 3 but is not in the head's list of sources.
- (c) "where emend's is `#REF!` whole: six cells, the rule and the name" (lines 115 to 116), for the name. The log shows Excel reading emend's name as `=#REF!#REF!` (round 2, GoneRange, emend_text), not `#REF!` whole. "Whole" for emend's name rests only on the rule in H 3, unmarked.
- (d) "Its 11 lines not equal are text alone, each cell's shown value `#REF!` on both sides" (lines 111 to 113). Of the 11, series 1:2 is an "error" line (read-error), and series 1:1 is emend's formula against Excel's empty one, so not all 11 are text alone. L 2 says only "the shown value the same on both sides".
- (e) "emend had written `#REF!` followed by the address, the form Excel repairs" (lines 94 to 95). This is H 1's conclusion ("So ... the form `#REF!` followed by an address is"), drawn from the variants. It is stated as fact, though the head says inferences say so.
- (f) "All five variants ... were repaired ... (the maintainer's answers, `fill-in-filled.txt`)" (lines 85 to 88). In fill-in-filled.txt, V3's "repair or clean" is empty. V3 as repaired rests on ruling H 1, which is listed but not the source cited.
- (g) "A negative date is fitted to its number signs." (line 161). This is an interpretation of the log's emend_shown `#` at width 1.71. No ruling says it in those words: G 1 says only that Excel shows number signs at any width.
- (h) "The Excel check passes for 0.2.0." (lines 167 to 168). No listed source states that the check passes. Ruling L says only "No output was repaired. No gate item is new" and records the decisions. This is planning's own conclusion.
- (i) "by the spec's decision 1 no corpus workbook goes to the Excel machine" (lines 21 to 22). It rests on the Decisions section, which the head does not list among its sources but which the record cites by name. Acceptable under your instructions; noted only.

None of (a) to (i) contradicts a primary except (c) and (d), which do not match the log as printed.