# Independent check: M11 part 4 close-out

I checked against primaries only. These were the spec copy (sha256 6d2c13d2, equal to `git show 8bd8b75:specs/0064-calc-functions-second-set.md`), ruling Q, the doc commit file, the record directory `records/logs/m11p4-close/`, `records/logs/m11p3-close/close.sh`, specs/0063 ruling W at HEAD, and read-only git (`rev-list`, `show`, `ls-remote`). I did not edit, run or commit anything.

## 1. Does the diff do what the spec and rulings say and nothing else?

**Verdict: yes, with exceptions.** Both exceptions are in comments or wording. Neither changes what a check does.

### The doc commit 8bd8b75

- **Files and hashes.** The commit has exactly three files (doc-commit.txt lines 13 to 16). At 8bd8b75 their sha256 are:
  - specs/0064: 6d2c13d2...241f
  - ROADMAP.md: e4aa5a12...04f5
  - records/logs/m11p4-p3/README.md: a9117935...3cfa

  Each equals the hash in the commit message (doc-commit.txt lines 6 to 8) and the hash ruling Q gives.
- **Message.** It ends with the Co-Authored-By line alone. Its parent is 6d86569. `git diff 8bd8b75^ 8bd8b75` is identical to the diff in doc-commit.txt.
- **specs/0064.** There are two hunks. One changes the phase table (P3 DONE, Close briefed). The other appends rulings L to P.
- **ROADMAP.** One row changes (row 4). Its figures (297/296/0/1, 84 of 84, 14 proven, 186846, 210898) match the spec's "Planning verification: P3".
- **P3 README, ruling O 4.** Every hunk maps to one point of `records/logs/m11p4-p3/independent-check-1.md`, worded as that check words it:
  - D1 and E5 ("I 5" against I 4): hunk at line 17.
  - D2 and E5 (the three stale driver statements): hunk at line 40.
  - E3 ("no saved day that reads"): hunks at lines 156 and 170.
  - O2 (the three `saved_day` cases): hunk at line 170.
  - E1 (the hand-checked sentence dropped): hunk at line 185.
  - The remark (25 of 69 TODAY cells), added as written: hunk at line 201.
  - E4 ("no operand the evaluator reads, and no compared cell"): hunk at line 251.
  - E2 (the 512 worded as an inference): hunk at line 282.

  No other line changes.
- **Ruling P 2.** No README, CHANGELOG or docs text outside these three files changes.

### The range 30b779d..8bd8b75

`git rev-list --count` gives 23. The list equals close.sh WANT_LIST (close.sh line 128) and the pre.log listing (pre.log lines 888 to 912). `git ls-remote` now shows main at 8bd8b759 and the four tags v0.1.0 to v0.2.0 unchanged.

### The script close.sh

- **Identity.** sha256 91cc0533...22bb, 834 lines. Both equal ruling Q's figures. All three logs embed it byte for byte (I compared lines 14 to 847 of each log with the file).
- **Diff against m11p3-close/close.sh** (sha256 b92f2320). It changes only these:
  - the head comment;
  - PHASE and BASE_FULL;
  - SUBJ_DOC and WANT_LIST;
  - GN_FILES and GN_HASHES (three files, the briefed hashes);
  - REC_COMPARE and REC_COMPARE_SHA (m11p4-p3, 7fc932cf);
  - REFS_TESTS 58, renamed LEXER_TESTS 27;
  - CALC_TESTS 112 to 160, and TOOL_TESTS 63 to 72;
  - the range texts;
  - the W 6 changes listed next.
- **W 6 applied as stated:**
  - **The whole log is read.** close.sh lines 826 to 834 grep the finished log for `$HOME/` and for both patterns, append the three counts, and set exit 1 if any count is not 0. The read of the log so far is kept (lines 572 to 582).
  - **The head comment names the log.** Lines 44 to 45 say "the range nor in this log (specs/0063 ruling W 6)", and line 56 says "no home path in this log".
  - **The repair tests run once.** The lexer set adds `-- --skip refs::repair::` (line 638). Two new checks confirm it (lines 658 and 659).
  - **Ruling Q 3.** The per-commit quoted-line checks are dropped, and HOME_LINE stays only as a control fixture (line 569).
