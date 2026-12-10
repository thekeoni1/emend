# Milestone 10 part 4 P3: the corpus comparison and the documents

Spec: `specs/0057-autofit.md`, "Planning verification of P2", "P3: the
brief's points", planning's ruling H (committed in a98e493) and ruling I
(906777e). Ruling I 3 is the word for this logged run: one dry run, and
if it ended all as expected with 0 findings, the logged run once without
another stop. The fourth dry run did.

| Role | Commit | Subject |
|---|---|---|
| base | 4524dee | M10 part 4 P2 record: gate log, driver, size record, check |
| doc, ruling G and the P3 points | 7f7af8d | M10 part 4 P3: commit planning docs (0057 ruling G, P2 verification, P3 points; ROADMAP) |
| tests, point 1 | a581863 | M10 part 4 P3: the three tests of P2's verification |
| tool and documents, points 2 to 4 and 6 | 240dfab | M10 part 4 P3: the corpus comparison tool and the documents |
| doc, ruling H | a98e493 | M10 part 4 P3: commit planning docs (0057 ruling H) |
| code, ruling H 2 | aefd5db | M10 part 4 P3: a cell whose value is empty is passed over (ruling H 2) |
| tool and documents, rulings H 3 and H 4 | 516a43b | M10 part 4 P3: what set each compared width; the comparison as it is |
| doc, ruling I | 906777e | M10 part 4 P3: commit planning docs (0057 ruling I) |
| size record and documents, ruling I 2 | 1a617da | M10 part 4 P3: size record at aefd5db; the documents cite it (ruling I 2) |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line; the eight commits and what each holds; the lock, emend's tree, the crate's manifest and width table unchanged, ref-survey's features; the gate; the autofit tests by name and count on both targets and the tools' tests; the whole suite; clippy and doc; `scripts/msrv.sh`; the size figures; the survey over the corpus again; the comparison of the bestFit columns; the corpus fit; the outputs on part 2's sample with the fidelity harness, the `<cols>`-alone check and LibreOffice's open check; the controls over fictional workbooks; the documents' figures against the run's; the text scans, the email scan, the privacy range scan, the tree at the end, the null-byte scan | dbfa5a64c118116e4242ac88881b96d751f9b236d9ccae6c3c58ffc536651674 |
| m10p4-p3-verify.sh | the driver as run | 0924b497aa1be577208b9a1678b8e92f75e3d0c68fa8ab0c53e4f71032ce471f |
| survey.txt | the survey's whole output over the corpus (point 5): 1498 lines of workbook ids, `total` or `summary`, keys and counts | ca3daee36e672df7b855122687c4bfa4df236915395992df5e7bd7a654c8e9f5 |
| compare.txt | `ref-survey --autofit-compare` over the corpus, as the log prints it (point 2) | 194973c1f580409989843df4ba53c117bab2447019f07469bb5fe17fcfe791fa |
| fit.txt | `ref-survey --autofit-fit` over the corpus, as the log prints it (point 3) | 735c442ed97e0d16eba5da39c2b92d37287df43e93000e1a6ddfe1106575e3cf |
| write.txt | `ref-survey --autofit-write` over the corpus, as the log prints it (point 4) | b2306fbca2569786491e1bfc193978678910570fc26ddae747be032002555e0a |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | a666071084cb5abbb6f0379811852e54acc40cc9fd01bf8460a80107265f7e38 |

The size record this phase adds is `records/size-m10p4-2026-12-10-aefd5db.md`.

