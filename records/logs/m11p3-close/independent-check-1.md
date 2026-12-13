Verdicts: Q1 yes, with discrepancies: the pushed range is exactly ruling T 2's and close.sh differs from close-dry1.sh for ruling U alone, but close-dry1.sh adds steps that ruling T 3 does not name, and T 4's "ONE pre dry run" became two. Q2 yes: every required line is present in pre.log and post.log, and pre.log differs from dry2-pre.log in two more ways than the draft lists. Q3 yes, with small discrepancies: every hash and count checks out, but one line-range citation is off, one sentence leaves out two differences, and a few statements have no primary in `<scratch>`.

I worked only from `<scratch>` (the scratchpad directory `icclose3`). I ran no git command and used no network.

## Q1: does the diff do what the brief says and nothing else?

**The pushed range: matches ruling T 2.**
- `<scratch>/commits.txt` holds 23 header lines, and each commit has exactly one parent.
- The parent links form one straight chain from 30b779d (commits.txt:1) down to 09fc4d8, whose parent is 3c6dc15 (commits.txt:799).
- Oldest first, the order is 09fc4d8 604755f e6ccf42 20a1a94 3da4494 0528acc 283cfba eab4cf7 36d1fac 5aa3fe6 f3051e1 1f2b4f8 3421e2d b9562f9 c383d81 1b68a62 789bfda 3f12d43 f7b5c6c f829249 609bab5 72438ff 30b779d. That is ruling T 2's list (spec-0063.md:850-854), with the doc commit last.
- The doc commit holds ROADMAP.md and specs/0063 only, each with the sha256 its message gives (pre.log:908-918). The specs/0063 sha256 equals `<scratch>/spec-0063.md`'s, 313e8477...
- Not forced: push-output.txt:5 reads "3c6dc15..30b779d  main -> main", with no "+" and no "...".
- No tag: there is no tag ref in push-output.txt. The remote and local tags are v0.1.0 to v0.2.0 both before (pre.log:859-865) and after (post.log:857-874).

**close-dry1.sh against base-close-m11p2.sh, measured against ruling T 3.**

Permitted and present:
- The constants changed: BASE_FULL, PHASE, SUBJ_DOC, WANT_LIST/WANT_COUNT 23, GN_FILES/GN_HASHES. Each value agrees with a primary (commits.txt:1-6, pre.log:854-918).
- The range texts changed from 0228977 to 3c6dc15.
- The clock-offset step is kept.
- Ruling P 1: `message_ok` reads the last paragraph and wants one trailer there. Four new planted controls cover it.
- Ruling P 2: a `sub()` subshell replaces each `eval` in the checks.
- The text and size-paragraph checks are removed, and HEAD and the pushed head are now the doc commit. Both follow from ruling T 1 (no text commit).

Beyond the letter of ruling T 3. None of these is named in ruling T or anywhere else in spec-0063.md. Whether planning accepted them when it read dry1 is not in a file.
- (a) Three steps added after the gate:
  - `tests_run`: five test sets on both targets.
  - `comparison_run`: calc-survey --compare, compared with cmp against records/logs/m11p3-p4/compare.txt. It also checks the corpus holds 39 files.
  - `budget_run`: the core budget, 456360.
  
  With them come the new constants REC_COMPARE, REC_COMPARE_SHA, WANT_BOOKS, BUDGET_WANT, the five test counts and I686; CORPUS and its scrub rule; and `find` and `size` in TOOLS_PRE.
- (b) An OKS counter and the summary line "checks and controls as expected: N". The draft does not mention this.
- (c) Some header comments were re-wrapped.

**close.sh against close-dry1.sh: ruling U alone, as I understood the summary.**
- Ruling U 1 (close.sh:111-117 and 550-584):
  - HOMEPAT2 is `/(home|root|Users)/[A-Za-z0-9._-]`.
  - The first pattern must count exactly 1 line over the range, and only in 20a1a94 (per-commit loop).
  - That line must equal HOME_LINE. HOME_LINE matches commits.txt:762.
  - HOMEPAT2 must count 0.
  - Two new controls: a planted real path, and the planted quoted line.
- Ruling U 2: `log_home_check` is called at the end of both pre and post (close.sh:754, 787).
- One header comment line was added (close.sh:6).
- Nothing else changed.

