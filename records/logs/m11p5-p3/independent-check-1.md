## Independent check: M11 part 5 P3 (rulings H, I, J, K)

Every file sha256 in the README matches `sha256sum`. I also checked every run.log line number the README cites. Each one says what the README claims, except the one noted in 3.1 below.

### 1. Does the diff do what the spec says, and nothing else?

**PARTLY.** The code does what rulings H 1 to H 5, I 3 to I 11 and J 1 to J 4 ask, with no change to `crates/emend`, the manifests or the lock, and no `unsafe` (run.log 1244, 1247). These points disagree with the rulings or go beyond them:

1. **A wall-clock assert that ruling J 1 calls a test defect was added in this phase and is not mentioned anywhere.** `graph/tests.rs:310` in `a_whole_column_is_not_quadratic_in_the_formula_cells` asserts `started.elapsed() < 10 s`. It came in at 82fd143. `git grep 'elapsed()'` at 3e122e0 finds two such asserts: this one and P2's `fan(16)` (`names/tests.rs:210`). Ruling K 4 and the README name only `fan(16)` as "the other wall-clock assert". The graph one is a second, new case.
2. **The two caps are tested through stand-ins, not at their own values.** Ruling I 6 asks that each bound be a named constant with a test at both sides.
   - `the_edges_are_capped` checks `MAX_EDGES == 4194304`, then tests both sides with `build_capped` at 16/15 and 2/1.
   - `the_tries_of_a_component_are_capped` tests both sides with `run_capped` at a measured count and one under it. It only checks `tries <= 5 * MAX_TRIES_PER_CELL`.
   - The commit message for 82fd143 says the cap was tested at 16 and 15, so this is disclosed. But neither constant is tested at its real value.
3. **Ruling H 4 says "checked arithmetic"; the code uses bounds checks instead.** `table.rs` refuses a table with a 0 edge or one past `MAX_ROW`/`MAX_COLUMN`, and widens one subtraction to `u64`. That prevents overflow. There is no `checked_*` call.
4. **`--whole` has outcomes and keys the rulings do not list.** None of them fired in this run (all 0).
   - A `not_built` outcome (whole.rs, the TooManyEdges branch) is added to the outcomes that must add up (main.rs `outcomes`). Ruling I 8 does not list it.
   - The differ cells are split four ways (set_agree, set_differ, set_other, no_set) where ruling J 4 asks for two (in a set, in no set). This is a superset.
   - `whole.cell_refused.<why>` keys are added.
5. **A doc comment disagrees with the code.** The whole.rs module doc says `whole.changed.precedent` takes the first precedent "in the graph's order". `first_precedent` actually walks `graph.precedents(v)`, which `build_capped` sorts by node index (load order), not topological order. README rule 8 says "first precedent done", which matches neither precisely.
6. **An edge case is miscounted (not triggered here).** Suppose a cell outside every marked cycle uses OFFSET to reach its own cell. It is treated as same-component and pending, so it waits on itself. `left()` then gives it `refused.cycle` and adds to `whole.cycle.left`. But `component()` returns early for a component not marked as a cycle, so the cell never enters `whole.cycle.cells`. The checks `cycle_cells_are_done_or_left` and `cycle_left_is_refused_cycle` would then disagree with each other.
7. **The edge count `reads_kept` uses graph edges, not what the evaluation read.** whole.rs counts `reads_kept` when any precedent edge is kept, before the stale check. A cell that ends `stale` through `read_refused` can therefore also add to `reads_kept`. Ruling I 8 says "a formula that reads a kept cell is evaluated ... counted in reads_kept", which this mostly follows.

### 2. Do the logs contain every line the spec requires?

**PARTLY.**

Present and checked:
- **Ruling I 12, byte-equal outputs:** run.log 2569, 2581, 2586, 2591, 2596 and 2606, with the cycle-key check at 2597. I recomputed the hashes of all six record files, and each equals the output's hash.
- **Core and budget:** emend untouched (1244), budget 456360 (2871).
- **Gate:** nine PASS lines (1372 to 1382).
- **Tests on both targets:** 1421 to 2346, graph tests 17 (2360), named tests 2462 to 2513.
- **Sizes:** 3265 to 3269 and 3405.
- **Ruling J 4's counts:** cycle counts by producer, tries and most tries (2735 to 2742; whole.txt 814 to 821); `order` 0 and `reads_refused` 0 (whole.txt 1174, 1177); the differ split (2714 to 2732); the FINDING (2733).
- **Ruling K 2:** the control and the line (2711 to 2713).

