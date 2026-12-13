# specs/0064 close-out logs

This is the close-out of specs/0064-calc-functions-second-set.md
(Milestone 11 part 4, rulings P and Q).

- One push of main, 30b779d..8bd8b75: 23 commits, no tag, no force.
- It was made on planning's word for the logged pre (ruling Q) and on
  the maintainer's authorisation, typed in the implementing session
  ("push").
- After the push, gh read the ci and msrv runs of the pushed head with
  --json, and the post scan ran.

Rulings P and O are in specs/0064 at 8bd8b75. Ruling Q came by
planning's message, and planning writes it into specs/0064 after this
record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | 02eef90d0b115a80bc5708d017ed6f6c1f983637cf83f94d8a754f6aeeb0f9ed |
| post.log | the post mode, after the push and both runs | 0f3ae5063a4e32c0b8a78a1722d0f00ea6a94650aa99634925759033c6996869 |
| close.sh | the script that wrote dry1-pre.log, pre.log and post.log, as run, 834 lines by wc -l | 91cc0533d7775539fee95c0851c0074fbcd72639e63f7d9c7ccb90e02a4722bb |
| dry1-pre.log | the one pre dry run | 97b1d822fc4ec63e8308a732f3af9c947de81845bd4969c931d5344c6ed5a584 |
| push-output.txt | the push command's stdout and stderr, redirected to a file | de706cb4ac695fc68a34de1fff2078be9eb64cacf8fd15fba9cd8bb8cdc9c08c |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

The first five files are committed as they were written, and none has
been edited. The independent check's points 3 E1 and E2 were
corrected in this file before the commit, and its points 1 D1 and D2
are noted below; its answer is kept as it was given. Each log prints its script's sha256 and the script in full.

## The script

close.sh is specs/0063's close script
(`records/logs/m11p3-close/close.sh`, sha256 b92f2320).

**Constants changed (ruling P 3):**

- the base 30b779d;
- the phase directory;
- the doc commit's subject;
- the range of 23 commits;
- the doc commit's three files and their hashes (ruling P 1);
- the comparison's record, `records/logs/m11p4-p3/compare.txt`;
- three test counts: REFS_TESTS 58 is renamed LEXER_TESTS 27 (58 - 31,
  since W 6's skip takes the repair tests out of the lexer's set);
  CALC_TESTS 112 becomes 160; TOOL_TESTS 63 becomes 72. REPAIR_TESTS 31
  and SURVEY_TESTS 31 are unchanged.

**specs/0063 ruling W 6 applied:**

- **The whole log is read for home paths.** After the log's last line
  is written, the script reads the whole log, its last lines included.
  It looks for the home directory followed by /, and for each of the
  two home-path patterns. A count that is not 0 makes the exit status
  1, and the log's last line gives the three counts. The earlier read
  of the log so far stays.
- **The head comment names the log as well as the messages.**
- **The repair tests run once.** The lexer's set skips refs::repair::.
  Two checks say the lexer's set ran no repair test and the repair set
  ran its 31.

No message of the range quotes a home path. So the message check now
expects 0 lines under both patterns, and specs/0063 ruling U 1's
per-commit checks of one quoted line are dropped (ruling Q 3). The
quoted line stays as a control's fixture.

The independent check found two faults in the script's head comment,
which is kept as run. Line 16 cites "specs/0063 ruling P 2" for the
rule that no README, CHANGELOG or docs text changes, but that rule is
specs/0064 ruling P 2. The same line is 112 characters long, where its
neighbours are 80 or less. Neither changes a check.

## The results

- **dry1-pre.log:** 215 as expected, 0 not, 0 FINDING lines, exit status
  0. The whole log holds 0 home paths under each of the three readings.
- **pre.log:** 215 as expected, 0 not, 0 FINDING lines, exit status 0,
  and 0; 0; 0 home paths in the whole log.
  - It differs from dry1-pre.log only in these:
    - the run's times, invocation and directory name;
    - the free space;
    - the control repository's commit id;
    - build and test timings;
    - the order of cargo's "Compiling" lines and of the test lines;
    - the target's size before removal.
  - The sorted test lines are equal except for their "finished in"
    times.
  - Privacy over the range: 23 commits, 3614 blobs, 0 findings.
  - The comparison is byte for byte the record's, and the core's budget
    is 456360.
- **push-output.txt:** the pre-push hook's privacy scan (23 commits, 3614
  blobs, 0 findings, PASS privacy), then "30b779d..8bd8b75" to main.
- **post.log:** 193 as expected, 0 not, 0 FINDING lines, exit status 0,
  and 0; 0; 0 home paths in the whole log.
  - origin's main is 8bd8b75. The remote's tags are unchanged: v0.1.0,
    v0.1.1, v0.1.2 and v0.2.0.
  - ci run 49148057283 and msrv run 49148057220 of the pushed head each
    completed with success. The saved API responses stay under the run
    directory and are not committed.
  - In the three samples printed in post.log, GitHub's clock is 51.7 to
    52.3 s ahead of the local clock. The Date header has one-second
    resolution, so this is the spread of the samples, not a bound.

## The independent check

A fresh agent was given only these:

- specs/0064 at 8bd8b75, and ruling Q as its message gives it;
- the doc commit's diff;
- close.sh and the previous close.sh;
- the three logs and push-output.txt;
- this file as a draft.

It answered the three questions of CLAUDE.md. Its answer is
independent-check-1.md, verbatim.
