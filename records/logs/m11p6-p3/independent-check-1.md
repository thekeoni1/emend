# Independent check 1, M11 part 6 P3

The answer of a fresh subagent given only the spec's P3 sections with
ruling F, planning's brief, the staged diff, the two logs and the draft
report (CLAUDE.md, "Independent check before reporting"). Below the rule
is its last message, byte for byte as extracted from its transcript
(sha256 803469647d20f3815649fbc252582b4b791c3cb9f66c5e7ac78f830b46300ab4).

What was mended after it, before the commit: (a) the README's sentence
on the values now says which files are of the fictional set, the machine
files and the checklist apart; (b) the README's sentence on `/home/`
names its own place and this file's quote; (d) the seven files are
committed with mode 100644. Not changed: (c) the subject of ab76df2 is
pasted from git log; (e) the shebang is not a path of this machine.
Item 1's "hashed before the commit" and item 3's hygiene line are struck
from the report or given with their output there.

---

# Independent check, M11 part 6 P3 (round 1 record)

Sources read: <ic>/spec-p3.md, <ic>/brief.txt, <ic>/diff.patch, <ic>/run.log, <ic>/dry1-run.log and <ic>/report-draft.md. I read no other file.

## 1. Does the diff do what the spec and the brief say, and nothing else?

Verdict: partly. The work is correct. Two README sentences go beyond their sources, and there is one small difference in file mode.

What holds:

- **The seven files are byte for byte.** I took each of the seven files out of <ic>/diff.patch and hashed it. Every hash equals the one in ruling F's table:
  - results-read11 65c88c90...
  - results-excel11 b8bd1abc...
  - cycles-read11 34e03d28...
  - cycles-excel11 05256956...
  - machine-read11 459f9811...
  - machine-excel11 b0c4b97e...
  - checklist-filled a9015184...
- **The comparison ran as the brief says.** It ran in mode set11 with --read11 and wrote its rows file into the record (<ic>/run.log line 646, `--out <dest>/rows-set11.txt --read11 ...`). The rows file taken from the diff hashes to 9b7b0c4e..., which is the hash in run.log line 690.
- **The figures are asserted one by one.** run.log lines 649 to 683 hold one check line per figure.
- **No code changes.** The diff adds 12 new files, all under records/logs/m11p6-p3. It changes no other path.
- **The excel-check-m11 record is not written.** There is no records/excel-check-m11-* file in the diff.
- **The driver and logs are the ones that ran.**
  - The driver taken from the diff hashes to a199c2de..., and it is identical to the copy embedded in run.log.
  - run.log hashes to e29641e1... and dry1-run.log to b537bc7c....
- **The README's round 1 paragraph** (diff lines 19 to 26) is word for word ruling F item 1, after the lead-in "As ruling F item 1 states it:".
- **Extra files.** The diff also holds the driver and dry1-run.log, which the brief does not list. Ruling F 11 ("the comparison's output and its log") and the brief's "one dry run first" cover them. I do not count them as going beyond the brief.

Statements that go beyond their sources, or small departures:

- **(a) README diff line 47:** "Every value in these files is of the generated, fictional set."
  - This holds for the results and cycles files.
  - It does not hold for the machine files. They describe the maintainer's Excel machine ("build 17932", "os Windows (64-bit) NT 10.00", "culture en-US").
  - It does not hold for the checklist either. It holds the maintainer's free text, for example "transcribe this so i can copy and paste".
  - The brief says only that "the set's contents are generated". The sentence overreaches.
- **(b) README diff lines 58 to 60:** "The string `/home/` stands only as the driver's text-check pattern (its one line and its copy in each log)."
  - The diff holds 4 occurrences: the README's own line 58, the driver (diff line 1183) and the two logs.
  - The README's own occurrence is left out, so the sentence is slightly inaccurate.
- **(c) README table, ab76df2 subject.** The subject quoted for ab76df2 ("M11 part 6 P2 record: run log, drivers, ...") appears in no log I was given. The logs show only 01d0893's subject (run.log line 391). I cannot check it.
- **(d) File mode.** The seven files brought back are committed with mode 100755 (diff lines 109, 151, 161, 1436, 1452, 1468, 1816). The `cp` kept the stage's executable bit. The contents are byte for byte, but these are text files marked executable. I report this; it is not a content defect.
- **(e) Absolute paths.** The diff holds none, other than `#!/usr/bin/env bash` in the driver (diff line 1071) and its copies in the two logs. Package part names such as /xl/worksheets/... in the checklist are not filesystem paths. I report the shebang for planning to rule on.

