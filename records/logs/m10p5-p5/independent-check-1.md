# M10 part 5 P5: independent check 1

A fresh subagent was given only specs/0058 and specs/0053, planning's
word and condition (as a text file), the doc commit 33b91e2, the model
and this phase's driver and their diff, dry.sh, logged.sh, the logged
run's verify.log and wrapper output, dry d2's logs and driver output, and
the draft README. It worked read-only and was briefed to name no absolute
path. Its answer follows verbatim, extracted from its transcript. The
answer's sha256 is
5ef69baa54b8c290a42731749ee784fe966b413134a1e35ba41664406da9752b.
It holds no home path, so nothing in it is changed.

The answer is the check of the draft README. After it, the README was
changed only at the statements its question 3 named:
- planning's reading of d2 now cites planning's message (not in the
  repository);
- the reachability read's 200 is stated as the implementing session's
  report, recorded in no log;
- gen.py and the d1 logs are marked as uncommitted files under <phase>.
The sentence "The cause of the 755 modes was not measured" is kept as
written.

---

1. **Yes**, with three minor notes.

   driver-vs-model.diff is byte-identical to a fresh diff of model-m9p3-p2-verify.sh against m10p5-p5-verify.sh. Both hashes match planning's word: driver 825fcbeb..., logged.sh 6a812211....

   - **Point 2:** carried unchanged. `UA=emend-verify`, `curl -q` with no credentials, the page read is now section 10, and `UNPACKAGED_WANT` names the two examples with its control.
   - **Point 3:** `ck_earlier` and `ck_prev` read the three earlier cksums from m9p3-p2/verify.log. The index rows check 0.2.0, 0.1.2, 0.1.1 and 0.1.0, and the page carries all four versions.
   - **Point 4:** `COUNT_LOG` pre.log must read 87, so the package must hold 88.
   - **Point 5:** `sec_modes` compares modes with the tag (`git ls-tree`) and with 0.1.2's downloaded crate file. Every difference goes through `mode_note` ("NOTE:"), counted apart from `FINDINGS` and `STOPS`. 0.1.2 is checked against 73 files 755 and cargo's three 644. It has planted-tar, one-flip and empty-list controls.
   - **Planted-file controls:** their counts are now printed (three new notes in section 7).
   - **STOP line:** it now says the tool guard's controls and the end-of-run tree check still run.
   - **Point 6:** a 0.1.2 sha mismatch is a FINDING.
   - **Not named in the spec:**
     - (a) `pair_ok` changed from "two equal values" to "two 64-hex values", with a new control. The source line's format required it.
     - (b) The structural mode checks are `must`, so a STOP is possible: the coverage check, and 0.1.2 reading 73/3. Only mode *differences* are NOTEs.
     - (c) The section 7 and 9 headers dropped their SV tags.

2. **Yes.** verify.log has every required line:
   - The crate sha 7174df80... equals the index cksum (lines 936, 954). 0.2.0 reads yanked false with rust_version 1.89 (lines 944, 955-956).
   - 0.1.0, 0.1.1 and 0.1.2 have one row each, yanked false, with the recorded cksums (lines 904, 957-959).
   - "compared: 88 of 88; equal 85; differing 0; outside the tag's tree 0; written by cargo 3" (line 1427). The two examples are unpackaged (lines 1431-1434).
   - The cargo files are named (lines 1436-1438). The keywords and categories are checked (lines 2327, 2345).
   - Modes: "0 85 3 0" with 85 list lines (lines 1725, 1728-1813); against 0.1.2, "76 0 12 0" (line 1983); 0.1.2 reads 644:3 755:73 (line 1892). NOTE total 87.
   - Control counts are printed (lines 1444, 1448, 1450, 1994-2000).
   - The summary reads 0/0/0, "yes", exit 0, with 101 as-expected lines and none ending "no".
   - Dry negative: one FINDING (line 1470), one STOP, exit 1. The dry positive ends at exit 0.
   - Not required, but printed and not checked: 0.1.0 and 0.1.1 show rust_version 1.98.1.

3. **Partly.** Every line citation checks against verify.log: 2, 28-29, 853-856, 866-872, 874, 878-889, 890-904, 907-938, 936, 937-938, 939-959, 973-1060 (85 rwx, 3 rw), 1246-1247, 1427-1440, 1453-2001, 1545, 1635, 1725, 1727, 1728-1813, 1892-1893, 1983, 2306, 2327-2330, 2345, 2354, 2355-2362 and 2360.

   These hashes match the files: verify.log 9d1eab26..., dry.sh 44bb22dd..., d2 pos fe2c5658... (2347 lines), d2 neg e2686ca8... (1486 lines), the model f9509ff3..., the driver and logged.sh. The phase commit and both blob hashes match doc-commit.diff. "The local build's modes all read 644" is supported by dry-d2-pos.log line 1542 (644:88) and its 0 and 73 counts.

   Not supported by any primary in <ic>:
   - "d1: pos exit 0 and neg exit 1 ... Two wording faults were fixed before d2 ..." (no d1 log or output is here).
   - "It was generated from the model by `<phase>/gen/gen.py`" (no such file or reference is here).
   - "Planning ... read dry run d2 and the driver" is an inference. planning-instructions.txt gives the word on logged.sh and the driver, and does not mention d2.
   - "That read printed 200" rests only on the implementing session's own statement in planning-instructions.txt, which is unlogged by planning's condition. The README should say so.
   - "The cause of the 755 modes was not measured" is a statement of absence and cannot be checked against a primary.