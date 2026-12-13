# specs/0063 close-out logs

specs/0063-calc-functions-first-set.md, close-out (Milestone 11 part
3, ruling T): one push of main, 3c6dc15..30b779d, 23 commits, no tag,
no force. It was made on planning's word for the logged pre and the
maintainer's authorisation typed in the implementing session ("push
main"). After the push, gh read the ci and msrv runs of the pushed head
with --json, and the post scan ran. Ruling T is in specs/0063 at 30b779d
("Planning ruling T"). Ruling U came to the implementing session by
planning's message and is not a file of this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | 7b9ceb3cd54483cbf1523712c64c04ffe9a6b02aeef1f5939b9f5ff16326fc23 |
| post.log | the post mode, after the push and both runs | e0935e5ff80e6cc15f6d6eeac9ab0b89ee8a755d0f84dbf317578eb1498a9416 |
| close.sh | the script that wrote dry2-pre.log, pre.log and post.log, as run, 826 lines by wc -l | b92f2320074405e5b1046b767668dac2f6517c29461e6768396a8edeef57d8a7 |
| close-dry1.sh | the script that wrote dry1-pre.log, 789 lines by wc -l | e06135ae4f24276e62d728dade9689674c4a4a4fda9cbc40c2ffd9b6cd2c54ab |
| dry1-pre.log | the first pre dry run | 4a1722ef715896422cf30dc57e01e2078cab79fe6ad2fe84cc39bde211335321 |
| dry2-pre.log | the second pre dry run, after ruling U | 8e849d8bb555fe909e888a46378fce457dfef69c925f85667d07dd3d088ffbc5 |
| push-output.txt | the push command's stdout and stderr, written to a file by tee | 6f2001936cac7f759224476f70d559236ef98d4396e4055c8ef087209a571134 |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

The first seven files are committed as they were written, and none has
been edited. The independent check's points 3 (m), (n) and (o) were
corrected in this file before the commit; its answer is kept as it was
given. Each log prints its script's sha256 and the script in full.

close-dry1.sh is specs/0062's close script
(`records/logs/m11p2-close/close.sh`) changed as ruling T 3 says: its
constants and range texts, with the clock-offset step kept. It adds the
message check and the subshell of ruling P 1 and 2. After the gate it
adds three steps: the tests on both targets, the comparison against
records/logs/m11p3-p4/compare.txt byte for byte, and the core's budget,
and a summary line counting the checks and controls as expected. There is no text commit (ruling T 1). close.sh is close-dry1.sh changed
for ruling U alone. The message check now uses two home-path patterns:
the first must find exactly one line, the quoted line of 20a1a94, and
the second (a real path) must find none. A new check of the log so far
runs under the same two patterns, at the end of each mode.

## Why two dry runs

dry1: 205 as expected, 1 not, 0 FINDING lines, exit status 1. The one
not as expected was "0 lines of the range's messages hold a home path":
the pattern matches the literal `/home/` that 20a1a94's message quotes
from its P1 independent check (the check at dry1-pre.log 1917-1920;
the quoted line at 1092). This is not a
real path. Ruling U named that line as an exception and added the
second pattern, which looks for a real path. dry2: 213 as expected, 0
not, 0 FINDING lines, exit status 0.

The four `/home/` lines in the logs (one in each) are that quoted line,
echoed when the script prints 20a1a94's message. No log holds a real
home path.

## The results

- pre.log: 213 as expected, 0 not, 0 FINDING lines, exit status 0.
  Besides the run's times, directory name and free space, the control
  repository's commit id, build and test timings, the order of cargo's
  "Compiling" lines and the target's size before removal, it differs
  from dry2-pre.log only in the order of the test lines. The sorted test
  lines are equal except for their "finished in" times. Privacy over
  the range: 23 commits, 3571 blobs, 0 findings.
- push-output.txt: the pre-push hook's privacy scan (23 commits, 3571
  blobs, 0 findings, PASS privacy) and "3c6dc15..30b779d  main -> main".
- post.log: 195 as expected, 0 not, 0 FINDING lines, exit status 0.
  ci run 49112136422 and msrv run 49112136337 of the pushed head
  30b779d each completed with success. The saved API responses stay
  under the run directory and are not committed. In the three samples
  printed in post.log, GitHub's clock is 50.9 to 51.6 s ahead of the
  local clock. The Date header has one-second resolution, so this is
  the spread of the samples, not a bound.
