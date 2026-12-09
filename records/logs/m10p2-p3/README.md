# Milestone 10 part 2 P3: the LibreOffice comparison and the repair's documents

Spec: `specs/0055-reference-repair-rows-columns.md`, "Planning ruling G
before P3" and "P3: the LibreOffice comparison", with planning's rulings
H (after dry d1) and I (after dry d2), both written into the spec, and J
(after dry d3, given 2026-12-09 in the planning session; written into
the spec after this record commit).

| Role | Commit | Subject |
|---|---|---|
| base | b4d04f1 | M10 part 2 P2 record: reference repair, gate log, round trip, check and size |
| doc | 66c5a2e | M10 part 2 P3: commit planning docs (0055 ruling F, P2 verification, ruling G, P3, ROADMAP) |
| code A | dcbec14 | M10 part 2 P3: groups_unshared counts a deleted master's group; G 2 tests |
| code B | ef3e0cf | M10 part 2 P3: the LibreOffice comparison and the repair's documents |
| doc | 11868b3 | M10 part 2 P3: commit planning docs (0055 ruling H) |
| code C | febf7e5 | M10 part 2 P3: ruling H, whole-axis references and the comparison's reading |
| doc | 136c294 | M10 part 2 P3: commit planning docs (0055 ruling I) |
| code D | 606e059 | M10 part 2 P3: ruling I, the comparison by text and the one-side causes |

606e059 replaces a local commit, baacd4f, never pushed or reported: it
was made while the gate's doc step failed (a rustdoc link to a function
compiled only under `cfg(test)`), because the command piped the gate's
lines through grep into `git commit` and grep succeeds on FAIL lines
too. The link was written as plain text, the gate run again (9 PASS),
and the commit amended (ruling J 4, accepted as disclosed).

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line; the eight commits and their files (the three doc commits by rule GN; commit B's `package.rs` and `lib.rs` changes and commit C's `package.rs` changes doc comment lines alone; commit C's rule change the one whole-axis case; commit D `lo.rs` alone); the core's dependencies; the gate; the crate's tests with `refs` and `rowcol` and with every feature on both targets, the repair's 28 tests by name and ruling H 1's test; the survey's tests; clippy and doc in four feature sets; `scripts/msrv.sh`; the size figures; the corpus round trip on both axes with the fidelity harness over its first outputs; the LibreOffice comparison; the controls; the text scans; the privacy range scan; the null-byte scan; the work tree at the end | 2b255db9e603a253e272972efc3a80e9cc5b893ebc68cf9590ea252e2ddae616 |
| round-trip-rows.txt | the round trip's output on the row axis: per workbook id, each key and its count; then the totals and the summary | 015d2c02f422e7480b5cbeff5a996c94d58ace4acc495103dd0cf037489284b7 |
| round-trip-columns.txt | the same on the column axis | db7b8a6e543a5a35b806940e9dd6d501f3f5f25459e934d0ec15d4463b050086 |
| comparison.txt | the comparison's output: per id and edit, each key and its count; for the gen-* ids only, each differing or one-side text's place and its two reference lists; then the totals by group and edit, and the summary | b105400feb6453ef4c46f141655bc5da2884240014949cf8002dda54217eb9df |
| independent-check-1.md | the independent check's answer, verbatim | ab73c45792999b42827ff85687481a6a4f16bd58c53812d9c824ae7b827f7cf4 |

The size record this phase adds is `records/size-m10p2-2026-12-09-606e059.md`.

The two round-trip files and comparison.txt are the files the driver
wrote under its run directory; gate.log prints the same lines under the
commands at lines 9294, 9837 and 10725. The round-trip files are byte
for byte the P2 record's (the same sha256): the repair's corpus round
trip did not change through P3. The corpus lines of all three hold
workbook ids, keys and counts, and the summary's words: never a sheet
name, a defined name, a formula's text or a file name. The gen-* lines
name the generated workbooks' sheets, cells, rule ranges and reference
lists, which are fictional (written by `ref-survey --lo-generate`). The
round trip's first outputs, the harness's per-file outputs, the
generated workbooks, the comparison's sample (plan, emend's and
LibreOffice's outputs, the edits' logs) and the open check's files stay
in the build cache and are not committed.

