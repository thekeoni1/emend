# M10 part 5 P4: independent check 1

A fresh subagent given only specs/0058 (P4, Acceptance, ruling E 3) and
specs/0053 (P1, ruling A), planning's two messages for this phase, the
phase's diff 7dc860c..8cfdf2d, the staged record, the draft report and the
logged run's gate.log, read-only, briefed with no home path. Its answer
follows verbatim, extracted from its transcript; the answer's sha256 is
78fc4bc5e1fb9df7d771841b05829a9377bd756b1247e4f00302ac7901234e55. It holds
no home path, so nothing in it is changed.

---

1. PARTLY

The commits do what the spec and brief ask, and nothing outside them. Three sentences need fixing, and several carry no citation of their own.

What holds:
- The doc commit c8bcda3 changes only specs/0058 and ROADMAP.md. Their blobs hash to the hashes the brief names (46a98b6d..., 39c0e3c3...).
- The code commit a89ad81 changes only the version line in crates/emend/Cargo.toml and in Cargo.lock, 0.1.2 to 0.2.0 (gate.log line 560).
- The texts commit 8cfdf2d changes only CHANGELOG.md, README.md, and doc comments in autofit.rs, lib.rs and package.rs. gate.log line 620 shows 32 changed source lines, all doc comments.
- No U+2014 in the diff, which has 0 such bytes. No dash used as a pause in any added line.
- The stale spots the brief named are gone: both 456264 sentences now read 456360 (the 0.1.2 figure 456264 stays only as the comparison), and "#REF!A1", "part 5's Excel check" and "keeps the cell after" are gone. "Milestone 10's part 5" and "Excel has not" are gone from README.md, autofit.rs and package.rs. "Out of scope by design" no longer appears in any file outside specs and records.
- The removed sheet-limit sentence, which said a removal leaves chart series, is correctly gone.
- The remaining "#REF!A1" in crates/emend/src/refs.rs:164 (Sheets::Deleted) was kept by ruling M 3(b). The "part 5" mentions in cells.rs refer to an older milestone and are not stale.
- The five limits of P4 point 3 are present under "### Limits of 0.2.0": tables and anchors (citing decision 3, which reads as cited), one edit per write, pending edits, substitute fonts, and hyperlinks to a removed sheet.
- The staged gate.log is byte-identical to the logged run's log (cmp equal, sha256 3be7338f...).

Checked against their records and correct:
- The five Excel items match "What 0.2.0 documents" in records/excel-check-m10-2026-12-11.md, including 1.14, "within about one digit" and "number signs at either width".
- Case 4 is delete-rows:Rules:2:1, and the rule and validations C2 and C9 are "equal" in compare-round2.txt lines 117 to 119.
- 99 written, 11 chart formulas and LibreOffice opening 99 are in records/logs/m10p5-p3a/README.md.
- 2232/2403/171 and "kept" are in records/logs/m10p3-p3/README.md line 135.
- The CHANGELOG "Changed" bullet matches 0058 rulings A 2 and B 2.
- 456360, 2392, 58332, 104040 and 54000 are at gate.log lines 4941 to 4944.

Sentences that claim more than their cited record holds:
- README, the remove_sheet paragraph: "a chart series formula's rewrite alone sets nothing" cites ruling H 3 and records/logs/m10p5-p3a/README.md. Neither says this. It comes from 0058 ruling I 6. The same goes for "neighbouring worksheet": H 3 says "sheet", and the worksheet-only order is ruling I 2. package.rs cites "rulings H 3 and I"; the README omits I.
- README, same paragraph: "`SUM(First:Data!B2)` reads `SUM(First!B2)` when `Data` follows `First`". By H 3 this holds only when Data directly follows First among the worksheets. Otherwise the end moves to the sheet before Data. The package.rs doc has the same wording.
- README: "emend now writes `#REF!` whole, as Excel does; this comparison was not made again." It has no citation. The support is ruling H 2/H 3, and the Excel record notes that Excel's saved form was read only for some cells.

