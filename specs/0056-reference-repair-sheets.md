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
| P1 | the two rules on one formula, as functions with unit tests | DONE 2026-12-09 (code 127f321, record 093b745 local) |
| P2 | the write for a rename and a removal; the one-edit rule widened; the report's counts; fixture tests; the two corpus runs; the size record | DONE 2026-12-09 (code 63a5d3d, record ab05c0c local) |
| P3 | the LibreOffice comparison for both edits; the README and crate documents | DONE 2026-12-09 (code 2e1090a, record 6994fb0 local) |
| Close | the close-out push, carrying 797163c and this part's commits; the branch alone, no tag | DONE and PUSHED 2026-12-10 (6062613; ci 48551685886, msrv 48551686201; record 65fe9fd local) |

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

## Planning ruling A at P1's first stop (2026-12-09)

Planning read the code commit 2004cec and the dry log's counts
(118 as expected, 0 not, 0 findings). The functions and their
signatures are accepted. The implementer raised seven cases.

1. The quoting rule is narrowed. A name that reads as a cell
   reference, written bare, makes a formula a spreadsheet program
   reads another way, and a quoted name is always read as a name.
   The new name is written bare only when all of these hold, and
   is quoted otherwise:
   - the lexer's test of "The rule on a rename" passes;
   - every character is `_` or alphanumeric by Rust's
     `char::is_alphanumeric`, and the first is not numeric;
   - it is not one to three ASCII letters followed only by ASCII
     digits (`A1`, `XFD1`, `ZZZ99999999`), whatever the grid;
   - without regard to ASCII case it is not `R`, `C` or `RC`, nor
     `R` or `C` followed only by digits, nor `R`, digits, `C` and
     digits or nothing (`R1C1`, `R1C`), nor `RC` and digits;
   - without regard to ASCII case it is not `TRUE` or `FALSE`.
   So a name with `.`, `?`, `\`, a space, a symbol or an emoji is
   quoted, and a name of letters past ASCII is bare. This answers
   cases 1, 2 and 3. Where Excel differs it is in quoting more or
   less than this, never in meaning; part 5 compares.
2. Case 4. A qualifier is rewritten on every kind of span, as
   built. A test is added: every text either rule changes is read
   by the lexer, the qualified name and the qualified error
   literal included. If the lexer cannot read one of them, the
   implementer stops and reports it. What Excel writes for a
   qualified name on a removal goes to part 5.
3. Case 5 stands as the spec has it: ASCII case alone. It joins
   the limits the README states at P3.
4. Case 6: a workbook index of 0 is another workbook to the rule
   and is left as written. Accepted.
5. Case 7: a qualifier whose bytes the rule would not change is
   not counted. Accepted; the report's count is of qualifiers
   whose bytes changed, and the documents say so.
6. For P2 the implementer's proposal is taken: a sibling that also
   counts sheet-range references naming the sheet, as part 2's
   counting function does.

## Planning ruling B at P1's second stop (2026-12-09)

Planning read the fix commit 0597d12, the driver in full (538
lines, sha256 9c44621e...) and the second dry log's counts (125
as expected, 0 not, 0 findings).

1. Ruling A 1's third condition meant at least one digit: one to
   three ASCII letters followed by one or more ASCII digits and
   nothing else. A name of letters alone, such as `Tax`, is no
   reference and is written bare, unless another condition
   quotes it (`R`, `C`, `RC`). Planning's wording left this open;
   the implementer took the reading that quotes more, as ruling A
   allowed, and asked.
2. A letter and digits, such as `Q1` or `x2024`, reads as a cell
   and stays quoted.
3. The R1C1 reading as built is accepted, and so is the lexer
   read-back test: all 70 changed texts are read.

## Planning ruling C, the word for P1's logged run (2026-12-09)

Given by message while the third dry run was going and written
here after the record commit. Planning read the fix commit
127f321 (one condition and its table rows) and the driver's diff
against the version it had read in full (sha256 09bd6fd6...; the
chain grows by two commits, the counts follow).

1. If the third dry run ends all as expected with 0 findings, the
   logged run goes once with the driver unchanged, then the
   record: README, the driver, the log, the size record, one
   independent check, the record's files scanned before the
   record commit.
2. No push. P1's commits go with part 3's close-out.

## Planning verification of P1 (2026-12-09)

From git, the log and the record, not from the report.

- Six commits on 797163c: the doc commit 025f396, the code
  2004cec, ruling A's doc eef5f96 and fix 0597d12, ruling B's doc
  a75cfe1 and fix 127f321. The code commits touch the rule's file
  and its tests alone; planning read each diff of the rule.
- The logged run (6706 lines, sha256 f481d477...): the driver's
  sha256 is 09bd6fd6..., the one planning read; 132 lines end
  "as-expected", none ends "no"; "FINDING lines: 0". The gate's
  nine steps pass; 49 refs tests on each target, P1's 14 among
  them; 596 with the feature on; the budget is 456264; privacy 6
  commits, 0 findings; the tree clean at the start and the end.
- The record commit 093b745 (parent 127f321): five files, none
  holding a home path. The independent check answers yes, yes and
  partly; the part is the dry runs, which the log cannot show.
- The check's notes on tests go to P2: a row only the lexer's
  test decides, a workbook index of 0, a qualifier on a function
  and on a structured reference, and the misplaced comment.

P1 is DONE. Nothing is pushed.

## P2: the brief's points (planning, 2026-12-09)

1. The write follows part 2's passes: the repair-only pass over
   every worksheet, the names' reader, the report. The old name is
   the workbook part's own before the rename.
2. The one-edit rule is decided at the call where the call can
   tell, as part 2 does, and its message is the widened one in
   both places part 2 raises it.
3. Chart parts and pivot cache definitions are found as part 2's
   reporting finds them. A changed part is rewritten by replacing
   the text of `c:f` or the value of `sheet` alone; every other
   byte of the part is the input's. A cached copy of the sheet's
   name elsewhere in a chart part is left.
4. A hyperlink's `location` is rewritten in place the same way.
5. With `refs` off, or the switch off, every existing test's
   output is unchanged, and the format probe and the budget are
   as they are.

## Planning ruling D on P2's corpus runs (2026-12-09)

The implementer asked before building the driver's checks. The
figures are its own, from a run that is not the logged one.

1. A text that differs from the input only in the ASCII case of
   the renamed sheet's name is counted apart as `case_only`,
   printed, and is no failure. The rule matches without regard to
   ASCII case and writes the new name as given, so the way back
   writes the sheet's own case. The driver checks that equal,
   quoting only and case only sum to the texts compared and that
   no text differs otherwise.
2. A sheet the core will not rename back, because its own name is
   one the core refuses as a new name, is counted as refused at
   the second call, printed, and is no failure. The driver checks
   tried = written + refused at the first call + refused at the
   second, and that each refusal's message is one the core gave
   before this part. That the core refuses to give a sheet back a
   name it accepts on reading is recorded here as a finding for
   a later part; nothing changes now.

## Planning ruling E at P2's stop (2026-12-09)

Planning read the code commits' diff of the write (the package
file, its repair module, the rule's file), the driver's new lines
against P1's (796 lines, sha256 ca6d3d65...), the fixture tests'
names and the second dry log's counts (176 as expected, 0 not, 0
findings). The first dry run failed two checks on the driver's
own count of a module's tests.

1. A refusal's message does not go into the log. Ruling D 2 said
   a core message names nothing of the corpus; one does, since a
   message of the name rules can say which name it refuses, and
   that is a corpus sheet's name. The survey writes the refusal
   lines to a file of their own that the driver reads and does
   not print. The log prints, per place, the count of refusals
   and whether every message is one the core gave before this
   part. The README and the reports name no such message.
2. The fourteen decisions the implementer listed are accepted,
   among them: the sheet repair is compiled under `rowcol` and
   `refs` together, where the switch lives, and the README says so
   at P3; a rename to the same bytes repairs nothing; names scoped
   to a removed sheet are dropped unread; no shared group is
   unshared; a move after a rename or removal is refused at the
   write; the pivot source matches without regard to ASCII case.
3. The repair's cost with the sheet rules linked is printed and
   recorded; no value is ruled.

## Planning ruling F, the word for P2's logged run (2026-12-09)

Given by message while the third dry run was going and written
here after the record commit. Planning read the fix commit
63a5d3d (the survey's refusal lines go to a file; stdout holds a
count per place) and the driver's diff against the version it had
read (sha256 62c76851...): the chain grows by two commits, the
refusals are read from the file and never printed, and a scan
checks that no message stands in the log or the files it prints.

1. If the third dry run ends all as expected with 0 findings, the
   logged run goes once with the driver unchanged, then the
   record: README, the driver, the log, the two runs' outputs
   without the refusals files, the size record, one independent
   check, the record's files scanned before the record commit.
2. No push. P2's commits go with part 3's close-out.

## Planning verification of P2 (2026-12-09)

From git, the log and the record, not from the report.

- Six commits on 093b745: the doc commit be8b540, the code
  4c20ba0, ruling D's doc 86590a1 and fix b90e2f8, ruling E's doc
  7e0a7ea and fix 63a5d3d. Planning read the write's diff in
  full.
- The logged run (11492 lines, sha256 a440848d...): the driver's
  sha256 is 62c76851..., the one planning read; 191 lines end
  "as-expected", none ends "no"; "FINDING lines: 0". The budget
  is 456264. The repair's cost with the sheet rules linked is
  55612, 18036 more than at P1.
- The rename round trip over 39 workbooks: 112 sheets tried, 111
  written, 1 refused at the second call; 277379 texts compared,
  277371 equal, 8 differing in case alone, 0 otherwise; 892
  qualifiers, 90 chart formulas, 1 pivot source and 64 hyperlink
  locations rewritten. In the first outputs nothing but the
  workbook, worksheets, charts and one pivot cache definition
  differs from the input.
- The removal run: 112 tried, 99 written, 13 refused at the call;
  12859 texts read in the input and in the output, none lost; no
  qualifier names a removed sheet; 722 qualifiers rewritten.
  No entry is added, and none changes but the workbook, its
  relationships, the content types and worksheets. LibreOffice
  opened 99 of 99.
- No refusal's message stands in the log or the record's files
  (the log's own scan; planning's grep of the record).
- The record commit ab05c0c (parent 63a5d3d): seven files, no
  home path; the two runs' outputs hold three fields a line.
  Privacy 6 commits, 0 findings in the log.
- The independent check answers yes, yes and partly. Two of its
  notes go to P3: the README says a removal counts an unreadable
  location among the hyperlinks left, and the removal rule's
  dead-code allowance is brought in line with its sibling's.

P2 is DONE. Nothing is pushed.

## P3: the brief's points (planning, 2026-12-09)

1. The sample is part 2's: the corpus workbooks its comparison
   used and the four generated ones, plus one generated workbook
   with a chart series and a hyperlink naming a second sheet.
2. Per member the sheet is the one part 2's sample chose. Both
   sides rename it to the fixed fictional name, and both remove
   it where the core accepts the removal. A member whose removal
   the core refuses is counted and skipped for that edit.
3. The lists compared are part 2's (cell formulas, names, rule
   formulas), by text, with part 2's normalisation and nothing
   new. Hyperlink locations and chart series are compared for
   the rename where LibreOffice writes them back; where it does
   not, that is counted.
4. Every difference is a count under a cause key the tool tests,
   and a cause it does not test is "other". Planning rules on the
   differences; none fails the run but an output that does not
   open.
5. The README and the crate documents: what a rename and a
   removal repair, the features needed, the one-edit rule, the
   report's counts, and the limits (ASCII case, sheet ranges,
   charts and hyperlinks on a removal, cached names in chart
   parts, quoting may differ from Excel's in style).

## Planning ruling G at P3's stop (2026-12-09)

Planning read the four commits (the runner, the macro, the README
and the crate documents in full; the comparison tool's printing),
the driver's lines against P2's (758 lines, sha256 a70fbac0...)
and the dry log's counts: 173 as expected, 2 not, 0 findings. The
figures below are the dry run's and are the implementer's until
the logged run.

1. The plain removal rule has no caller but the tests. It is
   compiled for tests alone and carries no allowance.
2. The dry run's two failures are the driver's own: a phrase read
   across a line break, and a count of lines where a sum of totals
   was meant. Both fixes are accepted.
3. The README says "texts compared" and names what they are; the
   count holds formulas, names, hyperlink locations, chart series
   and pivot sources, and the word "formula" alone is too narrow.
4. The runner's copy to a writable path for a rename and a
   removal is accepted: LibreOffice opens a file on the read-only
   mount read-only and then leaves a sheet's name as it was
   without an error. Part 2's two edits build the command they
   built before, which the driver checks.
5. Findings on the comparison, none of them a change to emend:
   - a rename's cell formulas, names and rule formulas agree but
     for hyperlink locations. LibreOffice does not rewrite a
     location: it keeps the old name or does not write the
     location back. emend rewrites it, by decision 1;
   - on a removal LibreOffice writes `#REF!` for the whole
     reference where emend writes `#REF!A3`. Decision 2 stands;
   - on a removal LibreOffice points a chart's series at a sheet
     that remains; emend leaves the series as written and counts
     the chart part, by the spec;
   - the rule and cell texts on one side alone have part 2's
     causes.
   Each goes to part 5, where Excel is the measure.
