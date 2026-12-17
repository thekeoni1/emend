# specs/0066 close-out logs

This is the close-out of `specs/0066-excel-check-and-release-0-3-0.md`
(Milestone 11 part 6, release 0.3.0; planning's rulings S, T and U).

- One push, `git push origin main v0.3.0`: main 38bc04a..abe0c19, 65
  commits, and the lightweight tag `v0.3.0` on abe0c19. No force.
- It was made on planning's word (ruling U, by message) and on the
  maintainer's authorisation typed in the implementing session, naming
  the branch and the tag ("push main and v0.3.0"). An earlier message,
  "push", named neither; nothing was done on it.
- Just before the tag (2026-12-17T00:47:14Z) the session read: the UTC
  date 2026-12-17, the tip abe0c19, the tree clean, origin's main
  38bc04a, the four tags of 0.2.0 on both sides (ruling U 3). The tag
  was made and the push started at 2026-12-17T00:47:18Z. That reading
  and the authorisation are in the implementing session's transcript,
  not in a file of this record (as specs/0065 ruling AB 3 found for the
  authorisation); push-output.txt shows origin's main moving from
  38bc04a.
- After the push, gh read the `ci` and `msrv` runs of the pushed head
  with `--json`, and the post mode ran.

Rulings S and T are in the spec at abe0c19. Ruling U came by
planning's message; planning writes it into the spec after this record.

| File | What it holds | sha256 |
|---|---|---|
| pre.log | the logged pre mode at abe0c19, before the push (ruling T 2) | d668144e857bb8a52d7680fd520cf1c87e11eb81baa3b603df422a93820bd750 |
| post.log | the post mode, after the push and both runs | 813091f369f10be7892f05250c97c9c3ed81c8724ecc8171994835b89156023f |
| close.sh | the script that wrote pre.log and post.log, as run, 932 lines by wc -l | a9f86f7a3bb2aec98c11bb6612407aa3d8e882d28e2229b8676ec4b7308186cc |
| dry1-pre.log | the one pre dry run, at d4af471 | a9da9d6f5cf450729505d3a04ba66df36ff060049143d6ec9ef398818b228d35 |
| close-dry1.sh | the script that wrote dry1-pre.log, 912 lines | d0b86468d025f44441bf1a1674e11956753d7fa05f717de1a4337505e8baa2a6 |
| texts-close.py | the helper of both pre runs: P4's `records/logs/m11p6-p4/texts.py` with one check changed (its head says which) | 48465ba8f4a9dbe2777615cf8c7f563fd7e440371f7989782ae003e3ced23161 |
| push-output.txt | the push command's stdout and stderr, through tee to a file | 5d4d1afce9292c6314eefc2546e1f267d0ed47c51e46479266ca5e3cdb4c3fcc |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

The first seven files are committed as they were written, and none has
been edited. Each log prints its script's sha256 and the script in
full; the pre logs print the helper too.

## The runs

| Run | Commit | Started | Ended | as expected | not | FINDING | exit |
|---|---|---|---|---|---|---|---|
| dry run | d4af471 | 2026-12-17T00:00:44Z | 2026-12-17T00:20:46Z | 395 | 1 | 0 | 1 |
| pre | abe0c19 | 2026-12-17T00:22:15Z | 2026-12-17T00:42:12Z | 404 | 0 | 0 | 0 |
| post | abe0c19 | 2026-12-17T01:01:25Z | 2026-12-17T01:12:32Z | 380 | 0 | 0 | 0 |

The dry run's one check not as expected was the script's (ruling T 1):

    its other names are Cargo.lock, Cargo.toml, Cargo.toml.orig, LICENSE-APACHE, LICENSE-MIT and README.md alone: no

`emend`'s package list also holds `examples/autofit_columns.rs` and
`examples/repair_rows.rs`, in its `include` since 9dac41c (specs/0059
P2), before this range. The expected names were copied from the 0.2.0
script. The fixed check names the two examples.

## The script

close.sh is built from specs/0065's close script
(`records/logs/m11p5-close/close.sh`): its helpers and its remote,
range, message, home-path, identity, privacy, gate, visibility and
workflow checks, with the base 38bc04a and the build directory P4's
phase target. The release checks come from specs/0058's script
(`records/logs/m10p5-close/close.sh`), changed for 0.3.0:

- the CHANGELOG's first heading `## 0.3.0 (2026-12-17)`, and in the pre
  mode that date equal to the UTC date of the run (ruling S 4); the
  entries from `## 0.2.0 (` down byte for byte 38bc04a's; both manifests
  and the lock at 0.3.0;
- nothing but README.md, ROADMAP.md, the spec and P4's record changed
  since P4's release commit 0c8cc0d, and the README's changed lines
  exactly ruling S 1's;
- P4's text check at the tip with ruling R 2's figures, every cited
  record present (`texts-close.py`);
- packaging commands 1 to 3 of P4, offline, in an archive of the tip
  (ruling S 4; no publish dry run);
- the whole-history private content scan at HEAD (pre) and at the tag
  (post), beside the last one's counts (`records/logs/m10p5-close/post.log`
  line 1474: 1077 commits, 5103 blobs);
