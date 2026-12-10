## Independent check, M10 part 3 P1 (797163c..127f321)

Files read, and nothing else: spec-0056.md, diff-797163c-127f321.patch, README-draft.md, gate.log, size-record.md and commits.txt, all in the checker directory. Line references are to those files.

### 1. Does the diff do what the spec says for P1 (with rulings A and B) and nothing else?

YES for the code, with the gaps and remarks below. None of them is a deviation from the spec or the rulings.

**The quoting rule (ruling A 1 as ruling B reads it).** `bare` (diff lines 330 to 360) applies each condition.
- The lexer's test: `spans("<name>!A1")` must be exactly one `Span` of `Kind::Reference` covering the whole probe, with an unquoted qualifier, `workbook: None` and `Sheets::One`, whose range is `0..name.len()` (lines 346 to 359). This also requires "one sheet, no other workbook". The spec does not say that, but it only makes the rule quote more, which ruling A allows.
- The character test: every char is `_` or `is_alphanumeric`, and the first is not `is_numeric` (lines 335 to 336).
- The A1 form: `reads_as_a1` (lines 367 to 373) counts leading ASCII letters, which must number 1 to 3. It then needs `bytes.len() > letters` and only ASCII digits after the letters. That is "one or more digits", as ruling B 1 reads it. Letters alone return false.
- The R1C1 form: `reads_as_r1c1` (lines 380 to 400) is case-insensitive. It accepts `R`, then optional digits, then optionally `C` with optional digits, and nothing more; or `C` with optional digits. That set is exactly R, C, RC, R+digits, C+digits, R digits C, R digits C digits, and RC+digits. It is the ruling's set, no more and no less.
- TRUE and FALSE: `eq_ignore_ascii_case` (lines 340 to 341).
- Quoting: a name that is not bare is quoted with each apostrophe doubled (`qualifier_text`, lines 407 to 413). An empty name is quoted as `''`. The spec does not cover that case.

**The removal rule.** `remove_qualifiers` calls `requalify(formula, removed, "#REF")` (line 497). Matching uses `names_sheet(formula, Some(qualifier), sheet, false)` (line 425). That function is part 2's and is not in this diff, so its handling of a workbook index, sheet ranges, ASCII case and undoubled quotes cannot be checked from the code here. The tests check the behaviour instead (see below). Ruling A 5 ("not counted when bytes would not change") is the `== *with` skip at line 428.

**Signatures.**
- `pub(crate) enum Requalified { Unchanged, Changed { text: String, qualifiers: u32 } }`
- `pub(crate) fn rename_qualifiers(formula: &str, old: &str, new: &str) -> Result<Requalified, Unreadable>`
- `pub(crate) fn remove_qualifiers(formula: &str, removed: &str) -> Result<Requalified, Unreadable>`

The helpers (`bare`, `reads_as_a1`, `reads_as_r1c1`, `qualifier_text`, `requalify`) are private. The log agrees (gate.log 1125 to 1139).

**No I/O and no package type.** The new code uses only `String`, `format!` and `spans`. The only import change adds `Span` (diff line 24). The log's grep finds nothing (gate.log 1140 to 1141).

**No change to write paths.** The only code files in the diff are `refs/repair.rs` and `refs/repair/tests.rs`. package.rs and the package directory are unchanged over 797163c..127f321 (gate.log 651 to 652). Each item carries `#[cfg_attr(not(test), allow(dead_code))]`, which shows nothing outside the tests calls it yet.

**The tests asked for.** There are 14 tests (diff lines 263 to 624). The log shows each one ok (gate.log 1286 and 1992).
- **Acceptance, first bullet:**
  - bare to bare (264)
  - bare to quoted and quoted to bare (279)
  - an apostrophe (305)
  - ASCII case only, with letters past ASCII not folded (314)
  - names that read as a cell reference or start with a digit (346, 353)
  - each kind left as written: no qualifier, another sheet, a sheet range bare and quoted, an external workbook bare and quoted, a deleted sheet, text (480 to 503 and 534 to 541)
  - a formula naming the sheet twice (507)
  - unreadable input (524)
- **Round trip:** `a_rename_and_back_gives_the_input_where_its_quoting_is_the_rules` (591).
- **Removed qualifier read back as the deleted-sheet kind:** test at 572 asserts `Sheets::Deleted` and that the reference keeps its qualifier.
- **Ruling A 1's table:** `the_quoting_rule_name_by_name` (368 to 442).
- **Ruling A 2's read-back:** `every_text_either_rule_changes_is_read_by_the_lexer` (444 to 477). It is 7 formulas times (9 names + 1 removal) = 70 texts. It includes `Data!Rate` and `Data!#REF!` on a removal, and asserts each is Changed and readable by `spans`.

