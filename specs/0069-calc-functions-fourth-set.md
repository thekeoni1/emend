# 0069: Milestone 12 part 2, functions, fourth set

Status: written 2026-12-18 under Milestone 12's decisions, which
the maintainer approved 2026-12-17 in the planning session (the
list of 89 by name, `NOW` by the caller's date and time, proof
as for 0.3.0). It takes no new decision. Follows
`specs/0068-calc-functions-third-set.md`.

Part 2 gives `emend-calc` 31 more of the 89: text, date and
time, and lookup. After it 128 functions are implemented.

## Goal

1. Implement the fourth set, 31 functions.
2. Prove each against the pinned LibreOffice image on a file of
   fictional cases, as part 1's P3 did.
3. Measure the size.

Part 2 writes no document sentence and releases nothing. No
sentence about these functions cites Excel before part 4.

## The fourth set

- Text (14): `CONCATENATE`, `RIGHT`, `MID`, `FIND`, `SEARCH`,
  `SUBSTITUTE`, `REPLACE`, `REPT`, `EXACT`, `PROPER`, `CHAR`,
  `CODE`, `CLEAN`, `T`.
- Date and time (11): `NOW`, `HOUR`, `MINUTE`, `SECOND`, `TIME`,
  `TIMEVALUE`, `DAYS360`, `WORKDAY`, `WEEKNUM`, `YEARFRAC`,
  `DATEDIF`.
- Lookup (6): `HLOOKUP`, `LOOKUP`, `COLUMNS`, `ADDRESS`,
  `INDIRECT`, `HYPERLINK`.

## Rules every phase keeps

- A function follows the rules the 97 follow: the coercion of
  `specs/0062`, the array-argument rule of `specs/0063` ruling
  I, an error argument returned, a refusal under a counted
  class where a rule is not implemented.
- A rule taken from Microsoft's documentation is named as such
  in the design note. A rule that is not documented is a named
  choice: stated by a test, given a tagged case, decided by
  part 4's Excel values.
- A rule that depends on the machine's region or code page is
  not guessed. The forms that mean one thing everywhere are
  read and the rest are refused under a counted class, as
  `specs/0064` decision 3 has it for date texts.
- `emend-calc` depends on emend alone and holds no `unsafe`.
  The core is not touched.

## Text (P1)

The first commit is the carry of `specs/0068` ruling J 1: the
two `SUBTOTAL` tests and the `MODE` case.

- A text argument is the value as `&` writes it, as the seven
  text functions of `specs/0064` read theirs.
- Counting: `RIGHT`, `MID`, `REPLACE` and the positions `FIND`
  and `SEARCH` take and give count characters as `LEFT` does.
  For a character outside the basic plane that is a named
  choice.
- `FIND` matches case and takes no wildcard. `SEARCH` ignores
  case and takes `?`, `*` and `~`. Both take a start position
  and give `#VALUE!` when nothing is found or the start is out
  of range.
- `SUBSTITUTE` replaces every occurrence, or the one its fourth
  argument names. `REPLACE` works by position and length.
- `REPT` gives `#VALUE!` for a negative count and for a result
  longer than 32767 characters.
- `EXACT` compares case. `PROPER` puts the first letter after
  any character that is no letter in upper case and the rest in
  lower case.
- `CHAR` and `CODE` depend on the machine's code page above
  127. From 1 to 127 they are ASCII. The design note proposes
  the rule above 127 and it is a named choice.
- `CLEAN` removes the characters 0 to 31. `T` gives a text as
  it is, the empty text for any other value, and an error as
  itself.
- `CONCATENATE` joins its arguments as `&` does.
- Tests on both targets: each function, each argument rule,
  each error it returns.

## Date and time (P2)

- `NOW` takes the caller's date and time, whole. `TODAY` keeps
  taking its date alone. Without a date given `NOW` is refused
  under `TODAY`'s class. A formula that calls `NOW` is fed by
  every edit, as one that calls `TODAY` is, and leaves the list
  of functions that keep a formula.
