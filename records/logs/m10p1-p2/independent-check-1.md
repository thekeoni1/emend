# Independent check, M10 part 1 P2

Files read: spec-0054.md, ruling-C.txt, messages.txt, commit-962ea65.diff, commit-e4f2ed9.diff, commit-e64878b.diff, phase.diff, gate.log, survey.tsv, agreement.tsv, README-draft.md, size-m10p1-2026-12-09-e64878b.md (all in <phase>/ic/; no other file read, and no git, cargo or build was run).

## 1. Does the diff do what the spec (with rulings A, B and C) says for P2, and nothing else?

Verdict: YES. One wording defect, noted below.

**phase.diff is exactly the three commits.**
- Each file appears in only one commit, and together they make the 12 files of phase.diff (phase.diff lines 1, 21, 33, 46, 59, 290, 305, 373, 487, 510, 917, 1581).
- The `+`/`-` content lines of the three commit diffs, taken together, sort to the same 1467 lines as phase.diff's. Its 1491 count is those 1467 plus the 24 `+++`/`---` headers.
- The `index` blob lines are identical in both.

**Doc commit 962ea65** (commit-962ea65.diff):
- ROADMAP.md changes one status cell (lines 9-10).
- specs/0054 changes the P1 row to DONE (lines 22-23) and adds ruling A, P1's verification and ruling B (lines 31-127).
- That text matches spec-0054.md lines 182-277. Planning docs only.

**Ruling B commit e4f2ed9** (commit-e4f2ed9.diff):
- B 2, the correction: refs.rs adds the `Sheets::None` branch for a quoted workbook index alone (lines 136-139).
- B 2, the tests: three edges are added to the identity set (lines 151-153, count 35 to 38 at 161-162). Two new tests cover `'[1]'!Name` (170-181) and `[1]Total` staying structured (183-191). `XFE:XFE` is two names around `:` (200-207).
- B 1: the probe's change is doc comment lines only (lines 219-231). gate.log line 688 confirms this.
- B 1 expected the probe to stay at 996300, but this change touches lexer code. Ruling C 1 (ruling-C.txt line 5) accepts that and sets 996220.

**Survey commit e64878b** (commit-e64878b.diff):
- The tool is a workspace member with `publish = false` and enables `refs` (lines 283-299; Cargo.toml line 29). This matches ruling A 5 and B 5.
- Cargo.lock adds only the tool's entry (lines 9-17). No new crate.
- It takes the corpus directory from argv and reads `<id>.xlsx|xlsm|xltx` with 12-hex ids (main.rs, diff lines 836-866, 909-917).
- It counts what the spec's survey section asks for:
  - formula kinds: plain, shared master, shared member, array, data table (1134-1151);
  - every place the spec names (750-781, 1124-1213);
  - forms, qualifiers and `$` (1237-1279);
  - structured references, names, functions, listed against "other", and the prefixed count (1280-1306), per B 4;
  - the five text-built calls (826, 1311-1313);
  - lexer errors as `identity.unreadable` (1222).
  - The A 3 limit is counted as `qualifier.quoted_colon_no_bracket` (1254-1257).
- The agreement test is inside the crate under `rowcol` and `refs` (lines 41-42) and reads `EMEND_AGREEMENT_CORPUS`, skipping when it is unset (206-209). This is ruling C 2.
- `translated_formula` is used through `super::*`; its visibility is not touched. translate.rs is unchanged (gate.log line 715).

**Defect.** functions.rs says the list is "Written from the standard's list for this tool" (diff line 309), and the commit message says "written from ECMA-376 Part 1, 18.17.7" (messages.txt line 13). Ruling C 3 (ruling-C.txt line 7) and README-draft.md lines 153-155 say it was written from memory, with no copy of the standard to check it against. The code comment overstates its source; behaviour is unaffected.

**Minor.**
- The driver's header comment cites "rulings A and B" only (gate.log line 15), though it carries ruling C 1's checks (gate.log lines 85 and 511 of the printed script).
- Every function key in survey.tsv is in the 355-name list. I checked this myself; no log line shows it.

## 2. Do the logs contain every line the spec and rulings require for this phase?

Verdict: YES. One requirement is necessarily outside this log, noted at the end.

| Required | gate.log line(s) |
|---|---|
| Identity counts printed and equal | 6359 ("264910 texts read, 264910 texts equal"), 6360, 6361 |
| Lexer errors 0 | 6362 |
| A 3 limit count | 6363 (0) |
| Agreement result | 6412-6421 (8 workbook lines, total, "whole yes"), 6427-6435; "541 members, 541 agree, 0 differ" at 6434 |
| Agreement total equals the survey's shared members | 6433 |
| Ruling C 1: sheets_not_read 0 | 6432 |
| Ruling C 1: refs probe 996220 | 5964, 5982, 5987 |
| Format probe 989480, budget 456264, cost 6740 | 5936, 5980, 5981, 5983 |
| refs tests on host and i686, 21 each, each named one ok | 879-880, 1513-1514 |
| The three B 2 tests | named in the driver's REFS_NAMES (gate.log line 132) |
| Crate tests with refs, 566 each target | 1465, 2099 |
| Survey's own tests, 5 each target | 1481, 2115 |
| Gate, nine PASS | 844 |
| msrv: 545, 1268, 545, 1268 | 5897 |
| clippy and doc in four feature sets | 2126-2157 |
| Survey output form (ids, keys, counts) | 6356 |
| Unset-variable control | 6405 |
| Privacy range scan, 3 commits, 0 findings | 6445, 6447 |

