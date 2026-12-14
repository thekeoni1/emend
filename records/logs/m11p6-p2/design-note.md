# Milestone 11 part 6 P2: design note (draft for planning's ruling)

specs/0066, "P2: the brief's points", item 2; rulings A and B. Written at
HEAD 9e035ae (the P2 doc commit). No code is written before the ruling.

Read for it: tools/excel-set (Milestone 10's generator, 1091 lines),
scripts/excel-check-open.ps1 (301 lines), scripts/excel-check-compare.py
and its test, records/excel-check-template.md, the public interface of
emend-calc (`recalculate`, `To`, `Edit`, `Report`, `Class`, `Flag`; the
modules `eval`, `graph`, `parser`, `recalc`, `value` are public) and the
package calls of emend the inputs need.

## 1. How the generator holds the cases and gets emend-calc's values

### The case table

`tools/excel-set` gains a module for Milestone 11 (the Milestone 10 set
stays as it is, behind its own subcommand, so its tests keep passing).
One table in the tool, one row per case:

- `id`: the list item and a letter, `F7a`, `R11b`, `R79c`;
- `rule`: the rule in one sentence (ruling B 4), R59, R60 and R85
  included;
- `file`: the workbook it goes in (point 3 below);
- `sheet` and `cell`: where the formula is; the cells it reads with
  their values (numbers, texts, booleans, empty, or formulas);
- `formula`: the text, as the list gives it;
- `edit`: none, or the edits of a recalculation case;
- `today`: whether the case reads the date (TODAY or a day-month text);
- `group`: function, control, rule, recalculation, eye (A 3), alone
  (A 4).

The cases of an F item are its head case and its unit tests' cases
(ruling A 1). P2 copies those test cases into the table by hand from the
test files, each row citing its test by name; a test that needs a
caller the set cannot build (a hand-made `Cells`) is listed as not
carried, with its reason, in the stop report. X3's unmarked rules join
the function sheets (A 2). B 5's three clauses become cases of R3, R10
and R12.

### The value emend-calc gives (a cell no edit feeds)

Proposal: through the public call, as a release would be used.

- Step 1, the input. Every case formula is written with a sentinel
  cached value (point 2). Values and reading cells are written as
  they are.
- Step 2, emend's output. The generator opens the input and calls
  `recalculate` once per workbook with one edit per case formula: the
  cell set to its own formula text (`To::Formula`). An edited formula
  is fed (ruling M 5), so every case cell is evaluated, written or
  reported kept. `today` is a fixed date of the generator's (every
  case that reads it is written so the answer does not depend on the
  day, specs/0064 decision 2 and 0066 P2).
- The results file `results-emend.txt` is written from the `Report`
  of that same run: for each listed cell, the written value, or
  `kept` with the class (`refused:<class>`, `kept:<reason>`, `stale`,
  `unwritable`), and the flag per workbook.

Why not the evaluator directly (`eval::evaluate` with a `Cells` of the
tool's, or `graph::run` as calc-survey's `--whole` does): both are
public modules but not the call 0.3.0 documents (specs/0065 decision
2). Going through `recalculate` checks what a user calls, and its
`Report` gives the refusal class each A 8 case needs. The one cost: a
case formula that emend will not let an edit set (a cell of a shared,
array or data table formula) cannot be fed this way. Those cases (R42's
shared members, any array case) are recalculation cases instead: the
edit goes to an input cell they read, as the list writes them.

A recalculation case (group 3 of the spec, and R42, R77, R78, R80 to
R83) is the same call with the case's own edits.

## 2. What each input holds as cached values

- Function, control and rule cases: each case formula caches the text
  `not computed` (a sentinel no case gives; the generator asserts that
  no value in `results-emend.txt` equals it). No input ever holds a
  value emend-calc computed for a case cell.
- Recalculation cases: the input must hold its formulas' values before
  the edit, since a cell the edit does not feed is read as cached
  (specs/0065 V 7). The generator makes those caches in a first pass:
  the sentinel input, `recalculate` with every formula set to its own
  text and no other edit, written; that is the input. The case's edit
  is then made on it for emend's output.
- Why this cannot make Excel's answer look like emend's: the opener's
  Excel mode opens the input, sets calculation automatic and calls
  `CalculateFullRebuild` before it reads anything, so every value it
  reads is one Excel computed. The comparison classes a cell whose
  Excel value is the sentinel `not_calculated` (an instrument fault,
  a gate). For a recalculation input, whose caches are emend-calc's
  pre-edit values, Excel mode reads each listed cell twice: after the
  full calculation and before the edit (`pre`), and after the edit
  (`post`). `post` is compared; `pre` against the input's caches shows
  whether a difference after the edit comes from a pre-edit value (the
  V 7 situation), counted apart and gating nothing.

