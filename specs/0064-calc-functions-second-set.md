# 0064: Milestone 11 part 4, functions, second set

Status: APPROVED 2026-12-13 (the maintainer, in the planning
session: decisions 1 to 3 A). Follows
`specs/0063-calc-functions-first-set.md`.

Part 4 gives `emend-calc` the other 19 of the 52 listed functions
the corpus uses: dates, text, `PMT` and `SLOPE`. After it every
listed function the corpus calls is implemented.

## Goal

1. Implement the second set, 19 functions.
2. Evaluate each formula cell whose functions are all among the
   52 and that holds no name and no table reference, from its
   precedents' cached values, and compare by producer.
3. Measure the size.

Part 4 follows no defined name and no table reference (part 5),
and writes nothing to a workbook.

## The second set

- Dates: `DATE`, `DAY`, `MONTH`, `YEAR`, `WEEKDAY`, `EDATE`,
  `EOMONTH`, `NETWORKDAYS`, `TODAY`, `DATEVALUE`.
- Text: `LEFT`, `LEN`, `LOWER`, `UPPER`, `TRIM`, `VALUE`, `TEXT`.
- Finance and statistics: `PMT`, `SLOPE`.

The evidence, from part 3's count
(`records/logs/m11p3-p1/README.md`), as formula cells that call
each function:

| function | Excel-written | another producer | none stated |
|---|---|---|---|
| DATE | 43 | 90 | 1 |
| DAY | 4 | 0 | 0 |
| MONTH | 12 | 0 | 0 |
| YEAR | 34 | 90 | 1 |
| WEEKDAY | 5 | 0 | 0 |
| TODAY | 69 | 0 | 1 |
| LOWER | 14 | 0 | 0 |
| TEXT | 6 | 112 | 8 |
| VALUE | 1 | 2 | 0 |
| EDATE | 0 | 2 | 0 |
| EOMONTH | 0 | 0 | 2 |
| NETWORKDAYS | 0 | 2 | 0 |
| PMT | 0 | 2 | 0 |
| SLOPE | 0 | 2 | 0 |
| DATEVALUE, LEFT, LEN, TRIM, UPPER | 0 | 0 | 0 |

Ten are not proven by a workbook Excel wrote: `DATEVALUE`,
`EDATE`, `EOMONTH`, `NETWORKDAYS`, `LEFT`, `LEN`, `TRIM`, `UPPER`,
`PMT`, `SLOPE`. By `specs/0063` decision 2 they are implemented,
marked unproven, and given a case in part 6's Excel check.

## Decisions (the maintainer, 2026-12-13: 1 A, 2 A, 3 A)

Option A of each was chosen.

1. `TEXT` needs a number-format renderer. emend already holds one
   for autofit (`autofit/format.rs`, about 1400 lines), private
   and behind the `autofit` feature, which also carries the font
   width tables.
   - A (recommended): emend gains a feature that exposes that
     renderer as one public function, with no dependency of its
     own. `autofit` turns it on. `emend-calc` uses it. A format
     code the renderer does not read is refused under a counted
     class. The core is not touched; the feature's size is
     measured.
   - B: `emend-calc` holds a second renderer of its own.
   - C: `TEXT` is refused in 0.3.0. A formula that calls it keeps
     its cached value and is reported.
2. `TODAY` has no value a file can give.
   - A (recommended): the caller gives the date. Without one the
     call is refused under a counted class. In the comparison the
     tool gives a workbook the date its own `TODAY()` cells hold,
     when one such cell exists and all agree; `TODAY` cells in
     other workbooks are counted as not compared.
   - B: `TODAY` is always refused.
3. A text read as a date (`DATEVALUE`, `VALUE`, and a date text
   in arithmetic). Excel reads such a text by the machine's
   regional settings, which a file does not hold.
   - A (recommended): the forms that mean one date everywhere are
     read: year-month-day in digits, and forms with a month's
     English name. A text of two or three numbers whose order
     depends on the region is refused under a counted class.
   - B: every form is read as Excel reads it under United States
     settings, and the documents say so.

## Dates (P1)

The ten date functions.

- A date is a serial number. The caller gives the workbook's
  date system (1900 or 1904); the default is 1900. The
  conversion is emend's `dates` feature, which `emend-calc` turns
  on. The 1900 system keeps Excel's 29 February 1900.
- `DATE` takes months and days outside their ranges and rolls
  them over as Excel does. A year below 1900 is added to 1900.
- `WEEKDAY` takes the return types 1, 2, 3 and 11 to 17.
- `EDATE` and `EOMONTH` clamp to the month's last day.
- `NETWORKDAYS` takes the optional holidays argument as an area
  or a value.
- `TODAY` and the date texts follow decisions 2 and 3.
- The first code commit holds what `specs/0063` ruling S 1 owes:
  two merged-range tests and the corrected tool comment.
