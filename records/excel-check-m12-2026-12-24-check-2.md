The second check of the record, a fresh subagent; the file it read had the sha256 b64ce963dfe0cfcfd935933e43ef07cf0a7be0658b3d6c73a1ac0deabc04c9a2. Its answer, verbatim:

**1. Does the record match the rulings, and say nothing they contradict? PARTLY.**

I read all 306 lines against rulings F to S. The round tables, the lists of eight, fourteen and seven changes, the limits, the maintainer's decisions and the case ids match, with S's corrected figures in place. The exceptions:

- WRONG (small): line 129, "and 41 changed or new cases of `0068.txt`". There are 39. `records/logs/m12p4-p2-r2/cases-0068r2.txt` has 41 case lines, and two are the controls `ctl-1` and `ctl-2`, identical to round 1's lines. The rest are round 1's eight and 31 new ones. The spec says "41 of the workbook of `0068.txt`" (J 1). Line 138 says the counts hold the controls, but this sentence calls all 41 changed or new. The totals 41 and 462 are right.
- LOOSE: lines 67-68, "Excel confirmed every case line changed after round 2 (ruling O)". Ruling O says 19 agree, 3 are refused, and "Excel contradicts no change already made". For `mid-9`, `replace-10` and `timevalue-6` Excel gave a value where `emend-calc` refuses. Lines 189-190 state this correctly.
- LOOSE: lines 144-145, "Twelve give Excel's answer". This holds for the cases asked in round 2. Item 10 speaks of "a rate of -1 and under", but `PV` at exactly -1 still gave #NUM! where Excel gave #DIV/0! (`pv-9`), until ruling O 4.
- LOOSE: lines 15-16 name "rulings F to Q" as sources. The figures 4.0e-14 and 1.0e-10 (lines 245, 251) come from ruling S 1. K 17 and K 18, which lines 174-175 cite, still say 4.1e-14 and 1.1e-10. The record does not mention S, so a reader following its citations finds other figures.

**2. Does it cover the three rounds, and do the logs hold the lines? YES.**

- Results files: 805 (387, 281, 137), 462 (41, 285, 136) and 72 (20, 30, 22) lines. Case, file and row match the three stage manifests in order. In round 1 exactly the 281 and the 137 carry `open-error`; rounds 2 and 3 have none.
- Round 3's 72 are 6 controls, 22 changed, 40 probes and 4 for a tag. The 14 differing probes follow from 18 differences less those 4.
- Reread (`m12p4-p3/run.log` 3306, 3393, 3438, 3499, 3534, 3570, 3607): every row of the table matches. The tally is 272 and 0 (3819-3820).
- The log's 21 differing ids are the nine plus twelve listed. Its 14 refused of `0069.txt` and 9 of `0070.txt` are those listed, and round 3's four and three are among them.
- Relative differences, all 21 recomputed from the printed values: the largest of the nine is `fv-1`, 4.018e-14; the largest of the twelve is `irr-12`, 1.031e-10. The next is `rate-6`, 8.0e-11. At 50 digits `fv-1` rounds to `emend-calc`'s double.
- `MROUND`: 7.05 was answered in round 1, 4.35 in round 2, 6.05 in both, and the thirteen in round 3 (1.15 also in round 2). Eight went up and five down. The stated rule fits all sixteen; the largest shortfall rounded up is 2^-48, the smallest rounded down 2^-47.
- `LARGE`: no case in the three cases files. F11t009 to F11t011 are in `m11p6-round2/results-excel11.txt` 139-141.

**3. Does every number, hash and quoted string appear in a primary? PARTLY.**

The three result hashes, the nine files' hashes in the README, the machine lines, the checklist answers and Excel's eight values of round 1 all check. The code comments mark each limit in lines 271-287, as the record says. Not in a primary, or not where the record says:

- The "41 changed or new" above: the number is in the primaries, its description is not true.
- LOOSE: lines 4 and 18-19 say the listed sources hold every count. `records/logs/m11p6-round2` is used at line 291 but is not in that list. The two relative differences are printed in no log; they follow by calculation, and ruling S states them.
- The counts before each round's changes rest on rulings G, K and O, as the record says. Round 3's can be derived from the log's "agree now and not before" lines (3537, 3573, 3610): 10, 22 and 13.
- "Removed Records: Formula from /xl/worksheets/sheet1.xml part" rests on ruling F 2 alone; no file from the maintainer holds it. The record cites F 2.

No statement is UNSUPPORTED.

Wrong statements: 1
- Line 129: "41 changed or new cases of `0068.txt`"; it is 39 and the two controls.

Not checked: I ran no build, test, script or comparison, so `emend-calc`'s values are those the logs print. I did not open the staged workbooks, the comparison outputs kept outside the tree, or the first check's answer; ruling S told me its main findings.
