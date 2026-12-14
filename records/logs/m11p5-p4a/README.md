# Milestone 11 part 5 P4a: recalculation after an edit

Spec: `specs/0065-calc-recalculation.md`, "Recalculation after an edit
(P4)", read with planning's rulings M, N and O (in the spec at the doc
commits) and ruling P. Planning gave P on 2026-12-13 by message. It is
written into the spec after this record, so the tree stayed clean for the
run. P4a is ruling M 1 to M 10, M 13 and M 14, ruling N, and ruling O
(N 4 split P4 into P4a and P4b).

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 8bd8b75 | (part 4 close-out; not shown) |
| part 5 P3's record (local) | d135333 | M11 part 5 P3 record: run log, outputs, drivers, two dry runs, check |
| P4's doc (ruling M 1) | 59d6a8c | M11 part 5 P4: commit planning docs (0065 rulings J to M, P3 verification; ROADMAP) |
| P4a's doc (ruling N 5) | c49cdf1 | M11 part 5 P4a: commit planning docs (0065 ruling N; ROADMAP) |
| ruling M 2 | 0be32f5 | M11 part 5 P4a: no clock in the tests, digits of a differ cell (0065 M 2) |
| the feature `cache` (M 3, N 2) | f6e8245 | M11 part 5 P4a: emend feature cache, cached values and quiet formula edits |
| `#UNKNOWN!` | 667b117 | M11 part 5 P4a: emend cache takes #UNKNOWN! among the error values |
| the public call (M 4 to M 10, N) | 806313b | M11 part 5 P4a: emend-calc recalculate, the public call (0065 M 4 to M 10, N) |
| ruling O's doc (O 10) | a514de8 | M11 part 5 P4a: commit planning docs (0065 ruling O; ROADMAP) |
| the fix of O 3 to O 5 (code commit) | 42594ea | M11 part 5 P4a: what an edit feeds, names and filled ranges (0065 O 3 to O 5) |

The subjects but the base's are copied from `git log --format=%s`. The run.log line
numbers cited below are for the logged run.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at 42594ea | 0d4bb365039266a0a2c8e86a18eaa3d23fe87fc3a23e49c878a3e7c41a3252bc |
| whole.txt | calc-survey --whole's output | 49eaa611b4448bda2cbb4ef68a2abeb712598d9d1b58fd2d053656931f0195db |
| compare.txt | calc-survey --compare's output | f343334871e8ff80a33ace54052009fd432ecd6b844e1be457aecabe03b1a2a0 |
| criteria.txt | calc-survey --criteria's output | eb36d239e943ff4f9f4969d64b6259869b70818fdcdda5db1569f4d705a2720b |
| graph.txt | calc-survey --graph's output | c8f25d927cb43b0a6283415e3d8455279b90e0f2f1c657bb4b8acf2ef80473f8 |
| survey.txt | calc-survey's survey | d6b96f2cb8a1d8b3fb9635dc567c2b2c38c8f525b896062352b12d4c04f09ce9 |
| functions.txt | calc-survey --functions's output | 41e3d00c021dd689f28f88ba5e7e506eb4baaed6ee6f4cd5c621fdfae91e8a15 |
| proof.txt | the parser's corpus proof | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p5-p4a-run.sh | the driver of the logged run | 2cbc95563c2641cc957c1ff19079726c43c0bf70bf2ed39d6f95775ed1b9290e |
| m11p5-p4a-run-dry2.sh | the driver of dry2 (the same bytes) | 2cbc95563c2641cc957c1ff19079726c43c0bf70bf2ed39d6f95775ed1b9290e |
| m11p5-p4a-run-dry1.sh | the driver of dry1 | a29c4d3d1e75be8e8bc6b6c747543e807ac632559e2fc141d9450f6f0a59e34e |
| dry1-run.log | dry1 at 806313b | 64bacdd0bfecd60f4ccff1357701ea78353c48b787bfdb14d7b40b69fae703d6 |
| dry2-run.log | dry2 at 42594ea | 64b2253b897ec7b7f917f87414ed3ab7cbd12f334f19e7b9600acb7b748f608b |
| independent-check-1.md | the independent check's answer, verbatim | (named in the commit message) |

The outputs are the files the logged run wrote, copied unchanged, and
each is the same bytes as dry2's (by `cmp`, outside the logs; the two
logs give the same sha256 for each output). The drivers have 1091, 1091 and 1071
lines by `wc -l`. Each log's line 12 gives its driver's sha256.

Each output is the same bytes as part 5 P3's record (ruling M 14):

