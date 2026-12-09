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
| P1 | the lexer under `refs` with its tests on both targets; the size record | DONE 2026-12-08 (doc d049619, code 26f1e66, record 6f9da5e, local) |
| P2 | the survey tool; the identity and agreement runs over the corpus; the survey record | DONE 2026-12-09 (code e4f2ed9 and e64878b, record 4de3225, local) |
| Close | the close-out push, carrying 66d6512, 150ccca, 1f19701 and bab1e82 and this part's commits; the branch alone, no tag; the range scan | DONE and PUSHED 2026-12-09 (5eb9c80; record 2af43ff local) |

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

## Planning ruling A at P1 (2026-12-08)

Given by message before the logged run and written here after the
record commit, so the tree stayed clean for the run. Planning read
`refs.rs` (662 lines) and the driver (sha256 d7d62c6e...) in full,
checked the 30 tools with its own `command -v`, and read dry d1:
90 as expected, 2 not, both the environment line.

1. The public shape is accepted as proposed: the module
   `emend::refs`, `spans`, `Span`, `Kind`, `Reference`, `Form`,
   `Component`, `Axis`, `Qualifier`, `Sheets`, `Unreadable`, public
   and documented, the structs and enums `#[non_exhaustive]`. The
   survey tool and the size probe must call it. Nothing is
   published before 0.2.0, so part 2 may still change it. Part 2
   renames `Sheets::None`, which reads as `Option`'s, to a name
   of its own.
2. `Unreadable` stays a type of its own in this part. How a repair
   surfaces it is part 2's.
3. The nine cases the spec did not name are accepted as coded:
   `#REF!` in a sheet's place is a qualifier; a qualified error
   literal is text with a qualifier; `[1]!Name` names no sheet; a
   qualifier may stand before a function or a structured
   reference; `TRUE` and `FALSE` are text; `'` escapes a byte in a
   structured reference; a leading zero or a fourth letter makes a
   name; a quoted sheet without `!` and a qualifier with nothing
   after it are unreadable; a quoted path form carries no workbook
   index. One limit is recorded for P2's survey to count: a quoted
   qualifier whose path holds `:` and no bracket reads as a sheet
   range.
4. The environment line stands as written. The keepalive task had
   stopped; planning started it. The root's propagation is the
   maintainer's to set. The logged run starts only when both read
   right.
5. `scripts/check.sh` does not compile `refs` in P1, since no
   workspace member enables it; the driver's own steps cover it
   (tests on both targets, clippy and doc in three feature sets,
   `scripts/msrv.sh` with every feature: 1245 + 19 = 1264). From
   P2 the survey tool enables it. `emend-copy` is not changed.
6. The size record is a file `records/size-m10p1-<date>-<sha>` in
   the form of the last one, committed with the record.
7. The earlier phases' target directories are listed and not
   removed. They wait for a cleanup the maintainer names.

## Planning verification of P1's logged run (2026-12-08)

From git, the log and the records, not from the report.

- Doc commit d049619 (parent bab1e82): `CLAUDE.md`, `ROADMAP.md`
  and this spec, each blob's sha256 the one planning printed.
- Code commit 26f1e66 (parent d049619): six files; the feature
  `refs = []`; `lib.rs` gains three lines; `refs.rs`, its tests,
  and the probe `probe-emend-refs-write-xml`. `translate.rs` and
  `Cargo.lock` unchanged.
- Record commit 6f9da5e (parent 26f1e66): four files, each
  sha256 as its message names it. The tree is clean.
- `gate.log` (5742 lines, sha256 f3026c70...): the script's sha256
  is d7d62c6e..., the driver planning read; 92 lines end
  "as-expected", none ends "no"; "FINDING lines: 0"; "script exit
  status: 0". The environment line reads shared and one keepalive.
  The gate's nine steps pass. 19 lexer tests and 564 crate tests
  with `refs` on each target. `scripts/msrv.sh`: 545, 1264, 545,
  1264. The format probe is 989480 and the budget 456264, 2488
  under the ceiling; the `refs` probe is 996300, so `refs` costs
  6820 section bytes. Privacy: 2 commits, 0 findings.
