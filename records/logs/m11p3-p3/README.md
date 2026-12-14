# Milestone 11 part 3 P3: the cells in use, nine aggregates, five by criteria

Spec: `specs/0063-calc-functions-first-set.md`, "Aggregates (P3)". It is
read with planning's rulings: G (the P2 check's ROUND finding and its
document fixes), H (the P3 brief), I (two corrections after dry1) and J
(the word). G and H are in specs/0063 at the doc commit. I and J were
given 2026-12-13 by message and drafted outside the tree, so the tree
stayed clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 3c6dc15 | M11 part 2 close-out: the size paragraph names the refs row's record |
| P2's record (local) | 283cfba | M11 part 3 P2 record: run log, outputs, both dry runs and drivers, check |
| doc | eab4cf7 | M11 part 3 P3: commit planning docs (0063 rulings E to H, P2 verification; ROADMAP) |
| code 1 (ruling G) | 36d1fac | M11 part 3 P3: ROUND at exactly 15 digits; documents of ruling G |
| code 2 (ruling H) | 5aa3fe6 | M11 part 3 P3: the cells in use, nine aggregates, five by criteria |
| code 3 (ruling I) | f3051e1 | M11 part 3 P3: arguments read as arrays, number criteria, SUBTOTAL limit |

The commit subjects are copied from `git log` (the base's subject is not
in the staged primaries; run.log line 678 names 3c6dc15).

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at f3051e1 | ea81da9ae9ee63b7e993570b3cde348f903ff21a3f2074d9817dc207088988a0 |
| compare.txt | calc-survey --compare's output, from the unchanged tool | b156c3c1820fdfd39355bf42b9d2f488b3707904cbd084cd035f5edd763384aa |
| proof.txt | calc-survey --proof's output | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p3-p3-run.sh | the driver of dry2 and of the logged run | 8f5557ddff04daf141a0fabe2a537e986e7b9084116499113edf9cc9820b614e |
| m11p3-p3-run-dry1.sh | the driver of dry1 | 88c8beb08d5cd301f4068fbd0afbfa9dafb441fc25ffba2d453dff4f003d45cc |
| dry1-run.log | dry1 at 5aa3fe6: 110 as expected, 0 not, exit 0 | 0465718763c4809be2cf167676c42e1079c3631f3b037dae1e76b81baa23851f |
| dry2-run.log | dry2 at f3051e1: 114 as expected, 0 not, exit 0 | e29c8d86c890fe479c7775b67d39612bdc25fcbac53cca5feff2b977bc569c6d |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

run.log, compare.txt and proof.txt are the files the logged run wrote,
copied unchanged. dry1's and dry2's compare.txt are the same bytes as
the logged run's.

### The drivers

The driver is P2's (`records/logs/m11p3-p2/m11p3-p2-run.sh`, sha256
726415e3...), changed by a generator script. The generator took every
commit hash from `git rev-parse` and every file hash from sha256 (ruling
H 8). It changed the commits' checks (one doc commit and two code
commits), the test counts, the named tests, the size notes, and it
added a check that prints the refusal keys (ruling H 7). That driver,
sha256 88c8beb0..., ran dry1.

After ruling I, the same generator wrote the driver over its own file.
The new driver adds the third code commit and its file list, the
`array_argument` key, emend-calc's 100 tests (eval::aggregate 12) and
one named test, and names ruling I in its comments and log title. The
two drivers differ in 48 diff lines. That driver, sha256 8f5557dd...,
ran dry2 and the logged run.

How dry1's driver was recovered (ruling J 3): before the generator
wrote over it, the file had been copied into the session's scratch
directory. dry1-run.log also echoes the driver as it ran: line 12 gives
its sha256, 88c8beb0..., line 13 is the header `# this script, as run:`,
and the lines from 14 give its text, each prefixed with `#     `. Taking those lines and removing the prefix gives
a file whose sha256 is 88c8beb0... and which is the same bytes as the
copy. That file is m11p3-p3-run-dry1.sh.

## The logged run

run.log ends with 114 checks and controls as expected, 0 not, 0 FINDING
lines, STOP 0, script exit 0, and 0 home paths (lines 1819 to 1834). It
started 2026-12-13T05:00:48Z and ended 05:11:07Z. The driver's sha256
is 8f5557dd... (line 12).

