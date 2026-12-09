# 0055: Milestone 10 part 2, reference repair on insertion and deletion

Status: APPROVED by the maintainer 2026-12-09, decisions 1 to 4
each taken as A, the recommended option, answered in the planning
session. Sent to the implementing session the same day.

Context: `CLAUDE.md` ("What emend is" as amended 2026-12-08; "The
fidelity harness is the acceptance instrument"; "Corpus rules";
"32-bit and sizes"), `ROADMAP.md` ("Milestone 10"),
`specs/0054-reference-lexer.md` (the lexer, the survey's counts,
ruling F for the next close-out driver),
`specs/0018-rows-and-columns.md` ("The shift rule"),
`specs/0013-formulas.md` (the formula-change rule),
`specs/0048-the-two-refusals.md` ("The translator", "The
unshare"), `specs/0051-msrv.md` (ruling L, the rules for every
script), `specs/0001-bootstrap.md` ("Rules for every phase").

## Goal

With the repair switched on, an insertion or deletion of rows or
columns rewrites the references that point at the cells it moves,
the way a spreadsheet program does. A formula that pointed at a
cell before the edit points at the same cell after it.

With the switch off, or the feature `refs` off, every output byte
is what it is today.

## Facts planning checked (2026-12-09, HEAD 2af43ff)

- `insert_rows`, `delete_rows`, `insert_columns` and
  `delete_columns` (feature `rowcol`) record one shift for one
  worksheet part. The write moves cells, merges, `dimension`, the
  shared, array and data table `ref`s and four range lists, and
  copies formula text and defined names raw (`specs/0018`, "The
  shift rule").
- A shift that moves or changes a formula cell already sets
  `fullCalcOnLoad` in the workbook's `calcPr` (the formula-change
  rule).
- A shift that would move, grow or cut a table or pivot table is
  refused, and one that would grow, cut or remove a shared, array
  or data table `ref` is refused or unshares the group
  (`specs/0018`, `specs/0048`). This part keeps both.
- `emend::refs::spans` splits a formula into spans and reads each
  reference's form, components, `$` flags and qualifier. Over the
  39 corpus workbooks it read 264910 of 264910 formula texts with
  0 errors and rejoined each to its input.
- The survey's counts: 523545 references (522755 cell, 758 area,
  7 whole-column, 25 whole-row; 1088 with a `$`); 1060 sheet
  qualifiers, 0 sheet ranges, 6 workbook indexes; 4434 structured
  references; 63 shared masters with 541 members; 5 array
  formulas; 0 data table formulas; 0 calls of INDIRECT and 1 of
  OFFSET.
- `Package::write_to` consumes the package and returns
  `Result<(), Error>`.
- origin's `main` is 5eb9c80. Local and unpushed: 2af43ff.

## Design

### The switch

`Package::set_reference_repair(&mut self, on: bool)`, compiled
under `all(feature = "rowcol", feature = "refs")`, off for every
package until called. It applies to every shift the write
performs. The feature `refs` keeps no dependency of its own.

### The rule on one reference

The shift rule of `specs/0018` is applied to each reference that
names the shifted sheet. A cell reference is an index on each
axis. An area is an interval on each axis. A whole-column
reference is an interval on the column axis and untouched by a row
shift; a whole-row reference the same on the other axis.

- `$` changes nothing: an absolute reference follows its cell as a
  relative one does. Each component keeps its `$` as written.
- A reference the rule leaves unchanged is copied as written, byte
  for byte. A changed reference is written with upper-case column
  letters, its `$` flags and its qualifier as they were.
- Deletion: a reference wholly inside the deleted rows or columns
  becomes `#REF!`, after its qualifier when it has one. An area
  partly inside is cut to what survives (decision 2).
- Insertion: a cell reference moved past the grid becomes `#REF!`.
  An interval is clipped to the grid, as the shift rule clips.
- Each reference span is repaired alone. Operators between spans
  (`:`, a space, a comma) are text and stay.

### Which references name the shifted sheet

Sheet names compare as Excel compares them, without regard to
ASCII case, after a quoted name's doubled quotes are undone.

- In the shifted sheet: a reference with no qualifier, and one
  qualified with the sheet's own name.
- In every other sheet, and in every defined name: a reference
  qualified with the shifted sheet's name. A reference with no
  qualifier in a defined name is left as written.
- Left as written everywhere: a reference qualified with a
  workbook index (an external workbook), a sheet range (`A:C!`), a
  deleted-sheet qualifier, structured references, names, function
  names and text.

