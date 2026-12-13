# Milestone 11 part 3 P2: areas, calls, logic and arithmetic

Spec: `specs/0063-calc-functions-first-set.md`, "Areas and calls (P2)",
with planning's ruling D (the brief, in specs/0063 at the doc commit)
and rulings E (dry1's driver fault, the rules accepted) and F (the
word), given 2026-12-13 by message and drafted outside the tree, so the
tree stayed clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 3c6dc15 | M11 part 2 close-out: the size paragraph names the refs row's record |
| P1's record (local) | 20a1a94 | M11 part 3 P1 record: the count by producer and function, run log, dry runs, tables, check |
| doc | 3da4494 | M11 part 3 P2: commit planning docs (0063 rulings A to D, P1 verification; ROADMAP) |
| code | 0528acc | M11 part 3 P2: areas, calls, logic and arithmetic in emend-calc |

Commit subjects are from `git log`. The code commit's message says "functions 16" among its tests; the log
counts 15 `eval::functions` tests on each target (run.log line 1310).
The message stays as written (ruling E 2).

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at 0528acc: the environment, the commits, the gate, the tests on both targets, the parser's proof, part 2's comparison, the core's budget, the section bytes, the end checks | 72165c9b0385d50098b41bce656311280c53420f6d7c5b7229cc820f471f4387 |
| compare.txt | calc-survey --compare's output, unchanged tool | b156c3c1820fdfd39355bf42b9d2f488b3707904cbd084cd035f5edd763384aa |
| proof.txt | calc-survey --proof's output | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p3-p2-run.sh | the driver of dry2 and of the logged run | 726415e3894c79464fda573f1566fb226ca4c722f83041f2331d691a3bd93f53 |
| m11p3-p2-run-dry1.sh | the driver of dry1 | dcb7b39fa4c094192e595d4147325f18008bffe44f10d46e725130b608ac4395 |
| dry1-run.log | dry1: 101 as expected, 1 not, exit 1 | 07dfd0e1d15f46dbde5a505e30d638e87899c4df63109c6579ddc31d2c9a4a60 |
| dry2-run.log | dry2: 102 as expected, 0 not, exit 0 | bb604f8a292ac2bde18ddbaf5fe847eb7908c971317d69a93826b6cd1bf8405c |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

The independent check's points 3 a, 3 b, 3 c and 3 d were corrected in
this file before the commit; its point 1 a (ROUND at exactly 15
significant digits) is reported to planning as a finding. Its answer is
kept as it was given.

The outputs are the files the logged run wrote, copied unchanged. The
driver is part 2 P2's (`records/logs/m11p2-p2/m11p2-p2-run.sh`, sha256
884856eb...) with the commits' checks, test counts, named tests and size
notes changed, and part 3 P1's comparison section added (ruling D 7).

## The logged run

run.log: 102 checks and controls as expected, 0 not, 0 FINDING lines,
STOP 0, script exit 0, 0 home paths (lines 1689 to 1704). Started
2026-12-13T03:51:46Z, ended 04:02:01Z; driver sha256 726415e3... (line 12).

- The commits: the doc commit names ROADMAP.md and specs/0063 alone with the brief's sha256 (lines 643 to 645); the code commit names seven files in crates/emend-calc and no file outside it changed (lines 654, 656); emend-calc depends on emend with `refs` alone (line 660) and its one mention of unsafe is `#![forbid(unsafe_code)]` (line 663); eval.rs calls eval_one once and evaluate never, and functions.rs and area.rs call neither (lines 674, 676).
- The gate printed PASS for each of its nine steps (line 692).
- Tests on the host and on i686: refs 58, repair 31, emend-calc 79, calc-survey 54, ref-survey 31 (lines 762 to 1306); emend-calc by module: parser 17, eval 31, eval::area 6, eval::functions 15, value 10 (lines 1307 to 1311).
- The parser's proof: 262987 read, parsed and printed back equal, 0 unequal, 0 refused (line 1382), the same bytes as `records/logs/m11p1-p2/proof.txt` (line 1386).
- Part 2's comparison, the tool unchanged: producers 17, 17 and 5 (line 1397); read 260730, evaluated 260727, refused 3, all three as area, since no caller gives the own cell yet (line 1399); compare.txt the same bytes as `records/logs/m11p2-p3/compare.txt` (line 1401, ruling D 4). dry1's and dry2's compare.txt are the same bytes too.
- The core's budget is 456360, unchanged (lines 1473, 1474).
- The i686 evaluator consumer gives `3x` for `1+2&"x"` and `2.68` for a call over an area (lines 1674, 1678).

