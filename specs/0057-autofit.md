# 0057: Milestone 10 part 4, autofit of column widths

Status: APPROVED by the maintainer 2026-12-10, decisions 1 to 4
each taken as A, the recommended option, answered in the planning
session. Sent to the implementing session the same day.

Context: `CLAUDE.md`, `ROADMAP.md` ("Milestone 10"),
`specs/0018-rows-and-columns.md` (`set_column_width`),
`specs/0027-read-back.md` (the typed reads),
`specs/0055-reference-repair-rows-columns.md` and
`specs/0056-reference-repair-sheets.md` (every ruling on drivers,
records, corpus output and close-outs holds here unchanged).

## Goal

A caller can fit a column's width to what its cells show, close to
the width Excel's own autofit gives and not pixel-identical. With
the feature `autofit` off, every output byte and the core's size
are what they are today.

## Facts planning checked (2026-12-10, HEAD 65fe9fd)

- `Package::set_column_width(part, column, Option<f64>)` writes
  `width` and `customWidth="1"` on the `<col>` covering a 1-based
  column and refuses a width outside `0..=255`.
- `Package::cells(part)` iterates the cells of a part of the
  input; it does not see an edit not yet written.
- `Package::cell_style(index)` and `Package::default_font()` read
  a cell format and the workbook's default font. `Font` carries
  the name, the size, bold and italic.
- The crate has no renderer of a number format. `dates` converts
  serials.
- The pinned LibreOffice image holds neither Carlito nor
  Liberation Sans, and the host has neither installed. The host's
  package index offers `fonts-crosextra-carlito` 20230309-2 and
  `fonts-liberation` 1:2.1.5-3build1. `apt-get download` fetches
  a package file without installing it and needs no elevation.
- origin's `main` is 6062613. Local and unpushed: 65fe9fd.

## Design

### The feature (decision 4)

A Cargo feature `autofit` in the crate `emend`, off by default,
with no dependency outside the crate. It turns on `dates`. It is
measured beside the core as the other features are.

### The width table (decision 1)

The crate embeds advance widths measured once from two openly
licensed font families: Carlito, which is metric-compatible with
Calibri, and Liberation Sans, which is metric-compatible with
Arial. For each family the regular and the bold face; an italic
face is measured with the upright table of its weight.

- Characters: U+0020 to U+007E and U+00A0 to U+00FF, each as the
  face's advance in font units, with the face's units per em.
- A character outside the table: an East Asian wide or fullwidth
  character counts one em; any other counts the face's mean
  advance over the table. The rule for "wide" is a short list of
  ranges written in the code and its documentation.
- A font named Calibri or Carlito uses Carlito's table; Arial,
  Helvetica or Liberation Sans uses Liberation Sans's; names are
  compared without regard to ASCII case. Any other name uses
  Liberation Sans's, the wider of the two, and is counted.

The table is made by a tool in `tools/width-table`, which reads
the two families' font files and prints the table as Rust source.
The tool may depend on one pure-Rust font reader with a
permissive licence, checked with its tree before it is added; the
crate `emend` links none of it. The font files are fetched as the
two packages above by `apt-get download`, unpacked without an
install into the build cache, and never committed. This is the
deliberate, recorded step `CLAUDE.md` asks for: the record names
each package, its version, the package file's sha256, each font
file's sha256, the licence each file carries and the tool's
commit. The committed table names its source in its head comment.

### The text measured (decision 2)

A cell's text is what the cell shows:

- A string, shared or inline: its text. With line breaks, the
  longest line.
- A boolean: `TRUE` or `FALSE`. An error: its text.
- A number, a formula's cached number included, by its number
  format. Rendered: General; the fixed-digit formats, with and
  without a thousands separator; the percent formats; and the
  built-in date and time formats. P1's survey fixes the exact
  list, by ruling, from what the corpus holds.
- A number in any other format is estimated: the wider of its
  General text and the first section of its format code counted
  as that many digits. Each such cell is counted.
- A formula with no cached value shows nothing and is skipped.

General follows Excel's rule for a wide column: up to 11
characters, the shortest text that reads back, scientific form
beyond that. The spec's tests fix the cases.

### The width