- The commits:
  - The parent chain is code 3, code 2, code 1, the doc commit, then P2's record (lines 674 to 677).
  - The doc commit names ROADMAP.md and specs/0063 alone, with the brief's sha256 (lines 683 to 685).
  - Code 1 names area.rs, functions.rs and the functions tests alone (line 690); its message names ruling G (line 696).
  - Code 2 names ten files in crates/emend-calc (line 708); its message names ruling H (line 733).
  - Code 3 names six files in crates/emend-calc (line 741); its message names ruling I (line 742).
  - No file outside crates/emend-calc changed (line 710).
  - emend-calc depends on emend with `refs` alone (line 714), and its one mention of unsafe is `#![forbid(unsafe_code)]` (line 717).
  - eval.rs calls eval_one once and evaluate never. functions.rs, area.rs, aggregate.rs and criteria.rs call neither (lines 730, 732).
- The refusal keys are `function name table array area range_operator union_operator intersection_operator cell_refused argument_count unbounded_area array_argument` (lines 756, 757).
- The gate printed PASS for each of its nine steps (line 772).
- Tests, on the host and on i686:
  - refs 58, repair 31, emend-calc 100, calc-survey 54, ref-survey 31 (lines 842 to 1428).
  - emend-calc by module: parser 17, eval 31, eval::aggregate 12, eval::area 7, eval::criteria 8, eval::functions 15, value 10 (lines 1429 to 1435).
  - The 22 named tests passed on both targets (lines 1436 to 1457).
- The parser's proof: 262987 read, parsed and printed back equal, 0 unequal, 0 refused (line 1509). proof.txt is the same bytes as `records/logs/m11p1-p2/proof.txt` (line 1512).
- Part 2's comparison, with the tool unchanged:
  - Producers 17, 17 and 5 (line 1522).
  - Read 260730, evaluated 260727, refused 3, all three as area (lines 1524, 1525).
  - compare.txt is the same bytes as `records/logs/m11p2-p3/compare.txt` (line 1527).
- The core's budget is 456360, unchanged (lines 1599, 1600).
- The i686 evaluator consumer gives `3x` for `1+2&"x"`, `2.68` for a call over an area, and `6` for `SUM(1,2)+COUNTIF(A1:A3,"")` (lines 1800, 1804, 1808).

## Size, for information

| Figure | Section bytes | Part 3 P2's record (`records/logs/m11p3-p2/README.md`) | Line |
|---|---|---|---|
| the parser (parser consumer - lexer consumer) | 24052 | 24052 | 1809 |
| the evaluator (eval consumer - parser consumer) | 104222 | 80586 (difference 23636) | 1810 |
| the parser and the evaluator together (eval consumer - lexer consumer) | 128274 | 104638 (not in run.log) | 1811 (128274 alone) |

run.log line 1809 labels the parser's 24052 as "part 2 P2's record", a
label kept from the driver P2's was made from; the figure is the same in
both records. dry1, before ruling I, gave 103274 for the evaluator (dry1-run.log line
1785).

## dry1 and ruling I

dry1 passed every check: 110 as expected, 0 not (dry1-run.log lines 1794
to 1797). Planning read the code and ruled two corrections and one
document change (ruling I). Code 3 made them:

1. Each argument of SUMPRODUCT, and the first argument of LARGE, are read as arrays by Excel. Such an argument must now be a reference, references joined by the range operator, a literal, or one of those in parentheses. Anything else is refused as `array_argument` when the call is reached.
2. A number criterion counts a text cell that reads as that number under `=` and `<>` only. Under `<`, `<=`, `>` and `>=` it counts number cells only.
3. The SUBTOTAL limit now names rows a filter hides, as well as rows hidden by hand.

dry2 passed: 114 as expected, 0 not (dry2-run.log lines 1819 to 1822).

The implementing session proposed a narrower rule for 1: also accept an
argument that holds no reference at all. Planning did not take it (ruling
J 2). If P4's comparison counts `array_argument` refusals of that form,
planning will rule on it then.

## For part 6's Excel check (rulings I 2, I 4, J 4)

