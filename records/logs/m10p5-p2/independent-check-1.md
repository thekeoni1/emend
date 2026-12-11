# M10 part 5 P2: independent check 1

A fresh subagent given only the spec copy with rulings D to F, the diff
41f61e4..9ff0c89, the record as drafted (README, gate.log and the other files
here), the two set-aside logs and the draft report, read-only. Its answer
follows verbatim, extracted from its transcript; the answer's sha256 is
0b372ed7587d9c16f778b09df3c7f5223480557882cf1a0b5ec1ba6594a971d6.

---

**Q1. Does the diff do what the spec says, and nothing else? YES, with two minor notes.**

- **Generator** (tools/excel-set): it is a workspace tool with `publish = false` and adds no crate; Cargo.lock gains only its own entry. Each input is built through emend calls. The three substituted inputs (Arial 10, Aptos Narrow 11, and case 9 History) go through `replace_part`. `substitute` refuses a "from" text that does not occur exactly once. The test `each_substitution_changes_its_text_and_nothing_else` covers ruling C 1, and `two_generations_are_byte_identical` covers point 3. There is no hand-made fixture. Cases 1a to 1c, 2, 3a to 3d, 4, the three 5-8 workbooks and 9 match the case list.
- **Manifest**: it has 8 columns and a `built` column. Only the aptos, arial and case 9 rows are marked `substitution`, which matches ruling C 2. It contains no quote character (grep counts 0 for both quote kinds), as ruling D 1 requires. In all 3 workbooks that have widths, every width row comes before the first cell row (rows 137/138, 217/218 and 297/298), as ruling D 2 requires.
- **Opener**: the change is purely additive and selected by `-Mode`, so the open mode is unchanged. Workbooks are opened read-only with alerts on. Alerts are off only around `Make-Edit` and then on again. It closes with `Close($false)` and never saves, which matches ruling C 3. It reads the manifest and holds no case of its own. Its results carry the point 5 columns plus file and message.
- **Comparison**: it reports equal or differs per item, and stored minus fitted width per column. It also has two operational outcomes, `missing` and `error`. These go slightly beyond "equal or differs", but they do not classify differences. Its test has 19 checks.
- **Checklist**: 24 lines to fill. It covers hyperlinks, charts, number signs with the F1 negative-date exception, and removed-sheet error values, plus one line for a repair prompt.
- **Doc commits**: they change specs/0058 (ruling B, the P1 verification, the brief, ruling C) and one ROADMAP row.
- **Note 1**: case 5 uses Verdana to stand in for DejaVu Sans. The spec does not name the Windows-side fonts. This is a choice that ruling D 1 accepted by reading the generator's structure.
- **Note 2**: the ps1 `param()` must be the first statement after the header comments. The parse check passing supports that it is.

**Q2. Do the logs contain every line the spec requires? YES.**

- **Point 7**, by gate.log line:
  - gate PASS: 573
  - generator tests: 590
  - two generations: 690
  - LibreOffice, 13 ok: 1383 (control 1386)
  - untouched entries identical, one line per output (13 in all): 772, 818, 864, 924, 963, 1007, 1046, 1088, 1133, 1202, 1271, 1340, 1374 (control 1376)
  - stage exactly listed: 1417
  - zip bytes and sha256: 1456
  - text scans over all six script/tool files and the stage's manifest and checklist: 1458 to 1465
  - "the opener cannot be run here": 440
- **Ruling C 2**: line 700 has it, and the README says so.
- **Ruling D 2**: the README states it, and manifest-order.txt shows it.
- **Ruling D 3**: parse-check.txt has "parse errors: 0", a control with 3 errors, and the opener's sha256. It names `scripts/excel-check-open.ps1`, which is a repository-relative name, not an absolute path.
- **Ruling E 1**: the README names the cause, and the partial log bears out what it says (562 lines, 32 lines ending "as-expected", 0 ": no", no FINDING result line, last line `$ CARGO_TARGET_DIR=<target-root> scripts/check.sh`).
- **Ruling F 2**: pre-run.txt shows 39.
- **Ruling F 3**: the fix is named beside both earlier runs.

**Q3. Does every number and quoted string appear in a primary? PARTLY.**

Verified:
- **Every sha256 against its file**: gate.log a7c223db, driver 905a9c64, manifest 43f90e5c, checklist 5eb23010, parse-check 41afb1a5, manifest-order.py 37fcec8b and .txt aeec195b, pre-run 87e8fe27, remove .sh cd3cf1a3 and .log 2c7ac348, interrupted log 4ec2056a, wrong-corpus log 305438df. The stage's manifest.tsv and checklist.txt hashes printed in gate.log also equal the committed copies.
- **Every cited gate.log line holds the quoted text**: 2, 11, 433, 444, 450, 573, 590, 617, 638, 690, 700, 717 to 723, 726, 1374, 1383, 1417, 1444, 1447, 1448, 1454, 1456, 1474, 1478, 1479, 1481, 1483 to 1487.
- **Counts**:
  - logged run: 107 lines ending "as-expected", 5 of them controls (lines 533, 1376, 1386, 1449, 1469), 0 ending ": no"
  - interrupted run: 32 and 0
  - wrong-corpus run: 106 lines ending "as-expected", 1 not (line 1447, which printed 2); times 17:15:54Z and 17:25:57Z
  - manifest: 353 items; cell 254, width 72
  - 3550105770 bytes, 218G and 39 match their files
  - the commit subjects for 30108d0, 08cabe4, bf9a956 and 9ff0c89 match gate.log
- "FINDING lines: 0" holds. The other FINDING hits are inside the driver's print of itself.

Gaps and disagreements:
1. The README says each of the 13 outputs was checked "(line 1374)". Line 1374 is only c09's line. The 13 per-output lines are the list given under Q2 above. The README should cite 772 to 1374.
2. The opener's sha256 684deed7 (parse-check.txt, README) appears in no primary here. gate.log excludes the opener from its hash listing and only checks that it equals HEAD's copy, and the diff carries git blob ids, not sha256.
3. The base commit's subject "M10 part 5 P1 record: gate log, driver, sheet name counts, size record, check" appears in no primary here.
4. These rest only on the implementing session's account:
   - parse-check's time 02:23:01Z and its "20 seconds before" claim; the 20 seconds is consistent with 02:23:21Z
   - "the maintainer confirmed that removal" (twice)
   - the move of the stage and zip into `superseded-2026-12-11`
   - the maintainer making the mount shared and the keepalive being started at the maintainer's instruction
5. "9ff0c89 is the commit that last touched it" is supported by the diff only within 41f61e4..9ff0c89. That is enough for this claim.
6. The report draft's figures all trace to the files above, apart from item 2's kind.
