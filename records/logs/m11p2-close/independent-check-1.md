Verdicts: Q1 YES, Q2 YES, Q3 PARTLY. I found no privacy concern. All three questions are answered below with every discrepancy listed. Paths are given as `<scratch>` = the icclose directory.

**Hashes I computed** (sha256sum on the files in `<scratch>`):
- pre.log: a2d0550c...1250
- post.log: b13c33c3...4eb6
- close.sh: 07baae77...5c3a
- close-dry1.sh: 88d470f2...7084
- dry1-pre.log: 4f01539a...9d6c
- dry2-pre.log: 84c8184d...a4ea3
- push-output.txt: 6b07ddaf...8a95
- base-close-m11p1.sh: 39c8108c...fc4a

The script text printed inside each log, pulled out and hashed, gives 88d470f2... for dry1-pre.log (716 lines) and 07baae77... for dry2-pre.log, pre.log and post.log (744 lines). So each log carries exactly the script named for it.

**1. Does the diff do what the brief and rulings say and nothing else? YES**

- **Doc commit 2a4cbf5.** pre.log 820-829: two files, ROADMAP.md and specs/0062. Their hashes are 1f5db508... and 78da93b3..., equal to the brief (rulings-Q-R.md lines 9-10) and to the commit message (commits.txt 27-29). The doc-commit hunks (closeout.diff 46-69, 104-313) touch only those two files.
- **Text commit a4e0d7f.** pre.log 832-842: exactly CHANGELOG.md, README.md and docs/measurements.md, numstat 4/2, 2/1, 2/1.
  - README refs row now reads "7236 alone; 58780 over a build that has `rowcol` [9]", with new note 9 naming the record (closeout.diff 33-34, 42).
  - docs refs row has 7236 with (996812 - 989576), 58780, and [22], with new note 22 (closeout.diff 94-95, 103). 996812 - 989576 = 7236 is correct.
  - CHANGELOG: the Unreleased sentence loses ", 6740" (closeout.diff 9-10). The bullet under "### Fixed" gains one sentence with both figures and the record (pre.log 961-969).
  - The 0.2.0 entry is untouched, so 58332 is kept as ruling Q 3 says. No sentence mentions emend-calc.
- **Size-paragraph commit 3c6dc15.** pre.log 978-1013: docs/measurements.md alone, +4/-3. It matches ruling Q 2's meaning: "except the `refs` row, measured again after the lexer's fix [22]", and "No cost of that run differs ..." limited to that run. The budget sentence and the earlier-records sentence are kept.
- **Scripts against base-close-m11p1.sh.**
  - close-dry1.sh changes only the header, the constants (PHASE, BASE_FULL, subjects, WANT_LIST/COUNT 16, GN files and hashes, TEXT_FILES, SIZE_REC), the range texts 3f3f6b6 -> 0228977, and the log title. It adds `text_check` (close-dry1.sh 567-611) and moves the HEAD and pushed-head subject checks and `gn_check` to HEAD^.
  - close.sh changes from close-dry1.sh only the header comment (31-37), SUBJ_SIZE, WANT_LIST/COUNT 17, the new `size_check` (615-638), and the head, `gn_check`, `text_check` and pushed-head targets.
  - The clock-offset step has no hunk in either diff.

Small discrepancies:
- (a) Ruling Q 4 lists "constants, WANT_LIST and count, a check on the new commit's one file and its sentence". close.sh also changes the header comment and the HEAD, `gn_check`, `text_check` and pushed-head targets. These changes are needed for the script to work, but they go beyond the literal list.
- (b) The header comment of close.sh (lines 2-4) and the log title (e.g. pre.log 1) still name only "ruling P". Ruling Q and ruling R are not named. This is the same kind of point as ruling O 4.
- (c) A residual inconsistency, not a deviation from the brief. The CHANGELOG Unreleased bullet (pre.log 943-950) still says the costs "are now one run's ... (`records/size-0060-...`)" and "the largest difference is 128 bytes". Both are now untrue for the refs row, the same defect ruling Q fixed in docs. The rulings did not ask for a change here, and ruling P 2 forbids other sentence changes.
- (d) The README text above its table ("core unless the row says otherwise [4]", closeout.diff 29) cannot be read here, so I cannot rule out a similar "one run" sentence there.
- (e) Ruling P 2's request to report any other place that states 6740 or 58332 as current has no visible result in these files.