| Output | Same bytes as | run.log line |
|---|---|---|
| proof.txt | `records/logs/m11p5-p3/proof.txt` | 4738 |
| compare.txt | `records/logs/m11p5-p3/compare.txt` | 4750 |
| criteria.txt | `records/logs/m11p5-p3/criteria.txt` | 4755 |
| survey.txt | `records/logs/m11p5-p3/survey.txt` | 4760 |
| functions.txt | `records/logs/m11p5-p3/functions.txt` | 4765 |
| graph.txt | `records/logs/m11p5-p3/graph.txt` | 4775 |
| whole.txt, less the keys ruling K 5 adds | `records/logs/m11p5-p3/whole.txt` | 4803 |

The keys K 5 adds are the 15 of the form
`whole.differ.digits.<1_to_12|13_to_15|16|17_or_more|none>.<yes|no|no_digits>`.
Their totals (run.log line 4785) are 1_to_12.yes 121, 1_to_12.no 1,
1_to_12.no_digits 40, 13_to_15.yes 2 and 13_to_15.no 208; the other ten
are 0. They add up to whole.differ (line 4800). L 6 and L 7 changed no
count of the corpus: no other line of whole.txt differs from P3's.

## The runs

| Run | Driver | Commit | As expected | Not | FINDING | Exit |
|---|---|---|---|---|---|---|
| dry1 | a29c4d3d | 806313b | 202 | 3 | 0 | 1 |
| dry2 | 2cbc9556 | 42594ea | 218 | 0 | 0 | 0 |
| logged | 2cbc9556 | 42594ea | 218 | 0 | 0 | 0 |

- **dry1.** Its three "no" were the driver's. The two rule GN checks of
  the doc commits read a variable named `d`, which `check()`'s own
  `local d` (its description) shadowed in the check's text (dry1-run.log
  lines 1152 and 1161). The count of the feature's tests put `::tests::`
  after `package::tests::cache` (line 4591). Both doc messages do hold their lines,
  and the ten tests passed by name. Planning's reading of dry1's code
  then found two defects in what an edit feeds (ruling O 3 and O 4); the
  fix commit 42594ea mends them and O 5.
- **dry2.** The driver of dry1 with its two defects fixed, the range's
  two new commits checked, and the expected counts raised by the fix's
  six tests alone (emend-calc 213 to 219, recalc 12 to 18).
- **logged.** The same driver and commit as dry2: 218, 0, 0 (run.log
  lines 5444 to 5446), exit 0 (line 5458), 0 home paths (line 5459).

## Test counts (both targets)

| Set | Passed | run.log lines (host, i686) |
|---|---|---|
| lexer | 27 | 1406, 1443 |
| repair | 31 | 1483, 1523 |
| autofit (autofit 27, numfmt 13) | 40 | 1573, 1623 |
| emend lib, feature `cache` off | 546 | 2180, 2737 |
| emend lib, feature `cache` on | 556 | 3304, 3871 |
| emend-calc | 219 | 4101, 4331 |
| calc-survey | 91 | 4433, 4535 |
| ref-survey | 31 | 4577, 4619 |

emend-calc by module (lines 4620 to 4634): parser 17, eval 35,
eval::aggregate 14, eval::area 7, eval::criteria 9, eval::dates 29,
eval::functions 15, eval::lookup 11, eval::names 14, eval::numeric 4,
eval::table 6, eval::text 13, value 10, graph 17, recalc 18. The feature
adds its 10 tests and no other: 556 = 546 + 10 (line 4637). The formula
rule's tests pass with the feature off and on (ruling N 2; lines 4640 to
4645), and the feature's ten by name (lines 4646 to 4655).

The gate exits 0 with PASS for each of its nine steps (lines 1366 and
1367). The core's budget is 989576 - 533216 = 456360, unchanged (lines
4894 and 4895).

## Sizes (ruling M 13; information, gates nothing)

Section bytes of i686 musl `size` profile builds at 42594ea, by `size -A`:

| Figure | How | Bytes | run.log line |
|---|---|---|---|
| emend-calc over emend with refs, without the public call linked | eval consumer 634770 - lexer consumer 393748 | 241022 | 5431 |
| emend-calc over emend with refs, with the public call linked | recalc consumer 1260614 - edit consumer 863648 | 396966 | 5432 |
| the feature `cache` turned on, its calls not linked | core consumer with the feature 873908 - without 863424 | 10484 | 5434 |
| the feature's three calls linked | cache consumer 874744 - core with the feature 873908 | 836 | 5435 |
| the feature's own cost over the core | cache consumer 874744 - core without the feature 863424 | 11320 | 5436 |

P3's record gave 240694 for the first figure; the log gives the 328 more
and not their cause. dry1 gave 385430 for the
second; the fix of O 3 and O 4 adds 11536. The consumers' sources are in
the log. The i686 recalc consumer runs the call and prints one cell
written, none unchanged, the value 12 and the flag untouched (line 5200).

## Rules chosen where Excel's behaviour is not certain

Planning accepted these (rulings O 6 and P 2). [C] marks those part 6's
Excel check must confirm.

