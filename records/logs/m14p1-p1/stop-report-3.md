# specs/0074 P1: stop report after the fix's dry run

2026-12-27, the implementing session. The ONE dry run of ruling D 5 passed:
123 checks and controls as expected, 0 not, 0 FINDING, exit 0. Nothing is
pushed; origin main is dd3c9f7, local is 8 ahead, the tree clean.

Log `<phase>/dry3/run.log`, 1746 lines, sha256
ac701753052efbec35fa01016bfa8d8c6c8f7805813f6be38bfed9b612d584a1. It ran at
4e20965, the fix commit, from 20:35:21Z to 20:46:25Z.

## Commits

- 0b03da2: ruling D, specs/0074 at planning's hash.
- 4e20965: the fix, `recalc.rs` and two test files.

## The fix (ruling D 1 and 3)

- `recalc.rs` line 385 takes the name without its prefixes again.
- Its test, `an_outer_subtotal_skips_a_cell_that_calls_a_prefixed_subtotal`,
  gives 3 for an inner `_xlfn.SUBTOTAL` and for an inner `SUBTOTAL`, and 103
  for an inner `_xlfn.SUM`, which no reader marks. The driver also runs it
  with f920245's `recalc.rs`: it fails there, 103 for 3 (log 1580 to 1592).
- `the_newer_names_are_the_ones_the_design_note_gives` holds the 31 stored
  names written out and compares them with `NEWER`. I compared the written
  list with the note's table by a script; they are equal. That comparison is
  in no log.

## The readers of what P1 changed (ruling D 6)

Found by grep over `emend-calc` and the tools. `recalc::calls` has three
readers and no fourth:

| Reader | What it does now |
|---|---|
| `recalc.rs` 385, the cells an outer `SUBTOTAL` skips | the bare name, as in 0.4.0 |
| `recalc.rs` 685, `slot`, the names' texts | the bare name, as in 0.4.0 |
| `recalc.rs` 739, `classify` | the whole name for `other_function`, the bare name for the two lists fed by every edit |

`classify` has one caller, `recalc.rs` 372. `eval::call`, which gives the new
class, has one, `eval.rs` 1158. `Class::ALL` is read by `calc-survey` alone
(`compare.rs` 195, `compare/whole.rs` 254, `proof.rs` 33 and a test of its
own): each prints one more key, 0 over the corpus. `functions::find` is not
changed. The one behaviour change against 0.4.0 besides the new class is that
a prefix on a listed name (`_xlfn.SUM`) is kept where it was refused.

`tools/excel-set/src/m11/items.rs` 537 describes `_xlfn.CONCAT` as "refused
as function". That set is 0.3.0's; the text is now out of date. I left it.

## The driver (ruling D 4)

`m14p1-p1-run.sh` 4839a36f..., `count-bare.py` c10ee448.... Changed since the
logged run:

- The chain takes the record, ruling D and the fix.
- The dependency check reads every feature and target, and build and test
  dependencies: emend alone (358).
- The path check looks for the home directory and for a file under a
  temporary one (1743), with a planted control.
- The fix's test on the code before the fix.
- `count-bare.py`'s comment says what it can miss; its code is the same.

Before the run the driver was tried on fictional workbooks. By hand I found
the first form of the dependency check to be wrong, and corrected it.

## The rest

- The gate: nine PASS (344 to 351 and 363).
- Tests, on each of the two targets: emend-calc 358, calc-survey 149,
  ref-survey 31.
- The core's budget: 953336 - 533216 = 420120, unchanged (1658).
- The corpus, on copies: `NETWORKDAYS.INTL` 0, `WORKDAY.INTL` 0 (1679 to
  1681); the counts over the 39 as before (1731, 1733); equal to its manifest
  before and after (1663, 1735).

## Asked

The word for the ONE logged run at the fix. If your ruling is a doc commit,
the chain takes it, and nothing else changes.
