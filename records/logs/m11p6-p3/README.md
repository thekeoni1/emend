# Milestone 11 part 6 P3: round 1 of the Excel check, as it came back

Spec: `specs/0066-excel-check-and-release-0-3-0.md`, "The maintainer's
check and the record (P3)", "P3: the maintainer's steps" and planning's
ruling F (committed in 01d0893). This directory is the record of round 1
(ruling F 11). The record `records/excel-check-m11-<utc-date>.md` is not
written now: it is assembled after round 2 and covers both rounds.

| Role | Commit | Subject |
|---|---|---|
| base (P2 record) | ab76df2 | M11 part 6 P2 record: run log, drivers, two dry runs, parse check, stage tables, check |
| doc (ruling F) | 01d0893 | M11 part 6 P3: commit planning docs (0066 ruling E, P2 verification, P3 steps, ruling F; ROADMAP) |

The subjects are pasted from `git log --format='%h %s'`. No code changed
in P3.

## Round 1

As ruling F item 1 states it: round 1 does not pass and is not a full
reading. Excel could not open the two large workbooks under automation:
every case of `functions` (448) and of `rules` (166) is an open-error, 614
of 1003. The checklist gives Excel's own words when the maintainer opened
them by hand: formula records removed from four sheets of the first (F06
t-ev, F12 t-aggregate, F14 t-criteria, F18 t-lookup) and six of the second
(R14, R16, R17, R28, R37, R86). The sheet names are planning's reading of
each workbook's part list against the part names Excel gave.

## Files

| File | What it holds | sha256 |
|---|---|---|
| results-read11.txt | brought back: the opener's results in mode `read11`, byte for byte | 65c88c90bfe62461c27ec6cb652cdbe1da29b6cda461df0df69a74220dd98926 |
| results-excel11.txt | brought back: the opener's results in mode `excel11`, byte for byte | b8bd1abc5b44bfeeb47e519ec7d44860439260fea029a9bd03b9d120311558f3 |
| cycles-read11.txt | brought back: the cycle cells Excel named in `read11`, byte for byte | 34e03d285176fe4f93982c8163fc8c7da0a38d4c91389cd2dc5905dfa0425e29 |
| cycles-excel11.txt | brought back: the cycle cells Excel named in `excel11`, byte for byte | 05256956ab564a52a5a89930e5a8b991aa5c807135ceb827deab8880e58a4dac |
| machine-read11.txt | brought back: the machine section of `read11`, byte for byte | 459f9811c5cbdb61dd39e917c753e90ff5753c3b8beda59f1317e1a0ee33d47c |
| machine-excel11.txt | brought back: the machine section of `excel11`, byte for byte | b0c4b97e600191d65849a32ade94d079c44c7d719347e53ef746a252b6d8b3bc |
| checklist-filled.txt | brought back: the checklist as the maintainer filled it, byte for byte | a9015184934600e2b53f658474660be53343f1ec9ccf85b95cdd02117059ff7f |
| rows-set11.txt | the comparison's rows file, mode `set11` with `--read11`, as the logged run wrote it | 9b7b0c4e7a2b056fb39a09c9109df7c72d1d7420020b8ff2ff290d63a0c1255b |
| run.log | the logged run at 01d0893 | e29641e13e9055869c366db81e80c2b479db86942d9f572307f6aa27c7370578 |
| dry1-run.log | the dry run at 01d0893 | b537bc7c6fbae00b064a910d929fe707895f0775074f0ea029538810a13c0642 |
| m11p6-p3-run.sh | the driver of both runs | a199c2de4b19e885666c9d00f395b7eeaa3318e06b80a69cef4060460739866a |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | named in the commit message |

The seven files brought back have the sha256 of ruling F's table. Six of
them end every line with CR LF; the checklist ends none with CR. The
workbooks and the zip are not committed. The values in the results,
cycles and rows files are of the generated, fictional set; the machine
files describe the Excel machine, and the checklist holds the
maintainer's own words.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots are declared in the log's first lines. The string `/home/` stands
only as the driver's text-check pattern (its one line and its copy in
each log), in this sentence, and in the check's answer, which quotes
this sentence's first text.

## Two runs

| Run | Log | Driver | Commit | Started (log line 2) | as expected | not | FINDING | exit |
|---|---|---|---|---|---|---|---|---|
| dry run 1 | dry1-run.log | a199c2de | 01d0893 | 2026-12-15T18:38:05Z | 134 | 0 | 0 | 0 |
| logged | run.log | a199c2de | 01d0893 | 2026-12-15T18:39:56Z | 134 | 0 | 0 | 0 |

The dry run wrote its copies under its run directory; the logged run wrote
them here. The two logs differ in the times, the line naming the
destination, and the status line the logged run's new directory gives.
The two rows files are the same bytes.

What the driver ran: git and sha256 over the doc commit and the stage, a
Python reading of the zip, the comparison's own test, `set11-controls`,
the comparison in mode `set11` from the tree at HEAD, awk counts over its
rows file, and `scripts/privacy.sh --range ab76df2..HEAD`. It ran no cargo
command and built nothing (no build is needed for a record of files
brought back), and it ran neither PowerShell nor the opener.

## What the log shows

- The doc commit 01d0893 on ab76df2: the two docs alone, each with the
  brief's sha256, named in the message by rule GN.
- The stage: its 64 zip entries the stage's files byte for byte, and
  beside them the seven files brought back and nothing else; each of the
  seven with ruling F's sha256 (a copy one byte longer is caught); the
  stage's tables the P2 record's copies, its two scripts the repository's
  at HEAD; the stage unchanged at the end.
- The comparison's test: PASS, 46 ok. `set11-controls`: eight controls,
  each yes.
- The comparison, as printed:

```
excel11 rows 1341; same_double 511, digits_15 125, same 9, differ_value 3, differ_kind 4, missing 2, error 614, not_calculated 5, control_differ 0, recalc_differ 0, pre_differ 25, array 0, refused 10, after_pre_differ 28, eye 5; gate 653
read11 rows 1003; same_double 360, digits_15 0, same 13, differ_value 0, differ_kind 0, missing 0, error 614, not_calculated 0, control_differ 0, recalc_differ 0, pre_differ 0, array 0, refused 11, after_pre_differ 0, eye 5; gate 0
```

  Each figure is checked against ruling F's, and the rows file recounted
  gives the same. A copy of `results-excel11.txt` with one number row
  removed fails the same figure checks.
- The error rows: in each source, `functions.xlsx` 448 and `rules.xlsx`
  166, each with the note "Unable to get the Open property of the
  Workbooks class".
- The 82 `excel11` rows outside the agreeing classes and the errors, and
  the 16 `read11` rows outside them, are printed in full.
- The privacy scan over ab76df2..HEAD: 1 commit, 0 findings.