A text's pixel width is the sum of its characters' advances at
the cell font's size at 96 dots per inch, rounded up. The
column's width is the widest cell's pixels plus 5 of padding,
divided by the maximum digit width, truncated to 1/256, as the
standard's formula for a width has it. The maximum digit width is
that of the workbook's default font at its size, rounded to a
pixel; for Calibri 11 it is 7, which a test asserts.

Not measured, each counted in the report:

- a cell merged across more than one column;
- a cell whose format wraps its text or rotates it;
- a cell that failed to read as its type.

An indent adds three digit widths per level. A column with no
measured cell gets no width. A width above 255 is written as 255.

### The calls (decision 3)

- `Package::fitted_column_width(part, column)` returns the width
  the fit gives, or `None` when the column holds no measured
  cell. It records no edit.
- `Package::autofit_column(part, column)` computes that width,
  records it as `set_column_width` does, and returns it.
- `Package::autofit_columns(part)` does so for every column
  holding a cell, in one pass over the part, and returns an
  `AutofitReport`: columns set, cells measured, and the counts
  named above (merged, wrapped, rotated, estimated formats,
  substituted fonts, unread).
- `emend::autofit::text_width(text, font, default_font)` returns
  the width a text needs, so a caller can fit text it is about
  to write.

The fit reads the cells of the input. A cell edit not yet written
is not seen; the documentation says so, and says what to do
(write, open, fit; or `text_width`). At P2's stop the
implementing session reports what seeing pending edits would
cost; planning rules then.

## Acceptance

- Unit tests of the table's lookups, the fallbacks, General, each
  rendered format, the estimate, the width formula and the
  maximum digit width.
- Fixture tests of the three calls on generated workbooks: a
  string column, a number column in each rendered format, a bold
  header, a merged cell, a wrapped cell, an empty column, a width
  above 255, a column outside the grid.
- The corpus run (P3): every column whose `<col>` carries
  `bestFit="1"` and a width is fitted, and the fitted width is
  compared with the stored one. The record gives counts by the
  size of the difference in digit widths, and the counts of each
  skipped kind. No cell text, font name outside the table's list,
  or format code is printed: ids, counts and booleans.
- Every output of `autofit_columns` on the comparison's sample
  opens in the pinned LibreOffice.
- The fidelity harness: entries the edit did not touch are
  byte-identical; the worksheet differs in `<cols>` alone.
- With `autofit` off the format probe is 989480 and the budget
  456264. The feature's cost is measured and recorded.
- The gate on both targets; `cargo doc` in each feature set;
  `scripts/msrv.sh`; privacy 0 findings, the record's files
  scanned before the record commit.

## Phases

| Phase | Work | State |
|-------|------|-------|
| P1 | the tool and the committed table with its record; the corpus survey of fonts, number formats, `bestFit` columns, wrapped and merged cells | DONE 2026-12-10 (code 1b0a6c0, record 3ee66b2 local) |
| P2 | the feature: measuring, rendering, the calls, the report, the tests, the size record | DONE 2026-12-10 (code 391f31b and e38e794, record 4524dee local) |
| P3 | the corpus comparison against `bestFit` widths; LibreOffice opens the outputs; the README and crate documents | DONE 2026-12-10 (code 240dfab to 1a617da, record b5acf56 local) |
| Close | the close-out push, carrying 65fe9fd and this part's commits; the branch alone, no tag | DONE and PUSHED 2026-12-10 (e4b213b; record 4b0a364 local) |

Logs: `records/logs/m10p4-p1`, `-p2`, `-p3`, `-close`.

## Decisions (maintainer, 2026-12-10)

1. The width table's source. **A (taken):** widths measured from
   Carlito and Liberation Sans, any other font falling back to
   one of the two. B: one generic table. C: Microsoft's own
   fonts.
2. Numbers and dates. **A (taken):** the common formats are
   rendered, any other is estimated and counted. B: strings
   alone. C: a full renderer of the format language.
3. The calls. **A (taken):** fit and set, per column and per
   sheet, with a read-only call beside them. B: compute alone.
4. Placement. **A (taken):** a feature `autofit` in the crate. B:
   a separate crate.

`text_width` and the corpus comparison against `bestFit` columns
are planning's additions.

## Out of scope

Row heights, wrapped text, rich text runs measured run by run,
the filter button's allowance, fonts beyond the two families,
kerning and hinting, rendering to any image, and calculation
(Milestone 11).

