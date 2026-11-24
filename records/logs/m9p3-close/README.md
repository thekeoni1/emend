# M9 part 3 close-out logs

specs/0053-release-0-1-2.md, "Close-out": the lightweight tag v0.1.2 on
8bc601f and one push of main and the tag, on planning's word and the
maintainer's authorisation typed in the implementing session ("push
main and v0.1.2"); the ci and msrv runs of the pushed head read by gh
with --json; the post scan, with the whole-history scan at the tag.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the pre mode, before the tag and the push | 35ff13a1cc276f0a6f90ed65906bc942b61f44828870f7be09cd8c4366dc5190 |
| push.txt | the push's own output (its pre-push hook and git's lines) | 79b35f7a9748f282af498017c7bf459b8555c45f23782773766e5726572e98eb |
| post.log | the post mode, after the push and both runs | d6aeaf456d0a74ae799c66c35ed425118e940ad69e01cdd4e021e7c1d71c670c |
| close.sh | the script that wrote both logs | ee82ba1695c030ae1a7d0cc45c86dd42fe37abdc4ad6a0829c4795ce8ddd98b4 |

Both logs print the script they ran, in full, with its sha256
ee82ba1695c030ae1a7d0cc45c86dd42fe37abdc4ad6a0829c4795ce8ddd98b4. The
script is built from part 2's close script
(records/logs/m9p2-close/close.sh). The changes: the range and its
commit list; the release checks (the CHANGELOG heading dated with the
commit's UTC date, the 0.1.1 entry onward unchanged, the manifest and
lock versions); the tag checks; and the whole-history scan at the tag
in the post mode.

## The pre mode (pre.log)

Run once, 2026-11-24T02:36:51Z to 02:38:25Z, on HEAD 8bc601f. "the
range holds 7 commits: ce847c5 bcc4d25 7622089 7bade30 ba39a74 3c3de77
and HEAD"; "privacy: 7 commit(s), 3161 blob(s) scanned, 0 finding(s)";
origin's main 7cf1b10bce628297cc1ae8a51827e06a22df5bc8, its tags v0.1.0
and v0.1.1; no local tag v0.1.2. "checks and controls not as expected:
0", "FINDING lines: 0", "pre log checks all as expected: yes".

## The tag and the push (push.txt)

`git tag v0.1.2` on 8bc601f0e7baae8a724d662fe8379999ea9696bb (in the
session, `git cat-file -t v0.1.2` printed "commit"; post.log checks the
same). Then one `git push origin main v0.1.2`, its output saved to
push.txt. The pre-push hook scanned the main range ("privacy: 7
commit(s), 3161 blob(s) scanned, 0 finding(s)") and the whole history at
the tag ("privacy: 966 commit(s), 4731 blob(s) scanned, 0 finding(s)"),
each "PASS privacy"; the push printed "7cf1b10..8bc601f  main -> main"
and "* [new tag]         v0.1.2 -> v0.1.2".

## The post mode (post.log)

Run once, 2026-11-24T20:12:40Z to 20:19:50Z, after both runs had
completed:

- origin's main and origin's refs/tags/v0.1.2 are
  8bc601f0e7baae8a724d662fe8379999ea9696bb; the remote's tags are
  exactly v0.1.0, v0.1.1 and v0.1.2. The local tag names the same
  commit, and its object is a commit (a lightweight tag).
- The CHANGELOG's first entry is "## 0.1.2 (2026-11-24)"; the manifest
  and the lock file's emend entry read 0.1.2.
- The range 7cf1b10..8bc601f: "privacy: 7 commit(s), 3161 blob(s)
  scanned, 0 finding(s)".
- The whole-history scan at v0.1.2: commits 966, blobs 4731, findings
  0, beside the last whole-history run (records/logs/m8p3-close/push.log
  line 2335, at v0.1.1): commits 934, blobs 4645, findings 0.
- ci run 45477962692: conclusion success; jobs "check: completed
  success".
- msrv run 45477962649: conclusion success; jobs "msrv: completed
  success".
- "checks and controls not as expected: 0", "FINDING lines: 0", "post
  log checks all as expected: yes", "script exit status: 0".

This record commit is local and goes with the next push. 0.1.2 is not
published by this phase.
