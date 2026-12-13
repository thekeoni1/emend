# Milestone 11 part 5 P3: the graph and the whole workbook

Spec: `specs/0065-calc-recalculation.md`, "The graph and the whole
workbook (P3)", read with planning's rulings H and I (in the spec at the
doc commit) and with rulings J and K. Planning gave J and K on
2026-12-13 by message. They are written into the spec after this record,
so the tree stayed clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 8bd8b75 | (part 4 close-out) |
| part 5 P2's record (local) | ab4faff | M11 part 5 P2 record: run log, outputs, drivers, two dry runs, check |
| doc (ruling I 1) | 572d1c8 | M11 part 5 P3: commit planning docs (0065 rulings E to I, P2 verification; ROADMAP) |
| ruling H 1 to H 5 | 0bc6195 | M11 part 5 P3: the check's points on P2 (0065 ruling H 1 to H 5) |
| the graph (I 3 to I 6) | 82fd143 | M11 part 5 P3: the graph of a workbook's formula cells (0065 ruling I 3 to I 6) |
| the tool (I 7 to I 11) | faef022 | M11 part 5 P3: the whole workbook (0065 ruling I 7 to I 11) |
| ruling J 1 to J 4 (code commit) | 3e122e0 | M11 part 5 P3: cycles evaluated by what they read (0065 ruling J 1 to J 4) |

The subjects are copied from `git log --format=%s`. The run.log line
numbers cited below are for the logged run.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at 3e122e0 | 8ee4f3859d41281d608ff98410f35f7386a07ca5ac7a6e6692792359d4adcf3a |
| whole.txt | calc-survey --whole's output | 21f4c79583dc0195d67cd734688c8459016518d5032a700c8d75ac072208e588 |
| compare.txt | calc-survey --compare's output | f343334871e8ff80a33ace54052009fd432ecd6b844e1be457aecabe03b1a2a0 |
| criteria.txt | calc-survey --criteria's output | eb36d239e943ff4f9f4969d64b6259869b70818fdcdda5db1569f4d705a2720b |
| graph.txt | calc-survey --graph's output | c8f25d927cb43b0a6283415e3d8455279b90e0f2f1c657bb4b8acf2ef80473f8 |
| survey.txt | calc-survey's survey | d6b96f2cb8a1d8b3fb9635dc567c2b2c38c8f525b896062352b12d4c04f09ce9 |
| functions.txt | calc-survey --functions's output | 41e3d00c021dd689f28f88ba5e7e506eb4baaed6ee6f4cd5c621fdfae91e8a15 |
| proof.txt | the parser's corpus proof | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p5-p3-run.sh | the driver of the logged run | 4e74b3e0c09d5a1ffcd4ef2e8bab2c81fd48441af07a0c6c163ad416ae02a0b2 |
| m11p5-p3-run-dry2.sh | the driver of dry2 | 91ddb73e19be5677dadd38a6c0d3e3c8236a043a0c9f1b556d1ff1b292eb62dd |
| m11p5-p3-run-dry1.sh | the driver of dry1 | af968fcc78fb1bdf7b0465718ab8f52e5c0ed6976fb7bf63ca425ca697214962 |
| dry1-run.log | dry1 at faef022 | 499625c490380211d3a73a9f35a72b299568a011351043d90324106e98c671aa |
| dry2-run.log | dry2 at 3e122e0 | 009a965b9d5adcdbd20640a9a07863ec63801bf3ca4ac770ffd1ecb291629e99 |
| independent-check-1.md | the independent check's answer, verbatim | (named in the commit message) |

The outputs are the files the logged run wrote, copied unchanged. The
drivers have 1114, 1107 and 1040 lines by `wc -l`. Each log's line 12
gives its driver's sha256.

Each output but whole.txt is the same bytes as its record (ruling I 12):

| Output | Same bytes as | run.log line |
|---|---|---|
| proof.txt | `records/logs/m11p1-p2/proof.txt` | 2569 |
| compare.txt | `records/logs/m11p5-p2/compare.txt` | 2581 |
| criteria.txt | `records/logs/m11p5-p2/criteria.txt` | 2586 |
| survey.txt | `records/logs/m11p1-p1/survey.txt` | 2591 |
| functions.txt | `records/logs/m11p3-p1/functions.txt` | 2596 |
| graph.txt | `records/logs/m11p5-p2/graph.txt` | 2606 |

compare.txt and criteria.txt hold no key of the class `cycle` (line
2597). dry2 wrote the same bytes for whole.txt as the logged run
(dry2-run.log line 2603, run.log line 2610).

## The runs

| Run | Driver | Commit | As expected | Not | FINDING | Exit |
|---|---|---|---|---|---|---|
| dry1 | af968fcc | faef022 | 305 | 2 | 0 | 1 |
| dry2 | 91ddb73e | 3e122e0 | 322 | 1 | 1 | 1 |
| logged | 4e74b3e0 | 3e122e0 | 324 | 0 | 1 | 0 |