- Tests on both targets: each function, each argument rule, the
  two date systems, the days around 29 February 1900.

## Text and the rest (P2)

`LEFT`, `LEN`, `LOWER`, `UPPER`, `TRIM`, `VALUE`, `TEXT`, `PMT`,
`SLOPE`.

- `LEFT` and `LEN` count UTF-16 code units, as Excel does.
- `LOWER` and `UPPER` use Rust's Unicode case mapping. A
  difference from Excel's mapping is a finding if the comparison
  shows one.
- `TRIM` removes leading and trailing spaces and runs of spaces,
  the space character alone.
- `VALUE` reads what part 2's coercion reads, and dates by
  decision 3.
- `TEXT` follows decision 1.
- `PMT` takes its three to five arguments; a zero rate has its
  own formula.
- `SLOPE` reads its two arguments as pairs, skips a pair with a
  text, a boolean or an empty cell, and gives `#DIV/0!` when the
  x values have no variance. Its arguments fall under the
  array-argument rule of `specs/0063` ruling I.
- Tests on both targets, as P1.

## The comparison and the size (P3)

- `calc-survey --compare` takes, beside part 2's cells and the
  first-set cells, the cells whose functions are all among the
  52 and that call one of the second set. It reports by producer
  and by function, with part 3's keys.
- Part 2's and part 3's counts are unchanged but for cells a
  stated rule of this part changes; each such cell is named by
  workbook id and class.
- A difference is recorded by class, by function and by workbook
  id, its cause found, and the phase ends when each is fixed or
  a stated limit. A limit that touches a workbook Excel wrote
  goes to the maintainer.
- Size: the delta of the evaluator's consumer over the consumer
  that links emend with `refs` alone, beside part 3's 140014,
  and the new emend feature's own cost if decision 1 is A.

## Acceptance

- P1 and P2: the tests pass on both targets; the gate passes;
  `emend-calc` depends on emend alone and holds no `unsafe`; the
  core budget 456360 is unchanged.
- P3: every difference fixed or a stated limit; the table by
  producer in the record; the size with its commit; the list of
  the 52 with each marked proven or unproven.

## How each phase runs

As `specs/0063`: a doc commit (rule GN), the code, ONE dry run, a
stop report, planning's reading, planning's word, one logged run,
the independent check, the record commit local, STOP. A failed
dry run needs a named fix before another. A fault in a commit is
fixed by a new commit. The close-out pushes main with no tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the ten date functions | briefed 2026-12-13 (ruling A) |
| P2 | text, `PMT`, `SLOPE` | not started |
| P3 | the comparison, the size | not started |
| Close | the close-out push | not started |

## Out of scope

Names, table references, shared members, the dependency graph
and written cached values (part 5). Array formulas and references
into other workbooks keep their cached values. Functions outside
the 52. Any change to the core.

## Planning ruling A: P1's brief (2026-12-13)

1. The doc commit holds this spec, `specs/0063` (rulings U to W
   and the close-out verification) and ROADMAP as planning
   supplies them (rule GN), and nothing else.
2. `emend-calc` turns on emend's `dates` feature and uses its
   serial conversion. It adds no other dependency.
3. The caller's trait gains two methods with defaults: the
   workbook's date system (default 1900) and today's date as a
   serial (default none). Existing callers compile unchanged.
4. Two new refusal classes, each in the one class list and each
   with a test: `TODAY` with no date given, and a date text whose
   order depends on the region (decision 3). The text-to-date
   reader is one function, used by `DATEVALUE` in P1. `VALUE` and
   the arithmetic coercion take it up in P2; part 2's coercion is
   not changed in P1.
5. The date texts read in P1: four-digit year, month and day in
   digits with `-` or `/` between them; day, English month name
   (full or three letters, case ignored) and year, with spaces
   or `-` between them; month name, day, a comma and year. A
   time after the date is not read in P1 and makes the text
   `#VALUE!`. A two-digit year is refused under the class of
   point 4.
6. The tool: `calc-survey` gives each workbook its date system
   from the workbook part, and the date of decision 2. Its
   comparison is not widened in P1; part 3's compare output must
   come out byte-equal to `records/logs/m11p3-p4/compare.txt`.
7. The first code commit holds what `specs/0063` ruling S 1 owes
   and nothing of P1. P1's code follows as its own commits.
8. The driver is part 3 P4's with its constants and range texts
   changed, every hash pasted from a command, and the points of
   `specs/0063` ruling W 6 that apply to a phase driver. The base
   is 30b779d; the range begins at 7808221.
9. The stop report gives, from commands: the commits, the tests'
   counts on both targets, the evaluator's and the pair's
   section bytes, the core budget, and the dry log's hash and
   three counts.
