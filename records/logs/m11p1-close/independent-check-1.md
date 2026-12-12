1. Does the diff do what ruling D and ruling E say, and nothing else? YES

- Doc commit. `git show --stat 0228977` lists exactly two files, ROADMAP.md and specs/0061-calc-survey-and-parser.md, and its parent is 53cafde. `git show 0228977:<file> | sha256sum` gives 0e421ff81fadd8e58238b48cc3e1272be6ec7661071afe18449550aba6740aa6 for specs/0061 and c9e353f88a16fa9d4626a13dcd7e0ecd606625abd548bc5567fe7813a01ab1f7 for ROADMAP.md. Both equal the briefed hashes.
- Range. `git log --format='%h %p %s' 3f3f6b6..0228977` gives a straight line of 8 commits: 6af5463 (parent 3f3f6b6), 9d39a10, 674f51a, ae1ba27, 09ad946, 8a3020c, 53cafde, 0228977. That is the briefed list in the briefed order, and `git rev-list --count` gives 8.
- Remote. `git ls-remote origin` shows refs/heads/main at 0228977a2b704ec1fe09031a3292fa88185e281d. The tags are v0.1.0 cf727f7, v0.1.1 635aaba, v0.1.2 8bc601f and v0.2.0 fcc7310, with no new tag. `git tag -l` shows the same four.
- Staged diff. `git diff --cached --stat` shows exactly five new files under records/logs/m11p1-close/: README.md, close.sh, post.log, pre.log and push-output.txt. Nothing else is staged or modified.
- Driver. I diffed records/logs/0060-close/close.sh at HEAD against the staged close.sh (664 lines). Every difference falls into one of these groups:
  - the header comment (lines 2-7);
  - the base 490f545 changed to 3f3f6b6 in comments, notes and check texts;
  - the constants PHASE (0060-close changed to m11p1-close), BASE_FULL, SUBJ_DOC, WANT_LIST (the 8 briefed commits), WANT_COUNT=8, GN_FILES and GN_HASHES (the two briefed hashes);
  - the tool-guard control name (emend-no-such-tool-0060c changed to emend-no-such-tool-m11c);
  - the log title (specs/0061 ... ruling D);
  - "ruling E 3" written as "specs/0060 ruling E 3" in six places.

  No logic line changed, and the clock-offset step is untouched.
  - Remark: ruling D 3 names only "constants and range texts". The citation rewording and the guard-control name fall under the "ruling citations" and "constants" allowed in my brief. The README cites "planning's ruling D 3" for the citation rewording. That is a loose reading, but harmless.
- File hashes. `sha256sum` on the staged blobs and on the work-tree files gives:
  - README.md: 78ded0ba...
  - close.sh: 39c8108c5ec43b14619423e3d459c77ea96c0061ce7ba173da452e4b32a7fc4a
  - pre.log: ff9c4e30c342e16a7df24f8843939ee795d6e26ee6e0cefa3e58aec3da89e13d
  - post.log: 40c6e6188fb77e5e34c630f7f8b53873e90ff2c1fc94196e16044581c4c75d02
  - push-output.txt: 265013de1bd81453876ab1e08ca70ed1eeffdcebf24453bdbaa08519e781ac8d

  Each equals the README's table and the draft report. The originals under <home>/.cache/emend-build/m11p1-close/ (pre/pre.log, post/post.log, push-output.txt, scripts/close.sh) hash the same.
- Script in the logs. Line 11 of both logs reads "script sha256: 39c8108c...". The script listing inside each log, with its "#     " prefix stripped, hashes to 39c8108c... in both pre.log and post.log.
- Driver unchanged between dry run and logged pre (ruling E1). dry1-pre.log and pre.log differ only in the run directory name and invocation, one control commit id (line 913) and the free-space byte count.
- Record files. The record holds what D and E list, less independent-check-1.md, which the README names as "named in the commit message".

2. Do the logs contain every line the rulings require? YES

