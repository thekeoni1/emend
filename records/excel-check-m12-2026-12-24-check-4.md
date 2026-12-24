The record's sha256 is as given (cd78b500...), 313 lines. In this answer "record" is `records/excel-check-m12-2026-12-24.md` and "spec" is `specs/0071-excel-check-and-release-0-4-0.md`.

## The changed lines

1. **"In the 22 cases ... contradicted none" (72-74): holds.** The 22 are the lines of section 3.1 of the round 3 design note. Excel's round 3 answers equal `emend-calc`'s for 19. `mid-9`, `replace-10` and `timevalue-6` are refused, as K 5 and K 14 rule. `dcount-9` and `dcount-10` give 18 on both sides.

2. **"A probe contradicted one" (74): holds, and `ADDRESS` is the only one.** The 14 differing probes, with `emend-calc`'s answers before K 1 and after K 14, from the design note, the code and round 3's `run.log`:

| Probes | Before | After | Excel |
|---|---|---|---|
| `mround-19`, `mround-22` to `mround-28` | lower multiple | same | upper multiple |
| `rept-12` | `<>` | same | #VALUE! |
| `search-14` | 1 | same | 2 |
| `pv-9` | #NUM! | same | #DIV/0! |
| `rate-18` | #NUM! | same | #VALUE! |
| `dsum-14` | #VALUE! | same | 0 |
| `address-15` | `'.a'!$C$2` | `.a!$C$2` | `'.a'!$C$2` |

   K 3 touched only logicals in `MROUND`; K 12 only a logical not in a cell. `REPT` and `RATE` have no K change.

3. **`ADDRESS` (74-76): holds.** Commit a00eb7e (K 9) let a full stop through in any place. Commit f37eedb (O 6) quotes a text whose first character is one. `address-15` then agrees (`records/logs/m12p4-p3/run.log` 3573).

4. **The seven changes (76-78): holds.** Each has a round 3 case that agrees now and did not before: the eight `mround` cases (3537), `address-15`, `rept-12`, `search-14` (3573), `dsum-14`, `pv-9`, `rate-18` (3610). No case that agreed before is lost.

5. **Round 2 (134-137): holds.** The results file has 285, 136 and 41 lines, no `open-error`. The 41 are two controls, the eight cases of round 1's table, and 31 ids absent from round 1's results.

The changed lines agree with the tables at 106-115, 141-143 and 192-194, with lines 196-198, and with ruling U.

## Faults

**WRONG:** none.

**UNSUPPORTED:** none.

**LOOSE:**

- Record 74, "A probe contradicted one". True of changed answers. But `pv-9` also went against a clause of K 10: "a result that is no finite number is `#NUM!`" (spec 830-831), where Excel gave #DIV/0!. The answer was #NUM! before K 10 too, so no changed answer was contradicted. Record 209 states the correction.
- Record 167-168 (unchanged), "a full stop inside it". K 9 (spec 827) says "for a full stop", and its code also reached a first one, as record 74-76 now says. Item 9 reads narrower than the change was.
- Record 15 (unchanged) names "rulings F to S". The changed passage cites ruling O, whose sentence "Excel contradicts no change already made" (spec 1122) is corrected only by ruling U 1. A reader who follows the citation meets the opposite statement, with no pointer to U.

Wrong statements: 0

Not checked: unchanged lines beyond those compared above, Milestone 11's files, and anything that needs a build or a run; `emend-calc`'s values are read from logs, the design note and code.