6. Chart series on one side alone and present on both workbooks
   have no tested cause yet. The tool gains counts that test one:
   per side, the series that name the renamed sheet's new name,
   and of the series on one side alone, those that do. If none on
   one side alone names it, the rename's series agree and the rest
   is LibreOffice's rewriting of chart parts. Planning rules on
   the counts at the next stop.
7. The other decisions the implementer listed are accepted.

## Planning ruling H, the word for P3's logged run (2026-12-09)

Given by message after the second dry run and written here after
the record commit. Planning read the three commits of ruling G
and the driver's diff against the version it had read (sha256
943d2ab5...), and the dry log: 185 as expected, 0 not, 0
findings.

1. Ruling G 6 is answered by the tool's counts: on a rename 25
   corpus series name the new name on each side and 2 generated,
   and no series on one side alone names it. The rename's series
   agree. The series on one side alone are LibreOffice's writing
   of chart parts and are no finding against emend.
2. The logged run goes once with the driver unchanged, then the
   record: README, the driver, the log, the comparison's output
   without the refusals file, the size record, one independent
   check, the record's files scanned before the record commit.
3. No push. P3's commits go with part 3's close-out.

## Planning verification of P3 (2026-12-09)

From git, the log and the record, not from the report.

- Seven commits on ab05c0c: the doc commit d1fb239, the code
  d776e33, the documents ef1b1c0, the refusals fix 5e67d63,
  ruling G's doc 3e469d3, the README wording 034921a and the
  series counts 2e1090a.
