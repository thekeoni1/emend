**Independent check, M10 part 1 close-out**

I read only the files in <phase>/ic/. I ran sha256sum on them. I also pulled the script embedded in dry1.log, dry2.log, pre.log and post.log into a scratch file and hashed it. My scratch copy of dry1's script hashes to 82733fd3..., the value dry1.log line 10 prints. Diffing that copy against close.sh gives exactly the hunks in close-dry1-to-current.diff. dry2, pre and post all embed close.sh itself (sha256 19660655..., matching pre.log line 10 and post.log line 10). The other file hashes match what README-draft.md lines 11 to 13 and the commit messages claim: pre.log is 9c29924e..., post.log is c9545bcd..., and spec-0054.md is 24beca80..., the value the 97b1fc2 message names (diff-97b1fc2.txt line 8).

**1. Do the diffs do what the spec says and nothing else? YES, with two notes.**

- **diff-97b1fc2.txt (doc commit).** It changes only ROADMAP.md and specs/0054:
  - the ROADMAP row gains "P2 DONE ...; close-out briefed" (line 21);
  - the spec's P2 row becomes DONE (line 34);
  - it adds ruling C, the P2 verification and ruling D (lines 44 to 123). These match spec-0054.md lines 280 to 359.
  - It also adds two blank lines before ruling C (lines 42 to 43), which changes nothing.
  - The figures in the ROADMAP row match the spec's P2 verification: 264910 of 264910, 541 of 541, 6740 (spec lines 330 to 336).
- **diff-5eb9c80.txt (code commit).** It changes only the //! doc comment at the top of tools/ref-survey/src/functions.rs (lines 22 to 32), as ruling D 1 asks (spec lines 353 to 357). pre.log lines 612 to 613 show the `-U0` diff is only //! lines. The commit is dated 05:33:58 and 05:34:20 -0800 (13:33:58Z and 13:34:20Z, diff line 3 in each file). That is before dry1 started at 13:38:40Z, so it came before the pre mode, as ruling D 1 requires. "No probe changes" holds: the refs probe still reads 996220 (pre.log line 961).
  - Note: the new first line still says the names are "the list of ECMA-376 Part 1, 18.17.7" (diff-5eb9c80.txt line 27). That still presents the list as the standard's own, while line 29 says it was written from memory. Ruling D 1's sense is met, but line 27 alone overstates it.
- **close-dry1-to-current.diff (driver change).** It changes exactly two things, both described in README-draft.md lines 37 to 41:
  - fixture() now uses `printf --`, keeps its arguments in fx_args, and adds a `[ -s ]` check;
  - ctl-size0 is now written with `:` and checked to be 0 bytes.
  - The other changes it produces are the renamed check text "(not empty, bytes equal the format's)" and line numbers that shift by 4. With the bodies stripped of the script, the dry1 and pre logs differ only in those texts, timestamps, the control repository's hash, cargo build order and timings, and the dry1 failure.
  - Note: the diff's file times are 05:48:26 and 05:48:37 -0800 (13:48:26Z and 13:48:37Z). dry1 ended at 13:47:47Z (dry1.log line 1025) and dry2 started at 13:49:35Z (dry2.log line 2). So the fix was written and dry2 started within about two minutes of dry1 ending. These files cannot show whether planning's word (README "ruling E 1") came before dry2, as the spec's phase order "dry run, stop report, planning's word" (spec lines 144 to 147) expects.

**2. Do the logs contain every line the spec requires? PARTLY.**

The spec's Close row (spec line 153) asks for only three things: the push of the range carrying the listed commits, the branch alone with no tag, and the range scan. It lists no log lines. close.sh lines 3 to 4 and 28 to 34 say the detailed list came from "planning's close-out brief of 2026-12-09", which is not among these files, so I can only check against close.sh's own list.