## Planning ruling A at P1's stop (2026-12-10)

Read: the doc commit ffa815a, the uncommitted tree, the table's
head, the two tools' manifests and the lock file's entry.

1. U+00AD in Carlito, which has no glyph for it, takes the
   face's hyphen advance, as Liberation Sans's own does. Kept.
2. The reader `ttf-parser` 0.25.1 (MIT or Apache-2.0, nothing
   under it as built) is accepted for the tool alone.
3. The table holds advance widths read from the fonts and no
   font software. Its head comment and the record are the
   licence note in the source; the README names the two families
   and their licence at P3.
4. The corpus gives 12 `bestFit` columns. P3 compares those and
   the README gives the count. No generated workbook stands in
   for Excel's widths: none can be made here. The claim of
   closeness to Excel rests on part 5's Excel check, which gains
   autofit's items.
5. Most corpus cells use a font outside the five names. Before
   the fallback is ruled on, the survey counts default fonts,
   value cells and the `bestFit` columns' cells against a longer
   fixed list of public font names, written in the tool; a name
   outside the list is still counted and never printed.
6. A font size is read as a number: "10.0" is 10.
7. The list of rendered formats is wider in the proposal than
   decision 2's wording; it goes to the maintainer.
8. The driver is written after these rulings. It holds a control
   that fails when a survey rule is broken.

## Decision 5 (maintainer, 2026-12-10) and ruling B

5. The rendered formats. **A (taken):** the wider list, answered
   in the planning session after P1's survey. B: the narrow list
   of the spec's first wording.

Ruling B, the list under decision 5 A:

- Rendered built-ins: 0, 1 to 4, 9, 10, 14 to 22, 37 to 40, 45
  to 47, and 49, where a number shows as General.
- Rendered custom codes: those the survey's rule classes
  general, fixed, percent and datetime, through one reader of a
  format code: quoted and escaped text written as it is; a
  colour or locale bracket ignored; a currency bracket writing
  its symbol; `_x` taking x's width; `*x` taking none; the
  section chosen by the value's sign.
- Estimated and counted: fraction, scientific, text, a code
  mixing General with other parts, every other code, elapsed
  time brackets, a condition bracket, and built-ins 5 to 8, 11
  to 13, 27 to 36, 41 to 44, 48 and 50 to 58.
- Month and day names and the AM and PM marks are written in
  English whatever the locale bracket says.
- A code the reader cannot follow is estimated, never an error.

## Decision 6 (maintainer, 2026-12-10) and ruling C

6. The families in the table. **A (taken):** five open families,
   answered in the planning session after the survey's font
   figures. B: DejaVu Sans added alone. C: the two of decision 1.

Ruling C, the table and the names under decision 6 A. It
replaces the two-family text of "The width table"; the rest of
that section holds.

- Families, each regular and bold: Carlito, Liberation Sans,
  Liberation Serif, Liberation Mono, DejaVu Sans. The first four
  come from the two packages already fetched; DejaVu Sans from
  the package `fonts-dejavu-core`, fetched and recorded the same
  way, its licence text quoted in the record as the others are.
  A licence that is not permissive is a stop.
- Names measured with a family's table and not counted as
  substituted, compared without regard to ASCII case:
  Carlito: Calibri, Carlito.
  Liberation Sans: Arial, Helvetica, Liberation Sans.
  Liberation Serif: Times New Roman, Times, Liberation Serif.
  Liberation Mono: Courier New, Courier, Liberation Mono.
  DejaVu Sans: DejaVu Sans, Bitstream Vera Sans.
- Names measured with a family's table and counted as
  substituted:
  Carlito: Calibri Light, Aptos, Aptos Narrow.
  Liberation Sans: Helvetica Neue, Arial Narrow.
  Liberation Serif: Cambria, Georgia.
  Liberation Mono: Consolas.
  DejaVu Sans: Verdana, Tahoma.
- Any other name, and a font with no name: Liberation Sans's
  table, counted as substituted.
- A character a face has no glyph for is reported at the stop
  with what the tool wrote for it, as U+00AD was.
- The README says at P3 that Aptos Narrow, a current default of
  Excel, is measured with Carlito's widths, and part 5's Excel
  check measures how far that is off.