The 120 total and summary lines printed at gate.log lines 6236-6355 are identical to survey.tsv's. agreement.tsv is identical to gate.log lines 6412-6421, with the cargo prefix removed from 6412.

**Check-line form.**
- 126 lines end "as-expected", all after the printed script (the script itself occupies lines 13-601).
- No line after 601 ends ": no".
- Two lines end in a tab followed by "no" (6154 and 6225, "summary identity_whole no"). These are the survey's own output over the empty and not-a-zip control directories, which the controls expect.
- Summary: "FINDING lines: 0" (6454), "checks and controls not as expected: 0" (6455), "gate log checks all as expected: yes" (6457), "script exit status: 0" (6458).

**Outside this log.** Acceptance asks that the privacy gate pass on every record. The log's privacy scan covers the three commits only, not survey.tsv, agreement.tsv or the README. The README says so at lines 159-163; that scan belongs to the record commit.

## 3. Does every number and quoted string in the README draft and the size record appear in a primary at the line cited?

Verdict: PARTLY.

**Verified correct.**
- File sha256s: gate.log, survey.tsv and agreement.tsv all match their files.
- survey.tsv holds 889 id lines, 115 total lines and 5 summary lines, and 39 distinct ids. agreement.tsv holds 10 lines, 8 of them per workbook.
- README-cited lines that match: 2, 10, 11, 606, 610, 627-630, 636, 638, 643, 652, 653, 668, 688, 707, 715, 748, 776, 822, 824-831, 844, 879, 1465, 1481, 1513, 2099, 2115, 2126-2157, 2161, 2165, 5896, 5897, 5980-5983, 5987, 6235, 6236-6355, 6356, 6357, 6359, 6361-6364, 6391, 6405, 6407, 6412, 6427, 6431-6435, 6438, 6439, 6445, 6454-6458.
- The README's headline counts all match lines 6364-6391.
- Size-record-cited lines that match: 2, 622, 627, 688, 776, 5901, 5917, 5922 (.text 771699), 5936, 5940, 5945, 5950 (.text 777059), 5964, 5971 (533216 in the fifth column), 5980-5983, 5987, 6457.
- "At P1 it was 6820" is spec line 245; the 80-byte difference follows from it. The cause given for it is ruling-C.txt line 5.

**Mismatch.** README line 69 says d3 "started 2026-12-09T03:40:27Z". ruling-C.txt line 13 says "Dry d3 started 2026-12-08 19:40:28". As a UTC conversion that is one second off (03:40:28 against 03:40:27), and the README does not say the two are in different time zones.

**Claims no primary I was given carries.** None of these is labelled as outside the logs, except where noted.
- README lines 38-39: "the driver planning read and diffed against the d2 copy".
- README lines 40-43: logged.sh, its sha256 fb50e86a..., and "its exit file reads 0". These are not in a log, but the README does say the launcher is not part of the record.
- README lines 61-62: that four dry runs ran "on the same commit" with RUN_DIR `<phase>/dry/dN`.
- README line 64: the d1 and d2 start times (03:13:28Z, 03:26:18Z) and "exit 1".
- README lines 71-72: d3's sha256 8ccda017...
- README lines 74-79: all of d4 ("12:58:56Z", "driver unchanged", 126 as expected, 0 FINDING, exit 0, 6458 lines, sha256 1219e46c...) and "as planning's handoff said".
- "Driver unchanged" for d4 is ambiguous: ruling-C.txt line 12 implies the driver changed after d2 to check 996220.
- The section does say "None is part of this record", but it does not say these figures are outside the logs.
- README lines 5-6: "at the handoff of this phase to a new implementing session". ruling-C.txt says only "given by message" and "the session closed".
- Size record line 12 (and line 50): the name `records/size-m10p1-2026-12-09-26f1e66.md` appears in no primary. Spec lines 151 and 252 date P1 as DONE 2026-12-08, so the "2026-12-09" in that name needs checking against the repository.
- Size record line 15: "the other twenty-eight probes".
- Size record line 28: "`zip` and `quick-xml` as in Milestone 8 part 2's record".
- Size record lines 31-33: "turns on none of emend's features", and the `size-probe` feature value `["emend", "xml", "emend/refs"]`. No size-probe manifest is in the diffs or the log.

**Properly labelled as outside the logs.**
- README line 51: the 120-line comparison and the 39 distinct ids. I re-did both and both hold.
- README lines 153-163: the function list from memory, and the record-file scans.

**Formatting nit (not a number).** README line 97 is a 126-character line where the paragraph's other lines are wrapped.