- The logged run (16463 lines, sha256 c53ef7b1...): the driver's
  sha256 is 943d2ab5..., the one planning read; 185 lines end
  "as-expected", none ends "no"; "FINDING lines: 0". The budget
  is 456264. LibreOffice opened 69 of 69 emend outputs. No
  refusal's message stands in the log.
- The comparison, 42 members, 69 pairs written on both sides and
  15 removals the core refuses skipped:
  - corpus rename: 263773 texts compared, 263757 equal, 16
    differing, all hyperlink locations where emend names the new
    name and LibreOffice a sheet its workbook does not hold; 25
    series name the new name on each side, none on one side
    alone;
  - corpus removal: 2403 compared, 2232 equal, 171 differing, all
    the kept cell after `#REF!`; one series on emend's side names
    the removed sheet;
  - generated: rename 24 of 24 equal; removal 1 of 9, the 8 of
    the same kind;
  - texts on one side alone carry part 2's causes and the 21
    corpus hyperlink locations LibreOffice does not write.
- The record commit 6994fb0 (parent 2e1090a): six files; the
  comparison's corpus lines are an id, an edit, a key and a count,
  and no list line is a corpus member's. One line of the check
  file holds a path under the home directory (ruling I 2).
- The independent check answers partly, yes and partly; the
  README was corrected after it where a figure disagreed, which
  the README says.