gate.log was written by one logged run on
606e059e80eedc17284e4e8450feef8af5170676 from 2026-12-09T20:05:23Z to
20:27:18Z (lines 2 and 13521), "script exit status: 0" (line 13523). It
prints the driver as run, with its sha256
a753163f1d3fbbd2200b41eb45e5df631a15d201b88e322d790783198a4c1708 (line
11), the one planning named for the run (ruling J).

## The LibreOffice route

The pinned image `localhost/emend-lo:25.2.3-2-deb13u6`, present
locally (gate.log line 10445); nothing was pulled or installed and
nothing needed elevation. The image's Basic library holds only
`Corpus.Convert` (its build inputs, outside this repository; run.sh
registers the new module beside the `Corpus` element), so `tools/ref-survey/lo/Repair.xba` adds a module,
`Repair.Shift`: it loads the workbook hidden, inserts one row before row
2 or removes row 2 on the sheet at the sample's position, and stores it
as xlsx. A Basic error writes `<output>.err` and LibreOffice still
quits. On a protected sheet it lifts the protection when there is no
password and does not restore it (ruling H 6, accepted).
`tools/ref-survey/lo/run.sh` runs one container per edit with
`--network=none` and `--userns=keep-id`, copies the image's profile to a
fresh one inside the container and registers the module there; the image
is not changed. A timed-out container is removed by name, the removal's
output going to the pair's log (ruling H 6).

## The dry runs before it

Three dry runs preceded it; their logs are not part of this record.

- d1, on ef3e0cf with the driver at sha256
  4aa4b48378f682d26fae98b4b8d0a412b36a6b05b75155489697a7436610f731,
  ended "yes": 178 checks and 47 controls as expected, 0 "no", 0
  FINDING. Its comparison showed area-shape differences in the generated
  full-height and full-width areas: emend cut `1:1048576` and
  `$A$1:$XFD$1048576` by a deletion where LibreOffice kept them whole,
  and LibreOffice writes `B:B` where emend writes `B1:B1048576`; and the
  one-side texts were not broken down. Ruling H followed: a reference
  covering the whole axis of the shift is left as written (H 1, code
  commit C, with four existing test cases that expected the cut changed
  to unchanged and a new test on both axes); the comparison reads a
  whole-axis area in the short form (H 2), reads shared members through
  the master (H 3; the tool did so from d1, and C adds the test against
  the crate's agreement), and counts one-side texts by place and side (H
  4); the documents name H 1 and H 5; run.sh logs the container
  removal (H 6). The driver took commit C and the ruling H doc commit:
  its diff from the d1 copy is 116 lines, 75 of them changed lines.
- d2, on febf7e5 with the driver at sha256
  674161aa7801c39f0aef93d205e2a6340afcb7f3e3ff3f7e0a543d176d5d1a37,
  ended "yes": 188 checks and 47 controls, 0 "no", 0 FINDING. Its
  comparison showed H 2 not yet in effect: both sides' reference lists
  read the same text, but the comparison's items were equal only with
  the lexer's form too, so 4 and 3 generated texts still counted as area
  shape. Ruling I followed: lists compare by text and the removed flag
  (I 1), and each one-side text is counted by its cause, read from shape
  alone (I 2), in code commit D. The driver took commit D and the ruling
  I doc commit: its diff from the d2 copy is 101 lines, 60 of them
  changed lines.
- d3, on 606e059 with the driver at the sha256 above, ended "yes": 194
  checks and 47 controls, 0 "no", 0 FINDING, exit 0. The logged run
  followed on planning's word (ruling J) with the driver unchanged.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots `<target-root>`, `<run>`, `<phase>`, `<repo>`, `<corpus>` and
`<home>` are declared in the log's first lines. The driver checks its 35
tools with `command -v` before it makes its directory (line 10) and
refuses an empty tool list (`specs/0051` ruling L). One line breaks the
form: line 13483, `awk: fatal: cannot open file ...`, is the stderr of
the control at line 13484, which reads a missing file on purpose; the
driver does not discard a reader's stderr, and the line is printed with
no `$ ` line above it.

