# specs/0074 P2: fourteen newer functions computed, and a fault of the graph fixed

The record of phase 2 of `specs/0074-calc-newer-functions.md`, under
planning's rulings G to J (in the spec at bbb5a8b, 49cbe83, f99d61b and
cb47d29). `IFS`, `IFNA`, `XOR`, `SWITCH`, `CONCAT`, `TEXTJOIN`,
`NUMBERVALUE`, `UNICHAR`, `UNICODE`, `MAXIFS`, `MINIFS`, `XLOOKUP`, `XMATCH`
and `ISFORMULA` are computed under their stored names. No value has been
compared with Excel's; the reference run is P4 and the Excel check part 4.

`<phase>` is `<home>/.cache/emend-build/m14p1-p2`.

## Commits (local; origin main dd3c9f7)

- 49cbe83: ruling H, the word to code.
- 2739c43: the code of the fourteen, 23 files of `crates/emend-calc/src`.
- f99d61b: ruling I, on the fault of the graph.
- 78d14a9: the fix, `graph.rs` and two test files.
- cb47d29: ruling J, the word for the logged run.

## Files

| File | What | sha256 |
|---|---|---|
| run.log | the logged run, at cb47d29, code 78d14a9 | 80f9762479828fdaf5b75cb15ad4aac0f31c51606ae55f2f103918aa2f573fa8 |
| m14p1-p2-run.sh | its driver | a6e9acc55aa8b9b464cc60b387072dff503ce0385a150b4730131428d3920fa7 |
| dry1-run.log | the dry run before the fix, at 2739c43; it prints its driver | 6e4eeb87aae589b5ee75be04a7ce4643861b694d8cdbb911102bbe38aff0ebbf |
| dry2-run.log | the dry run with the fix, at 78d14a9; it prints its driver | 163f1edb41fd1f3339e3143ac73b0a5346e2bd9a7a9cf2ec871ed26c8ec2741a |
| stop-report.md | the stop report of the first dry run | e14e1a7cdb3f91e54324838c633a9417339050e4ddd097fafab35f6a18aa894c |
| stop-report-2.md | the stop report of the second | 611e555e9a25a99b29f2e04b2c1843e5f12ff700cd9b1c9f9dc335c5aa5502f5 |
| design-note.md | P2's design note, as ruling H read it; ruling H changes it | 435a786a0f87b60a6ed6083589a81855c6054130072200f6c6e17f0f45794de6 |
| independent-check.md | the independent check, verbatim | (in the commit message) |

The word for the logged run came as a message, handed to the check as a file,
sha256 e8232c6ca852b8a6c94257b471571addbdc9b5afc0ce6ea8d8bd6e9c2b12c879. It is
not in the record; ruling J 3 holds the word. The note's saved pages and
probe workbooks are not committed (ruling J 4).

## The runs

| Run | At | Started, ended | As expected, not, FINDING, exit |
|---|---|---|---|
| dry run 1 | 2739c43 | 2026-12-27 21:43:56Z, 21:56:03Z | 243, 0, 0, 0 |
| dry run 2 | 78d14a9 | 2026-12-27 22:03:15Z, 22:14:33Z | 280, 0, 0, 0 |
| logged run | cb47d29 | 2026-12-28 02:28:08Z, 02:39:47Z | 284, 0, 0, 0 |

The logged run's driver is dry run 2's with ruling J's commit in the chain and
its spec's sha256, two lines. A trial of it with the four lanes left out ran
before; that trial is not in the record.

## The logged run (run.log)

- The chain from dd3c9f7: nineteen commits, each with exactly its files, the
  documents at planning's hashes (302 to 360, 362 to 374). Only the
  spec differs between 78d14a9 and cb47d29 (361). Origin's main is dd3c9f7 (301).
- The gate: nine PASS (433 to 440 and 452). `emend-calc` depends on emend
  alone (447). Its one mention of `unsafe` forbids it (430).
- Tests, on each of the two targets: emend-calc 408, calc-survey 149,
  ref-survey 31 (889, 1050, 1093, 1573, 1734, 1777). emend-calc had 359 after
  P1; the forty of 2739c43 and the nine of 78d14a9 ran on both by name (1095
  to 1143, 1779 to 1827).
- `MATCH`'s file loses one line, of its module comment (427).
- With the check for a sorted line disabled, its test fails (1868).
- With 2739c43's `graph.rs`, eight of the fix's nine tests fail and nothing
  else does (2358 to 2366). The ninth, `OFFSET`'s, passes there too (2367).
  These two controls ran on the host target alone.
- The core's budget: 953336 - 533216 = 420120, unchanged (2433).
- The counts over copies of the 39 workbooks: the `--whole` output, less 124
  lines of the fourteen and of two classes, each 0 or `unproven` (2609), is
  Milestone 12's last logged output byte for byte (2611).
- The corpus equals its manifest before and after (2438, 2614), and the
  copies are deleted (2618).

## What the counts over the 39 do not show

