Independent check, M10 part 2 P1

1. Does the diff do what the P1 spec says, and nothing else?

YES, with minor notes.

Scope:
- The code commit touches five files and no others: refs.rs, refs/repair.rs, refs/repair/tests.rs, refs/tests.rs and tools/ref-survey/src/main.rs (code.diff; gate.log lines 554-563).
- refs.rs changes only in three renamed lines and adds `pub(crate) mod repair;` (code.diff lines 9-10, 18-19, 27-28, 36; gate.log line 598).
- The survey changes one line, and its label "qualifier.no_sheet" stays the same (code.diff line 956).
- package.rs, the package directory, Cargo.lock and every manifest are unchanged (gate.log lines 571, 573). Nothing from P2 is present: no switch, no write path, no report call.
- The signature has `Shift {axis, at, count, insert}`, `Repaired {Unchanged, Changed {text, changed, removed}}` and `repair(formula, shift, sheet, in_sheet) -> Result<Repaired, Unreadable>`, all pub(crate) (code.diff lines 78-103, 287-292). This matches the brief's inputs and three outcomes, and ruling A 2.

The rule against "The rule on one reference":
- Cell, area, whole-column and whole-row are handled as an index or an interval on the shift's axis. A component on the other axis is left alone: the `_ => Outcome::Unchanged` arm at code.diff line 203 covers whole columns under a row shift and whole rows under a column shift.
- `$` is preserved because push_reference writes `component.absolute` back (lines 263-265). Absolute and relative components move the same way.
- An unchanged reference is never rewritten. The text is sliced from the input, so it is copied byte for byte (lines 304, 312, 325).
- A changed reference is written with upper-case column letters (push_column, lines 235-247). The qualifier is kept because the body starts at `q.range.end + 1` (line 311).
- On deletion, a reference wholly inside the deleted range becomes `#REF!` after its qualifier (Interval::Gone, line 166; lines 316-317). An area partly inside is cut to what survives (lines 167-171).
- On insertion, a cell moved past the grid becomes `#REF!` (line 188), and a grown interval is clipped with `b.min(limit)` (line 197).
- An interval moved wholly past the grid becomes `#REF!` (line 199). The spec text says only "clipped", but ruling A 3 1(c) accepts this.
- Each span is repaired on its own, and the operators between spans are copied (lines 296-321).
- I checked the interval arithmetic for deletion (start = a or k; end = b - n or k - 1) and for insertion. Both are correct. I also traced the reversed-corner handling (line 193) against the "B6:A3" -> "B8:A3" case, and it is correct.

"Which references name the shifted sheet" (names_sheet, lines 218-232):
- An unqualified reference counts only when in_sheet is true. This means an unqualified reference in a defined name is left as written.
- A reference with a workbook index, or with a qualifier that is not Sheets::One (a sheet range, NoSheet, Deleted), is left as written.
- A quoted qualifier's inner text has doubled quotes undone, then is compared without regard to ASCII case. That is what the spec asks.

Unit tests against the Acceptance's first bullet and the brief:
- Each form is tested against before, at, after, inside, straddling and the grid's edge on both axes (row_insertion, row_deletion, column_insertion, column_deletion, deletion_from_the_first_index).
- `$` is tested, including mixed `$`.
- Qualifiers are tested unqualified, qualified, quoted, unquoted and in mixed case, both in the shifted sheet and outside it (lines 609-702).
- Each kind left as written is covered: workbook index, sheet range, deleted-sheet qualifier, structured reference, name, function and text (lines 706-750).
- Unreadable input is tested (line 795). The insert-then-delete round trip over a table of formulas is tested (lines 829-874), with a guard that the insertion actually changed the text (lines 877-897).
- The coverage gaps are small. On the column axis, qualifiers are exercised only under deletion (lines 655-664), and there is no mixed-`$` area on the column axis.

Notes, not blocking:
- (a) Shift's preconditions are documented but not asserted: `at` from 1 (line 81) and `count` at least 1 (line 83). If at = 0 and count = 0, the deletion branch computes `k + n - 1` (line 162) and underflows u64. That would panic in debug builds and wrap in release. P2 should guarantee these values at the caller, or the rule should assert them.
- (b) push_column has room for three letters only (line 236). That is safe only because every index is checked against LAST_COLUMN first, which it is (lines 187, 195-197).
- (c) The module-level `#![cfg_attr(not(test), allow(dead_code))]` (line 69) is a temporary measure until P2 calls the code. The README discloses it.
- (d) The diff itself does not show that `refs` sits behind the feature. Evidence for it is indirect: refs tests are run with `--features refs`, and clippy and doc pass with no feature (gate.log lines 2032-2040).

2. Does the log contain every line the spec and brief require for this phase?

YES. One observation about timing.

