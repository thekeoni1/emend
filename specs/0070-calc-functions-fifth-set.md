# 0070: Milestone 12 part 3, functions, fifth set

Status: written 2026-12-18 under Milestone 12's decisions, which
the maintainer approved 2026-12-17 in the planning session (the
list of 89 by name, proof as for 0.3.0). It takes no new
decision. Follows `specs/0069-calc-functions-fourth-set.md`.

Part 3 gives `emend-calc` the last 13 of the 89: financial and
database. After it 141 functions are implemented, the 52 of
0.3.0 and the 89.

## Goal

1. Implement the fifth set, 13 functions.
2. Prove each against the pinned LibreOffice image on a file of
   fictional cases, as parts 1 and 2 did.
3. Measure the size.

Part 3 writes no document sentence and releases nothing. No
sentence about these functions cites Excel before part 4.

## The fifth set

- Financial (8): `PV`, `FV`, `NPV`, `IRR`, `RATE`, `NPER`,
  `IPMT`, `PPMT`.
- Database (5): `DAVERAGE`, `DSUM`, `DCOUNT`, `DMAX`, `DMIN`.

## Rules every phase keeps

- A function follows the rules the 128 follow: the coercion of
  `specs/0062`, the array-argument rule of `specs/0063` ruling
  I, an error argument returned, a refusal under a counted
  class where a rule is not implemented.
- A rule taken from Microsoft's documentation is named as such
  in the design note. A rule that is not documented is a named
  choice: stated by a test, given a tagged case, decided by
  part 4's Excel values.
- `#REF!`, `#NUM!` and the other errors are given only where
  Excel gives them for every workbook. Where the answer depends
  on what emend does not read, the call is refused
  (`specs/0069` ruling G 3).
- No argument makes a function walk or allocate by its size:
  a count of periods or a guess of any size costs a bounded
  number of steps.
- `emend-calc` depends on emend alone and holds no `unsafe`.
  The core is not touched.

## Financial (P1)

The first commit is the carry of `specs/0069` ruling M 1: the
two doc lines of the cases module, rewrapped.

- `PMT` is implemented since 0.3.0. `PV`, `FV`, `NPER`, `IPMT`
  and `PPMT` share its equation and its reading of the rate,
  the periods, the type and the signs; `PMT`'s tests do not
  change. A rate of 0 has its own form in each.
- `IPMT` and `PPMT` take a period from 1 to the number of
  periods and give `#NUM!` outside it. The type (payment at
  the start) changes the first period's interest.
- `NPER` gives `#NUM!` where no number of periods solves the
  equation.
- `NPV` discounts each value from period 1. Its values come
  from arguments and areas in their order; in an area a text,
  a logical and an empty cell are skipped, and an error is
  returned.
- `IRR` and `RATE` iterate. The design note states the method,
  the starting guess, the stop (Excel documents 20 tries and a
  tolerance), and what a run that does not settle gives
  (`#NUM!`). The result must agree with Excel's to the
  comparison's 15 digits where Excel settles; where the method
  could settle on another root than Excel's, the case is a
  named choice. `IRR` needs one positive and one negative
  value or gives `#NUM!`.
- Tests on both targets: each function against values worked
  by the closed form, each error, the rate 0, both types, and
  an identity (`PPMT` plus `IPMT` equals `PMT`; `NPV` at the
  `IRR` is 0).

## Database (P2)

- The five take a database (an area whose first row holds the
  field names), a field and a criteria area (a row of field
  names over one row or more of conditions).
- The field is a name, matched without case, or a column
  number from 1. A name not found and a number outside the
  database give `#VALUE!`.
- A condition is read by the code `SUMIF`'s criteria use: a
  comparison, a text with wildcards, a number. Conditions in
  one row all hold; rows are alternatives. An empty condition
  cell holds for every record. A criteria row that is all
  empty takes every record.
- A criteria area whose header is not a field name is a
  computed criterion in Excel. It is not read: the call is
  refused under a counted class the design note names.
- `DSUM`, `DAVERAGE`, `DMAX` and `DMIN` take the numbers of
  the field in the records that pass; `DCOUNT` counts them.
  `DAVERAGE` with none is `#DIV/0!`. A text or a logical in
  the field is skipped; an error in a record that passes is
  returned.
- The database and the criteria are array places: an area, a
  name or a table reference, and anything else is refused as
  `array_argument`.
- The graph gives an edge to each formula cell of both areas.
- Tests on both targets: each function, each form of
  condition, the two ways to name a field, each error.

## The reference run and the size (P3)

As `specs/0069` P4 and its rulings J to L: a third file of
fictional cases, six at least a function, one tagged case at
least for every named choice, the same generator, route,
comparison and controls. The file's first form carries choice
tags alone; a cause in LibreOffice is tagged after a run has
shown the difference and planning has ruled. An untagged
difference or refusal is a finding for planning.

- A database case needs a table of several rows. The design
  note states how it is planted with the second input row of
  `specs/0069` ruling J 3, or what the tool needs beyond it.
- `IRR` and `RATE` are compared by the comparison's rule of
  15 digits; the note states what an iterated value's last
  digits may do and whether a case needs rounding to compare.
- The counts over the 39 equal the record's rows; no workbook
  calls one of the 13, by the record, and a changed count is a
  finding.
- Size: the two figures of `specs/0068` ruling I 3, at the
  phase's commit, beside part 2's 312200 and 460964.

## Acceptance

- P1 and P2: the tests pass on both targets; the gate passes;
  the core's budget is unchanged.
- P3: no untagged difference or refusal; the table by function
  and the tagged differences in the record; the size with its
  commit.

## How each phase runs

As `specs/0069`: a doc commit (rule GN), a design note, the
code, ONE dry run, a stop report, planning's reading, planning's
word, one logged run, the independent check, the record commit
local, STOP. A failed dry run needs a named fix before another.
A fault in a commit is fixed by a new commit. A word given by
message is handed to the independent check as a file. A message
check runs in its own command before a commit. A record
commit's message lists each file's sha256. The close-out pushes
main with no tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the carry; financial (8) | not started |
| P2 | database (5) | not started |
| P3 | the reference run, the size | not started |
| Close | the close-out push, no tag | not started |

## Out of scope

The documents, the Excel check and the release (part 4).
Functions outside the 89. Computed criteria in the database
functions. Array formulas, which keep their cached values. Any
change to the core.
