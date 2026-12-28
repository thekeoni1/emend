# The independent check of specs/0074 P2, verbatim

A fresh subagent was given the spec with rulings A to J, the two code diffs,
planning's word as a file, the three runs' logs, the driver, the note, the
stop reports and the draft of README.md. Its answer follows. README.md says
what was changed after it.

1. PARTLY. The code does what rulings H and I say, with one effect on published behaviour that no ruling states.

- Read: both diffs in full. The fourteen functions, their argument limits, `lookup_not_computed`, `sorted` (`xlookup.rs`), `holds_formula` and ruling G 2's test match the note as ruling H changed it. `MATCH`'s code is unchanged. I found no reader of a changed function that the note or the stop reports leave out.
- Run (scratch copy at cb47d29, since deleted): the fix can make a formula stale that was computed correctly before. With F2 a kept formula and A1 edited to 4, `ROW(INDEX(F1:F4,2))+A1` in A5 is written as 6 with 2739c43's `graph.rs`, and is `stale` with 78d14a9's. `ROWS(Sheet1!F2:Sheet1!F4)+A1` goes from 7, written, to stale. The new edges cover INDEX's whole area and the range's corners, whose values are not read. This is reported, not silent, and follows from ruling I 2's letter. But stop-report-2.md says only that such a formula "can now be stale where it was left alone", and the README lists two consequences and not this one. Planning should rule on it as accepted, and part 4 should carry it.

2. PARTLY. Every line the spec requires is in run.log: the gate, both targets, the dependency, `unsafe`, the budget, the 39 workbooks, the manifest before and after, and the controls. I counted 284 as expected, 0 not, 0 FINDING. The script printed inside each of the three logs hashes to the sha256 that log states. Checks weaker than their words, or gaps:

- "each argument rule" is not fully tested. Run: I removed the array-argument places of `XLOOKUP` and `XMATCH` from `eval.rs` (lines 1338 and 1339), and every emend-calc test still passed. The unmodified code does refuse `XMATCH(20,A1:A5+0)` as `array_argument`.
- I found no test for `SWITCH(0.3,0.1+0.2,5,6)` (the note's choice on results near 0), for `XMATCH(3,3)`, or for `XLOOKUP` with areas on another sheet. The first two give 6 and 1 when run, as the note and stop-report.md say.
- No test holds the range corners' edges, the first consequence accepted by ruling J 1.
- Line 427 looks at lines removed from `lookup.rs` alone, not at lines added or at the helpers it calls. By reading, those are unchanged.
- The path check covers run.log alone. The other record files need their own scan. Mine found no home path and no non-ASCII byte; stop-report.md names the system's temporary directory once, with no file under it.

3. PARTLY. All seven sha256s in the table and the word's are right. The commits, times, exit codes, test counts, budget figures and the count of nineteen commits are right. The logged run's driver differs from dry run 2's in two lines, as stated. Corrections:

- "(301 to 360)" does not cover "the documents at planning's hashes". Those are lines 362 to 374.
- "after dry run 1" for when the graph's fault was found is in no primary. stop-report.md and ruling I say only that it was found outside the run.
- "The lines of the fourteen are 0": the log says each is 0 or `unproven` (2609).
- "Every other rule of the fourteen is held by tests of the evaluator" is false, by the gaps under question 2. Add the tests or name the gaps.

The sentences about `recalculate` (ruling F 4). These have a test that shows them and say no more than it does: the stored and bare forms, the branches not taken, G 2, `XLOOKUP`, `UNICHAR(5)`, and `ROWS` and `COLUMNS` over `IF`. These say more:

- "the same through a name", after "for each of the four functions": the `recalculate` test uses `ROW` alone. The graph's test covers names in all four.
- "`ISFORMULA` follows the edits: ... a kept formula, and cells of another sheet": no test edits the other sheet, and the kept formula tested is one no edit feeds. Run: `ISFORMULA` of a kept formula that the edit feeds is `stale`. The note's section 3 states this limit; the README should too.
- "the workbook did not ask for a recalculation", before the fix: the control's output shows no value written, but no test or log shows the flag. Its source is the probe and ruling I; say so.
- The `OFFSET` limit has no test. The README already says it was seen by a probe, in no log.

Before the record commit I would correct the README on each point above and add the stale consequence. The missing tests need a code commit, so whether they come now or in P3 is planning's decision. I found no wrong value in the fourteen functions.

Ran: hashes, counts, driver comparisons, git reads, and the scratch probes and mutation, on the host target. Only read: everything else. I did not re-run the driver, open the corpus or use the network.
