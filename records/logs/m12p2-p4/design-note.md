# specs/0069 P4 design note: the reference run and the size

Implementing session, 2026-12-18. At HEAD f889914 (P4's carry, local).
No P4 code and no cases file written. Authority: specs/0069 at 93e10e1
(sha256 ce783400...), its "The reference run and the size (P4)" section
and ruling I 6 and 7; specs/0068 P3 as it ran (records/logs/m12p1-p3)
and its rulings G to J. Paths are repo-relative; <phase> is
<build>/m12p2-p4.

## 1. The cases file and its counts (ruling I 6, first point)

`tools/calc-survey/cases/0069.txt`, beside 0068.txt and in its form:
ASCII, one case a line, five fields separated by tabs (id, function,
formula, inputs, tag), `$1` to `$9` the case's own input cells from
column C of its row, the tag list in a `# tags:` header line, the two
controls `ctl-1` and `ctl-2` first. Every text, name and number in it is
made up for it (ruling I 7); nothing comes from a corpus workbook.

The tool reads any case file by its path already (`--cases-write`,
`--cases-plant`, `--cases-compare`); only its unit test is bound to
0068.txt. A second test reads 0069.txt and checks it parses, the ids
are unique, each of the 31 has five cases or more, every function field
is one of the 31 or `control` or `MODE` (section 4), and each tag of the
header has a case.

The counts I plan, at least five each (the file is written after the
word, so these are the plan, not a count of a file):

| Function | Cases | Function | Cases | Function | Cases |
|---|---|---|---|---|---|
| CONCATENATE | 7 | NOW | 6 | HLOOKUP | 9 |
| RIGHT | 8 | HOUR | 8 | LOOKUP | 12 |
| MID | 9 | MINUTE | 7 | COLUMNS | 6 |
| FIND | 10 | SECOND | 8 | ADDRESS | 14 |
| SEARCH | 12 | TIME | 8 | HYPERLINK | 6 |
| SUBSTITUTE | 10 | TIMEVALUE | 10 | INDIRECT | 14 |
| REPLACE | 10 | DAYS360 | 9 | | |
| REPT | 8 | WORKDAY | 10 | | |
| EXACT | 7 | WEEKNUM | 12 | | |
| PROPER | 7 | YEARFRAC | 12 | | |
| CHAR | 7 | DATEDIF | 12 | | |
| CODE | 7 | | | | |
| CLEAN | 6 | | | | |
| T | 7 | | | | |

Text 115, date and time 102, lookup 61: 278, with the MODE case and the
two controls 281 case lines. The driver checks the written count against
the file's case lines, as 0068's did. Beyond the tagged cases of section
2, each function's cases take each argument rule (a number, a boolean,
an empty cell, a numeric text, another text, an error, by reference and
written) where the function has a one-value place, each error the notes
name, and the order of two arguments' errors.

## 2. A tagged case for each named choice (ruling I 6, second point)

One tag a case; at least one case a tag. Tags name the ruling that
accepted or changed the choice, as 0068's do.

P1's note (ruling A accepted its 11 choices; A 4 changed 3):
- `A1-astral`: RIGHT, MID, REPLACE, FIND and SEARCH over a text holding
  a character outside the basic plane, one case each (section 7).
