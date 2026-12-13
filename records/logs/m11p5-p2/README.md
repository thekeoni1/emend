# Milestone 11 part 5 P2: names and tables

Spec: `specs/0065-calc-recalculation.md`, "Names and tables (P2)", read
with planning's rulings C and D (in the spec at the doc commit), and
with rulings E, F and G. Planning gave E, F and G on 2026-12-13 by
message. They are written into the spec after this record, so the tree
stayed clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 8bd8b75 | M11 part 4 close-out: commit planning docs (0064 rulings L to P; ROADMAP) and the P3 README (ruling O 4) |
| part 5 P1's record (local) | ac58676 | M11 part 5 P1 record: run log, graph output, driver, one dry run, check |
| doc (ruling D 1) | 8d58030 | M11 part 5 P2: commit planning docs (0065 rulings B to D, P1 verification; ROADMAP) |
| ruling C 1 | 344bed7 | M11 part 5 P2: the graph survey's four points (0065 ruling C 1) |
| evaluator (D 2 to D 4) | ffbbc23 | M11 part 5 P2: names and table references in the evaluator (0065 ruling D 2 to D 4) |
| tool (D 6) | a7c4745 | M11 part 5 P2: the third comparison set, names and tables given (0065 ruling D 6) |
| rulings E 2 and E 4 | 0bdf696 | M11 part 5 P2: bound the name texts entered, find every cycle (0065 ruling E 2 and E 4) |
| ruling E 1 | be59293 | M11 part 5 P2: a name in an array place is admitted by its text (0065 ruling E 1) |
| ruling E 3 | a4e1f93 | M11 part 5 P2: INDEX and OFFSET give a reference in an array place (0065 ruling E 3) |
| ruling F (code commit) | ce9c47b | M11 part 5 P2: the date reader reads a day and a month name (0065 ruling F) |

The subjects are copied from `git log -1 --format=%s`.

The run.log line numbers cited below are for the logged run.

- **Chain.** The range from ac58676 holds the eight commits, each the
  parent of the next (lines 1148 to 1158). It changes 20 files (lines
  1335 and 1336).
- **Doc commit.** It holds ROADMAP.md and specs/0065 alone, each named
  with the brief's sha256 (lines 1179 to 1181).
- **Each commit's files** are the ones named for it:
  - ruling C 1, line 1185;
  - the evaluator, line 1197;
  - the tool, line 1206;
  - E 2 and E 4, line 1212;
  - E 1, line 1218;
  - E 3, line 1223;
  - F, line 1232.
- **Dependencies.** No file of `crates/emend` changes, nor the
  workspace's manifest or lock, nor emend-calc's manifest (line 1249).
  emend-calc keeps its one dependency (line 1247). The one mention of
  `unsafe` is lib.rs's `#![forbid(unsafe_code)]` (line 1252).
- **No recursion.** eval.rs calls `eval_one` once and `evaluate` never,
  and the ten other modules call neither, names.rs and table.rs included
  (lines 1271 and 1273).
- **Fixed lists.**
  - `text_to_date`'s callers are still eval.rs, criteria.rs and dates.rs
    (line 1280).
  - The refusal keys are the same fifteen (line 1298).
  - The function table holds 52 entries (line 1302).
  - `MAX_DEPTH` is 16 and `MAX_READS` is 4096 (lines 1303 and 1304).
  - `Cells` gains `name` and `table`, each with a default that gives
    nothing (line 1313).
- **Non-ASCII scan.** It reads all 20 files, none exempt (lines 1335 and
  1337).

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at ce9c47b | 66cb74c942f7cfc512f7d10f3e224f040cc4f7f54fa8d24ac85b1a1155f8b8b9 |
| compare.txt | calc-survey --compare's output | f343334871e8ff80a33ace54052009fd432ecd6b844e1be457aecabe03b1a2a0 |
| criteria.txt | calc-survey --criteria's output | eb36d239e943ff4f9f4969d64b6259869b70818fdcdda5db1569f4d705a2720b |
| graph.txt | calc-survey --graph's output | c8f25d927cb43b0a6283415e3d8455279b90e0f2f1c657bb4b8acf2ef80473f8 |
| m11p5-p2-run.sh | the driver of dry2 and of the logged run | 1f02c0c026efb9aa44bfc7d8f718a21d078657d4b946732123c4250e361203bb |
| m11p5-p2-run-dry1.sh | the driver of dry1 | 3df0490a6e1ca0859d9cb48d911101a4d60034f4577949f744679118cdeed935 |
| dry1-run.log | dry1 at a7c4745 | 8bd855e6a78f701185049c517ece60a13cdecc5411889587f70bfa25a5094d76 |
| dry2-run.log | dry2 at ce9c47b | 098347dd8c542564db4fc6fe7ddcf5f4b1d813ad8298b8269b0470d106be24ee |
| independent-check-1.md | the independent check's answer, verbatim | (named in the commit message) |