gate.log was written by one logged run on 1a617da from
2026-12-10T21:27:00Z to 21:38:16Z (lines 2 and 7697), "script exit
status: 0" (line 7699). It prints the driver as run with its sha256
(line 11), the same as `m10p4-p3-verify.sh` here. survey.txt is the
run's `<run>/survey.tsv`, unchanged in its bytes (its sha256 at line
6748), named `.txt` as P1's was because the gate's hygiene step refuses a
tracked `.tsv`. compare.txt, fit.txt and write.txt are the files the log
prints under the commands at lines 6776, 6972 and 7295, unchanged. They
hold workbook ids, keys, counts, the summary's numbers and, in
compare.txt, the twelve column lines of ruling H 3; no file name, sheet
name, cell text, format code or font name. Kept under the phase directory
and never committed: the outputs written, `parts.tsv` (which names the
corpus's files), the harness's per-output rows, the open check's files,
the fictional workbooks of the controls.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots `<target-root>`, `<run>`, `<phase>`, `<corpus>`, `<repo>` and
`<home>` are declared in the log's first lines.

## gate.log

"gate log checks all as expected: yes" (line 7698), "FINDING lines: 0"
(line 7695), "checks and controls not as expected: 0" (line 7696). 158 checks and controls
print as-expected, 24 of them controls; none prints "no".

Four dry runs came before it; their logs are not part of this record, and
the figures below are as reported to planning.

- d1, the driver 9cd90a25 on 240dfab: 132 as-expected, 1 "no", a control
  of the driver's own. A shared strings part whose root is left unclosed
  is read by emend's reader without refusal, so the planted workbook was
  fitted. The control now plants a root that is not `sst`. Ruling H 5
  records the reader's leniency for a later part.
- d2, the driver 7d198f06 on 240dfab: 133 as-expected, 0 "no", 0
  FINDING. Ruling H followed.
- d3, the driver 77441c56 on 516a43b: 150 as-expected, 1 "no": the cost
  of `autofit` over a build with `read` was 53220, not the 53172 the
  documents cited. Ruling I 2 followed.
- d4, the driver as committed here, on 1a617da: 158 as-expected, 0 "no",
  0 FINDING.

## The three tests (point 1)

The 37 autofit tests pass by name and count on the host and on
i686-unknown-linux-musl (lines 1161 to 1163 and 1209 to 1211), among
them `a_malformed_worksheet_is_refused_by_the_read_that_finds_it` (bytes
that are not well-formed XML are `Error::Xml` from `sheet_settings`,
which reads the whole part first; a well-formed sheet whose cell
reference the cell reader refuses is the cells' error),
`autofit_column_is_refused_under_the_one_edit_rule_as_set_column_width_is`
and the corrected
`the_maximum_digit_width_is_7_for_calibri_11_and_arial_10`, and ruling H
2's `a_cell_whose_value_is_empty_is_passed_over_and_not_counted`.

## The tool

`ref-survey` links emend with `refs`, `rowcol` and `autofit` (line 1100)
and gains four modes (`tools/ref-survey/src/autofit.rs`).

- `--autofit-compare`: each `<col>` with `bestFit` and a width, each of
  its columns fitted with `fitted_column_width`, the difference fitted
  less stored in digit widths. The column's cells are counted by writing
  the worksheet with that column's `<c>` elements alone, opening it again
  and fitting it with `autofit_columns`; the width that fit gives is
  compared with the first (12 of 12 agree). What set the width (ruling H
  3): each of the column's cells is fitted alone, and the widest one's
  kind, whether its font was substituted and the characters measured
  (a string's longest line; `none` for a number, whose rendered text is
  the crate's) are printed with the column's signed difference.
- `--autofit-fit`: `autofit_columns` on every worksheet, each on a package
  opened afresh, nothing written. A refusal is counted by the call that
  refused: the tool replays the fit's reads in its order on a fresh
  package (`sheet_settings`, `workbook`, `styles` with `default_font`,
  `shared_strings`, then the cells in order with each style index read by
  `cell_style`), and the first read that refuses names the call when its
  error equals the fit's, compared by their `Debug` forms, which are
  never printed; otherwise the refusal is `unattributed`. Its control
  (fictional workbooks, line 7570) gives each of `sheet_settings`,
  `cells`, `shared_strings` and `styles` once.
- `--autofit-write`: part 2's sample, chosen by part 2's own `sample`
  function, one sheet each, fitted with `autofit_columns` and written.
- `--cols-alone`: each side's part is read, the root's one `<cols>` child
  is cut out (from its `<` to the end of its end tag or empty tag; none
  counts as empty, two are an error), and what is left is compared byte
  for byte. Its controls: a planted change in `<cols>` alone passes, one
  in a cell as well does not, a part neither side holds is an error
  (lines 7635 to 7643).

## The comparison (point 2)

The corpus holds 12 `<col>` elements with `bestFit` and a width, 12
columns, the survey's figures (line 6909); every one was compared. In
digit widths: 1 within a half, 5 more within 1, 0 within 2, 4 more within
5, 2 more than 5 apart; 5 fitted wider, 7 narrower (lines 6931 to 6948).
The signed mean is 12.895 over the 12 and -0.437 over the 10 within 5
(lines 6968 to 6970). The `small` lines give the same figures, but in
this mode the tool leaves a workbook out of them by the cells of its
compared columns, not by the workbook's fit; none of the four workbooks
with compared columns is a scale workbook (fit.txt, their
`fit.report.cells_measured` 45, 268, 204 and 237). The columns' cells
are 2 merged and 153 measured (lines 6936 and 6933), together the
survey's value cells of the bestFit columns (checked at line 6914, which
prints no number); of the 153, 101 are in a substituted font and 31 in
an estimated format (lines 6937 and 6935).

What set each width (lines 6918 to 6929): 7 strings and 5 rendered
numbers; 8 of the 12 in a substituted font; no estimated number (line
6930). The two more than 5 apart are strings of 141 and 92 characters in
a substituted font, fitted 99.422 and 59.684 digit widths wider. The four
rendered-number columns of one workbook, in a named font, are each 0.848
narrower; ruling I 1 puts that on part 5's Excel check list. A stored
width may be older than the cells beside it, so the comparison measures
agreement with the files as they are and not with Excel's fit of them.

## The corpus fit (point 3)

All 39 workbooks read, 112 worksheets, the survey's (line 7267); 112
fitted and 0 refused, so no refusal is counted under any call and none is
unattributed (lines 7268 to 7270). Ruling H 1 lets choice 10 stand. The
report's counts summed (lines 7272 to 7281), and without the two scale
workbooks (lines 7282 to 7291):

| Count | All | Without the two |
|---|---|---|
| columns_set | 718 | 702 |
| cells_measured | 2090044 | 10028 |
| merged | 93 | 93 |
| wrapped | 1411 | 1411 |
| rotated | 2 | 2 |
| estimated | 393 | 393 |
| substituted | 3100 | 3100 |
| unread | 0 | 0 |

The cells the fit counts, 2091550, are the survey's value cells (lines
7292 and 7293): a cell whose value is empty is passed over (ruling H 2).

## The outputs (point 4)

Part 2's sample has 37 members, its own ids (line 7459); each was written
(line 7455). xlsx-diff over each output against its input: no entry
other than the fitted sheet differs in any output; 35 differ, 2 are
identical (line 7469). The `<cols>`-alone check: in all 37 the sheet
differs from its input in `<cols>` alone, 35 with `<cols>` changed and 2
unchanged (line 7470), and the 2 unchanged are the outputs where no
column was set (line 7474). The pinned LibreOffice image
`localhost/emend-lo:25.2.3-2-deb13u6`, present locally, opened all 37:
ok 37, fail 0, error 0 (line 7480). Nothing was pulled or installed and
nothing needed elevation.

## The survey again (point 5)

The survey read the 39 workbooks with P2's rule and names. Its non-zero
totals differ from P1's in the class lines ruling F 2 moves alone (line
6773): 2 custom codes move from other to fixed (`numfmt.custom.class`
fixed 48 to 50, other 14 to 12) with their 4 number cells (fixed 523194
to 523198, other 365 to 361). The three names P2 adds count 0 (line
6774).

