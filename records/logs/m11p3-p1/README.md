# Milestone 11 part 3 P1: the count by producer and function

Spec: `specs/0063-calc-functions-first-set.md`, "The count by producer
(P1)", with `specs/0062` rulings O 2 and S (in specs/0062 at the doc
commit) and planning's P1 brief and `specs/0063` rulings A (dry1's
driver fault) and B (the word), given 2026-12-13 by message and drafted
outside the tree, so the tree stayed clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 3c6dc15 | M11 part 2 close-out: the size paragraph names the refs row's record |
| part 2 close-out record (local) | 09fc4d8 | M11 part 2 close-out record: pre, post, push output, scripts, two dry runs, check |
| doc | 604755f | M11 part 3 P1: commit planning docs (0063 approved; 0062 rulings Q to S, close-out verification; ROADMAP) |
| code | e6ccf42 | M11 part 3 P1: calc-survey --functions; the exact producer match; ruling S |

Commit subjects are from `git log`. The code commit replaced, by
amendment before any run or report (the implementing session's account;
all three logs run at e6ccf42), a first version 99ec8e4 that put the function name in the middle of its
keys and counted "not called" against the 41 functions cells call
instead of the 52. Ruling A 3: from now on a fault found in a commit is
fixed by a new commit.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at e6ccf42: the environment, the commits, the gate, the tests on both targets, the survey, the parser's proof, the comparison, the count, the end checks | 9a214167d86a06283d09e569fd4221c4ae490cb91b6f20f526e1e01befb25537 |
| functions.txt | calc-survey --functions' output: ids, keys, counts and listed function names | 41e3d00c021dd689f28f88ba5e7e506eb4baaed6ee6f4cd5c621fdfae91e8a15 |
| compare.txt | calc-survey --compare's output | b156c3c1820fdfd39355bf42b9d2f488b3707904cbd084cd035f5edd763384aa |
| survey.txt | calc-survey's survey output | d6b96f2cb8a1d8b3fb9635dc567c2b2c38c8f525b896062352b12d4c04f09ce9 |
| proof.txt | calc-survey --proof's output | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p3-p1-run.sh | the driver of dry2 and of the logged run | fdb3f0256388372bb5a7e6dc8c40a9d354236e45e2cee1bcac0c3f3881a23451 |
| m11p3-p1-run-dry1.sh | the driver of dry1 | a881be77f3962fb769b4201cba4514e8573a5f1035b95b03f5d04f131f157d5d |
| dry1-run.log | dry1: 110 as expected, 1 not, exit 1 | 0cb690e880fa2551b3c36cdc6458bcad2bc8d012a6cf17613261569a292819d8 |
| dry2-run.log | dry2: 111 as expected, 0 not, exit 0 | 4a6302a8654f0f418b39d07233109e21710beb8ad21a33906da2e4768a19e4ae |
| fntables.awk | the script that computes the tables below from functions.txt | c64de7482ec6d2385c51b0ff61a7b7d5bab43864a82ac21fed5cef9da97a4ee5 |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

The independent check's findings 3 (c), (d) and (e) were corrected in
this file before the commit, and 3 (a) and (b) given their source; its
answer is kept as it was given.

The four outputs are the files the logged run wrote, copied unchanged.
functions.txt is the same bytes as dry1's and dry2's.

## The logged run

run.log: 111 checks and controls as expected, 0 not, 0 FINDING lines,
STOP 0, script exit 0, 0 home paths (lines 1614 to 1626). Started
2026-12-13T02:51:30Z, ended 03:01:12Z.

- The gate printed PASS for each of its nine steps (line 604).
- calc-survey has 54 tests on each target (lines 1012, 1078), 5 of them in byfunction (line 1185); the exact producer match's test passed on both (line 1186).
- The plain survey is the same bytes as `records/logs/m11p2-p3/survey.txt` (line 1236); the proof as `records/logs/m11p1-p2/proof.txt` (line 1276).
- The comparison's producer totals are 17, 17 and 5 (line 1287), and compare.txt is the same bytes as `records/logs/m11p2-p3/compare.txt` (line 1289): the exact producer match changes nothing in the corpus.
- The count (lines 1294 to 1604): every line is an allowed line; the producers are 17, 17 and 5 and each workbook's is the comparison's; its formula cells, 263528, are the survey's; for each producer and function the cells equal the sum of their plan keys, and so do the first-set cells.

## dry1 (ruling A)

dry1 failed one check (dry1-run.log line 1296): the driver's key
pattern for functions.txt allowed no digit in a key's first part, and
refused the tool's fixed summary key `functions_called_outside_the_52`.
The tool's output was allowed output. Under ruling A the pattern's first
part was widened and the line added to the pattern's control, whose
message changed from "three" to "four" allowed lines with it; nothing
else changed, and dry2 passed.

## The tables (ruling B 2)

Computed from functions.txt with:

    awk -F'\t' -f records/logs/m11p3-p1/fntables.awk records/logs/m11p3-p1/functions.txt

A formula cell calls a function when its text, or a shared member's
master's text, holds a call of it; it is counted once per function.
The 52 are the 33 of the first set and the 19 of part 4
(`specs/0063`), the listed functions of
`records/logs/m10p1-p2/survey.txt`. The producer is read from the
Application element of `docProps/app.xml`, matched by its exact local
name (`specs/0062` ruling O 2).

## The 52 by producer: formula cells that call each