P3 is DONE. Nothing is pushed.

## Planning ruling I, the close-out (2026-12-09)

1. On the check's points left for planning: the note on a
   location that cannot be read belongs in the field's
   documentation, as the brief said, and the verification of P2
   above named the README loosely. The comparison's documentation
   of `kind_qualifier_lo_absent` is corrected to what the code
   tests, a qualifier naming no sheet of LibreOffice's workbook;
   a comment alone, so no comparison is run again. The qualifier
   classification running on a removal, where it counted 0, is
   accepted.
2. The check file's one path under the home directory is written
   `<home>`, as `specs/0055` ruling K 3 did, in a commit that
   changes that one line and says so in the record's README.
3. The README gains the comparison's result for a rename and a
   removal, each figure from `records/logs/m10p3-p3`, and no
   claim about Excel.
4. The close-out driver is built from part 2's, without the
   LibreOffice comparison: the range from eb6d4c2 as an exact
   list with its count, each message and tree, the identities,
   the close-out's commits, the privacy scan over the range, the
   gate, the documents' builds, the sizes, the remote. Pre and
   post modes; the push needs planning's word and the
   maintainer's authorisation typed in the implementing session.

## Planning ruling J at the close-out (2026-12-09)

Given by message before the logged pre run and written here
after the record commit. Planning read the three close-out
commits, the driver's lines against part 2's as run and its fix
(sha256 0d997ba3...), checked its tools, and read the first dry
run: 210 as expected, 1 not, 0 findings.

