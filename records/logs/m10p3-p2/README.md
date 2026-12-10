# Milestone 10 part 3 P2: the write for a sheet's rename and removal

Spec: `specs/0056-reference-repair-sheets.md`, "The one-edit rule",
"Where a rename is applied", "The rule on a removal", "Unreadable
formulas", "The report", "Acceptance" (second and third bullets and the
size bullet) and "P2: the brief's points", with planning's rulings D and
E on P2, written at the end of the spec (committed in 86590a1 and
7e0a7ea), and planning's ruling F, the word for this logged run, which
goes into the spec after this record commit.

| Role | Commit | Subject |
|---|---|---|
| base | 093b745 | M10 part 3 P1 record: gate log, driver, size record, check |
| doc | be8b540 | M10 part 3 P2: commit planning docs (0056 ruling C, P1 verification, P2 points; ROADMAP) |
| code | 4c20ba0 | M10 part 3 P2: the write for a sheet's rename and removal |
| doc, ruling D | 86590a1 | M10 part 3 P2: commit planning docs (0056 ruling D) |
| fix, ruling D | b90e2f8 | M10 part 3 P2: ruling D, the survey's sheet runs |
| doc, ruling E | 7e0a7ea | M10 part 3 P2: commit planning docs (0056 ruling E) |
| fix, ruling E | 63a5d3d | M10 part 3 P2: ruling E, refusal messages to a file of their own |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line, the six commits and their files, the gate, the refs and repair tests and the survey's tests on both targets, the crate's tests in five feature sets, clippy and doc in five feature sets, `scripts/msrv.sh`, the size figures, the two corpus runs, the fidelity harness over their outputs, LibreOffice's opening of the removal outputs, the text scans, the privacy range scan, the tree clean at the end, the refusal-message scan, the null-byte scan | a440848dfbdb53d19654de3b7abb2bbd40a45a31610b72a1713b2894fa08a895 |
| m10p3-p2-verify.sh | the driver as run | 62c76851dd075e840bd3114d8e3b05add90485bc35588734b193c5bbd544acf7 |
| rename.txt | the rename round trip's stdout: per workbook id each key's count, the totals, the refusals per place, the summary | df643a0ac230906e08a3951f37d928856515ccc16162518c835c9f3635ff42dd |
| removal.txt | the removal run's stdout, in the same form | f57f9b1c65e3a50ab12eadf7f991d105305b7c11dd5fc6e74e8fbf362bc6e3af |
| independent-check-1.md | the independent check's answer, verbatim | 965a9eb17479410db9eed9b99050f0ea866c6eefe68a7127b900196794ee0eba |

The size record this phase adds is
`records/size-m10p3-2026-12-10-63a5d3d.md`.

gate.log was written by one logged run on
63a5d3db2697696fe0b6f0d6a4109a5349b62930 from 2026-12-10T02:11:25Z to
02:24:11Z (lines 2 and 11490), "script exit status: 0" (line 11492). It
prints the driver as run, with its sha256 (line 11), the same as the
file `m10p3-p2-verify.sh` here. rename.txt and removal.txt are the run's
own output files of the two runs, printed in gate.log after their commands
at lines 10138 and 10762; they hold workbook ids, keys and counts and
nothing else (1170 lines, each of three tab-separated fields). Kept on
disk under the run directory and never committed: the kept workbooks,
the harness outputs, the LibreOffice outputs, the two refusals files and
the list of their messages.

## What P2 built

With the reference repair on (`Package::set_reference_repair`, the
features `rowcol` and `refs` together), `rename_sheet` and
`remove_sheet` now repair the workbook's references to the sheet:

- The write runs every worksheet that stays through part 2's
  repair-only pass with the sheet rule of P1: cell formulas, array and
  shared masters and members, conditional-format and validation
  formulas, and on a rename each hyperlink `location` the lexer reads as
  one reference. Then the defined names, then on a rename each chart
  part's `c:f` and each pivot cache definition's `worksheetSource`
  `sheet`, rewritten in place: every other byte of the part is the
  input's.
- A rename sets no `fullCalcOnLoad`; a removal that changed a formula
  does, as part 2's shift does.
- The one-edit rule widens: with the switch on, a rename or removal is
  the one edit of its write. The message is "reference repair takes one
  insertion, deletion, rename or removal and no other edit per write",
  raised at the call and at the write.
- `RepairReport` gains six counts: `qualifiers_renamed`,
  `qualifiers_removed`, `chart_formulas_changed`,
  `pivot_sources_changed`, `hyperlinks_changed`, `hyperlinks_left`.
- `refs::repair` gains the counting siblings of the two rules (ruling A
  6) and the test a hyperlink location takes; the P1 check's test notes
  are added. Sixteen fixture tests in `package::tests::repair::sheets`,
  on generated workbooks.
- `ref-survey` gains `--rename-round-trip` and `--removal` for the
  corpus runs, with `--compare` and `--check` sub-modes for the driver's
  controls on planted workbooks.

