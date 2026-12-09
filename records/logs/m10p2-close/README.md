# M10 part 2 close-out logs

specs/0055-reference-repair-rows-columns.md, "Close" and rulings K and
L: one push of main alone (no tag, no force), 5eb9c80..eb6d4c2, 22
commits, on planning's word (ruling L 4) and the maintainer's
authorisation typed in the implementing session ("push"); the ci and
msrv runs of the pushed head read by gh with --json; the post scan.
Ruling L came by planning's message to the implementing session and is
written into specs/0055 after this record commit; the maintainer's word
is in the session alone. Neither is a file in this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | 75b1c69bc9a3ea84574f8e6bbb7dc0ac74c70e627b72b14674cd9d58c12b7b88 |
| post.log | the post mode, after the push and both runs | 210ade833395f25b5b0b3337266ee01c00e4cd6ea70904d53cca9bec75611581 |
| close.sh | the script that wrote both logs, as run | 368e9c629e4045c3d773dbbea50da61f8498ef2ca53c8459750b3c540ca9ea40 |
| push-output.txt | the push command's stdout and stderr, written to a file by the command (ruling L 5; specs/0054 ruling F 2) | 75518ecd088389f37f2da205c25ff2f38b5802ceb392eafab3b50a118cbe9402 |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

Both logs print the script they ran, in full, with its sha256 (line 11
of each). It is built from Milestone 10 part 1's close script
(records/logs/m10p1-close/close.sh) with the LibreOffice comparison of
P3's driver, and follows specs/0054 ruling F and specs/0055 rulings K 4
and K 5:

- Identities (F 1): git's output is piped straight into sha256sum, and
  only the hex passes through a command substitution. A control checks
  that a planted commit hashes to its exact NUL-separated bytes, and
  differs from the same fields run together. The last check of each
  mode greps every file under the run directory, its log so far
  included, for bash's warning that a command substitution dropped a
  NUL byte: none (pre.log line 4663, post.log line 908). The script
  holds the warning's text in two parts, so the copy of itself it
  prints does not match.
- The push's output (F 2): in push-output.txt, below.
- The range's count in post mode (F 3): checked against 22 (post.log
  line 821).
- msrv (K 5): the script runs no msrv check and so has no msrv
  description; the CI's msrv workflow run is read in post mode.

## The dry runs (not committed)

dry1: 2026-12-09T20:57:13Z to 21:11:06Z, script sha256
e6ae1afa218dee57c5b5a1094465831ced3d98ed3576b9556885e6a3c2f69a62. It
ended "checks and controls not as expected: 2", "FINDING lines: 0",
"pre log checks all as expected: no", "script exit status: 1". Both lines
not as expected were defects of the script, not of the repository:

    # control: the planted control commit's identity hashes exactly the bytes control NUL control@example.invalid NUL control NUL control@example.invalid (the NULs kept): no
    # every emend output opened without error (ok = 82, no fail, no error): no

- The first: `git log --format` ends its output with a newline, and the
  control's expected bytes left it out. The real comparisons were not
  affected: "identity: 22 commits compared, 0 differ". The fix adds the
  newline to both of the control's planted strings.
- The second: the script's `run` wrote the open loop's output to the
  file `<run>/lo-open`, the path the loop then made as its directory
  ("mkdir: Already exists"), so no output was opened. P3's driver wrote
  that output under `<run>/gate/`. The fix writes it to
  `<run>/lo-open.out`.

Planning accepted both fixes (ruling L 1); the script dry2 and the
logged run ran is sha256 368e9c62..., five lines changed from dry1's.
dry1 is not rerun. Nothing in the repository changed between dry1 and
the logged run.

dry2: 2026-12-09T21:12:28Z to 21:30:05Z, the script above. "FINDING
lines: 0", "checks and controls not as expected: 0", "pre log checks all
as expected: yes", "script exit status: 0"; 221 lines as-expected, 39 of
them controls; "opened 82 ok 82 fail 0 error 0".

## The pre mode (pre.log)

Run once, 2026-12-09T21:30:17Z to 21:48:05Z (lines 2 and 4669), on HEAD
eb6d4c2:

