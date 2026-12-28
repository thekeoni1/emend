# specs/0074 P2: stop report after the dry run

2026-12-27, the implementing session. The ONE dry run of ruling H 9 passed:
243 checks and controls as expected, 0 not, 0 FINDING, exit 0. One finding
of mine outside the run needs a ruling (below). Nothing is pushed; origin
main is dd3c9f7, local is 16 ahead, the tree clean.

Log `<phase>/dry1/run.log`, 2054 lines, sha256
6e4eeb87aae589b5ee75be04a7ce4643861b694d8cdbb911102bbe38aff0ebbf. It ran at
2739c43 from 21:43:56Z to 21:56:03Z. Driver `<phase>/scripts/m14p1-p2-run.sh`,
sha256 388bb9a3860d6dcd545604cb2e09df3dcdd886d9cf68f308d105ebb6f4c3d587.

## Commits

- 49cbe83: ruling H, specs/0074 at planning's hash.
- 2739c43: P2's code, 23 files, all under `crates/emend-calc/src`.

## What the log shows

| | Line |
|---|---|
| gate steps 1 to 8, and step 9 | 402 to 412, 421 |
| emend-calc 399, calc-survey 149, ref-survey 31, on both targets | 847 to 1717 |
| core budget 420120, unchanged | 1865 |
| MATCH's file loses one line, of its module comment | 396 |
| the test of an unsorted line fails with the sorted check disabled | 1799 |
| the 124 lines of ruling H 7, each 0 or unproven; the rest is the base | 2039, 2041 |
| the corpus equals its manifest before and after; copies deleted | 1870, 2043, 2047 |

emend-calc had 359 tests; 40 are new. The `--whole` run never calls
`recalculate` (ruling F 4); that path is proved by the tests alone.

## FINDING: an edit missed inside ROW, COLUMN, ROWS and COLUMNS

`graph.rs` gives no edge for anything inside the arguments of these four,
since a reference there is not read. But a call there reads its own
arguments. So with `ROW(INDEX(D1:D4,A1))`, an edit of A1 does not feed the
cell: it keeps its cached value, is not reported as kept, and the workbook is
not marked for recalculation. That is a silent wrong value.

- It is in the pushed code: dd3c9f7 gives the same with INDEX, IF and CHOOSE
  inside ROW, INDEX inside COLUMN, and IF inside ROWS and COLUMNS.
- P2 adds functions it can happen with. At 2739c43 I saw it with XLOOKUP, IFS,
  SWITCH and IFNA inside ROW.
- A formula that also reads the edited cell elsewhere is computed rightly, as
  is one with the range operator or OFFSET, which every edit feeds.
- Seen by a probe on a fictional workbook, in no log. No test covers it.

I changed nothing: ruling H does not cover it and the note says `graph.rs`
does not change.

ASK: may I fix it in `graph.rs`, in a commit of its own? Proposal: in these
arguments a written reference, name or table still gives no edge, but a call
is walked as anywhere else. It adds edges, so it can add cells to a cycle or
make a cell stale; the graph's counts over the corpus may change, and the
driver would show that. The fix would need a new dry run.

## How ruling H 3 was met

The definition was coded as written. The order across kinds is the comparison
operators', and MATCH's search, unchanged, finds its place on such a line:
tests hold a line of numbers, texts and booleans ascending under 2 and the
same descending under -2, each value sought and each neighbour.

## The readers of what changed (ruling D 6)

| Changed | Readers | What each does now |
|---|---|---|
| `FUNCTIONS`, `find` | `eval.rs` 1314 (`call`); 1464, 1473 (`reference_or_literal`) | `call` computes the 14. The other two still admit INDEX, OFFSET and INDIRECT alone |
| | `graph.rs` 483 (`function_name`), 642 | the 14 are plain functions: every argument gives edges |
| | `functions.rs` 671 (`known`) | the same answer for all 31 |
| | `calc-survey` `main.rs` 1204, `compare/whole.rs` 269, 293 | eight more lines a function; a cell calling one of the 14 is evaluated |
| `NEWER` | `call`, `known` | 17 names |
| `known` | `recalc.rs` 749 (`classify`) | unchanged |
| `fits` | `eval.rs` 1324 | IFS even; MAXIFS and MINIFS odd |
| `Task::IfError` | `call`, `evaluate_item` | IFERROR as before; IFNA for `#N/A` alone |
| `functions::and` | `functions.rs` 726 to 728 | AND and OR as before; XOR |
| `criteria::apply` | `functions.rs` 772 | the older six as before; MAXIFS, MINIFS |
| `information::apply`, `text::apply`, `lookup::apply` | `functions.rs` 740, 833, 787 | the older functions as before; ISFORMULA; NUMBERVALUE, UNICHAR, UNICODE; XLOOKUP, XMATCH |
| `Cells::holds_formula` | `information.rs` 146, alone | given by `recalc::Evaluated`, `recalc::book::Caller`, `SkipSubtotals`; `graph::At` and `calc-survey`'s two callers take the default |
| `Class::ALL` | `calc-survey` `compare.rs` 195, `compare/whole.rs` 254, `proof.rs` 33 | 24 keys |

The note said `calc-survey` has three implementers of `Cells`; there are two.

## What the note did not say

- A sheet with an array formula or a data table whose range cannot be read:
  ISFORMULA of a cell there with no formula of its own is not known, and
  refused as `cell_refused`.
- A written array (`{1,2}`) is refused as `array` in the 14 as everywhere in
  the crate, so Microsoft's examples that use one are not computed.
- XMATCH(3,3) is 1: one value is taken as a line of one, as MATCH's is.

## LibreOffice, beside the acceptance

I ran the note's 288 cases through 2739c43 (`<phase>/note-probe/ours-read.txt`,
in no log). 200 agree and 88 differ or are refused. I read the 88 against the
note: they follow from its rules, from ruling H, or from the points above.
P4 should expect these beyond the note's section 6: ISBLANK(IFNA(J1,1)),
SWITCH(0.3,0.1+0.2,5,6), XOR("a",1/0), a line feed in NUMBERVALUE, the empty
text sought by XLOOKUP and XMATCH, XLOOKUP(9,K1:K5,D1:D5,,-1) over a line of
mixed kinds, and ISFORMULA of an area that gives no cell.

## Other

- The driver was tried first on fictional files with the two gate lanes
  stubbed. That found one fault, a wrong record name in the chain, fixed
  before the dry run.
- `/tmp` filled up during the unit tests. I deleted four cargo target
  directories of my own in the scratchpad and built under `<phase>` instead.
- Ruling G 2's test and the corrected comment are in 2739c43.

STOP. I wait for planning's reading, a ruling on the finding, and the word.