- Doc commit, rule GN: three files alone (line 532), each named in the message with its blob's sha256 (lines 541-543), and those hashes equal the brief's (line 544). The brief's hashes (planning-brief-and-ruling-a.txt lines 243-245 of my concatenated read) match commit-messages.txt.
- The code commit's file list: lines 554-563.
- The gate on both targets: "PASS host" and "PASS i686" among nine PASS lines (lines 691-699), checked at line 701.
- The refs tests on both targets: host, 34 ran, each named test ok (lines 747-750). i686, 34 ran (lines 1407-1410). The 13 repair tests are listed by name at lines 711-722 and 744. The full crate runs 579 tests on each target (lines 1348, 2008), and the survey runs 5 on each (lines 1364, 2024).
- msrv: "PASS msrv 1.89" (line 5825) and the eight commands with counts 545/1281 (line 5828).
- Two probes: the format probe is 989480 (lines 5867, 5915) and the budget 456264 (lines 5912, 5916). The refs probe is measured at 996220 (line 5895) and printed without a check (line 5918), as the brief says.
- Privacy over the range: "privacy: 2 commit(s), 3185 blob(s) scanned, 0 finding(s)" (line 5928), checked at lines 5930-5931.
- Tree clean: line 523.
- Summary: "FINDING lines: 0" (line 5937), "checks and controls not as expected: 0" (line 5938), "yes" (line 5940), exit 0 (line 5941).
- The driver fix in driver-d1-to-logged.diff is exactly ruling A 1. It is the 5-line diff, it appears in the printed driver at log lines 394-395, and its check reads as-expected at line 5909.

Observation: the tree-clean check runs only once, near the start (line 523), before any build. No clean check is printed at the end of the run. The brief does not say when the check must happen, so I do not count this as a gap, but planning may want to know.

3. Does every number and quoted string in the two drafts appear in a primary?

PARTLY. Every line number cited in either draft points at the stated content. I checked lines 2, 5, 10, 492, 496, 508, 513, 523, 544, 563, 571, 573, 598, 609, 624, 627, 650, 678, 680, 688, 701, 749, 1348, 1364, 1409, 2008, 2024, 2035-2066, 2070, 5828, 5832, 5848, 5853, 5867, 5871, 5876, 5881, 5895, 5902, 5909, 5911-5916, 5918, 5921, 5922, 5928 and 5937-5941. The following also check out:
- gate.log's sha256 e5d6bd34...3aaf matches the file.
- The driver sha256 c52fe527... is at line 10.
- The 30 tools are at line 9.
- 21 + 13 = 34 tests is confirmed by counting refs::tests and refs::repair::tests lines in the host run.
- The "1 ignored" test, zip64_replace_in_an_archive_over_4_gib, is at line 820.
- The only "warning" text in the log is in `-D warnings` flags.
- The two overlapping globs are confirmed in the printed driver (log line 446).
- ".text" values 771699 and 777059 are at lines 5853 and 5881.
- 533216 is at line 5902.
- The "5 lines" for the d1-to-logged driver diff is correct: the diff file has 5 lines.

Not supported by any primary among my files:
- README lines 40-53 (dry runs d1 and d2). There is no primary for any of these: d1's driver sha256 5ea7f2fe05becf1987fad74db4ed51636bdd302c6e746631fddad45ea78fd15a, "106 checks as expected", d1's single "no" and its quoted line, exit 1, "Every check of the code read as expected", and d2's "107 checks as expected, 0 FINDING, exit 0". What I can say is that they are consistent with the logged run: it has exactly 107 ": as-expected" lines, and the fix replaced one fixture check with one size check. The cause given for d1, that the fixture helper refuses an empty fixture since specs/0054 ruling E, is consistent with the driver diff and with log line 5909, but specs/0054 is not among my files.
- README lines 6-7: "written into the spec after this record commit" is a future statement.
- README lines 130-133: that the record files will be scanned before the record commit is a future statement.
- README line 55: "specs/0050 ruling H". The ruling is not among my files, although the log form it describes matches gate.log.
- README lines 58-60: "before it makes its directory" is supported by the printed driver (log lines 30 and 67), not by a result line.
- Size record line 3: "stripped". Nothing in the log shows the binaries are stripped; it shows only `--profile size` and `size -A`.
- Size record lines 11 and 37: the file name records/size-m10p1-2026-12-09-e64878b.md. The log has only the commit e64878b (line 574); the record name is not in any primary.
- Size record lines 54-56: "The repair rule is not linked by the probe" is an inference. It fits the unchanged 996220 (line 5918) and the dead_code allowance, but nothing measures it directly.
- Size record line 24 and README line 26: the profile's location in the workspace Cargo.toml, and the new size record's file name. Neither appears in a primary. What the log does show is that the manifests are unchanged (line 573).