- in post, the remote's tags the four and `v0.3.0`, which names the
  pushed head, and the local tag a lightweight one.

It corrects the phase note of specs/0065 ruling AB 2: the header names
`<phase>` from PHASE. It removes nothing.

Between the dry run and the pre run the script changed twice, each
named in its head: the fixed package-list check (ruling T 1; that
script's sha256 is aadb0ccc..., the hash ruling T 2 names), then ruling
T 2's range of 65 commits with the doc commit abe0c19, its GN check, and
the checks of HEAD and its parents one commit down. The second change
is the one T 2 asks for; it makes the script that ran, a9f86f7a...,
differ from the hash T 2 names, and T 2 asks for the final sha256 to be
reported.

## What the logs show

- pre.log: the range is exactly 65 commits on 38bc04a, one identity,
  the range's privacy scan 65 commits and 0 findings; the gate's nine
  steps PASS; P4's text check 0 figure findings; packaging 92 files of
  `emend` and 39 of `emend-calc`, both verified, no request line; the
  whole history at HEAD 1277 commits, 5988 blobs, 0 findings; the
  repository PUBLIC; the tree clean; no tag made.
- push-output.txt: the pre-push hook's scans, the range (65 commits,
  0 findings) and the tag's whole history (1277 commits, 0 findings),
  then `38bc04a..abe0c19  main -> main` and `[new tag] v0.3.0 -> v0.3.0`.
- post.log: origin's main and `refs/tags/v0.3.0` are abe0c19; the tag is
  lightweight; the range and its messages again; the whole history at
  `v0.3.0` 1277 commits, 5988 blobs, 0 findings; `ci` run 49946442076
  and `msrv` run 49946442083, each event push on the pushed head,
  completed with success, every job success.
- post.log's clock samples read GitHub's Date header 61.5 to 62.0
  seconds after the local clock; the workflow runs were read after both
  had completed. Every time in this record is the local clock's. With
  that offset every run, the tag and the push still fall on 2026-12-17
  UTC (the first run started at 00:00:44Z local).

No registry request named `emend-calc` (ruling S 8).

## Independent check

The answer of a fresh agent, verbatim (also in
`independent-check-1.md`):

## Independent check: specs/0066 close-out record

**Q1. Do the commits and the script do what rulings S and T say, and nothing else? Verdict: yes with one exception.**
- 107fcf1 changes the spec and ROADMAP.md only. At 107fcf1 their sha256 values are 30da0cb3... and d07a7ed0..., the same as the message gives. The ROADMAP change is one row.
- d4af471 changes README.md alone, 6 insertions and 5 deletions. The diff makes exactly the two sentence changes of ruling S 1, plus rewrapping.
- abe0c19 changes the spec alone and only appends ruling T. The spec's sha256 at abe0c19 is 2b35ec11..., as the message gives.
- None of the three messages has a non-ASCII byte or a Claude-Session line, and no added line in their diffs has a non-ASCII byte.
- `diff close-dry1.sh close.sh` shows only the changes the record names: the head notes, the package-list check with the two examples, WANT_LIST/WANT_COUNT going from 64 to 65 with abe0c19 added, the GN_T check, the HEAD checks moved down one commit (HEAD, HEAD^, HEAD^^), and the post-mode pushed head.
- Exception: ruling T 2 names the fixed driver as "sha256 beginning aadb0ccc". That file is scripts/close-fix.sh (aadb0ccca971...). The logged pre run used a9f86f7a..., which is aadb0ccc plus the range and HEAD changes listed above. Those changes follow from T 2 ("the range is then 65 commits"), but the hash planning named is not the hash that ran. The README discloses the second change, but it does not say that it departs from the hash T 2 named. Planning should rule on this explicitly.

