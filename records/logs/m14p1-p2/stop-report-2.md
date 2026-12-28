# specs/0074 P2: stop report after the fix's dry run (ruling I)

2026-12-27, the implementing session. The ONE dry run of ruling I 7 passed:
280 checks and controls as expected, 0 not, 0 FINDING, exit 0. No count over
the 39 changed. Nothing is pushed; origin main is dd3c9f7, local is 18 ahead,
the tree clean. No document changed but the spec, by planning's ruling.

Log `<phase>/dry2/run.log`, 2615 lines, sha256
163f1edb41fd1f3339e3143ac73b0a5346e2bd9a7a9cf2ec871ed26c8ec2741a. It ran at
78d14a9 from 22:03:15Z to 22:14:33Z. Driver `<phase>/scripts/m14p1-p2-run.sh`,
sha256 35f1d1878dc51f8372b9b859ead71d62414ea1d63b06d051bc1a15cb5af504cb; the
first dry run's is beside it as `m14p1-p2-run-dry1.sh`.

## Commits

- f99d61b: ruling I, specs/0074 at planning's hash.
- 78d14a9: the fix, `graph.rs` and two test files.

## The fix (ruling I 2 and 3)

Each expression waiting in the graph's walk now carries whether it is the
argument of ROW, COLUMN, ROWS or COLUMNS. There a reference and a table
reference give no edge. Parentheses and a name's text keep the mark; a call's
arguments and an operator's operands lose it. The walk of a name carries the
rule at any depth, so there was nothing to stop for. A name both unread and
read in one formula is walked once for each.

By the letter of I 2, the range operator is an operator too: in
`ROWS(Sheet1!A1:Sheet1!B2)`, where each corner is a reference of its own, the
two corners now give an edge. `ROWS(A1:B2)` is one reference and gives none.

## The tests (ruling I 4 and 5)

Nine new, 408 in emend-calc. Log 2350 to 2359: with 2739c43's `graph.rs`,
eight fail and nothing else does; the ninth, OFFSET's, passes there too.

- Each of the four functions with a call inside: fed and computed.
- A name whose text holds the call, and a name of that name.
- `ROW(A5)` and `ROWS(A1:A5)` in A5, each beside such a call: computed. The run
  finds a cycle by what is read, so this alone would not show an edge; the
  graph's own test shows there is none, for 16 arguments in each function.
- `ROWS(IF(...))` and `COLUMNS(IF(...))`: the crate refuses IF there as
  `array_argument`. The edit was missed silently; now the cell is reported and
  the recalculation asked for.
- OFFSET (I 4): no edit is missed. One limit, by a probe in no log: when a
  call in its first argument reads a cell computed later in the same run, the
  formula is refused as `cell_refused` and reported. It is not silent.

## The readers of what the fix changes (ruling I 7)

`walk` has one caller, `build_capped`, called by `build`. The readers of `build`:

| Reader | What it does now |
|---|---|
| `recalc.rs` 461, `recalculate` | feeds, orders and marks stale by the new edges |
| `calc-survey` `compare/whole.rs` 640, `--whole` | the same order and stale rule; its output over the 39 is byte for byte the first dry run's |
| `calc-survey` `compare/values.rs` 579, `roots` | follows the new edges |
| `calc-survey` `harness.rs` 389, `readers`, and 1629, `under` | the same |

The last three are not run over the corpus by the driver; their unit tests
pass. They read the same graph, whose counts did not change.
`calc-survey`'s own `graph.rs` walks texts by itself and is not changed.

A formula of this form can now be stale where it was left alone: when a cell
its inner call names is itself refused, kept or stale in the run.

## The rest of the log

| | Line |
|---|---|
| emend-calc 408, calc-survey 149, ref-survey 31, on both targets | 881 to 1769 |
| core budget 420120, unchanged | 2426 |
| the 124 lines of ruling H 7 as expected; the rest is the base | 2599, 2601 |
| the corpus equals its manifest before and after; copies deleted | 2430, 2604, 2608 |

## A limit of the evidence

The corpus did not move, so it holds no formula whose edges the fix changes,
or none that shows in a count. The fix is proved by the tests alone.

STOP. I wait for planning's reading and the word.
