# M10 part 4 close-out logs

specs/0057-autofit.md, rulings J and K: one push of main alone (no tag,
no force), 6062613..e4b213b, 22 commits, on planning's word (ruling K)
and the maintainer's authorisation typed in the implementing session
("push"); the ci and msrv runs of the pushed head read by gh with
--json; the post scan. Ruling K came by planning's message to the
implementing session; the maintainer's word is in the session alone.
Neither is a file in this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | f59f8564a6276f3bf61076d828b25ceb791561ec7f0bfe00b08d3ca809e64747 |
| post.log | the post mode, after the push and both runs | 9464bdccc29f2a31377bd934881f17a4c3a36322aeb7c9b6c92ce21f4d5faf7e |
| close.sh | the script that wrote both logs, as run | df5def6a28392e2fc966a6affcbdad18e29f9020c1ed995cc68ab72b499d0b8f |
| push-output.txt | the push command's stdout and stderr, written to a file by the command | 84d3cb3bd60e5124ebc4694cb3bac268740ab96550b2e4794a2ef235e3c5ffaa |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

The first four files are committed as they were written; none is
edited. Both logs print the script they ran, in full, with its sha256
(line 10 of each). close.sh is built from Milestone 10 part 3's close
script (records/logs/m10p3-close/close.sh, as run 0d997ba3...) without
LibreOffice (ruling J 2). Against it, close.sh changes the base
(6062613), the exact list and count (22), the checks of the close-out's
two commits, a sixth documentation build (autofit) and the size figures
(the four probes whose names and features the aefd5db size record gives,
and its two costs). Two more changes: the doc commit's numstat is printed
(pre.log lines 726 to 728) and no longer checked, as the brief gave none;
and the size check prints "no" when a figure cannot be read, where part
3's printed nothing. The rest is part 3's.

## The dry run (not committed)

dry1: 2026-12-10T22:01:25Z to 22:12:00Z, the script as committed here,
on e4b213b. "FINDING lines: 0", "checks and controls not as expected:
0", "pre log checks all as expected: yes", "script exit status: 0"; 191
lines as-expected, 29 of them controls. Nothing in the repository or the
script changed between dry1 and the logged run.

## The pre mode (pre.log)

Run once, 2026-12-10T22:12:37Z to 22:23:17Z (lines 2 and 1399), on HEAD
e4b213b:

- HEAD is ruling J 1's commit (line 683); the tree is clean at the start
  (line 685) and the end (line 1383).
- The range holds exactly 22 commits (line 691), in the order listed
  (line 715).
- The doc commit names ROADMAP.md and specs/0057 alone (line 725), its
  two blobs are the brief's (line 729), each named with its sha256 by
  rule GN (lines 730 and 731).
- Ruling J 1's commit names tools/ref-survey/src/autofit.rs alone (line
  737); every changed line is a comment or a line of the `<cols>` cut's
  byte positions (line 773); the positions are u64 (line 774); the
  documentation names the ordinal and the compare mode's small lines
  (line 775).
- "identity: 22 commits compared, 0 differ" (line 1152).
- "privacy: 22 commit(s), 3307 blob(s) scanned, 0 finding(s)" (line
  1164).
- The gate printed PASS for each of its nine steps (line 1181). cargo doc
  exits 0 in all six feature sets (lines 1189 to 1214).
- The size (lines 1352 to 1359): the format probe's sections 989480; the
  budget 989480 - 533216 = 456264, 2488 under the ceiling 458752; the read
  probe 1102672, the autofit probe 1092756, the read-and-autofit probe
  1155892; the cost of autofit 103276 over the core and 53220 over a
  build that has read, each checked.
- origin's main 6062613153750db5fd4ddd2cf4ff6395cd69b8c8 (line 1369); the
  remote's tags exactly v0.1.0, v0.1.1 and v0.1.2 (line 1377).
- No output file of the run holds bash's NUL warning (line 1393).
- "FINDING lines: 0", "checks and controls not as expected: 0", "pre log
  checks all as expected: yes", "script exit status: 0" (lines 1397 to
  1401); 191 lines as-expected, 29 of them controls.

## The push

After the pre run the session reported to the maintainer what would be
pushed. On the maintainer's typed "push" it rechecked HEAD e4b213b and a
clean tree, then ran `git push origin main` once with stdout and stderr
to `<phase>/push-output.txt`. The command exited 0. push-output.txt is
that file; it holds no path. It reads, in full:

    pre-push: scripts/privacy.sh --range 6062613153750db5fd4ddd2cf4ff6395cd69b8c8..e4b213b9b1ee3157df625940a906d212c3a3f20d (refs/heads/main)
    privacy: 22 commit(s), 3307 blob(s) scanned, 0 finding(s)
    PASS privacy
    To https://github.com/thekeoni1/emend.git
       6062613..e4b213b  main -> main

No tag was pushed: post.log reads the remote's tags as exactly v0.1.0,
v0.1.1 and v0.1.2. "No force" rests on the command as run and on the
output's fast-forward line "6062613..e4b213b".

## The post mode (post.log)

Run once, 2026-12-10T23:10:22Z to 23:12:05Z (lines 2 and 796), after a
wait in the session that ended when gh listed both runs of the head as
completed. GitHub gives the runs' jobs as completed at 23:10:30Z (msrv)
and 23:10:57Z (ci); the post run's reads of them, within its span, found
both completed with success (lines 749 to 776).

- The pushed head is the local HEAD (line 681); origin's main is
  e4b213b9b1ee3157df625940a906d212c3a3f20d (line 686); the remote's tags
  are exactly v0.1.0, v0.1.1 and v0.1.2 (line 694).
- The range 6062613..e4b213b holds exactly 22 commits (line 703);
  "privacy: 22 commit(s), 3307 blob(s) scanned, 0 finding(s)" (line 733).
- ci run 48669502064: conclusion success; jobs "check: completed
  success" (lines 751 and 753).
- msrv run 48669502133: conclusion success; jobs "msrv: completed
  success" (lines 770 and 772).
- No output file of the run holds bash's NUL warning (line 790).
- "FINDING lines: 0", "checks and controls not as expected: 0", "post
  log checks all as expected: yes", "script exit status: 0" (lines 794
  to 798); 61 lines as-expected, 11 of them controls.

## Scans before the record commit

Over each file of this record: the email pattern (EMAIL_RE of
scripts/privacy.sh) finds no address outside the allowlist; a grep for
the home directory's absolute path finds none; no U+2014; the gate's
hygiene step passes on the staged files. The privacy scan over
e4b213b..HEAD runs after the record commit.

## Independent check

The answer of a fresh subagent, given only the spec, the close-out's
diff b5acf56..e4b213b, close.sh and part 3's close.sh, pre.log,
post.log, push-output.txt and this README in draft, is committed as
`independent-check-1.md`, verbatim. It answered PARTLY, YES with gaps,
and PARTLY. After it this README was changed where it was wrong or
unsupported, and nothing else: the logs print the sha256 at line 10, not
11; the two further driver changes are named; the probes are tied to the
size record by name alone; the clock inference is dropped. Its other
points stand: the dry run's times and figures, the push's exit status,
the recheck before it and the maintainer's "push" rest on the session
alone; that ruling J 1 changes no output of the tool was checked by the
session before the commit (the comparison and the fit over the corpus
byte-identical to records/logs/m10p4-p3's files, the cols-alone check
over the 37 logged outputs as before) and is not a file of this record;
and the driver's filter for J 1's lines accepts any line holding
`buffer_position()`.
