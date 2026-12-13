# Milestone 11 part 4 P3: the comparison and the size

Spec: `specs/0064-calc-functions-second-set.md`, "The comparison and
the size (P3)", read with planning's ruling K (in the spec at the doc
commit) and rulings L, M and N. Rulings L to N were given 2026-12-13 by
message and drafted outside the tree, so the tree stayed clean for the
runs. Ruling L 1 records a decision the maintainer made on 2026-12-13,
asked by planning.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 30b779d | M11 part 3 close-out: commit planning docs (0063 rulings M to T, P4 verification; ROADMAP) |
| part 4 P2's record (local) | d415a59 | M11 part 4 P2 record: run log, outputs, three dry runs and drivers, check |
| doc (ruling K 1) | 6e0b296 | M11 part 4 P3: commit planning docs (0064 rulings G to K, P2 verification; ROADMAP) |
| ruling J 1 (K 2) | 3c9df6a | M11 part 4 P3: three doc comments rewrapped (ruling J 1 with I 5) |
| tool (K 3, K 4) | 8362322 | M11 part 4 P3: the comparison takes the second set; a count of criteria operands |
| ruling L 3 | e064240 | M11 part 4 P3: a criterion's date text (ruling L 3) |
| ruling L 1 | 5713851 | M11 part 4 P3: the comparison takes today from the saved day (ruling L 1) |

The subjects are copied from `git log -1 --format=%s`. 3c9df6a's
subject says "I 5"; the width rule is ruling I 4 of the spec, and the
subject stays as recorded (planning's ruling O 1).

- The doc commit holds specs/0064 and ROADMAP.md alone, each named in its
  message with its sha256 (rule GN). Their sha256s equal the brief's
  (run.log line 1034).
- The ruling J 1 commit changes three files of emend-calc (`eval.rs`,
  `eval/functions.rs`, `eval/text.rs`). Every line it takes out or puts
  in is a doc comment line, and the words are unchanged (lines 1067 and
  1068).
- The tool's commit changes `tools/calc-survey` alone:
  - `byfunction.rs`;
  - `compare.rs`;
  - `compare/criteria.rs`, new;
  - `compare/tests.rs`;
  - `main.rs`.
- The ruling L 3 commit changes `eval/criteria.rs`, its tests, and one
  line of `eval/functions.rs`: the criteria functions take their name's
  offset.
- The ruling L 1 commit changes the tool's `compare.rs` and its tests.
- No file of `crates/emend` changes in the range, and neither do the
  workspace's manifest and lock (line 1104). The files of emend-calc that
  change are J 1's and L 3's alone (line 1111).
- Ruling J 2:
  - the driver's head comment names the true chain, but keeps three
    stale statements beside it: lines 5 to 11 and line 127 say the tool's
    commit is the code commit, and line 507 says the comparison is against
    part 3 P4's record, where it is against part 4 P2's. The checks
    themselves are right. The statements are corrected in part 5 P1's
    driver (ruling O 2);
  - the non-ASCII and U+2014 scan reads every file the range changes, 12
    files, with none exempt (lines 1180 and 1181).
- run.log's commits section (lines 1003 to 1183) checks every point
  above.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at 5713851 | 9630830c4422759df065e8bb54055e0b6b4a7062194a5549d7712c255ca16aa4 |
| compare.txt | calc-survey --compare's output | 7fc932cf3627d90fbc76af770d3c09241ad4112af7fbd4c624382c179a9b622f |
| criteria.txt | calc-survey --criteria's output | 35d99276f4c81c1860efc8e5a33c5b49d090cf5560f8e5fde9f5433661610056 |
| proof.txt | calc-survey --proof's output | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p4-p3-run.sh | the driver of dry3 and of the logged run | 16862d42dca53615ef9de13d5d9429cedbcc186193a3df96e33a772eb4a9c29f |
| m11p4-p3-run-dry1.sh | the driver of dry1 | 2a6b9e519db6006df3ca257edd8b0e5d65225a8932a9510300fafe00072a02c6 |
| m11p4-p3-run-dry2.sh | the driver of dry2 | 859137e884a67c47b378434e9c2926eae83ee20cf62f75cbbad811fb4a93c210 |
| dry1-run.log | dry1 at 8362322 | ce0336159234b5de5c87000a592cd42be16ccde5866b148ce485b7e248732b18 |
| dry2-run.log | dry2 at 5713851 | 65dd832795da3d85ddb399185fbc6b3e703a540d7cf49356dd83f8ee474d8707 |
| dry3-run.log | dry3 at 5713851 | a1d4dd06de358008f324ab5845740d14bbf6a23f53918bbb021b4e3369823220 |
| independent-check-1.md | the independent check's answer, verbatim | (named in the commit message) |

run.log, compare.txt, criteria.txt and proof.txt are the files the
logged run wrote, copied unchanged. Each driver's sha256 is at line 12
of its log, and the driver's text follows from line 14.

## The logged run

run.log has 2881 lines and ran from 17:42:32Z to 17:54:16Z (lines 2 and
2870). Its summary (lines 2866 to 2880):

- 241 checks and controls as expected and 0 not;
- 0 FINDING and STOP 0;
- script exit status 0;
- 0 home paths (line 2881).

- **Gate:** PASS for each of its nine steps (lines 1186 to 1194).
- **Tests:** each set passes on the host and on i686-unknown-linux-musl.

  | set | count | lines |
  |---|---|---|
  | lexer | 27 | 1235, 1272 |
  | repair | 31 | 1312, 1352 |
  | autofit and numfmt | 40 | 1402, 1452 |
  | emend-calc | 160 | 1623, 1794 |
  | calc-survey | 72 | 1878, 1962 |
  | ref-survey | 31 | 2004, 2046 |

  emend-calc's criteria tests are 9 (line 2051) and its text tests 13
  (line 2056). The repair tests run once (line 2151).
- **Dependencies:** emend-calc depends on emend with `refs`, `dates` and
  `numfmt` alone (line 1102).
- **Date-text reader:** `text_to_date` is called from eval.rs's number
  reader, criteria.rs's criterion reader and `DATEVALUE` alone (line
  1143; rulings F 7 and L 3).
