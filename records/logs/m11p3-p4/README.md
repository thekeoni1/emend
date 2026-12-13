# Milestone 11 part 3 P4: lookup and reference, and the first-set comparison

Spec: `specs/0063-calc-functions-first-set.md`, "Lookup and the
comparison (P4)". It is read with planning's rulings K and L, which are
in specs/0063 at the doc commit, and M to R. M to R were given
2026-12-13 by message and drafted outside the tree, so the tree stayed
clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 3c6dc15 | M11 part 2 close-out: the size paragraph names the refs row's record |
| P3's record (local) | 1f2b4f8 | M11 part 3 P3 record: run log, outputs, both dry runs and drivers, check |
| doc | 3421e2d | M11 part 3 P4: commit planning docs (0063 rulings I to L, P3 verification; ROADMAP) |
| code 1 (ruling K) | b9562f9 | M11 part 3 P4: three document corrections; the array check narrowed |
| code 2 (ruling L) | c383d81 | M11 part 3 P4: lookup and reference, the SUBTOTAL question, one list |
| code 3 (ruling L) | 1b68a62 | M11 part 3 P4: the comparison takes the first-set cells |
| code 4 (ruling M) | 789bfda | M11 part 3 P4: one round of diagnosis under diag keys |
| code 5 (ruling N) | 3f12d43 | M11 part 3 P4: SUBTOTAL skips filtered and hidden rows |
| code 6 (ruling N) | f7b5c6c | M11 part 3 P4: the caller's row states; three more diag questions |
| code 7 (ruling O) | f829249 | M11 part 3 P4: a merged range gives its top-left cell |
| code 8 (ruling O) | 609bab5 | M11 part 3 P4: the filter answer named; the caller gives merged ranges |

The subjects are copied from `git log`; the base's is not in the staged
primaries (run.log names 3c6dc15 without it).

