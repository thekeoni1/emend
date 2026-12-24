**1. Does the work do what Q 2 and P 3 to P 6 say, and nothing else? YES.**

- a85f985 and 998594b change the spec alone. Their blobs carry the hashes in their messages (998594b's I recomputed; for a85f985 I rely on run.log).
- 293dbfe changes only `//!` lines, in `eval/database.rs` and `eval/financial.rs`. It says what P 3 asks. By reading the code: FALSE as a field gives #VALUE!; PV at -1 with nper above 0 gives #DIV/0!; FV at -1 with nper below 0 is not finite, so #NUM!.
- The logged driver differs from dry run 2's in AHEAD, AFTER, DOC_Q, DOC_Q_SHA, one check with its `prev`, and one header comment line. The README omits only that comment line.
- The invocation is `run 998594b...` (line 11). HEAD is 998594b, the tree is clean, and the index is empty.
- The README states all five of P 4's notes.
- Nothing is pushed: main is 60 ahead, and log line 902 onward confirms origin at 6f23cdd. Nothing under the work directory is newer than 08:40 on 2026-12-24, so nothing was staged.
- Still to do: the record commit, with its message listing the hashes.

**2. Does run.log hold every required line, with the wanted results? YES.**

- Gate: 975-982, 2169, 3815. Tests: 1352, 1512, 1554, 1938, 2098, 2140.
- Budget: 2245-2246. Sizes: 2592-2593.
- The 39: 2621, 2641-2642.
- LibreOffice totals: 2854, 3056, 3221. Untagged none: 2856, 3058, 3223. Cause-tagged agreeing, 0: 2885, 3089, 3247.
- Reread: 3306, 3393, 3438, 3499, 3534, 3570, 3607. No agreement lost: 3310, 3397, 3442, 3503, 3538, 3574, 3611. O 8's cases: 3575-3576, 3612-3613.
- Route: 3664, 3707, 3765. Tally 272, 0, 0: 3819-3821. Exit 0: 3825. Home paths 0: 3826.

I counted 272 as-expected lines myself. Oddities the tally does not show, none a failure:

- Line 916 says "the last doc commit is ruling O's, a670e73". That is untrue at 998594b, where P's and Q's doc commits follow. The README lists this check as weak, but not that its words are now false.
- Line 3456 shows `untagged_differ 4` in round 2's 0070: pv-2, rate-6, nper-2 and ppmt-2, untagged in that round's older cases file. All four are in O 8. The README does not mention it.
- A javaldx warning appears three times (2675, 2895, 3099); the driver allows it.
- Line 983 is `SKIP privacy`; the privacy step ran separately and passed (2169).

I found no private content or literal home path.

**3. Does every number, hash, line number and quoted string in README.md appear in a primary? PARTLY.**

All seven hashes, every run.log line reference, the commit list, both tables, the size deltas and the dry-run tallies check. Exceptions:

- "worked out from round 3's output before any run on this code" copies a driver comment, but is not true as worded. Dry run 1 had already run at db93d17, whose code differs from 998594b's in comments alone. The script that writes these figures is stamped 09:06:35, after dry run 1 ended at 09:01:23. "Before any LibreOffice run on this code" would fit what I found.
- "Its point 5 [is closed] by dry run 2": point 5 also names a stage, which dry run 2 did not build. P 5 rules that none is built.
- `MROUND(1.15,0.1)` as 1.2 here is in stop-report.md, not in run.log. Excel's 1.2000000000000002 is in the results files.
- The stubbed trials are, as the README says, outside the record. Their logs exist: 82, 194 and 40 as expected, 0 not.

**Not checked:** I ran no build, test or script, and did not query origin. I did not re-review O 1 to O 7 beyond PV, FV and the database field, nor recompute the binary sizes or the comparisons.
