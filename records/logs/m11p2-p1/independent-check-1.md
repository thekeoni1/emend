**Independent check: M11 part 2 P1 record (the staged diff, with code de52e66 and doc 6cb7230)**

**1. Does the diff do what the spec and the rulings say, and nothing else? YES, with two small notes**

- **Doc commit.** `git show --stat 6cb7230` lists three files: ROADMAP.md, specs/0061-calc-survey-and-parser.md and specs/0062-calc-values-and-operators.md. `git show 6cb7230:<f> | sha256sum` gives 75f355b8...cb45d for specs/0062, bfee1652...8ef6 for specs/0061 and 244f004d...e9aa for ROADMAP.md. All three equal the brief's hashes, and the commit message names each one.
- **Code commit, files.** `git show --stat de52e66` lists exactly five files: CHANGELOG.md, crates/emend-calc/src/parser.rs, crates/emend-calc/src/parser/tests.rs, crates/emend/src/refs.rs and crates/emend/src/refs/tests.rs.
- **Code commit, refs.rs.**
  - The new `ERROR_VALUES: [&[u8]; 15]` holds the spec's 15 values. Their lengths run 13, 9, 9, 9, 7, 7, 7, 7, 6, 6, 6, 6, 5, 5, 4, so they are longest first.
  - `error_end` compares with `eq_ignore_ascii_case`, so case is ignored.
  - Text after `#` that is not one of the values falls through to the old loop.
- **Code commit, refs tests.**
  - `each_error_value_ends_where_the_value_ends` covers the 15 values, as written and lower-case, before 16 operators and separators, each followed by A1 and by ROUND(B2,0).
  - `a_deleted_sheet_qualifier_is_still_read_as_one` covers `#REF!A1`, `#ref!$B$2:C3` and `#REF!Rate*2`.
  - `a_qualified_error_value_ends_where_the_value_ends` and `other_text_after_a_hash_is_read_as_before` are also new.
  - FORMULAS gains two entries, and the count changes from 38 to 40.
- **Code commit, CHANGELOG.** It gains one bullet under Unreleased, inside a new `### Fixed` subheading placed before `## 0.2.0 (2026-12-12)`.
- **Ruling A, parser.rs.** The diff changes only three `//` comment lines into four `//` comment lines. run.log confirms this: "every changed line of emend-calc's parser.rs is a comment (no logic, ruling A 2): as-expected".
- **Ruling A, parser tests.** The `class("#N/A/ROUND(1,0)")` line becomes `assert_eq!(shape_of("#N/A/ROUND(1,0)"), "(#N/A/ROUND<1|0>)");`. The emend-calc count is 17: run.log line 813, "test result: ok. 17 passed", and line 841 on i686.
- **Ruling B, the two drivers.** `diff m11p2-p1-run-dry1.sh m11p2-p1-run.sh` prints only `268,269c268,269`. The change is `\.` to `[.]` in SURVEY_KEY_RE and PROOF_KEY_RE.
- **Driver hashes.**
  - run.log and dry2-run.log both say "# script sha256: d80f23b2...93d0", and dry1-run.log says "57b5500d...6d0a". Both equal the sha256sum of the staged files.
  - I also pulled the "this script, as run" block out of each log. It hashes to the same value as the driver file the log names (460 lines each).
- **Ruling C 2, record contents.** The staged record holds run.log, dry1-run.log, dry2-run.log, both drivers, survey.txt, proof.txt, README.md and the size record. Nothing outside the record is staged.
- **survey.txt and proof.txt.**
  - Staged survey.txt hashes to 276d8cc5...7e84, which matches run.log line 1045, and `cmp` with records/logs/m10p1-p2/survey.txt finds them identical.
  - Staged proof.txt hashes to fba4668d...94ca, which matches run.log line 1210, and `cmp` with records/logs/m11p1-p2/proof.txt finds them identical.
- **Hygiene.** The staged diff has 0 `/home/` occurrences and 0 non-ASCII bytes.

Notes:
- (a) **Matching is by prefix, with no boundary check.** For the two values with no closing character (`#N/A`, `#GETTING_DATA`), text such as `#N/AB2` used to be one literal and is now `#N/A` followed by more text. The spec's "longest match first" allows this, and the survey and proof bytes are unchanged on the corpus. But no test covers that input, and "any other text after # is read as before" does not strictly hold for it.
- (b) **independent-check-1.md is not staged yet.** The README's file table lists it. It is expected to be added with this answer.