## The documents (point 6) and the sizes

The README and the autofit module's documentation give what the fit
measures, the five families with their licences and the names mapped to
them, the limits, the comparison as it is (ruling H 4: no mean, the two
far-off columns named by class), the outputs, and the sizes from
`records/size-m10p4-2026-12-10-aefd5db.md`; part 3's paragraph says
"does not hold". The log checks each figure they give against the run's
(lines 7654 to 7665).

The sizes (lines 6733 to 6739): the format probe 989480, the budget
456264, 2488 under the ceiling 458752; the cost of `autofit` 103276 over
the core and 53220 over a build that has `read`, each checked against the
size record's figure.

## Checks beside these

- The gate: nine PASS lines (line 1113).
- ref-survey's 30 tests, the five of its autofit module among them, and
  autofit-survey's 7 pass (lines 1252, 1253 and 1269); the whole suite
  with every feature, threads in parallel, exits 0 (line 2667); clippy of
  ref-survey exits 0 (line 2695).
- `scripts/msrv.sh`: the eight commands exit 0, 545 tests with no feature
  and 1379 with every feature, on both targets (line 6619).
- The text scans (lines 7669 and 7670), no Claude-Session line (line
  7674), the email scan of the driver (line 7677), and the privacy range
  scan 4524dee..HEAD: 8 commits, 0 findings (line 7681). The tree was
  clean at the start and at the end (lines 848 and 7687).

## Independent check

`independent-check-1.md` holds the answer of a fresh subagent given only
the spec, the range's diff, this README as a draft, gate.log, the size
record and the three mode outputs, verbatim under a short header. It
answered PARTLY, YES with notes, and PARTLY. After it, and before the
record commit, this README was changed where it found it wrong or
unsupported, and nothing else: the comparison's 155 cells are given as 2
and 153 with the lines that print them, and the `small` figures of the
comparison are explained as the tool defines them. The committed tool
and size record are left as the logged run read them. Its other points
stay open for planning: the column line's `<n>` is a per-workbook
ordinal, which the tool's documentation does not say; the comparison's
`small` lines are decided by the compared columns' cells, not the
workbook's, against the tool documentation's wording; `cut_cols` holds
byte positions in `usize`; one line of the README's feature list is left
unwrapped; no control plants a `workbook` refusal; compare.txt holds the
character counts of the widest strings (counts, which ruling I 1
quotes); and in the size record the measurement at aefd5db outside the
logged run, the 48 bytes falling to the read-and-autofit probe alone,
the profile unchanged since P2 and the earlier size record are not shown
by a primary of this record. The dry runs' figures are as reported, as
said above.
