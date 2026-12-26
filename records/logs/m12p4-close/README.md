# specs/0071 close-out logs

This is the close-out of `specs/0071-excel-check-and-release-0-4-0.md`
(Milestone 12 part 4, release 0.4.0; planning's rulings AA and AB, and
planning's push word of 2026-12-26).

- One push, `git push origin main v0.4.0`: main 6f23cdd..c819ec8, 86
  commits, and the lightweight tag `v0.4.0` on c819ec8. No force.
- It was made on planning's word (a file outside the tree, sha256
  404d181c038eaa1318c72023504c966b6d4917a2f44f91f3093ef492006e95ca,
  named by message; planning writes it into the spec after the push)
  and on the maintainer's authorisation typed in the implementing
  session: "I authorise pushing main and the tag v0.4.0 at c819ec8".
  The authorisation is in that session's transcript, not in a file of
  this record.
- Immediately before the tag one command read the word's four
  conditions: HEAD c819ec8, the tree clean, origin's main 6f23cdd, the
  UTC date 2026-12-26. It also read the branch main and no `v0.4.0` on
  origin. push-output.txt holds its one result line, "four conditions
  hold", not each reading. The test, as the command had it, with T the
  full hash of c819ec8:

      [ "$(git rev-parse HEAD)" = $T ] &&
      [ "$(git symbolic-ref --short HEAD)" = main ] &&
      [ -z "$(git status --porcelain)" ] &&
      [ "$(git ls-remote origin refs/heads/main | cut -f1)" = 6f23cdd5033b986a6c17baca896d732e1b6a1f19 ] &&
      [ -z "$(git ls-remote origin refs/tags/v0.4.0)" ] &&
      [ "$(date -u +%F)" = 2026-12-26 ]

  (line breaks added here), then `git tag v0.4.0 $T && git push origin
  main v0.4.0`.
- The post mode ran once, after both workflow runs had completed: `msrv`,
  the later, at 2026-12-26T04:57:43Z by GitHub's clock; the post mode
  started at 04:57:21Z by the local clock, about 42 seconds behind it.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the pre mode at c819ec8, before the push | 7c7ea98fddd4716144d609f6f939ba6f639f14e4f7bdcdef5d6d322ae0d236de |
| post.log | the post mode, after the push and both workflow runs | 11ea5073969cd4aafd10738be6403026c319ccd38e35f0a8cdb204b8a5327101 |
| close.sh | the script that wrote pre.log and post.log, as run, 919 lines | b0b494de6a6b35383cbaad6916bb0c35f143d7661409e4250b13a7e75d5917a1 |
| dry1-pre.log | the one trial of the pre mode, at 89020b5 (ruling AA 3) | 36171632a6d3d4d82cc2da8f714052fd8261e60340017006ecc68404c8f5bf78 |
| close-dry1.sh | the script that wrote dry1-pre.log, 906 lines | 12947431f90052d706685ed2fe33ffb10bba0c7e83db0da3da7861cb7ed6d5ea |
| push-output.txt | the output of the command that read the conditions, tagged and pushed | 10e1fa312edf2fe5ed8d13373a9781ed3d9463e9ad6cd93290f315805d9dfd47 |
| independent-check-1.md | the independent check of the pre run, verbatim | ce86b88043b4f2bd5cc586f1938a35bb828b5d37b55aa4e8bc2fe60def081d24 |
| independent-check-2.md | the independent check of the push, the post run and this record, verbatim | named in the commit message |

The files are as they were written. The runs' raw output files are not
here: pre/pkg-3 and pre/lane-packaging hold a home path, and the logs
hold the outputs the checks read.

## The runs

| Run | Commit | Started | Ended | as expected | not | FINDING | exit |
|---|---|---|---|---|---|---|---|
| trial | 89020b5 | 2026-12-25T00:48:48Z | 2026-12-25T01:01:45Z | 482 | 1 | 0 | 1 |
| pre | c819ec8 | 2026-12-26T02:33:12Z | 2026-12-26T02:46:10Z | 491 | 0 | 0 | 0 |
| post | c819ec8 | 2026-12-26T04:57:21Z | 2026-12-26T05:10:20Z | 465 | 0 | 0 | 0 |

The trial's one check not as expected is the date check, which ruling
AA 3 allows before the day. After the trial the script changed as its
head says (ruling AB 3): the range gained ruling AB's doc commit, with
that commit's own checks.

## What the logs show

- pre.log: the range is exactly 86 commits; the gate's nine steps PASS;
  P4's text check has 0 figure findings; packaging commands 1 to 3 exit
  0, with 92 files of `emend` and 49 of `emend-calc`; the changelog's
  date is the run's UTC date; the whole history at HEAD is 1457
  commits, 6554 blobs, 0 findings.
- push-output.txt: started 2026-12-26T04:41:16Z, ended
  2026-12-26T04:54:01Z; the pre-push hook's scans, the range (86
  commits, 4111 blobs, 0 findings) and the tag's whole history (1457
  commits, 6554 blobs, 0 findings); then main and the new tag.
- post.log: origin's main and `refs/tags/v0.4.0` are c819ec8; the tag is
  lightweight; the whole history at `v0.4.0` is 1457 commits, 6554
  blobs, 0 findings; `ci` run 51899499438 and `msrv` run 51899499382,
  each event push on the pushed head, completed with success, every job
  success.
- The run times and push times are the local clock's. post.log's three
  samples read GitHub's Date header 42.2 to 42.9 seconds after it. With
  that offset the tag and the push still fall on 2026-12-26 UTC.

No command named either crate to the registry (ruling AA 7).

The weak points of the script's checks are listed in
independent-check-1.md. Planning's word takes up point a (the packaged
README is not read from the crate file) in P5.

## Response to the second check

Two additions to this file after the check, each a point it raised: the
text of the test of the four conditions, and the clocks' offset at the
post mode's start. Nothing else changed.
