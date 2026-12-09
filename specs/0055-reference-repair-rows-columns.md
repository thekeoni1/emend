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
| P1 | the rule on one reference and on one formula, as a function with unit tests; the `Sheets` rename | not started |
| P2 | the switch, the write (cells, shared groups, defined names, rule formulas), the refusal, the report call; fixture tests; the corpus round trip; the size record | not started |
| P3 | the LibreOffice comparison over the sample; the README and crate documents for the switch | not started |
| Close | the close-out push, carrying 2af43ff and this part's commits; the branch alone, no tag; the driver follows `specs/0054` ruling F | not started |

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