## Planning ruling D, the word for P1's logged run (2026-12-10)

Given by message before the run and written here after the
record commit. Planning read the doc commit 2355d04 and the code
commit 1b0a6c0, the driver (sha256 47629197...) and the table's
generator (sha256 efefaed1...) in full, and the second dry run:
102 as expected, 0 not, 0 findings; the table regenerated equal
to the committed one (51476 bytes, sha256 cf3b2c12...).

1. DejaVu Sans's licence, the Bitstream Vera licence with the
   DejaVu changes in the public domain, is permissive. The
   face's own note on glyphs from Arev is recorded in the log
   and the record's README says so.
2. The first dry run's two failures were the driver's own key
   grammar; the fix is accepted.
3. The report gave one hash from memory and corrected it
   unasked. A hash is printed before it is written.
4. One logged run at 1b0a6c0 with the driver as read. Then the
   record: README, log, driver, generator, the survey's output,
   one independent check, files scanned before the commit.

## Planning verification of P1 (2026-12-10)

Read from the record commit 3ee66b2 and its six files.

- The log is the driver's as ruled on (sha256 47629197...), run
  once from 17:43:39Z to 17:52:11Z: 102 as expected, 0 not, 0
  findings, all as expected. The table regenerated from the
  recorded faces is the committed one (51476 bytes, sha256
  cf3b2c12...).
- The survey's file holds ids, counts and names of the fixed
  list alone: every key that is not lower case is one of the 26
  names or the cell type's own spelling.
- The record's files hold no path under a home directory. The
  privacy scan over 65fe9fd..3ee66b2: 4 commits, 3256 blobs, 0
  findings. The message ends with the one trailer line.
- The independent check answered yes, partly, partly. Its points
  left for planning:
  the tool depends on the crate with `autofit` on, so a build of
  the whole workspace compiles the feature in. Accepted, as
  `ref-survey` does it; the feature-off sets stay covered by the
  no-feature clippy, doc and MSRV runs, and P2's size record
  shows the probe without the feature unchanged.
  The survey's name list lacks Times, Courier and Bitstream Vera
  Sans of ruling C. They are added in P2; the survey is run
  again at P3.
- The implementing session reported two slips of its own, a hash
  from memory and a hash of an empty input; neither reached a
  commit.

P1 is DONE. Local and unpushed: 65fe9fd, ffa815a, 2355d04,
1b0a6c0, 3ee66b2.

## P2: the brief's points (planning, 2026-12-10)

1. The module `autofit` becomes public behind the feature. Its
   parts: the table (P1), the name map of ruling C, the reader
   of a format code and the renderers of ruling B, General, the
   measure, the three calls and `text_width`.
2. Pixels. A face's advance in pixels at a size in points is
   advance x size x 96 / 72 / units per em. The maximum digit
   width is the default font's digit advance in pixels rounded
   to the nearest whole pixel, a half up. A text's width is the
   sum of its characters' advances in pixels, rounded up. The
   tests assert 7 for Calibri 11 and for Arial 10.
3. A font's size is read as a number. A font with no size takes
   the default font's; a default font with none takes 11.
4. A bold font uses the bold face. An italic one uses the face
   of its weight.
5. Dates. A serial is converted with `dates`, in the workbook's
   date system. A serial `dates` refuses is measured as General.
6. A string's text is measured as it is stored: no trimming. A
   character below U+0020 other than a line break counts
   nothing.
7. The report's counts are `u64`. A column's cells are counted
   once each; the widest cell alone sets the width.
8. `autofit_column` and `autofit_columns` record widths as
   `set_column_width` does and are edits like it: with the
   repair switch on, the one-edit rule of `specs/0055` treats
   them as it treats `set_column_width`.
9. Errors. A column outside `1..=16384` and a part that is not
   in the input are refused with the messages the core already
   uses for them. A malformed worksheet is the error `cells`
   gives.