**2. Do the logs contain every line the brief and rulings require? YES**

- **Logged pre against dry2.** `diff dry2-pre.log pre.log` differs only in the start and end times, the run directory name, the control repo's commit id (line 1506) and the free-space figures (1539-1540).
- **Ending of pre.log.** 188 as-expected, 0 not, 0 FINDING, "pre log checks all as expected: yes", exit status 0 (1596-1605). Nine gate PASS (1544-1554). Privacy reads "17 commit(s), 3474 blob(s), 0 finding(s)" (1531). Remote tags are four (776-782) and local tags are unchanged (1566-1572).
- **Push.** push-output.txt shows the range 0228977a...3c6dc15c, the hook's privacy line "17 commit(s), 3474 blob(s) scanned, 0 finding(s)", "PASS privacy", and "0228977..3c6dc15 main -> main". There is no "+" and no "forced", and no tag line.
- **Post.**
  - The remote main is 3c6dc15 (769-771) and the tags are unchanged (774-782).
  - The range is exactly 17 commits (793-817).
  - The clock section (1323-1332) comes before the workflow-run section (1333).
  - ci run 49053520799 completed with success (1335-1352). msrv run 49053520786 completed with success (1354-1371).
  - 160 as-expected, 0 not, 0 FINDING, exit 0 (1388-1393).
- **Range.** commits.txt is one straight chain of 17 commits from 3c6dc15 back to 73c9552, whose parent is 0228977.

Minor: the push is logged only in push-output.txt; no log records the maintainer's typed authorisation.

**3. Does every number and quoted string in the draft report appear in a primary? PARTLY**

All seven sha256 values in the table (draft lines 14-20) equal my sha256sum results. These also check out:
- 744 and 716 lines.
- 16 and 17 commits, with dry1 ending at a4e0d7f (dry1-pre.log 763-786).
- 173, 188, 188 and 160 as-expected, with 0, 0 and exit 0 in each.
- The 17-commit list (draft 52-54 against pre.log 815).
- 3474 blobs and 0 findings; nine PASS.
- "0228977..3c6dc15"; run ids 49053520799 and 49053520786.
- 39c8108c (base-close-m11p1.sh and commits.txt 368).
- The clock spread: 1797127091 - 1797127040.978 = 50.02, 1797127091 - 1797127041.317 = 49.68, 1797127092 - 1797127041.626 = 50.37, which gives the draft's 49.7 to 50.4 (post.log 1326, 1329, 1332).
- "Planning ruling P" appears at closeout.diff 286.

Not verifiable from any primary here:
- (a) The quoted authorisation "push" (draft line 7).
- (b) "written to a file by tee" (line 20).
- (c) "committed as they were written; none is edited" (line 23).
- (d) "The saved API responses stay under the run directory and are not committed" (lines 62-63).

Incomplete description:
- (e) Draft lines 26-32 describe close-dry1.sh's changes but leave out that the HEAD and pushed-head subject checks changed from the doc commit to the text commit, and that `gn_check` moved to HEAD^. The diff shows both (base 567/573/603 against dry1 618/624-625/655).

**Privacy: no concern.**
- None of the 13 files contains a non-ASCII byte or a home path; home is shown only as `<home>`.
- The only email address is noreply@anthropic.com (84 times). The control email is shown as `<CTL_EMAIL>`.
- The only identity shown is the public repository URL with its owner name (push-output.txt and post.log).
- No workbook name or cell content appears. The post log quotes the earlier independent check's text from commit 4bd81d9; it holds code references and counts only.