Codes 1, 2, 5 and 7 change crates/emend-calc alone. Codes 3, 4, 6 and 8
change tools/calc-survey alone. The run checks this (run.log, the
commits' section).

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at 609bab5 | 547e5ef4ed3273ea5a6cfb6b8098677a404623fdcd9f6444819e15e4bd7a5468 |
| compare.txt | calc-survey --compare's output | 8a0c05ba1277d931ec0d8cacd3f57673e6ec195a9e788991bb684bf62c8f61b4 |
| proof.txt | calc-survey --proof's output | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| tables.awk | reproduces the tables below from compare.txt | 3dceaa3a15614db5f2327fdeb42e605f906967ade444cf0d54cfb16b96d9212f |
| m11p3-p4-run.sh | the driver of dry6 and of the logged run | 89d4f3f651c3278474ce7e9655e2914ce2cffbc75f98b635df26e2a814d324ef |
| m11p3-p4-run-dry5.sh | the driver of dry5 | b8b7f939c2f09b5fdbf5c7bbfb0fa982f8c6792ef31432defb505ab11c020fff |
| m11p3-p4-run-dry4.sh | the driver of dry4 | dcf508e0b4aac52d716e0bd06d75304261e7a931bb1c8cb22f7243436fb126aa |
| m11p3-p4-run-dry3.sh | the driver of dry3 | aa9069a0738eaa93d6323e4a0c552d07e69c36eeff87e5d19514d8fc23e48c19 |
| m11p3-p4-run-dry2.sh | the driver of dry2 | b4857f03f0013a71e9d3b1ac954937bfb30fece66a06ce5ac1558a508ff2c162 |
| m11p3-p4-run-dry1.sh | the driver of dry1 | b86f7f51a456e19e2761af266f8515fb04ca4eb2f8aae706a8c4168b28978c18 |
| dry1-run.log | dry1 at 1b68a62 | 447f6d4b90d0536d6a5ae596d209b8d188a1c3fc64ca9a623e58465e3bb1e4a6 |
| dry2-run.log | dry2 at 789bfda | 31ea87c4be7e024376facf00d5b1d5f86c7002ea2a0b436e429ecf0f5f4f980a |
| dry3-run.log | dry3 at f7b5c6c | eed0e58c98696a9a3315deada358a029cfd9f33639a11abb98bbc37c1fc84a40 |
| dry4-run.log | dry4 at 609bab5, ended in the commits' checks | 95adf530b0270a5d3782b73a32e010cc0f580c6f56f4ceccc3e6ae2c46b92855 |
| dry5-run.log | dry5 at 609bab5 | 6526057a71b8310dad9f18e0dc09f63d1f54e9ae9cd0379202ae3729a5566e4b |
| dry6-run.log | dry6 at 609bab5 | 912c7edf0bf49b18caf85759f2c1e2e1ace962e21fcd4d281806da3be8ea1d9e |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

run.log, compare.txt and proof.txt are the files the logged run wrote,
copied unchanged. dry6's compare.txt is the same bytes as the logged
run's, and so is dry5's (run.log line 1870 gives the sha256).

Each driver after dry1's was made from the one before it by a generator
script in the session's scratch directory. The generator took commit
hashes from `git rev-parse`, file lists from `git diff` and file hashes
from sha256. Each driver's sha256 is at its log's line 12; line 13 is the
header `# this script, as run:` and the driver's text follows from line
14.

## The logged run

run.log, 2706 lines, 06:59:09Z to 07:09:43Z: 167 checks and controls as
expected, 0 not, 0 FINDING, STOP 0, exit status 0, 0 home paths (lines
2691 to 2706). The gate printed PASS for each of its nine steps (line
1068). emend-calc's 112 tests pass on the host and on
i686-unknown-linux-musl (lines 1409, 1532); calc-survey's 63 do too
(lines 1607, 1682). The core's budget is 456360 (line 2466).

The comparison (lines 1870 to 2308):

- compare.txt has 1096 lines and exits 0; the 39 workbooks are read and
  both sets account for every cell (lines 1870, 1875).
- Part 2's cells: read 260730, evaluated 260730, refused 0 (line 1878).
- The first-set cells are P1's: 320, 354 and 274 by producer (line 1923).
- Against dry3's compare.txt, with the diag lines aside, 77 lines change,
  and 0 of them fall outside the workbooks f3a462783621, 80adab651c77
  and d8245b84086f, their keys' totals and the agree and differ
  summaries (lines 2223 to 2225).
- Part 2's Excel-written cells: 148 read, 148 agree (text 16), differ 0
  (lines 2304, 2305).
- The first set, producer other: differ 46. first_agree 807 and
  first_differ 137; part 2's agree 260712 and differ 18 (lines 2306,
  2307).

## The tables

The tables below are tables.awk's output over compare.txt, copied
unchanged:

    awk -F'\t' -f records/logs/m11p3-p4/tables.awk records/logs/m11p3-p4/compare.txt

### By producer

| set | producer | read | evaluated | agree.same_double | agree.digits_15 | agree.text | agree.boolean | agree.error | differ | refused.array |
|---|---|---|---|---|---|---|---|---|---|---|
| first | excel | 320 | 320 | 264 | 0 | 56 | 0 | 0 | 0 | 0 |
| first | other | 354 | 350 | 213 | 91 | 0 | 0 | 0 | 46 | 4 |
| first | absent | 274 | 274 | 86 | 4 | 93 | 0 | 0 | 91 | 0 |
| part2 | excel | 148 | 148 | 132 | 0 | 16 | 0 | 0 | 0 | 0 |
| part2 | other | 260492 | 260492 | 195608 | 64870 | 0 | 0 | 0 | 14 | 0 |
| part2 | absent | 90 | 90 | 86 | 0 | 0 | 0 | 0 | 4 | 0 |

Every cell in an Excel-written workbook agrees: 320 of the first set's
and 148 of part 2's.

### Differences by cause, set first

