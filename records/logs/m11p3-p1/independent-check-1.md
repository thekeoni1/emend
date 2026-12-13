**Independent check of M11 part 3 P1. Answers: 1 YES, 2 YES, 3 PARTLY. No privacy concern.**

All inputs were read from <scratch> only. No file was modified and no cargo, git or network command was run. My working copies went to the scratchpad directory one level above <scratch>.

## 1. Does the diff do what the spec, the brief and the rulings say and nothing else? YES

- **Doc commit.** code.diff lines 18-348 touch ROADMAP.md, specs/0062 and specs/0063 only. The specs/0063 text taken from the diff has sha256 4687bf6b..., the same as spec-0063.md and the brief. run.log lines 534-540 show the three files alone and the brief's hashes as-expected. I could not hash the ROADMAP and 0062 blobs myself, because only their hunks are in the diff.
- **Code commit scope.** It touches CHANGELOG.md and tools/calc-survey/src/{byfunction.rs, byfunction/tests.rs, compare.rs, compare/tests.rs, main.rs} only (run.log lines 541-548). No crate, manifest or lock changed (line 550).
- **CHANGELOG.** code.diff lines 15-23 add one sentence after "the largest difference is 128 bytes.": "The `refs` row was measured again after the lexer's fix; its figures are in the `refs` bullet under Fixed." The rest of the hunk is a reflow; "The `refs` row now also gives the lexer's cost alone. No library code changed" is word-identical. This matches the brief point 2 and ruling S 1.
- **The new mode's counts.**
  - byfunction.rs (code.diff lines 497-506) writes `fn.<p>.cells.<NAME>`, `fn.<p>.<plan>.<NAME>` and `first_set.<p>.cells|<plan>`.
  - A first-set cell needs every function in the 33, no other function, no name, no table and no unlexed text (lines 484-489).
  - main.rs `print_functions` (lines 916-1020) prints, per producer, the 52 not called (`functions_uncalled.<p>`) and the `excel_function` names with their cell counts.
  - FIRST_SET (33) and PART_4 (19) equal the spec's lists (lines 397-456).
- **Exact producer match.** compare.rs `application()` (lines 744-779) matches the exact local name, with or without a prefix and with or without attributes. Its test is at lines 804-827 and covers the prefix, attributes, a `xApplication`/`ApplicationName` decoy, a closing tag, an empty element and a two-colon name.
- **Tests.** 5 in byfunction plus 1 in compare, which equals "Six tests" in commits.txt. Each passed on both targets (run.log lines 1186-1191).
- **Plain survey unchanged.** The only change to Survey mode is the extra `--functions` exclusion (code.diff lines 881-885). survey.txt is cmp-equal to the recorded one (run.log line 1236). I also checked it here: survey.txt and p2-survey.txt are both d6b96f2c....
- **Minor points (not scope violations):**
  - (a) The docstring at code.diff line 742 says "a comment or processing instruction are passed over". The scan advances `<` by `<`, so an `<Application>` tag written inside a comment's text would still be matched, and no test covers that case. The corpus is not affected, since compare.txt is unchanged.
  - (b) `pub(crate) mod tests` and `pub(crate) fn book_with_app` widen test-only visibility so byfunction's tests can reuse the fixture. This is inside tools/calc-survey.

## 2. Do the logs contain every line the brief and rulings require? YES

- **Driver named by ruling B.** run.log line 11 gives script sha256 fdb3f025..., equal to m11p3-p1-run.sh. The script embedded in run.log lines 12-497 is diff-identical to that file. The invocation names e6ccf42 (line 9).
- **Logged run against dry2.** It differs from dry2-run.log only in the start time, the df figure, cargo timings and test output order.
- **Producer totals.** 17/17/5 as-expected at line 1287, and again in the totals (`producer.excel 17`, `other 17`, `absent 5`) and in the check after the totals.
- **compare.txt.** cmp-equal to the recorded one (line 1289). Locally compare.txt and p2-compare.txt are both b156c3c1....
- **Other lines.** Gate nine PASS (lines 594-604). Tests 54 on each target (lines 1012, 1078). The survey cmp (line 1236) and proof cmp (line 1276) are present. Totals are 111/0, 0 FINDING, STOP 0, exit 0, 0 home paths (lines 1614-1626).
- **Driver change between dry1 and dry2.** `diff m11p3-p1-run-dry1.sh m11p3-p1-run.sh` shows only:
  - line 339, FN_KEY_RE's first segment `[a-z_]+` becoming `[a-z][a-z0-9_]*`;
  - lines 376-377, the control's planted file gaining the line `summary\tfunctions_called_outside_the_52\t0`, **and** its accept message changing "three allowed lines" to "four allowed lines".
  - Discrepancy (small): ruling A allows "the control's added line, nothing else". The message wording change is beyond the literal text, although it follows from the added line. Ruling B says planning read this diff and accepted it.
