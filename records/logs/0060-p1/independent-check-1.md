# specs/0060 P1: independent check 1

A fresh subagent was given only the spec, planning's rulings A 2 to A 5
(as text in its brief), the files of the record commit (the record, the
driver and the logged run.log, untracked), the doc commit e629446, the
two primaries the record compares against and the draft report. It
worked read-only and was briefed with no home path. Its answer follows
verbatim, extracted from its transcript. The answer's sha256 is
65ffbbac4609615afe94afded14de9fb0f17d425e557df415358ca548240f8f0.
It holds no home path ("/home" appears once, as the pattern of the grep
it ran), so nothing in it is changed.

After it, the draft report was changed only at the statements its
question 3 named: "no new script in the repository" now reads "no new
script under scripts/ or tools/; the driver is committed with the
record under records/logs/0060-p1"; "with the driver unchanged from the
dry run" and "on planning's word (ruling A)" are attributed to the dry
run's log hash and to planning's message, not to a committed log.

## The answer

**Verdict: PASS.** The diff does what P1 says and nothing else, the log has every required line, and every number in the draft report traces to a primary. Two phrases in the draft cannot be checked here, and one wording conflicts with the diff.

**Q1. Does the diff do what P1 says and nothing else? Yes.**
- **Tree:** `git status --porcelain` shows only `records/logs/0060-p1/` and `records/size-0060-2026-12-12-e629446.md`. `git show e629446` touches only `ROADMAP.md`, `specs/0059-...` and `specs/0060-...`. There is no library, manifest or lock change.
- **No change since the 0.2.0 gate:** run.log:537-538 shows no change to `crates/emend/src`, the template, `Cargo.lock`, `tools/size-probe` or `rust-toolchain.toml` since 8cfdf2d. The only manifest lines that changed are specs/0059's `exclude` and the two examples (run.log:539-584), which come from the earlier commit, not this one.
- **Builds:** there are 33, with each `cargo build --locked ... --profile size --target i686-unknown-linux-musl` line in run.log:595-1713. The manifest names 32 probe binaries and all are built (run.log:591-593, and `tools/size-probe/Cargo.toml` has 32 `[[bin]]`). That matches ruling A2. Each build has a "binary is stripped" check, for example run.log:636.
- **Probe table:** record lines 21-53 give file, section and `.text` bytes. I compared all 33 rows with the log's `stat -c %s` output, its `size -A` Total and `.text` lines, and its summary lines. All 33 match.
- **Costs:** record lines 70-84 have 15 rows covering 14 features (ruling A3), each with its subtraction written out. `dates` is over styles, `refs` is over the rowcol build, `autofit` is over the core probe and over read, and every other feature is over the format (core) probe. The refs and autofit feature sets are in the sentence at record:86-90 (ruling A4).
- **Budget:** record:57-58 says 989576 - 533216 = 456360, compared with 456360. That matches run.log, the "# the budget: probe-emend-format-write-xml ..." line and the one after it.
- **Earlier readings:**
  - `rowcol`, `read`, `refs` and `autofit` are taken from the gate log; all other features from the Milestone 8 part 2 record. That is the split the spec requires.
  - The FINDING threshold is set at 2000 (record:66).

**Q2. Does the log contain every required line? Yes.**
- **Free space:** checked before any build (run.log:511-515: 224724688896 bytes against a 40 GiB stop).
- **API key:** "ANTHROPIC_API_KEY is unset: as-expected" (run.log:516).
- **Clean tree:** clean at the start (run.log:534-535) and at the end, with HEAD unmoved (the "## the end" block).
- **Target removed last:** `du`, then `rm -r "${TR:?}"`, then "the run's target is removed: yes". Only the exit status comes after it.
- **No real paths:** paths appear only as `<home>`, `<phase>`, `<run>`, `<target-root>` and `<repo>`. `grep -c '/home'` on run.log gives 0.
- **Embedded copies:** the script embedded in the log (run.log:12-509) is byte-identical to `0060-p1-run.sh`. The record embedded in the log is byte-identical to the record file.
- **Arithmetic:** I recomputed all 15 subtractions and differences myself. All are correct and none differs by more than 2000; the largest is comments at 128. 458752 - 456360 = 2392 is also correct.
- **Milestone 8 part 2 readings:** checked directly in `records/size-m8p2-2026-11-10-8065795.md`. dates 4840 (l.342), metadata 52032 (l.341), rules 48856 (l.340), tables 48592 (l.339), comments 66388 (l.332), images 58008 (l.331), richtext 13624 (l.337), sheetprops 27188 (l.335), copy 13492 (l.329), charts 168128 (l.320). All match.
- **Gate log readings:** `records/logs/m10p5-p4/gate.log` gives refs 58332 (l.4942), autofit 104040 (l.4943) and autofit over read 54000 (l.4944). All match.
- **One note on the gate log:** it never prints a rowcol or read cost. The record's earlier readings 76792 and 113224 are worked out from the gate log's probe figures (l.4934-4937: 1066368 - 989576 and 1102800 - 989576). The run log shows that working ("the gate log's rowcol cost: ..."). The arithmetic is correct, but the record calls them gate readings when they are subtractions from it. That is acceptable, and worth knowing.
- **Primaries untouched:** `git diff e629446` on both primary files is empty.

**Q3. Does every number and quoted string in the draft report appear in a primary? Yes, with the exceptions below.**
- **Checked and confirmed:**
  - The three file hashes in the doc commit match `git show e629446:<file> | sha256sum` and the commit message.
  - The driver hash 181a36dd... and the record hash c741c50b... match `sha256sum` and run.log.
  - The log hash fd97a9a4... matches `sha256sum`.
  - "178 checks as-expected" and 0 "no" match my count of lines outside the embedded script.
  - FINDING 0, STOP 0, exit status 0 and target removed all appear in the run log.
  - The record's name matches the one the run printed.
  - "Thirty-three builds", the budget line and all 15 cost triples match the record and log.
- **Not in any primary I was given:**
  - "with the driver unchanged from the dry run" (draft:7): there is no dry-run log among the inputs.
  - "on planning's word (ruling A)" (draft:7): this is a ruling given outside the primaries.
- **Conflicts with the diff:** "no new script in the repository" (draft:5). The diff does add a driver script, `records/logs/0060-p1/0060-p1-run.sh`. If the meaning is "no new script under `scripts/` or `tools/`", the draft should say that.

**Verdict:** the record and log are complete and correct, and the diff matches P1. Before reporting, either rephrase "no new script in the repository" or mark the two dry-run and ruling phrases as not checkable from the logs.
