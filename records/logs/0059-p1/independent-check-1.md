# specs/0059 P1: independent check 1

A fresh subagent was given only the spec, planning's brief and ruling A
(as a text file), the code diff a3a1e9a..55269ed, the driver, the logged
run.log, the two dry run logs, the record and the draft README. It worked
read-only and was briefed with no home path. Its answer follows verbatim,
extracted from its transcript. The answer's sha256 is
c7630f0a82cdb7e9600d6761edf0b35c2a382ddf5222138a168a1e32d6d22b55.
It holds no home path, so nothing in it is changed.

The answer checked the draft README. After it, the README was changed
only at the statements its question 3 named:
- the C sentence now cites line 318 for iana-time-zone-haiku, and says
  the dependency relation was read before the build and is not in the log;
- the subset lines are 685-687;
- planning's reading and the ruling's later entry into the spec are
  attributed to planning's message;
- the dry ids' choice and the d1 hit's place are stated as the
  implementing session's, not logged.

On its question 1 note: scripts/openpyxl-ops.py, which was not in its
folder, reads EDIT_NUMBER = 42.5, EDIT_TEXT = "emend compare" and
EDIT_BOOLEAN = True (its lines 112-114 at 55269ed), the values main.rs
sets.

---

1. **Partly.** Everything I could check in code.diff and the driver matches the spec, the brief and ruling A, and nothing extra is in the diff. One item cannot be confirmed from <ic>.
- **Own package.** tools/umya-roundtrip/Cargo.toml has its own empty [workspace] table, publish = false, and umya-spreadsheet = "=3.1.1". Its own Cargo.lock is new in the diff. The root Cargo.toml gains only exclude = ["tools/umya-roundtrip"].
- **No other changes.** The diff has no root Cargo.lock change, no crates/emend change and no gate script change.
- **Runner.** scripts/passthrough-run.sh changes only to accept the label umya (the case line and the usage text).
- **Read mode.** main.rs uses the default eager reader and the default writer. Error exits 2; a panic exits 101.
- **Edit cells.** main.rs sets 42.5 in (M+1, A), "emend compare" in (M+1, B) and true in (M+1, C). That these equal openpyxl's edit op rests on main.rs's own comment and the record's line. scripts/openpyxl-ops.py is not in <ic>, so I cannot confirm it.
- **Licence and C checks.** The driver checks licences across the whole lock with a control, and checks for cc, cmake or bindgen in the host tree and in the Compiling lines, each with a control.
- **Settings.** Timeout 600 and memory 4096 for all four runs. emend edit uses --edit-sample. The target is built into <run>/target and removed last.
- **Two totals.** The record has totals over 39 (record lines 22-29) and over 27 (lines 31-38).
- **Weak point.** The record's "cc ... build dependency of iana-time-zone-haiku" sentence is a fixed string in the driver (driver line 406). No logged check derives it. Ruling A 2 allows keeping that sentence.

2. **Yes.** run.log has every required line:
- Root lock: unchanged at lines 17-19, still unchanged after the builds at 509, with a control at 23.
- No umya package in the root workspace: line 49, with a control at 160.
- Version read: 3.1.1 and 4.0.0-beta.1 at lines 163-172, with a planted-lock control.
- Licences: listed, and line 271 reads "packages 109; on this host 81; refused 0". A refuse/allow control is at 390.
- C check: lines 391-394 and 488-489.
- Four runs of 39: the files lines at 556, 598, 640 and 682 read ok 39, ok 39, ok 36 / panic 3, and ok 36 / panic 3.
- Record checks: lines 1013-1020.
- Summary at 1021-1024; target size and removal at 1026-1028; exit 0 at 1031.
- Dry runs: both have the stub controls counted as panic 1 and error 1, at lines 547, 551 and 705-706. d1 stops at its line 902.

3. **Partly.** Almost every figure is in a primary:
- The sha256 values of run.log, the driver and the record match the files.
- d2's run.log sha256 (73533658...) matches the file.
- The commit hashes, the root and program lock hashes, and the 212 GB and 266M figures are in the logs.
- Both tables match record lines 26-29. The panic and LibreOffice "error" ids match record lines 63-64, 83-84, 123-136, 131-132 and run.log 601-682.
- The as-expected counts (logged 38 with 0 "no"; d2 41 with 0) are right.
- Line citations 2, 1029, 1021-1031, 17-19, 509-511, 49, 161-173, 174-392, 271, 488, 399, 1025-1028, 514-683, 684-1019, 1015-1016 and 1017-1019 check out.

These statements have a weak primary, none, or are inferences:
- **"cc ... build dependency of iana-time-zone-haiku ... Neither is in this host's build tree (line 392)."** Line 392 covers cc only. iana-time-zone-haiku's "no" is at line 318. The dependency relation itself appears only in the driver's fixed string and in record line 19. No log line shows it.
- **"the second totals are over the 27 ids ... (lines 686-687)."** The 27 count starts at line 685. This is a minor offset.
- **"Planning read the driver and dry run d2."** The instructions give planning's word and ruling A but do not say what planning read. This is an inference.
- **"over four ids: the three smallest of the 27 and the smallest of the other 12."** The four ids and "3 subset" are in d2 lines 517-520 and 710. No primary says "smallest". This has no primary.
- **d1 "a 5-letter original-name stem ... (record line 3)."** "5-letter" and "the generator's fixed paragraph" are in the driver's comment at lines 364-368. That it is record line 3 is an inference: the paragraph is at line 3, but no primary places the hit there.
- **"ruling A, to be written into specs/0059 after this record's commit."** No primary states this plan.
- **"The outputs stay in <corpus>/runs/...", "their message text stays in the run directories" and "The check's reasons stay in the run directories."** These are consistent with the runner's --out lines, but the stderr and reason text is not shown in any primary.