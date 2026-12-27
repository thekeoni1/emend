# The third independent check of specs/0074 P1, verbatim

A fresh subagent was given the spec with rulings A to F, the note, the three
code and test diffs, planning's words as files, the logs, the scripts, the
stop reports, the first two checks and the draft of README.md. Its answer
follows. README.md says what was changed after it.

**1. PARTLY.** The diffs do what the spec, rulings A to F and the accepted note ask of P1. I found no P2 to P4 work and no change to the core.

Holds:
- `NEWER` has the 31 names. The class is the 23rd, given before arguments are counted.
- `recalc::calls` has three readers (`recalc.rs` 385, 685, 739). The prefix is ignored where 0.4.0 ignored it; `classify` asks the whole name.
- 17a38df covers all of ruling F 3: three forms, each in `IF`, `IFERROR` and `CHOOSE`, with result, kept list, cached value and flag. `_xlfn.IFS` stands for the 31.

Disagreements, from reading only, not run:
- The test's comment says the two kept forms are kept "wherever they stand". `classify` does not look inside defined names. A formula reading a name whose text calls `_xlfn.SUM` is still refused as `function` if the call is reached, and computed if not, as in 0.4.0. Ruling F 2 ("anywhere in its text") is true of the formula's own text only. No test pins the class: `a_prefixed_volatile_function_is_fed_by_every_edit` asserts only that B5 is in the kept list.
- "Each formula is alone in its workbook" is loose. The fixture's base formulas are there too, and some are fed by A1. They compute, so the flag assertion stands.
- Unstated consequence of ruling F: cells reading an affected cell change too. They become computable in the first form and stale in the second.

I found no other undeclared behaviour change.

**2. YES**, with weak checks. run-3.log 1774: 145 as expected, 0 not, 0 FINDING, exit 0; my count agrees.

Present:
- gate 368-375, 387; dependencies 382
- tests 775, 936, 979, 1368, 1529, 1572; new tests 981-987, 1574-1580
- fix control 1620; budget 1687
- bare counts 1708-1709; base equality 1761; corpus manifest 1691, 1763

Weaker than their words:
- Line 323 ("nothing but the spec differs") is vacuous here: the code commit and the argument are both 17a38df.
- "No count over the 39 changed" (1761) does not test `recalc.rs`. The report says so.
- The new branch test has no control on older code, so no log proves the "was" half of ruling F.
- The fix control ran on the host target only.
- The path check runs after paths are replaced.
- Step 9 reads commits, so this record's new files still need their scan.
- "Nothing is pushed" (284) reads origin's main only.

**3. PARTLY.** I recomputed every sha256 in the table and the three word hashes; all match. Commits, times, tallies, test counts, budget figures and cited log lines hold. The driver changes listed match the script diffs.

Does not hold, or has no primary:
- "kept as `other_function` wherever the call stands" is too broad: a call inside a defined name's text is not kept so (see 1).
- "Before each run the driver was tried with its slow lanes left out" has no primary for the logged runs. 17a38df was committed at 21:04:26Z and run 3 started at 21:04:31Z. The final driver names that commit, so only an earlier form can plausibly have been tried.
- "It passed as first written" has no primary.
- "Two readers ... still take them without the prefix" sits badly with "`recalc::calls` has three" later. All three use the stripped name somewhere.

Omitted:
- The defined-name limit, which part 4's changelog line needs.
- The effect on cells that read an affected cell.
- That line 323 is vacuous in run 3.

Before the record commit I would correct the "wherever the call stands" sentence and the trial sentence, and put the defined-name case to planning.