I cannot verify ruling U's actual text, only the summary I was given.

**Small points on the ruling U code.**
- (d) The new header comment at close.sh:6 reads "the message texts' home-path checks of ruling U (dry2)". U 2 also checks the log, not only message texts.
- (e) `log_home_check` runs before the summary and, in pre mode, before the target removal. The roughly 12 lines after it (pre.log:2849-2860) are not covered. They hold only `<target-root>` and counts.
- (f) `log_home_check` reads `$RUN/$MODE.log` while `sed -u` is still writing it. "So far" depends on the pipe having drained. Both checks passed.

**Order (ruling T 4).**
- (g) Ruling T 4 says ONE pre dry run; there were two. Presumably ruling U permitted the second, but that is not in a file.
- (h) The local clock gives these intervals, and an offset does not change intervals:
  - dry1 ended 07:36:17Z (dry1-pre.log:2800 area) and dry2 started 07:37:51Z (dry2-pre.log:2), 94 s later.
  - dry2 ended 07:50:03Z and the logged pre started 07:50:40Z (pre.log:2), 37 s later.

  Ruling T 4 puts "a stop report, planning's reading, planning's word" between the dry run and the logged pre. 37 s is very short for that. The primaries cannot show whether planning's word came before 07:50:40Z.

**Hashes in the scripts.**
- (i) "Every hash in it is pasted from a command" cannot be verified.
- Each hash in close.sh does equal a primary: BASE_FULL (commits.txt:799), the GN hashes (commits.txt:3-4), and REC_COMPARE_SHA (pre.log:2731, computed).
- The base script `<scratch>/base-close-m11p2.sh` (744 lines, 07baae77...5c3a) matches the 744-line m11p2-close/close.sh that 09fc4d8's message names (commits.txt:803 and 816; range-stat.txt:18).

## Q2: do the logs contain every required line?

**pre.log has every required line:**
- Header and script: script sha256 b92f2320... (pre.log:12). The script printed in full equals close.sh; I extracted it and compared.
- Environment: ANTHROPIC_API_KEY unset (pre.log:841).
- HEAD is the doc commit and the tree is clean (846-851).
- Remote main is 3c6dc15 and the remote tags are the four (852-868).
- Ancestor check (869-873).
- The range: exactly 23 in order, linear (874-907).
- Rule GN (908-918).
- Messages and trees (920 onward).
- Home paths, ruling U 1 (1954-1967).
- Identity: 23 compared, 0 differ (1968-1979).
- Privacy: 23 commits, 3571 blobs, 0 findings, PASS (1980-1986).
- Free space (1987-1992).
- Gate: nine PASS lines (1993-2007).
- Tests on both targets: refs 58, repair 31, emend-calc 112, calc-survey 63, ref-survey 31 (2076-2704).
- Comparison: compare.txt has 1096 lines, sha256 8a0c05ba..., cmp passes (2707-2735).
- Budget: 989576 - 533216 = 456360 (2736-2806).
- Visibility PUBLIC; local tags; email self-check; tree clean at the end; HEAD unmoved; tool guard; NUL scan; log home check, ruling U 2 (2845-2848).
- Summary: 213 / 0 / 0, "yes" (2849-2854).
- Target removed; exit status 0 (2860).

**post.log has every required line:**
- Environment (841).
- Pushed head = HEAD = doc commit (846-849).
- Remote main is 30b779d; remote tags unchanged (850-866); local tags (867-875).
- The range and its messages again (876 onward).
- Home paths (1944-1957).
- Privacy: 23 commits, 3571 blobs, 0 findings (1958-1964).
- Clock samples (1965-1974): 50.9, 51.6, 51.3.
- ci run 49112136422 and msrv run 49112136337, each completed with success on the pushed head, by gh run view --json (1975-2013).
- Controls, tool guard, NUL scan, log home check (2030-2033).
- Summary: 195 / 0 / 0, "yes", exit 0.