- HEAD is ruling K 2 and K 3's commit (line 812); the tree is clean at
  the start (line 814) and the end (line 4653).
- The range holds exactly 22 commits (line 820), in the order listed
  (line 844).
- The doc commit names ROADMAP.md and specs/0055 alone (line 855), each
  with its sha256 by rule GN. Ruling K 1's commit names
  tools/ref-survey/src/lo.rs alone (line 866). Ruling K 2 and K 3's
  commit names its three files alone (line 872) and changes one line of
  the check file (line 877).
- "identity: 22 commits compared, 0 differ" (line 1277).
- "privacy: 22 commit(s), 3247 blob(s) scanned, 0 finding(s)" (line
  1289).
- The gate printed PASS for each of its nine steps (line 1306). cargo
  doc exits 0 with no feature (line 1314) and with refs (line 1319).
- The size:
  - "the format probe's sections: 989480" (line 1458);
  - the budget 989480 - 533216 = 456264, 2488 under the ceiling 458752
    (line 1459);
  - the refs probe 996220, so refs costs 6740 (line 1460);
  - the rowcol probe 1066240, and 1103816 built with refs (line 1461);
  - the repair's cost 37576, printed, not checked (line 1462).
- The LibreOffice comparison:
  - 82 pairs (line 1590), all written by LibreOffice (line 1758);
  - "opened 82 ok 82 fail 0 error 0" (line 1762);
  - corpus insertion differing exactly 0, corpus deletion exactly 2,
    both of kind rule (lines 4361 to 4363);
  - ruling K 4: the corrected key plus the new key sum to 462 on the
    insertion and 468 on the deletion (lines 4493 and 4494), the new
    key `cause_lo_rule_emend_rule_has_formula` reading 0 and
    `cause_lo_rule_neither` 0 in every group.
- origin's main 5eb9c80 (line 4639); the remote's tags exactly v0.1.0,
  v0.1.1 and v0.1.2 (line 4647).
- "FINDING lines: 0", "checks and controls not as expected: 0", "pre log
  checks all as expected: yes", "script exit status: 0"; 221 lines
  as-expected, 39 of them controls.

## The push

After the pre run the session reported to the maintainer exactly what
would be pushed. On the maintainer's typed "push" it rechecked HEAD
eb6d4c298ad5c73c99b57b269a5f507c773f38af, a clean tree and that
push-output.txt did not yet exist, then ran `git push origin main` once
with stdout and stderr to `<phase>/push.out`. The command exited 0.
push-output.txt is that file, with the roots scrubbed as the logs are; it
held no path, so the two are byte-identical. It reads, in full:

    pre-push: scripts/privacy.sh --range 5eb9c809f9209197f4227ff66499e1bc09fb444f..eb6d4c298ad5c73c99b57b269a5f507c773f38af (refs/heads/main)
    privacy: 22 commit(s), 3247 blob(s) scanned, 0 finding(s)
    PASS privacy
    To https://github.com/thekeoni1/emend.git
       5eb9c80..eb6d4c2  main -> main

No tag was pushed: post.log reads the remote's tags as exactly v0.1.0,
v0.1.1 and v0.1.2. "No force" rests on the command as run and on the
output's fast-forward line "5eb9c80..eb6d4c2".

## The post mode (post.log)

Run once, 2026-12-09T22:39:27Z to 22:41:08Z (lines 2 and 914), after a
wait loop in the session (gh run list for the head, every 30 seconds)
had read both runs as completed with success. The runs' job times in
post.log are GitHub's clock (msrv completedAt 22:39:33Z, ci 22:39:53Z)
and the run's start is the local clock; read together they put the jobs'
end after the post run's start. After the record's check the session
read the local clock against GitHub's `Date` header twice: 22:44:34Z
local against 22:45:15 and 22:45:16 GMT, the local clock about 41
seconds behind. At GitHub's clock the post run started near 22:40:08,
after both jobs had completed. That reading is outside the logs. post.log
itself reads both runs as completed with success when it reads them:

