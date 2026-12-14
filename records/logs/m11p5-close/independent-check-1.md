# Independent check 1: specs/0065 close-out

Inputs read: specs/0065 at a0ce3c8 (rulings W to Z, lines 1559-1729), ruling AA (planning's message), the range diff 8bd8b75..38bc04a and its commit list, close.sh (as run) and the previous close.sh, dry1-pre.log, pre.log, post.log, push-output.txt, the draft README, and records/logs/m11p5-p4b/{harness.txt, lo.txt, control-3-values.txt, compare.txt}. Tools: grep, sed, awk, diff, cmp, sha256sum, wc. No git, no cargo.

sha256 values I computed myself, each equal to the one the README gives:
pre.log bc8dd859..., post.log 0fad882a..., close.sh 14102e23... (1101 lines), dry1-pre.log 37fcc5f9... (4228 lines), push-output.txt c453e6c8..., previous close.sh 91cc0533... (834 lines). The P4b record files: harness.txt 04dfa80b... (507 lines), lo.txt 3a9a2b03... (741), control-3-values.txt e7ce147e... (303), compare.txt 3ea40130... (2110). Each is the value close.sh lines 150-157 hold and the value pre.log prints at lines 3428, 3524/3601, 3685/4131-4132 and 4136.

## Question 1: does the diff, with the script, do what the spec and AA say, and nothing else?

1. **The push: agrees.** push-output.txt line 5 is `8bd8b75..38bc04a  main -> main`. It names only main, with no tag ref and no forced-update marker. The pre-push hook's scan (lines 1-3) reads 46 commits and 3760 blobs with 0 findings. In post.log, origin's main is 38bc04a (line 1129). The remote's tags and the local tags are exactly v0.1.0, v0.1.1, v0.1.2 and v0.2.0 (lines 1138 and 1148), the same set pre.log holds (lines 1146 and 4189). close.sh's WANT_LIST (line 136) matches range-log.txt reversed, all 46 commits in order.

2. **The code commit 38bc04a: agrees, with one limit.** pre.log line 1124 gives the subject. Line 1125 shows its parent is a0ce3c8, and line 1130 shows it holds exactly `tools/calc-survey/src/harness.rs`, `tools/calc-survey/src/harness/tests.rs` and `tools/calc-survey/tests/fixtures/README.md`. That is calc-survey alone, as Z 2 requires. In the final tree as the diff shows it:
   - **Y 1:** `two_step_15` returns `None` when the number is not finite (patch 145285+, harness.rs hunk lines 536-540). `agreement_lo` also requires `x.is_finite()` (lines 580-583). The test is `a_number_not_finite_has_no_two_step_agreement` (tests hunk around line 2685).
   - **Y 2:** the module doc names `digits_15_two_step` and `ieee_15_two_step` (hunk lines 59-66). The fixtures note says "The three controls are fictional" (patch 148497+, note line 17) and names both two-step keys (note lines 67 and 71).
   - **Y 3:** `read_back_agrees` compares two numbers with `w == r` (hunk lines 592-597) and is used at the first pass's read-back (line 1060). The test is `a_number_read_back_is_the_same_double`.
   - **The limit:** the patch is one cumulative diff of the whole range, not per commit, and harness.rs is new across the range. So I cannot isolate 38bc04a's own hunks. I cannot confirm from the patch that 38bc04a changed nothing beyond Y 1 to Y 3 inside those three files. The commit message (post.log 2337-2360) describes only Y 1 to Y 3.

3. **Z 3, no README, CHANGELOG or docs text: agrees.** Of the 126 files in the diff, the only README files are under records/logs/ and `tools/calc-survey/tests/fixtures/README.md` (the Y 2 change, which AA 4 accepts). No top-level README.md, CHANGELOG or docs/ file changes. No file of crates/ changes in 38bc04a, per pre.log line 1130.

4. **The script's differences from the previous one: the README's list is incomplete.** The diff of previous-close.sh against close.sh has 451 lines. These changes are not in the README's "Constants changed" or "Added" lists:
   - (a) New checks in the pre mode. close.sh line 987 checks that HEAD's parent is the doc commit. Lines 988-989 check that the code commit holds exactly the three files. `gn_check` now runs on `$DOC_FULL` instead of `$head` (line 995). The post check now compares with `SUBJ_CODE` instead of `SUBJ_DOC` (line 1030). The README lists only "the code commit's subject and its files" as constants, not the checks that use them.
   - (b) The whole head comment is rewritten (lines 2-14 and 34-51), not only one line. The log title note (line 531) now names "rulings Y and Z, with Y 7's harness passes", which is ruling Y 6. Ruling Z 4 asks for "0064 ruling R 1's corrected line" and a title naming the rulings (Y 6). The script's header says it applies both (lines 4-6). The README does not name R 1 or Y 6. Its one bullet, "the head comment's line ... cites specs/0065 ruling Z 3", is the R 1 correction: the previous script's line 16 cited specs/0063 ruling P 2, and the m11p5-p1 README in the diff, at patch line 15880, says that line 16 "is corrected in the next close-out driver". The README does not say so.
   - (c) Inside the "two harness passes" bullet, the README leaves out several parts:
     - the controls generator's cmp against the committed fixtures (close.sh line 812);
     - the pinned image's id and digest check;
     - the LibreOffice run-count check (pre.log 3682);
     - the T 6 split checks (pre.log 3792-3795);
     - the control 3 checks (pre.log 3822-3823);
     - the open check through `scripts/lo-check.sh` (pre.log 4172).

     These come from P4b's driver by Y 7, so they are in scope, but the README's description of the additions is narrower than the diff.
   - (d) The README lists everything else the diff holds: the tool guard's podman, timeout, uniq and diff (line 88); PHASE (line 102); BASE (line 117); the range; the doc commit; and the test counts (lines 168-172; 160 to 226 and 72 to 111, the other three unchanged).

5. **The fault at line 535: the README states it correctly.** Line 535 hardcodes `m11p4-close`, and PHASE at line 102 is `m11p5-close`. The previous script's line 501 had the same text, which was correct for that close-out. Line 5 of dry1-pre.log, pre.log and post.log carries the wrong name. No line of close.sh reads a `root:` note (grep finds only lines 533-538). I agree that no check depends on it.

6. **Z 4's "a line that differs is a finding": met in effect, not literally.** `record_cmp` (close.sh line 937) prints every differing line but raises ONE `finding` per file, naming the count of differing lines. The literal reading of Z 4, a finding for each line, is not what the code does. Any difference still makes the run unclean, so the gate is the same. I flag it for planning.

7. **AA's "each container with no network": only partly checkable.** `lo_copy` runs `podman run ... --network=none` (close.sh line 752). The open check runs through `scripts/lo-check.sh` (close.sh line 915), which is not among my inputs. I cannot confirm that its containers run with no network.

8. **A minor note on Y 3, not a fault in the close-out.** `read_back_agrees` uses `w == r` on f64. That treats 0.0 and -0.0 as the same double and NaN as never equal to itself. "The same double" holds in value, not bit for bit. It changes no count: harness.txt is byte for byte the record (pre.log 3602).

9. **AA 3, the known finding line: agrees.** The first pass's `finding` lines go through `finding()` (counted). The second pass's lines are printed and checked against `KNOWN_LO_FINDING` (close.sh line 160, checked at line 905), and are not passed to `finding()`. pre.log 4129-4130 shows the line `finding 91d2bdffa46a a differ_new 1` and the check as-expected. lo.txt in the record holds exactly that one finding line (its line 1).

## Question 2: do the logs contain every line the spec and AA require?

10. **A clean pre before the push: present.** pre.log lines 4217-4219 give 335 as expected, 0 not and FINDING lines 0. Line 4227 gives exit status 0, and line 4228 gives home paths 0; 0; 0. Line 1116 shows ANTHROPIC_API_KEY unset. Lines 1132 and 4199 show the tree clean at the start and the end. Line 1137 shows origin's main as 8bd8b75. Line 2423 gives identity: 46 commits compared, 0 differ. Line 2435 gives privacy: 46 commits, 3760 blobs, 0 findings. Lines 2448-2458 show the gate's nine PASS lines. The tests on both targets are at lines 2498-3417. The compare cmp is at line 3449 and the budget of 456360 at lines 3520-3521. Y 7's two passes: harness.txt cmp at 3602, lo.txt cmp at 4133, control 3's values cmp at 4137, and the controls R 7 check in the second pass. The pre ran from 04:05:42Z to 04:24:40Z (lines 2 and 4220). The ci job started at 16:58:01Z (post.log 2430). So the pre came before the push, but push-output.txt carries no timestamp of its own.

11. **The push output: present.** push-output.txt has 5 lines, as in point 1.

12. **A clean post that reads origin's main: present.** post.log line 1129 shows origin's main as 38bc04a. Line 1123 shows the pushed head is the local HEAD, and line 1124 that it is the code commit. The tags are at lines 1138 and 1148.

13. **The ci and msrv runs: present.** ci run 49341583718 completed with success, with its job "check" completed and successful (post.log 2423-2440). msrv run 49341584042 likewise (2452-2460). Both were read with `--json` for headSha 38bc04a, event push. The clock samples come before them (2412-2421).

14. **Home-path counts: present.** The last line of each log (line 4228 of dry1-pre.log and pre.log, line 2488 of post.log) reads 0; 0; 0. The "this log so far" checks are just above each summary.

15. **The known finding line per AA 3: present** (point 9). The summaries report `FINDING lines: 0` (dry1-pre 4219, pre 4219, post 2484).

16. **Not in any log: the maintainer's authorisation (AA 1).** It is a precondition of the push. No primary I was given records it (README line 9 quotes it as "push"). Planning must confirm it from the implementing session itself.

17. **The embedded script: matches.** In each log, lines 14-1114 hold close.sh byte for byte once the `#     ` prefix is taken off (diff is empty for all three logs). Line 12 of each log holds script sha256 14102e23..., which matches.

## Question 3: is every number, hash and quoted string in the README in a primary?

Confirmed in a primary, each against the file and line given:

- the range 8bd8b75..38bc04a, 46 commits, no tag (push-output.txt, range-log.txt, post.log tags);
- the five file hashes, and 1101 lines (my sha256sum and wc);
- 91cc0533 and the path `records/logs/m11p4-close/close.sh` (my sha256sum; close.sh line 4);
- line 535 and line 102 (close.sh);
- CALC_TESTS 160 to 226, TOOL_TESTS 72 to 111, LEXER_TESTS 27, REPAIR_TESTS 31, SURVEY_TESTS 31 (both scripts, lines 139-143 and 168-172);
- 91d2bdffa46a run a (close.sh line 160; pre.log 4129);
- dry1-pre.log: 335, 0, 0, exit 0, and 0 home paths under each reading (4217-4228);
- pre.log: 335, 0, 0, exit 0, 0; 0; 0 (4217-4228);
- the list of differences between dry1-pre.log and pre.log: verified. Outside test, Compiling, Finished and test-result lines, the only differing lines are the times, the run directory and invocation, the control repo's commit (f0d3386 against d059f70), the free space, and the target's size. The sorted test lines are equal, the Compiling lines are the same set, and the test-result lines are equal with "finished in" removed;
- privacy 46/3760/0 (pre.log 2435); identity 46/0 (2423); nine PASS (2448-2458);
- the test counts 27, 31, 226, 111, 31 on both targets (pre.log 2498-3417);
- 456360 (3521);
- LibreOffice runs 59, not clean 0, 60 with control 3's (3679, 3681); open check ok 32, fail 0, error 0 (4172);
- push-output.txt's contents;
- post.log: 285, 0, 0, exit 0, 0; 0; 0 (2482-2488); 38bc04a (1129); the four tags (1138);
- ci 49341583718 and msrv 49341584042 with success (2423-2460);
- the clock samples: 54.9, 54.6 and 55.2 s (2414, 2417, 2421), so "54.6 to 55.2 s" is correct;
- post.log line 2297 begins "FINDING" (verified).

Not confirmed, or wrong or incomplete:

18. **Line 107 of the README is incomplete.** The README says only post.log line 2297 begins "FINDING". The same quoted commit-message line, "FINDING line X 2 expects, workbook 91d2bdffa46a run a, closed by V 7.", also begins a line in dry1-pre.log at line 2313 and in pre.log at line 2313. The README's results for those two logs say "0 FINDING lines" without this note. The statement is true (the run's FINDING lines are "# FINDING: ...", and there are none), but the explanation is given for post.log alone.

19. **"the maintainer's authorisation, typed in the implementing session ("push")" (README lines 8-10) is in no primary given to me.** It cannot be verified here.

20. **"The saved API responses stay under the run directory and are not committed" is not fully checkable.** The first half follows from the script (it writes only under `<phase>`, header lines 11-13). The second half is a statement about a commit that has not been made yet. The same applies to "The first five files are committed as they were written, and none has been edited."

21. **The script section is incomplete as a list of differences** (point 4). It omits the new pre and post checks on the code commit, the change of `gn_check`'s target, the rewritten head comment and log title (Y 6), and the name of 0064 ruling R 1 for the corrected line. If the README is meant to state the script "differs from the previous one only as" it lists, then it does not.

22. **The README's description of the line 535 fault is accurate** (point 5).

23. **No wrong number found.** Every number and hash the README gives that has a primary matches it. The README is ASCII and holds no home path (grep finds no non-ASCII byte, and no `/home/`, `/root/` or `/Users/`).