### Where references are read (decision 1)

- Cell formulas in every worksheet: plain, array, and shared
  masters. A data table formula's `r1` and `r2` are cell
  references and take the rule; one that becomes `#REF!` is
  refused ("an insertion or deletion removes a data table's input
  cell").
- Defined names in the workbook part, of either scope.
- `<cfRule><formula>` and `<dataValidation>`'s `<formula1>` and
  `<formula2>` in every worksheet.

Left as written and counted in the report: chart series ranges,
pivot cache sources, the `extLst` forms of conditional formats,
data validations and sparklines, and sheet-range references. A
later part takes charts.

### Shared formulas

A member's formula is its master's text moved by the member's
offset (`translated_formula`). After a shift the members of a
group may need different repairs: one member's reference crosses
the point of the edit and its neighbour's does not.

For each group the write computes every member's formula before
the shift, repairs each, and compares it with the repaired
master's text moved by the member's new offset. When every member
agrees the group stays shared with the repaired master. When one
differs the group is unshared: each member is written with its own
repaired formula, by the unshare of `specs/0048`.

### Parts touched and parts passed through

A part in which the repair changes nothing is passed through byte
for byte, as today. In a part it changes, every element and
attribute other than the changed formula texts is byte-identical
to what the write produces with the switch off. The fidelity
harness checks both.

### Unreadable formulas (decision 3)

When `spans` cannot read a formula the repair has to read, the
write fails and writes nothing: `Error::Package` "a formula could
not be read for reference repair", with the part's name and the
cell, or the defined name's index. The message carries no formula
text.

### Recalculation (decision 4)

When the repair changes any formula text, a defined name included,
the write sets `fullCalcOnLoad` by the formula-change rule. Cached
values are left as they are.

### The report

`Package::write_to` is unchanged. A second call,
`Package::write_to_reporting(self, out) -> Result<RepairReport,
Error>`, performs the same write and returns counts:
`formulas_changed`, `references_changed`, `references_removed`
(those that became `#REF!`), `groups_unshared`, and the count of
each kind left as written (chart parts with series ranges, pivot
caches, `extLst` rule blocks, sheet-range references). The struct
is `#[non_exhaustive]` and holds counts only.

### The lexer's public names

`Sheets::None` is renamed `Sheets::NoSheet`. The feature has not
been published, so nothing is deprecated.

## Acceptance

- Unit tests for the rule: each form (cell, area, whole column,
  whole row) against each case of the shift rule on each axis
  (before, at, after, inside, straddling, at the grid's edge),
  with and without `$`, with and without a qualifier, quoted and
  unquoted, and each kind that is left as written.
- Fixture tests for the write: a generated workbook per place a
  reference is read, a shared group that stays shared and one
  that is unshared, a cross-sheet reference, a defined name, the
  refusal for an unreadable formula, and the switch off giving
  today's bytes.
- The corpus round trip: for every worksheet of the 39 workbooks
  that the shift does not refuse, insert one row at row 2 with
  the repair on, write, then delete that row from the output with
  the repair on and write again. Every formula text, defined name
  and rule formula of the second output equals the input's. The
  same on the column axis at column B. The record gives counts
  per workbook id and nothing else.
- The LibreOffice comparison (P3): for a fixed sample of corpus
  sheets, the pinned LibreOffice image performs the same row
  insertion and the same row deletion by macro. The references of
  every formula in its output, read by the lexer, equal emend's.
  A difference is a finding to record and rule on.
- The fidelity harness: entries the edit did not touch are
  byte-identical; every output opens in LibreOffice headless.
- With `refs` off the format probe is 989480 and the budget
  456264. The cost of `refs` is measured again and recorded.
- The gate on both targets; `scripts/msrv.sh`; privacy 0 findings.

The Excel check of every output is part 5's and gates the 0.2.0
publish.

## Phases

| Phase | Work | State |
|-------|------|-------|
| P1 | the rule on one reference and on one formula, as a function with unit tests; the `Sheets` rename | DONE 2026-12-09 (doc a8318b1, code 7d017f3, record e2e7a5b, local) |
| P2 | the switch, the write (cells, shared groups, defined names, rule formulas), the refusal, the report call; fixture tests; the corpus round trip; the size record | DONE 2026-12-09 (code 01214de, fix fdf4bea, record b4d04f1, local) |
| P3 | the LibreOffice comparison over the sample; the README and crate documents for the switch | DONE 2026-12-09 (code dcbec14, ef3e0cf, febf7e5, 606e059; record 836cf91; local) |
| Close | the close-out push, carrying 2af43ff and this part's commits; the branch alone, no tag; the driver follows `specs/0054` ruling F | DONE and PUSHED 2026-12-09 (eb6d4c2; record 797163c local) |

Logs: `records/logs/m10p2-p1`, `-p2`, `-p3`, `-close`.

## Decisions (maintainer, 2026-12-09)

1. What the repair rewrites. **A (taken):** cell formulas in every
   sheet, defined names, conditional-format and data-validation
   formulas; chart series and pivot sources left and reported,
   charts in a later part. B: chart series as well. C: cell
   formulas and names only.
2. A reference to a deleted cell. **A (taken):** `#REF!`, and a
   partly deleted area is cut, as Excel does. B: refuse the
   deletion.
3. A formula the lexer cannot read. **A (taken):** refuse the
   write. B: leave it and report.
4. Cached values. **A (taken):** set `fullCalcOnLoad` when the
   repair changed a formula. B: document only. C: drop the caches
   of changed formulas.

## Out of scope

Chart series ranges, tables, drawing and comment anchors, sheet
views, print areas held outside defined names, `extLst` rule
blocks, references inside text that a function turns into a
reference (INDIRECT, OFFSET's arguments), sheet rename, move and
removal (part 3), and calculation (Milestone 11).

## Planning ruling A at P1 (2026-12-09)

Given by message before the logged run and written here after the
record commit. Planning read the repair module (289 lines), the
driver in full (475 lines, sha256 5ea7f2fe... at dry d1) and its
two launchers, checked its 30 tools with its own `command -v`,
and read dry d1: 106 as expected, 1 not, 0 findings.

1. Dry d1's one "no" was the driver's own empty fixture, refused
   by the fixture helper that now requires content. The driver
   writes that file with `: >` and checks it is 0 bytes, as the
   part 1 close-out driver does. Nothing else changes. One dry
   run d2 follows; if it ends all as expected with 0 findings,
   the logged run goes once without another stop.
2. The signature is accepted as proposed: `Shift`, `Repaired` and
   `repair`, each `pub(crate)`, with `changed` and `removed`
   counted apart.
3. Accepted as built: an area cut to one row or column keeps the
   area form; reversed corners keep their written places; an
   interval an insertion moves wholly past the grid becomes
   `#REF!` and one that grows past it is clipped.
4. A reference written in lower case is copied as written when
   unchanged and written in upper case when changed. P2's corpus
   round trip counts a difference that is only the case of a
   moved reference apart from other differences, and that count
   is no failure.
5. Sheet names compare without regard to ASCII case only. The
   documents say so in P3.
6. Open at P1 and ruled in B 1: a conditional format or data
   validation whose first cell is deleted while its range
   survives.
7. Open for part 5's Excel check: whether Excel shortens a
   full-height or full-width area on a deletion.

## Planning verification of P1's logged run (2026-12-09)

From git, the log and the records, not from the report.

- Doc commit a8318b1 (parent 2af43ff): three files. Code commit
  7d017f3: five files; `refs.rs` gains the rename and one module
  line; `repair.rs` and its tests are new; `package.rs`, the
  package directory, every manifest and `Cargo.lock` unchanged.
- The driver changed after d1 by the one fixture line of ruling
  A 1 (planning's own diff); its sha256 is c52fe527....
- Record commit e2e7a5b (parent 7d017f3): four files, each sha256
  as reported. The tree is clean.
- `gate.log` (5941 lines, sha256 e5d6bd34...): 107 lines end
  "as-expected", none ends "no"; "FINDING lines: 0"; no warning
  line. 34 `refs` tests and 579 crate tests with `refs` on each
  target; msrv 545, 1281, 545, 1281. The format probe is 989480
  and the budget 456264; the `refs` probe is 996220, since no
  caller outside the tests links the repair yet. Privacy: 2
  commits, 0 findings.
- The independent check answered yes, yes, partly. Its notes on
  the shift's unchecked preconditions and on two test gaps are
  taken up in ruling B 4 and 5.

P1 is DONE (doc a8318b1, code 7d017f3, record e2e7a5b, local).

## Planning ruling B before P2 (2026-12-09)

1. Rule formulas and their first cell. A conditional format's or
   data validation's formula is written for the top-left cell of
   the first range of its `sqref`. When the shift leaves that
   cell where the new `sqref`'s first range begins, the formula
   takes the rule as any formula of the sheet does. When it does
   not (the cell is deleted and the range survives, or the first
   range goes and a later one leads), the formula is first moved
   by `translated_formula` from the old first cell to the cell
   that will lead, in the coordinates before the shift, and then
   takes the rule. A rule whose `sqref` empties is dropped with
   its formula, as today. Part 5's Excel check decides whether
   this is what Excel writes.
2. With the repair on, a write takes one shift in the whole
   workbook. A second shift recorded for another sheet is refused
   when recorded: "reference repair takes one insertion or
   deletion per write". With the repair off nothing changes.
3. There is one copy of the shift arithmetic. P2 chooses which
   module holds it and removes the other, with the tests of both
   kept.
4. `Shift`'s preconditions (`at` from 1, `count` at least 1) are
   guaranteed by the caller, which already refuses other values,
   and stated with a `debug_assert!` in `repair`.
5. P2 adds the column-axis tests the check missed: qualifiers
   under a column insertion, and an area with mixed `$`.
6. The cost of the repair is measured by a probe that links a
   shift with the switch on, against the same probe without
   `refs`. No expected value is ruled; the format probe stays
   989480 and the budget 456264.
7. The corpus round trip is a mode of `tools/ref-survey`. It reads
   the corpus by id, holds each first output in memory as the
   second write's input, and prints ids, counts and booleans
   only: per workbook, sheets tried, sheets the shift refused,
   formula texts compared, texts equal, texts differing only in
   the case of a moved reference, other differences, groups
   unshared.

## Planning ruling C at P2, before code (2026-12-09)

The implementing session read the write and stopped before code:
a sheet with edits of its own goes through other passes, which
hold no repair, and the spec gave no rule for a formula or name
set in the same write as the shift.

1. With the repair on, a write takes the one shift and no other
   recorded edit of any part. The write refuses before anything
   is written: "reference repair takes one insertion or deletion
   and no other edit per write". This widens ruling B 2 and the
   rule that the shifted sheet takes nothing else in its write. A
   caller that wants more writes twice. Repair inside the other
   passes is left to a later part, if a need shows.
2. The refusal is made when the second edit or shift is recorded
   with the switch on, and at write time when the switch was
   turned on after them. The message is the same.
3. The shifted sheet's shared groups are decided in a first read
   of the entry, before the pass that writes it. Every other
   worksheet takes a repair-only pass with the same first read,
   and its entry is replaced only when a formula text changed.
   Defined names are repaired in the workbook part's rewrite.
4. The report's counts of what was left as written:
   - chart parts holding at least one `c:f` with a reference that
     names the shifted sheet; a `c:f` the lexer cannot read counts
     as naming it and refuses nothing;
   - pivot cache definitions whose `worksheetSource` names the
     shifted sheet;
   - `x14` conditional formatting and data validation elements in
     the `extLst` of the shifted sheet;
   - references qualified with a sheet range, in every formula
     the repair reads.
   The first two need parts the write does not otherwise read.
   `write_to_reporting` reads them; `write_to` does not, and its
   cost with the switch on is the repair's alone.

## Planning ruling D at P2, during code (2026-12-09)

1. The refusal for an unreadable formula carries no location.
   `Error::Package` holds a fixed string and no content, and
   `Error` is a public enum that a new variant would break and
   that the core's size would pay for. The design's "with the
   part's name and the cell" is withdrawn. Three fixed messages
   say what kind of text failed: "a cell formula could not be
   read for reference repair", "a defined name could not be read
   for reference repair", "a rule formula could not be read for
   reference repair". `Error` and the core do not change; the
   format probe stays 989480.
2. The reading of defined names and the workbook pass's handling
   of them are compiled under `any(metadata, all(rowcol, refs))`.
   The public accessor stays under `metadata`. The repair of
   names needs no third feature.
3. Ruling C 2 holds where a call can refuse: the four shift
   calls. An edit recorded through a call that returns nothing is
   refused at write time, with the same message.

## Planning ruling E at P2, before the dry run (2026-12-09)

1. The round trip is not reversible for a reference the insertion
   pushes off the grid: it becomes `#REF!` and the deletion cannot
   bring it back. One defined name in the corpus holds such a
   reference on the column axis. The tool counts a text whose
   input holds a reference the insertion removes under its own
   key, `edge_removed`, apart from other differences. The driver
   checks that other differences are exactly 0 on both axes and
   prints `edge_removed`.
2. Ruling D 2 is replaced. Widening the workbook's reading of
   defined names changed a refusal with the switch off, so the
   reading stays under `metadata`. With the repair on the write
   reads the names' texts in a reader of its own; the workbook
   pass's replacement of a name's text compiles under
   `all(rowcol, refs)`. Names are tested with `metadata` on and
   off.
3. `tools/ref-survey` enables `rowcol` beside `refs`.
4. Accepted as built, and named in P3's documents: macro sheets
   are not repaired; the repair-only pass over another worksheet
   refuses what the shift pass refuses of a sheet's row order; a
   data table's `r1` and `r2` count as references and not as
   formulas; a rule formula moved off the grid by ruling B 1 is
   refused with the shift's own message; a changed formula text
   is written with `&`, `<` and `>` escaped and nothing else.

## Planning ruling F at P2 (2026-12-09)

Given by message before the logged run and written here after the
record commit. Planning read the write's diff (`package.rs`, 338
lines), `package/repair.rs` in full (832 lines), the head of
`shift.rs`, and the driver in full (597 lines, sha256 add1d47d...
at dry d1), checked its 31 tools with its own `command -v`, and
read dry d1: 144 as expected, 7 not, 0 findings.

1. Five of d1's seven "no" lines were the driver's list of test
   names, one name short. Two were a real defect: a doc comment
   linked `Package::set_reference_repair`, which does not exist
   without `rowcol` and `refs`, so `cargo doc` failed with no
   feature and with `refs` alone. The gate's own doc step builds
   with every feature and did not see it.
2. The link becomes plain text in a fix commit on top of the
   code commit; nothing is amended. The driver gains the missing
   name, the fix commit in its chain, and loses the one
   `2>/dev/null` in its harness loop. One dry run d2 follows; if
   it ends all as expected with 0 findings, the logged run goes
   once without another stop.
3. The two commits rebuilt with `git commit-tree` to add a rule
   GN line (3f10205 to 5ee5485, fede693 to 01214de) were local,
   had the same trees, and are accepted as disclosed.
4. `edge_removed` counts any differing text whose input holds a
   reference at the last row or column of the axis. Accepted; the
   record names how many of them the insertion removed.
5. The repair's cost is recorded as measured: the `rowcol` probe
   with `refs` and the switch on, less the same probe without
   `refs`.

## Planning verification of P2's logged run (2026-12-09)

From git, the log and the records, not from the report.

- Four doc commits (fd2f083, ac2b41a, 44361f5, 5ee5485), the code
  commit 01214de (eleven files) and the fix commit fdf4bea (one
  doc comment line of `package.rs`).
- The driver changed after d1 by ruling F 2's three items and
  nothing else (planning's own diff); its sha256 is 1a323b8a....
- Record commit b4d04f1 (parent fdf4bea): six files. The tree is
  clean.
- `gate.log` (10172 lines, sha256 8370882a...): 156 lines end
  "as-expected", none ends "no"; "FINDING lines: 0". 705 tests
  with `refs` and `rowcol` and 1305 with every feature on each
  target. The format probe is 989480 and the budget 456264. The
  repair costs 37448 section bytes over `rowcol`. Privacy: 6
  commits, 0 findings.
- The round trip over 39 workbooks. Rows: 112 sheets tried, 68
  written, 44 refused; 267903 texts compared, 267903 equal.
  Columns: 112 tried, 69 written, 43 refused; 268208 compared,
  268207 equal, 1 under `edge_removed`. Other differences 0 and
  groups unshared 0 on both axes. Every refused sheet is refused
  with the repair off too. The two committed outputs hold 39 ids
  each and nothing but ids, keys and counts (planning checked
  every line's shape).
- The harness over the 137 first outputs: no entry outside the
  worksheets, the workbook part, the content types, the
  workbook's relationships and the calculation chain differs.
- The independent check answered partly, no double write found,
  partly, partly. Ruling G takes up what it left.

P2 is DONE (code 01214de, fix fdf4bea, record b4d04f1, local).

## Planning ruling G before P3 (2026-12-09)

From the independent check of P2. P3 does these before its
comparison.

1. `groups_unshared` also counts a group the shift itself
   unshares because its master's row or column is deleted.
2. Fixture tests are added for: `chart_parts` and `pivot_caches`
   each counting 1 and 0; a group the shift unshares, with the
   repair on; a shared member that carries its own text; another
   worksheet with no reference to the shifted sheet, whose entry
   is byte-identical to its input.
3. Chart parts and pivot cache definitions are found by the
   content types' `Override` elements alone. Accepted; the
   documents say so.
4. With the switch on and no shift recorded, a write takes any
   edits, as with the switch off. Confirmed.
5. A changed text is written with `&`, `<` and `>` escaped and a
   carriage return as `&#13;`; a member of an unshared group goes
   through the existing full escape. Ruling E 4's wording is
   corrected by this.
6. P3's driver closes three holes: each per-file harness output
   must hold at least one entry line; the comparison of sheets
   refused with and without the repair has a control and
   requires both values to be digits; the round trip's first
   outputs kept on disk are named in the driver's header.

## P3: the LibreOffice comparison

- The sample: for each corpus workbook, the first worksheet the
  round trip wrote on the row axis, and four generated
  workbooks: a rule whose first cell is deleted while its range
  survives (ruling B 1), a full-height and a full-width area
  under a deletion (ruling A 7), a cross-sheet reference with a
  quoted name, and a shared group that must be unshared.
- For each, two edits, each on the input: one row inserted at
  row 2; row 2 deleted. emend writes with the repair on. The
  pinned LibreOffice image performs the same edit by macro,
  headless, with no network, and saves.
- The comparison reads both outputs with `tools/ref-survey`: for
  every formula cell, defined name and rule formula present in
  both, the list of reference spans (qualifier's sheet name
  folded to upper case, reference text in upper case, `$` kept).
  It prints per id: texts compared, texts with equal lists, texts
  differing, texts present in one output only; and nothing else.
- Every emend output of the sample opens in LibreOffice headless
  without error.
- A difference is a finding. The phase does not fail on findings;
  it records their counts by kind (removed against kept, area
  shape, rule formula, other) and planning rules on each kind
  before the close-out.
- The documents: the README's "Out of scope by design" paragraph
  and the crate documentation describe the switch, what it
  repairs, what it leaves as written (rulings C 4, E 4, G 3), the
  one-edit rule (C 1), the three refusal messages (D 1), ASCII
  case folding of sheet names (A 5), and that Excel has not yet
  checked the outputs (part 5).

## Planning ruling H at P3, after dry d1 (2026-12-09)

Dry d1 ended all as expected. The comparison over 82 pairs (37
corpus members and 4 generated, two edits each): corpus insertion
263728 texts compared and all equal; corpus deletion 263698
compared, 2 differing, both rule formulas; 559 and 558 texts
present in one output only, not yet broken down.

1. An area, whole-column or whole-row reference that covers the
   whole axis of the shift (row 1 to 1048576, or column A to XFD)
   is left as written by an insertion and by a deletion. It means
   "all of it" and still does. LibreOffice keeps such a reference
   whole; emend cut it by the deleted count. The rule on one
   reference changes for this case alone, with unit tests on both
   axes.
2. The comparison treats an area covering every column of its
   rows as the whole-row form, and one covering every row of its
   columns as the whole-column form. LibreOffice writes the short
   form; the cells are the same.
3. The comparison reads a shared member through its master: the
   master's text with each relative component moved by the
   member's offset, computed in the tool from the lexer's spans.
   A member is then a text of its own on both sides.
4. Texts present in one output only are counted by place (cell
   formula, defined name, rule formula) and by side.
5. Ruling B 1 stands. Where a rule's first cell is deleted and
   its range survives, emend moves the formula to the new first
   cell and LibreOffice writes `#REF!`. Part 5's Excel check
   decides; the documents name the difference.
6. The macro lifts a sheet's protection when it has no password,
   on LibreOffice's side only, so the two protected corpus sheets
   can be compared. Accepted. The runner writes the output of its
   container removal into its log.
7. The comparison's extra counts per id, the listing of both
   reference lists for generated workbooks, and the keying of a
   rule by sheet, kind, `sqref` and slot are accepted.

## Planning ruling I at P3, after dry d2 (2026-12-09)

Dry d2 ended all as expected. Texts present in one output only,
on the corpus: 1 defined name on emend's side, 40 cell formulas
(39 on the deletion) and 518 rule formulas on LibreOffice's side.
Planning's guess that these were shared members was wrong; the
tool read members through their masters from the start.

1. The comparison compares two reference lists by text and by
   the removed flag. The lexer's form is left out, so a
   whole-axis area equals the short form LibreOffice writes
   (ruling H 2 as meant).
2. The comparison says why a text stands on one side only, by
   shape and without content:
   - a rule formula on LibreOffice's side: its slot is a second
     formula holding no reference and emend's side has the same
     rule's first formula; or no rule of that sheet and kind on
     emend's side has its `sqref`; or neither;
   - a cell formula on LibreOffice's side: the cell lies inside
     the range of an array formula in emend's output; or emend's
     output has the cell with no formula; or emend's output has
     no such cell;
   - a defined name on emend's side: LibreOffice's output holds
     fewer defined names than the input by that count; or not.
   The counts are printed per group and edit. They are findings
   for planning and fail nothing.
3. One dry run d3 follows, then a stop and a report. The logged
   run waits for planning's reading of these counts.

## Planning ruling J at P3, before the logged run (2026-12-09)

Given by message before the logged run and written here after the
record commit. Planning read the runner and the macro in full and
every driver line changed since the P2 driver (sha256 a753163f...
at dry d3), checked its tools with its own `command -v`, and read
dry d3: 241 as expected, 0 not, 0 findings.

1. The logged run goes once.
2. Every text present in one output only has a cause on
   LibreOffice's side: it writes a formula `0` into a data
   validation that has none (462 and 468 rule formulas, and 44
   second formulas); it writes a boolean cell as a formula (40
   and 39 cells, one workbook); it drops one defined name; and
   12 and 6 rule formulas stand under a `sqref` that emend's
   output does not hold, which a reading by shape put down to
   LibreOffice splitting or joining validation ranges. None is a
   reference emend repaired wrongly. The last group is named in
   the record as not classified further.
3. The two corpus rule formulas that differ on the deletion, and
   the two generated ones, are ruling B 1's case (ruling H 5).
4. The first commit of D (baacd4f), made while the gate's doc
   step failed and amended after the fix, was local and never
   reported as done. Accepted as disclosed.

## Planning verification of P3's logged run (2026-12-09)

From git, the log and the records, not from the report.

- Three doc commits (66c5a2e, 11868b3, 136c294) and four code
  commits: dcbec14 (rulings G 1 and G 2), ef3e0cf (the comparison
  and the documents), febf7e5 (ruling H), 606e059 (ruling I, one
  tool file).
- Record commit 836cf91 (parent 606e059): seven files. The tree
  is clean.
- `gate.log` (13523 lines, sha256 2b255db9...): the driver's
  sha256 is a753163f..., the one planning read; 194 lines end
  "as-expected", none ends "no"; "FINDING lines: 0". The budget
  is 456264; the repair costs 37576 over `rowcol`. Privacy: 7
  commits, 0 findings.
- The round trip's two outputs are byte for byte P2's.
- The comparison, 82 pairs, every emend output opened by
  LibreOffice (82 of 82). Corpus insertion: 263728 texts
  compared, all equal. Corpus deletion: 263698 compared, 2
  differing, both rule formulas, one in each of two workbooks.
  Generated: 19 of 19 equal on the insertion, 16 of 18 on the
  deletion, the two being ruling B 1's case.
- One side only, corpus: 1 defined name on emend's side; 40 and
  39 cells and 518 rule formulas on LibreOffice's.
- The committed comparison output holds ids, keys and counts,
  and reference lists for the generated workbooks alone
  (planning checked every line's shape).
- The independent check answered partly, yes, partly, partly. It
  found that the cause key `lo_rule_emend_rule_no_formula` fires
  whenever emend's output has a rule of the same sheet, kind and
  `sqref`, with or without a formula. Its counts (462 and 468)
  therefore show that emend holds the same rule element. They do
  not show that the element has no formula; ruling J 2's sentence
  on those texts rests on a development reading outside the log.
  Ruling K takes this up.

P3 is DONE (record 836cf91, local).

## Planning ruling K before the close-out (2026-12-09)

1. The cause key is corrected in the tool: it counts a
   LibreOffice rule formula only when emend's output has the same
   rule element and that element holds no formula in the same
   slot. A rule element that holds one counts under a new key,
   and "neither" becomes reachable. One test per key.
2. The README's wording is corrected in three places: a
   reference wholly inside deleted rows or columns becomes
   `#REF!` and an area partly inside is cut; the report counts
   sheet-range references and the `extLst` rules of the shifted
   sheet; sparklines in `extLst` are among what is left as
   written.
3. The independent check's file in the P3 record names one path
   under the home directory. A follow-up commit writes `<repo>`
   in its place and says so in the record's README. History is
   not rewritten.
4. The close-out's pre mode runs the comparison once more with
   the corrected key and prints the cause counts. It checks what
   P3's driver checked of the comparison, and that the count
   under the corrected key plus the new key equals 462 on the
   insertion and 468 on the deletion.
5. The close-out driver follows `specs/0054` ruling F: identities
   piped into the hash with no command substitution, the push's
   output written to a file the record holds, the range's count
   checked in post mode. Its description of the msrv check gives
   the counts it compares.

## Planning ruling L at the close-out (2026-12-09)

Given by message before the logged pre run and written here after
the record commit. Planning read every line of the close-out
driver that differs from part 1's, which it had read in full
(782 lines, sha256 368e9c62...), checked its tools with its own
`command -v`, and read dry1: 219 as expected, 2 not, 0 findings.

1. Dry1's two "no" lines were the driver's own: the identity
   control left out the newline git ends its output with, and the
   open check wrote its output to the path of the directory it
   then made. Both fixes are accepted. Every check of the
   repository passed, the open check apart, which did not run.
2. With the corrected key, the 462 and 468 rule formulas on
   LibreOffice's side stand where emend's output has the same
   rule element with no formula in that slot; none stands where
   emend's element holds one, and none falls to "neither". The
   log now backs ruling J 2's sentence.
3. One dry run dry2 follows; if it ends all as expected with 0
   findings, the logged pre run goes once without another stop.
4. Planning's word for the push of `main` alone (no tag, no
   force) at eb6d4c2, 22 commits, holds if the logged pre run
   ends all as expected, HEAD is still eb6d4c2 and the tree is
   clean. The push also needs the maintainer's authorisation
   typed in the implementing session.

## Planning ruling M at the close-out, after the push (2026-12-09)

The push was made and verified. The record commit 884c37e, local,
failed the privacy scan: the driver's identity control holds a
planted string of two addresses at example.invalid run together,
and the email pattern reads the join as an address at another
domain. The string is the driver's own fixture and holds nothing
private. The scan is right by its rule and is not changed.

1. 884c37e is replaced, never having been pushed. In the record's
   copies of the driver and of the two logs, the one line that
   holds the planted string has a marker written between its two
   addresses, so that each reads as an address at
   example.invalid. No other byte changes. The record's README
   gives each file's sha256 before and after and says why. The
   unaltered files stay in the phase directory.
2. From now on a record's files pass the hygiene and privacy
   checks before the record commit is made, and a driver's
   fixtures are written so that the scan passes them.
3. Ruling K 1 said "no formula in the same slot". The tool counts
   the corrected key when emend's rule element holds no formula
   at all, and an element with a formula in another slot only
   falls to "neither". Accepted as built; both read 0.

## Planning verification of the close-out (2026-12-09)

From git, the remote, the logs and the records, not from the
report.

- The doc commit 23d21b2, ruling K 1's commit fcdf3b2 (one tool
  file) and ruling K 2 and K 3's commit eb6d4c2.
- The logged pre run (4671 lines; as run, sha256 75b1c69b...):
  the driver's sha256 is 368e9c62..., the one planning read; 221
  lines end "as-expected", none ends "no"; "FINDING lines: 0".
  The range is the 22 commits; 0 of 22 identities differ from
  5eb9c80's, hashed with their separators; privacy 22 commits, 0
  findings; the budget is 456264; LibreOffice opened 82 of 82;
  corpus insertion 0 texts differing, deletion 2; the two keys
  sum to 462 and 468.
- The maintainer typed the authorisation in the implementing
  session. One push of `main`, no tag, no force; its output is in
  the record. Planning's own `git ls-remote` reads `main` at
  eb6d4c2 and the three tags.
- The post run: 61 lines end "as-expected", none ends "no"; the
  range's count is checked at 22; the ci run 48422279447 and the
  msrv run 48422279458 concluded success; privacy 22 commits, 0
  findings.
- The record commit 797163c (parent eb6d4c2), local, replaces
  884c37e by ruling M: six files; the driver copy and the two
  logs each differ from the files as run by one line (planning's
  own diff against the kept originals). Planning's own privacy
  scan over eb6d4c2..797163c: 1 commit, 0 findings.
- The scan had flagged all three files; the first report showed
  two because its output was cut by `tail`.

Part 2 is DONE and PUSHED (eb6d4c2). The record 797163c and
these sections go with the next push.