- The pushed head is the local HEAD (line 799); origin's main is
  eb6d4c298ad5c73c99b57b269a5f507c773f38af (line 804); the remote's tags
  are exactly v0.1.0, v0.1.1 and v0.1.2 (line 812).
- The range 5eb9c80..eb6d4c2 holds exactly 22 commits (lines 820 and
  821); "privacy: 22 commit(s), 3247 blob(s) scanned, 0 finding(s)"
  (line 851).
- ci run 48422279447: conclusion success; jobs "check: completed
  success" (lines 869 and 871).
- msrv run 48422279458: conclusion success; jobs "msrv: completed
  success" (lines 888 and 890).
- "FINDING lines: 0", "checks and controls not as expected: 0", "post
  log checks all as expected: yes", "script exit status: 0"; 61 lines
  as-expected, 11 of them controls.

## The marker in three lines (ruling M)

The first record commit of these files, 884c37e, was never pushed and is
replaced by this one. scripts/privacy.sh failed it with three email
findings, one line each: close.sh line 423, pre.log line 436 and
post.log line 435. Each is the copy of the identity control's string with
the NULs dropped, two example.invalid addresses run together, which the
scan's email rule reads as one address at a domain other than
example.invalid. On that one line of each file, and nowhere else, the
marker `<joined>` is written between the two addresses, so the line
reads `controlcontrol@example.invalid<joined>controlcontrol@example.invalid`.
privacy.sh is not changed. The files' sha256, before the marker and
after:

| File | Before (as run, at 884c37e) | After (as committed) |
|---|---|---|
| close.sh | 368e9c629e4045c3d773dbbea50da61f8498ef2ca53c8459750b3c540ca9ea40 | 7311bb94f48cc363e8a16149bbb687a850baae4a16df609f9de103121dcfa1ec |
| pre.log | 75b1c69bc9a3ea84574f8e6bbb7dc0ac74c70e627b72b14674cd9d58c12b7b88 | 09e8aa6e8f970b80463414589c4e2e913f78d54fda41e14c4b87d2e2e2ea8b03 |
| post.log | 210ade833395f25b5b0b3337266ee01c00e4cd6ea70904d53cca9bec75611581 | 2ec152ebb1504871f9b68b852f06e02ddbfc038afcf4050ac17f8fa2d25eff00 |

The files table above and line 11 of each log name the files and the
driver as run (close.sh 368e9c62...); the committed copies differ from
them by that one line each. The six files as committed at 884c37e,
unaltered, are kept outside the repository under
`<phase>/originals/`.

## Independent check

The answer of a fresh subagent, given only the spec (with ruling L as
relayed), the close-out's diff 836cf91..eb6d4c2, close.sh and
close.sh.dry1, pre.log, post.log, push-output.txt and this README in
draft, with read-only access to the repository at eb6d4c2, is committed
as `independent-check-1.md`, extracted from its transcript. Its text is
as it gave it, except one path: where it quoted the absolute home path
that ruling K 3 replaced in the P3 check file, the file reads
`<home>/emend/`.

Its answers: question 1 PARTLY, question 2 PARTLY, question 3 PARTLY.

- Question 2's disagreement, the post run's start against the jobs'
  completion times, is answered in "The post mode" above: the
  local clock runs about 41 seconds behind GitHub's (a reading outside
  the logs), which the check allowed for in its own words ("unless the
  local clock and GitHub's differ by about 26 seconds or more").
- Question 3: "mkdir: Already exists" is quoted from dry1's log, line
  1762, which is not among the files the check was given; the dry runs'
  figures, the push's rechecks and the wait loop rest on the session and
  the uncommitted dry logs alone.
- Open for planning, not acted on here: question 1 reads ruling K 1's
  "no formula in the same slot" more widely than the code, which counts
  the corrected key only when emend's element holds no formula at all;
  an element with a formula in another slot alone counts under
  "neither". In this run both read 0 under the new key and "neither", so
  the 462 and 468 stand either way.

Nothing else in this README changed after the check but this section,
the clock paragraph in "The post mode" and, under ruling M, the section
above. The check was not rerun for the marker (ruling M 4): its answer is
about the files before the marker.