run.log, compare.txt, criteria.txt and graph.txt are the files the
logged run wrote, copied unchanged. dry2 wrote the same bytes for all
three outputs. The drivers have 1097 and 1049 lines by `wc -l`. Each
log's line 12 gives its driver's sha256.

The run also wrote survey.txt, functions.txt and proof.txt. Each is the
same bytes as its record, so none is copied here:

| Output | Same bytes as | run.log line |
|---|---|---|
| proof.txt | `records/logs/m11p1-p2/proof.txt` | 2460 |
| survey.txt | `records/logs/m11p1-p1/survey.txt` | 2597 |
| functions.txt | `records/logs/m11p3-p1/functions.txt` | 2602 |

## The logged run

run.log has 3364 lines and ran from 20:57:52Z to 21:10:05Z (lines 2 and
3353). Its summary (lines 3349 to 3364):

- 307 checks and controls as expected and 0 not;
- 0 FINDING and STOP 0;
- script exit status 0;
- 0 home paths (line 3364).

- **Gate:** PASS for each of its nine steps (lines 1342 to 1350).
- **Tests:** each set passes on the host and on i686-unknown-linux-musl.

  | set | count | lines |
  |---|---|---|
  | lexer | 27 | 1391, 1428 |
  | repair | 31 | 1468, 1508 |
  | autofit and numfmt | 40 | 1558, 1608 |
  | emend-calc | 181 | 1800, 1992 |
  | calc-survey | 83 | 2087, 2182 |
  | ref-survey | 31 | 2224, 2266 |

  The new emend-calc tests are named at lines 2362 to 2382, and the
  three new calc-survey tests at lines 2402 to 2404.
- **Core budget:** 456360, unchanged (line 2944).
- **Section bytes (information; ruling G 5):**

  | figure | bytes | was | line |
  |---|---|---|---|
  | parser | 24052 | unchanged | 3202 |
  | evaluator | 201946 | 186846 | 3203 |
  | emend-calc over emend with refs alone | 225998 | 210898 | 3205 |
  | numfmt over dates alone | 52528 | unchanged | 3341 |

- **The i686 consumer** (lines 3189 to 3201):
  - gives a name its caller does not give as `#NAME?`;
  - refuses a table its caller does not give, as table;
  - refuses `"1 Jan"+0` with no today, as today_not_given at byte 7;
  - reads `SUMPRODUCT(INDEX(A1:A3,0))` as 0.

## The outputs

- **compare.txt.** Every line is allowed (line 2470). With the third
  set's lines taken out, it is the same bytes as
  `records/logs/m11p4-p3/compare.txt` (line 2516; ruling D 7). The third
  set has its nine summary lines (line 2514).
- **criteria.txt** keeps its record's total and summary keys, and adds
  the three zero keys `criteria.operand.<producer>.text.no_today` (ruling
  F). Every line that differs is an operand's count (line 2556). The
  caller now gives names and tables, so two Excel-written workbooks move:

  | workbook | operands | record's kind | now |
  |---|---|---|---|
  | 18d1e8ba72b5 | 60 | refused.table | text.no_date |
  | f9efcac9808f | 96 | refused.name | text.number |
- **graph.txt.** With its four lines `volatile.third.*` taken out, all
  0, it is the same bytes as `records/logs/m11p5-p1/graph.txt` (lines
  2857 and 2859).

## The third set (ruling D 6)

Read 1181, evaluated 1181, agree 1179, differ 2, refused 0 (line 2605).
The parts add up (lines 2606 and 2607).

| producer | read | agree | differ |
|---|---|---|---|
| Excel-written | 997 | 997 (917 same double, 55 text, 25 error) | 0 |
| other | 184 | 182 (172 same double, 10 at 15 digits) | 2 |
| absent | 0 | 0 | 0 |

The two differences are PMT, in 16c3be622455 and ae7e17525a35. In each,
the cell is counted under holds.prefix_minus and holds.other, its
gap falls in the band 1e-15 to 1e-12, and its cached value has 13 to 15
digits (compare.txt's `third.differ.number.holds.*`,
`diag.third.d.PMT.1e-15_to_1e-12.no` and
`third.digits.cached.differ.13_to_15` lines for those two ids). Planning accepted them
as a stated limit (ruling E 7), with specs/0064's cause: the last digits
of a workbook not written by Excel. Line 2717 checks that they are
exactly these two.

dry1 refused 298 cells. All of them now agree (lines 2690 onward):

- f3a462783621: the 216 refused as array_argument. MATCH read a table's
  column through `INDEX(table[], , n)`. Ruling E 3 admits INDEX and
  OFFSET in an array place. The workbook reads 439, all agree.
- The 82 refused as date_text_not_read: 34 in 3084c0591814 and 48 in
  f9efcac9808f (dry1-run.log). Ruling F reads their forms. 3084c0591814 reads
  101, all agree; f9efcac9808f reads 56, all agree.

Of the 52 functions, 24 are proven by Excel-written cells across the
three sets and 28 are not (line 2772; information, final at P3, ruling
G 6).