1. What an edit feeds (M 5): the readers of an edited cell by the graph's
   edges at any distance, and the edited formula itself. Fed by every
   edit: a formula calling OFFSET or TODAY or holding the range operator
   between operands not both written references; a kept formula whose
   text does not parse; a kept formula calling INDIRECT, NOW, RAND,
   RANDBETWEEN, RANDARRAY, CELL or INFO. Function names are matched with
   `_xlfn.` and `_xlws.` taken off. With ruling O 3, the tests also read
   the text of every name a formula reads, at any depth, each name once;
   a name text that does not parse or calls a function of that list
   feeds by every edit, and so does a walk that enters a name at a depth
   past `names::MAX_DEPTH` (16) or enters more than `names::MAX_READS`
   (4096) distinct names. These count distinct names along one walk,
   each entered once; they are not the evaluator's count of texts
   entered with repetition. [C], as M 5 marks it.
2. TODAY takes the caller's date, the time dropped. With no date it is
   refused and the flag is set.
3. An empty result is written as the number 0. [C]
4. A cell that reads a cell refused, kept or stale is stale, and so is a
   cell with an edge to such a cell of an earlier component (P3's rule
   b). A cell left on a cycle is refused as `cycle`. With ruling O 4, a
   cell an array formula or a data table fills, the anchor's but, is a
   node with no formula; when the edits reach the anchor, the cell is
   stale, and so is each formula that reads it, by an edge or through
   OFFSET or a spanned range, with what it feeds. With ruling O 5, a
   read of a formula cell not fed takes its cached value whether or not
   the run has reached it.
5. Unchanged: the computed value as emend writes it equals the cell's
   cached value. A cell that cached nothing is never unchanged.
6. A value edit is recorded with `replace_formula` and a computed formula
   edit with `set_formula_with_value`: the chain is dropped when a
   formula is written or removed, and the flag is not set by the formula
   rule. A new formula not computed is recorded with `set_cell` and
   carries no value; its rule sets the flag, which the call sets anyway.
   [C] for the formula with no value.
7. An edit to a cell holding a shared, array or data table formula
   returns an error and records nothing. An unknown sheet is an error.
   Sheet names match with case ignored. A set inside an array's range,
   not its anchor, is not refused by the call but by emend at the write
   (limit 3).
8. A shared member's text is its master's moved by the refs translator,
   as calc-survey moves it.
9. Each sheet's used extent takes in the edited cells.
10. A formula naming another workbook, or calling a function outside the
    52, is kept.
11. The flag is set if and only if a fed cell was not written.
12. A number is written as the shortest text that reads back as the same
    double (`0.1+0.2` as `0.30000000000000004`, a test).
13. A workbook whose chain was dropped, whose flag is not set and whose
    new formula carries a cached value opens with no repair prompt and
    shows the value (ruling N 2). [C]

And three from the fix (O 6, accepted in P 2):

- a. A cycle of names is not treated as unbounded: each name is entered
  once per formula, so the walk ends; the evaluator refuses the cycle
  when the formula is fed.
- b. A range of more than 1048576 cells (MAX_FILLED) is read as one that
  cannot be read.
- c. A cell of a filled range that already has a node (a value edit
  there) is not made a filled node; emend refuses that edit at the write
  (limit 3).

## Limits

1. emend refuses at the write any edit to a sheet that holds an array
   formula or a data table whose range it cannot read (in emend's source
   the error is `IN_SHARED_OR_ARRAY`, `crates/emend/src/package.rs`; the
   test asserts that the write fails, not which error). The call reports
   that sheet's formulas stale and the write fails; a test asserts both.
2. With such a formula on one sheet, a formula on another sheet that
   reads a cell it fills, with no formula between, is not made stale.
   The flag is set.
3. A set inside an array's range, not its anchor, is refused by emend at
   the write, after the call has returned (rule 7).
4. A workbook that holds a kept formula of M 5's every-edit list has the
   flag set by every edit (ruling O 7). P4b's corpus run counts them.
5. K 5's two cells: workbook 15205770ae5c has 3 differ cells, all under
   `whole.differ.digits.1_to_12.yes` (run.log line 4787), the 2 in no
   comparison set among them. The cached value is written with fewer
   digits (0063 cause 1); this logged key stands in place of P3's
   unlogged diagnostic (ruling O 8).

Ruling P 3 gives two points to P4b's first code commit, neither a wrong
value: a bound on the filled cells of the whole workbook, and a filled
cell not reached read as cached whatever the order.

## The independent check

`independent-check-1.md` holds the answer, verbatim, of a fresh subagent
given only: the spec; ruling P's text in a file of its own; the diff from
d135333 to 42594ea; the range's commits and their messages; this README
in draft; the three logs; and the sha256 of the record's outputs and
drivers. Its report points 7 and 8 are corrected in this README (the
line numbers, rule 7, limit 1, the 328, the check's inputs, the base's
subject, dry2's outputs). Its code points 1 to 6 are for planning.
