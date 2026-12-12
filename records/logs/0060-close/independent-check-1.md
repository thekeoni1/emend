# specs/0060 close-out: independent check 1

A fresh subagent was given only the spec, planning's close-out brief and
ruling F (as text in its brief), the record's files (untracked), the
previous close-out's script and the pushed range, with read-only use of
git ls-remote. It worked read-only and was briefed with no home path and
in ASCII. Its answer follows verbatim, extracted from its transcript; its
sha256 is
d700a1b78c12e2d75012b4cb075a457b6894def9e228c3ea7fd7829eb42eb562.
It holds no home path ("/home" appears once, as a word it searched for)
and no non-ASCII byte, so nothing in it is changed.

After it, README.md was changed only at its remark 1: the clock offset
sentence now says the printed samples give 49.0 to 49.6 s and that this
is their spread, not a bound. Its remark 2 is this file.

## The answer

The record holds up: all three answers are yes, with two small remarks and two statements I could not check (listed under Q3).

**Q1. Does the record do what the brief says and nothing else? Yes.**
- **The pushed range:** `git log --oneline 490f545..3f3f6b6` lists exactly seven commits: f6b9f7e, e629446, e2d6b51, bb0d432, 3f1d55b, 135d8ce, 3f3f6b6.
  - The doc commit 3f3f6b6 changes only ROADMAP.md and specs/0060-size-figures-at-one-commit.md.
  - The sha256 of each file in the tree matches the brief (1cd05972... for the spec, 54c9eddd... for ROADMAP.md), and so do the hashes in the commit message.
- **The remote now:** `git ls-remote origin` shows main at 3f3f6b6. The tags are still v0.1.0, v0.1.1, v0.1.2 and v0.2.0, the same four that pre.log lines 695-699 recorded before the push.
- **The push itself:** push-output.txt line 5 reads "490f545..3f3f6b6  main -> main". That is one ref, not forced, and no tag.
- **The driver against 0059's close.sh:** the diff shows only three kinds of change, and none of them changes another check:
  - header comments.
  - this range's constants: PHASE, BASE_FULL=490f545..., SUBJ_DOC, WANT_LIST of the seven commits, WANT_COUNT=7, GN_FILES and GN_HASHES matching the brief, and the fcc7310 to 490f545 label strings.
  - one added function, `clock_offset`, called in the post mode just before the workflow runs are read. It takes three `gh api -i /rate_limit` samples and saves the responses under $RUN.
- **Pre mode:** it runs the privacy scan over the range, the identity check, the gate, the origin/main == 490f545 check and the local and remote tag checks (pre.log lines 692-984).
- **Ruling F:** the saved rate-limit responses are not in the record directory.

**Q2. Do the logs contain every line the brief requires? Yes.**
- **Script hash:** pre.log and post.log line 11 both print 9fcae51f2d2f0976d2fca877e44ed5c3db4605126bab82d2f6cbeca4b78b7a73, which equals `sha256sum records/logs/0060-close/close.sh`. The script printed in each log is byte-identical to close.sh (I checked with cmp).
- **pre.log:**
  - origin's main is 490f545...: line 692
  - remote tags before the push: lines 695-699
  - the range holds exactly 7 commits, in order: lines 715 and 724
  - identity check, 7 commits compared, 0 differ: line 898
  - privacy over the range, "7 commit(s), 3377 blob(s) scanned, 0 finding(s)" and PASS privacy: lines 910-911
  - the gate's nine PASS lines: lines 923-931, with "the gate printed PASS for each of its nine steps" at line 933
  - 0 FINDING lines, 0 not as expected, exit status 0: lines 975, 976, 984
- **post.log:**
  - origin's main is 3f3f6b6...: line 690
  - remote tags unchanged: line 699
  - the clock-offset heading: line 893
  - the three samples: lines 896, 899, 902
  - the workflow runs heading after the samples: line 903
  - ci run 49013115680 conclusion success: line 916
  - msrv run 49013115674 conclusion success: line 935
  - 0 FINDING lines, 0 not as expected, exit status 0: lines 959, 960, 963
- **Check counts:** counting lines ending ": as-expected" outside the printed script gives 113 for pre.log and 120 for post.log.

**Q3. Does every number, hash and quoted string in README.md appear in a primary? Yes, with the exceptions listed below.**
- **Checked and found:**
  - The four file sha256 values (README lines 13-16) match my own sha256sum.
  - close.sh is 663 lines by wc -l (line 15).
  - The script's sha256 is printed at line 11 of each log (line 20).
  - The 113 and 120 check counts.
  - The commit list (line 40), "nine steps PASS", and "7 commits, 3377 blobs, 0 findings".
  - The push-output text, including "490f545..3f3f6b6  main -> main" with two spaces.
  - Both run ids and both "success" conclusions.
  - The offsets: samples of 49.6, 49.3 and 49.0 give "49.0 to 49.6 s".
- **Not checkable from a primary:**
  - The dry-run statement (README lines 33-35: dry1, 113 / 0 / 0, exit 0, sha256 48f0e39ab547e208f77846a6cd8c649250c5dd73939eaeecba70496554312646). That log is not committed, so I could not check it.
  - The maintainer's quoted words "push once planning verifies" (line 6), and the ruling F items 1 and 2 (lines 5, 28). These came by message; the README says ruling F is not a file.
- **Remark 1 (wording):** README line 29 says "GitHub's clock was 49.0 to 49.6 s ahead". The Date header has one-second resolution and each sample is GitHub's whole second minus local_after. So 49.0-49.6 is the spread of the printed samples, not a bound on the offset; the true offset could be up to about 1 s larger. Planning may want "the printed samples give 49.0 to 49.6 s".
- **Remark 2 (status):** README line 17 lists independent-check-1.md, which does not exist yet. It is expected to be this answer.

No absolute home paths and no non-ASCII bytes in the record files; the only "/home" matches are the word "home-msgs" in the script.

Verdict: the record matches the brief, the push was exactly 490f545..3f3f6b6 (seven commits, main only, no tag), and the logs are complete; the only points open are the uncommitted dry-run log, the two message-only statements, and the wording of the offset range.
