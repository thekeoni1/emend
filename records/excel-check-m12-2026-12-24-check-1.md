The first check of the record, a fresh subagent; the file it read had the sha256 dcbd1dda4ab69ca32eb8bfe569c3b0439d649975035a9f18a3b4a62c06b0b904. Its answer, verbatim:

**1. Does the record match the rulings?** PARTLY.

- The per-round tables, the change lists (G's eight, K 1 to 14, O 1 to 7), the maintainer's two decisions and the limits match rulings F to Q, except for the points below.
- Three wrong statements repeat a slip in a ruling; the `LARGE` one contradicts a ruling.

**2. Does it cover the three rounds, and do the logs hold its lines?** YES, with one gap.

- Lines recounted in the results files:
  - Round 1: 387 + 281 + 137 = 805, of which 418 are `open-error`.
  - Round 2: 41 + 285 + 136 = 462.
  - Round 3: 20 + 30 + 22 = 72.
- Round 3 splits into 6 controls, 22 changed lines, 40 probes and 4 retagged cases.
- `m12p4-p3/run.log` gives the reread table exactly, with 272 checks as expected.
- Its 21 differing ids (9 + 12) and 23 refused ids (14 + 9) are exactly those the record lists.
- Gap: the counts before each round's fixes (377/8, 35/4, 259/11/10, 97/28/9 and round 3's) stand only in rulings G, K and O. The comparison outputs are in none of the five log directories. I read those outputs outside the tree, and their differ, refused, not-read and stale ids fit the rulings.

**3. Does every number, hash and quoted string appear in a primary?** PARTLY.

- The three results hashes match the files. The nine files match their README and rulings F, J and N.
- The machine values and by-hand answers match the files.
- The "Removed Records" quotation stands in ruling F 2 only.
- Recomputed to 50 digits, the exact `fv-1` value does round to `emend-calc`'s double.
- The rule in round 3's item 1 fits all sixteen halves.

**WRONG**

1. "no case of `LARGE` with such a k went to Excel" (lines 280-281).
   - Excel answered these in Milestone 11. `records/logs/m11p6-round2/results-excel11.txt`: line 139, `LARGE(C1:C4,2.1)`, 3; line 140, k 0.5, `#NUM!`; line 141, k 4.01 of four numbers, `#NUM!`.
   - `m12p4-p2-r2/design-note.md` lines 58-61 says "Excel has answered that". Ruling H 6 (spec lines 627-628) says "`LARGE` left as Excel confirmed it in Milestone 11".
   - The code comment (`aggregate.rs` lines 113-118) cites F11t010, so the list's heading, "Rules that reach past what Excel was asked, each marked in the code's comments", is false for this item too.
   - True wording: no such case was in this check's set; Milestone 11's answers stand.
2. "The largest relative difference is 4.1e-14, at `fv-1`" (lines 236-237).
   - `run.log` prints 32775.86936129253 and 32775.86936129121. The relative difference is 4.018e-14, so 4.0e-14.
   - `fv-1` is the largest of the nine. Ruling K 17 has the same slip.
3. "the largest relative difference is 1.1e-10, at `irr-12`" (lines 243-244).
   - `run.log` prints 0.0031141819460006595 and 0.003114181946321626. The relative difference is 1.031e-10, so 1.0e-10.
   - `irr-12` is the largest of the twelve. Ruling K 18 has the same slip.
4. "With round 2's three that is sixteen answers" (lines 188-189).
   - Ruling N 2 names the three as 4.35, 6.05 and 7.05. `MROUND(7.05,0.1)` (`mround-16`) is in round 1's results only; neither round 2's results nor its manifest holds it.
   - The total of sixteen is right. True wording: "with three from rounds 1 and 2".

**UNSUPPORTED**

- None beyond the gap under question 2. That round 2's last row is 241 rests on ruling K 13, where planning read the staged workbook.

**LOOSE**

- "Excel contradicted no change made after round 2 (ruling O)" (lines 64-65). This is ruling O's sentence. But the K 9 change took `ADDRESS` with `.a` from `'.a'!$C$2` to `.a!$C$2` (`m12p4-p2-r3/design-note.md` line 48), and round 3's `address-15` gave the quoted form. Excel confirmed every changed case line, but not the full reach of K 9; O 6 corrected it.
- "Fourteen changes followed Excel" (line 139). Items 5 and 14 end in refusals for `mid-9`, `replace-10` and `timevalue-6`, where Excel gave a value. The items say so; the heading does not.
- "No case that agreed before a change differs or is refused after it" (lines 219-220). `m12p4-p3/run.log` checks this for ruling O's changes only. For the earlier changes it follows from comparing the lists.
- "one id (`mode-7`) stands in two files" (line 21). True of the cases proper; `ctl-1` and `ctl-2` stand in all three.

Wrong statements: 4

1. `LARGE` never asked (lines 280-281).
2. 4.1e-14 at `fv-1` (line 237).
3. 1.1e-10 at `irr-12` (line 243).
4. "round 2's three" halves (line 188).

Not checked: I ran neither `emend-calc` nor the comparison tool, so its values are as the logs print them. I did not open the staged workbooks, repeat the by-hand steps, or confirm in a source outside the spec what the maintainer decided or saw when opening the two workbooks by hand.