**Gaps (none breaks a requirement):**
- **The lexer condition is never tested on its own.** The table has no row where only the lexer's test decides; every quoted row is caught by the character, A1, R1C1 or boolean test first, and `bare` runs the lexer probe last (line 345). The README says the table covers "each condition with its nearest bare neighbour" (README 66). For the lexer condition, that is not shown.
- **Ruling A 4 (a workbook index of 0 is another workbook) has no test.** The tests use only `[1]Data`. No `[0]Data!A1` case exists.
- **Two span kinds have no test.** The README (48 to 49) and the doc comment (diff 455 to 457) say a qualifier is rewritten on reference, name, function, structured reference and error-literal spans. The tests cover reference, name and error literal only.
- **Ruling B 2's own example is missing.** `x2024` is not in the table. `Q1` and `ab12` are, and they cover the case.
- **A comment sits on the wrong row.** "One letter and digits reads as a cell: quoted (below)." (diff 393) sits above `("x_2024", true)`, a bare case. It is cosmetic.

**"Nothing else."** The diff also carries the doc commit 025f396: ROADMAP (2 lines changed) and specs/0055 (part 2 rulings L and M and the close-out verification, 85 added and 1 changed). These belong to part 2's close-out, not to P1's work. They are planning documents carried in a P1-labelled doc commit, and the log checks their numstat against the brief (gate.log 622). I count this as by design, not scope creep, but it is outside P1's content. The specs/0056 file in the diff matches spec-0056.md line for line. The two fix commits also removed lines from repair.rs (25 and 9 deletions, gate.log 1100 and 1118). The log checks removed lines only for the first code commit (797, 1087). The final diff shows no removed line in repair.rs except the use list, so the net result is clean.

### 2. Does gate.log contain every line the spec and rulings require for P1?

YES, with one item that by design falls outside this log.

- **Environment:** "ANTHROPIC_API_KEY is unset" (569). Mount and keepalive checks (572, 576).
- **Gate on both targets:** `scripts/check.sh` prints PASS for host, i686, fmt, clippy, doc, native, licences, hygiene and privacy (1210 to 1218). Checked at 1220 and 1221.
- **Tests on both targets:**
  - the refs tests ran 49 with P1's 14 ok, on the host (1281 to 1286) and on i686 (1987 to 1992)
  - the crate with refs ran 596 (1890: 595 passed and 1 ignored; check at 1901 and 2607)
  - the survey ran 17 (1930 and 2636)
- **cargo doc and clippy in four feature sets** (none, refs, refs and rowcol, all) with `-D warnings`, each exit 0 (2645 to 2679). Clippy over the refs probe as well (2683).
- **scripts/msrv.sh:** PASS msrv 1.89, with the counts 545, 1324, 545 and 1324 (6525 to 6527).
- **Size:**
  - the format probe at 989480 (6566, 6668) is checked (6673)
  - the budget, 989480 - 533216 = 456264, is checked (6669, 6674)
  - the other probes are printed and not checked: refs 996220 with cost 6740 (6670), rowcol 1066240 and rowcol with refs 1103816 (6671), the repair's cost 37576 (6672)
  - the build commands (6531, 6570, 6598, 6626) and `size -A` outputs are present
  - the 533216 figure is read from the m8p2 record (around 6658 to 6663)
- **Text scans** over the six messages and the 5 files of the range: no non-ASCII byte and no U+2014, with controls (6676 to 6681).
- **Privacy range scan:** "privacy: 6 commit(s), 3219 blob(s) scanned, 0 finding(s)" (6684), checked (6686 to 6687).
- **End state:** the tree is clean at the end, HEAD is unchanged, and the null-byte scan passes (6690 to 6698).
- **Summary:** 0 findings, 0 checks not as expected, "yes", exit 0 (6702 to 6706). My own count: 132 lines end "as-expected", 30 of them begin "# control", and none ends ": no".

**Outside this log:** spec Acceptance's last bullet asks for "the record's files scanned before the record commit". The record files did not exist during the run, so this log cannot show that scan. README 178 to 182 says so. That evidence has to come from the record commit step, and it is not among these files.

**Remark:** the visibility grep is printed as `git show <code commit>:...` (1125). The line numbers it prints (309, 476, 495) match the post-127f321 file, so "<code commit>" here appears to be HEAD, not 2004cec. The label is ambiguous, but the content is the final state.