`--whole` runs the evaluator and the graph and never calls `recalculate`
(ruling F 4). The lines of the fourteen are 0 or `unproven`, so the
corpus holds no call of one that this mode reads, and the counts say nothing about them. No count
moved with the fix either, so the corpus does not show the fix. Both are
proved by tests alone.

What tests of `recalculate` prove, in `recalc/tests.rs`:

- One formula of each of the fourteen, in its stored form, is computed and
  written; the same formula with the bare name is kept as `other_function`.
- In a branch that `IFS`, `IFNA` or `SWITCH` does not take, a newer name in
  its stored form does not stop the formula from being written; `_xlfn.SUM`
  or a bare newer name there keeps it, and the recalculation is asked for.
- A formula that reads a defined name whose text is `_xlfn.SUM(1)` is refused
  as `function` where it reaches the call and written where it does not
  (ruling G 2).
- `ISFORMULA` follows the edits: a formula made a value, a value made a
  formula. It reads its own cell, a cell an array formula fills, a kept
  formula that no edit feeds, and cells of another sheet, which no test edits.
  A sheet that is not there, or an array formula whose range cannot be read,
  gives `cell_refused` or a stale cell.
- `XLOOKUP` reads a cell computed in the same run, and two joined by the range
  operator are fed by an edit between them.
- `UNICHAR(5)` is reported as unwritable, as `CHAR(5)` is.
- The fix, below.

`ISFORMULA` of a kept formula that an edit feeds is stale, though its value
could be known: the note's section 3 states this limit, the independent check
ran it, and no test holds it.

The other rules of the fourteen are held by tests of the evaluator, but for
these, which the independent check found to have no test:

- that `XLOOKUP`'s second and third arguments and `XMATCH`'s second refuse an
  expression over an area as `array_argument`. The check removed those places
  from `eval.rs` and every test still passed;
- `SWITCH` comparing numbers as doubles, `SWITCH(0.3,0.1+0.2,5,6)`;
- `XMATCH(3,3)`, one value taken as a line of one;
- `XLOOKUP` with its areas on another sheet.

The check ran `XMATCH(20,A1:A5+0)`, refused as `array_argument`, and the two
formulas in the middle, which give 6 and 1 as the note and stop-report.md say.
The fourth was not run.

## The fault of the graph and its fix

`graph.rs` gave no edge for anything inside the argument of `ROW`, `COLUMN`,
`ROWS` and `COLUMNS`. With `ROW(INDEX(D1:D4,A1))`, an edit of A1 did not feed
the cell: it kept its cached value, was not reported, and the workbook did not
ask for a recalculation. The fault is in 0.3.0 and 0.4.0 as published (ruling
I). It was found by a probe outside the runs, and dry run 1 could not see it.
That the workbook did not ask is that probe's reading, in no log; the control
in run.log shows the tests fail without the fix, not the flag.

78d14a9 gives no edge there for a reference or a table reference alone, in
parentheses or as a name's whole text too. A call and an operator's operands
are walked. Tests of `recalculate` hold, for each of the four functions, an
edit read by a call inside it; the same through a name, for `ROW` alone; and a
cell that reads itself through `ROW` or `ROWS` beside such a call. The graph's
own test holds names in all four.

Two consequences, accepted by ruling J 1:

- The two corners of a range written with the range operator, as in
  `ROWS(Sheet1!A1:Sheet1!B2)`, give edges inside those arguments. No test
  holds this.
- `ROWS` and `COLUMNS` over `IF`, refused as `array_argument`, are now
  reported and the recalculation asked for, where the edit was missed before.

One consequence that no ruling states, found by the independent check and open
for planning: the fix can make a formula stale that was computed rightly
before. The new edges cover the whole area `INDEX` is given and a range's
corners, whose values are not read. With F2 a kept formula and A1 edited to 4,
`ROW(INDEX(F1:F4,2))+A1` was written as 6 with 2739c43's `graph.rs` and is
stale with 78d14a9's; `ROWS(Sheet1!F2:Sheet1!F4)+A1` goes from 7 to stale.
Both are the check's runs, in no log. The cell is reported, not silent.
stop-report-2.md said only that such a formula can be stale "where it was left
alone", which is too narrow.

One limit, for part 4's documents (ruling J 2): a call in `OFFSET`'s first
argument that reads a cell computed later in the same run makes the formula
refused as `cell_refused`, and reported. It was seen by a probe, in no log.

How the fault is stated to users of 0.4.0 is ruling J 5; no document was
changed in this phase but the spec and, at bbb5a8b, ROADMAP.

## Notes

- The independent check was given a draft of this file. Its corrections are
  made above; the code and the tests are as they were for the logged run.
- The classes are 24 until P3, when `not_yet_computed` leaves (ruling H 2).
  Seventeen of the 31 names are still refused under it.
- The choices the note marks [C], with ruling H's changes, are choices: each
  gets a tagged case in P4 and goes to part 4's Excel check.
- The driver does not run LibreOffice and does not measure `emend-calc`'s
  size; both are P4's. stop-report.md tells of a comparison with LibreOffice
  that is in no log.