- **dry1.** The driver is a881be77... (dry1-run.log line 11), with 110/1, the "no" at line 1296 and exit 1. Rerunning dry1's pattern over functions.txt rejects exactly one line, `summary functions_called_outside_the_52 0`, and the dry2 pattern rejects 0.
- **Base driver.** p2-p3-driver.sh is ad96320b..., as the driver header names it.
- **Ordering point for planning (not a log defect).** The brief said ONE dry run. A second one exists, authorised by ruling A.

## 3. Does every number, name and quoted string in the draft appear in a primary? PARTLY

- **Tables.** Rerunning `awk -F'\t' -f fntables.awk functions.txt` gives output byte-identical to draft lines 75-188 (`diff` empty).
- **Independent recount from functions.txt.**
  - First-set functions not called by Excel-written cells, 18: NOT, TRUE, FALSE, ABS, MOD, ROUND, AVERAGE, MIN, MAX, COUNTA, LARGE, RANK, SUMPRODUCT, COUNTIF, COUNTIFS, AVERAGEIF, ROWS, OFFSET.
  - Part 4 functions not called by Excel-written cells, 10: DATEVALUE, EDATE, EOMONTH, NETWORKDAYS, LEFT, LEN, TRIM, UPPER, PMT, SLOPE.
  - Called by no cell, 11: NOT, ABS, MOD, COUNTA, ROWS, OFFSET, then DATEVALUE, LEFT, LEN, TRIM, UPPER.
  - All three lists match the draft. They also agree with the tool's own summary lines (`functions_uncalled.excel 28`, `first_set_uncalled.excel 18`, `functions_uncalled.all 11`).
- **Files table hashes.** All 10 checkable hashes match sha256sum: run.log 9a214167, functions.txt 41e3d00c, compare.txt b156c3c1, survey.txt d6b96f2c, proof.txt fba4668d, m11p3-p1-run.sh fdb3f025, m11p3-p1-run-dry1.sh a881be77, dry1-run.log 0cb690e8, dry2-run.log 4a6302a8, fntables.awk c64de748. The four output hashes also equal the ones run.log printed (lines 1222, 1243, 1283, 1294).
- **Cited lines.** run.log lines 604, 1012, 1078, 1185, 1236, 1276, 1287, 1289, 1294, 1604, 1614 and 1626 say what the draft says, as do the start/end times (lines 2 and 1618) and dry1 line 1296. "functions.txt is the same bytes as dry1's and dry2's" holds: both dry logs print 41e3d00c at line 1294.
- **Discrepancies:**
  - (a) Draft line 11: the subject of 3c6dc15 ("M11 part 2 close-out: the size paragraph names the refs row's record") appears in no supplied primary. run.log line 526 gives only 3c6dc15 as 09fc4d8's parent. The 09fc4d8, 604755f and e6ccf42 subjects do match (run.log lines 524-526, commits.txt).
  - (b) Draft lines 16-18: what 99ec8e4 contained ("put the function name in the middle of its keys", "counted 'not called' against the 41 ... instead of the 52") and "by amendment before any run or report" are not in any primary. rulings.md line 30 confirms only that 99ec8e4 was amended. All three logs run at e6ccf42 (line 9), which is consistent with the amendment coming before any run, but does not prove it.
  - (c) Draft lines 58-59: "Ruling A changed that pattern and added the line to the pattern's control, nothing else" leaves out the accept-message wording change (see point 2). The implementer made the change and ruling A accepted it, so "Ruling A changed" is also loose.
  - (d) Draft lines 3-5: "(given 2026-12-13 by message)" can be read as applying to specs/0062 rulings O 2 and S. Those are committed text in specs/0062 (doc commit), not messages; only the brief and rulings A and B came by message.
  - (e) Draft line 48 cites the 5 byfunction tests (line 1185) but not the exact-match test that ruling O 2 requires (run.log line 1186). This is an omission, not an error.
  - The README's own hash and independent-check-1.md were not available, as stated in the task.

## Privacy

No concern found.
- functions.txt passes a strict pattern (12-hex id, total, summary or excel_function; key; count or yes/no). Every uppercase name in it is one of the 52 listed functions.
- compare.txt, survey.txt and proof.txt hold only id, total, summary and rule lines.
- No file holds a non-ASCII byte. The logs, draft and awk script hold no `/home/` path.
- The draft holds ids, keys, counts and listed function names only.
- Test fixtures in code.diff are fictional (`Rate`, `T[x]`, `SomeOtherTool`).
