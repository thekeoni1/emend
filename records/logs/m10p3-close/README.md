# M10 part 3 close-out logs

specs/0056-reference-repair-sheets.md, "Close", rulings I and J: one push
of main alone (no tag, no force), eb6d4c2..6062613, 26 commits, on
planning's word (ruling J 3) and the maintainer's authorisation typed in
the implementing session ("push"); the ci and msrv runs of the pushed
head read by gh with --json; the post scan. Ruling J came by planning's
message to the implementing session and is written into specs/0056 after
this record commit; the maintainer's word is in the session alone.
Neither is a file in this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | 0eb577ac6da69803da7b33cdef19ef494bacf607090657f4af0fe4bbef162856 |
| post.log | the post mode, after the push and both runs | f33e869f3aafbc4b56a720996f352ff6918ac2dc96796264f25c85745034b77d |
| close.sh | the script that wrote both logs, as run | 0d997ba3695659d70664dbcfb2f458cdcc76e7bbb2f40bd25a0f7245417cefae |
| push-output.txt | the push command's stdout and stderr, written to a file by the command (ruling J 4) | ef3705415f45ed9a7e3088b47ec4fc9e3f1e9102bc40e8976f4f52b2d2af2eb1 |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

All five files are committed as they were written; none is edited. Both
logs print the script they ran, in full. close.sh is built from Milestone
10 part 2's close script (records/logs/m10p2-close/close.sh, as run
368e9c62...) without the LibreOffice comparison: part 3's close-out
changed no code. It keeps the at sign of its trailer and control
addresses in a variable, so its own text holds no string the email
pattern matches, and it checks that over itself (pre.log line 1469).

## The dry runs (not committed)

dry1: 2026-12-10T04:55:05Z to 05:05:31Z, script sha256
c6890e848db02fb972186c8efbee00e8bcbf8e80cd305e26327a237bfc159dfc. It
ended "FINDING lines: 0", "checks and controls not as expected: 1", "pre
log checks all as expected: no", "script exit status: 1". The one line
not as expected (dry1's log line 762):

    # and some line changed: no

It checks that ruling I 1's commit changes some line. The check counted
lines matching `^[-+] `, a sign then a space; the lines that commit
changes are documentation comments and begin `-///` and `+///`, so the
count was 0. It was a defect of the script, not of the repository. The
fix counts the lines that begin + or - and are not the diff's `+++ ` or
`--- ` file headers, and names that in the check's text; it is the one
line changed (close.sh line 445):

    <   check "and some line changed" eval '[ "$(grep -c -E "^[-+] " "$RUN/ka-diff")" -gt 0 ]'
    >   check "and some line changed (a + or - line that is not a file header)" eval '[ "$(grep -E "^[-+]" "$RUN/ka-diff" | grep -c -v -E "^(\+\+\+|---) ")" -gt 0 ]'

Planning accepted the fix (ruling J 1). dry1 is not rerun. Nothing in
the repository changed between dry1 and the logged run.

dry2: 2026-12-10T05:06:26Z to 05:16:52Z, the script as committed here.
"FINDING lines: 0", "checks and controls not as expected: 0", "pre log
checks all as expected: yes", "script exit status: 0"; 211 lines
as-expected, 30 of them controls.

## The pre mode (pre.log)

Run once, 2026-12-10T05:16:57Z to 05:27:25Z (lines 2 and 1506), on HEAD
6062613:

- HEAD is ruling I 2 and I 3's commit (line 688); the tree is clean at
  the start (line 690) and the end (line 1490).
- The range holds exactly 26 commits (lines 695 and 696), in the order
  listed (line 724).
- The doc commit names ROADMAP.md and specs/0056 alone (line 735), each
  with its sha256 by rule GN (lines 741 and 742). Ruling I 1's commit
  names tools/ref-survey/src/lo.rs alone (line 748) and changes some line
  (line 762). Ruling I 2 and I 3's commit names its three files alone
  (line 770).
- "identity: 26 commits compared, 0 differ" (line 1263).
- "privacy: 26 commit(s), 3277 blob(s) scanned, 0 finding(s)" (line
  1275).
- The gate printed PASS for each of its nine steps (lines 1282 to 1290
  and 1292). cargo doc exits 0 in all five feature sets (lines 1300 to
  1320).
- The size (lines 1459 to 1463):
  - the format probe's sections 989480;
  - the budget 989480 - 533216 = 456264, 2488 under the ceiling 458752;
  - the refs probe 996220, so refs costs 6740;
  - the rowcol probe 1066240, and 1121852 built with refs;
  - the repair's cost 55612, printed, not checked.
- origin's main eb6d4c298ad5c73c99b57b269a5f507c773f38af (line 1476);
  the remote's tags exactly v0.1.0, v0.1.1 and v0.1.2 (line 1484).
- No output file of the run holds bash's NUL warning (line 1500).
- "FINDING lines: 0", "checks and controls not as expected: 0", "pre log
  checks all as expected: yes", "script exit status: 0" (lines 1504 to
  1508); 211 lines as-expected, 30 of them controls.