- `A4-empty-find`: FIND and SEARCH with an empty `find`: both texts
  empty (1), a start of length plus 1 (4 in "abc"), a start of length
  plus 2 (#VALUE!).
- `A5-length`: CONCATENATE past 32767 (cut, read by LEN), SUBSTITUTE
  and REPLACE past 32767 (#VALUE!), SUBSTITUTE at exactly 32767 (by
  LEN, ruling C 3).
- `A3-search-wildcard`: SEARCH's `~` before a character that is no
  wildcard, a leading `*`, the dotted capital I (section 7).
- `A6-substitute`: an empty `old`, an instance past the last, an
  instance below 1.
- `A6-replace`: a start past the length, a count past the end, a start
  of 0.5, its errors.
- `A6-rept-empty`: REPT of the empty text with a count of 1E308.
- `A6-exact-kinds`: EXACT of a number and of a boolean against its
  text.
- `A6-proper`: PROPER outside ASCII (section 7) and after an
  apostrophe.
- `A2-code-page`: CHAR(200) and CODE of a text starting with U+00E9,
  refused (section 5).
- `A6-t-error`: T of an error.
- C 2, CODE of a text starting with U+0000, has no case: XML 1.0
  cannot hold U+0000 in a cell, so neither side can be given it. It
  stays stated by its unit test. I note it as a limit, not a tag.

P2's note (ruling D accepted its 11 choices; D 3 changed 6):
- `D1-hms-round`: HOUR, MINUTE and SECOND at half a second (written as
  a serial) and a serial under half a second below a whole day.
- `D2-time-text`: HOUR("10:30"), refused (section 5).
- `D3-negative-time`: TIME(-1,120,0) and TIME(0,-1,3600).
- `D4-timevalue`: TIMEVALUE's forms read; "24:00" refused (section 5);
  "10:60" as #VALUE!.
- `D5-days360-feb`: DAYS360 U.S. with an end on February's last day.
- `D3-out-of-range`: DAYS360, DATEDIF and YEARFRAC with a serial out of
  range, #NUM! (YEARFRAC's is ruling D 3's change).
- `D7-workday`: WORKDAY with 0 days, from a Saturday, a negative count,
  a boolean days argument.
- `D8-weeknum-1900`: WEEKNUM before 1 March 1900.
- `E5-weeknum-21-1900`: WEEKNUM(1,21), #NUM!.
- `F3-weeknum-empty`: WEEKNUM($1,) with the type written empty, #NUM!.
- `D9-yearfrac`: an end before the start (not negative), basis 0 with
  both dates at February's end, basis 1.
- `D10-datedif`: MD with a negative result, YD across 29 February, the
  unit "md" in lower case, an unknown unit.
- `D11-now-no-date`: NOW() with no date given, refused (sections 5 and
  6).

P3's note (ruling G accepted its choices, marked [C] there; G 3
changed INDIRECT's; H 2 and 3 accepted the rest):
- `G1-lookup-short`: LOOKUP's result vector shorter than the position.
- `G1-lookup-shape`: LOOKUP's array form wider than tall, and taller
  than wide (section 8).
- `G1-address-quote`: ADDRESS's sheet text with `.`, a text that reads
  as a cell, TRUE, an apostrophe, the empty text, `[Book1]`.
- `G1-hyperlink-empty`: HYPERLINK with an empty cell as its second
  argument (0).
- `G3-indirect-ref`: INDIRECT of a name the workbook does not define, a
  number, a text that is no reference form, a range of sheets: #REF!.
- `G3-indirect-refused`: INDIRECT into another workbook and into a sheet
  the workbook does not hold, refused as `cell_refused` (section 5).
- `G4-r1c1`: INDIRECT(text,FALSE), refused as `reference_style_not_read`.
- `H2-indirect-self`: a cell that reads itself through INDIRECT,
  refused as `cycle` (section 5). The two-cell cycle of ruling H 2
  needs a second formula cell, which a case's row does not hold (its
  inputs are values); it stays stated by its unit test.
- `H3-indirect-union`: INDIRECT of "C1,D1" and of an intersection,
  refused as the written operators are.
- `H3-indirect-a1-text`: INDIRECT's second argument as the text "TRUE"
  and as an empty cell (the latter refused, `G4-r1c1`'s class, tagged
  here).
- H 3's table name has no case: the generated workbook holds no table.
  Its unit test states it.

`MODE` (section 4): `A6-mode-equality`, 0068's tag.

## 3. The expected tags from LibreOffice, by cause (ruling I 6, fourth point)

From 0068 P3's nine (ruling H 4 there), those whose cause can reach the
31:
- `LO-error-kind`: LibreOffice's #VALUE! where the documented error is
  #NUM!. Expected in the date functions' #NUM! cases (DAYS360, DATEDIF,
  YEARFRAC out of range, WEEKNUM's unknown type, DATEDIF start after
  end), as LN and SQRT gave it in 0068. Each such case is tagged by
  its own choice where it has one, else `LO-error-kind`.
- `LO-empty-text-cell`: a cell holding the empty text, read by
  LibreOffice as empty. Expected where T, EXACT or LEN-wrapped text
  cases read a `""` input; I keep `""` inputs to the cases that state
  it, tagged so.
- `LO-direct-argument` and `LO-boolean-cell`: aggregate rules, not
  expected; the 31 take no number lists.
- The others (`LO-direct-text`, `LO-power-zero`, `H4-mode-ties`,
  `J7-small-k`, `H4-iseven-text-empty`) do not reach the 31.

New causes I expect, each with its reason, decided by the dry run:
- `LO-address-sheet`: LibreOffice's help gives ADDRESS's sheet part in
  its own syntax (`Sheet2.A$1`); in a workbook read from xlsx it may
  write `!` or `.`. Every ADDRESS case with a sheet text may differ.