- The independent check answered yes, partly, partly. Its notes:
  the record files are outside the log's scans (the record
  commit's own privacy scan covers them, 0 findings); the size
  record's citations were corrected before the commit, disclosed
  in the README.

P1 is DONE (doc d049619, code 26f1e66, record 6f9da5e, local).

## Planning ruling B before P2 (2026-12-08)

1. The probe's doc comment says the format work runs before the
   lexer; the code lexes first. P2 corrects the comment. The
   probe's bytes do not change, and P2's gate shows the `refs`
   probe still at 996300.
2. P2 adds tests for three edges the check found: a quoted
   qualifier that is a workbook index alone (`'[1]'!Name`), which
   must read as naming no sheet and is corrected to; an index
   with no `!` after it, which stays a structured reference; and
   `XFE:XFE`, one past the last column, which is two names around
   a `:`.
3. A token led by a digit past the grid (`1048577:1048577`) is
   text. Accepted: no identifier starts with a digit.
4. The survey's list of built-in function names is written from
   the function list of ECMA-376 Part 1 (18.17.7), which the
   record names as its source. A name with the `_xlfn.` or
   `_xlws.` prefix is counted under its bare name when that is in
   the list, with a separate count of prefixed uses. Every other
   name is "other".
5. The survey reads the corpus by the ids the existing records
   use, takes the corpus directory from its command line, and
   prints nothing but ids, counts, booleans and listed function
   names. Its record passes the privacy gate.


## Planning ruling C at P2 (2026-12-08)

Given by message before the logged run and written here after the
record commit. Planning read the survey (658 lines), the agreement
test (225 lines) and the driver in full, checked the 30 tools with
its own `command -v`, and read dry d2: 124 as expected, 0 not, 1
FINDING.

1. Ruling B 1 was wrong to expect the `refs` probe at 996300. The
   correction ruling B 2 asked for changes the lexer's code, and
   the probe reads 996220, 80 section bytes less. The driver takes
   996220 as its expected value, a check and no longer a finding,
   and adds a check that the agreement's `sheets_not_read` is 0.
   Nothing else in the driver changes. One dry run follows; if
   it ends all as expected with 0 findings, the logged run goes
   once without another stop. The size record of this phase gives
   the cost of `refs` as 6740.
2. The agreement test inside the crate, reading its directory
   from `EMEND_AGREEMENT_CORPUS` and skipping when it is unset, is
   accepted. `translated_formula` stays `pub(crate)`.
3. The function list was written from memory of the standard's
   clause, with no copy at hand. Accepted for this survey: a
   missing name moves a count to "other" (207 of 6568 calls) and
   changes no identity or agreement result. Milestone 11 checks
   the list against the standard before it chooses its set.
4. Before any code, a `head` of the corpus manifest printed the
   start of one original name into the implementing session's
   output. It reached no file, log, record, test or commit. The
   manifest is read only through a reader that prints ids,
   extensions and sizes.
5. The driver was checked with `bash -n` and the dry runs;
   `shellcheck` is not installed. Accepted.

## Planning verification of P2's logged run (2026-12-09)

From git, the log and the records, not from the report.

- The implementing session closed during dry run d3, in its first
  second; the run was interrupted and its directory is kept. A
  new session ran d4 with the same driver (126 as expected, 0
  findings) and then the logged run, once.
- The driver's sha256 is d885118c...; planning diffed it against
  the d2 copy (d45f4bd7...) and found the two changes of ruling
  C 1 and nothing else.
- Record commit 4de3225 (parent e64878b): six files, each sha256
  as its message names it. The tree is clean.
- `gate.log` (6458 lines, sha256 1a42d07b...): run on e64878b
  with the driver above; 126 lines end "as-expected", none ends
  "no"; "FINDING lines: 0"; "gate log checks all as expected:
  yes".
- Identity: 264910 formula texts read, 264910 equal. Lexer errors
  0. Ruling A 3's count is 0.
- Agreement: 39 workbooks, 541 shared members, 541 agree, 0
  differ, 0 sheets not read.
- Size: the format probe is 989480 and the budget 456264, 2488
  under the ceiling; the `refs` probe is 996220, so `refs` costs
  6740 section bytes.