## 3. The files

| Workbook | Holds | Rulings |
|---|---|---|
| `functions.xlsx` | a sheet per F item (28), each with its head case and its unit tests' cases; a sheet `controls` with one plain call of each of the 24 proven functions | spec group 1, A 1 |
| `functions-1904.xlsx` | the cases that need the 1904 system (R44 and the date tests in that system) | date system is per workbook |
| `rules.xlsx` | a sheet per R item, R1 to R87, but those below | spec group 2 |
| `names-tables.xlsx` | R63 to R76 (names with scopes, tables), and R41's merged range on a second sheet | names and tables are workbook-wide |
| `rules-filter.xlsx` | R42's SUBTOTAL cases (a filter with a criterion, a row hidden by hand) | one autoFilter per sheet |
| `eye-<id>.xlsx`, one each | R9, R38c, R68, R86 =#FOO!, R86 =1E999 | A 3, B 2 |
| `alone-<id>.xlsx`, one each | R79c, R79d, R79f, R82, R83 | A 4 |
| `recalc-<name>.xlsx`, one each | a chain, a defined name, a table reference, a shared formula (R42), R77, R78, R80, R81, a formula that cannot be evaluated (flag set), a formula with no cached value, the other R79 cases | spec group 3; one edit set and one flag per workbook |

A sheet per item keeps each item's cells at the addresses the list
gives (B2, D1, A:A and so on); no case formula is moved. A case's
formula cell goes where the list places it, else in column Z of its
item's sheet.

Inputs are built through emend's calls (`set_cell`, `add_defined_name`,
`add_table`, `merge_cells`, `set_auto_filter`, `set_row_hidden`). What
emend has no call for is one recorded part substitution, as Milestone
10's ruling C 1 allowed: the 1904 flag in the workbook part, a shared
formula and the autoFilter's criterion in the sheet part, the
calculation chain of R83 (`add_part`), and R68's table with no data
row. Each substitution is named in the manifest's `built` column.

The stage: `<corpus>/work/excel-check-m11-<utc-date>/` with `files/`,
`manifest.tsv`, `edits.tsv`, `results-emend.txt`, `checklist.txt`, the
opener and the comparison, and its zip beside it; the driver prints the
zip's byte count and sha256.

## 4. The opener's change, mode by mode

A numbered change to `scripts/excel-check-open.ps1`; the Milestone 10
modes `open`, `read` and `excel` keep their behaviour for the old
manifest. The new manifest names the set (`set m11` in a first comment
line) and the modes for it are `read11` and `excel11`.

Common to both:

- Values are read through `Value2` (no currency or date conversion,
  not the region's) and formulas through `Formula` (English names,
  A1, not the region's) and `Formula2`. Numbers are written with
  `ToString("G17", InvariantCulture)`, which always reads back as the
  same double ("R" has known faults in .NET Framework). An error is
  `Value2`'s integer; its low 16 bits name it (2007 #DIV/0!, 2042 #N/A,
  2029 #NAME?, 2000 #NULL!, 2036 #NUM!, 2023 #REF!, 2015 #VALUE!, and
  the newer codes #SPILL!, #CALC!, #GETTING_DATA, #FIELD!, #BLOCKED!,
  #CONNECT!, #UNKNOWN!, by their documented numbers). A boolean is
  `TRUE` or `FALSE`, an empty cell empty. Each value carries its kind:
  `n`, `s`, `b`, `e`, `empty`.
- Texts are written in ASCII with `\uXXXX` for each UTF-16 unit
  outside printable ASCII and `\\` for a backslash (the set holds
  U+1F600, U+00DF and tabs; the results file stays ASCII as Milestone
  10's).
- A machine section `machine.txt` (ruling A 6): `Application.Version`,
  `Application.Build`, `OperatingSystem`, the Windows culture and
  system locale (`Get-Culture`, `Get-WinSystemLocale`),
  `International(xlDecimalSeparator)` and `(xlListSeparator)`,
  `Iteration` (must be false) and the calculation mode found.
- Each workbook opens visible, alerts on, read-only, links not
  updated, and closes without saving, as now. Nothing is saved.

`read11` (emend's outputs): before the first file, a blank workbook is
added and `Calculation` set to manual, so that opening an output does
not calculate it (an older `calcId` makes Excel recalculate on open in
automatic mode). It reads each listed cell's value and kind, `Formula`,
`Formula2`, `HasArray` and `HasSpill`: what Excel shows for emend's
output before it calculates, which the spec records and does not gate.
Whether manual mode holds Excel from calculating on open is planning's
reading of Excel to be proved by the first round; `machine.txt` records
the mode.

`excel11` (the inputs): `Calculation` automatic, the input opened,
`CalculateFullRebuild`, then for a recalculation case the `pre` read,
the edits of `edits.tsv` (a value through `Value2`, a formula through
`Formula`, which keeps the older reading, ruling A 7), and the `post`
read. Each read writes value, kind, `Formula`, `Formula2`, `HasArray`
and `HasSpill`, so a formula Excel took as an array formula is seen.

The cycle warning (A 4): each file that holds a cycle is alone. For
those files the opener sets `DisplayAlerts` false around the open and
the calculation, and records each sheet's `CircularReference` address
(a script-readable sign that Excel found the cycle). If the warning
still shows (it is not certain that `DisplayAlerts` holds it), the
maintainer answers it and the checklist line for that file records
what was shown; its values are then read as they stand. Repair
prompts stay as now: the run stops at that file, the maintainer
answers, and the checklist records it. An `eye-*` file that prompts or
will not open is recorded and gates nothing (A 3).

## 5. The comparison's change and its controls

`scripts/excel-check-compare.py` gains a set-11 mode; the Milestone 10
mode is unchanged. It reads `results-emend.txt` and
`results-excel11.txt` (and `results-read11.txt`, recorded only) and
writes one row per listed cell with one class:

- `same_double`, `digits_15` (equal to 15 significant digits, the rule
  of specs/0062 decision 1), `same` (text, boolean, error, empty, by
  value and kind): agree;
- `differ_value`, `differ_kind`: gate (spec, P3);
- `missing`: a listed cell absent from either file: gate;
- `array`: Excel took the cell as an array formula (`HasArray` or
  `HasSpill`, or `Formula2` without the `@` that `Formula` implies):
  apart, no agreement (A 7);
- `refused`: emend-calc refused by a ruling; Excel's value recorded
  beside it, no gate (A 8, B 1);
- `not_calculated`: Excel's value is the sentinel: gate (the instrument
  is in doubt);
- `control_differ`: a control cell of a proven function that differs:
  gate, and the round stops (spec, P3);
- `recalc_differ`: a recalculation case whose `post` value differs from
  emend's output: gate;
- recorded, gating nothing: a difference in the formula text alone;
  the `read11` values; `pre` differences; each counted by cause.

Controls, each in the tool's unit test and in the driver's run over the
generated `results-emend.txt` with a planted copy as Excel's: a value
moved in its 14th significant digit (caught `differ_value`), a value
moved in its 16th (agrees as `digits_15`), a number turned into its
text (`differ_kind`), a line removed (`missing`), a line marked
`HasSpill` (`array`), a control cell changed (`control_differ`, the
round stops), a cell left at the sentinel (`not_calculated`). Each must
be caught as named or the driver counts a "no".

## 6. What can be checked here and what only the maintainer's run shows

Here (no Excel, no Windows, no PowerShell on this machine):

- the generator builds and its tests pass on the host and on
  `i686-unknown-linux-musl`; it generates the set twice and the two are
  byte-equal;
- every generated file opens in LibreOffice by the pinned image with no
  network (a file of the A 3 group that LibreOffice refuses is recorded,
  no finding);
- for information only, LibreOffice's recalculation of the inputs
  against `results-emend.txt`, through the P4b harness's reading: it
  can find a generator fault before the carry; it proves nothing about
  Excel and gates nothing;
- the comparison's mode and its seven controls; the manifest,
  `edits.tsv` and the results file's format by a test that reads them
  back;
- the opener's text: ASCII, its new modes named, and a check by the
  driver that every manifest `edit` form has a branch in the script
  (by grep). Its syntax cannot be parsed here, since PowerShell is not
  installed; installing it is a system change and is not proposed.

Only the maintainer's run shows: whether the opener runs at all
(syntax, COM); the repair prompts; whether manual calculation holds
Excel at open; whether `DisplayAlerts` holds the cycle warning; every
Excel value. The by-hand fallback of the template stands for a step a
script fails, recorded, no finding against emend.

## Open for planning

1. The public call as the instrument (point 1) against the evaluator
   or `graph::run` directly.
2. The sentinel text `not computed` and the first pass for
   recalculation inputs (point 2).
3. A sheet per item, and the file table (point 3).
4. New opener modes `read11` and `excel11` beside the old ones, rather
   than changing the old ones.
5. LibreOffice's values as information only (point 6).
6. Unit-test cases copied into the table by hand, each citing its test
   (A 1); a count of the cases not carried goes in the stop report.
