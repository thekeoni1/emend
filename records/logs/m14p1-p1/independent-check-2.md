# The second independent check of specs/0074 P1, verbatim

A fresh subagent was given the spec with rulings A to E, the note, the two
code diffs, planning's words as files, the logs, the scripts, the stop
reports, the first check and the draft of README.md. Its answer follows.
README.md says what was changed after it.

**1. PARTLY.** What the spec asks for is there, but one behaviour change is undeclared.

Holds:
- `NEWER`, `NotYetComputed` (23rd class) and whole-name `classify` match rulings A 4 to A 6.
- `recalc.rs` 385 marks `SUBTOTAL` cells as 0.4.0 did (D 1).
- The 31 names are written out in a test (D 3).
- No P2 to P4 work; no core change.

Readers:
- `recalc::calls` has three (385, 685, 739). The first two, and the fed-by-every-edit lists in the third, act as in 0.4.0.
- `functions::find` and its users in `graph.rs` and `eval.rs` are unchanged. `Names::calls` is a separate function, unaffected.

Undeclared, found by reading `classify`, `Run::attempt` and the lazy `IF`, `IFERROR` and `CHOOSE`; not run:
- **Newer name in a branch not taken.** `IF(TRUE,1,_xlfn.IFS(TRUE,2))` was kept as `other_function`. `classify` now passes it, so it evaluates to 1, is written, and alone no longer sets `fullCalcOnLoad`. Note section 5 says the cached value is kept and recalculation requested, "both as today". That is false here.
- **Prefixed listed name there.** `IF(TRUE,1,_xlfn.SUM(1))` was computed and written; it is now kept and sets the flag. Ruling A 5 describes only "refused to kept".
- **Other classes.** A newer-name cell can now be reported `Stale` or refused as a cycle, where it was always kept.

The first may be desirable, but no ruling states it. The only branch test (`functions/tests.rs`) calls the evaluator, not `recalculate`.

**2. YES**, with weak checks. run-2.log 1750: 127 as expected, 0 not, 0 FINDING, exit 0.

Present:
- gate 349-356, 368; dependencies 363
- tests 754, 915, 958, 1345, 1506, 1549; new tests 960-965, 1551-1556
- fix control 1596; budget 1663
- bare counts 1684-1685; base equality 1737; manifest 1667, 1739

Weaker than their words:
- **"No count over the 39 changed" (1737)** does not test `recalc.rs`. `calc-survey --whole` has its own `calls` and kept rule (`compare/whole.rs` 280, 603-609) and never calls `recalculate`. It could not have seen the `SUBTOTAL` fault.
- **The six zeros (1729-1734)** are nearly built in: that rule keeps a cell calling a newer function directly as `other_function`, so it never reaches the new class.
- The path check runs after the paths are replaced.
- The privacy step reads commits, not the uncommitted record files.
- The fix control ran on the host target only.

**3. PARTLY.** I recomputed every sha256 in the table and both word hashes; all match. Commits, times, tallies, test counts, budget figures and line references hold, including base line 2621. Dry run 3's printed driver differs from `m14p1-p1-run-2.sh` only by ruling E's commit and hash.

Does not hold as worded:
- "so this shows that nothing else moved": it shows that for the evaluator and graph as `--whole` uses them, not for `recalc.rs`.
- "`_xlfn.SUM` was refused before": only where evaluation reached it.

Omitted:
- The branch-not-taken changes in 1.
- That `--whole` and `recalculate` now classify a newer-name cell differently (`other_function` against `not_yet_computed`).
- Dry run 3's driver also changed the expected test count, the test list and the code commit; the report lists only the chain, the two D 4 checks and the fix's test.

Before the record commit I would put the branch-not-taken change to planning, correct the "nothing else moved" sentence, and add a `recalculate` test for both forms.