Disagreements:
1. **Most of ruling K 3's expected figures are printed but not asserted.** The Excel-written 1472/141/25/2, differ 372 split, stale 30, cycle computed 234 / left 0 / capped 0, and proven 24 appear only as information lines (2639 to 2800). The as-expected checks in the `--whole` section cover only:
   - cells read 263528 (2635);
   - the 222 changed cells (2713);
   - cycle cells equal to P1's 234, and left equal to refused.cycle (2743).

   They are covered indirectly, because whole.txt has the same sha256 in dry2 (dry2-run.log 2603) and the logged run (run.log 2610). No line checks that equality as an expectation.
2. **Three outputs are compared to older records, not P2's.** proof.txt, survey.txt and functions.txt are compared with records under m11p1-p2, m11p1-p1 and m11p3-p1, where ruling I 12 says "P2's record". The m11p5-p2 record holds only compare, criteria and graph, so this is reasonable, but it is not literally what the ruling says.
3. **The line meant to show the cycle workbook's producer prints nothing.** run.log 2746, "the producer of each workbook holding a cell on a cycle:", is empty after the colon. The README's claim that the workbook is Excel-written rests instead on 2736 (`by.whole.excel.cycle.cells` 234) together with 2738.

### 3. Does every number and quoted string in the README appear in a primary?

**PARTLY.** All sha256 values, driver line counts (1114, 1107, 1040), run counts (305/2/0, 322/1/1, 324/0/1), times, item 8 to 11 figures and both function lists match the logs and whole.txt. Disagreements:

1. **One wrong line citation.** "STOP 0 and script exit status 0 (line 3427)": STOP 0 is at line 3416. Line 3427 is the exit status only.
2. **"in 40.55 s" (What is not done here)** appears in no log, ruling or record. Neither does the claim that the H 3 test passes on the code from before ruling H 3.
3. **"10 significant digits"** is part of the unrecorded diagnostic. The README does say that diagnostic is in no record, as ruling K 5 requires.
4. **The causes given for the 222 changed cells are not shown by any primary in this record.** The README attributes them to "the class of 0063 cause 3" for 16c3be622455 and ae7e17525a35, and to "0063 cause 1, its 88 cells" for 6e0be3d0f2b1.
   - The 88 is primary: m11p5-p2/compare.txt 370 has `diag.first.b.equal_at_cached_digits.yes 88` for that workbook. But those 88 are its set_differ cells, not its 26 changed cells.
   - The attribution of the 98+98+26 cells rests on the dry1 stop report, which ruling J 5 accepted. Unlike the no_set case, the README does not say it rests on that report.
5. **"Each INDEX or SUM names its table's own column as an area"** (item 10) cites no line. The only primary is dry1-run.log 2649 to 2650 (`cycle.edge.table.direct.INDEX.0` 16848, `SUM.0` 216). That shows table edges in INDEX and SUM first arguments. It does not show "own column".
6. **Some of the "new tests" at lines 2464 to 2486 were not new.** Lines 2467, 2468 and 2469 name existing tests that this phase changed: the range-operator test, the H 5 case added to the existing dates test, and the class-count test.
7. **"seven graph tests of ruling J 3"** (rule 13 and For part 6) is wrong. Ruling J 3 lists six. The seventh, `the_tries_of_a_component_are_capped`, comes from ruling J 2's cap. An Excel case for "the cap of tries" checks an emend bound, not Excel behaviour.
8. **The rule numbers cannot be traced to the rulings.** Ruling J 7 numbers dry1's rules (1 to 10, with rule 9 replaced) and ruling K 7 and K 8 letter dry2's (a to e). The README renumbers them 1 to 13 without a mapping.
   - README rule 9 (shared members) is not the rule 9 that ruling J 7 replaced.
   - Ruling K 8's "[C] rules 3, 6, e" become "3, 6 and 13", and nothing shows that 13 is e.
   - Thirteen rules does not obviously equal dry1's nine remaining plus a to e.
   - The stop reports are not among my inputs, so I could not check this mapping.
9. **The emend-calc size figure leaves out the graph.** "emend-calc over emend with refs alone 240694" is the eval consumer minus the lexer consumer (run.log 3269). The graph and `run` are not linked in it. With them the figure would be 657310 - 393748 = 263562. The README lists the graph's 22868 on a separate row, but the label suggests the whole crate.
10. **Smaller points.**
    - "dry2 wrote the same bytes for whole.txt" is true (dry2 2603, run 2610), but no line is cited.
    - The dry1 summary describes its two "no" lines as "the i686 step" and the PASS count. The literal lines are "the gate exits 0: no" and "PASS for each of its nine steps: no" (dry1 1339 to 1340). The cause was the i686 step (1278).