## gate.log

"gate log checks all as expected: yes" (line 13522), "FINDING lines: 0"
(line 13519), "checks and controls not as expected: 0" (line 13520); 194
lines read as-expected, 47 of them controls.

- The environment line: "ANTHROPIC_API_KEY is unset" (line 791), mount
  propagation shared (line 794), one keepalive process (line 798).
- The commits: the chain from 606e059 to b4d04f1, each of the seven with
  one parent (line 831), 606e059 HEAD (line 832); the work tree clean at
  the start (line 834) and at the end (line 13513).
- The doc commits, each one's numstat, its blobs' sha256 against the
  briefs' and rule GN for every file: 66c5a2e (lines 837 to 841),
  11868b3 (lines 844 to 847), 136c294 (lines 850 to 853).
- Commit A names `package.rs` and the repair's fixture tests alone (line
  867). Commit B names its eight files alone (line 887) and changes
  `package.rs` and `lib.rs` in doc comment lines alone (line 942, with
  its control at line 944). Commit C names its seven files alone (line
  964) and changes `package.rs` in doc comment lines alone (line 979);
  its change to the rule in `refs/repair.rs` is the whole-axis case
  alone (line 996). Commit D names
  `tools/ref-survey/src/lo.rs` alone (line 1002). Of Cargo.lock and every
  Cargo.toml none changed (line 1004); emend depends on `quick-xml` and
  `zip` alone, `refs` and `rowcol` are `[]`, no default feature (line
  1029); no gate file changed (line 1057).
- The gate: 9 PASS (line 1079).
- The tests: with `refs` and `rowcol`, 710 on the host (line 1811) and
  on i686 (line 3894); with every feature, 1310 on both (lines 3141 and
  5224); the 28 repair tests by name printed ok in each of the four runs
  (lines 1812, 3142, 3895 and 5225) and the named list holds 28 (line
  5249); ruling H 1's test printed ok on both targets (lines 1813 and
  3896); the survey's tests 12 on both (lines 3165 and 5248).
- clippy and doc with `-D warnings` with no feature, `refs`, `refs` and
  `rowcol`, and every feature, each exit 0 (lines 5260 to 5291); clippy
  over the refs probe, the rowcol probe with `rowcol` and with
  `rowcol,refs`, and ref-survey, each exit 0 (lines 5295 to 5308).
- `scripts/msrv.sh`: PASS msrv 1.89 (line 9123); eight commands, each
  exit 0, test counts 545, 1310, 545, 1310 (lines 5890, 7216, 7794 and
  9120), checked against the driver's expected value as-expected (line
  9124). The check's description still reads "545, 1305, 545, 1305",
  P2's numbers: the driver's value was changed for P3 and its
  description text was not. The value compared is the one the log's
  msrv lines print.
- The size (lines 9265 to 9272): recorded in the size record.
- The round trip, 39 workbooks (line 9293), each axis exit 0 and
  `round_trip_whole yes`, the totals as ruled (other differences 0,
  texts compared above 0, sheets tried = written + refused, none
  unreadable), no sheet refused by the second write, every refused
  sheet refused with the repair off too, both values digits (ruling G
  6, with controls at lines 10387 to 10390):

  | Axis | Tried | Written | Refused | Compared | Equal | Case only | Other | edge_removed | Groups unshared | gate.log |
  |---|---|---|---|---|---|---|---|---|---|---|
  | rows | 112 | 68 | 44 | 267903 | 267903 | 0 | 0 | 0 | 0 | 9819 to 9825 |
  | columns | 112 | 69 | 43 | 268208 | 268207 | 0 | 0 | 1 | 0 | 10362 to 10368 |

- The fidelity harness over every first output against its input (68 on
  rows, 69 on columns): each comparison exit 1, none 2; every per-file
  output holds at least one entry line (ruling G 6, lines 9833 and
  10376, with controls at lines 10383 to 10386); 0 entries not identical
  outside a worksheet, the workbook, the content types, the workbook's
  relationships and the calculation chain (lines 9834 to 9835 and 10377
  to 10378).