Feature sets: the sheet repair is compiled under `rowcol` and `refs`
together, where the switch and part 2's repair live. A build with `refs`
alone has the lexer and the rules and repairs nothing. With `refs` off,
or the switch off, every existing test passes and the format probe and
the budget are unchanged.

## The decisions the spec did not state

Planning accepted all fourteen (ruling E 2):

1. The feature sets above.
2. A rename to the same bytes repairs nothing.
3. A removal drops the defined names scoped to the removed sheet unread,
   so they cannot refuse; the names that stay have their `localSheetId`
   remapped.
4. No shared group is unshared for a sheet edit.
5. A removal's chart count reuses `chart_parts`, counted by
   `write_to_reporting` alone; a chart the removal removes is not
   counted. `write_to` reads chart and pivot parts on a rename.
6. `hyperlinks_left` counts, on a removal, every location naming the
   sheet; on a rename, a location naming it that is not read as one
   reference, or that cannot be read or unescaped.
7. `sheet_range_references` counts every sheet-range reference, as part
   2 counts them; `references_changed` and `references_removed` stay 0
   for a sheet edit.
8. The one-edit rule at the call (anything recorded) and at the write
   (a footprint of what the call recorded); a move recorded after a
   rename or removal is refused at the write.
9. The pivot source matches without regard to ASCII case; a changed
   attribute keeps the input's quote character and escaping.
10. No table row in which the lexer's test alone decides can exist; a
    comment in `refs/repair/tests.rs` says why.
11. The survey's two sub-modes for the controls.
12. The per-workbook lines print ids, keys and counts alone.
13. The README's line on the one-edit message is left for P3.
14. Recorded's emptiness test for a shift keeps its own field list in
    full; the removal's subset is a separate function under `rowcol`
    and `refs`, so the format probe stays 989480.

## The dry runs before it, and why three

Their logs are not part of this record and are never committed.

- d1, on b90e2f8 with the driver at sha256
  12ddcc303595d2c2b0ac7c95cfc94fcd050cd83f726f76a3ef0d9f7e93ea4ea5:
  "no", 2 checks not as expected, both the driver's own count of the
  sheets module's tests (17 expected, 16 there). The fix was the
  constant; one printed note was re-pointed at `package.rs`.
- d2, with the driver at sha256
  ca6d3d654158499ea4001e3dd06b0eab8f1aab2536bcbbbeb8fd17925d8b51a8:
  "yes", 176 as expected, 0 not, 0 FINDING. Its log printed the
  refusals' messages, as ruling D 2 allowed; planning's ruling E 1 found
  that a message of the name rules says which name it refuses, a corpus
  sheet's name, and moved the messages to a file of their own: doc
  7e0a7ea, fix 63a5d3d.
- d3, on 63a5d3d with the driver at sha256
  62c76851dd075e840bd3114d8e3b05add90485bc35588734b193c5bbd544acf7:
  "yes", 191 as expected, 0 not, 0 FINDING. Planning gave the word
  (ruling F) on the driver's diff against d2's; the logged run used the
  same driver unchanged.

## Rulings D and E

- D 1: a text that differs from the input only in the ASCII case of the
  renamed sheet's name is counted apart as case only, printed, no
  failure. The driver checks equal + quoting only + case only = texts
  compared and no other difference.
- D 2: a sheet the core will not rename back, its own name being one the
  core refuses as a new name, is counted as refused at the second call,
  printed, no failure; tried = written + refused first + refused second,
  and every refusal's message is one the core gave before this part.
- E 1: no refusal's message goes into the log. The survey writes them to
  a file under the run directory that the driver reads and never prints;
  the log prints per place the count and the check that every message
  stands in the core's source at 797163c. The log, and every file under
  the run's gate directory, is scanned for the messages and holds none
  (line 11478).

## The corpus totals

39 workbooks, no other file (gate.log line 10747).

- The rename round trip (each sheet renamed to a fixed fictional name
  that needs quotes and holds an apostrophe, then back; line 10750):
  tried 112, written 111, refused at the first call 0, at the second 1;
  texts compared 277379, equal 277371, quoting only 0, case only 8,
  other 0; qualifiers renamed 892, chart formulas 90, pivot sources 1,
  hyperlinks changed 64, left 0. The fidelity harness over the 112 first
  outputs: every entry the rename did not touch identical, none added or
  dropped (line 10759).
- The removal run (each sheet removed; line 11333): tried 112, written
  99, refused at the call 13, at the write 0; texts read 12859, lost 0,
  none naming the removed sheet; qualifiers removed 722, formulas
  changed 491, chart parts 7, hyperlinks left 58. The harness over the
  99 outputs: no entry added, none changed outside the workbook, the
  worksheets, the content types and the workbook's relationships (line
  11342); the entries dropped are the removed sheet's own.
