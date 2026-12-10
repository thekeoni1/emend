# Milestone 10 part 3 P3: LibreOffice's comparison of a sheet's rename and removal

Spec: `specs/0056-reference-repair-sheets.md`, "P3: the brief's points"
and "Acceptance", with planning's ruling G on P3, written at the end of
the spec (committed in 3e469d3), and planning's ruling H, the word for
this logged run, given in planning's message of 2026-12-09, which goes
into the spec after this record commit.

| Role | Commit | Subject |
|---|---|---|
| base | ab05c0c | M10 part 3 P2 record: gate log, driver, corpus outputs, size record, check |
| doc | d1fb239 | M10 part 3 P3: commit planning docs (0056 ruling F, P2 verification, P3 points; ROADMAP) |
| code | d776e33 | M10 part 3 P3: LibreOffice's comparison of a rename and a removal |
| docs | ef1b1c0 | M10 part 3 P3: README and crate documents for a sheet's rename and removal |
| fix | 5e67d63 | M10 part 3 P3: the sheet comparison keeps refusal messages in a file |
| doc, ruling G | 3e469d3 | M10 part 3 P3: commit planning docs (0056 ruling G) |
| docs, ruling G 3 | 034921a | M10 part 3 P3: ruling G 3, the README names the texts compared |
| tool, ruling G 6 | 2e1090a | M10 part 3 P3: ruling G 6, series naming the new name |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line, the seven commits and their files, the gate, the refs and repair tests and the survey's tests on both targets, the crate's tests in five feature sets, clippy and doc in five feature sets, `scripts/msrv.sh`, the size figures, the LibreOffice comparison (the sample, emend's edits, LibreOffice's edits, the open check of emend's outputs, the comparison and its controls), the text scans, the email scan of the driver's own text, the privacy range scan, the tree clean at the end, the refusal-message scan, the null-byte scan | c53ef7b1088af42ec93620910937fe7242fb1a2b537eb70dda223b1ee243ce03 |
| m10p3-p3-verify.sh | the driver as run | 943d2ab5bf11e45ba69fb46b4c6d017fd69af5f15f8a84dd765ad88a4acc9c9d |
| comparison.txt | the comparison's stdout: per member and edit each key's count, the totals per group and edit, the list lines of the generated members, the summary | 7cd633627a6ddaa2ba2b47ea82312be3fc2677e0d500f42807455cb1936b53e4 |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | d5ec9c5a6050e4945167f01e622f773c6cfb13c7f1706d4bdc22af2eb6b17c25 |

The close-out wrote line 16 of `independent-check-1.md`, the checker's
directory, with `<home>` for the home directory (ruling I 2), so the
file's sha256 is no longer the table's
d5ec9c5a6050e4945167f01e622f773c6cfb13c7f1706d4bdc22af2eb6b17c25 (the
record commit 6994fb0) but
f7a94010d8640d86a74cfb864e9a2d74b37d2501fc2cbc94f924a636b02afedf.

The size record this phase adds is
`records/size-m10p3-2026-12-10-2e1090a.md`.

gate.log was written by one logged run on
2e1090a from 2026-12-10T04:09:35Z to 04:24:01Z (lines 2 and 16461),
"script exit status: 0" (line 16463). It prints the driver as run, with
its sha256 (line 11), the same as the file `m10p3-p3-verify.sh` here.
comparison.txt is the comparison's own output, printed in gate.log after
its command at line 10479. Of its 5562 lines, 4662 are a corpus member's
(an id, an edit, a key and a count), 643 a generated member's (13 of
them list lines), 256 totals and 1 summary. Kept on disk under the run
directory and never committed: the generated and kept workbooks, emend's
and LibreOffice's outputs, the plan (which names the corpus files), the
refusals file and the list of its messages.

## What P3 did

`ref-survey` gains three modes on part 2's route:

- `--lo-sheets-generate` writes part 2's four generated workbooks and
  `gen-sheet`, a fictional workbook whose second sheet holds formulas, a
  hyperlink and a chart with two series naming the first sheet, with a
  defined name on the first sheet.
- `--lo-sheets-prepare` picks part 2's sample (the sheet part 2's sample
  chose per member) and writes emend's two outputs per member with the
  repair on: the sheet renamed to the fixed fictional name, and the
  sheet removed. A removal the core refuses is counted and skipped; its
  message goes to a file under the run directory and is never printed.
- `--lo-sheets-compare` compares each pair: part 2's lists (cell
  formulas, defined names, rule formulas) with part 2's normalisation,
  each hyperlink location as a place of its own, and each side's chart
  series formulas as a list. Every difference is a count under a key the
  tool tests; a count whose key the mode does not print is counted as
  `unlisted_key`.

`tools/ref-survey/lo/Repair.xba` gains the edits `rename` (to the same
fixed name) and `remove`; `tools/ref-survey/lo/run.sh` runs them and
skips an edit emend refused. As in part 2, a protected sheet with no
password is unprotected on LibreOffice's side only.

The route: the pinned image `localhost/emend-lo:25.2.3-2-deb13u6`,
`podman --network=none`, no pull, no install, no elevation.

The read-only finding. LibreOffice opens a file on the container's
read-only input mount read-only, and in a read-only document a sheet's
name stays as it was after `setName`, with no error. A first trial's
rename did nothing on LibreOffice's side. `run.sh` now copies the input
to `/tmp/work` in the container for a rename or a removal and opens that
copy. Part 2's insertion and deletion build the command they built
before (gate.log line 918, checked against the runner at ab05c0c with a
control). Planning accepted this (ruling G 4).

In the crate: `remove_qualifiers`, which has no caller but the tests, is
compiled for tests alone (ruling G 1), and the documentation of
`hyperlinks_left` says a removal also counts a location that cannot be
read. The README and `set_reference_repair`'s documentation describe the
sheet repair and its limits.

## The sample

39 corpus workbooks and 5 generated ones (gate.log lines 10292 and
10293); 42 members, 2 corpus workbooks with no sample (lines 10294 and
10295). The corpus members are part 2's sample's (line 10304). Of the 84
edits emend wrote 69 and refused 15, all removals, all at the call
(lines 10307 and 10310); every refusal's message is one the core gave
before P3 (line 10311). LibreOffice wrote every edit emend wrote and
skipped every edit emend refused (lines 10471 and 10472), with no stderr
line other than the image's javaldx warning (line 10473). LibreOffice
opened every emend output: "opened 69 ok 69 fail 0 error 0" (line 10476).

## The comparison's totals

Per group and edit, every key not listed is 0 (gate.log lines 16051 to
16143). Every pair written was compared (line 16046), no count fell
under an unlisted key (line 16048) and no output was unreadable (line
16049).

Corpus, rename (lines 16076 to 16107): 37 pairs compared, sheets in the
same order in all 37. Texts compared 263773, equal 263757, differing 16.
- The 16 are `kind_qualifier`: emend's side alone names the new name, in
  a hyperlink location (`kind_qualifier_link` 16), where LibreOffice's
  qualifier names a sheet its workbook does not hold
  (`kind_qualifier_lo_absent` 16).
- Hyperlink locations naming the new name: emend 18 (`link_emend_new`),
  LibreOffice 0. Locations on emend's side alone 21, LibreOffice writing
  none on that sheet (`cause_emend_link_lo_none_on_sheet` 21).
- On one side alone: 580, the 21 hyperlink locations above and 559
  more. A name on emend's side 1
  (`cause_emend_name_fewer_in_lo` 1); cells on LibreOffice's side 40
  (`cause_lo_cell_emend_boolean` 40); rules on LibreOffice's side 518
  (`cause_lo_rule_second_no_ref` 44, `cause_lo_rule_emend_rule_no_formula`
  468, `cause_lo_rule_sqref_absent` 6). These are part 2's causes.