- **Classes and functions:** 15 refusal classes and 52 functions (lines
  1165 and 1166).
- **Proof:** proof.txt is the same bytes as
  `records/logs/m11p1-p2/proof.txt` (line 2206).
- **Comparison:** compare.txt has 1609 lines, sha256 7fc932cf (line
  2213).
  - The second set's lines number 489 (line 2250).
  - With them removed, the rest is the same bytes as
    `records/logs/m11p4-p2/compare.txt` (line 2253; ruling K 3). No part
    2, first-set or part 4 P2 line changed.
- **Core budget:** 456360, unchanged (lines 2476 and 2477).

dry3's compare.txt and criteria.txt are the same bytes as the logged
run's.

## The second set (rulings K 3, K 5 and L 1)

A second-set cell meets all of these:

- every function it calls is among the 52, and it calls at least one;
- one of those functions is of part 4;
- it holds no name and no table reference.

Line 2298 gives:

| read | evaluated | agree | differ | refused |
|---|---|---|---|---|
| 297 | 296 | 296 | 0 | 1 |

By producer (lines 2258 to 2291):

| producer | read | agree | refused |
|---|---|---|---|
| excel | 84 | 84 (70 same double, 14 text) | 0 |
| other | 210 | 210 (96 same double, 2 to 15 digits, 112 text) | 0 |
| absent | 3 | 2 (same double) | 1 |

By function, the cells read:

| function | read | of them refused |
|---|---|---|
| DATE | 116 | 0 |
| YEAR | 117 | 0 |
| TEXT | 113 | 0 |
| TODAY | 70 | 1 |
| IF | 21 | 0 |
| LOWER | 13 | 0 |
| EDATE | 2 | 0 |
| EOMONTH | 2 | 1 |
| MAX | 2 | 0 |
| NETWORKDAYS | 2 | 0 |
| SLOPE | 2 | 0 |
| VALUE | 2 | 0 |
| CHOOSE | 1 | 0 |
| MIN | 1 | 1 |
| MONTH | 1 | 0 |
| WEEKDAY | 1 | 0 |

**The one refusal** is `today_not_given`, in workbook 6e0be3d0f2b1 (line
2292 on). Its producer is absent. The cell calls `TODAY` inside a larger
formula, the workbook holds no cell whose formula is `TODAY()` alone,
and its package holds no saved day that reads, so no date is given
(ruling L 1).

**Today's source** by key (line 2299), one per workbook, adding up to 39
(line 2300):

