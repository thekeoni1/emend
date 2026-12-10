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
| P1 | the tool and the committed table with its record; the corpus survey of fonts, number formats, `bestFit` columns, wrapped and merged cells | not started |
| P2 | the feature: measuring, rendering, the calls, the report, the tests, the size record | not started |
| P3 | the corpus comparison against `bestFit` widths; LibreOffice opens the outputs; the README and crate documents | not started |
| Close | the close-out push, carrying 65fe9fd and this part's commits; the branch alone, no tag | not started |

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