- The LibreOffice comparison (below), lines 10445 to 13357, with its
  controls at lines 13420 to 13492.
- The text scans over the seven commits' messages and the range's files:
  no non-ASCII byte, no U+2014 (lines 13495 and 13496).
- The privacy range scan: "privacy: 7 commit(s), 3216 blob(s) scanned, 0
  finding(s)" (line 13502), checked at line 13505.
- No output file of the run holds "ignored null byte" (`specs/0054`
  ruling F 1, line 13508). The "1 ignored" in the crate's test results
  is the existing `archive::tests::zip64_replace_in_an_archive_over_4_gib`,
  ignored by design; the other lines holding "ignored" are test names.
  The lines holding "warning" are the clippy and doc commands'
  `-D warnings` and the null-byte scan's own lines; no compiler warning
  is printed.

## The comparison

The sample: 41 members, 37 corpus workbooks and the 4 generated ones; 2
corpus workbooks have no worksheet the round trip writes on the row axis
(line 10545). Two edits each, 82 pairs (line 10546). emend wrote every
edit (line 10547); the corpus members are exactly the workbooks with a
first output kept on the row axis (line 10551). LibreOffice wrote every
edit (line 10718), with no stderr line other than the image's javaldx
line (line 10719). Every emend output opened in LibreOffice: "opened 82
ok 82 fail 0 error 0" (line 10722, checked at 10723). Every pair was
compared (line 13233) and texts compared are above 0 (line 13234); the
sheet order was the same in all 82.

| Group, edit | Compared | Equal | Differing | One side only | Kind | gate.log |
|---|---|---|---|---|---|---|
| corpus, insert | 263728 | 263728 | 0 | 559 | none | 13235 to 13262 |
| corpus, delete | 263698 | 263696 | 2 | 558 | rule formula 2 | 13263 to 13290 |
| generated, insert | 19 | 19 | 0 | 2 | none | 13291 to 13318 |
| generated, delete | 18 | 16 | 2 | 2 | rule formula 2 | 13319 to 13346 |

Removed against kept, area shape and other read 0 in every group.

The differing texts are ruling B 1's case (ruling J 3, H 5): a rule
whose first cell the deletion removes while its range survives, where
emend moves the formula to the new first cell and LibreOffice writes
`#REF!`. On the corpus one each in 0fbf4e5e3be9 and 885819a9642e (lines
13353 to 13356); in the generated workbook (lines 13349 and 13350):

- gen-rule, delete, the conditional format `A2:A5`: emend `A2 B$1`,
  LibreOffice `#REF! B$1`;
- gen-rule, delete, the data validation `D2:D5`: emend `D2 C2`,
  LibreOffice `#REF! #REF!`.

Part 5's Excel check decides between the two.

Texts present in one output only, by place, side and cause (ruling I 2;
every key not listed reads 0):

| Key | corpus insert | corpus delete | generated, each edit |
|---|---|---|---|
| one_only_emend_name | 1 | 1 | 0 |
| one_only_lo_cell | 40 | 39 | 0 |
| one_only_lo_rule | 518 | 518 | 2 |
| cause_lo_rule_second_no_ref | 44 | 44 | 2 |
| cause_lo_rule_emend_rule_no_formula | 462 | 468 | 0 |
| cause_lo_rule_sqref_absent | 12 | 6 | 0 |
| cause_lo_cell_emend_boolean | 40 | 39 | 0 |
| cause_emend_name_fewer_in_lo | 1 | 1 | 0 |

Two causes are keys of their own, added in commit D because they fit
better than the listed ones and are read from shape. Planning's message
giving ruling I allowed such keys; the spec's text of I 2 does not carry
that sentence, and ruling J 2 accepts the causes:

- `cause_lo_cell_emend_boolean`: a boolean value cell (`t="b"`) on
  emend's side where LibreOffice writes a formula. It is tried before
  the listed "the cell with no formula".
