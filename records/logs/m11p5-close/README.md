# specs/0065 close-out logs

This is the close-out of specs/0065-calc-recalculation.md (Milestone 11
part 5, rulings Y, Z and AA).

- One push of main, 8bd8b75..38bc04a: 46 commits, no tag, no force.
- It was made on planning's word for the logged pre (ruling AA) and on
  the maintainer's authorisation, typed in the implementing session
  ("push").
- After the push, gh read the ci and msrv runs of the pushed head with
  --json, and the post scan ran.

Rulings X to Z are in specs/0065 at a0ce3c8. Ruling AA came by
planning's message, and planning writes it into specs/0065 after this
record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode, before the push | bc8dd8590a5f7c71acc3ee7b6f3439bbaa30fcc2b36964f1fac764cf496c1099 |
| post.log | the post mode, after the push and both runs | 0fad882ac21c1bac3577afe1ed979f8de68927a0985bfc0e82ceb1fc3d4d9690 |
| close.sh | the script that wrote dry1-pre.log, pre.log and post.log, as run, 1101 lines by wc -l | 14102e23dc7b90dc90f61682d024ee2ce8279e3dda14270c7571b56e88d8122a |
| dry1-pre.log | the one pre dry run | 37fcc5f9b920380995617940b8a2c97b0b7bbccaf6cf46e63260da1a7bd800f2 |
| push-output.txt | the push command's stdout and stderr, through tee to a file | c453e6c886f18209fc93dfe03c630974406a3db0ac0546fd5fc8152ca51f4d5b |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

The first five files are committed as they were written, and none has
been edited. Each log prints its script's sha256 and the script in
full.

## The script

close.sh is specs/0064's close script
(`records/logs/m11p4-close/close.sh`, sha256 91cc0533).

**Constants changed:**

- the base 8bd8b75;
- the phase directory;
- the range of 46 commits;
- the doc commit a0ce3c8 (DOC_FULL), its subject, and its two files'
  hashes (ROADMAP.md and specs/0065);
- the two test counts: CALC_TESTS 160 becomes 226; TOOL_TESTS 72
  becomes 111. LEXER_TESTS 27, REPAIR_TESTS 31 and SURVEY_TESTS 31 are
  unchanged.

**The close-out is two commits, so these changed (ruling Z 1 and Z 2):**

- HEAD, and in post the pushed head, is checked to be the code commit
  by its subject (SUBJ_CODE). specs/0064's script checked for the doc
  commit's subject.
- Two new pre checks: HEAD's parent is the doc commit a0ce3c8 with its
  subject, and the code commit holds exactly its three calc-survey files
  (CODE_FILES).
- The files and hashes check (gn_check) reads the doc commit a0ce3c8,
  not HEAD.

**Added (ruling Y 7):** the two harness passes of P4b's driver.

- The first pass, with checks on its exit, its stderr, its allowed lines,
  the workbook count, the outputs and manifest lines, and the workbooks'
  classes.
- The generator check: it writes the three controls as the committed
  bytes.
- LibreOffice by the pinned image: the image's id and digest are checked,
  each container runs with --network=none, and the run count is checked.
- The second pass, with checks on its stderr, its allowed lines and the
  runs read, and then the split of each new difference.
- Control 3's values, and the open check through scripts/lo-check.sh
  (which also runs its containers with --network=none, its line 61).
- harness.txt, lo.txt and control 3's values are each compared byte for
  byte with records/logs/m11p5-p4b by record_cmp. That check first
  confirms the record's sha256 at HEAD.
- The second pass's one known finding line (91d2bdffa46a run a, closed by
  ruling V 7) is checked to be exactly the record's line. It is not
  counted as a FINDING again (ruling AA 3).
- The tools podman, timeout, uniq and diff are added to the pre mode's
  tool guard.

**The head comment and the log title** are rewritten to name rulings Y
and Z (ruling Y 6). The comment's line on the rule that no README,
CHANGELOG or docs text changes was specs/0064 ruling R 1's corrected
line, and it now cites specs/0065 ruling Z 3.

