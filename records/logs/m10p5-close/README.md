# M10 part 5 close-out logs

specs/0058-excel-check-and-release-0-2-0.md, rulings N and O: one push
of main and the lightweight tag v0.2.0 (no force), e4b213b..fcc7310, 28
commits, on planning's word (ruling O) and the maintainer's
authorisation typed in the implementing session; the ci and msrv runs of
the pushed head read by gh with --json; the post scan. Ruling O came by
planning's message to the implementing session and is not a file of
this record. crates.io publication is the maintainer's and is not part
of this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | 37eb6a6b9245646dd994bd92ba920935f6d4a404831e14b6a13903db4222e38a |
| post.log | the post mode, after the push and both runs | 1fda83b6d891cfb970db8b350a62e968bb71c08e9e9f9b6835c6d18449add64f |
| close.sh | the script that wrote both logs, as run | b61fd8a3735a710c23935762b2feca10e84fccf0864e73585f07953e35e2c388 |
| push-output.txt | the push command's stdout and stderr, written to a file by the command | 4500ccc1305f0676aa39046d1350c28b2e493b4d46ae4e3e9119edc97d1bf5a0 |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

The first four files are committed as they were written; none is
edited. Both logs print the script they ran, in full, with its sha256.
close.sh is built from Milestone 10 part 4's close script
(records/logs/m10p4-close/close.sh) with a head and a tail for this
release: the base e4b213b and the 28-commit list, the 0.2.0 manifest and
heading checks, P4's text checks and ruling N's, the packaging dry run,
the whole-history scan at v0.2.0, and in the post mode the tag checks.

## The two drivers and the dry run (not committed)

- dry1's driver, sha256
  9329d5c96bf48493aaa64458e95df68a41fa6c6939c064eb29b48e223d8bd203, ran
  once as dry1 on fcc7310, 2026-12-12T00:30:07Z to 00:46:26Z. Its log
  (sha256 388f04e4cbc8c1278ad1125389ac3ab9daf66e41bdb6f7f2282716e887f4133f,
  1884 lines) has 267 lines as-expected and one "no", at its line 1871:
  the NUL-warning scan found the warning's text in the extracted archive
  of the repository, whose records quote it. Script exit status 1.
- The logged driver, close.sh here (b61fd8a3...), differs from dry1's at
  lines 424 and 425 alone: the scan gains `--exclude-dir=arch`, and the
  displayed command gains the note "(the extracted archive holds the
  repository's records, which quote it)". Planning accepted the change
  (ruling O 1). It wrote both pre.log and post.log.

Neither the dry1 driver nor its log is a file of this record.

## The pre mode (pre.log)

Run once, 2026-12-12T00:47:40Z to 01:04:00Z (lines 2 and 1871), on HEAD
fcc7310:

- "identity: 28 commits compared, 0 differ" (line 1636).
- "privacy: 28 commit(s), 3375 blob(s) scanned, 0 finding(s)" (line
  1648); the whole-history scan "privacy: 1077 commit(s), 5103 blob(s)
  scanned, 0 finding(s)" (line 1655).
- Free space 230986313728 bytes (215 GiB) before building (line 1668).
- The gate printed PASS for each of its nine steps (line 1682).
- The packaging dry run: "the packaged file count: 87" (line 1813).
- The repository is PUBLIC (line 1823).
- "FINDING lines: 0", "checks and controls not as expected: 0", "pre log
  checks all as expected: yes", "script exit status: 0" (lines 1869,
  1870, 1872 and 1878); 268 lines as-expected, 41 of them controls.

## The push

After the pre run the session reported to the maintainer what would be
pushed: 28 commits on main (e4b213b..fcc7310) and the lightweight tag
v0.2.0 on fcc7310, to the public repository, both privacy scans at 0
findings. The maintainer first typed "push main and origin"; the session
asked whether the tag was meant, as those words did not name it. The
maintainer then typed "push main and tag". The session rechecked HEAD
fcc7310, a clean tree, no local v0.2.0 and origin's main e4b213b, ran
`git tag v0.2.0 fcc7310`, then `git push origin main v0.2.0` once with
stdout and stderr to push-output.txt. The command exited 0.
push-output.txt holds no path. It reads, in full:

    pre-push: scripts/privacy.sh --range e4b213b9b1ee3157df625940a906d212c3a3f20d..fcc731049df46c89a9ac2e4334943e4c80559bad (refs/heads/main)
    privacy: 28 commit(s), 3375 blob(s) scanned, 0 finding(s)
    PASS privacy
    pre-push: scripts/privacy.sh --range fcc731049df46c89a9ac2e4334943e4c80559bad (refs/tags/v0.2.0)
    privacy: 1077 commit(s), 5103 blob(s) scanned, 0 finding(s)
    PASS privacy
    To https://github.com/thekeoni1/emend.git
       e4b213b..fcc7310  main -> main
     * [new tag]         v0.2.0 -> v0.2.0

"No force" rests on the command as run and on the output's fast-forward
line "e4b213b..fcc7310".

## The post mode (post.log)

Run once, 2026-12-12T02:45:37Z to 02:53:48Z (lines 2 and 1541), after
gh listed both runs of the head as completed. GitHub gives the runs'
jobs as completed at 02:26:00Z (msrv) and 02:26:07Z (ci).

- The pushed head is the local HEAD (line 872); origin's main is
  fcc731049df46c89a9ac2e4334943e4c80559bad (line 878); the remote's tags
  are exactly v0.1.0, v0.1.1, v0.1.2 and v0.2.0 (line 887); origin's
  v0.2.0 is the pushed head (line 893); the local tag is lightweight, its
  object a commit (lines 896 and 899).
- The range e4b213b..fcc7310 holds exactly 28 commits (line 905);
  "privacy: 28 commit(s), 3375 blob(s) scanned, 0 finding(s)" (line
  1467).
- The whole history at v0.2.0: "privacy: 1077 commit(s), 5103 blob(s)
  scanned, 0 finding(s)" (line 1474), beside 966 and 4731 at v0.1.2
  (line 1478).
- ci run 48918946153: event push, the pushed head, conclusion success;
  jobs "check: completed success" (lines 1494 to 1502).
- msrv run 48918946141: event push, the pushed head, conclusion success;
  jobs "msrv: completed success" (lines 1513 to 1521).
- No output file of the run holds bash's NUL warning (line 1535).
- "FINDING lines: 0", "checks and controls not as expected: 0", "post
  log checks all as expected: yes", "script exit status: 0" (lines 1539
  to 1543); 214 lines as-expected, 27 of them controls.

## Independent check

The answer of a fresh subagent, given before the push the brief and
rulings N and O, the texts diff, both drivers, pre.log and the draft
report to planning, is committed as `independent-check-1.md`, verbatim.
It answered YES (with a note that the driver diff also changes the
displayed text), YES, and PARTLY: the dry1 log's hash and counts were in
no primary it was given. The session read them from the dry1 log itself
(sha256 388f04e4..., 267 as-expected, one "no"); that log is not a file
of this record. post.log, push-output.txt and this README were written
after the check and were not read by it.
