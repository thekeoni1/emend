# Independent check 1 of M11 part 6 P3b

A fresh subagent, given only the spec (specs/0066 at b0a48f4, rulings K and L as quoted in the draft README), the diff 7dd00e1..b0a48f4 (specs and ROADMAP excluded), the commit messages, the draft README, the two run logs, the rows file and the driver with its helpers (inputs sha256 in <phase>/ic-inputs.sha256), and not the conversation, answered the three questions of CLAUDE.md. Its answer follows verbatim.

---

1. PARTLY. J 1 to J 13 are each implemented as ruled, and each has a test that holds round 2's value. Two documentation duties are not fully met, and a few changes go past what was read.

Agreements (diff.patch):
- J 1 to J 3: `near()` is `r.abs() <= 4.0 * f64::EPSILON * max(|a|,|b|)` (diff.patch about line 158). Outer::Chain covers + - = <>; Outer::Sum requires exactly two non-empty arguments, each one number. The test `an_outermost_sum_or_difference_near_0_is_0` holds R85a to R85n, R85i, R85p at three magnitudes and k 1 to 128, R85p25 to R85p30, R84p145 before and after, R87k and R87l, and `IF(...)` not outermost.
- J 4: `(n / d).abs() >= 1e15 / 7.0` gives #NUM!. Tests: F05t012, F05t013. The doc states the unread range.
- J 5: the odd-root branch and fixed notation to exponent 15. Tests: R86c, R87b. The power's unread range is stated.
- J 6: IFERROR is unchanged. Empty gives 0 in `numbers()`, a value to COUNTA, FALSE to AND. SUM, MIN and MAX are stated unread.
- J 7: LEFT, UPPER, MOD of a tiny negative, LARGE, COUNTIF `<>`, EDATE/EOMONTH/NETWORKDAYS on booleans, February 1900, DATE's month, PMT, SLOPE, INDEX and the SUMIF cut. Each has a test citing round 2's cases, and each module states its unread edge.
- J 8: `=` reads a text cell as a date; DateTextNotRead is refused at the function's name. Test `COUNTIF(B1:B1,43832)`.
- J 9: `text_to_number_in_arithmetic`. Criteria keep `text_to_number`. The doc names English (United States) and says criteria were not read.
- J 10: `cut_to_cell`, with a test for the split pair. The doc says that case is unread.
- J 11: `name_is_the_sheets` and the Unknown scope are removed from eval, graph, recalc, recalc/book, calc-survey and the excel-set tests. `workbook_name` stays.
- J 12: Part::Short gives #REF!, and this row works from any sheet. The module text records the replaced D 4 wording.
- J 13: `xml:space="preserve"` is added for a space, tab, LF or CR at either end. The reader test `a_cached_text_reads_the_same_with_and_without_space_preserve` holds the same text with and without the attribute. The doc says it is Excel's form for a space and that a tab was not read back.

Disagreements:
- J 2 and J 3: the docs do not say "unread" where the rulings ask. eval.rs (about lines 18 to 21) says "the order operators, any other `SUM` and every operation not outermost ... keep the IEEE result". J 2 asks that any other SUM be "stated unread", and J 3 asks that the documents say "the order operators are unread". Neither word appears for these two.
- J 5: `general()` now writes every exponent-15 number in fixed notation, e.g. the test `-1234567890123456&""` gives "-1234567890123460". Only 1E15 was read. The doc marks only "from exponent 16 up" as unread, so the rest of exponent 15 is implied read.
- J 9: the new reader is also used for a function's number argument (eval.rs `number()`; the test `SUM("(1)",3)` gives 2). This is beyond the `+0` cases read and is not stated as unread. The commit message says it; the ruling does not.
- Things no ruling asks for, all consequences of J 1 and J 12 and documented:
  - the fixture recalc-control-3.xlsx is rewritten (binary; the README hunk explains why);
  - harness test counts change;
  - the calc-survey third-set C2 moves to the long form;
  - AVERAGEIF is cut like SUMIF (stated unread).
