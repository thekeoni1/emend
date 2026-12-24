The third check of the record, a fresh subagent given the lines changed since the second; the file it read had the sha256 20190f0cfdb24d021281872f6a1c959d71559fffce4e520f4d3be08a82d1a1f9. Its answer, verbatim:

The record's sha256 is 20190f0c..., 313 lines, as given.

**Fault in a changed line: WRONG**

1. Record lines 72-74: "Excel contradicted no change made after round 2 in the cases it was asked (ruling O: 19 agree and 3 are refused as ruled)."
   - `address-15` was one of the 72 cases asked, and there Excel contradicted change K 9.
   - Before K 9 `emend-calc` gave `'.a'!$C$2`; after it, `.a!$C$2` (`records/logs/m12p4-p2-r3/design-note.md`, section 3.4; its `run.log` line 3260; commit a00eb7e).
   - Excel gave `'.a'!$C$2` (`round3-results-cases12.txt`, `address-15`).
   - The record's next sentence (lines 74-77) says as much, so the two disagree.
   - Ruling O has the same words ("Excel contradicts no change already made"), but its 19 and 3 are of "the 22 cases of K 1 to K 14". `address-15` is one of the 40 probes.
   - True wording: "In the 22 cases of round 2's changes Excel contradicted none (ruling O: 19 agree, 3 are refused as ruled); a probe contradicted one, `ADDRESS` with a first full stop, and it was corrected."

**UNSUPPORTED**

None found.

**LOOSE**

1. Record lines 135-136: "its two controls and 39 changed or new cases".
   - The count is right: 41 lines, two controls.
   - Against round 1's `0068.txt`, 31 are new and 8 are round 1's differences.
   - Of those 8, seven lines are identical to round 1's; `mround-2` changed in its tag alone. What changed is `emend-calc`'s answer.
   - Ruling G 11 uses "changed" this way ("the eight above included"), so it is not false. "31 new cases and round 1's eight" would be plain.

**Changed lines that hold**

- Sources: Ruling S 1 corrects K 17 and K 18, the two figures of ruling K. It also corrects N 2; the record does not repeat that error (line 202).
- Relative differences, computed from the values in `records/logs/m12p4-p3/run.log`: `fv-1` 4.018e-14 and `irr-12` 1.031e-10. Each is the largest of its group (nine and twelve cases). The exact value of `fv-1`, computed to 50 digits, rounds to `emend-calc`'s double.
- Milestone 11's returned files are used for `LARGE` alone (lines 296-299). F11t009 to F11t011 are there, and no cases file of this check holds `LARGE`.
- Counts in the changed lines: each is printed in a named source or is a count of lines. Round 2's results hold 41, 285 and 136 lines, 462 in all, with no `open-error`.
- 19 agree and 3 refused: printed in ruling O; the three are `mid-9`, `replace-10` and `timevalue-6`.
- The fourteen changes, against round 2's results as read again with the changed code (`records/logs/m12p4-p2-r3/run.log`, lines 3578-3732):
  - Items 1 to 4 and 6 to 13 agree on every case ruling K names for them.
  - Item 5 (`mid-9`, `replace-10`) and item 14 (`timevalue-6`) are refused where Excel gave a value.
  - "Twelve" and "two" are right.
- Apart from the fault above, the changed lines agree with the tables at lines 139-143, 190-194 and 223-231 and with lines 196-198.

No wrong statement was noticed in an unchanged line.

Wrong statements: 1

- Lines 72-74: Excel did contradict a change made after round 2, in `address-15`.

Not checked: the unchanged lines beyond their agreement with the changed ones, the workbooks themselves, and the comparison outputs kept outside the tree; no code was run.
