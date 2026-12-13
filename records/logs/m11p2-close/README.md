# specs/0062 close-out logs

specs/0062-calc-values-and-operators.md, close-out (Milestone 11 part
2): one push of main, 0228977..3c6dc15, 17 commits, no tag, no force,
on planning's word (ruling R, given by message after dry2, for a logged
pre that ends as dry2 did) and the maintainer's authorisation typed in
the implementing session ("push"); the ci and msrv runs of the pushed
head read by gh with --json; the post scan. Ruling P is in specs/0062
at 2a4cbf5 ("Planning ruling P"); rulings Q and R came by planning's
message to the implementing session and are not files of this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | a2d0550c2210cf4ba0962ae3c34a179a40bcda987a47605e5ae95b761db11250 |
| post.log | the post mode, after the push and both runs | b13c33c372210493dc9e0ad6c86374c5fae442ad5292e41cf31ae8679f124eb6 |
| close.sh | the script that wrote dry2-pre.log, pre.log and post.log, as run, 744 lines by wc -l | 07baae779b66e371e8de56e5db33b046ede3802857b02daf29450a2c77c95c3a |
| close-dry1.sh | the script that wrote dry1-pre.log, 716 lines by wc -l | 88d470f2118a94cdc115da86bff4c50366269562d988acb7bba829a70b377084 |
| dry1-pre.log | the first pre dry run, over 16 commits | 4f01539ab1bddc7d2d1caf6a4b1943a89201c4b74d493068acde4f68a8539d6c |
| dry2-pre.log | the second pre dry run, over 17 commits | 84c8184d5aa98e22ad4ffaf484579caca2dc3362b748afbbca6fd066f5ba4ea3 |
| push-output.txt | the push command's stdout and stderr, written to a file by tee | 6b07ddaf4c8c6ed7308b8a6f78616f43c07cd4e93e616f890a3f7b416dfc8a95 |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

The first seven files are committed as they were written; none is
edited. The independent check's finding 3 (e) was corrected in this file
before the commit; its answer is kept as it was given. Each log prints its script's sha256 and the script in full.

close-dry1.sh is specs/0061's close script
(`records/logs/m11p1-close/close.sh`, 39c8108c...) with this range's
constants (the base 0228977, the 16-commit list, the doc commit's
subject and its two files' sha256, the text commit's subject, files and
record, the phase directory), its header comment and log title naming
specs/0062 ruling P, and a new check of the text commit (ruling P 2,
`text_check`). Its HEAD and pushed-head checks name the text commit,
and its GN check reads HEAD^, the doc commit. close.sh is close-dry1.sh changed for the size-paragraph
commit alone (ruling Q): its subject, the 17-commit list, the order of
the three close-out commits, and a new check of that commit
(`size_check`). The clock-offset step of the post mode is kept
unchanged (specs/0059 ruling E).

## Why two dry runs

dry1 ran over 16 commits, ending at the text commit a4e0d7f: 173 as
expected, 0 not, 0 FINDING lines, exit status 0. Planning read it and
found that its brief (ruling P 2) had missed one sentence:
docs/measurements.md, "Size", said every cost in the table is one run's
[21], untrue once the `refs` row cites [22]. Ruling Q asked for one more
commit, 3c6dc15, docs/measurements.md alone, and a second dry run with
the script changed for it alone. dry2 ran over 17 commits: 188 as
expected, 0 not, 0 FINDING lines, exit status 0.

## The results

- pre.log: 188 as expected, 0 not, 0 FINDING lines, exit status 0; the
  range is exactly 73c9552 6cb7230 de52e66 9c084c6 9cda41d ca350c8
  ca8e1a1 599d5e4 5d0161d 64a76ff 657d88a af2a4af 36c091b 4bd81d9
  2a4cbf5 a4e0d7f 3c6dc15; the doc commit by rule GN, the text commit
  and the size-paragraph commit as checked; the gate's nine steps PASS;
  privacy over the range 17 commits, 3474 blobs, 0 findings.
- push-output.txt: the pre-push hook's privacy scan (17 commits, 0
  findings, PASS privacy) and "0228977..3c6dc15" to main.
- post.log: 160 as expected, 0 not, 0 FINDING lines, exit status 0; the
  remote's main is 3c6dc15 and its tags are unchanged; ci run
  49053520799 and msrv run 49053520786 of the pushed head, each
  completed with success. The saved API responses stay under the run
  directory and are not committed; the printed samples in post.log give
  GitHub's clock 49.7 to 50.4 s ahead of the local clock (the Date
  header has one-second resolution, so this is the samples' spread, not
  a bound).
