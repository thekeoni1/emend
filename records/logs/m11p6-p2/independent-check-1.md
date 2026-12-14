# Independent check: M11 part 6 P2 record (e2aaa36, driver 80d6eb87)

The answer of a fresh subagent given only the spec, ruling E's text, the diff, the draft report and the logs; extracted from its transcript, byte for byte below this header (sha256 of the answer alone 20d26a744574bf4f4bc7eb0f20822671d63f0150b9887bf83e2993dce5c2654b).

I checked everything myself against the primaries. Overall: no blocking disagreement. There is one formatting defect in the README and one forward reference to a file that is not there yet. Several statements rest on the implementing session's word alone.

## 1. Does the diff do what the spec (E 4) says and nothing else? **Yes**, with two small defects

- **Contents:** diff.patch has exactly 17 new files under records/logs/m11p6-p2/. They are the run log, three drivers, lo-values.py, untaken.py, both dry logs, the design note, parse-check.txt, the six stage tables and the checklist, and README.md.
- **What stays out:** no workbook, no zip and no binary hunk are in the diff.
- **Byte-identical to sources** (`cmp`):
  - stage-{carried,cases,edits,manifest}.txt equal the stage's .tsv files; stage-{checklist,results-emend}.txt equal the stage's .txt files.
  - The 5 drivers and helpers equal scripts/.
  - run.log, dry1-run.log and dry2-run.log equal logged/, dry1/ and dry2/run.log.
  - design-note.md and parse-check.txt equal the phase copies.
  - Every sha256 in README lines 29-44 matches my own `sha256sum`.
- **Stage scripts:** the stage's excel-check-open.ps1 and excel-check-compare.py equal `git show e2aaa36:` of the same files.
- **Hygiene:**
  - No byte >= 0x80 in any file, so no U+2014.
  - `/home/` appears only in quoted driver text: 2 lines each in run.log, dry1-run.log, dry2-run.log and the three .sh files.
  - The only email addresses are the Co-Authored-By noreply lines inside quoted commit messages (run.log 788, 807).
- **D 7, D 9 and D 10 in the README:**
  - D 7 is at lines 86-90.
  - D 9 (lines 99-127) diffs clean against run.log, and the total is on run.log 1428 (6+9+34+70=119, as E 5 says).
  - D 10 (line 137) equals the 59 per-item lines at run.log 3173-3231. They sum to 174, matching run.log 3232.
- **Defect 1:** the README commit table (lines 9-19) has a 3-column header ("Role | Commit | Subject") but 2 cells per row, so it renders wrong.
- **Defect 2:** README line 45 lists `independent-check-1.md`, which is not in the diff yet. That is expected after this check, but it has to be added before the commit.

## 2. Do the logs contain every line the spec requires? **Yes**

- **E 3:**
  - run.log line 10 is the invocation `... gate e2aaa36 ...`, and line 11 is `script sha256: 80d6eb872ce5...53cd2`.
  - It ends with `FINDING lines: 0`, `checks and controls not as expected: 0`, `run log checks all as expected: yes` and `script exit status: 0`.
  - logged-exit says `exit 0`, and there are 202 `: as-expected` lines.
  - The stage is under <corpus>/work; its 64 files equal dry2-stage's by sha256.
- **E 2:**
  - parse-check.txt line 8 gives the opener sha256 940fad0b..., which equals `git show e2aaa36:scripts/excel-check-open.ps1 | sha256sum`.
  - Line 16 reads `parse errors: 0`; the raw opener.out is that line with a CR, and opener.err is 0 bytes.
  - No path appears beyond the repo-relative `scripts/excel-check-open.ps1`.
  - Made at 20:59:18Z (time.txt). The logged run started at 20:59:25Z (run.log line 2), so the check came first, by 7 seconds.
- **Zip line:** run.log 3399 gives 624844 bytes and sha256 8fb54230...638d; my `stat` and `sha256sum` of the zip agree. Line 3396 says 64 entries, stored, testzip ok. The zip's entries equal dry run 2's zip entry for entry, although the zip hashes differ (dry run 2's is 96adb9ba...), as README line 75 says.

## 3. Does every number and quoted string appear in a primary? **Partly**

Verified:
- 3437 lines (`wc`).
- ef603f49...
- Start times 19:28:07Z, 19:52:35Z and 20:59:25Z.
- Dry run 1: 172 as expected, 3 not, exit 1. Dry run 2: 202, 0, exit 0.
- 624844 bytes and 64 entries.
- All 9 subjects match `git log`, and "eight commits" matches run.log 761.
- The A 10 rows match run.log 1433-1438.
- The control's 3 errors match control.out.

Rests on the implementing session's word alone:
- That the maintainer typed "Yes, parse-only" (parse-check.txt line 5; report line 3). No primary in the repo or phase holds it.
- The parse-check time 20:59:18Z. It comes from the session's own time.txt, not from a log made by a driver. The file mtimes (12:59 local, UTC-8) are consistent with it.
- "HEAD e2aaa36 and the tree clean, printed just before" (parse-check.txt line 9). No captured output exists.
- "exit 0" for both parse calls. No exit file was kept; only the .out and .err files exist.
- "Allow once" to planning. That comes from ruling E's own text, which is relayed and not the maintainer's direct word.
- "Every value in them is fictional" (README line 48). This is the generator's claim and was not checked here.

Nothing I checked is wrong.