- Chart series: emend 95, LibreOffice 106, equal 78; on emend's side
  alone 17, on LibreOffice's 28, all naming sheets their workbooks hold.
  Series naming the new name: 25 on each side, 0 on either side alone
  (ruling G 6, answered by ruling H 1).

Corpus, removal (lines 16051 to 16075): 25 pairs compared, 12 skipped
(emend refused), sheets in the same order in all 25. Texts compared
2403, equal 2232, differing 171, all `kind_removed_kept`: LibreOffice
writes `#REF!` for the whole reference where emend writes `#REF!`
followed by the reference.
- Hyperlink locations on emend's side alone 21
  (`cause_emend_link_lo_none_on_sheet` 21).
- On one side alone: 522, the 21 hyperlink locations above and 501
  more. A name on emend's side 1
  (`cause_emend_name_fewer_in_lo` 1); rules on LibreOffice's side 500
  (`cause_lo_rule_second_no_ref` 44, `cause_lo_rule_emend_rule_no_formula`
  456).
- Chart series: emend 71, LibreOffice 79, equal 53; on emend's side alone
  18 (one naming a sheet the workbook does not hold, 17 naming sheets it
  holds), on LibreOffice's side alone 26, all naming sheets it holds.

Generated, rename (lines 16126 to 16142): 5 pairs; texts compared 24,
all equal. On one side alone 3: two empty validation slots on
LibreOffice's side (`cause_lo_rule_second_no_ref` 2) and gen-sheet's
hyperlink on emend's side (`cause_emend_link_lo_none_on_sheet` 1).
Series: 2 on each side, equal 2, both naming the new name on each side.

Generated, removal (lines 16108 to 16125): 2 pairs, 3 skipped
(gen-full, gen-rule and gen-shared, whose removal emend refused).
Texts compared 9, equal 1, differing 8, all
`kind_removed_kept`; gen-sheet's hyperlink on emend's side alone (1).
gen-sheet's two series: emend's name the removed sheet
(`series_emend_only_dangling` 2), LibreOffice's name the sheet that
remains (`series_lo_only_present` 2).

comparison.txt holds 13 list lines for the generated members: the 8
differing texts, the 4 places on one side alone, and gen-sheet's two
series lists on a removal, each with its place and both sides'
references.

Planning's ruling G 5 reads these as findings on the comparison, none of
them a change to emend.

## What goes to part 5

Excel is the measure for each of these:

- hyperlink locations on a rename: emend rewrites them (decision 1);
  LibreOffice keeps the old name or does not write the location back;
- the whole `#REF!` on a removal: LibreOffice writes it for the whole
  reference, emend writes `#REF!` in the qualifier's place (decision 2);
- chart series on a removal: LibreOffice points them at a sheet that
  remains; emend leaves them as written and counts the chart part;
- the quoting style of the new name (ruling A 1);
- what Excel writes for a qualified name on a removal (ruling A 2);
- the rule and cell texts on one side alone, which have part 2's causes
  (ruling G 5).

## The dry runs before it, and why two

Their logs are not part of this record and are never committed.

The two earlier drivers are kept under the phase's build directory as
`m10p3-p3-verify-ad56e97f.sh` and `m10p3-p3-verify-a70fbac0.sh`.

- d1, on 5e67d63 with the driver at sha256
  ad56e97fd8710a7e630e442090a903ec6e9486a3cc6b4b4220dd75409dd3b681:
  "no", 173 as expected, 2 not, 0 FINDING. Both were the driver's own
  checks: a documentation phrase read across a line break, and a count
  of lines where a sum of totals was meant. The fixed driver was sha256
  a70fbac0ef010195c199f8fa5d09c79c7fdc406d4620ae47c174e9e272339395.
  Planning's ruling G accepted both fixes and asked for the README's
  wording (G 3) and the series counts (G 6): commits 3e469d3, 034921a,
  2e1090a.