- `cause_lo_rule_emend_rule_no_formula`: as built, it tests less than
  its name says. It counts a LibreOffice rule formula when emend's
  output holds a rule element of the same sheet, kind and `sqref`,
  whether or not that element holds a formula (`Shape.rules` records
  every element). It is tried after "a second formula holding no
  reference" and before "the `sqref` absent". Because any emend rule
  formula with the same sheet, kind and `sqref` implies that element,
  the listed "neither" cannot be reached, and its 0 says nothing. The
  independent check found this (question 1); the logged run was not
  repeated (ruling J 1). That emend's elements here hold no formula
  rests on a development reading outside the log (below), not on the
  key.

By ruling J 2 every one-side text has a cause on LibreOffice's side:
the formula `0` it writes into a data validation that has none, a
boolean cell written as a formula, one defined name dropped, validation
ranges split or joined. The 12 and 6 under
`cause_lo_rule_sqref_absent` are not classified further.

Outside the log, two development readings by shape alone, over emend's
and LibreOffice's outputs of all 74 corpus pairs (both edits) made with
the library as at 606e059, counted elements and never read content;
neither is a primary. They counted `dataValidation` elements, not
texts, so their numbers are not the texts' 12 and 6:

- of LibreOffice's 602 validations, 593 had a `sqref` equal to one of
  emend's on the same sheet, 7 covered only cells that the union of
  emend's `sqref`s covers, and 2 did not;
- 474 of emend's validations carried no `type` and no `formula1`, and
  LibreOffice wrote 486 validations of `type="none"` with `formula1`
  `0`.

## Outside the run's checks

The comparison is checked only for what P3 names: every member
compared, every emend output opened, texts compared above 0. Its
differences are printed as counts and neither fail nor pass the run.

The record files (this README, comparison.txt, the round-trip files,
independent-check-1.md and the size record) are not read by gate.log's
scans, which ran before they existed; they are read by the privacy scan
and the ASCII and U+2014 greps run before the record commit.

## Independent check

The answer of a fresh subagent given only the spec (with ruling J as
relayed), the phase's diff and commits, this README and the size record
in draft, gate.log, comparison.txt and the round-trip files, with
read-only access to the repository at 606e059 and planning's question on
the documents put to it directly, is committed verbatim as
`independent-check-1.md`, extracted from its transcript. After this
record's commit 836cf91, the close-out's ruling K 3 commit changed that
file's line 80 alone, writing a path under the home directory as
`<repo>/...` because the record names no path outside the repository's
roots; the files table's sha256 is the file's at 836cf91, and the file's
sha256 after the change is 3fc839f6bab362bf5e3b67c9b5c9a28b3f3aa04c7ba2391d90b93be6c01b81d5.

Its answers: question 1 PARTLY, question 2 YES (with the stale msrv
label, disclosed above), question 3 PARTLY, question 4 PARTLY. After its
answer these statements were corrected, and nothing else changed but the
answer's sha256 in the files table and this paragraph:

- the two added cause keys, above: the allowance is planning's message,
  not the spec; `cause_lo_rule_emend_rule_no_formula` tests less than
  its name, and "neither" cannot be reached;
- the development readings, now saying what they counted and over which
  outputs;
- the image's Basic library, now saying where that is read;
- the files table: commit C does not touch `lib.rs`.

Open for planning, not acted on here: the defect in
`cause_lo_rule_emend_rule_no_formula` (a tool change and a new run, if
wanted); the repository README says "a reference inside deleted rows or
columns becomes `#REF!`" without "wholly" and without the cut of an area
partly inside, which the crate docs state; "`write_to_reporting` counts
the first four" reads as if external-workbook references were counted,
where the report counts sheet-range references alone and `extLst` rules
in the shifted sheet alone; the Design's `extLst` sparklines are not
named among what is left as written. The dry runs' figures, the amended
commit's cause, and the size record's P2 figures (1103720, 1066272, which
stand in `records/size-m10p2-2026-12-09-fdf4bea.md`) have no primary
among the files it was given.
