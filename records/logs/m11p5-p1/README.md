# Milestone 11 part 5 P1: the survey for part 5

Spec: `specs/0065-calc-recalculation.md`, "The survey for part 5 (P1)",
read with planning's ruling A (in the spec at the doc commit) and ruling
B, the word for the logged run. Ruling B was given 2026-12-13 by message
and is written into the spec after this record, so the tree stayed clean
for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 8bd8b75 | M11 part 4 close-out: commit planning docs (0064 rulings L to P; ROADMAP) and the P3 README (ruling O 4) |
| part 4's close-out record (local) | 4776b9b | M11 part 4 close-out record: pre, post, push output, script, one dry run, check |
| doc (ruling A 1) | 119eca9 | M11 part 5 P1: commit planning docs (0065 approved, ruling A; 0064 rulings Q and R, close-out verification; ROADMAP) |
| specs/0064 ruling O 3 (A 2) | 1096ec7 | M11 part 5 P1: the today candidate asks evaluated cells alone (0064 ruling O 3) |
| tool (A 3, A 4) | 7a83b11 | M11 part 5 P1: the --graph survey (specs/0065 ruling A 3 and A 4) |

The subjects are copied from `git log -1 --format=%s`.

- The doc commit holds specs/0065, specs/0064 and ROADMAP.md alone, each
  named in its message with its sha256 (rule GN). Their sha256s equal the
  brief's (run.log line 926).
- The ruling O 3 commit changes the tool's `compare.rs` and its tests.
  In `compare.rs` one code line goes out (the candidate test asked for an
  agreement) and one comes in (it asks that the cell does not differ);
  every other changed line is a comment (line 942). Its new test,
  `a_refused_today_cell_does_not_stop_a_candidate`, passes on both
  targets (line 1976). Before the commit it was run under the old rule
  and failed; that run is in no log.
- The tool's commit changes `tools/calc-survey` alone (line 949):
  - `Cargo.toml`: the emend dependency adds the feature `tables` (lines
    956 and 960), and the lock file is unchanged (line 970);
  - `compare.rs`: two crate-internal calls, the producer and the
    outcomes by cell;
  - `graph.rs`, new;
  - `graph/tests.rs`, new;
  - `main.rs`.
- No file of `crates/emend` or `crates/emend-calc` changes in the range,
  and neither do the workspace's manifest and lock (line 970; ruling
  A 6).
- `graph.rs` and its tests open no file and name no corpus in a code
  line (line 976), and `graph.rs` prints nothing itself (line 979).
- The non-ASCII and U+2014 scan reads every file the range changes, 9
  files, with none exempt (lines 990 and 991).
- The driver is part 4 P3's (16862d42) with its constants and its checks
  of the commits changed. specs/0064 rulings O 2 and R 1 are applied to
  its head comment: it names the true chain, the true code commit and
  the true record each output is compared with, and cites every ruling
  of another spec by its spec. close.sh's line 16 (ruling R 1) is
  corrected in the next close-out driver.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at 7a83b11 | 6afd35de7b7ba7554b76e388211bada2533a9fb933a822b65708a6e400a5eefd |
| graph.txt | calc-survey --graph's output | 83114a6837da42fbdb764dcf3b072d9f379a3796b41ae65e40acd46ee00d4155 |
| m11p5-p1-run.sh | the driver of dry1 and of the logged run | aeb21a7ce4215b362f0112a5b6074f4f494f37522b5a96cf9ebfcf045c7b279f |
| dry1-run.log | dry1 at 7a83b11 | 51fb3e66913b37982ab7ec85ee0b37d884e59c2cbc8cec1f9675b5bf2b89bc66 |
| independent-check-1.md | the independent check's answer, verbatim | (named in the commit message) |

run.log and graph.txt are the files the logged run wrote, copied
unchanged. The driver has 861 lines by `wc -l`. Its sha256 is at line 12
of each log, and its text follows from line 14.

The run also wrote compare.txt, criteria.txt, survey.txt, functions.txt
and proof.txt. Each is the same bytes as the record it was compared
with, so none is copied here:

| Output | Same bytes as | run.log line |
|---|---|---|
| proof.txt | `records/logs/m11p1-p2/proof.txt` | 2039 |
| compare.txt | `records/logs/m11p4-p3/compare.txt` | 2050 |
| criteria.txt | `records/logs/m11p4-p3/criteria.txt` | 2055 |
| survey.txt | `records/logs/m11p1-p1/survey.txt` | 2060 |
| functions.txt | `records/logs/m11p3-p1/functions.txt` | 2065 |

The comparison's output is unchanged, so ruling O 3 moves no corpus cell
and no workbook id is named (ruling A 5). dry1 wrote the same bytes as
the logged run for all six outputs.

## The logged run

run.log has 2647 lines and ran from 19:28:45Z to 19:40:39Z (lines 2 and
2636). Its summary (lines 2631 to 2647):

- 233 checks and controls as expected and 0 not;
- 0 FINDING and STOP 0;
- script exit status 0;
- 0 home paths (line 2647).