Present in pre.log:
- environment check (line 556) and HEAD is the D 1 commit (line 559);
- range of 13 commits, a straight line, parent 8bc601f, and the list (lines 562 to 580);
- doc commit names its two files with their sha256 (lines 582 to 590);
- D 1 commit is comment-only, with its controls (lines 591 to 616);
- every message and tree checked for non-ASCII, trailers and U+2014 (lines 618 to 837), with controls (lines 838 to 861);
- identity: 13 compared, 0 differ (lines 878 to 879);
- privacy: 13 commits, 3194 blobs, 0 findings (lines 889 to 894);
- gate: nine PASS lines (lines 897 to 907);
- sizes: 989480, budget 456264, 2488 under, refs 996220, cost 6740 (lines 1000 to 1006);
- remote: main is 8bc601f, tags exactly v0.1.0 to v0.1.2 (lines 1007 to 1022);
- clean tree and HEAD unmoved (lines 1023 to 1027);
- summary (lines 1023 to 1028 of the file's tail: FINDING 0, not as expected 0, yes, exit 0).

Present in post.log:
- remote main is 5eb9c80 and the tags (lines 561 to 575);
- range and straight line (lines 577 to 595);
- privacy: 13, 3194, 0 (lines 597 to 602);
- ci run 48332140727 and msrv run 48332141016: completed, success, jobs (lines 604 to 641);
- summary (lines 653 to 658).

Gaps:
- **(a) The push is not in any log.** There is no push.txt. The M9 part 3 model saved one (model README lines 12 and 38).
- **(b) No mode checks for a local tag.** Neither mode runs a local tag check, so "no tag" is shown only for the remote (pre.log line 1019, post.log line 572).
- **(c) Post mode never checks that the range holds 13 commits.** It prints 13 (post.log line 578) and checks privacy against the count it reads (line 602), but no check compares the count to 13.
- **(d) The identity check is weaker than the script says.** ident_of captures NUL-separated output with `$(...)`, which drops the NULs. pre.log lines 863 to 877 and 881 to 882 show 16 "ignored null byte" warnings. The hash is therefore over the four identity fields run together, not "NUL-separated" as close.sh line 205 says. A boundary shift between fields would hash the same. README-draft.md does not mention these warnings.

**3. Does every number and quoted string in README-draft.md appear in a primary? PARTLY.**

Verified:
- every sha256;
- the dry1, dry2, pre and post start and end times;
- the dry1 control line and "printf: --: invalid option" (dry1.log lines 609 and 614);
- "the fixture ctl-d1 was written as meant: as-expected" (dry1.log line 613);
- the dry1 and dry2 summary strings;
- pre lines 580, 878 and 890 quoted exactly, including the double space before "and HEAD";
- 989480, 533216, 456264, 2488, 458752, 996220 and 6740;
- 5eb9c809f9209197f4227ff66499e1bc09fb444f and 8bc601f0e7baae8a724d662fe8379999ea9696bb;
- the post tag list, run ids, job strings and summaries.

Not in any primary here, or contradicted:
1. "ruling E 3" (README line 5) and "ruling E 1" (line 41). spec-0054.md has no ruling E; it ends at ruling D (line 351 onward).
2. The maintainer's authorisation `("push")` (line 6). No primary carries it.
3. The whole push output block (lines 72 to 76):
   - "pre-push: scripts/privacy.sh --range 8bc601f0e7baae8a724d662fe8379999ea9696bb..5eb9c809f9209197f4227ff66499e1bc09fb444f (refs/heads/main)"
   - "To https://github.com/thekeoni1/emend.git"
   - "   8bc601f..5eb9c80  main -> main"

   None of these appear in any file here. "privacy: 13 commit(s), 3194 blob(s) scanned, 0 finding(s)" and "PASS privacy" do appear, but only as output of the script's own scans (pre.log lines 890 to 891, post.log lines 598 to 599), not the hook's. So no primary carries the push output, as the README itself admits ("copied from the session").
4. "the session rechecked HEAD ..., a clean tree and origin's main" after the pre run (lines 66 to 68). The values match pre.log, but no primary records a recheck after the pre run.
5. "No tag was made or pushed" (line 78). Only "pushed" is backed (remote tags, post.log line 572). "made" (a local tag) is not checked anywhere.
6. "after both runs had completed" (lines 82 to 83) is contradicted. post.log line 2 shows the post run started at 15:08:17Z. post.log line 611 shows the ci job's completedAt as 15:08:19Z, and line 630 shows msrv's as 15:08:17Z. The runs were complete when gh read them later in that run, but not when it started.
7. "(lines 897 to 907)" for "printed PASS for each of its nine steps" (line 57) is imprecise. The nine PASS lines are 897 to 905, line 906 is the exit check, and line 907 is the count check.
8. "(no tag, no force)" (line 4). "no force" is not evidenced directly. It is consistent with origin's main moving from 8bc601f, the first commit's parent, to 5eb9c80 along a straight line (post.log lines 594 to 595).
9. "independent-check-1.md ... named in the commit message" (line 14) refers to a commit that does not exist yet, so nothing here can verify it.