## Size, for information

| Figure | Section bytes | Part 2 P2's record | Line |
|---|---|---|---|
| the parser (parser consumer - lexer consumer) | 24052 | 24052 | 1679 |
| the evaluator (eval consumer - parser consumer) | 80586 | 60882 (difference 19704) | 1680 |
| the parser and the evaluator together (eval consumer - lexer consumer) | 104638 | | 1681 |

## dry1 (ruling E)

dry1 failed one check (dry1-run.log lines 638 and 639): the driver's
BASE constant held a full commit hash typed from memory, whose first
seven characters were right and the rest not; git refused it and the
ancestry check said no. Ruling E 1 changed that constant to what `git
rev-parse 3c6dc15` prints, and nothing else: the two drivers differ in
line 81 alone. dry2 passed.

## For part 6's Excel check (ruling E 3)

The rules below were chosen where Excel's behaviour was not certain to
the implementing session; they are written in the documents of `eval`,
`eval::area` and `eval::functions` (rule 11's case rule in the document
of `same_sheet` in `eval::area`), and Excel has not been seen
to follow them, so each goes to part 6's Excel check. Of P2's twelve
functions, no cell of an Excel-written workbook in the corpus calls NOT,
TRUE, FALSE, ABS, MOD or ROUND (`records/logs/m11p3-p1/README.md`).

1. `ROUND`: digits truncated toward 0; the number rounded to 15 significant digits, then that decimal half away from 0 (`ROUND(2.675,2)` is 2.68); negative digits round to tens and up (`ROUND(1250,-2)` is 1300); more digits than 15 significant leave the number unchanged; a rounding to fewer digits than the first gives 0; a result past the largest double is `#NUM!`. The independent check found that the code leaves the number unchanged at exactly 15 significant digits too, where the document says more than 15 (its point 1 a): a finding for planning's ruling, not fixed here.
2. `MOD`: the divisor's sign, as the exact remainder plus the divisor when the signs differ (`MOD(-1E-20,1)` is 1); no limit on the quotient; a divisor of 0 is `#DIV/0!`.
3. `AND`: an area, a reference to one cell included, skips texts and empty cells; a text written as an argument is read as a logical or is `#VALUE!`; a missing argument is `FALSE`; an empty value given as a value is skipped; the first error is the result, after a `FALSE` too; no logical read at all is `#VALUE!`.
4. A text is read as a logical only when it is `TRUE` or `FALSE` in any case; `"1"` and `"yes"` are `#VALUE!`.
5. `IF`: 2 or 3 arguments, so `IF(x)` is refused as `argument_count`; with 2 and a false condition the result is `FALSE`; a branch written empty is 0; a missing condition is `FALSE`; the branch taken is the result as it is, a reference included.
6. `CHOOSE`: the index read as arithmetic reads it (`TRUE` is 1, `"2"` is 2) and truncated toward 0; outside 1 to the count `#VALUE!`; a value written empty is 0.
7. `IFERROR`: the first argument is one value (implicit intersection); an empty cell gives an empty value, 0 as the formula's value and the empty text in `&`; a missing argument is 0.
8. `ISNUMBER` of an area takes implicit intersection, and `#VALUE!` there is `FALSE`.
9. An argument count outside a function's limits is refused, not an error value.
10. Implicit intersection: one cell gives itself wherever the formula is; one column takes the own row, one row the own column, else `#VALUE!`; an area of rows and columns is `#VALUE!`; an array in memory gives its top left; the own row and column are taken whatever sheet the area is on.
11. The range operator: two areas on the same sheet (the name compared case ignored) give the smallest area holding both; the own sheet unnamed and the same sheet named are taken as two (`#VALUE!`); an operand not a reference is `#VALUE!`; an error operand is the result, the left first.
12. Calls: a name with a qualifier (`[1]!F(...)`) is refused as `function`; names are compared in ASCII upper case, so a name Excel writes with the `_xlfn.` prefix is one outside the set and refused as `function` with that prefix kept; a refused cell is found when its value is used, so the first refusal can differ from part 2's order (`A1+Rate` with A1 refused is `name`); a branch not taken is never reached.

## Noted for later phases (rulings E 4 and E 5)

- P3: before any aggregate, `Cells` gains a way to bound an area to the cells in use, with a default that keeps today's behaviour, and `AND` uses it too (a whole column is 1048576 reads today).
- P4: `Class::ALL` and `Class::EVERY` become one list when the tool changes, and a refused call's name is printed only when it is one of the 52.