1. The one failure was the driver's own: a check that some line
   changed looked for a space after the sign. The fix is
   accepted. Ruling I 1's comment is in the comparison's own
   file, where the documentation is, and not in the file the
   brief named; accepted.
2. One dry run more; if it ends all as expected with 0 findings,
   the logged pre run goes once without another stop.
3. Planning's word for the push of `main` alone (no tag, no
   force) at 6062613, 26 commits from eb6d4c2, holds if the
   logged pre run ends all as expected, HEAD is still 6062613 and
   the tree is clean. The push also needs the maintainer's
   authorisation typed in the implementing session.
4. After the push: the runs of the pushed commit, the post mode
   once, then the record under `records/logs/m10p3-close` with
   the driver as run, both logs, the push's output and the
   independent check, scanned before the commit.

## Planning verification of the close-out (2026-12-10)

Read from the remote, the record commit 65fe9fd and its six
files, not from the report.

- The remote's `main` is 6062613 and its tags are v0.1.0, v0.1.1
  and v0.1.2, no other. The push's output shows
  `eb6d4c2..6062613  main -> main` after the hook's scan of 26
  commits and 3277 blobs with 0 findings.
- The runs of 6062613: ci 48551685886 and msrv 48551686201, both
  success.
- The driver in the record is the one ruled on (sha256
  0d997ba3...). The pre log: 211 as expected, 0 not, 0 findings,
  all as expected. The post log: 61 as expected, 0 not, 0
  findings, all as expected.
- The record's files hold no path under a home directory (the
  four matches of the word are the driver's own check of that)
  and no U+2014. The privacy scan over 6062613..65fe9fd: 1
  commit, 3238 blobs, 0 findings. The commit's message ends with
  the one trailer line.
- The independent check answered partly, yes, partly. Its two
  points on the README's comparison paragraph:
  (a) "keeps a sheet name its workbook no longer holds" says
  more than the count tests (ruling I 1). It is reworded to
  "does not hold" in the next commit that touches the README;
  no push for it alone.
  (b) "one sheet each" stands: the comparison's file holds 42
  ids, each with one rename and one removal, and the driver's
  documentation says one sheet per member.
  The check's other items rest on the dry logs and the session,
  as the record's README says.

Part 3 is DONE and PUSHED. The record 65fe9fd is local and goes
with the next push.
