# 0054: Milestone 10 part 1, the reference survey and the lexer

Status: APPROVED by the maintainer 2026-12-08, decisions 1 and 2
each taken as A, the recommended option, answered in the planning
session. Sent to the implementing session the same day.

Context: `CLAUDE.md` ("What emend is" as amended 2026-12-08; "The
fidelity harness is the acceptance instrument"; "Corpus rules";
"Dependencies and licences"; "32-bit and sizes"), `ROADMAP.md`
("Milestone 10"), `specs/0001-bootstrap.md` ("Rules for every
phase"), `specs/0018-rows-and-columns.md` ("The shift rule": what
an insertion or deletion moves today and what it copies raw),
`specs/0048-the-two-refusals.md` ("The translator"),
`specs/0051-msrv.md` (ruling L, the rules for every script),
`specs/0053-release-0-1-2.md` (ruling C 5).

## Goal

Milestone 10 repairs references. This part builds what every later
part stands on and changes no behaviour a caller sees:

- a survey that counts, over the corpus, where references live and
  in which forms, so parts 2 and 3 are scoped from measurements;
- a reference lexer that splits a formula's text into spans, each
  a reference or text copied as written, and is proven by joining
  the spans back to the input for every formula in the corpus.

No call repairs anything yet. The core does not move.

## Facts planning checked (2026-12-08, HEAD bab1e82)

- `crates/emend/src/package/translate.rs` (312 lines, feature
  `rowcol`) scans a formula for relative A1 references and moves
  them by an offset. It knows four reference forms (cell, area,
  whole columns, whole rows) and four spans that hold none (string
  literal, quoted sheet name, structured reference brackets, error
  literal). It does not report what it found, and it copies a
  sheet qualifier without reading it.
- `insert_rows`, `delete_rows`, `insert_columns` and
  `delete_columns` move cells, merges, `dimension`, shared and
  array `ref`s and four range lists. Formula text, defined names,
  comments, drawings, charts, views and `extLst` content are
  copied raw (`specs/0018`, "The shift rule").
- `rename_sheet`, `move_sheet` and `remove_sheet` leave every
  reference as written (README, "Out of scope by design").
- The crate has twelve features, each off by default with no
  dependency of its own. The budget is 456264 section bytes under
  the ceiling 458752 (`specs/0053` ruling A).
- Local and unpushed: 66d6512, 150ccca, 1f19701, bab1e82.

## Design

### The feature

A new Cargo feature `refs`, off by default, with no dependency of
its own, measured beside the core as `rowcol` is. It holds the
lexer in this part and the repair in parts 2 and 3 (decision 2).

### The lexer

One function over a formula's text returns its spans in order.
The spans cover the input exactly: joined, they are the input,
byte for byte. A span is one of:

- a reference: its form (cell, area, whole columns, whole rows),
  each component's index and whether it carries `$`, and its
  qualifier when it has one (a sheet, a sheet range as in
  `First:Last!A1`, an external workbook index as in `[1]Sheet!A1`),
  with the qualifier's bytes and whether it was quoted;
- a structured reference (a table's bracket form), kept whole,
  with the table name before it when one is written;
- a name: an identifier that is not a reference and is not
  followed by `(`;
- a function name: an identifier followed by `(`;
- text copied as written: operators, numbers, string literals,
  error literals, whitespace, separators.

Rules:

- The lexer reads; it never rewrites. Letter case, `$`, quoting
  and spacing are reported as written.
- A token that looks like a reference and is a name by Excel's
  rule is decided by the grid: a column past `XFD` or a row past
  1048576 is a name.
- Indices are `u32` for a row and a column; byte offsets into the
  text are `usize`, since a formula is held in memory whole and
  Excel caps its length at 8192 characters.
- A text the lexer cannot split (an unclosed string, quote or
  bracket) gives one named error, "a formula could not be read",
  and no spans. What a repair does with it is part 2's decision.
- R1C1 text is not read. Formulas in the files are stored in A1
  form.

### The survey

A workspace tool that is not packaged, as `tools/passthrough` is.
For each corpus workbook it prints counts and booleans only, by
the workbook's id, never a formula's text, a sheet name, a table
name, a defined name or a file name:

- formulas by kind: plain, shared master, shared member, array,
  data table;
- reference spans by form and by qualifier kind, and how many
  carry `$` on either component;
- structured references, names, and function names. A function
  name is printed only when it is in the tool's fixed list of
  Excel's built-in functions; every other name is counted under
  "other";
- the places besides cells that hold a formula or a range, each
  counted: defined names, conditional format formulas, data
  validation formulas, chart series formulas, table and filter
  ranges, pivot sources, hyperlinks' locations, comment and
  drawing anchors, print areas, views' panes and selections,
  `extLst` ranges;
- formulas that call `INDIRECT`, `OFFSET`, `ADDRESS`, `ROW` or
  `COLUMN`, which a text rewrite cannot make whole;
- lexer errors, which must be 0 or each one explained.

The function counts are also Milestone 11's input.

## Acceptance

- Identity: for every formula text in the corpus, in every place
  the survey reads, the joined spans equal the input. The count of
  texts read and the count equal are printed, and they are equal.
- Agreement with the translator: for every shared formula member
  in the corpus, moving the lexer's relative references by the
  member's offset and joining gives the bytes `translated_formula`
  gives. A difference is a finding for planning, not a failure to
  patch around.
- Tests with fictional formulas cover each span kind, each
  qualifier kind, the grid rule at both edges, and each unreadable
  input, on the host and on `i686-unknown-linux-musl`.
- The core is unchanged: the size probe without `refs` gives the
  section bytes of the record that stands (456264). The cost of
  `refs` is measured and recorded.
- No new dependency. `translate.rs` and every shipped call are
  unchanged in this part.
- The privacy gate passes on every record. The survey's record
  holds counts, booleans and built-in function names only.

## Phases

Each phase follows `specs/0001` "Rules for every phase" and
`specs/0051` ruling L: doc commit, dry run, stop report, planning's
word, one logged run, README, one independent check, record commit,
report, STOP.

| Phase | Scope | Status |
|---|---|---|
| P1 | the lexer under `refs` with its tests on both targets; the size record | not started |
| P2 | the survey tool; the identity and agreement runs over the corpus; the survey record | not started |
| Close | the close-out push, carrying 66d6512, 150ccca, 1f19701 and bab1e82 and this part's commits; the branch alone, no tag; the range scan | not started |

Logs: `records/logs/m10p1-p1`, `records/logs/m10p1-p2`,
`records/logs/m10p1-close`.

## Decisions for the maintainer

1. Lexer now, parser later.
   - A (recommended): this milestone builds the reference lexer.
     The expression parser is built with calculation in Milestone
     11, where it is first needed.
   - B: build the full parser now. Repair does not use it, and it
     delays 0.2.0.
2. How a caller gets repair.
   - A (recommended): the feature `refs` adds a per-package switch,
     off by default. With it off, every call behaves as in 0.1.2.
     With it on, insertions, deletions and sheet edits repair
     references. No published behaviour changes under a caller who
     did not ask.
   - B: with `refs` compiled in, repair always happens. A Cargo
     feature turned on by one dependent would then change results
     for another.

## Out of scope

Any repair (parts 2 and 3). Autofit (part 4). Evaluation, operator
precedence and argument structure (Milestone 11). R1C1 text.
Changes to `translate.rs` or to any shipped call.
