# Independent check 1, Milestone 10 part 4 P2

A fresh general-purpose subagent, given none of the conversation, read
five frozen files under `<phase>/ic/` (sha256 in `<phase>/ic-inputs.sha256`):
the spec at e38e794 (d8b9effe90ad5a328bb771f59bb2b9f7aaf624386eb44d2c323485e3aabd561e),
the diff 3ee66b2..e38e794
(c1e2c9138a4e688384a1fddf999f815598512bced139e88001a71dfb4a1e7ba1),
the README draft
(212f508494c70b98c203321dfcd4ccaed5a2d104470cc94780fe38c893e957dd),
gate.log (11e657006f7622d1a3153fff97e8200ed7855989e0311217b0be8b45ce15fc96)
and the size record draft
(b8f7f0328e7e5d5ec28676943b70f43117a0003875789dcbbcaa0f78e32eef32), and
answered the three questions of CLAUDE.md. Its answer follows verbatim,
extracted from the agent's transcript (its last assistant text, sha256
d8a42551891f9e51f643c3b5c01634e35b9c7d26ee3f7fda094e1739dac2381a).

---

1. Does the diff do what the spec says, and nothing else? PARTLY.

Matches the spec:
- Feature line `autofit = ["dates", "read"]` (range.diff 22-24; gate.log 694-695). The crate tree is emend, quick-xml and zip (gate.log 688-691).
- `pub mod autofit` is behind the feature (range.diff 2484-2486).
- The public API is the three Package calls with the spec's signatures, `AutofitReport` with eight u64 counts, and `text_width` (range.diff 324-437; gate.log 703-715).
- Name map: 23 entries, case ignored; any other name or no name goes to Liberation Sans as substituted. Test at range.diff 659-689. This matches ruling C exactly (range.diff 136-171).
- Built-ins: rendered 0, 1-4, 9, 10, 14-22, 37-40, 45-47, 49; estimated 5-8, 11-13, 41-44, 48, with 27-36 and 50-58 having no code. This matches ruling B (range.diff 1214-1262).
- Custom codes are classed, and those that fail are estimated. `[h]` is allowed only in built-in 46, a condition bracket goes to the estimate, and more than four sections are estimated (range.diff 1266-1287, 1425-1453, 2414-2430).
- Pixels: size x 96 / 72 / units per em, summed then rounded up. Maximum digit width is a half rounded up, minimum 1. Width = (px + 5) x 256 / mdw, truncated, capped at 255 (range.diff 248-305). The 7 for Calibri 11 and for Arial 10 is asserted (range.diff 715-718).
- Size fallback to the default font, then 11 (range.diff 236-244). Italic is ignored and bold is honoured (range.diff 692-704). Dates use `Epoch::of` (range.diff 450). No trimming, and control characters count 0 (range.diff 216-220).
- Errors: INDEX_OUT_OF_RANGE and "no such part" are tested (range.diff 1081-1107). The one package.rs change is the `pub(crate)` on that constant (range.diff 2498-2500).
- Ruling F 2 is done in the crate (`plain_literal` at range.diff 1586-1608, used in `class` at 1372) and in the survey (range.diff 2672-2675, 2700-2730). Tests at range.diff 1135-1150, 2433-2452 and 2759-2765.
- Ruling F 3 is done (range.diff 455-465) and tested with substituted 0 (range.diff 1109-1133).

Problems:
- Point 9 says a malformed worksheet "is the error `cells` gives". `fit` calls `sheet_settings(part)` first (range.diff 442-448), so a malformed sheet probably fails there with whatever that call returns. The module doc says both things at once (range.diff 96-100 and 426-429). There is no test.
- Point 8, the one-edit rule with the repair switch on, has no test. It is asserted only in a doc comment (range.diff 395-396).
- The test at range.diff 720-722 claims to check 15 points ("at 15 points 10.14"). But `at` passes the 11-point `calibri()` as the font and puts 15 only on the default, so it actually checks 11 points. The test is misleading, though not wrong.
- Not called for in P2: lib.rs rewords the crate's scope statement ("emend's core has the scope ... Reference repair and column autofit are features", range.diff 2470-2474). The spec puts crate documents in P3. ROADMAP.md line 10 also has an unbalanced parenthesis ("`autofit`); decisions 5 and 6 A: ...)"), but that is a doc commit, not the implementer's code.

2. Does gate.log contain every required line, and does it end all as expected? YES, with two caveats.

Present:
- The gate's nine PASS lines, including host and i686 (gate.log 717-728).
- The 34 autofit tests by name and count on both targets (gate.log 774-775, 819-820), width-table 6 (836) and survey 7 (852).
- The full suite (2247).
- Clippy and doc with no feature, `autofit` and all features, plus the size probes (2249-2275).
- msrv (6190-6193).
- The probe 989480 and budget 456264, each checked (6314-6315).
- Two costs, 103276 and 53172 (6312-6313), as ruling E asks.
- The text, email and privacy scans (6389-6401).
- 22 controls. 102 lines end "as-expected" by my count, and none ends "no".
- The log ends "FINDING lines: 0", "not as expected: 0", "all as expected: yes" and "script exit status: 0" (6415-6419).

Caveats:
- (a) Line 6193's label says "1374 with every feature" while the value checked is 1376 (lines 91 and 6192). The label is wrong even though the check passes.
- (b) The spec requires "the record's files scanned before the record commit". gate.log scans the range's 11 files only (6388), not README or independent-check-1.md. That scan is still owed.

3. Does every number and quoted string appear in a primary? PARTLY.

Verified: all four probe totals and .text sizes, the arithmetic (103276, 53172, 456264, 2488, and +64 against ruling F 6's 103212 and 53108), the timestamps, the script sha256, and the cited lines 2, 6, 8, 10, 91, 557, 575, 577, 641, 667, 686, 688-691, 708, 712, 715, 728, 774-820, 836, 852, 2247-2275, 6192-6193, 6195-6295, 6310-6315, 6378-6401, 6407 and 6415-6419.

Not in a primary, or wrong:
- The README cites "gate.log line 695" for the feature line. The feature line itself is 694; 695 is the check line for it.
- The README says ruling F "accepted 19 as built". Ruling F 1 lists 18 choices as accepted (spec lines 411-415). Choice 10 only "stands for P2" pending another ruling (F 4).
- Choice 13's earlier behaviour ("Liberation Sans, substituted, maximum digit width 8") cannot be seen: the range diff only shows the state after the fix.
- Dry run d1 cannot be checked: "89 as-expected and 2 'no'", driver `dd36a177`, the `default = []` story and the zip-xml reader story. The README admits those logs are not in the record.
- Dry run d3 ("102 ... 0 'no'") cannot be checked either.
- d2's 95/0/0 and 538ea5f8 are in the spec, at ruling F's first paragraph.
- The size record's dry-run probe totals 1092692 and 1155780 appear nowhere. They are derived from ruling F 6's costs on the assumption that the format and read probes were unchanged at d2.
- "Planning's ruling G ... given in planning's message" is not in a primary.
- The size record cites `records/size-m10p3-2026-12-10-127f321.md` as holding the other probes' figures. No primary shows it.
- "The core probe links none of it" is supported only by the 989480 check, not shown directly.
- The size record's Profile line takes lines 641 and 667 as proof that the workspace Cargo.toml was untouched. That holds only together with line 682, which covers the doc commits.
- Choice 6's "an elapsed bracket only in 46" and choice 2's "0.0001, 1E-05" are supported (range.diff 1268-1270 and 2310-2312). Choice 5's "6:00 PM" is supported (range.diff 2358).