- d2, on 2e1090a with the driver at sha256
  943d2ab5bf11e45ba69fb46b4c6d017fd69af5f15f8a84dd765ad88a4acc9c9d (the
  fixes, the three new commits in the chain, the survey's 25 tests):
  "yes", 185 as expected, 0 not, 0 FINDING. Planning gave the word
  (ruling H) on it; the logged run used the same driver unchanged.

## Rulings G and H

- G 1: `remove_qualifiers` is compiled for tests alone, with no
  allowance.
- G 2: the two driver fixes are accepted.
- G 3: the README says "texts compared" and names what they are.
- G 4: the runner's copy to a writable path is accepted.
- G 5: the comparison's differences are findings for part 5, none a
  change to emend.
- G 6: the series naming the new name are counted.
- G 7: the other decisions listed at P3's stop are accepted.
Ruling H is quoted from planning's message; the spec carries it after
this record commit.

- H 1: G 6 is answered: the rename's series agree; the series on one
  side alone are LibreOffice's writing of chart parts and no finding
  against emend.
- H 2: one logged run with the driver unchanged; this record.

## Limits

- The comparison reads chart series from `xl/charts/chart<n>.xml`
  outside `extLst`, each side's own; it pairs series by text, not by
  chart.
- Hyperlink locations are compared in the sheet modes alone; part 2's
  modes are unchanged.
- Excel's own behaviour on these edits is part 5's comparison.

## gate.log

"gate log checks all as expected: yes" (line 16462), "FINDING lines: 0"
(line 16459), "checks and controls not as expected: 0" (line 16460): 185
checks as expected, 40 of them controls.

- The commits: "each of the seven has one parent" (line 841); "ruling G
  6's tool commit is HEAD" (line 842); the tree clean at the start (line
  844) and at the end (line 16440).
- The gate: PASS for each of its nine steps (line 1115).
- The survey's tests: 25 on the host and on i686 (lines 1270 and 1422).
- The crate's tests by feature set: none 545, refs 598, rowcol 647,
  refs-rowcol 742, all 1342 (lines 5390 and 5391).
- `scripts/msrv.sh`: "PASS msrv 1.89" (line 10042), its eight commands
  as expected (line 10045).
- The sizes: the format probe 989480 and the budget 456264 (lines 10172
  and 10173).
- The scans: no address in the driver's text (line 16429); "privacy: 7
  commit(s), 3238 blob(s) scanned, 0 finding(s)" (line 16434); no
  refusal message in the log or under the run's gate directory (line
  16449); no null-byte warning (line 16455).

## The independent check

`independent-check-1.md` holds its answer verbatim: 1 partly (mostly
yes), 2 yes with two notes, 3 partly.

After the check, this README was changed where the answer's third
section found a figure or wording that disagreed or could not be traced:
- the 13 list lines are named for what they are;
- the three skipped generated members are named, without "one-sheet";
- each one-side total names the hyperlink locations it includes;
- "What goes to part 5" gains ruling G 5's fourth item;
- ruling H is marked as quoted from planning's message, and the earlier
  drivers' copies are named.

Not changed, for planning: the answer's points 1 (a) (the spec's P2
verification and the P3 brief differ on where the unreadable-location
note goes; the brief's place, the field's documentation, was followed),
1 (d) (the documentation of `compare_with` in the survey calls
`kind_qualifier_lo_absent` the old name, where the code tests only that
LibreOffice's workbook does not hold the sheet; a code change needs a new
run) and 1 (e). Points 1 (b) and 1 (c) rest on documentation outside the
diff: `qualifiers_renamed` counts only qualifiers whose bytes changed
(P2's field documentation), and `sheet_range_references` counts every
sheet-range reference on a rename and a removal (P2's decision 7).
