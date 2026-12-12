# specs/0059 close-out logs

specs/0059-umya-comparison-and-docs.md, close-out: one push of main,
fcc7310..490f545, 11 commits, no tag, no force, on planning's word
(ruling D) and the maintainer's authorisation typed in the implementing
session; the ci and msrv runs of the pushed head read by gh with --json;
the post scan. Ruling D came by planning's message to the implementing
session and is not a file of this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | 0c848960016bea3d080975a8785ec0d6082642fbe5fddfcdf2282a3d408fceee |
| post.log | the post mode, after the push and both runs | 45b0ae04f9de5c8bd4668685382b66e0411bc4ee275aa9f182bec419db8d0a5c |
| close.sh | the script that wrote both logs, as run, 641 lines by wc -l | fb027c00bac906c242ec03ac245a72bbaf4c443e5a8e7f4198fadd594106d0e7 |
| push-output.txt | the push command's stdout and stderr, written to a file by the command | 7302c95a0902cf1565569e8a3122b35ac821d39371a3b5d543577d8bc5b827e8 |
| clock-offset.txt | the local clock against GitHub's, measured after the post run and after the independent check | 1a4b78e13d1cfc96ae9ad333aa151e58584e7d2a0a82b9c2dd32ab7c7fa6828c |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

The first four files and clock-offset.txt are committed as they were written; none is
edited. Each log prints the script's sha256 at its line 11 and the
script in full. close.sh is built from Milestone 10 part 5's close script
(records/logs/m10p5-close/close.sh) for a push with no release: the base
fcc7310 and the 11-commit list, rule GN's check of the close-out doc
commit, a home-path check over the range's messages, an ancestor check
of origin's main, and a check that the local tags are unchanged; the
release checks, the packaging dry run, the whole-history scan and the
tag are removed.

## The dry run (not committed)

dry1 ran once on 490f545 with the same driver (fb027c00...),
2026-12-12T15:22:55Z to 15:32:47Z. Its log (sha256
2afc28009d100ca763438c1122a1694cc9c7b8247cf2de22e59f26c7e86f5393, 1031
lines) has 129 lines as-expected, 0 not, 0 FINDING lines, script exit
status 0. The driver was not changed between dry1 and the logged runs.
Neither dry1's log nor its run directory is a file of this record.

## The pre mode (pre.log)

Run once, 2026-12-12T16:45:25Z to 16:55:20Z (lines 2 and 1024), on HEAD
490f545:

- origin's main is fcc731049df46c89a9ac2e4334943e4c80559bad (line 670);
  the remote's tags are exactly v0.1.0, v0.1.1, v0.1.2 and v0.2.0 (line
  679).
- "the range's commit count: 11" (line 692).
- Rule GN: ROADMAP.md at the doc commit, sha256
  622d8c1a7a5bfc47dc4f5a2e701039f53c1bb6bae74160683b24ce7459fe6df1 (line
  715); specs/0059-umya-comparison-and-docs.md, sha256
  98ea5f45ea0b37f5144287479ef79e0687489c8e93f9cec780255c7de6c169da (line
  718).
- "0 lines of the range's messages hold a home path" (line 940).
- "identity: 11 commits compared, 0 differ" (line 945).
- "privacy: 11 commit(s), 3370 blob(s) scanned, 0 finding(s)" (line
  957).
- Free space 224772321280 bytes (209 GiB) before building (line 966).
- The gate printed PASS for each of its nine steps (line 980).
- The repository is PUBLIC (line 988).
- "FINDING lines: 0", "checks and controls not as expected: 0", "pre log
  checks all as expected: yes", "script exit status: 0" (lines 1022,
  1023, 1025 and 1031); 129 lines as-expected, 29 of them controls.

Against dry1's log the pre log differs only in the start and end times,
the invocation's run name, the free space, the target's size and the
commit id of the planted control repository (line 932), which holds a
timestamp.

## The push

The maintainer typed "push" in the implementing session after the
session reported that planning's word was given for main at 490f545
and that the maintainer's typed authorisation was still required. The
session checked HEAD 490f545 and a clean tree, ran the pre mode, then
ran `git push origin main` once with stdout and stderr to
push-output.txt. The session's console showed exit status 0 and then
`git ls-remote origin refs/heads/main` giving
490f5454dca1f1a83c54819f3ec7f3a40015544c; neither is in a file of this
record, and post.log line 668 gives origin's main independently.
push-output.txt holds no home or /tmp path (it names scripts/privacy.sh
and the remote's URL). It reads, in full:

    pre-push: scripts/privacy.sh --range fcc731049df46c89a9ac2e4334943e4c80559bad..490f5454dca1f1a83c54819f3ec7f3a40015544c (refs/heads/main)
    privacy: 11 commit(s), 3370 blob(s) scanned, 0 finding(s)
    PASS privacy
    To https://github.com/thekeoni1/emend.git
       fcc7310..490f545  main -> main

"No force" rests on the command as run and on the output's fast-forward
line "fcc7310..490f545". No tag was made or pushed.

## The post mode (post.log)

Run once, 2026-12-12T16:59:34Z to 17:01:19Z by the local clock (lines 2
and 998). Before starting it the session polled `gh run list --commit
490f545` until both runs showed completed, and the last poll printed
"msrv completed success" and "ci completed success"; that poll's output
is in the session's console, not in a file of this record. GitHub gives
the runs' jobs as completed at 16:59:53Z (msrv) and 17:00:13Z (ci)
(lines 967 and 948), which by the local clock is after the post run
started. The independent check found this. The local clock runs behind
GitHub's: clock-offset.txt, measured after the check, gives GitHub's
Date header 48.8 to 49.3 s ahead of the local clock (the header has
one-second resolution). With that offset the post run started at about
17:00:23Z by GitHub's clock, after both jobs completed. The offset was
not measured at the time of the run, so this rests on the clock's
drift being steady over the few minutes between the two.

- The pushed head is the local HEAD and the close-out doc commit (lines
  662 and 663); origin's main is
  490f5454dca1f1a83c54819f3ec7f3a40015544c (line 668); the remote's
  tags are exactly v0.1.0, v0.1.1, v0.1.2 and v0.2.0 (line 677); the
  local tags are the same four (line 687).
- The range fcc7310..490f545 holds exactly 11 commits (line 695).
- "0 lines of the range's messages hold a home path" (line 930).
- "privacy: 11 commit(s), 3370 blob(s) scanned, 0 finding(s)" (line
  935).
- ci run 49000764401: event push, the pushed head, conclusion success;
  jobs "check: completed success" (lines 942 to 959).
- msrv run 49000764377: event push, the pushed head, conclusion success;
  jobs "msrv: completed success" (lines 961 to 978).
- "FINDING lines: 0", "checks and controls not as expected: 0", "post
  log checks all as expected: yes", "script exit status: 0" (lines 996,
  997, 999 and 1000); 130 lines as-expected, 21 of them controls.

## Independent check

The answer of a fresh subagent, given ruling D, the driver, both logs,
push-output.txt, dry1's log and the draft of this README, is committed
as `independent-check-1.md`, verbatim. It answered PARTLY, YES, PARTLY.
Its header lists what changed in this README after it answered.
clock-offset.txt was written after the check and was not read by it.
