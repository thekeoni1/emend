# specs/0060 close-out logs

specs/0060-size-figures-at-one-commit.md, close-out: one push of main,
490f545..3f3f6b6, 7 commits, no tag, no force, on planning's word
(ruling F) and the maintainer's authorisation typed in the implementing
session ("push once planning verifies"); the ci and msrv runs of the
pushed head read by gh with --json; the post scan. Ruling F came by
planning's message to the implementing session and is not a file of
this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | fd73e781978d681e84d392fb256098dd50c09068c13dffb6f0b0c8477a06b929 |
| post.log | the post mode, after the push and both runs | 643863476bcd3de989a4819557c216372aacd92874fe56822d3904f494e1534b |
| close.sh | the script that wrote both logs, as run, 663 lines by wc -l | 9fcae51f2d2f0976d2fca877e44ed5c3db4605126bab82d2f6cbeca4b78b7a73 |
| push-output.txt | the push command's stdout and stderr, written to a file by tee | 4038d6eddf8df1ddb0317cb99a7b93ccf4fd85b499157f497f8f32c0bb4b6f14 |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

The first four files are committed as they were written; none is
edited. Each log prints the script's sha256 at its line 11 and the
script in full. close.sh is specs/0059's close script
(records/logs/0059-close/close.sh) with this range's constants (the base
490f545, the 7-commit list, the close-out doc commit's subject and its
two files' sha256) and one step added to the post mode: the local
clock's offset against the Date header of GitHub's API, three samples,
printed before the workflow runs are read (specs/0059 ruling E). The
saved API responses stay under the run directory and are not committed
(ruling F 2); the printed samples in post.log are the record of the
offset: the printed samples give GitHub's clock 49.0 to 49.6 s ahead of
the local clock (the Date header has one-second resolution, so this is
the samples' spread, not a bound).

## The dry run (not committed)

One pre dry run, dry1, with the same script: 113 as expected, 0 not,
0 FINDING lines, exit status 0; its log's sha256
48f0e39ab547e208f77846a6cd8c649250c5dd73939eaeecba70496554312646.

## The results

- pre.log: 113 as expected, 0 not, 0 FINDING lines, exit status 0; the
  range is exactly f6b9f7e e629446 e2d6b51 bb0d432 3f1d55b 135d8ce
  3f3f6b6; the gate's nine steps PASS; privacy over the range 7 commits,
  3377 blobs, 0 findings.
- push-output.txt: the pre-push hook's privacy scan (7 commits, 0
  findings, PASS privacy) and "490f545..3f3f6b6  main -> main".
- post.log: 120 as expected, 0 not, 0 FINDING lines, exit status 0; the
  remote's main is 3f3f6b6 and its tags are unchanged; ci run
  49013115680 and msrv run 49013115674 of the pushed head, each
  completed with success.