- **No push or tag.** The only "push" strings are comments, the gh `event push` field and usage text (lines 18, 485, 762, 771). The only `git tag` is `git tag -l` (line 595).

### Exceptions

- **D1 (wrong citation in the script's comment).** close.sh line 16 reads "no README, CHANGELOG or docs text change (specs/0063 ruling P 2)". The rule is specs/0064 ruling P 2. specs/0063 ruling P 2 is the subshell rule ("A check that fails must count one 'no' and go on").
- **D2 (cosmetic).** close.sh line 16 is 112 characters long, a line the rewrap of the head comment missed. The neighbouring lines are 80 characters or less.

## 2. Do the logs contain every line the spec and rulings require?

**Verdict: yes.**

### pre.log (2357 lines, sha256 02eef90d)

| Required | pre.log lines | What the log shows |
|---|---|---|
| Environment | 849 to 853 | ANTHROPIC_API_KEY unset; the registry tokens absent |
| HEAD and tree at the start | 855 to 859 | HEAD 8bd8b759 with the doc commit's subject; the tree clean |
| Remote | 862 to 876 | origin's main 30b779d; the tags are exactly v0.1.0 to v0.2.0 |
| Ancestry | 877 to 881 | 30b779d is an ancestor of HEAD, with its control |
| Range | 882 to 915 | 23 commits, the exact list, a straight line, the first commit's parent 30b779d |
| Rule GN | 916 to 931 | three files; each hash checked and named in the message |
| Messages | from 932 to 1398 | each commit: non-ASCII, trailers, U+2014, and the tree's U+2014 check, with controls |
| Home path in messages | 1399 to 1409 | 0 and 0 lines under the two patterns, with controls |
| Identity | 1410 to 1421 | 23 commits compared, 0 differ |
| Privacy | 1422 to 1428 | 23 commits, 3614 blobs, 0 findings, PASS |
| Gate | 1435 to 1449 | nine PASS lines, exit 0 |
| Tests, both targets | 1450 on | each set passes on host and i686: lexer 27, repair 31, emend-calc 160, calc-survey 72, ref-survey 31 |
| Repair tests once | same section | "the lexer's set ran no repair test on either target" and "the repair set ran 31 repair tests on each target", both as-expected |
| Comparison | 2203 to 2231 | 39 workbooks; the record's sha 7fc932cf; compare.txt 1609 lines, same sha; cmp exit 0, with its control |
| Budget | 2232 on | 989576 - 533216 = 456360 |
| Visibility | 2303 on | PUBLIC |
| Local tags | 2312 to 2320 | unchanged |
| Email pattern over the script | 2321 on | no match, with its control |
| Tree at the end | 2326 to 2331 | clean; HEAD did not move |
| NUL-warning scan | 2336 on | none found |
| Log so far | 2341 to 2344 | 0 and 0 home-path lines |
| Summary | 2346 to 2350 | 215 / 0 / 0, "yes" |
| Exit status | 2356 | 0 |
| Whole-log counts | 2357 | "0; 0; 0" |

### push-output.txt

The pre-push hook's privacy scan reports 23 commits, 3614 blobs, 0 findings and PASS privacy. The push line is `30b779d..8bd8b75 ... -> main`, a fast-forward with no tag.

### post.log (1479 lines, sha256 0f3ae506)

- **Environment, line 849:** ANTHROPIC_API_KEY unset.
- **Pushed head, lines 854 to 857:** it is HEAD and the doc commit.
- **Remote, lines 859 to 874:** origin's main is 8bd8b759, and the remote's tags are exactly the four.
- **Local tags, lines 875 to 883:** unchanged.
- **Range and messages, line 884 on.**
- **Privacy, lines 1396 to 1402:** 23 commits, 3614 blobs, 0 findings.
- **Clock, lines 1403 to 1412:** three samples, offsets 51.7, 52.3 and 51.8.
- **Workflow runs, lines 1413 to 1458:**
  - ci run 49148057283: push event, headSha 8bd8b759, completed, success; job check success.
  - msrv run 49148057220: same fields; job msrv success.
- **Summary, lines 1473 to 1478:** 193 / 0 / 0, "yes", exit 0.
- **Whole-log counts, line 1479:** "0; 0; 0".

### Other checks

- My own scan of all six record files finds 0 home-path lines (`/(home|root|Users)/`), 0 non-ASCII bytes and 0 U+2014.
- dry1-pre.log (sha256 97b1d822, 2357 lines) also ends 215 / 0 / 0, exit 0, "0; 0; 0". This matches ruling Q.

### Observations (not exceptions)

1. **The last line itself is not read.** The appended counts line (close.sh line 832) is not covered by the whole-log read. It holds only three integers, so this has no effect.
2. **One of the three readings is weak.** The `$HOME/` reading runs over a log that `scrub` has already rewritten to `<home>`. It can only catch a path that escaped the scrub. The two pattern readings are the effective ones.

## 3. Does the README's every number and quoted string appear in a primary?

**Verdict: yes, with exceptions.**

### Confirmed

- **File hashes, README lines 19 to 23.** All five equal my `sha256sum` of the files. The "834 lines" and b92f2320 (line 32) also match.
- **Run figures:**
  - 23 commits, 3614 blobs and 0 findings (pre.log, post.log, push-output.txt);
  - 215 / 0 / 0 for both dry1 and pre, and 193 / 0 / 0 for post;
  - "0; 0; 0" for each log;
  - the budget 456360;
  - the test counts 27, 31, 160, 72 and 31 (close.sh lines 139 to 143, and the pre.log test lines);
  - the ci and msrv run ids 49148057283 and 49148057220, both success;
  - the four tags;
  - "30b779d..8bd8b75";
  - the clock offsets "51.7 to 52.3" (post.log samples 51.7, 52.3 and 51.8).
- **The difference between dry1 and pre (README lines 69 to 77).** A sorted diff of the two logs shows only these differences:
  - the run times;
  - the invocation and run directory;
  - the free space (202113937408 against 202111049728);
  - the control repository's commit (29274f1d against 787bdb55);
  - the build and test timings;
  - the target's size (5365121024 against 5365108736).

  With the "finished in" times stripped, the sorted test lines are equal.
- **The embedded script.** Each log does embed close.sh in full, as line 27 says.

### Exceptions

- **E1 (wrong count of logs).** README line 101 says the check was given "the four logs and push-output.txt". The record holds three logs: dry1-pre.log, pre.log and post.log. It should say "the three logs".
- **E2 (unchanged values listed as changed).** README lines 42 to 43 list "repair 31" and "ref-survey 31" under "Constants changed (ruling P 3)". In close.sh, REPAIR_TESTS=31 and SURVEY_TESTS=31 hold the same values as in m11p3-close/close.sh (lines 134 and 137). The constants that did change are three:
  - REFS_TESTS 58, renamed LEXER_TESTS 27, which W 6's skip made 58 - 31;
  - CALC_TESTS 112 to 160;
  - TOOL_TESTS 63 to 72.

  The README should say which of the five values changed, and that the lexer constant was renamed and its value lowered by the skip.

### Not checkable from primaries

Two statements rest on the implementing session's account alone:

- the maintainer's typed "push" (README lines 7 to 9; ruling Q's last line only reports it);
- "planning writes it into specs/0064 after this record" (lines 13 to 15).

Neither is a number or a quoted record string.
