# specs/0061 close-out logs

specs/0061-calc-survey-and-parser.md, close-out (Milestone 11 part 1):
one push of main, 3f3f6b6..0228977, 8 commits, no tag, no force, on
planning's word (ruling E, given by message after the logged pre) and
the maintainer's authorisation typed in the implementing session ("i
authorize push"); the ci and msrv runs of the pushed head read by gh
with --json; the post scan. Ruling D is in specs/0061 at 0228977
("Planning ruling D"); ruling E came by planning's message to the
implementing session and is not a file of this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | ff9c4e30c342e16a7df24f8843939ee795d6e26ee6e0cefa3e58aec3da89e13d |
| post.log | the post mode, after the push and both runs | 40c6e6188fb77e5e34c630f7f8b53873e90ff2c1fc94196e16044581c4c75d02 |
| close.sh | the script that wrote both logs, as run, 664 lines by wc -l | 39c8108c5ec43b14619423e3d459c77ea96c0061ce7ba173da452e4b32a7fc4a |
| push-output.txt | the push command's stdout and stderr, written to a file by tee | 265013de1bd81453876ab1e08ca70ed1eeffdcebf24453bdbaa08519e781ac8d |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

The first four files are committed as they were written; none is edited.
Each log prints the script's sha256 at its line 11 and the script in
full. close.sh is specs/0060's close script
(records/logs/0060-close/close.sh) with this range's constants (the base
3f3f6b6, the 8-commit list, the close-out doc commit's subject and its
two files' sha256, the phase directory, the tool-guard control's name),
its header comment and log title naming specs/0061 ruling D, and its
citations of ruling E 3 written as specs/0060 ruling E 3 (wording beyond
ruling D 3's "constants and range texts"; planning read the driver as a
diff against 0060's before ruling E). The clock-offset step of the post
mode is kept unchanged (specs/0059 ruling E). The saved API responses
stay under the run directory and are not committed; the printed samples
in post.log are the record of the offset: they give GitHub's clock 49.0
to 49.5 s ahead of the local clock (the Date header has one-second
resolution, so this is the samples' spread, not a bound).

## The dry run (not committed)

One pre dry run, dry1, with the same script: 117 as expected, 0 not,
0 FINDING lines, exit status 0; its log's sha256
4fc83a921b33cd842b8403b6173aaf4092720885b2521b2ff796b8e1cead7a01.

## The results

- pre.log: 117 as expected, 0 not, 0 FINDING lines, exit status 0; the
  range is exactly 6af5463 9d39a10 674f51a ae1ba27 09ad946 8a3020c
  53cafde 0228977; the gate's nine steps PASS; privacy over the range 8
  commits, 3408 blobs, 0 findings.
- push-output.txt: the pre-push hook's privacy scan (8 commits, 0
  findings, PASS privacy) and "3f3f6b6..0228977" to main.
- post.log: 124 as expected, 0 not, 0 FINDING lines, exit status 0; the
  remote's main is 0228977 and its tags are unchanged; ci run
  49025610255 and msrv run 49025610155 of the pushed head, each
  completed with success.