- LibreOffice, the pinned image, `--network=none`: "opened 99 ok 99 fail
  0 error 0" (line 11448).

## Limits

- A hyperlink location that does not read as one reference is left on a
  rename and counted in `hyperlinks_left`; on a removal every location
  naming the sheet is left and counted.
- A cached copy of the sheet's name elsewhere in a chart part is left,
  as point 3 of the spec says.
- The way back of a rename writes the sheet's own case, not the input's,
  where a location named it in another case (ruling D 1; 8 hyperlink
  locations in two workbooks).
- The core refuses to give a sheet back a name it accepts on reading,
  recorded by ruling D 2 as a finding for a later part.
- Excel's own behaviour on these edits is part 5's comparison.

## gate.log

"gate log checks all as expected: yes" (line 11491), "FINDING lines: 0"
(line 11488), "checks and controls not as expected: 0" (line 11489): 191
checks as expected, 45 of them controls.

- The environment: lines 861, 864 and 868.
- The commits: "each of the six has one parent" (line 900); "ruling E's
  fix commit is HEAD" (line 901); the tree clean at the start (line
  903).
- The P2 doc commit: numstat (line 912) and the two blobs' sha256 the
  brief's (line 924). The code commit names its ten files alone (line
  953); Cargo.lock and every Cargo.toml unchanged (line 955); the
  widened message once (line 965), the narrow one nowhere (line 967);
  the six new counts (line 975); the gating, printed (line 981); quick-xml
  and zip alone, no default feature (line 999). Ruling D's doc commit
  (lines 1027 to 1032) and fix (line 1039); ruling E's doc commit (lines
  1043 to 1048) and fix (line 1057); no gate file changed (line 1061).
- The gate: nine PASS (line 1078).
- The refs tests: 51, each named test ok, P2's two among them, on the
  host (lines 1142 to 1144) and i686 (lines 1290 to 1292). The repair
  tests: 44, each named test ok, the sheets module's 16 among them, on
  the host (lines 1198 to 1200) and i686 (lines 1346 to 1348). The
  survey's: 19 on both (lines 1229 and 1377).
- The crate's tests by feature set: none 545, refs 598, rowcol 647,
  refs and rowcol 742, every feature 1342 (lines 5346 and 5347); i686
  with refs and rowcol as many as the host (line 6107).
- clippy and doc with `-D warnings` in five feature sets and clippy over
  the survey, each exit 0 (lines 6111 to 6151).
- `scripts/msrv.sh`: PASS msrv 1.89 and the eight commands' counts
  (lines 10000 and 10001).
- The size: lines 10123 to 10129, recorded in
  `records/size-m10p3-2026-12-10-63a5d3d.md`.
- The corpus runs: lines 10136 to 11343 as above; LibreOffice lines
  11446 and 11449.
- The text scans over the six messages and the range's 12 files (line
  11455): no non-ASCII byte, no U+2014 (lines 11456 and 11457). The
  privacy range scan: "privacy: 6 commit(s), 3231 blob(s) scanned, 0
  finding(s)" (line 11463).
- The tree clean at the end and HEAD still the code commit (lines 11469
  and 11470); the refusal-message scan (lines 11476 and 11478); the
  null-byte scan (line 11484).
- The "1 ignored" in the crate's test results is the existing
  `archive::tests::zip64_replace_in_an_archive_over_4_gib`, ignored by
  design.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots `<target-root>`, `<run>`, `<phase>`, `<repo>`, `<corpus>` and
`<home>` are declared in the log's first lines. The driver checks its 34
tools with `command -v` (line 10).

## Outside the run's checks

The record files (this README, the size record, rename.txt, removal.txt
and independent-check-1.md) are not read by gate.log's scans, which ran
before they existed; they are read by the hygiene step, the privacy
scan's email pattern, the ASCII and U+2014 greps and a grep of the
refusals' messages before the record commit, and by the privacy range
scan after it.

## Independent check

The answer of a fresh subagent given only the spec, the diff
093b745..63a5d3d, this README in draft, gate.log, rename.txt and
removal.txt is committed verbatim as `independent-check-1.md`.

The check read this README and the size record in draft. Its answers:
question 1 YES, question 2 YES, question 3 PARTLY. After its answer only
the answer's sha256 in the files table and this paragraph were added;
nothing else changed. Its notes and disagreements stand in its answer and
are not acted on in this record: decision 6 leaves out that a removal
also counts a location it cannot read; `remove_qualifiers` keeps its
narrower dead-code allow; the 8 case-only texts called hyperlink
locations with no primary (the key covers every compared kind); the dry
runs' hashes and counts with no primary among its files; "at 797163c"
said of both runs where the log says it of the rename's; "the removed
sheet's own" where the dropped entries include the calculation chain;
the 39 workbooks cited at the wrong line; the size record's statement of
the probe's calls with no primary but the driver's text; and this
paragraph's list of its files leaving out the size record, which it was
given.