## For part 6's Excel check (ruling G 4)

### The rules chosen, marked [C]

From the first stop report's list:

- 3. The depth is the chain's height: 16 is read, 17 is refused. A name
  on a cycle is refused. A name that names a refused name is refused only
  when that name is reached, so `IF(TRUE,1,Loop)` gives 1.
- 6, second half. A qualified name the caller does not give is
  `#NAME?`, even when it is a table's name. The first half is Excel's
  known behaviour: an unqualified name the caller does not give, which
  is a table's name, gives that table's data.
- 8. Two special items together (`[[#Headers],[#Data]]`) and any form
  not listed are refused as table.
- 9. This row from a cell in a data row of the table's sheet but outside
  its columns reads the whole row. Implicit intersection then gives
  `#VALUE!` where the row does not meet the calling column.
- 10. This row of a table on another sheet is `#VALUE!`.
- 11. A table with no data rows gives `#REF!` for its data.
- 15. Names, table names and columns match in any case (Unicode upper
  case).
- 16. A relative component of a name is read from A1 and wraps at the
  grid's edge.

Added by planning:

- 19. A name with no qualifier inside a name's text is asked for the
  calling cell's sheet, not for the sheet of the name that holds it.
- 20. Outside an array place, a name whose text applies an operator or
  a function to an area of several cells takes one cell by implicit
  intersection at the calling cell.

From ruling F:

- F 3 and F a. A day not of the month in today's year (0, Feb 30,
  29 Feb outside a leap year) is refused as date_text_not_read, and so
  is a month name with a year. A day past the month's longest is refused
  so whatever today is.
- F 5. The year is today's. The forms with no space and with `-` are
  read.
- F b. A space beside the `-` (`1 - Jan`, `1 -Jan`, `Jan- 1`) and two
  dashes are no form, and are refused as date_text_not_read.

### The unproven table forms

The corpus holds five forms (line 2873): the name alone, a column, the
headers, the totals and this row. It holds no span of these (line 2872),
which are implemented, tested and unproven:

- `#All`, with or without columns;
- `#Data`, with or without columns;
- a column range.

The survey counts a special item with columns under the item's own
form, so this log does not say whether `#Headers` or `#Totals` with
columns is in the corpus (graph.rs's doc on the table spans).

### The stated limit

The two PMT cells, other producer, last digits (ruling E 7).

## Faults recorded

- **ffbbc23's message.** Two wrapped body lines begin `there:` and
  `name:`, the form of a trailer. I ran the check for that form and the
  commit in one command, so its hits did not stop the commit (my account
of how it happened; no log holds it). The commit
  is not amended (ruling E 7). The driver checks the count, 1 1 3 1 1 1
  1 1 (line 1170).
- **dry1's driver.** It expected the range to change 17 files; it
  changed 16 (dry1-run.log line 1244). The 17 was a count written into
  the driver by hand, beside a set built with `sort -u`, and it was
  wrong. The set of files was right. The driver now reads the count from git diff
  at the code commit (ruling E 6). dry1's driver and its log are kept
  here.

## Runs

- **dry1** at a7c4745: 283 as expected, 1 not (the fault above), 1
  FINDING (the third set's 2 differences, then refused 298).
- **Item 5 shapes.** Before ruling F, the 82 refused date texts' shapes
  were taken by a throwaway change that is in no commit. It printed a
  class shape for each refused text and the workbook id. Its comparison
  output was the same bytes as dry1's, and the three files were restored
  by `git checkout --`. The shapes went to planning:
  - month name, one or two spaces, one digit: 34 in 3084c0591814;
  - one digit and a month name, nothing between: 48 in f9efcac9808f.

  The split of the 34 by spaces went to planning from that change's
  output, which is in no log; ruling F quotes the shapes.
- **dry2** at ce9c47b: 307 as expected, 0 not, 0 FINDING.
- **The logged run** at ce9c47b, on planning's word (ruling G 1).

## Independent check

A fresh subagent was given the spec with the rulings' texts, the
range's diff, this README in draft, run.log, both dry run logs and the
outputs, and not the conversation. Its answer is
`independent-check-1.md`, verbatim but for one change: its opening
sentence's path to the repository is written `<repo>`, so the record
holds no home path.

Its README points 7 to 13 were checked against the primaries before the
record commit. Five were corrected: the "serial" and "names that build a
date" sentences are gone; the 33/1 split is marked as in no log; dry1's
fault cause is restated; the unproven forms follow graph.rs's keys; the
chain's line range and the scan's line are corrected. The process
statement on ffbbc23 is marked as my account. Two were partly wrong. The
PMT gap band and the cached digits are in compare.txt, so only the
written shape went. Line 1180 does hold the brief's sha256, so the
citation now spans 1179 to 1181.

Its code points D1 to D5 change no count of this run and go to planning;
nothing is changed for them in P2. D5 (ruling F 4's two spaces are not
tested for the month-first order) is a gap against a ruling's test list.