- **dry1.** Its two "no" were "the gate exits 0" and "the gate printed
  PASS for each of its nine steps" (dry1-run.log lines 1339 and 1340).
  The cause was the gate's i686 step (line 1278): ruling H 3's test,
  `resolving_is_not_quadratic_in_the_names`, which failed its wall-clock
  bound of 5 s under the gate's parallel load. Ruling J 1 removed the
  clock. dry1 also refused 234 cells of an Excel-written workbook as
  cycles; ruling J 2 changed that rule (below).
- **dry2.** Its one "no" was a driver defect. The count of changed cells
  in workbooks Excel wrote read the `total` lines as a workbook's, since
  a total line holds `producer.excel` too. It printed 222 for a true 0.
  dry1 printed the same wrong 222 in a note line. The logged run's
  driver reads 12-hex workbook ids alone, with a planted control (ruling
  K 2). The control is as expected, and the line gives 0 (run.log lines
  2711 to 2713).
- **The logged run** ran from 22:29:29Z to 22:42:24Z (lines 2 and 3417):
  - 324 checks and controls as expected and 0 not (lines 3413 and 3414);
  - one FINDING line, the one ruling K 3 expects (lines 2733 and 3415);
  - STOP 0 (line 3416) and script exit status 0 (line 3427);
  - 0 home paths (line 3428).

## The logged run

- **Chain.** The range from ab4faff holds five commits, each the parent
  of the next (lines 1162 to 1170). Each message is ASCII, with the
  Co-Authored-By line as its one trailer (lines 1171 and 1178).
- **Doc commit.** It holds ROADMAP.md and specs/0065 alone, each with
  the brief's sha256 (lines 1187 to 1189).
- **Each commit's files** are the ones named for it (lines 1200, 1209,
  1218 and 1227). The range changes those files and no other (line
  1366). No byte outside ASCII is in any of them (line 1367).
- **Dependencies.** No file of `crates/emend` changes, nor the
  workspace's manifest or lock, nor emend-calc's manifest (line 1244).
  emend-calc keeps its one dependency (line 1242). The one mention of
  `unsafe` is lib.rs's `#![forbid(unsafe_code)]` (line 1247).
- **Bounds.**
  - `MAX_EDGES` is 4194304 (line 1302).
  - `MAX_TRIES_PER_CELL` is 8 (line 1303).
  - graph.rs calls neither `evaluate` nor `eval_one`; `run` gives the
    caller each cell (line 1305).
  - graph.rs reads no file (line 1334).
- **Gate:** PASS for each of its nine steps (lines 1372 to 1382).
- **Tests.** Each set passes on the host and on
  i686-unknown-linux-musl:

  | set | count | lines |
  |---|---|---|
  | lexer | 27 | 1421, 1458 |
  | repair | 31 | 1498, 1538 |
  | autofit and numfmt | 40 | 1588, 1638 |
  | emend-calc | 201 | 1850, 2062 |
  | calc-survey | 88 | 2162, 2262 |
  | ref-survey | 31 | 2304, 2346 |

  emend-calc's graph module has 17 tests (line 2360). The tests this
  phase added or changed are named at lines 2464 to 2486 and 2509 to
  2513; of them, lines 2467 to 2469 name tests that were there before
  and that this phase changed. The list at lines 2462 and 2468 names
  `a_day_and_a_month_name_take_todays_year` twice; the driver's list
  holds it twice, and it is one test.
