# 0056: Milestone 10 part 3, reference repair on sheet rename and removal

Status: APPROVED by the maintainer 2026-12-09, decisions 1 to 3
each taken as A, the recommended option, answered in the planning
session. Sent to the implementing session the same day.

Context: `CLAUDE.md`, `ROADMAP.md` ("Milestone 10"),
`specs/0055-reference-repair-rows-columns.md` (the switch, the
passes, the report, the one-edit rule, the LibreOffice route, and
every ruling on drivers and records), `specs/0054-reference-lexer.md`
(the lexer; ruling F), `specs/0016-new-workbook-and-sheets.md`
("Renaming and moving"), `specs/0048-the-two-refusals.md` ("The
pivot cache source"), `specs/0051-msrv.md` (ruling L).

## Goal

With the repair switched on, renaming a sheet rewrites every place
that names it, and removing a sheet turns the references to it
into `#REF!`, as a spreadsheet program does. With the switch off,
or the feature `refs` off, every output byte is what it is today.

## Facts planning checked (2026-12-09, HEAD 797163c)

- `rename_sheet`, `move_sheet` and `remove_sheet` are core calls.
  A rename touches the workbook part alone: "Formulas, defined
  names and anything else that names the sheet in text are not
  touched."
- `remove_sheet` refuses a sheet a pivot cache sources and, with
  `metadata`, one a cache's defined name is qualified with
  (`specs/0048`). This part keeps both refusals.
- A defined name's sheet scope is an index that already follows
  its sheet through a rename, a move and a removal.
- Part 2 gave the switch `Package::set_reference_repair`, the
  repair-only pass over a worksheet, the defined names' reader and
  replacement, the report, and the reading of chart parts and
  pivot cache definitions for counting.
- The corpus holds 1060 sheet qualifiers, 499 of them quoted, 0
  sheet ranges and 6 workbook indexes (`specs/0054`).
- origin's `main` is eb6d4c2. Local and unpushed: 797163c.

## Design

### What a move does

A reference names a sheet by its name, so a move changes none.
With the switch on a move is an edit like any other and no repair
runs for it.

### The one-edit rule (decision 3)

With the switch on, a write that holds a row or column shift, a
sheet rename or a sheet removal holds that one edit and no other.
The refusal is part 2's, with its message widened: "reference
repair takes one insertion, deletion, rename or removal and no
other edit per write". It is raised where part 2 raises it: at the
call when the call can refuse, otherwise at the write.

### The rule on a rename (decision 1)

A qualifier names the renamed sheet when it names one sheet, of no
other workbook, whose name equals the old name without regard to
ASCII case once a quoted name's doubled quotes are undone. Such a
qualifier is rewritten to the new name. The reference after it is
copied as written.

The new name is written bare when the lexer reads `<name>!A1` as
one reference whose unquoted qualifier is the whole name.
Otherwise it is written between apostrophes with each apostrophe
in it doubled.

Left as written: a reference with no qualifier, a qualifier that
is a sheet range, a workbook index or a deleted sheet, and all
text.

A rename changes no value, so it does not set `fullCalcOnLoad`.

### Where a rename is applied

- Cell formulas of every worksheet (plain, array, shared masters,
  members that carry their own text) and rule formulas, through
  the repair-only pass. A shared group stays shared: its members
  follow the master's text.
- Defined names of either scope.
- `<hyperlink location>` in every worksheet, read as a reference
  by the lexer; a location the lexer reads as a name or cannot
  read is left as written.
- `c:f` in every chart part, found by the content types'
  `Override` elements.
- `worksheetSource sheet` in every pivot cache definition whose
  source has no `r:id`.

A part the rename changes nothing in is passed through byte for
byte.

### The rule on a removal (decision 2)

A qualifier that names the removed sheet is rewritten to `#REF`,
so the text reads `#REF!A1`, which the lexer reads back as a
deleted-sheet qualifier. It is applied to cell formulas, rule
formulas and defined names of what remains. A changed text sets
`fullCalcOnLoad` by the formula-change rule.

Left as written and counted in the report: chart parts with a
`c:f` naming the removed sheet, hyperlink locations naming it,
and references qualified with a sheet range.

### Unreadable formulas

As part 2: the write refuses with one of the three fixed
messages. A `c:f` or a hyperlink location the lexer cannot read
refuses nothing and is left as written.

### The report

`RepairReport` gains counts: `qualifiers_renamed`,
`qualifiers_removed`, `chart_formulas_changed`,
`pivot_sources_changed`, `hyperlinks_changed`, and
`hyperlinks_left`. The existing counts keep their meaning.
`write_to` reads chart parts and pivot cache definitions when a
rename is recorded with the switch on, since it must rewrite
them.

## Acceptance

- Unit tests for both rules on one formula: bare to bare, bare to
  quoted, quoted to bare, a name with an apostrophe, ASCII case,
  a name that reads as a cell reference or starts with a digit,
  each kind left as written, a formula naming the sheet twice.
- Fixture tests for the write: each place a rename is applied; a
  shared group; the removal in each place; the one-edit refusal
  for each pair of the three edits; the switch off giving today's
  bytes; a move with the switch on changing no formula.
- The corpus rename round trip: for every sheet of the 39
  workbooks, rename it to a fixed fictional name that needs
  quotes, write, rename it back in the output, write again. Every
  cell formula, defined name, rule formula, hyperlink location,
  `c:f` and pivot source of the second output equals the input's.
  A text that differs only in whether the sheet's own name is
  quoted is counted apart and is no failure. Counts per workbook
  id and nothing else.
- The corpus removal run: for every sheet `remove_sheet` accepts,
  remove it with the repair on. In the output no qualifier names
  the removed sheet, every formula the lexer read in the input it
  reads in the output, and the output opens in LibreOffice
  headless.
- The LibreOffice comparison, on part 2's route and sample plus a
  generated workbook with a chart and a hyperlink: LibreOffice
  renames the same sheet by macro, and removes it; the reference
  lists with their qualifiers are compared as in part 2. A
  difference is a finding for planning's ruling.
- The fidelity harness: entries the edit did not touch are
  byte-identical.
- With `refs` off the format probe is 989480 and the budget
  456264. The repair's cost is measured again and recorded.
- The gate on both targets; `cargo doc` in each feature set;
  `scripts/msrv.sh`; privacy 0 findings, the record's files
  scanned before the record commit.

## Phases

| Phase | Work | State |
|-------|------|-------|
| P1 | the two rules on one formula, as functions with unit tests | not started |
| P2 | the write for a rename and a removal; the one-edit rule widened; the report's counts; fixture tests; the two corpus runs; the size record | not started |
| P3 | the LibreOffice comparison for both edits; the README and crate documents | not started |
| Close | the close-out push, carrying 797163c and this part's commits; the branch alone, no tag | not started |

Logs: `records/logs/m10p3-p1`, `-p2`, `-p3`, `-close`.

## Decisions (maintainer, 2026-12-09)

1. What a rename rewrites. **A (taken):** cell formulas, defined
   names, rule formulas, chart series ranges and pivot cache
   sources. B: the first three alone.
2. References to a removed sheet. **A (taken):** `#REF!`, as
   Excel writes. B: refuse the removal when anything names the
   sheet.
3. The one-edit rule. **A (taken):** one shift, rename or removal
   per write with the switch on. B: several sheet operations in
   one write.

Hyperlink locations are planning's addition under decision 1 A's
"everything that names it".

## Out of scope

Sheet-range references, `extLst` rule blocks, chartex parts,
tables' and pivot tables' own parts, sheet copy, and calculation
(Milestone 11).