- Comments cite cases not in ruling I's lists: F24t005, F19t022/F19t023 "agreed", F27t016 "agreed". These cannot be checked from my inputs.
- J 12's "specs/0065 not edited" cannot be checked, because specs/ is excluded from the diff.

2. YES, with one gap: round 2's returned files are not hashed in the log.

| Requirement | run.log line |
|---|---|
| I 12, set unchanged | 3251 to 3255: cases, edits, manifest, carried and checklist each "is round 2's, byte for byte ... as-expected" |
| I 12, inputs | 3266 to 3294: inputs.py cell by cell, "workbooks: same 174, differ 1" |
| I 12, results regenerated | 3250: results-emend.txt afa6d61c... against round 2's 148374c2... |
| I 12, comparison | 3303 to 3310 against `<stage>/returned/results-excel11.txt`; control at 3306 to 3307 |
| I 12, gate rows | 3313 "gate rows now: 0"; class changes 3317 to 3327 |
| I 12, corpus measure by count against 7dd00e1 | 3488 to 3505 |
| J 8 | 3508 "cells that agreed at 7dd00e1 and are now refused as date_text_not_read, both modes: 0" |
| J 13 | 3620, 3627, 3869 to 3873 |
| J 14 | 3522, 3533, 3536 |
| K 2 | 3293 (FINDING) and 3294 ("15 cells (1 + 1 + 13), 0 formula changes, 0 entries..."); 3896 "FINDING lines: 1" |
| K 3 | 987 to 1270 ("a name, a colon and a space (ruling K 3): as-expected", commits 1 to 13); the change is named in the header at 38 to 41 |
| K 4 | 3352 (git archive HEAD beside the old tree); 3354 "the two trees' paths have equal length: as-expected" |

The gap: the log never prints the sha256 of results-excel11.txt (b8872dd0...) or of round 2's comparison.tsv (9f042452...). They are tied only indirectly: line 947 "366 files hashed at the start", line 3892 "round 2's stage is unchanged by the run", and the byte-for-byte control at 3307.

3. YES, with three small exceptions.

Checked against primaries:
- Hashes I computed match the README: run.log c0ebf326..., driver 3f1b0bcf..., dry1-run.log f6a137d1..., inputs.py 207da158..., gates.py bbcf8dc9..., transitions.py b6a43155..., comparison-set11.txt 4f13005c....
- The spec's sha256 50d2c0a1... equals the hash in commit 0959c41's message.
- The dry-run driver hash 8c7591ef... appears at dry1-run.log line 11.
- Every indented line quoted in the README was found verbatim in run.log or dry1-run.log (checked by script).
- All 13 subjects match commit-messages.txt. The 7dd00e1 subject matches the driver's base check (run.log 234).
- Run table:
  - logged run: 194 as-expected, 2 ": no" lines (1 without the summary line), 1 FINDING, started 21:28:26Z, ended 21:46:35Z, "script exit status: 1";
  - dry run: 188 / 5 (4) / 1, started 21:07:03Z, ended 21:25:09Z, exit 1.
- The rows file's class tallies equal the new excel11/read11 lines (excel11: same_double 1051, same 263, refused 40, etc.; read11: same_double 687, differ_value 40, differ_kind 32, recalc_differ 13, etc.).
- Arithmetic checks: 989576 - 533216 = 456360; 458752 - 456360 = 2392; 874372 - 874100 = 272; 875036 - 874780 = 256; 11164 and 11420.
- Rulings K and L are quoted in report-draft.md; I have no other source to compare them against.

Exceptions:
- The design-note hash a46674f2971fd... cannot be checked in full; only the prefix "a46674f2" appears (spec line 1083).
- "the gate's hygiene step refuses a tracked path ending `.tsv`" has no primary in my inputs.
- The Role column's design-note item labels (C 1, C 2, C 4 to C 14, e.g. "J 4, J 5, C 2") cannot be checked without the design note. The commit subjects cite only J numbers.
- "No total of the two passes differs" is inferred from an empty list after run.log line 3535. No line says it outright.