## The push

After the pre run the session reported to the maintainer exactly what
would be pushed. On the maintainer's typed "push" it rechecked HEAD
6062613153750db5fd4ddd2cf4ff6395cd69b8c8, a clean tree, 26 commits
ahead of origin/main, and origin's main at eb6d4c2, then ran
`git push origin main` once with stdout and stderr to
`<phase>/push.out`. The command exited 0. push-output.txt is that file;
it held no path, so the two are byte-identical. It reads, in full:

    pre-push: scripts/privacy.sh --range eb6d4c298ad5c73c99b57b269a5f507c773f38af..6062613153750db5fd4ddd2cf4ff6395cd69b8c8 (refs/heads/main)
    privacy: 26 commit(s), 3277 blob(s) scanned, 0 finding(s)
    PASS privacy
    To https://github.com/thekeoni1/emend.git
       eb6d4c2..6062613  main -> main

No tag was pushed: post.log reads the remote's tags as exactly v0.1.0,
v0.1.1 and v0.1.2. "No force" rests on the command as run and on the
output's fast-forward line "eb6d4c2..6062613".

## The post mode (post.log)

Run once, 2026-12-10T15:14:14Z to 15:15:58Z (lines 2 and 805), after the session read both runs of the head as completed with
success. The runs' jobs completed at 13:02:55Z (msrv) and 13:03:00Z (ci)
by GitHub's clock, more than two hours before the post run started.

- The pushed head is the local HEAD (line 686); origin's main is
  6062613153750db5fd4ddd2cf4ff6395cd69b8c8 (line 691); the remote's tags
  are exactly v0.1.0, v0.1.1 and v0.1.2 (line 699).
- The range eb6d4c2..6062613 holds exactly 26 commits (lines 707 and
  708); "privacy: 26 commit(s), 3277 blob(s) scanned, 0 finding(s)"
  (line 742).
- ci run 48551685886: conclusion success; jobs "check: completed
  success" (lines 760 and 762).
- msrv run 48551686201: conclusion success; jobs "msrv: completed
  success" (lines 779 and 781).
- No output file of the run holds bash's NUL warning (line 799).
- "FINDING lines: 0", "checks and controls not as expected: 0", "post
  log checks all as expected: yes", "script exit status: 0" (lines 803
  to 807); 61 lines as-expected, 11 of them controls.

## Scans before the record commit

Over each of the five files of this record: the email pattern
(EMAIL_RE of scripts/privacy.sh) finds no address outside the allowlist
(the identity address, noreply at anthropic.com, example.invalid); pre.log's
26 matches are the trailer's address. A grep for the home directory's
absolute path finds none. The gate's hygiene step passes on the staged
files.

## Independent check

The answer of a fresh subagent, given only the spec (with ruling J as
relayed), the close-out's diff 6994fb0..6062613, close.sh and dry1's
close.sh, pre.log, post.log, push-output.txt and this README in draft,
with read-only access to the repository at 6062613, is committed as
`independent-check-1.md`, verbatim.

Its answers: question 1 PARTLY, question 2 YES, question 3 PARTLY. One
character in it is outside ASCII, a multiplication sign (its line 57), as
it gave it.

- Question 1's disagreement is with the README of the repository as
  pushed (6062613): its new paragraph says LibreOffice "keeps a sheet
  name its workbook no longer holds", where ruling I 1 and lo.rs say the
  count does not test which name it is. That commit is pushed and is not
  changed here. Open for planning.
- Question 3: dry1's and dry2's times and summaries rest on the dry
  logs, kept outside the repository and not given to the check. The
  maintainer's "push", the rechecks before it, the push's exit status
  and the session's read of the runs rest on the session alone. The
  scans before the record commit are this README's, run after the
  draft the check read. The check also found the pushed README's "one
  sheet each" in no primary; it is left to planning with the above.

Nothing in this README changed after the check but this section.