## 2. Do the logs contain every line the spec and the brief require?

Verdict: yes. One caveat on the scope of the privacy scan.

- **Hash checks against ruling F's table.**
  - In the stage: run.log lines 474 to 480.
  - In <dest>: lines 579 to 585.
  - The planted one-byte control: line 481.
- **The comparison's two printed lines:** run.log lines 647 and 648.
- **Each figure checked against the brief's:** 17 excel11 checks and 17 read11 checks, plus the "no other key" check (lines 649 to 683). The recount from the rows file is in lines 711 to 744. The planted-row control, which fails as it should, is in lines 684 to 687.
- **Stage unchanged:** "# the stage is unchanged, file by file: as-expected" (line 862).
- **Privacy scan:** "privacy: 1 commit(s), 3667 blob(s) scanned, 0 finding(s)" and "PASS privacy" (lines 864 and 865).
  - Caveat: the range ab76df2..HEAD covers only the doc commit, not the uncommitted record.
  - The driver's text_clean checks cover the seven files (lines 484 to 497) and the rows file (line 693).
  - Nothing scans README.md or the logs themselves.
- **No cargo build.** "# info: this phase builds nothing; no cargo command runs" (line 385) and "# no target directory was made under <run>: as-expected". The embedded driver contains no cargo invocation.
- **Counts.** In both logs: 134 lines ending ": as-expected", 0 ending ": no", "FINDING lines: 0" and "script exit status: 0".
- **The two logs differ** only at line 2 (start time), line 10 (the destination), lines 871 and 872 (the status line) and the end time.

Missing lines: none of those required.

## 3. Does every number, hash and quoted string in the draft report appear in a primary?

Verdict: partly. Item 6 cannot be checked, and two statements in items 1 and 3 are not in any primary.

I looked in run.log, dry1-run.log, diff.patch (the README and the files), spec-p3.md and brief.txt.

Found in a primary:

- **Item 1:** 01d0893 / 01d08930bc1b..., ab76df2, afbd524d... and 6e2a753a... (brief item 1; run.log lines 390 and 397 to 400).
- **Item 2:**
  - a199c2de... (run.log line 11).
  - b537bc7c... and e29641e1... (README table; I hashed both).
  - The start times 18:38:05Z and 18:39:56Z.
  - 890 lines; 134, 0, 0, exit 0.
  - The description of how the logs differ.
- **Item 3:**
  - 64 entries; PASS, 46 ok (46 "ok " lines).
  - 8 of 8 yes.
  - The privacy scan: 1 commit, 0 findings.
  - No cargo, no PowerShell.
- **Item 4:** every figure (run.log lines 647 and 648), the recount, and the control.
- **Item 5:** 13 files (12 in the diff plus independent-check-1.md, as the brief explains); the 9b7b0c4e... hash.
- **Item 6:** the references to spec items: R84's 12 pre cases, R85, R41, R66, R67, R71, R72 and F 10.

Not in any primary:

- **Item 1:** "each hashed before the commit". The logs show the hashes checked at HEAD, after the commit (run.log lines 397 and 399). No log shows a check before the commit.
- **Item 3:** "Outside the driver: scripts/check.sh --only hygiene on the staged record: PASS hygiene." No log or file I was given holds this line.
- **Item 6 cannot be checked.** The design note is outside what I was given. I cannot check:
  - its sha256 ace919c3ecb4cdb579a924c74011b1df9f6e172d5cd76f3b1588361cb3e022c7;
  - "10 of 12";
  - B4, the one-ulp PMT difference, and E41;
  - "Excel's two doubles on host and i686";
  - 2^-50.09, 2^-46.40 and 2^-44.00;
  - "ruling O 2's 3 Excel-written corpus cells";
  - "137 workbooks";
  - the request for a Windows parse-only check.

  Only the case names and the 12 come from the spec.