- **Core budget:** 456360, unchanged (line 2871).
- **Section bytes (information):**

  | figure | bytes | P2's record | line |
  |---|---|---|---|
  | parser | 24052 | 24052 | 3265 |
  | evaluator | 216642 | 201946 | 3266 |
  | graph, with `run` (new) | 22868 | none | 3267 |
  | emend-calc's evaluator over emend with refs alone (the graph not linked) | 240694 | 225998 | 3269 |
  | numfmt over dates alone | 52528 | 52528 | 3405 |

  The graph consumer runs `graph::run` on i686 (lines 3261 and 3264).
  emend-calc with the graph and `run` linked, over emend with refs
  alone, is the graph consumer less the lexer consumer: 657310 - 393748
  = 263562 (the two consumers' figures are on lines 3267 and 3265).

## --whole (items 8 to 11)

whole.txt has every line allowed (line 2612), and the 52 function lines
last (line 2613). It read 39 workbooks and is whole (line 2633). Every
add-up summary line says yes, twelve in all (line 2634). The cells read
are the survey's formula cells, 263528 (line 2635). Every graph was
built under the edge cap (line 2636).

### Item 8: one outcome per formula cell, by producer

From lines 2638 to 2698:

| producer | read | same double | 15 digits | text | error | differ | kept | refused | stale |
|---|---|---|---|---|---|---|---|---|---|
| excel | 1640 | 1472 | 0 | 141 | 25 | 0 | 2 | 0 | 0 |
| other | 261240 | 195944 | 64929 | 112 | 0 | 251 | 4 | 0 | 0 |
| absent | 648 | 125 | 7 | 93 | 0 | 121 | 271 | 1 (today_not_given) | 30 |

- Kept: other_function 271, array 5, other_workbook 1.
- reads_kept 201, reads_refused 0, order 0.
- Edges 31118 (line 2619).

### Item 9 and ruling J 4: the differ cells

differ 372 = set_agree 222 + set_differ 148 + set_other 0 + no_set 2
(lines 2714 to 2732).

- **changed** (set_agree) is 222, the same as dry1:

  | workbook | producer | cells |
  |---|---|---|
  | 16c3be622455 | other | 98 |
  | ae7e17525a35 | other | 98 |
  | 6e0be3d0f2b1 | absent | 26 |

  The first precedent differs for 214 and agrees to 15 digits for 8;
  none is in a workbook Excel wrote (lines 2699 to 2713). Their cause
  rests on the implementing session's dry1 stop report, which ruling
  J 5 accepted, and is shown by no primary in this record: a stated
  limit carried through, last-digit differences in the first two
  workbooks (the class of 0063 cause 3) and fewer cached digits in the
  third (0063 cause 1). The 88 cells of that workbook that
  `records/logs/m11p5-p2/compare.txt` shows equal at the cached digits
  are its set_differ cells here, not its 26 changed cells.
  Ruling K 6 accepts them as a stated limit carried through.
- **no_set** is 2, in 15205770ae5c (producer absent). Their precedents
  all agree exactly, so the run prints them as a FINDING (line 2733).
  Ruling K 5 accepts them as a stated limit under 0063 cause 1 (the
  cached value is written with fewer digits). The cause rests on the
  implementing session's diagnostic: temporary stderr lines in a working
  copy, reverted before the commit, found that each cell reads no
  formula cell, calls no listed function, and equals its cached value
  once the computed value is rounded to 10 significant digits. That
  diagnostic is in no record. P4's first code commit makes it a primary:
  `--whole` will count, for each differ cell, the band of its cached
  value's digits and whether the computed value rounded to that many
  digits equals the cached value.
- **The 30 stale cells** are in 6e0be3d0f2b1 (absent). Each reads that
  workbook's one TODAY cell, refused as today_not_given (0064 ruling
  L 1; ruling K 6).

### Item 10: the cycles (ruling J 2)

From lines 2734 to 2743:

- The graph marks 4 components as cycles, all in f3a462783621, with 234
  cells. That is P1's count of cells in a cycle. The workbook is
  Excel-written: its 234 cells are counted under
  `by.whole.excel.cycle.cells` (lines 2736 and 2738). The driver's line
  meant to name the producer of each such workbook prints nothing (line
  2746): it lists workbooks with a cell left on a cycle, and none is.
- Evaluated by what their cells read, all 234 are computed, none is
  left and none reached the cap. 234 tries in all, so no try waited; the
  most for one component is 104.
- whole.refused.cycle is 0, and no cell is stale for a cycle.

The 234 cells are cycles of the text alone: no evaluation reads a cell
of its own component before it is done. dry1-run.log lines 2649 and
2650 give the edges between them by form: table references, direct, in
the first argument of INDEX (16848) and of SUM (216).

### Item 11: the 52 functions

Proven 24 and unproven 28 (lines 2747 to 2800). A function is proven
when an Excel-written cell calls it and agrees under `--whole` (ruling
I 11). Each proven function has such a cell and each unproven none
(line 2801).

- **Proven:** IF, IFERROR, AND, NA, ISNUMBER, CHOOSE, SUM, SUBTOTAL,
  SUMIF, SUMIFS, INDEX, MATCH, VLOOKUP, ROW, COLUMN, DATE, DAY, MONTH,
  YEAR, WEEKDAY, TODAY, LOWER, VALUE, TEXT.
- **Unproven:** NOT, TRUE, FALSE, ABS, MOD, ROUND, AVERAGE, MIN, MAX,
  COUNTA, LARGE, RANK, SUMPRODUCT, COUNTIF, COUNTIFS, AVERAGEIF, ROWS,
  OFFSET, EDATE, EOMONTH, NETWORKDAYS, DATEVALUE, LEFT, LEN, UPPER,
  TRIM, PMT, SLOPE.

## Rules chosen

[C] marks a rule Excel must confirm in part 6's check. The stop reports
numbered dry1's rules 1 to 10 (ruling J 7) and lettered dry2's a to e
(ruling K 7); this list renumbers them:

| here | stop report | ruling |
|---|---|---|
| 1 to 8 | dry1 rules 1 to 8 | J 7 accepts 1, 2, 4, 5, 7, 8; rule 3 stays (J 4); rule 6 stands |
| 9 | dry1 rule 10 | J 7 accepts |
| 10 | dry2 rule a | K 7 |
| 6 and its limit | dry2 rule b | K 7: stated as a limit |
| 11 | dry2 rule c | K 7 |
| 12 | dry2 rule d | K 7 |
| 13 | dry2 rule e | K 7: [C]; it replaces dry1 rule 9 (J 7) |

1. The class `cycle` is left out of `--compare`'s and `--criteria`'s
   keys, so those outputs stay byte-equal (ruling I 12).
2. `MAX_EDGES` is 1 << 22, counted as edges are found, before each
   cell's are made once. Past it, `build` gives `TooManyEdges` and no
   order.
3. [C] A cell `OFFSET` reaches, and the cells the range operator spans
   between its operands, are not edges. A read of a formula cell of
   another component not yet computed is refused as `order`.
4. Names and tables are asked through the comparison's own caller. A
   relative name is read from A1 at the calling cell (P2's rules).
5. The kept reasons, tried in order: unlexed, member_without_master,
   member_out_of_grid, empty_text, array, data_table, other_workbook,
   unparsed, other_function. A kept cell gives its cached value to its
   readers (`whole.reads_kept`).
6. [C] Stale is decided by edges: a cell with a precedent of an earlier
   component that is refused, stale or left on a cycle is stale.
7. The edges between two cells left on a cycle are counted by form, not
   by component.
8. `changed.precedent` is the outcome of the first precedent done whose
   computed value is not its cached value, a kept one aside; `none` when
   there is none.
9. A shared member takes its master's text, moved; one moved off the
   grid is kept.
10. A read of a refused or stale cell makes the reader stale, counted as
    `whole.reads_refused` (ruling J 4).
11. A kept cell inside a cycle component is done at its first try.
12. A cell left on a cycle is `refused.cycle`, and its readers are stale.
13. [C] Excel finds a cycle by what the evaluation reads, not by the
    text (ruling J 2). Part 6's Excel check has one case for each of the
    six graph tests of ruling J 3.

## For part 6

- **The [C] rules:** 3, 6 and 13 above (ruling K 8's 3, 6 and e), with
  one Excel case per graph test of ruling J 3:
  - an INDEX of its own column that picks another cell;
  - a column whose cells each read the one above;
  - a cell that sums its own column;
  - two cells that read each other;
  - an IF whose branch not taken names the cell itself;
  - a component with a true cycle left.

  The seventh graph test, the cap of tries, tests emend's own bound
  (ruling J 2) and needs no Excel case.
- **The limits:**
  - The 2 differ cells in no set (item 9), under 0063 cause 1.
  - The 222 changed cells, a stated limit carried through (item 9).
  - The 30 stale cells that read a TODAY cell refused as
    today_not_given (item 9; 0064 ruling L 1).
  - Rule 6's limit (ruling K 7): a cell with an edge to a refused or
    stale cell of an earlier component is stale, even when an
    evaluation would not read it.
- **The final proven and unproven lists** are item 11's, as the logged
  run prints them.

## What is not done here

- Ruling H 3's test asserts counts alone (ruling J 1). The implementing
  session ran it in a scratch worktree on the code before ruling H 3
  (572d1c8), where it passed, in 40.55 s by cargo's own line. That run
  is in no record. No count the caller sees shows the linear scan that
  the map in `Names` replaced. Ruling K 4 keeps the test so: the map
  keeps resolving linear, and the module's doc says so.
- The other wall-clock assert in the same test file (P2's `fan(16)`
  case, names/tests.rs line 210) is the same defect. It is removed in
  P4's first code commit (ruling K 4).
- A third wall-clock assert came in at 82fd143 and is named in no
  ruling: graph/tests.rs line 310, in
  `a_whole_column_is_not_quadratic_in_the_formula_cells` (under 10 s).
  The independent check found it (its point 1.1). It is the same defect
  and is left for planning's ruling.

## The independent check

The check answered PARTLY to each question (independent-check-1.md).
After it, this README was corrected for its points 2.3 (the producer
line), 3.1 (the line of STOP 0), 3.2 (the 40.55 s, now said to be in no
record), 3.4 (the 222 cells' cause, now said to rest on the dry1 stop
report), 3.5 (the cycle edges, now cited by form alone), 3.6 (tests
added or changed), 3.7 (six Excel cases, not seven), 3.8 (the rule
mapping), 3.9 (the size label and the figure with the graph linked) and
3.10 (the cited lines). Point 1.1 is under "What is not done here".
Points 1.2 to 1.7, 2.1 and 2.2 are left for planning: no code or
driver changed after the logged run.