**Where the script reads ruling Z 4 differently.** Z 4 says a line that
differs is a finding. record_cmp prints each line that differs but
counts one FINDING per file, not one per line (close.sh line 945). Any
difference still makes the run not clean, so the gate is the same. The
independent check flags this for planning.

**A fault in the script, kept as run.** Line 535 writes the note
"root: <phase> stands for <home>/.cache/emend-build/m11p4-close". The
phase directory of this close-out is m11p5-close, which is what
PHASE (line 102) holds and what every path substitution uses. So line 5
of each of the three logs names the wrong directory. No check reads that
note, and no check changes.

## The results

- **dry1-pre.log:** 335 as expected, 0 not, 0 FINDING lines, exit
  status 0. The whole log holds 0 home paths under each of the three
  readings.
- **pre.log:** 335 as expected, 0 not, 0 FINDING lines, exit status 0,
  and 0; 0; 0 home paths in the whole log.
  - It differs from dry1-pre.log only in these:
    - the run's times, invocation and directory name;
    - the free space;
    - the control repository's commit id;
    - build and test timings;
    - the order of cargo's "Compiling" lines and of the test lines;
    - the target's size before removal.
  - The sorted test lines are equal, and so are the test-result lines
    with their "finished in" times taken out.
  - Privacy over the range: 46 commits, 3760 blobs, 0 findings.
    Identity: 46 commits compared, 0 differ.
  - The gate printed PASS for each of its nine steps.
  - Tests on host and on i686-unknown-linux-musl: lexer 27, repair 31,
    emend-calc 226, calc-survey 111, ref-survey 31.
  - The comparison is byte for byte the record's, and the core's budget
    is 456360.
  - LibreOffice runs: 59, not clean 0 (60 with control 3's). The open
    check: ok 32, fail 0, error 0.
  - harness.txt, lo.txt and control 3's values are each byte for byte
    records/logs/m11p5-p4b's, and the second pass's finding lines are
    exactly the record's one.
- **push-output.txt:** the pre-push hook's privacy scan (46 commits,
  3760 blobs, 0 findings, PASS privacy), then "8bd8b75..38bc04a" to
  main.
- **post.log:** 285 as expected, 0 not, 0 FINDING lines, exit status 0,
  and 0; 0; 0 home paths in the whole log.
  - origin's main is 38bc04a. The remote's tags are unchanged: v0.1.0,
    v0.1.1, v0.1.2 and v0.2.0.
  - ci run 49341583718 and msrv run 49341584042 of the pushed head each
    completed with success. The saved API responses stay under the run
    directory and are not committed.
  - In the three samples printed in post.log, GitHub's clock is 54.6 to
    55.2 s ahead of the local clock. The Date header has one-second
    resolution, so this is the spread of the samples, not a bound.
  - post.log line 2297, and line 2313 of both dry1-pre.log and pre.log,
    begin "FINDING". Each is a line of a commit message the log quotes,
    not a FINDING line of the run.

## The independent check

A fresh agent was given only these:

- specs/0065 at a0ce3c8, and ruling AA as its message gives it;
- the diff 8bd8b75..38bc04a;
- close.sh and the previous close.sh;
- the three logs and push-output.txt;
- this file as a draft.

It answered the three questions of CLAUDE.md. Its answer is
independent-check-1.md, verbatim.

Its points on the script's differences and on the FINDING lines quoted
in the pre logs were corrected in this file before the commit.
Its other points are noted here:

- The maintainer's typed "push" is in no log. It was given in the
  implementing session only.
- push-output.txt has no time of its own. pre.log ended at
  2026-12-14T04:24:40Z, before the push. The check confirms that order
  from the ci job's start time.
- The open check's containers run through scripts/lo-check.sh, which was
  not among its inputs. They are covered above.
- `read_back_agrees` compares two numbers with ==, so 0.0 and -0.0 agree.
  This changes no count.
- The diff it was given covers the whole range, so it could not show
  38bc04a's own changes apart from the rest. pre.log shows the code
  commit's three files.
