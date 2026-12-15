# Independent check 1, M11 part 6 P3a

The answer of a fresh subagent given only the spec, ruling H, the dry run 1 stop report, the diff (ten commits and the staged record), the draft report and the logs. Verbatim below this header. The README wording it names was mended after it (see the README).

---

# Independent check: M11 part 6 P3a (ruling G as amended by ruling H)

Inputs read: spec-0066.md (ruling G, lines 756 to 831), ruling-H.txt,
dry1-stop-report.txt, diff.patch, report-draft.md, and the record
directory records/logs/m11p6-p3a (README.md, run.log, dry1-run.log,
dry2-run.log, parse-check.txt, the drivers, the helpers, the stage
files). Read-only commands only. Nothing under the private corpus was
opened.

Preliminary: diff.patch is byte-identical (cmp) to `git diff 1e85fa0
HEAD` followed by `git diff --cached` in the repository now. HEAD is
dd9cb97; the ten commits 02f701f..dd9cb97 sit in a straight line on
1e85fa0; the 17 staged files are all under records/logs/m11p6-p3a.

## 1. Does the diff do what G (as amended by H) says, and nothing else?

Verdict: yes, with two points deferred rather than done (see "Asked and
not in this diff") and the additions below all covered by H.

Commit by commit (files from `git show --stat`, matched by run.log lines
889 to 1170, each "names exactly ...: as-expected"):

- 02f701f doc commit: ROADMAP.md (one row) and specs/0066 (ruling G
  added). Message carries both sha256 by rule GN; run.log 1172 to 1175
  checks both blobs against planning's hashes. G 11 first step.
- 61f707d and ed5f721, G 2: PMT in numeric.rs divided by the growth;
  test pmt_gives_excels_two_values_of_the_first_round_bit_for_bit
  (diff, numeric/tests.rs); module doc says "not claimed exact beyond
  the cases Excel has read" (diff.patch lines 852 to 856). Also
  regenerates tools/calc-survey/tests/fixtures/recalc-control-3.xlsx
  and the harness test's expected line: not asked by G, accepted by
  H 5 (reading 6f). ed5f721 is a clippy follow-up to the same test.
- 2de74d6, G 3: merged-range rule removed in eval, area, aggregate,
  recalc, recalc/book and calc-survey's callers; test
  a_merged_range_is_read_by_implicit_intersection_as_any_area.
- c3f54df, G 4: holder's scope for a name inside a name's text; two
  new trait methods with default None (workbook_name,
  name_is_the_sheets) on Cells and graph::Book. Public API growth not
  stated by G, accepted by H 4 (reading 6d), deferred to T15/P4.
- bf995f5, G 5: Class::NameArea as the 17th key; tests
  an_area_reduced_inside_a_names_text_is_refused and
  a_name_in_an_array_place_is_admitted_by_its_text; dates/tests.rs
  touched only to raise the class count 16 -> 17. Limit stated in the
  module docs of eval and eval::names (diff.patch 38 to 43, 458 to
  465). Reading 6e accepted by H 3.
- f53c09a, G 6 and G 7: generator (tools/excel-set m11) with the 137
  moved cases, new probes R41, R71, R72, R85, R66b to R66f, R67b, the
  test no_probe_reads_a_cell_that_holds_another_cases_formula and
  r85s_inputs_read_back_as_the_doubles_meant. The 54 carried input
  formulas are reading 6a, accepted by H 3.
- 6d5618a, G 8: opener repair retry (CorruptLoad 1), compare --edits,
  classes created, cycle rule, repaired, not_loaded; controls 9 to 18.
  Reading 6b and 6c accepted by H 3.
- eddd84b and dd9cb97, G 10: calc-survey cell sink (env
  CALC_SURVEY_CELLS), sheet name by FNV-1a. G 10 does not name a tool
  change; it is reading 6g, accepted by H 3.
- Staged record directory: H's closing paragraph asks for the record
  with every file's sha256, the README naming dry 1's failure and fix,
  the parse check's output file. Present. independent-check-1.md is
  not yet in it (expected: it is this answer).

Nothing outside G/H found: no change in crates/emend (run.log 1183),
Cargo.lock and Cargo.toml unchanged (run.log 1185), no docs/,
README or CHANGELOG file in the diff.

Asked and not in this diff (not necessarily owed in P3a; G 11's order
for P3a does not list them, but no ruling in the inputs says when):
- G 3 "The three corpus cells that then differ are stated in the
  limits" and H 6 "both counts go into the limits": no limits document
  changes in the diff. The G 3 rule change is stated in module docs
  (diff.patch 27 to 29, 355 to 357), but the three corpus cells and the
  two name_area cells are not stated anywhere in the tree.
- G 5 "The limit is stated in the documents": stated in rustdoc module
  documentation only, not in docs/. Whether rustdoc satisfies "the
  documents" is for planning.
- G 2 "Round 2 reads the 28 PMT cases round 1 did not": stage-cases.txt
  has 303 lines containing "R84"; I did not prove that those 28 cases
  are among them and now land in a workbook Excel can open.

## 2. Do the logs contain every line the spec and ruling H require?

Verdict: yes.

All line numbers are run.log unless named.
- Run identity: started 2026-12-15T21:07:24Z (2), script sha256
  5c23c033... (11), helpers' sha256 (655, 745), API key unset (862).
- Ten commits, subjects, files, messages, GN: 872 to 1185; dry 1's
  hash-file check now as-expected (1181), file content printed
  (1177 to 1180).
- Gate on both targets: exit 0 and PASS for each of nine steps
  (1197, 1198; the step list in scripts/check.sh line 14 includes host
  and i686).
- G 2 to G 5 tests by name, host 1439 to 1444, i686 1684 to 1689;
  228 passed on each (1438, 1683).
- Generator tests on host and i686, 18 each, named (1719 to 1761);
  calc-survey 112 with the sink test (1884); comparison test 56 ok
  (1943).
- Two generations byte-identical with each count: 1990, 2019
  (each count against GEN_OUT, which prints 175 workbooks by group,
  1045 cases by group, 18 edits, the 137 probe split, 42 new probes in
  10 workbooks, 54 carried input formulas, 1045 = 1003 + 42; driver
  line 110 echoed in the log), 2022 (356 files by sha256), 2024 to
  2029 (the six text files' sha256).
- Set content checks incl. 1003 old ids and formulas, changed rule
  sentences, edits.tsv equal to P2's, R41/R71/R72/R84 values:
  2030 to 2122.
- xlsx-diff 175 files (2125) with control (2132); LibreOffice 350 of 350
  with control (2139 to 2142).
- 18 comparison controls, each printed yes: 2144 to 2163; identity run
  gate 0: 2168. Round 1 reclassed (information): 2173 to 2175.
- Opener retry checked by text: 2176 to 2203; opener sha256 f41a9a84...
  printed at 2205; info that parse check is not run here: 2206.
- G 10 corpus measure, by count alone: 2373 to 2406. Agreed and now
  differ 3 per mode (2380, 2394); differed and now agree 0 (2384,
  2397); newly refused 2 per mode, as name_area (2382 to 2383, 2395 to
  2396); every cell on both sides (2400); 6 of 6 exactly a merged range
  (2405 to 2406). Old outputs equal P4b's records byte for byte
  (2369, 2370). No corpus position, sheet name or cell value is printed;
  the workbook id is a 12-hex hash.
- Stage and zip: 2408 to 2433 (358 files, modes 600/700, generation 1's
  bytes, scripts equal HEAD's, no staged file has a corpus workbook's
  hash with control, zip 358 entries stored, testzip ok, 1352822 bytes,
  sha256 6617b70b...).
- Privacy scan PASS, 10 commits, 0 findings: 2472 to 2476; text scans
  with control 2436 to 2471; no U+2014 (2478); tree clean at end (2480);
  HEAD did not move (2481).
- Summary: 0 FINDING, 0 not as expected, exit 0 (2485 to 2489).
- H 1 (dry 1's failure as it happened): dry1-run.log 1177 to 1181 show
  the third (timestamp) line and the "no"; dry1-run.log ends with 1 not
  as expected, exit 1. The fix is the one-line driver diff
  (`diff m11p6-p3a-run-dry1.sh m11p6-p3a-run-dry2.sh`: only the awk
  filter `$1 ~ /^[0-9a-f]{64}$/`). README lines 66 to 75 name both.
- H 2: dry2-run.log ends 0 not as expected, 0 FINDING, exit 0.
- Parse check output with the opener's sha256: parse-check.txt lines
  9 to 18 (opener f41a9a84..., which equals `git show
  dd9cb97:scripts/excel-check-open.ps1 | sha256sum` and run.log 2205;
  "parse errors: 0"); control output "parse errors: 3" with three lines.

Note: the counts "210 as expected" (dry 2 and logged) and "209" (dry 1)
are not printed by the logs; they are derived by counting lines ending
": as-expected" outside the echoed script. My count gives 210, 209 and
210, matching the report and README.

## 3. Does every number and quoted string in report-draft.md and README.md appear in a primary?

Verdict: yes for every sha256 and every number I could tie to a file;
the remaining items are on the implementing session's word (listed
below).

sha256sum of each record file, against report-draft.md and README.md's
file table: all 17 match exactly (README.md c0d3daa7..., design-note.md
ace919c3..., dry1-run.log b38ced74..., dry2-run.log ba16ed27...,
m11p6-p3a-run-dry1.sh d0bddfa1..., m11p6-p3a-run-dry2.sh and
m11p6-p3a-run.sh 5c23c033..., merged-cells.py 6d53e139..., parse-check.txt
989f073e..., run.log b352c2f7..., stage-carried.txt 433db84d...,
stage-cases.txt 8d93b160..., stage-checklist.txt aa4c4908...,
stage-edits.txt 3cb5eabb..., stage-manifest.txt 3da62de5...,
stage-results-emend.txt 148374c2..., transitions.py 18b01e5e...). The
six stage-*.txt hashes also equal run.log 2024 to 2029. design-note.md
has 316 lines and its hash prefix ace919c3 is the one spec-0066.md line
753 names. None differs; none missing. independent-check-1.md is a
placeholder (not yet written).

Other figures checked:
- Commit subjects and hashes in README's table: equal `git log
  --format='%h %s' 1e85fa0..HEAD`; the base subject checked at run.log
  888.
- Opener sha256 f41a9a84...: computed from dd9cb97's blob; equal.
- Zip 1352822 bytes, sha256 6617b70b...: run.log 2433. Dry 2's zip
  cc88cbad... at 1352822 bytes: dry2-run.log 2433 (README's "differs
  from dry run 2's (1352822 bytes too)").
- Start times 19:43:05Z, 20:20:18Z, 21:07:24Z: line 2 of each log.
  Parse check 21:07:17Z: parse-check.txt line 13 (and the session's raw
  time.txt).
- "dry1-run.log line 1181", "lines 1178 and 1179": correct.
- README's corpus block: identical to run.log 2374 to 2398 and 2402 to
  2404; dry1 and dry2 print the same block (2373 to 2406 equal).
- 175 workbooks, 1045 cases, 18 edits, 137, 54 in 54 probes: run.log
  110 and 2044 to 2059.
- ".tsv refused by the gate's hygiene step": scripts/check.sh line 303
  (OFFICE_RE includes tsv).
- Quoted strings "parse errors: 0", "parse errors: 3", "Yes, parse-only"
  appear in parse-check.txt; "repaired; first: " in run.log 2197.

Minor wording: README calls the design note the plan "ruling G accepts
as the plan where G is silent". G cites the note as the source in items
1, 2, 4, 6 and 8 and spec line 753 says it was read in full, but no line
in the spec says "where G is silent". This is an interpretation, not a
quote; I would soften or drop it.

## What rests on the implementing session's word alone

- That the maintainer answered "Yes, parse-only" in the implementing
  session (parse-check.txt line 6 to 7; report-draft). Not in any log.
- That the parse check was run once, on the Windows host's PowerShell
  parser, in the form stated, with exit 0 and empty stderr. The raw
  captures exist outside the tree (opener.out, opener.sha, time.txt,
  control.out, control.ps1, empty .err files) and agree with
  parse-check.txt, but they are the session's own transcription; no
  log of the call exists. The 7 seconds between 21:07:17Z and the run's
  start at 21:07:24Z is consistent with "before the logged run".
- That the stage root is "under the corpus's work directory": the log
  shows only <stage-root>.
- "The logged run's staged files are the same bytes as dry run 2's" and
  "its entries are the same bytes": not provable from the record (the
  log prints only the six text files' hashes, which do match dry 2's).
  Outside the record I found the run directories' stage.sha and
  gen-1.sha byte-identical between dry2 and logged, which supports it.
- That the committed logs are the actual run outputs: dry1, dry2 and
  logged run.log in the run directories are byte-identical to the
  committed copies, but the run itself is not re-run here.
- That the doc-hashes-before-commit.txt was taken before the doc commit
  (its timestamp is the session's).
- The test results themselves (228, 18, 112, 56 and the named tests),
  LibreOffice's 350 of 350, and the corpus counts are as the log
  records them; I did not re-run any of them.
- Ruling H's text, and that planning sent it, rest on ruling-H.txt
  given to me; it is not yet in the spec.