10. At the stop: what seeing pending edits would cost, the
    size record (the probe without the feature unchanged at
    989480, budget 456264; the feature's cost over it), and
    every place the spec's rules were ambiguous in code.
11. No corpus run in P2. Fixture workbooks are generated and
    fictional.

## Planning ruling E in P2 (2026-12-10)

The measuring needs a format's font and alignment, the default
font and a sheet's merged areas, which the crate reads with the
feature `read` alone. The feature is `autofit = ["dates",
"read"]`: one reader of styles, not two. It adds no dependency
outside the crate. The size record gives the feature's cost
twice: over the core, and over a build that has `read`.

## Planning ruling F at P2's stop (2026-12-10)

Read: the two doc commits and the code commit 391f31b, the
module's measuring and calls, the format reader's dispatch, class
rule and General, the driver's lines against P1's (sha256
538ea5f8...) and the second dry run: 95 as expected, 0 not, 0
findings. The implementing session listed 21 choices.

1. Accepted as built: General (choices 1 to 4), the time-only
   and refused serials (5), the built-ins' codes (6), the
   estimate (7), the sections and padding (9), the shared
   strings and the style index (11, 12), the counting (14 to
   17), the measuring (18 to 20), and `text_width` returning a
   column width (21).
2. Changed, choice 8: a sign Excel takes unquoted in a number
   format is not a reason to estimate. The class test counts the
   reader's own plain literals, the dollar sign among them, and
   the euro, pound and yen signs, as part of a fixed or percent
   code. The survey's rule changes the same way, for P3's run.
   A colour bracket before General stays estimated.
3. Changed, choice 13: a workbook with no styles part is
   measured as Calibri 11, the font Excel itself gives such a
   file, and its cells are not counted as substituted.
4. Choice 10 stands for P2: what `sheet_settings` refuses, the
   fit refuses. P3's corpus run counts the sheets the fit
   refuses; planning rules again on that figure.
5. Pending edits are not seen. The documented route stays:
   write, open and fit, or `text_width`. The overlay is not
   built in this part.
6. The sizes are accepted for the record: the probe without the
   feature 989480, the budget 456264; in the dry run the feature
   cost 103212 over the core and 53108 over a build with `read`.
7. For part 5's Excel check: General below 1E-4 (`0.00001`
   shown decimal or scientific), the indent's three digit
   widths, a negative serial in a date format.
8. The two changes go in one fix commit after this ruling's doc
   commit, each with a test. The driver's commit chain and
   counts follow; one dry run; a stop.

## Planning ruling G, the word for P2's logged run (2026-12-10)

Given by message before the run and written here after the
record commit. Planning read ruling F's doc commit 8e18444, the
fix commit e38e794 in full, the driver's changed lines against
the one already read (sha256 b1d84e01...), and the third dry
run: 102 as expected, 0 not, 0 findings.

1. The two changes are as ruled, each with a test.
2. One logged run at e38e794 with the driver as read. Then the
   record: README, log, driver, the size record, one independent
   check, files scanned before the commit.

## Planning verification of P2 (2026-12-10)

Read from the record commit 4524dee and its five files.

- The log is the driver's as ruled on (sha256 b1d84e01...), run
  once from 19:24:00Z to 19:32:37Z at e38e794: 102 as expected,
  0 not, 0 findings, all as expected.
- Sizes from the log: the probe without the feature 989480 and
  the budget 456264, both checked; the feature costs 103276 over
  the core and 53172 over a build with `read`.
- The record's files hold no path under a home directory. The
  privacy scan over 3ee66b2..4524dee: 6 commits, 3270 blobs, 0
  findings. The message ends with the one trailer line.
- The independent check answered partly, yes, partly. Its points
  left for planning:
  (a) a malformed sheet may be refused by `sheet_settings`
  before `cells` reads it, and no test holds one; P3 adds the
  test and the documentation names the error it finds.
  (b) the one-edit rule with the repair on has no test; P3 adds
  one.
  (c) the maximum digit width test's 15-point case measures 11
  points; P3 corrects the test.
  (d) the crate's scope sentence was reworded in P2. Accepted:
  it was false once the module was public.
  (e) one label in the log says 1374 where the value compared
  is 1376. The log stands as run.
  (f) the record's files are scanned before the commit and not
  in the log, as in every part.
  (g) the ROADMAP's part 4 row had an unbalanced parenthesis, of
  planning's writing; corrected.

P2 is DONE. Local and unpushed: 65fe9fd through 4524dee.

## P3: the brief's points (planning, 2026-12-10)

