# The independent check of specs/0074 P1, verbatim

A fresh subagent was given the spec, the note, the diffs, planning's word as a
file, the three logs, the scripts, the two stop reports and the draft of
README.md. Its answer follows. README.md says what was changed after it.

**1. PARTLY.** The diff does what P1 asks, with one undeclared behaviour change.

As specified:
- I compared the spec's 31 names, the note's table and `NEWER` (functions.rs, code.diff 116-148) by script and by eye. All 31 match, in order: 29 with `_XLFN.`, and `NETWORKDAYS.INTL` and `WORKDAY.INTL` bare.
- `not_yet_computed` is the 23rd class, given before arguments are counted (code.diff 65-70).
- `classify` asks the whole name (353). `RECALCULATED` and `READS_OUTSIDE` still use the bare name (340, 360, 363).
- The tests listed in the note's section 5 are there. There is no P2 to P4 work, and no change to the core or a manifest.

Disagreement: `calls()` has a third reader, recalc.rs 385, which marks cells holding `SUBTOTAL` so that an outer `SUBTOTAL` skips them.
- `calls()` used to strip prefixes, so a cell calling `_xlfn.SUBTOTAL` was marked. It no longer is, so an outer `SUBTOTAL` now counts its kept value.
- This may fit the whole-name rule, but the note, the rulings, the commit message and the report do not state it, and no test covers it.
- I found this by reading the code, not by running it.

Test weakness: the tests loop over `NEWER` itself. They pin its length, its uniqueness and the two bare names. A misspelled prefixed name would pass.

**2. YES**, with weak checks. run.log 1660: 94 as expected, 0 not, 0 FINDING, exit 0.

Present with the wanted results:
- gate 306-313, privacy 325, tests on both targets, budget 1573
- both bare counts 0 (1595-1596)
- base equality 1648, corpus manifest 1578 and 1650

Dry run 2 passed. Dry run 1 failed as reported (dry1-run.log 1574-1576).

Checks weaker than their words:
- "emend-calc depends on emend alone" (320) reads normal dependencies at default features only.
- "no home path in the log" runs after the driver has replaced those paths, and does not look for temporary paths.
- `count-bare.py` says its counts "can only be too high". It would miss a name in UTF-16 without a byte order mark, one written with character references, or one inside an embedded package.
- Base equality shows no regression. With every new-class count 0, it does not exercise the new refusal on the corpus.
- The privacy step scans commits, not the uncommitted record files. Ruling C 5's scan is still to be done and is in no log I was given.

**3. PARTLY.** All eleven sha256 values in the file table match, as do the word file's hash, the commits, run times, tallies, test counts, budget figures and the base's line 2621. The other line references hold.

Does not hold:
- Report lines 76-77 cite 265 to 283 for the chain, "the documents at planning's hashes" included. The hash checks are at 284 to 288, so the range should be 265 to 288.
- Report lines 85-86, "it can only count too many", is too strong, for the reasons in 2.
- Report lines 52-53 describe the two lists as the only place affected by prefix handling. The `SUBTOTAL` reader is missing.

Omitted:
- The `SUBTOTAL` change above.
- An intermediate driver, f5e164e7..., named in both stop reports. It was superseded before dry run 2 and is not in the record. The report's "changed twice" does not mention it.
- That the tests do not check the 31 spellings against an independent list.
- That ruling C 5's scan of the record files must still precede the commit.

Before the record commit, I would correct the line range and the "only too many" sentence, and put the `SUBTOTAL` change to planning.