| function | set | excel | other | absent | called by a cell |
|---|---|---|---|---|---|
| IF | first | 117 | 140 | 173 | yes |
| IFERROR | first | 70 | 26 | 279 | yes |
| AND | first | 30 | 0 | 1 | yes |
| NOT | first | 0 | 0 | 0 | no |
| TRUE | first | 0 | 28 | 0 | yes |
| FALSE | first | 0 | 14 | 0 | yes |
| NA | first | 26 | 0 | 0 | yes |
| ISNUMBER | first | 6 | 0 | 1 | yes |
| CHOOSE | first | 2 | 0 | 0 | yes |
| ABS | first | 0 | 0 | 0 | no |
| MOD | first | 0 | 0 | 0 | no |
| ROUND | first | 0 | 272 | 0 | yes |
| SUM | first | 314 | 92 | 8 | yes |
| AVERAGE | first | 0 | 4 | 1 | yes |
| MIN | first | 0 | 0 | 1 | yes |
| MAX | first | 0 | 4 | 0 | yes |
| COUNTA | first | 0 | 0 | 0 | no |
| LARGE | first | 0 | 4 | 0 | yes |
| RANK | first | 0 | 24 | 0 | yes |
| SUBTOTAL | first | 216 | 2 | 0 | yes |
| SUMPRODUCT | first | 0 | 2 | 0 | yes |
| SUMIF | first | 28 | 46 | 0 | yes |
| SUMIFS | first | 108 | 0 | 0 | yes |
| COUNTIF | first | 0 | 8 | 2 | yes |
| COUNTIFS | first | 0 | 0 | 2 | yes |
| AVERAGEIF | first | 0 | 26 | 0 | yes |
| INDEX | first | 253 | 2 | 0 | yes |
| MATCH | first | 216 | 2 | 0 | yes |
| VLOOKUP | first | 7 | 2 | 0 | yes |
| ROW | first | 225 | 0 | 0 | yes |
| ROWS | first | 0 | 0 | 0 | no |
| COLUMN | first | 28 | 0 | 0 | yes |
| OFFSET | first | 0 | 0 | 0 | no |
| DATE | part 4 | 43 | 90 | 1 | yes |
| DATEVALUE | part 4 | 0 | 0 | 0 | no |
| DAY | part 4 | 4 | 0 | 0 | yes |
| EDATE | part 4 | 0 | 2 | 0 | yes |
| EOMONTH | part 4 | 0 | 0 | 2 | yes |
| MONTH | part 4 | 12 | 0 | 0 | yes |
| NETWORKDAYS | part 4 | 0 | 2 | 0 | yes |
| TODAY | part 4 | 69 | 0 | 1 | yes |
| WEEKDAY | part 4 | 5 | 0 | 0 | yes |
| YEAR | part 4 | 34 | 90 | 1 | yes |
| LEFT | part 4 | 0 | 0 | 0 | no |
| LEN | part 4 | 0 | 0 | 0 | no |
| LOWER | part 4 | 14 | 0 | 0 | yes |
| TEXT | part 4 | 6 | 112 | 8 | yes |
| TRIM | part 4 | 0 | 0 | 0 | no |
| UPPER | part 4 | 0 | 0 | 0 | no |
| VALUE | part 4 | 1 | 2 | 0 | yes |
| PMT | part 4 | 0 | 2 | 0 | yes |
| SLOPE | part 4 | 0 | 2 | 0 | yes |

- excel: called 24 (first set 15, part 4 9); not called 28
- other: called 26 (first set 18, part 4 8); not called 26
- absent: called 14 (first set 9, part 4 5); not called 38

## Called by cells of Excel-written workbooks

| function | set | cells |
|---|---|---|
| IF | first | 117 |
| IFERROR | first | 70 |
| AND | first | 30 |
| NA | first | 26 |
| ISNUMBER | first | 6 |
| CHOOSE | first | 2 |
| SUM | first | 314 |
| SUBTOTAL | first | 216 |
| SUMIF | first | 28 |
| SUMIFS | first | 108 |
| INDEX | first | 253 |
| MATCH | first | 216 |
| VLOOKUP | first | 7 |
| ROW | first | 225 |
| COLUMN | first | 28 |
| DATE | part 4 | 43 |
| DAY | part 4 | 4 |
| MONTH | part 4 | 12 |
| TODAY | part 4 | 69 |
| WEEKDAY | part 4 | 5 |
| YEAR | part 4 | 34 |
| LOWER | part 4 | 14 |
| TEXT | part 4 | 6 |
| VALUE | part 4 | 1 |

## Not called by any cell of an Excel-written workbook (decision 2: not yet proven against Excel)

- first set (of 33): 18: NOT, TRUE, FALSE, ABS, MOD, ROUND, AVERAGE, MIN, MAX, COUNTA, LARGE, RANK, SUMPRODUCT, COUNTIF, COUNTIFS, AVERAGEIF, ROWS, OFFSET
- part 4 (of 19): 10: DATEVALUE, EDATE, EOMONTH, NETWORKDAYS, LEFT, LEN, TRIM, UPPER, PMT, SLOPE

## Called by no formula cell of any producer

- first set: 6: NOT, ABS, MOD, COUNTA, ROWS, OFFSET
- part 4: 5: DATEVALUE, LEFT, LEN, TRIM, UPPER
- together: 11

## First-set formula cells by producer and plan key

| producer | plan key | cells |
|---|---|---|
| excel | part3_4 | 154 |
| excel | part5 | 166 |
| other | kept_array | 4 |
| other | part3_4 | 350 |
| absent | part3_4 | 107 |
| absent | part5 | 167 |
| excel | all | 320 |
| other | all | 354 |
| absent | all | 274 |