| id | producer | differ | N 1 fewer digits | N 2 booleans | N 2 COUNTIF | N 3 last digits | P 3 SUBTOTAL | check |
|---|---|---|---|---|---|---|---|---|
| 15205770ae5c | absent | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| 453a166dcdfe | absent | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| 6e0be3d0f2b1 | absent | 88 | 88 | 0 | 0 | 0 | 0 | 0 |
| 80adab651c77 | other | 44 | 0 | 40 | 1 | 2 | 1 | 0 |
| 91d2bdffa46a | absent | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| d8245b84086f | other | 2 | 0 | 0 | 0 | 2 | 0 | 0 |
| all | | 137 | 91 | 40 | 1 | 4 | 1 | 0 |

### Differences by cause, set part2

| id | producer | differ | N 1 fewer digits | N 2 booleans | N 2 COUNTIF | N 3 last digits | P 3 SUBTOTAL | check |
|---|---|---|---|---|---|---|---|---|
| 15205770ae5c | absent | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| 16c3be622455 | other | 7 | 0 | 0 | 0 | 7 | 0 | 0 |
| 91d2bdffa46a | absent | 3 | 3 | 0 | 0 | 0 | 0 | 0 |
| ae7e17525a35 | other | 7 | 0 | 0 | 0 | 7 | 0 | 0 |
| all | | 18 | 4 | 0 | 0 | 14 | 0 | 0 |

The script takes each difference's cause from its diag keys (tables.awk's
header says how); the check column is 0 when every difference has one
cause.

## The differences by cause, all stated limits

1. N 1, fewer digits written. The computed number, rounded to the
   significant digits the cached value is written with, equals it
   (diag key b.equal_at_cached_digits.yes). First set: 91, all in
   workbooks that state no producer (6e0be3d0f2b1 88, 15205770ae5c 1,
   453a166dcdfe 1, 91d2bdffa46a 1). Part 2: 4, in 91d2bdffa46a (3) and
   15205770ae5c (1). These are the four cells specs/0062's ruling N 2
   recorded as a stated limit whose cause the counts could not
   determine (ruling R 2: "no cause"); they are now under N 1.
2. N 2, booleans written as numbers. 40 cells in 80adab651c77 (other)
   compute TRUE or FALSE where the cached value is the number 1 (26
   cells) or 0 (14 cells) (diag c). The COUNTIF cell of the same
   workbook has a boolean criterion (it calls TRUE) over an area whose 40
   cells in use all hold cached numbers: computed 0, cached 26 (diag e).
   That those 40 cells are the boolean_number cells is a reading, not a
   key; 26 is the count of TRUE among them (diag c).
3. N 3, last digits. Four SUM cells, two in 80adab651c77 and two in
   d8245b84086f (other), with gaps below 1e-12 that the cached text does
   not round to (diag d). This is the class of specs/0062's fourteen,
   which are part 2's 14 here (16c3be622455 7, ae7e17525a35 7).
4. P 3, the SUBTOTAL cell. 80adab651c77's SUBTOTAL(9, ...) cell: a
   workbook of another application whose cached value leaves out a
   hidden row that its part does not mark as filtered (diag f: function
   9, autoFilter yes, 1 hidden row, filter_criterion no,
   hidden_row_is_filter_first no; band 1e-3_to_1).

## The two rules the comparison found and fixed

1. A merged range gives its top-left cell (ruling O 2, code 7). The three
   part-2 cells of f3a462783621 (excel) computed #VALUE! where Excel
   cached a text. Each reads one block, its sheet named, that is exactly
   a merged range of that sheet and holds neither the own row nor the
   own column; the
   cached text is the block's top-left cell and the block's other cells
   are empty (dry3, diag a). The evaluator now asks the caller
   (`Cells::is_merged`, default no). Where one value is needed, an area
   that is exactly a merged range gives its top-left cell, wherever the
   own cell is and when it is not known. The three cells agree now.
2. SUBTOTAL and row states (ruling N 4, code 5). The evaluator asks the
   caller a row's state (`Cells::row_state`: shown, hidden by a filter,
   hidden by hand; default shown). SUBTOTAL 1 to 11 skips rows a filter
   hides; 101 to 111 skips those and rows hidden by hand.