pre.log:
- line 1003 "# FINDING lines: 0"
- line 1004 "# checks and controls not as expected: 0"
- line 1012 "# script exit status: 0"
- 117 lines ending ": as-expected" after line 12
- line 938 "privacy: 8 commit(s), 3408 blob(s) scanned, 0 finding(s)"
- lines 951-959 the nine gate PASS lines: host, i686, fmt, clippy, doc, native (allowlisted -sys: none), licences, hygiene, privacy; then "the gate printed PASS for each of its nine steps: as-expected"
- range check: "the range holds exactly 8 commits: as-expected", "the range is exactly, in order: 6af5463 9d39a10 674f51a ae1ba27 09ad946 8a3020c 53cafde 0228977 : as-expected", "its first commit's parent is 3f3f6b6: as-expected"

post.log:
- lines 909-918, the section "the local clock against GitHub's (specs/0059 ruling E), before the workflow runs are read", with three samples: github_minus_local_after=49.0, 49.5, 49.0. These come before line 919 "## the two workflow runs of the pushed head", so the offset is printed before the runs are read.
- Run reads:
  - line 921 lists ci run 49025610255, conclusion success, headSha 0228977a...; line 932 "ci run 49025610255: conclusion success: as-expected"
  - line 940 lists msrv run 49025610155, conclusion success; line 951 "msrv run 49025610155: conclusion success: as-expected"
- Remote state:
  - line 679 "origin's main is 0228977a2b704ec1fe09031a3292fa88185e281d: as-expected"
  - line 688 "the remote's tags are exactly: refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 : as-expected"
  - line 698 for the local tags
- line 975 "FINDING lines: 0", line 976 "not as expected: 0", line 979 "script exit status: 0"; 124 lines ending ": as-expected"

Live re-read: `gh run view 49025610255 --json name,event,headSha,status,conclusion` returns name ci, event push, headSha 0228977a2b704ec1fe09031a3292fa88185e281d, status completed, conclusion success. The same command for 49025610155 returns name msrv with the same values.

push-output.txt (5 lines) holds:
- "privacy: 8 commit(s), 3408 blob(s) scanned, 0 finding(s)"
- "PASS privacy"
- "3f3f6b6..0228977  0228977a2b704ec1fe09031a3292fa88185e281d -> main"

dry1-pre.log: 117 as-expected, "FINDING lines: 0", "not as expected: 0", "script exit status: 0", privacy 8/3408/0, and the same nine PASS lines. Its sha256 is 4fc83a921b33cd842b8403b6173aaf4092720885b2521b2ff796b8e1cead7a01, which equals the README and the draft.

3. Does every number and quoted string in the README and the draft report appear in a primary? YES, with two remarks.

Every figure checks against a primary:
- the range 3f3f6b6..0228977 and its 8 commits
- the 8-commit list
- "i authorize push" (<scratch>/briefs.md, E2)
- all five file hashes, the dry1 hash and the doc commit's full hash 0228977a2b70...
- the specs and ROADMAP hashes
- 664 lines (`wc -l`)
- "line 11"
- 117/0/0 with exit 0 for dry1 and for pre
- 124/0/0 with exit 0 for post
- privacy 8 commits, 3408 blobs, 0 findings
- nine PASS
- "3f3f6b6..0228977"
- main at 0228977 and the tags v0.1.0 to v0.2.0
- 49.0 to 49.5 s (post.log lines 912, 915, 918)
- ci run 49025610255 and msrv run 49025610155, both success
- the citations specs/0059 ruling E and specs/0060 ruling E 3

The README says the saved API responses stay under the run directory and are not committed. A read-only listing of <home>/.cache/emend-build/m11p1-close/post shows rate-limit-1..3, view-ci and view-msrv, none of which is staged.

Remarks, not disagreements with any figure:
- (a) The README says "Rulings D and E came by planning's messages to the implementing session and are not files of this record". Ruling D is in fact committed in specs/0061 at 0228977, section "Planning ruling D". The sentence is not false, but the README could say where D lives. Only ruling E is outside the repository.
- (b) The README's "(planning's ruling D 3)" for the citation rewording stretches D 3's words "constants and range texts", as noted under question 1.

Nothing was modified, staged or committed in <repo>. I made two temporary files under the session scratchpad (outside <scratch>) during the check and deleted them.