- The survey's record holds 39 ids, three tab-separated fields a
  line, nothing but ids, keys, counts and listed function names;
  planning checked the shape of every line. Its summary lines
  equal the log's. Privacy: 3 commits, 0 findings.
- The survey output and the agreement lines are committed as
  `.txt`, because the repository ignores and refuses the
  tab-separated extension. Accepted.
- The independent check answered yes, yes, partly. It found that
  the function list's doc comment and the message of e64878b name
  the standard as the list's source, where ruling C 3 records
  that it was written from memory. Ruling D answers it.

P2 is DONE (code e4f2ed9 and e64878b, record 4de3225, local).

## Planning ruling D at the close-out (2026-12-09)

1. The doc comment of `tools/ref-survey/src/functions.rs` is
   corrected to say the list was written from memory of the
   standard's clause and is checked against the standard in
   Milestone 11. A comment-only commit before the close-out's
   pre mode; no probe changes.
2. The message of e64878b stays as it is; this ruling is the
   correction on record.

## Planning ruling E at the close-out (2026-12-09)

Given by message before the logged pre run and written here after
the record commit. Planning read the close-out driver in full (543
lines, sha256 19660655...), checked its 25 tools with its own
`command -v`, and read dry1: 128 as expected, 1 not, 0 findings.

1. Dry1's one "no" was a control whose fixture began with "---";
   `printf` read it as an option and wrote nothing, and the
   inherited "written as meant" check passed on two empty sides.
   The fix (`printf --`, the file required non-empty, the one
   empty fixture written and checked apart) is accepted. Every
   check of the repository passed in dry1.
2. One dry run dry2 of the fixed driver follows; if it ends all
   as expected with 0 findings, the logged pre run goes once
   without another stop.
3. Planning's word for the push of `main` alone (no tag, no
   force) at 5eb9c80 holds if the logged pre run ends all as
   expected. The push also needs the maintainer's authorisation
   typed in the implementing session.

## Planning verification of the close-out (2026-12-09)

From git, the remote, the logs and the records, not from the
report.

- Doc commit 97b1fc2 and ruling D 1's commit 5eb9c80, whose diff
  is doc comment lines of one file.
- `pre.log` (1028 lines, sha256 9c29924e...): the driver's sha256
  is 19660655..., the one planning read; 129 lines end
  "as-expected", none ends "no"; "FINDING lines: 0". The range is
  the 13 commits; 0 of 13 identities differ from 8bc601f's; the
  privacy scan read 13 commits with 0 findings; the gate's nine
  steps pass; the format probe is 989480, the budget 456264 and
  the `refs` probe 996220.
- The maintainer typed the authorisation in the implementing
  session. One push of `main`, no tag, no force. Planning's own
  `git ls-remote` reads `main` at 5eb9c80 and the three tags
  v0.1.0, v0.1.1 and v0.1.2.
- `post.log` (658 lines, sha256 c9545bcd...): 55 lines end
  "as-expected", none ends "no"; "FINDING lines: 0"; the ci run
  48332140727 and the msrv run 48332141016 concluded success;
  privacy 13 commits, 0 findings.
- Record commit 2af43ff (parent 5eb9c80), local: five files under
  `records/logs/m10p1-close`, each sha256 as reported. The tree is
  clean.
- The independent check answered yes, partly, partly. Ruling F
  answers what it left.

Part 1 is DONE and PUSHED (5eb9c80). The record 2af43ff and this
section go with the next push.

## Planning ruling F after the close-out (2026-12-09)

1. The driver's identity reader passed git's output through a
   command substitution, which drops the NUL separators; the log
   holds 16 "ignored null byte" warnings. The hash was over the
   four fields run together. Planning read the driver and missed
   it. The result stands: 13 of 13 equal 8bc601f's, and the
   privacy scan reads the identities itself. The next close-out
   driver pipes git's output straight into the hash and checks
   that its log holds no such warning.
2. The push's output was quoted in the README from the session.
   From the next close-out the push command writes its output to
   a file that the record commit holds.
3. Post mode printed the range's count and did not check it. The
   next driver checks it against the expected number.
4. The function list's doc comment names the clause in its first
   line and says in its second sentence that the list was written
   from memory. Accepted as it reads.