**2. Do the logs contain every line the spec and the brief require? YES**

All citations are run.log lines.

- **Survey totals:** 1170 "the total and summary lines read from records/logs/m10p1-p2/survey.txt are not empty (120)" and 1171 "the survey's total and summary lines equal records/logs/m10p1-p2/survey.txt's: as-expected".
- **Proof:** 1240 "read 262987, parsed 262987, printed back equal 262987, unequal 0, refused 0: as-expected" and 1243.
- **Repair tests unchanged:** "the repair's sources and tests are unchanged since 0228977 (no name): as-expected". They pass at 747 on the host and 787 on i686, each with 31 passed.
- **Other tests on both targets:**
  - refs 56: lines 641 and 707.
  - emend-calc 17: lines 815 and 843.
  - calc-survey 33: lines 888 and 933.
  - ref-survey 31: lines 975 and 1017.
- **Nine PASS:** lines 563-571, then 573 "the gate printed PASS for each of its nine steps: as-expected".
- **Budget:** 1397 "989576 - 533216 = 456360" and 1398 "the core's budget is unchanged at 456360: as-expected".
- **refs cost beside the 0060 record:** lines 1401 (58700 beside 58332, difference 368) and 1402 (7156 beside 6740, difference 416).
- **End of the run:** 1410-1413 "as expected: 79", "not as expected: 0", "FINDING lines: 0", "STOP: 0"; 1430 "script exit status: 0"; 1431 "home paths ...: 0".
- **awk warnings:** `grep -c 'awk: '` gives 0 in run.log and 0 in dry2-run.log, and 4 in dry1-run.log (lines 1167, 1200, 1202, 1241). dry2's end lines also read 79/0/0/0, exit 0, home paths 0.

**3. Does every number and quoted string in the README, the size record and the draft report appear in a primary? PARTLY**

These all trace to a primary:
- **Hashes:** all match the files and the log lines.
- **Survey:** 1009/889/115/5 (line 1045).
- **Proof:** 145 lines (1210).
- **Logged run:** 79/0/0/0, exit 0, 0 home paths (1410-1431).
- **Test counts:** as listed under question 2.
- **Run times:** 21:51:19Z (line 2) and 22:02:16Z (line 1414).
- **Size record:**
  - Every probe's section and `.text` figure appears at the cited lines 1266-1392.
  - The builds are at 1246, 1284, 1312, 1340 and 1368.
  - The commit is at line 499 and rustc 1.98.1 at line 491.
  - 1124700 and 996316 appear in records/size-0060-2026-12-12-e629446.md at lines 50-51 and in run.log.
  - 2392 and 458752 appear in size-0060 line 58.
- **README line citations:** 1173, 1194, 1197 and 1243 all say what the README says.
- **Dry runs:**
  - dry1 ends 78/1/0, exit 1.
  - dry1's failing control is at line 1203 ("...reads exactly 3: no").
  - The dry logs' survey and proof hashes equal the logged run's.
- **Drivers:** the "lines 268 and 269" claim matches the diff.

Not backed by a primary:
- **README, "the control ... read 2".** dry1-run.log line 1203 prints only "no". The driver's `same` does not print the value it got, so the figure 2 is inferred, not logged.
- **README, "Planning and the implementing session each checked both outputs under the strict pattern by hand: 0 lines outside the form".** No log records this. It is, however, supported indirectly: the logged run's strict check reads "every line of survey.txt is an allowed line (count of others 0): as-expected", and the same for proof.txt, over byte-identical outputs.
- **README, the closing paragraph about two hand gate runs before the code commit** (the `fmt` failure on refs/tests.rs, then a pass). The README itself says neither run is recorded, so no primary holds it.
- **Size record, "The rise is the lexer's table of Excel's 15 error values and its match".** This is an attribution, not a measurement. Only the diff supports it: the only code change under `refs` is that table and its match.
- **Minor:** the README cites "ruling B 1" and "C 3", but <scratch>/rulings.md does not number the items inside rulings B and C. The content matches the first item of B and the last sentence of C.

The draft report's numbers and strings all appear in the primaries above, apart from the `<hash>` and `<sha>` placeholders.