1. The three tests of P2's verification, (a) to (c).
2. The corpus comparison, by a tool that links the crate with
   `autofit`. For each column whose `<col>` carries `bestFit`
   and a width: the stored width, the fitted width, and their
   difference in digit widths. The record gives the columns
   counted by the size of the difference (within a half, 1, 2,
   5, and beyond), the signed mean, and how many of the columns'
   cells were substituted or estimated. A stored width may be
   older than the cells beside it; the record says so.
3. The corpus fit: `autofit_columns` on every sheet of every
   workbook, nothing written. Counted: sheets fitted, sheets
   refused by which call refused (`sheet_settings`, the styles,
   the shared strings, the cells), and the report's eight counts
   summed. A refusal's message is never printed.
4. The outputs: on the comparison's sample of part 2,
   `autofit_columns` on one sheet of each member, written. Each
   output opens in the pinned LibreOffice; the fidelity harness
   shows every other entry byte-identical and the worksheet
   differing in `<cols>` alone.
5. The survey is run again with P2's rule and names; its file
   goes in the record.
6. The README and the crate documents: what the fit measures,
   the five families with their licences and the names mapped
   to them, Aptos Narrow measured with Carlito's widths, the
   limits (pending edits, wrapped and merged cells, row heights,
   estimated formats, English names), the sizes, and the corpus
   comparison's figures with the count of columns. No claim
   about Excel beyond those figures. The comparison paragraph of
   part 3 takes "does not hold".
7. Ids, counts and booleans alone from the corpus: no sheet
   name, cell text, format code or font name outside the list.
8. At the stop: the figures of points 2 and 3, the driver, the
   dry run. Planning rules on choice 10 from point 3's figure.

## Planning ruling H at P3's stop (2026-12-10)

Read: the report's figures and the second dry run's summary; the
code and driver are read at the next stop, after the changes
below. No word for the logged run yet.

1. Choice 10 stands: the fit refused 0 of the corpus's 112
   sheets.
2. A cell whose value is empty shows nothing and is passed over,
   as the documentation says: neither measured nor counted. The
   corpus holds 160. A code change with a test.
3. Two of the 12 compared columns are fitted far wider than
   Excel left them and carry the mean. Before the figures go
   into the README the comparison says what set each column's
   fitted width: for the widest cell, whether it is a string, a
   rendered number, an estimated number or another kind, whether
   its font was substituted, and how many characters were
   measured. Counts and classes alone. If an estimate set either
   width, the estimate's rule is ruled on again before the
   logged run.
4. The README gives the comparison as it is: 12 columns, how
   many within one digit width, how many beyond five, most cells
   in substituted fonts. It claims no closeness the figures do
   not show.
5. The shared strings reader taking a part with an unclosed root
   is core behaviour of long standing; recorded as a finding for
   a later part, not changed here.

## Planning ruling I, P3's third stop and the word (2026-12-10)

Read: the six commits on 4524dee, the README's changes, the
change of ruling H 2 with its test, the driver's lines against
P2's (sha256 77441c56...), the 12 column lines and the third dry
run: 150 as expected, 1 not, 0 findings.

1. The two far-off columns are each fitted to a long string, of
   141 and 92 characters, in a substituted font. No estimate set
   any of the 12 widths, so the estimate's rule stands. The four
   columns of rendered numbers in a named font are each 0.848 of
   a digit width narrower than Excel left them; that goes on
   part 5's Excel check list as the padding of a number.
2. The one failure is a true difference: the change of ruling H
   2 moved the feature's cost over a build with `read` from
   53172 to 53220. The documents cite this phase's figures from
   a new size record measured at aefd5db, the crate's last code
   change, committed with the documents' correction. The cost
   over the core is cited from the same record.
3. After this ruling's doc commit and that correction: the
   driver's expected cost, commit chain and file lists follow
   and nothing else of it changes; one dry run; if it ends all
   as expected with 0 findings, the logged run goes once without
   another stop. Planning's word holds on those terms. Any other
   outcome is a stop.
4. Then the record: README, log, driver, the comparison's, the
   fit's and the write's outputs as the log holds them, the
   survey's file, one independent check, files scanned before
   the commit.

## Planning verification of P3 (2026-12-10)

Read from the record commit b5acf56 and its eight files.

