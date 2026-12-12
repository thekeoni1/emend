Independent check of the P1a record (code commit 9cda41d plus the staged records). Read-only: nothing was modified, staged, built or run.

**1. Does the diff do what the spec and rulings D and E say, and nothing else? YES, with two minor notes (N1, N2).**

- **Files touched.** `git show --stat 9cda41d` lists only `crates/emend/src/refs.rs` (24 lines) and `crates/emend/src/refs/tests.rs` (40 lines). `git diff 9c084c6 9cda41d --stat` gives the same two files. This is ruling D 3. emend-calc is not touched, and its 17 tests pass on both targets (run.log 820, 848), so ruling D 5 did not trigger.
- **The boundary rule (D 1).** In `error_end`, after the longest-first match, `closed = matches!(value.last(), Some(b'!' | b'?'))`. The function returns at the value's end if `closed`, or if the next byte is not `is_ascii_alphanumeric()` and not `_`.
  - So only `#N/A` and `#GETTING_DATA` get a boundary. The thirteen values ending in `!` or `?` return at once.
  - The boundary is an ASCII letter, an ASCII digit or `_`. End of input also counts as a boundary (`get(end)` is None).
  - If the boundary check fails, the code falls through to the old loop (letters, digits, `/`, `_`, then an optional `!` or `?`). That loop is byte-identical to the pre-P1 code in `git show de52e66`.
  - A non-ASCII byte after `#N/A` ends the value. The old loop also stops there, so the result is the same as before the fix.
- **Tests (D 2).** The new test `an_open_error_value_needs_a_boundary` covers both values, as written and in lower case:
  - followed by `B`, `b`, `2` or `_` and then `+C3`, it expects 2 spans with the first a Text span;
  - `{value}B2` is one Text span;
  - followed by each of the 16 OPERATORS and then `D4`, it expects the literal plus the operator, and then a Cell reference;
  - `#NAME?B2` gives `#NAME?` and then a Cell reference.
- **N1 (test strength).** Adjacent Text spans merge (`fn text`, refs.rs around line 236), and a number after `#N/A` is Text (refs.rs line 306). So the `2+C3` sub-case gives the same spans with or without the boundary. It does not tell P1 and P1a apart for the digit case. An input such as `#N/A1:3` would (under P1, `1:3` could be read as a row range). The letter case (via `B2`) and the `_` case (`_` starts a Name) do discriminate. The test meets D 2's wording but proves the digit boundary only weakly.
- **Docs.** The module doc bullet and `error_end`'s doc both now state the boundary and cite ruling D.
- **CHANGELOG.** The bullet at HEAD, CHANGELOG.md lines 33-37 (`#N/A/A1` ... ends where the value ends), concerns an operator directly after the value. That is still true under the boundary.
- **Driver.** `diff records/logs/m11p2-p1/m11p2-p1-run.sh <staged m11p2-p1a-run.sh>` shows these changes:
  - header, usage, PHASE path, note and invocation lines;
  - `DOC_FULL` and `P1REC`, `CODE_FILES` reduced to the two files, and `REFS_TESTS=57`;
  - `DOC=$DOC_FULL`;
  - two added placing checks (parent is P1REC; DOC is an ancestor);
  - the file list read from `$P1REC`, with its check text naming ruling D 3;
  - the message check `"ruling D"`;
  - the added named test;
  - the tool guard name `m11p2a`.

  All of these are in the README's list and in ruling E 1.