- **Gate:** PASS for each of its nine steps (lines 995 to 1003).
- **Tests:** each set passes on the host and on i686-unknown-linux-musl.

  | set | count | lines |
  |---|---|---|
  | lexer | 27 | 1044, 1081 |
  | repair | 31 | 1121, 1161 |
  | autofit and numfmt | 40 | 1211, 1261 |
  | emend-calc | 160 | 1432, 1603 |
  | calc-survey | 80 | 1695, 1787 |
  | ref-survey | 31 | 1829, 1871 |

  The seven graph tests are named at lines 1977 to 1983.
- **Core budget:** 456360, unchanged (line 2243).
- **Section bytes (information):** parser 24052, evaluator 186846,
  emend-calc over emend with refs alone 210898, numfmt over dates alone
  52528. The parser's is 0 from part 2 P2's record (line 2485), and the
  other three are each 0 from part 4 P3's (lines 2486, 2488 and 2624).

## The --graph count

graph.txt has 542 lines: 439 by workbook id, 88 total and 15 summary.
Every line is an id, `total` or `summary`, a key of fixed words in lower
case with `_`, and a count (run.log line 2101). It read 39 workbooks
and is whole (line 2119). The seven summary lines that say whether the
parts add up all say yes (line 2120).

Five totals equal the survey's record (lines 2168 to 2172):

| graph.txt | the survey's record | count |
|---|---|---|
| graph.cells | formula.cells | 263528 |
| name.spans.defined | name.defined | 443 |
| name.texts_using (1 + 2 + 3_plus) | holds.defined_name | 336 |
| table.spans | span.table | 3657 |
| volatile.cells | plan.kept.volatile | 70 |

The totals (graph.txt lines 440 to 527):

- **Defined names:** 168; 130 with workbook scope and 38 with sheet
  scope.
  - By kind: one_cell 41, one_area 23, whole_column_or_row 25, union 2,
    constant 16, formula_call 27, other 34. other_workbook and refused
    are 0.
  - 39 names are used by a formula. Texts that use one name: 237; two:
    95; three or more: 4.
- **Tables:** 51 defined; 3657 table spans.
  - By form: name_alone 1303, headers 1296, column 572, this_row 293,
    totals 193. column_range, data, all, not_read and other are 0.
  - 2062 spans name a table on the formula's own sheet, 1595 one on
    another sheet.
- **Graph:**
  - 263528 cells, all read; 31448 edges;
  - 1723 cells with a formula precedent, 261805 without;
  - 234 cells in a cycle, in 4 cycles; 216 of them read themselves;
  - the longest chain is 109 cells;
  - 277 kept cells; 201 cells read a kept cell;
  - 82 cells hold a span the tool does not follow: name_relative 81,
    other_workbook 1.
- **The 70 once-volatile cells:** 69 agree in the second set and 1 is
  refused as today_not_given.

### Counting rules (ruling B 2)

The stop report's choices (a) to (f) are accepted as counting rules of
this survey. None binds the evaluator: P2 and P3 rule on names and edges
for emend-calc.

- (a) A name whose text is `#REF!` counts as a constant.
- (b) A reference is an edge whatever function takes it.
- (c) A name with a relative component is not followed. Its cell is
  counted under name_relative.
- (d) A union needs a comma in each gap. A space alone is an
  intersection and counts as other.
- (e) A kept cell is one in the comparison's plan.kept classes.
- (f) A bare table name gives its data rows.

### Findings for P2 and P3 (ruling B 4)

Ids and counts alone, from graph.txt:

- **Cycles.** The 234 cells in a cycle and the 4 cycles are in one
  workbook, f3a462783621, which Excel wrote (graph.txt lines 368, 373 and
  382). 216 of them read themselves (line 371). Most of these, as the
  stop report says, read themselves through ROWS over the cell's own
  table, whose values ROWS does not read.
- **Relative names.** The 81 cells whose name holds a relative reference
  are in two workbooks Excel wrote: 3084c0591814 with 33 and f9efcac9808f
  with 48 (lines 83, 97, 418 and 432).
- **Kept cells.** The 201 cells that read a kept cell are in two
  workbooks with no stated producer: 15205770ae5c with 85 and
  6e0be3d0f2b1 with 116 (lines 31, 35, 168 and 172).

## Independent check

A fresh subagent was given the spec, the range's diff, this README in
draft, run.log, dry1-run.log and graph.txt, and not the conversation.
Its answer is `independent-check-1.md`, verbatim.

Its three mismatches in this README were corrected before the record
commit: the lock's line (970, with the manifest at 956 and 960), the
parser's record (part 2 P2's), and the old-rule run of the O 3 test,
which is in no log. Its five points on the code (`graph.rs`: kept cells
counted only when read, a stale doc line, an unused parameter, a sheet
qualifier that does not resolve, parts with no add-up line) change no
count of this run and are sent to planning; nothing is changed for them
in P1.
