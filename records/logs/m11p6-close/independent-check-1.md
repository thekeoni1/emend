# Independent check 1 of the specs/0066 close-out

A fresh agent, given only the spec with ruling U as relayed, the diff
38bc04a..abe0c19, the draft of README.md, and the logs and scripts of
the record, answered the three questions of CLAUDE.md. Its answer
follows verbatim.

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
