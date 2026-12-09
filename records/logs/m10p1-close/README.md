# M10 part 1 close-out logs

specs/0054-reference-lexer.md, "Close" and ruling D: one push of main
alone (no tag, no force), 8bc601f..5eb9c80, 13 commits, on planning's
word (ruling E 3) and the maintainer's authorisation typed in the
implementing session ("push"); the ci and msrv runs of the pushed head
read by gh with --json; the post scan. Ruling E came by planning's
message to the implementing session (2026-12-09T13:49:32Z in the
session's transcript) and is not yet in specs/0054; the maintainer's
word is in the session alone. Neither is a file in this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | 9c29924efd6718e4b9b7b96335fd683deedfaa750aeb419fa0303e2e1e1f8b9a |
| post.log | the post mode, after the push and both runs | c9545bcd650dccfe38aee4f2049896d106a27897a10e598f9f9c1408703fa0c3 |
| close.sh | the script that wrote both logs | 19660655bd045e71003a745fff291d9c0103d4b3351b16c229dc9b1412d331ec |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

Both logs print the script they ran, in full, with its sha256
19660655bd045e71003a745fff291d9c0103d4b3351b16c229dc9b1412d331ec (pre.log
line 10, post.log line 10). The script is modelled on M9 part 2's close
script (records/logs/m9p2-close/close.sh) and follows specs/0051 ruling L.

## The dry runs (not committed)

dry1: 2026-12-09T13:38:40Z to 13:47:47Z, script sha256
82733fd3aff708bb81469abf621fa30c4aa18f6924f3caf2bf534839191da9a3. It
ended "checks and controls not as expected: 1", "FINDING lines: 0", "pre
log checks all as expected: no", "script exit status: 1". The one line
not as expected was a control of the script, not a check of the
repository:

    # control: over a planted diff with one code line the counts read exactly 3 changed and 1 not a doc comment: no

Its cause: the planted diff's printf format began "---", which bash's
printf refused as an option, so the fixture was written empty
("printf: --: invalid option" on stderr, in the log just above). The script's fixture
check compared the file with a second printf of the same format, which
was empty too, so it read "the fixture ctl-d1 was written as meant:
as-expected" over two empty sides. The fix, in the script dry2 and the
logged run ran: fixture() passes "--" before the format, and its check
also requires the file not to be empty; the empty fixture ctl-size0 is
now written with ":" and checked to be exactly 0 bytes. Planning
accepted the fix in ruling E 1, which reached the session at 13:49:32Z,
after the stop report on dry1 and before dry2 started. dry1 is not rerun; nothing in the
repository changed between dry1 and the logged run.

dry2: 2026-12-09T13:49:35Z to 13:58:43Z, the script above. "FINDING
lines: 0", "checks and controls not as expected: 0", "pre log checks all
as expected: yes", "script exit status: 0".

## The pre mode (pre.log)

Run once, 2026-12-09T13:59:07Z to 14:08:18Z, on HEAD 5eb9c80:

- "the range holds 13 commits: 66d6512 150ccca 1f19701 bab1e82 d049619
  26f1e66 6f9da5e 962ea65 e4f2ed9 e64878b 4de3225 97b1fc2  and HEAD"
  (line 580).
- "identity: 13 commits compared, 0 differ" (line 878).
- "privacy: 13 commit(s), 3194 blob(s) scanned, 0 finding(s)" (line 890).
- The gate printed PASS for each of its nine steps (the PASS lines are
  897 to 905; the check that counts them is line 907).
- "the format probe's sections: 989480"; the budget 989480 - 533216 =
  456264, 2488 under the ceiling 458752; "the refs probe's sections:
  996220"; the cost of refs 6740.
- "FINDING lines: 0", "checks and controls not as expected: 0", "pre log
  checks all as expected: yes", "script exit status: 0".

## The push

After the pre run the session rechecked HEAD
5eb9c809f9209197f4227ff66499e1bc09fb444f, a clean tree and origin's main
8bc601f0e7baae8a724d662fe8379999ea9696bb, then ran `git push origin
main` once. Its output, copied from the session (it was not saved to a
file by the command):

    pre-push: scripts/privacy.sh --range 8bc601f0e7baae8a724d662fe8379999ea9696bb..5eb9c809f9209197f4227ff66499e1bc09fb444f (refs/heads/main)
    privacy: 13 commit(s), 3194 blob(s) scanned, 0 finding(s)
    PASS privacy
    To https://github.com/thekeoni1/emend.git
       8bc601f..5eb9c80  main -> main

No tag was pushed: post.log reads the remote's tags as exactly v0.1.0,
v0.1.1 and v0.1.2. No mode checks local tags. "No force" rests on the
command as typed and on the range: origin's main moved from 8bc601f,
the parent of the range's first commit, along a straight line.

## The post mode (post.log)

Run once, 2026-12-09T15:08:17Z to 15:09:52Z. It was started after a
wait loop in the session (gh run list for the head, every 30 seconds)
had read both runs as completed: "[{"conclusion":"success","status":
"completed","workflowName":"msrv"},{"conclusion":"success","status":
"completed","workflowName":"ci"}]". The jobs' completedAt times in
post.log (ci 15:08:19Z, msrv 15:08:17Z) are GitHub's clock; the run's
own start time is the local clock. Read together they put the jobs'
end at or after the post run's start, which can only be a difference
between the two clocks, since the wait loop had seen both runs
completed before the post run began. post.log itself reads both runs
as completed with success when it reads them:

- origin's main is 5eb9c809f9209197f4227ff66499e1bc09fb444f; the
  remote's tags are exactly v0.1.0, v0.1.1 and v0.1.2.
- The range 8bc601f..5eb9c80 holds 13 commits in a straight line;
  "privacy: 13 commit(s), 3194 blob(s) scanned, 0 finding(s)".
- ci run 48332140727: conclusion success; jobs "check: completed
  success".
- msrv run 48332141016: conclusion success; jobs "msrv: completed
  success".
- "FINDING lines: 0", "checks and controls not as expected: 0", "post
  log checks all as expected: yes", "script exit status: 0".

## After the independent check

The check (independent-check-1.md) answered YES, PARTLY, PARTLY. Its
inputs were frozen in <phase>/ic/ before it ran. Its text is committed
as it gave it, except one path: where it named the input directory by
its absolute path, the file reads "<phase>/ic/".

Changes made to this README after the check, each from one of its
points: the source of ruling E and of the maintainer's word (the
opening and dry1 paragraphs); the gate's line numbers; the tag and
force sentences of the push; the post run's start against the runs'
completion times. Points left as they are, for planning:

- The identity check is weaker than its comment says. ident_of reads
  git's NUL-separated output through a command substitution, which
  drops the NULs (pre.log shows 16 "ignored null byte" warnings from
  close.sh line 210). The hash is over the four fields run together.
  The 13 commits still compare equal to 8bc601f's on that hash.
- The push output is not in any file: it was not saved by the command,
  and is quoted above from the session.
- Post mode prints the range's count (13) and checks privacy against
  it, but no check compares the count with 13.
- The first line of the D 1 comment still reads "the list of ECMA-376
  Part 1, 18.17.7" before saying it was written from memory.

This record commit is local and goes with the next push.