| source | workbooks |
|---|---|
| cell | 1 |
| saved_day | 16 |
| day_before | 0 |
| day_after | 0 |
| none | 22 |

`saved_day` covers three cases: every compared cell calling `TODAY`
agreed under the saved day; the workbook holds no compared cell calling
`TODAY`, so the saved day is the first candidate and passes; or no
candidate agreed and the tool fell back to the saved day. The third case
is 0 here (the second set differs in 0 cells). `none` is a workbook with
no saved day that reads: the tool's reader finds none when the part or
its `modified` element is missing, and also when the element is present
but does not read as `YYYY-MM-DD`. No workbook has `TODAY()`
cells that disagree. The 22 are listed by id at lines 2301 to 2323.

In dry1 the two Excel-written workbooks 18d1e8ba72b5 and 75387404b8af
had 25 cells refused as `today_not_given`. Under ruling L 1 their saved
day gives every one of those cells its cached value.

## The 52 functions (rulings K 6 and L 2)

"Proven" is by compared cells (ruling L 2). A function is proven when at
least one Excel-written cell of the first or second set calls it, and
every such cell agrees (run.log lines 2326 to 2379, from compare.txt).
The groups also use `records/logs/m11p3-p1/functions.txt` (the
`excel_function` lines, 24 functions). The list is final at part 5.

1. **Proven (14).** Each with its Excel-written compared cells:

   | function | cells | function | cells |
   |---|---|---|---|
   | IF | 85 | IFERROR | 56 |
   | AND | 24 | CHOOSE | 1 |
   | SUM | 227 | ROW | 9 |
   | COLUMN | 28 | DATE | 25 |
   | MONTH | 1 | TODAY | 69 |
   | WEEKDAY | 1 | YEAR | 26 |
   | LOWER | 13 | TEXT | 1 |

   TODAY is listed as proven by 69 Excel-written cells. 25 of them agree
   under a date the tool took from the saved day (ruling L 1). Their
   agreement proves the date arithmetic around TODAY, not where TODAY's
   value comes from. That is consistent with L 2 ("by compared cells").

2. **Compared with a refusal (0).** No Excel-written compared cell is
   refused.
3. **Called by Excel-written cells only in cells no set holds (10).** All
   of these cells hold names or table references, which are part 5's
   work: NA, ISNUMBER, SUBTOTAL, SUMIF, SUMIFS, INDEX, MATCH, VLOOKUP,
   DAY, VALUE.
4. **Called by no Excel-written cell (28):** NOT, TRUE, FALSE, ABS, MOD,
   ROUND, AVERAGE, MIN, MAX, COUNTA, LARGE, RANK, SUMPRODUCT, COUNTIF,
   COUNTIFS, AVERAGEIF, ROWS, OFFSET, DATEVALUE, EDATE, EOMONTH,
   NETWORKDAYS, LEFT, LEN, TRIM, UPPER, PMT, SLOPE.

## The criteria operands (rulings K 4 and G 5)

criteria.txt, counts alone (run.log lines 2384 to 2407). The count
covers each criterion argument of a call of `SUMIF`, `SUMIFS`,
`COUNTIF`, `COUNTIFS` or `AVERAGEIF`, in every formula cell of the
corpus, a shared formula's member included. Each argument is evaluated
from cached values. A text has its operator taken off, and the rest is
read by the number reader and then by the date reader.

The cells counted: excel 136, other 80, absent 2. The operands: 286.

| producer | text: number, serial, not read, no date, empty | not a text | refused |
|---|---|---|---|
| excel | 0, 0, 0, 44, 0 | 0 | 156 (name 96, table 60) |
| other | 0, 0, 0, 78, 0 | boolean 2 | 0 |
| absent | 2, 0, 0, 4, 0 | 0 | 0 |

- No criterion operand the evaluator reads is a date text: serial 0 and
  not read 0.
- The 156 refused operands are names (96, in f9efcac9808f) and table
  references (60, in 18d1e8ba72b5), part 5's work. The ids are from
  criteria.txt's lines by workbook.
- A reference to an empty cell counts as a number, since the evaluator
  gives it as 0.

## The [C] rule of ruling L 3

`crates/emend-calc/src/eval/criteria.rs`, under "Choices where Excel's
behaviour was not certain". A criterion's text, its operator taken off,
that reads as no number is asked of the date reader in the caller's date
system:

- a serial is a number criterion, as a number text is;
- a text the reader does not read but that Excel may read as a date is
  refused as `date_text_not_read` at the function's name;
- any other text stays a text.

A wildcard text that holds a digit and a month's name (`15 Jan*`) is
refused under this rule. The corpus counts above show the rule changes
no operand the evaluator reads, and no compared cell (the rest of
compare.txt is byte-equal). The 156 refused operands (names and tables)
were never read. The test is
`a_criterion_date_text_is_a_number_criterion_or_refused`.

## Part 4's limits (ruling K 6)

- **Currency and parentheses:** a text with a currency sign or with
  parentheses around a number is `#VALUE!` in arithmetic (part 2's
  documented rule; ruling G 5).
- **The two date-text outcomes** (rulings C and F 7):
  - a text the date reader does not read but that Excel may read as a
    date is refused as `date_text_not_read`;
  - a text that names no day, or cannot be a date, is `#VALUE!`.
- **TEXT's codes:** `TEXT` refuses every code and value that
  `records/logs/m11p4-p2/README.md`'s F 4 list names, as
  `format_code_not_read` (rulings F 4, G 1 to 4, H 1 and H 2).
- **The criteria rule as it stands:** ruling L 3 above, with the criteria
  module's other choices.
- **Autofit:** emend's renderer writes a comma after the decimal point
  instead of scaling by it. This is a note for autofit; the renderer is
  not changed in part 4 (ruling H 2).
- **Today:** a workbook with no `TODAY()` cell and no saved day leaves
  `TODAY` refused as `today_not_given` (ruling L 1). In the corpus that is
  one cell, in a workbook whose producer is absent.

## Size

At 5713851, i686 section bytes for information:

| figure | bytes | lines | earlier records |
|---|---|---|---|
| the parser | 24052 | 2719 | 24052 (part 2 P2) |
| the evaluator | 186846 | 2720 | 186334 (part 4 P2); the log gives the difference, 512, and ruling L 3 is the range's only code change to emend-calc, so the 512 is inferred to be its cost |
| emend-calc over emend with refs alone | 210898 | 2722 | 140014 (part 3 P4), 161910 (part 4 P1), 210386 (part 4 P2) |
| numfmt over a build with dates alone | 52528 | 2858 | 52528 (part 4 P2) |
| the core's budget | 456360 | 2476 | 456360 |

## The dry runs

Three dry runs ran.

- **dry1:** at 8362322 with driver 2a6b9e51 (dry1-run.log lines 2783 to
  2797).
  - Result: 230 as expected, 0 not, 0 FINDING, exit 0.
  - The second set read 297 cells: 271 agree, 0 differ and 26 refused
    as `today_not_given` (25 of them in Excel-written workbooks).
  - Planning's ruling L answered the stop report's two questions. L 1 is
    the maintainer's decision on today's date, and L 2 defines "proven".
    L 3 sets the criteria rule.
  - The fixes are e064240 (L 3) and 5713851 (L 1).
- **dry2:** at 5713851 with driver 859137e8 (dry2-run.log lines 2861 to
  2875).
  - Result: 240 as expected, 1 not, 0 FINDING, exit 1.
  - The failure was the driver's own: the check of `text_to_date`'s
    callers still expected two files, eval.rs and dates.rs (dry2-run.log
    line 1138). Ruling L 3 had added criteria.rs as a third.
  - The code was as ruling L says. Ruling M named the fix, in the driver
    alone: the expected list becomes eval.rs, criteria.rs and dates.rs.
- **dry3:** at 5713851 with driver 16862d42, dry2's with that list and
  its head comment changed. 241 as expected, 0 not, 0 FINDING, exit 0
  (dry3-run.log lines 2866 to 2880). Planning gave its word in ruling N.

run.log differs from dry3-run.log only in these:

- the timestamps;
- the free space;
- the build and test times;
- the order of test and compile lines;
- the size of the run's target directory.

## The independent check

A fresh agent was given only these:

- specs/0064 as committed;
- rulings L, M and N as their messages give them;
- the five commits' diffs and stats (6e0b296 to 5713851);
- part 4 P2's compare.txt;
- part 3 P1's functions.txt;
- run.log and the three dry logs;
- compare.txt, criteria.txt, proof.txt and the three drivers;
- this README as a draft.

It answered the three questions of CLAUDE.md. Its answer is
independent-check-1.md, verbatim.