The tool's filter answer (ruling O 1, code 8): a hidden row is hidden by
a filter only when the sheet's first autoFilter holds a filterColumn and
the row is inside the filter's rows below its first. Any other hidden
row is hidden by hand. Under this answer, d8245b84086f's SUBTOTAL cell
agrees and 80adab651c77's is the stated limit P 3. Neither autoFilter
holds a filterColumn (diag f.filter_criterion.no 2). The rule of code 6
(any hidden row inside the autoFilter's rows is filtered) made
80adab651c77's cell agree and d8245b84086f's differ (dry3, the FINDING).

## The refusals

4 first-set cells, all LARGE over an array constant, are refused as
array: 0fbf4e5e3be9 2 and 885819a9642e 2 (both other).

## Size

At 609bab5 (run.log lines 2680 to 2683), section bytes, for
information:

- the parser: 24052 (part 2 P2's record: 24052);
- the evaluator: 115962 (P3's record: 104222; +11740);
- emend-calc over emend with refs alone (eval consumer less lexer
  consumer, ruling L 9): 140014 (part 2's record: 84934; +55080).

The figures were the same in dry1, dry2, dry3, dry5 and dry6; dry4 did
not reach the sizes.

## The rules of this phase, for part 6's Excel check

[D] as Microsoft's documentation states; [C] a choice made here where
Excel's behaviour was not certain; planning's: a rule ruled by planning.

- [D] INDEX: row and column from 1; 0 gives the whole column or row; a
  reference of one row (column) takes its one number as the column
  (row); past the reference is #REF!; INDEX gives a reference.
- [D] MATCH types 0, 1 (default) and -1, with the wildcards for type 0;
  not found is #N/A.
- [D] VLOOKUP approximate unless FALSE or 0; a column below 1 is #VALUE!,
  past the table #REF!.
- [D] ROW and COLUMN with no argument give the own cell's; ROWS gives
  the rows; OFFSET moves and resizes, leaving the sheet is #REF!.
- [D] SUBTOTAL 1 to 11 skips rows a filter hides, 101 to 111 rows hidden
  by hand too (the caller question is planning's, ruling N 4).
- [C] Numbers that pick a row, column, area, height or width are
  truncated toward 0; a missing one is 0.
- [C] The approximate search is a binary search over the positions in
  use, stepping down past values of another kind.
- [C] An exact match is between values of the same kind alone; error and
  empty cells match nothing.
- [C] MATCH's type is not truncated (0.5 is 1); an empty value sought is
  #N/A; an array of more than one row and column is #N/A.
- [C] INDEX: a 2-D reference with no column gives a whole row; a
  negative row or column is #VALUE!; area 1 alone; a value is an array
  of one.
- [C] VLOOKUP: an empty cell found gives 0; a missing fourth argument is
  FALSE.
- [C] OFFSET: a height or width of 0 is #REF!; a negative one counts up
  or left; an array of values is #VALUE!.
- [C] ROW and COLUMN of an area give its top row or left column; of a
  value, #VALUE!; with no argument and no own cell known, refused as
  area.
- [C] ROWS of a value is 1; its argument is an array place (accepted at
  ruling M).
- planning's (rulings I 1, K 2): the arguments Excel reads as arrays
  (SUMPRODUCT's, the first of LARGE, INDEX and ROWS, the second of MATCH
  and VLOOKUP) are refused as array_argument when they would need array
  arithmetic.
- planning's (ruling O 2): an area that is exactly a merged range gives
  its top-left cell where one value is needed, the own cell inside,
  outside or unknown; one row or column more or less is not the range.
  Found from three cells of one Excel-written workbook, the own cell
  outside the range in each; the implementing session suggests part 6's
  Excel check also asks it with the own cell inside.
- The tool (not the evaluator), [C] and planning's: shared-formula
  members take the master's text moved by their offset; a sheet's cells
  in use are the last row and column its part writes; a member holds a
  SUBTOTAL when its master does; the filter answer of ruling O 1.

## The dry runs

- dry1 at 1b68a62, driver b86f7f51: 132 as expected, 0 not, exit 0.
  Ruling M asked for one round of diagnosis under diag keys (code 4).
- dry2 at 789bfda, driver b4857f03: 138/0/0, exit 0; the lines other
  than diag's equal dry1's. Ruling N: the classes N 1 to 3 stated
  limits; SUBTOTAL fixed (codes 5, 6); three more questions on the
  Excel-written cells.
- dry3 at f7b5c6c, driver aa9069a0: 149 as expected, 3 not, 1 FINDING,
  exit 1. 80adab651c77's SUBTOTAL cell agreed, but d8245b84086f's,
  which agreed before, differed. Ruling O named the tool's filter
  answer and fixed the merged ranges (codes 7, 8).
- dry4 at 609bab5, driver dcf508e0: the log ends after 895 lines, in the
  commits' checks, with no summary and no exit-status line (the command
  that started it reported exit 1; that is not in the log). Two findings: code 8's
  message has a body line that begins "outcome: ", which the message
  check read as a second trailer; and that check's shell text ran in
  the driver's own shell, so its failure ended the run. Ruling P: the
  message stays as written (nothing is amended), the check reads the
  last paragraph's trailers and refuses a Claude-Session line, and
  every check given shell text with `eval` now runs it in a subshell
  (`sub`); two `eval "$COUNT"` lines that evaluate only `same ...` and
  cannot exit stay as they were (m11p3-p4-run.sh lines 427, 436).
- dry5 at 609bab5, driver b8b7f939: 166 as expected, 1 not, exit 1. The
  one not as expected is the first set's other-producer differ count:
  46, against the 45 the driver expected.
- dry6 at 609bab5, driver 89d4f3f6: 167/0/0, exit 0. Ruling R gave the
  word for the logged run with that driver.

The figure 45 was two slips. The implementing session's dry4 report
gave 45 for the other producer's first-set differences in a build that
no run recorded. By that session's own account the figure was inferred
from the two SUBTOTAL cells changing places, not read from the output;
no recorded file holds that build's output. Planning took the figure
into ruling P 3 (rulings P 3 and Q 1). Ruling Q set the expectation to
46. The count was 46 in dry1, dry2, dry3, dry5, dry6 and the logged run.

## The independent check

A fresh subagent was given the spec (rulings K and L in it), rulings M
to R verbatim, the doc commit's stat, the eight code commits' messages
and diffs (b9562f9 to 609bab5), this README as a draft, run.log,
compare.txt, proof.txt, tables.awk, the six dry logs and all six
drivers. It answered three questions; its answer is in
independent-check-1.md and in the record commit's message, verbatim.

Its answer finds no defect in the code and no required line missing.
The README's text faults it found were fixed before this commit: the
base commit's subject (3.13), the quoted words of specs/0062 (3.14),
dry4's exit status (3.15), the account of the 45 (3.16), the COUNTIF
sentence and the subshell sentence (3.17), the echo's first line (3.18),
dry1's 46 (3.19) and the list of what it was given (3.20).

Its other points stand as written, unchanged here:

- 1.8: two sides of "one less" of the merged range (top row, left
  column) have no test; the code compares the exact range.
- 1.9 (a): the two O 1 diag keys count per SUBTOTAL call, not per cell;
  in this corpus the totals are 2, one per workbook.
- 1.9 (b), (c): the filterColumn is read in the first autoFilter
  element, the rows from the first whose ref reads; and a self-closing
  autoFilter is told by its last attribute byte.
- 1.9, the stale comment: code 4's comment that the raw part is read
  "for the diagnosis alone" is no longer true since codes 6 and 8 (the
  row states and merged ranges come from it). Left for planning.
- 3.2 (tables.awk): "N 3 last digits" is the remainder of
  b.equal_at_cached_digits.no after the COUNTIF and SUBTOTAL cells; for
  part 2's 14 the label rests on ruling N 3 and specs/0062.