**Q2. Do the logs contain every line the spec requires, and is the remote as recorded? Verdict: yes.**
- pre.log has every line S 4 requires:
  - The range as an exact list: "the range holds exactly 65 commits: as-expected", followed by the full `git log --reverse` list.
  - The gate: nine PASS lines, also in pre/gate.
  - P4's text check: "info figure findings: 0".
  - Packaging: "Packaged 92 files", "Packaged 39 files", both Verifying lines, and the no-request check as-expected (line 2848).
  - The whole-history scan: "privacy: 1277 commit(s), 5988 blob(s) scanned, 0 finding(s)".
  - The CHANGELOG date: "## 0.3.0 (2026-12-17)" and "the UTC date of this run: 2026-12-17".
  - The AB 2 correction: the header line "<phase> stands for <home>/.cache/emend-build/m11p6-close".
- post.log has every post line:
  - origin's main and refs/tags/v0.3.0 at abe0c19, and the tag object type "commit" (lightweight).
  - ci run 49946442076 and msrv run 49946442083: push event, head abe0c19, success, every job success.
  - The whole-history scan at v0.3.0: 1277 commits, 5988 blobs, 0 findings.
- `git ls-remote origin` now shows HEAD, main and refs/tags/v0.3.0 all at abe0c19cb..., with the four older tags unchanged. `gh run view` confirms both runs succeeded.

**Q3. Does every number and quoted string in the report appear in a primary? Verdict: yes with exceptions.**
- Every sha256 in the table matches what I computed.
- These figures also match the logs:
  - Line counts: close.sh 932, close-dry1.sh 912.
  - Run results: 395/1/0/1, 404/0/0/0 and 380/0/0/0, with all start and end times as stated.
  - Run ids 49946442076 and 49946442083.
  - Scan counts 65/3892/0 and 1277/5988/0.
  - The last whole-history run's counts: line 1474 of `records/logs/m10p5-close/post.log` reads 1077/5103.
  - Clock offset: 61.5, 62.0 and 61.5 seconds.
  - push-output.txt lines.
  - The dry run's failing line, quoted exactly.
  - The 0c8cc0d..abe0c19 file set.
  - The helper's sha256 is printed in both pre logs.

Exceptions: no file in record/ is a primary for these.
- The ruling U pre-tag reading at "2026-12-17T00:47:14Z" (UTC date, tip, clean tree, origin main 38bc04a, four tags). Only "00:47:18Z" is corroborated, by the push/ directory's mtime of 16:47:18 -0800. push-output.txt also shows `38bc04a..abe0c19`, which supports the claim that origin's main was 38bc04a at the time of the push.
- The maintainer's quoted strings "push main and v0.3.0" and "push". I cannot verify these.

Doubt: all times in the logs come from the local clock, which post.log shows running about 62 seconds behind GitHub. The report states this offset only for the post run. It does not affect the UTC date, because every run fell between 00:00 and 01:13Z on 2026-12-17.

**Files in record/**
- No U+2014, no non-ASCII byte, and no match for `/home/<name>` in any file. Paths appear only as `<home>`, `<phase>` and similar placeholders.
- The only workbook names are generated ones: functions.xlsx, rules.xlsx and recalc-control-1.xlsx. I found nothing that looks like real workbook cell content.

## Response to the check

The draft changed in three places after the check, each a point it
raised: the pre-tag reading and the authorisation are stated to be in
the session's transcript; the script's two hashes, aadb0ccc... named by
ruling T 2 and a9f86f7a... as run, are both stated; the clock's offset
is stated for every time of the record. Nothing else changed.