- **N2 (README wording).** The diff has a few items the README's list does not spell out: comment-only edits at the new driver's lines 18 and 80-81, and one display-only line, `SHOW="git diff --name-only $P1REC $CODE"` (line 191). None of them is logic. They fall under "header" and "the file list read from P1's record".
- **Script hashes.** The staged driver's sha256 is a387a778506451c31e64ae2accfb1c117645456a5b8f9e1eae59eba0b44a20bf. It equals run.log line 13 and dry1-run.log line 13. P1's driver hashes to d80f23b2..., as the README says.
- **Output hashes.** Staged survey.txt hashes to 276d8cc5...4194? no: 276d8cc5...427975e84, the same as `records/logs/m10p1-p2/survey.txt`, run.log line 1053 and line 1202 (the doc commit's survey). Staged proof.txt hashes to fba4668d...2704194ca, the same as `records/logs/m11p1-p2/proof.txt` and run.log's proof.txt line.
- **Size record (D 4).** It says it "replaces `records/size-m11p2-p1-2026-12-12-de52e66.md` as the source of the `refs` figures for the text commit of this part's close-out (`specs/0062` ruling D 4)". The README says the same.

**2. Do the logs contain every line the spec and the rulings require? YES.**

| Requirement | run.log line(s) |
|---|---|
| Survey total and summary lines equal m10p1-p2's | "as-expected" just after 1180 |
| Whole survey equal to m10p1-p2's bytes (for information) | 1181 |
| Survey at the doc commit 6cb7230 via git archive | 1202 |
| Survey the same bytes before and after the fix | 1205 |
| Proof read, parsed and printed back equal 262987, unequal 0, refused 0 | "read 262987, ... : as-expected" |
| proof.txt the same bytes as m11p1-p2's | 1251 |
| Repair tests 31 passed, host and i686 | 754, 794 |
| refs 57 | 647, 714 |
| emend-calc 17 | 822, 850 |
| calc-survey 33 | 895, 940 |
| ref-survey 31 | 982, 1024 |
| Named lexer tests on both targets, including the new one | 1025-1030 |
| PASS lines | 568-576; "nine steps: as-expected" at 578 |
| Budget 456360 | 1405 and the check after it |
| refs cost beside the 0060 record | 1409 (58780 vs 58332, difference 448), 1410 (7236 vs 6740, difference 496) |
| Run summary | "checks and controls as expected: 82", "not as expected: 0", "FINDING lines: 0", "STOP: 0" |
| Exit status | "script exit status: 0" |
| Home paths | last line reads 0 |

The dry run's summary matches: 82, 0, 0, 0, exit 0, 0 home paths.

Awk warnings: no log line prints that count. It is an absence: `grep -c 'awk:'` gives 0 on both run.log and dry1-run.log.

**3. Does every number and quoted string appear in a primary? YES, with these exceptions.**

Verified:
- **Timestamps.** 22:30:01Z and 22:40:59Z are run.log lines 2 and 1422; 22:18:26Z and 22:29:22Z are in dry1-run.log.
- **The README's sha256 values.** run.log, survey.txt, proof.txt, the driver and dry1-run.log all match `git show :<file> | sha256sum`.
- **Survey and proof line counts.** The survey's 1009/889/115/5 is run.log line 1053, and I recounted it on the staged file. The proof's 145 lines matches `wc -l`.
- **Probe sizes.** Totals and `.text` figures are at the cited lines 1274 to 1400. The build commands are at lines 1254, 1292, 1320, 1348 and 1376.
- **Other run.log lines.** The toolchain is line 497, and the commit hash appears on the cited line 505.
- **Earlier records.** P1's 58700 and 7156 are lines 51-52 of P1's size record. 0060's 1124700, 996316 and 458752 are in its record (lines 51, 50, 58); 2392 is 458752 - 456360.
- **Current docs.** README.md line 210 and docs/measurements.md line 65 still give 58332 and 6740.
- **Commit subjects.** The table's subjects for 0228977, 6cb7230, de52e66, 9c084c6 and 9cda41d match `git log`.
- **P1's check note.** Note (a) is at `records/logs/m11p2-p1/independent-check-1.md` line 30.
- **The draft report.** Its numbers, hashes, test counts, +448 and +496 are all in run.log as above.

Not in a primary:
- **(a)** "0 awk warning lines" (README) and "0 awk warnings" (draft report) are a derived count, as noted in question 2.
- **(b)** The README sentence "Before the code commit, the gate was run once by hand ... passed its nine steps" has no primary. The README itself says it is not recorded.
- **(c)** The README's Files table lists `independent-check-1.md`, which is not yet staged. The draft report's README and size-record sha values are placeholders.

No ASCII, em dash or home-path problems were found in the code diff, the staged README or size record, or the draft report: a grep for non-ASCII bytes and home paths returned 0 for each.