### 3. Does every number and quoted string in README-draft.md and size-record.md appear in a primary?

PARTLY. Every gate.log line reference in both drafts points to the line it claims, and every one of those lines says what the drafts quote. I checked all of them: 2, 8, 9, 10, 569, 572, 576, 588, 608, 609, 611, 622, 637, 650, 652, 654, 797, 1087, 1094, 1096, 1105, 1112, 1114, 1123, 1138, 1139, 1141, 1164, 1192, 1221, 1284 to 1286, 1901, 1930, 1990 to 1992, 2607, 2636, 2648, 2679, 2683, 6526, 6527, 6531, 6547, 6552, 6566, 6570, 6575, 6580, 6594, 6598, 6603, 6608, 6622, 6626, 6631, 6636, 6650, 6668 to 6678, 6684, 6690, 6691, 6698 and 6702 to 6706.

Other figures that match a primary:
- gate.log's sha256 f481d477...7744 matches my own `sha256sum` of gate.log.
- The commit table's hashes and subjects match commits.txt and gate.log 590 to 597.
- 118 and 125 are in the spec's rulings A and B; 70 texts is in ruling B 3 and in the test's arithmetic.
- 14 tests matches the diff.
- 132 and 30 match my count.
- "specs/0050 ruling H" is at gate.log 42.
- The ignored `archive::tests::zip64_replace_in_an_archive_over_4_gib` is at gate.log 1356.
- "No compiler warning is printed" holds: "warning:" appears only in the driver's own text (514, 518).

**Facts with no primary among these files** (expected, per the brief, but listed):
- **d1's driver hash.** README 78 to 79 gives sha256 f019097e...6752. It appears nowhere here.
- **d2's driver hash.** README 86 gives sha256 9c44621ecda3...db8bb. The spec has only the prefix "9c44621e..." (ruling B), and the prefix matches. The full hash has no primary.
- **d3's count.** README 92 to 93 says "132 as expected". 132 is the logged run's count; d3's own count has no primary.
- **The dry runs' details.** README 74 to 76 says each dry run ended with exit 0 and "30 of the checks controls". The spec gives only "0 not, 0 findings" for d1 and d2, and nothing for d3.
- **d3's driver hash and ruling C.** README 91 to 94 says d3 used 09bd6fd6..., that ruling C was given on the driver's diff against d2's, and that the logged run used the same driver unchanged. The hash is at gate.log line 10 for the logged run only. Ruling C is not in the spec (README 6 to 8 says it goes in after the record commit).
- **The first of the seven cases.** README 81 to 82 says the first case was that the spec's rule wrote A1, R1C1 and TRUE bare. Ruling A 1 implies the substance, but nothing here says which case was first or that the code at 2004cec did that.
- **The driver file.** README 25 and 33 to 35 say the file m10p3-p1-verify.sh has sha256 09bd6fd6.... The hash matches gate.log line 10, but the file itself is not among these files.
- **"The brief's."** The log asserts the brief's blob hashes and numstat (622, 637, 1094, 1096, 1112, 1114). The brief itself is not a primary here.

**Claims a primary contradicts or supports only in part:**
- **"Every figure below is the same as at part 2 P3."** Size record 197 to 199 says this. The part 2 P3 values exist here only for the refs probe, 996220, and the repair's cost, 37576 (driver constants, gate.log 89 to 90; printed at 6670 and 6672). The format probe 989480 is checked against WANT_PROBE (gate.log 80), which is a ruled value, not a part 2 P3 record. There is no part 2 P3 primary for 1066240, for 1103816 taken alone, or for any of the four `.text` figures (771699, 777059, 840451, 873443). The sentence is wider than its evidence.
- **"Compiled only with `refs`."** Size record 196 to 197 says this, but no cfg gate appears in the diff or the log. The log only shows the tests run with `--features refs`.
- **"Every other probe's figures stand in records/size-m8p2-2026-11-10-8065795.md."** Size record 199 to 200. The path appears at gate.log 6658, but the claim itself does not.
- **"Profile: `size` in the workspace Cargo.toml."** Size record 212. The log shows `--profile size` and that no Cargo.toml changed (654), but it never shows where the profile is defined.
- **"Each condition with its nearest bare neighbour."** README 66 to 67. The test exists, but no row isolates the lexer condition (see question 1).
- **"On every span kind: reference, name, function, structured reference and error literal."** README 48 to 49. The diff's doc comment says the same, but only three of those kinds are tested.

No figure in either draft contradicts a primary. The disagreements are about how far the evidence reaches: the size record's "every figure the same as at part 2 P3", and the README's "each condition" for the table.