- `LO-indirect-sheet`: LibreOffice's INDIRECT may not read `Sheet1!C5`
  in its default string-reference syntax. Every sheet-qualified INDIRECT
  case may differ.
- `LO-r1c1`: LibreOffice reads INDIRECT's R1C1 text, which emend
  refuses; already tagged `G4-r1c1` by its choice.
- `LO-refused-sheet`: LibreOffice gives #REF! for a sheet not held and
  for another workbook, which emend refuses; already tagged
  `G3-indirect-refused`.
- `LO-yearfrac-basis1`, `LO-datedif-md`: LibreOffice's own formulas for
  YEARFRAC basis 1 and DATEDIF MD; already tagged by `D9-yearfrac` and
  `D10-datedif`.

A case I tag in the file is listed, not decided; a difference or
refusal with no tag is a FINDING and a stop, as 0068's dry run 1 found
53 and ruling H tagged them. I tag in the file only what a ruling or a
choice names, and the two new causes above only if planning rules so
before the dry run; otherwise they show as findings with their values.

## 4. The MODE case of specs/0068 ruling J 1 (ruling I 6, third point)

P1's carry (4fbb582) added J 1's MODE as a unit test only; the
reference file never held it. P4's file does, as `mode-7`, function
`MODE` (beside the 31, as 0068's test admits SUBTOTAL):

    mode-7  MODE  MODE($1:$7)  0.30000000000000004|0.30000000000000004|0.3|0.3|1|1|1  A6-mode-equality

Compared exactly, 1 is taken most often (emend-calc, `MODE` compares
doubles exactly); compared as printed, 0.3 is taken four times. It
finds a repeat on both sides with no tie and no error, which mode-4 did
not. The inputs are written by Rust's shortest round-trip form, so
LibreOffice reads the same doubles.

## 5. A case emend refuses (ruling I 6, fifth point)

As 0068's tool has it: emend-calc's side keeps the cell; `--cases-compare`
prints a `refused` line (id, function, tag, class, LibreOffice's value)
and counts it refused, and refused untagged. A refused case with a tag
is listed; one without is a FINDING. The refusals the file holds, each
tagged by its choice: `code_page_not_read` (A2-code-page, 2 cases),
`date_text_not_read` (D2-time-text, D4-timevalue's "24:00"),
`reference_style_not_read` (G4-r1c1, H3-indirect-a1-text's empty cell),
`today_not_given` (D11-now-no-date), `cell_refused` (G3-indirect-
refused), `union_operator` and `intersection_operator`
(H3-indirect-union), `cycle` (H2-indirect-self). LibreOffice gives a
value or an error for each; the line prints it.

## 6. NOW and TODAY (ruling D 6, I 6 sixth point): a tool change

Today `--cases-compare` calls `recalculate` with no date, so every NOW
and TODAY case would be refused. Proposed change, in `cases.rs` alone:
- emend-calc is given one fixed, fictional date and time:
  2027-03-09 14:25:36.000, a constant in `cases.rs` that the compare
  prints in a `summary` line.
- The cases tagged `D11-now-no-date` are taken from a second
  `recalculate` over the same generated workbook with no date; every
  other case from the first. Two recalculations of about 300 cells.
- LibreOffice's clock is not set (ruling D 6). The NOW and TODAY cases
  give one value on both sides whatever the date: `INT(NOW())-TODAY()`
  (0), `NOW()>=TODAY()` (TRUE), `NOW()-TODAY()<1` (TRUE),
  `ISNUMBER(NOW())`, `HOUR(NOW())<24`, and `D11-now-no-date`'s NOW()
  (refused by emend, a number from LibreOffice, listed). LibreOffice
  computes NOW and TODAY in one recalculation; only a run that crosses
  midnight between them could change the first, and the copy is made
  once.
- No other date function's case calls NOW or TODAY; they use DATE and
  TIME literals.

Alternative, if planning prefers no second pass: no `D11-now-no-date`
case, the refusal left to its unit test.

## 7. Characters outside ASCII: a tool change

The file is ASCII. A1-astral, the dotted I, PROPER outside ASCII and
A2-code-page's CODE need characters above U+007F. Proposed: inside a
quoted input text, `\u{XXXX}` (1 to 6 hex digits) is that character
and `\\` a backslash; nothing else changes, so 0068.txt reads the same
(it holds no backslash). Inputs alone, not formulas: a formula's text
stays as written. A unit test of the escape and of 0068.txt unchanged.

## 8. Two-row tables: a tool change, or a limit

A case's inputs are one row. HLOOKUP with a row index of 2, LOOKUP's
array form taller than wide, and an INDIRECT area of two rows need a
second row. Proposed: inputs may hold `;`; the values after it go to
row r + 10000 from column C, and `@1` to `@9` in the formula name those
cells, as `$1` to `$9` name row r's. 0068.txt holds neither `;` nor `@`,
so it reads the same; the file's test checks fewer than 10000 cases.
Alternative: HLOOKUP compared at row index 1 and its #REF! alone,
LOOKUP's array form wider than tall alone, and the rest left to the
unit tests.

## 9. INDIRECT, ADDRESS and HYPERLINK: planted so both sides read the same

- The generated workbook has one sheet, `Sheet1` (emend's template,
  crates/emend/template/xl/workbook.xml).
- INDIRECT's text is built from the case's own row with `ROW()`:
  `INDIRECT("C"&ROW())` reads `$1`, `INDIRECT("C"&ROW()&":E"&ROW())`
  an area, `INDIRECT("Sheet1!C"&ROW())` a sheet-qualified one,
  `INDIRECT(ADDRESS(ROW(),3))` through ADDRESS. A place marker is never
  put inside a text literal: specs/0068 ruling J 2 carries "a place
  marker inside a text literal is left alone" to part 4, and the file's
  test checks no case's formula has `$` or `@` followed by a digit
  inside double quotes, so that change leaves every case as it is.
- A sheet not held: `INDIRECT("Nosheet!C1")`; another workbook:
  `INDIRECT("[1]Sheet1!C1")`; a name: `INDIRECT("Noname")`, which no
  side defines (the generated workbook has no defined name; planting
  one is not proposed).
- ADDRESS gives a text and reads no cell; its sheet text is a literal
  or an input. HYPERLINK reads its arguments as values; its link is a
  made-up text such as "http://example.invalid/a".

## 10. A text near 32767 units (ruling I 6, ninth point)

Whether the route carries one is not known: 0068's file held no text
over a few characters, and LibreOffice's copy is read back by emend.
The file holds both kinds: LEN of a long result (a number, which the
route carries), and one case giving the text itself,
`REPT("ab",16383)&"a"` (32767 units), untagged. If the copy cuts or
changes it, it is a FINDING that names the route, not the function, and
planning rules then.

## 11. The size (ruling I 6, tenth point)

As specs/0068 ruling I 3: the consumers of records/logs/m11p6-p4, built
from the tree at the phase's commit, i686-unknown-linux-musl, profile
`size`, section bytes of the stripped binaries. Two figures, set beside
0068's at c786015: emend-calc without `recalculate` (eval consumer minus
lexer consumer), 273880, and with it (recalc consumer minus edit
consumer), 427424. They will rise with the 31 functions; the run
records them with the commit. The core's budget is read as before and
must stay 456344.

## 12. The counts over the 39 (ruling I 6, last point)

P4 changes calc-survey's cases module, its test and the cases file;
emend-calc and `--whole` are untouched. So the run's `--whole` output
must equal P3's logged one byte for byte (sha256 91a758d6...,
records/logs/m12p2-p3/run.log 1775) and the record's rows (1640 1633 3
2 2 0 | 263528 263043 175 277 3 30). No workbook calls NOW or INDIRECT
(P2's and P3's runs), so no changed key is expected; the driver prints
any changed line with its count before and after, and any is a FINDING.

## 13. Code, commits and the driver

- Commits after the word: the cases file, the tool's change (sections
  6 to 8, as planning rules) and the second test in one commit. A fix a
  run finds is its own commit, named.
- emend-calc and the core are untouched; no new dependency.
- The driver is made from 0068 P3's (records/logs/m12p1-p3/
  m12p1-p3-run.sh): the commits and their files; the gate; the tests
  on both targets; the budget; the counts over the 39 against P3's
  output; the generation; LibreOffice's one run by the route of
  specs/0065 P4b; the controls (no `stale` cell, ctl-1 and ctl-2 back at
  6, the planted copy one difference more); the table by function; the
  differences and refusals split tagged and untagged; the fixed date
  printed; the size beside 0068's.
- 0068 ruling J 2's tool points are part 4's and not done here.

Constraints kept: no corpus content, ASCII, no `unsafe`, the core
untouched. No cases file, tool change or dry run before planning's word.