The documents of `eval::aggregate` and `eval::criteria` hold these
rules, but for rule 17, which is in a code comment of `criteria::apply`,
the commit message of 5aa3fe6 and a test, and not in the module document
(the independent check's point 3 6; reported to planning). Excel has not
been seen to follow them, so each goes to part 6's Excel check. Rules 1
to 17 are the implementing session's choices, marked [C] in its stop
report after dry1 and accepted by planning in ruling I 4; rule 1 stands
in the aggregate document just after the list it holds from Microsoft's
documentation, without a heading of its own. Rule 18 is planning's,
from ruling I 2.

Aggregates:

1. The first error in reading order is the result, and reading stops there. Reading order is the arguments left to right, and each area row by row.
2. A missing argument is 0 to SUM, AVERAGE, MIN and MAX, so `AVERAGE(1,)` is 0.5. COUNTA counts a missing argument. An empty value given by a function, such as IFERROR over an empty cell, is skipped by every aggregate.
3. LARGE:
   - k is rounded up, so `LARGE(x,1.2)` is the 2nd largest (the module document); the test takes `LARGE(C1:C4,2.1)` as the 3rd.
   - A value written as the array is a list of that one number, coerced as arithmetic coerces it.
   - An error in the array comes before an error in k.
4. RANK: the number is coerced as arithmetic coerces it. A ref that is not an area gives `#VALUE!`. An error in ref is the result. Numbers are compared exactly.
5. SUBTOTAL:
   - The function number is coerced as arithmetic and truncated. A number outside 1 to 11 and 101 to 111 gives `#VALUE!`. An argument that is not an area gives `#VALUE!`.
   - COUNT counts numbers. PRODUCT of no number is 0. STDEV and VAR of fewer than 2 numbers give `#DIV/0!`, as do STDEVP and VARP of none.
   - The variance is computed in one pass (Welford), so its last digits may differ from a two-pass computation.
6. SUMPRODUCT:
   - A value written as an argument is an array of one.
   - Texts and booleans written as arguments count as 0.
   - A missing argument gives `#VALUE!`.
   - The first error, position by position, is the result.

Criteria:

7. The text after an operator is read in this order: as a number (no dates, no thousands separators), then as TRUE or FALSE, then as an error value, and otherwise as a text.
8. `<>` matches every cell its `=` does not, empty cells included.
9. `<`, `<=`, `>` and `>=` with a text or boolean criterion match only cells of the criterion's kind. Texts are compared case ignored, with no wildcards. Booleans order FALSE before TRUE.
10. A text cell that reads as a number is still a text to a text criterion.
11. An error criterion matches that error, whether it is written or comes from a cell. An error cell matches nothing else.
12. `""` matches an empty cell and a cell holding the empty text.
13. `=` alone matches empty cells only. `<>` alone counts the empty text as not empty.
14. `*` matches every text, the empty text included.
15. A criterion that is an area takes one value by implicit intersection. A missing criterion is 0.
16. A criteria or sum argument that is not an area gives `#VALUE!`. A SUMIF sum area that would leave the sheet gives `#VALUE!`. The first error in a summed cell is the result.
17. Cells past those in use are empty. COUNTIF and COUNTIFS count them when every criterion matches an empty cell, so `COUNTIF(A:A,"=")` is 1048576 minus the cells in use.
18. (planning's, ruling I 2) A number criterion counts a text cell that reads as that number under `=` and `<>` only. `<`, `<=`, `>` and `>=` count number cells only, so a text that reads as 5 is not counted by `">0"`.

## The independent check

Its answer is in independent-check-1.md, verbatim. Before the commit
this file was corrected for its points 3 1 (the base's subject's
source), 3 2 and 3 3 (the size table's column and the 104638 figure),
3 4 (the echo's lines), 3 5 (the LARGE example) and 3 6 and 3 8 (where
the rules are written and which are chosen). Its point 3 7 names
statements whose source is the implementing session's own work (the
generator, the scratch copy, the proposal, the date of the messages);
they stay as written. Its points 1 7, 1 8, 1 11 and 1 12 and 2 11 are
reported to planning for a ruling; no code was changed after the logged
run.

## Noted for P4 (rulings I 3 and I 6)

- SUBTOTAL's skipping of cells that hold a SUBTOTAL becomes a caller question, with a default that keeps today's stated limit (ruling I 3).
- `Area::value` clones the sheet for each cell it reads (ruling I 6); no change now.

## Correction, 2026-12-14 (specs/0066 ruling A 9)

Two rules above are wider than `specs/0063` ruling K 1, which corrected
the module documents and not this README. The lines above are left as
they were; these two sentences replace them:

- Rule 2, last sentence: an empty value given by a function as an
  argument (as IFERROR gives for an empty cell) is skipped by SUM,
  AVERAGE, MIN, MAX and COUNTA, as an empty cell is; SUBTOTAL takes
  areas alone, so such a value there is `#VALUE!` (the module document
  of `eval::aggregate`).
- Rule 11, last sentence: an error cell is matched by no other
  criterion but a `<>` one, which matches every cell its `=` does not
  (rule 8; the module document of `eval::criteria`).

Found by Milestone 11 part 6 P1's list (records/logs/m11p6-p1).