**pre.log against dry2-pre.log.** Both have 2860 lines.
- Lines 2, 2263: run times.
- Lines 4, 9, 10: run directory and invocation ("pre dry2" against "pre").
- Line 1949: the control repository's commit id.
- Lines 1990-1991: free space.
- Cargo "Finished ... in" times and test "finished in" times.
- The order of the "test ... ok" lines. Sorted, they are equal: 590 in each.
- Two things the draft does not list:
  - (j) The order of the cargo "Compiling" lines (dry2-pre.log:2126-2153 against pre.log).
  - (k) The `du` size of the target at line 2267: 5250605056 against 5250650112.

**Smaller points on the test sets.**
- (l) The "refs" set (`refs::`) holds 27 refs::tests plus the 31 refs::repair tests (pre.log:2008-2076). So the repair tests run twice, and the "lexer" alone is 27, not 58. The check passes as written.

## Q3: does every figure in the draft have a primary?

**Hashes and line counts.** I computed sha256sum and wc -l on every file in `<scratch>`.

| File | sha256 | wc -l |
|---|---|---|
| pre.log | 7b9ceb3c...6fc23 | 2860 |
| post.log | e0935e5f...a9416 | 2040 |
| close.sh | b92f2320...d8a7 | 826 |
| close-dry1.sh | e06135ae...54ab | 789 |
| dry1-pre.log | 4a1722ef...335321 | 2811 |
| dry2-pre.log | 8e849d8b...ffbc5 | 2860 |
| push-output.txt | 6f200193...a571134 | 5 |

All seven sha256 values in the draft's table (draft-README.md:14-20) equal mine. The draft's "826 lines" and "789 lines" (lines 16-17) are correct.

**Figures confirmed.**
- dry1: 205 / 1 / 0, exit status 1 (dry1-pre.log summary).
- dry2: 213 / 0 / 0, exit status 0.
- pre: 213 / 0 / 0, exit status 0.
- post: 195 / 0 / 0, exit status 0.
- 23 commits, 3571 blobs, 0 findings (pre.log:1982, post.log:1960, push-output.txt:2).
- "3c6dc15..30b779d  main -> main" (push-output.txt:5).
- Run ids 49112136422 and 49112136337 (post.log).
- Clock offsets 50.9 to 51.6 s.
- The quoted text "0 lines of the range's messages hold a home path" (dry1-pre.log:1920).
- The four `/home/` lines, one in each log, each inside the print of 20a1a94's message: dry1-pre.log:1092, dry2-pre.log:1129, pre.log:1129, post.log:1119.
- ruling U's message check and log check (draft lines 33-36) match the close.sh code.

**Discrepancies.**
- (m) draft-README.md:43 cites "dry1-pre.log 1915-1920". The home-path section is lines 1917-1920; lines 1915-1916 are the end of the U+2014 tree control. The quoted line that the pattern matched is at dry1-pre.log:1092.
- (n) draft-README.md:55-58 says pre.log differs from dry2-pre.log "only in the order of the test lines" besides the listed items. Two differences are missing: (j) and (k).
- (o) draft-README.md:26-31 does not mention the OKS summary line added in close-dry1.sh.

**Statements with no primary in `<scratch>`.**
- The maintainer's authorisation "push main" (line 6-7).
- The push output was "written to a file by tee" (line 20).
- independent-check-1.md is "named in the commit message" (line 21).
- "none has been edited" (line 23). I can confirm only that the hashes and the scripts printed in the logs agree.
- "The saved API responses stay under the run directory and are not committed" (line 65-66).
- Ruling U's content, and that planning gave its word before the logged pre (see (h)).

## Privacy

No concern found.
- Non-ASCII bytes: 0 in every file in `<scratch>`.
- Home paths: the second pattern, `/(home|root|Users)/` followed by a name character, matches 0 lines in every file. The only `/home/` text is the quoted 20a1a94 line, which appears in commits.txt:762 and the four logs, plus the draft's own two quotations at draft-README.md:42 and :48.
- Email addresses: only noreply@anthropic.com. The control identity is shown as the placeholder `<CTL_EMAIL>`.
- No Claude-Session trailer is in any message. The one occurrence is body text quoting the rule (commits.txt:113).
- Workbook file names: none. The only `.xlsx` mention is the 12-hex-name regex (pre.log:2729).
- Cell contents: none.
- The public repository owner's name appears in the remote URL (push-output.txt:4) and in the run URLs in post.log. The repository is public.
