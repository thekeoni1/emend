# 0061: Milestone 11 part 1, the calculation survey and the parser

Status: APPROVED 2026-12-12 (the maintainer, in the planning
session: "agree", decisions 1 to 3 A). Follows `specs/0060`.

Milestone 11 builds `emend-calc`, a crate that evaluates formulas
and recalculates a workbook after an edit (`ROADMAP.md`,
Milestone 11, decisions of 2026-12-12). Part 1 measures what the
corpus formulas need and builds the parser every later part
stands on. It evaluates nothing.

## Goal

1. A survey over the corpus says, per workbook and in total, what
   each formula needs to be evaluated and whether Excel stored a
   value to compare with.
2. `emend-calc` exists in the workspace with an expression parser
   on emend's reference lexer. Every corpus formula parses, or is
   refused under a counted class.
3. emend itself changes only if the parser needs something the
   lexer does not give, and then by a ruling.

## Decisions (the maintainer, 2026-12-12: 1 A, 2 A, 3 A)

1. Where the parser lives. A (recommended): in `emend-calc`, on
   `emend::refs::spans` with emend's `refs` feature. emend gains
   no code and the core's budget does not move. B: in emend
   behind a new feature, so a consumer can parse without the
   calculation crate.
2. The parser's proof over the corpus. A (recommended): the tree
   printed back equals the formula's text byte for byte, for
   every corpus formula the lexer reads, as the lexer's own
   identity round trip did. B: the formula parses, and nothing is
   said of printing.
3. What a formula outside the grammar does. A (recommended): the
   parser returns a refusal with a class; the survey counts each
   class; no formula panics. A class with more than a handful of
   corpus formulas is brought back to the maintainer before part
   2.

## The survey (P1)

A tool in the workspace, `tools/calc-survey`, reads each corpus
workbook through emend and prints ids, keys, counts, booleans and
listed function names only (`specs/0054`, the survey's printing
rule). No formula text, sheet name, defined name or cell value is
printed.

Per workbook and in total it counts formulas by:

- what they hold: operators alone; listed functions; a name
  outside the standard's function list; a defined name; a table
  reference; a reference to another sheet; a reference to
  another workbook; an array formula; a shared formula's member;
- the cached value beside them: a number, a text, a boolean, an
  error, or none;
- a volatile function among the 53 (`TODAY`, `OFFSET` and any
  other the list holds);
- the operators and literal kinds used, each by count;
- nesting depth and argument count, as a largest value and a
  distribution in fixed bands;
- the cells a formula reads: a count of references, and the
  largest area by cell count.

The record states, from those counts, how many formulas part 2
(no function), parts 3 and 4 (listed functions) and part 5
(names, tables, shared members) can first be compared with their
cached values.

## The parser (P2)

- `crates/emend-calc`: a workspace member, `publish = false`
  until part 6, edition and MSRV as emend's, depending on emend
  (feature `refs`) and on nothing else. No `unsafe`.
- The grammar: numbers, texts, booleans, error values, array
  constants; the arithmetic, comparison, concatenation and
  percent operators with Excel's precedence and associativity;
  unary plus and minus; the range, union and intersection
  operators; function calls with empty arguments kept; cell,
  area, row, column, sheet-qualified and table references as the
  lexer gives them; names.
- The tree keeps each token's place in the text, so it can be
  printed back (decision 2) and so an error names a position.
- Depth is bounded: a formula nested deeper than a stated limit
  is refused under its own class. The static 32-bit target has a
  small stack.
- Tests on both targets: precedence and associativity cases, one
  per operator pair that differs; each refusal class; the
  print-back identity over a generated set.
- The corpus proof: every formula text the lexer reads is parsed;
  the log prints formulas read, parsed, printed back equal, and
  refused by class. Unequal is a FINDING and a stop.
- Size: `emend-calc`'s cost is measured by a probe of its own in
  part 2, when it first evaluates. Part 1 prints the parser's
  section bytes for information and sets no ceiling.

## Acceptance

- The survey record committed; its totals agree with Milestone
  10 part 1's survey where the two count the same thing (cell
  formulas 262987, function calls 6568).
- The parser's corpus proof: 0 unequal; every refusal counted
  under a class.
- The gate passes on both targets with the new member; the core's
  budget figure unchanged; the root lock file gains
  `emend-calc` and no other package.

## How each phase runs

As `specs/0060`'s phases ran: a doc commit (rule GN), the code,
one dry run, planning's word, one logged run, an independent
check, the record commit, local. The corpus is private: a log
names workbooks by id and prints counts, booleans and listed
function names only.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the survey tool and its record | not started |
| P2 | the crate, the parser, its tests and corpus proof | not started |
| Close | the close-out push | not started |

## Out of scope

Evaluation of anything. The dependency graph. A published
release. Any change to emend's public API without a ruling.