- `HOUR`, `MINUTE` and `SECOND` read the fraction of a serial
  number. The design note states the rounding at a second's
  edge; it is a named choice.
- `TIME` takes hours, minutes and seconds outside their ranges
  and rolls them over; its result is below 1.
- `TIMEVALUE` reads the time forms that mean one time
  everywhere, with or without a date before them, and refuses
  the rest under the date reader's class.
- `DAYS360` takes both methods. `WORKDAY` takes the optional
  holidays as `NETWORKDAYS` does. `WEEKNUM` takes the return
  types 1, 2, 11 to 17 and 21.
- `YEARFRAC` takes the bases 0 to 4. Basis 1 has no documented
  formula; the design note states the one it uses and it is a
  named choice.
- `DATEDIF` takes the units Y, M, D, MD, YM and YD and gives
  `#NUM!` when the start is after the end. MD and YD are named
  choices.
- Tests on both targets, the two date systems included.

## Lookup (P3)

- `HLOOKUP` is `VLOOKUP` across rows and shares its code;
  `VLOOKUP`'s tests do not change.
- `LOOKUP` takes the vector form and the array form, matches
  as an approximate `MATCH` does, and gives `#N/A` below the
  first value.
- `COLUMNS` is `ROWS` across columns.
- `ADDRESS` gives the reference's text for its row, column,
  kind of reference (1 to 4), style (A1 or R1C1) and sheet
  name, quoted as emend's writer quotes a sheet name.
- `HYPERLINK` gives its second argument, or its first when
  there is one alone. It follows no link.
- `INDIRECT` reads a text as a reference in the A1 style: a
  cell, an area, a sheet-qualified one, a defined name. It
  takes the lexer's and the parser's reading of that text and
  no other. The R1C1 style, a reference into another workbook
  and a text that reads as no reference are `#REF!` or a
  counted refusal, as the design note proposes.
- The graph cannot see what `INDIRECT` reads. It is treated as
  `OFFSET` is: a formula that calls it is fed by every edit,
  and a cell it reaches that is not yet computed is refused as
  `OFFSET`'s is. `INDIRECT` leaves the list of functions that
  keep a formula. The design note states each place `OFFSET`'s
  treatment is used and how `INDIRECT` joins it.
- Tests on both targets; the recalculation tests cover a
  formula fed through `INDIRECT`.

## The reference run and the size (P4)

As `specs/0068` P3 and its rulings G and H: a second file of
fictional cases, at least five a function for the 31, one
tagged case at least for every named choice, the same
generator, route, comparison and controls, and tags by cause
for the differences LibreOffice is known to have. An untagged
difference or refusal is a finding for planning.

- `NOW` and `TODAY` cases are given one fixed, fictional date
  and time on both sides; the design note states how
  LibreOffice is given it, or that such cases are compared by
  their parts alone.
- The counts over the 39 with no date given equal the record's
  rows. With `INDIRECT` and `NOW` no longer keeping a formula,
  a changed count is expected only in cells that call them; the
  run names each changed key and its count before and after.
- Size: the two figures of `specs/0068` ruling I 3, at the
  phase's commit.

## Acceptance

- P1 to P3: the tests pass on both targets; the gate passes;
  the core's budget is unchanged.
- P4: no untagged difference or refusal; the table by function
  and the tagged differences in the record; the size with its
  commit.

## How each phase runs

As `specs/0068`: a doc commit (rule GN), a design note, the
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
| P1 | the carry; text (14) | not started |
| P2 | date and time (11) | not started |
| P3 | lookup (6) | not started |
| P4 | the reference run, the size | not started |
| Close | the close-out push, no tag | not started |

## Out of scope

The last 13 of the 89 (part 3). The documents, the Excel check
and the release (part 4). Functions outside the standard's
list. Array formulas, which keep their cached values. Any
change to the core.