Sentences without their own citation:
- In the README limits list, "one shift, rename or removal", "Autofit does not see edits not yet written" and "Hyperlink locations ... are left" cite nothing. They repeat specs cited earlier in the README (0055, 0056, 0057).
- In the README Excel paragraph, "within about one digit" and "1.14 digits" come after the record is cited, several sentences earlier, not beside their own numbers.
- In the CHANGELOG Measured bullet, "96 more than at the 0.1.2 manifest" cites only records/logs/m10p5-p4/gate.log. That log does not print 96; it is 456360 - 456264, with 456264 from records/logs/m9p3-p1/gate.log (also 0058 ruling B 6).

2. YES

- The gate: nine PASS lines (line 638).
- msrv: 8 commands, each exit 0, test counts 547, 1389, 547, 1389, "PASS msrv 1.89" (lines 4615 to 4618).
- Docs with every feature (line 4626) and with none (line 4631). Minor: the all-features docs finished in 0.02s, which means the gate's doc step had already built them in the same target. Exit 0 stands.
- The six probes, the budget 989576 - 533216 = 456360 with 2392 under the ceiling, and the costs (lines 4934 to 4946). The baseline 533216 is read from records/size-m8p2-2026-11-10-8065795.md (lines 4926 to 4927).
- The CHANGELOG date equals the committer date in UTC, 2026-12-11 (lines 4950, 4955). The 0.1.2 entry and everything below it are 7dc860c's byte for byte (cmp after line 4955).
- The packaging dry run (lines 5093 to 5325):
  - The archive sits outside any repository.
  - 87 names, with the src/ and template/ names exactly the tree's files (line 5191).
  - Against v0.1.2's list, none gone and 12 added, exactly the new source files (lines 5294, 5295).
  - No example and no CONTRIBUTING.md.
  - "Packaging emend v0.2.0" and "Packaged 87 files" (lines 5320, 5321).
  - Exactly ruling B's three warnings and no error (line 5323).
- Tokens: ANTHROPIC_API_KEY unset, and both cargo token variables absent (lines 493 to 496).
- No U+2014 at the release commit (line 5328).
- Privacy: 3 commits, 3326 blobs, 0 findings (lines 5332, 5335).
- Ruling E 3: free space 216 GiB checked against the 40 GiB stop before building (line 491). After the summary, the target size 5079199744 is printed and then rm -r "${TR:?}" runs (last lines). Exit status 0.

3. YES (with one caveat)

Every number and quoted string I checked is in a primary:
- gate.log: sha256 3be7338f..., 5355 lines. 122 lines end "as-expected" and none ends ": no". FINDING lines 0, not as expected 0, exit 0, target 5079199744.
- The driver: sha256 5e1561dd..., the same as gate.log line 10.
- The size record: sha256 cc9b37b8..., 53 lines. Its line ranges 4748 to 4925 and 4926/4927, toolchain line 502, and the six totals match the log. "16 section bytes larger" for rowcol, rowcol,refs, read and readautofit, with format and autofit unchanged, matches records/size-m10p5-2026-12-11-78faaee.md.
- The record README: sha256 2afa5c35..., 93 lines. Every line number it cites (486 to 504, 491, 494, 496, 505 to 625, 535, 560, 620, 638, 4615 to 4618, 4626, 4631, 4632 to 4946, 4934 to 4944, 4949 to 5092, 4950, 4955, 5090, 5093 to 5325, 5191, 5294, 5295, 5320, 5321, 5323, 5326 to 5340, 5328, 5332, 5335, 5337) holds what it says. The start and end times match.
- The draft report's other figures are all in the log: 989576, 456360, 2392, 58332, 104040/54000, 87, 12, msrv 1.89 with 547/1389, and 3 commits / 3326 blobs / 0.
- No home path in any of the four staged files.

The caveat: the d1 figures are in no committed primary. I checked them against the phase build directory, which is uncommitted:
- The d1 driver hashes to 8cb9fe98... and the d1 log to e8e06942....
- The d1 log has 120 lines as-expected and one "no", at line 5016 ("README no longer holds 'part 5'"). "Checks and controls not as expected: 1", exit 1.
- The two drivers differ in one line, 307, the narrowed patterns.
- "Milestone 10's part 5" occurs 0 times at 8cfdf2d and 2 at 7dc860c. "part 5's Excel check" occurs 0 and 1.
- No run target remains. dev-target still stands, and the README says it is removed after the record commit.