- The log is the driver's (sha256 0924b497...), which differs
  from the one read at the third stop in the expected cost, the
  commit chain and the file lists, as ruling I 3 allowed. Run
  once from 21:27:00Z to 21:38:16Z at 1a617da: 158 as expected,
  0 not, 0 findings, all as expected.
- From the log: the 12 column lines as reported at the third
  stop; 37 outputs, in none an entry other than the fitted sheet
  differing, 35 differing in `<cols>` alone and 2 identical;
  LibreOffice opened 37 of 37; the feature's costs 103276 and
  53220, checked.
- The record's files hold no path under a home directory and no
  corpus file name: every workbook name in them is a 12-hex id
  or a fixture's. The privacy scan over 4524dee..b5acf56: 9
  commits, 3282 blobs, 0 findings. The message ends with the one
  trailer line.
- The independent check answered partly, yes, partly. Its points
  left for planning go to the close-out (ruling J 1) or stand:
  no control plants a refusal by the workbook read, accepted;
  the long feature line in the README is as its neighbours are;
  the size record's four clauses rest on the implementing
  session's measurement outside the logged run, as it says.

P3 is DONE. Local and unpushed: 65fe9fd through b5acf56, 20
commits on origin's 6062613.

## Planning ruling J, the close-out (2026-12-10)

1. One commit before the driver: in the comparison tool, the
   documentation says that a column line's number is the
   column's ordinal within its workbook and what the small lines
   mean in the compare mode, and the byte positions of the
   `<cols>` cut are `u64`. No output of the tool changes.
2. The close-out driver is built from part 3's, without
   LibreOffice: the range from 6062613 as an exact list with its
   count, each message and tree, the identities, the close-out's
   commits, the privacy scan over the range, the gate, the
   documents' builds, the sizes (989480, 456264, and the
   feature's two costs), the remote. Pre and post modes.
3. Dry run, a stop, planning's word, one logged pre run. The
   push is of `main` alone, no tag, no force, and needs
   planning's word and the maintainer's authorisation typed in
   the implementing session.
4. After the push: the runs of the pushed commit, the post mode
   once, the record under `records/logs/m10p4-close`.

## Planning ruling K at the close-out (2026-12-10)

Given by message before the logged pre run and written here
after the record commit. Planning read the doc commit e276310,
ruling J 1's commit e4b213b in full, the driver's lines against
part 3's as run (sha256 df5def6a...), and the dry run: 191 as
expected, 0 not, 0 findings.

1. Ruling J 1's commit is as ruled.
2. One logged pre run. Planning's word for the push of `main`
   alone (no tag, no force) at e4b213b, 22 commits from
   6062613, holds if that run ends all as expected, HEAD is
   still e4b213b and the tree is clean. The push also needs the
   maintainer's authorisation typed in the implementing session.
3. After the push: the runs of the pushed commit, the post mode
   once, then the record under `records/logs/m10p4-close`.

## Planning verification of the close-out (2026-12-10)

Read from primaries, not from the report.

- The remote: `main` at e4b213b; tags v0.1.0, v0.1.1, v0.1.2
  and no other ref.
- `push-output.txt`: the pre-push privacy scan of 22 commits,
  3307 blobs, 0 findings; the ref line 6062613..e4b213b, `main`
  alone.
- The runs of e4b213b: ci 48669502064 and msrv 48669502133,
  both success.
- `pre.log` (1401 lines) and `post.log` (798 lines) print the
  driver's sha256 df5def6a..., which is that of `close.sh` in
  the record. Pre: 191 lines as expected, 0 not, 0 findings,
  exit status 0. Post: 61 as expected, 0 not, 0 findings, exit
  status 0.
- The record commit 4b0a364: six files under
  `records/logs/m10p4-close`, no home path, no byte outside
  ASCII, the one trailer line. Planning's privacy scan over
  e4b213b..4b0a364: 1 commit, 3275 blobs, 0 findings.
- The independent check answered partly, yes with gaps, partly.
  The README was corrected where it was wrong. Left standing,
  as the README says: the dry run's figures, the push's exit
  status and the maintainer's word rest on the implementing
  session; the check that ruling J 1 changes no output is not a
  file in the record; the driver's filter for J 1's lines is
  loose.

Part 4 is DONE and PUSHED. Local and unpushed: 4b0a364, which
goes with part 5's first push.
