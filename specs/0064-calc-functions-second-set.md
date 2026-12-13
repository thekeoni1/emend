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
| P1 | the ten date functions | DONE 2026-12-13 (doc c8f6d12, code 99dbea1 + c9e170b + 2e3ba10 + b89f4c3, record 9813bee local; rulings A to E) |
| P2 | text, `PMT`, `SLOPE` | briefed 2026-12-13 (ruling F) |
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

## Planning ruling B: the new classes and the compare output (2026-12-13)

Ruling A 4 and A 6 cannot both hold as written: the tool prints a
key for every class in the one list, zeros included, so each new
class adds 8 total lines to the compare output (planning counted
8 for one class in `records/logs/m11p3-p4/compare.txt`).

1. The one list stays. The two classes go in it and the tool
   prints them. Their keys: `today_not_given` and
   `date_order_regional`.
2. A 6's check becomes: the lines whose key ends in `refused.`
   and one of the two new keys are removed; they number exactly
   16 and each holds 0; what is left is byte-equal to part 3's
   compare output. A control shows a planted line with a count
   other than 0 fails the check.

## Planning ruling C: P1's first dry run and one correction (2026-12-13)

Planning read the driver a99f9bd4... (452 changed lines against
part 3 P4's; base and range hashes equal to git's; it pushes and
tags nothing), the code of the four commits (`eval/dates.rs`
whole, the other files as diffs) and the dry log 6e6e589f...
(2083 lines; 177 as expected, 0 not, 0 FINDING, exit 0; no home
path; ASCII alone; 138 tests on each target; the 16 new lines
hold 0 and the rest is byte-equal to part 3's compare output;
budget 456360). Planning worked the date arithmetic at its
boundaries (serials 0, 1, 60 and 61, a month 0, a day 0, the
last day of 9999, the day of the week in both systems) and found
no defect there.

No word yet. One correction, planning's own rule in A 5 included:

1. The text reader gives `#VALUE!` for texts Excel reads as a
   date: a month name with a year alone, a day with a month name
   alone, a month name, day and year without a comma, a date
   with a time after it. That writes a wrong value, which
   decision 3 exists to prevent. The rule becomes: a text
   outside the read forms is refused when it holds an ASCII
   digit and one of: a word that is an English month name (full,
   its first three letters, or `sept`); a `:`; a word `am`, `pm`,
   `a` or `p`, case ignored; two or more groups of digits. Any
   other text is `#VALUE!`. A text in a read form that names no
   day (day 30 of February, month 13) stays `#VALUE!`.
2. The class then covers more than the region's order. Its key
   becomes `date_text_not_read` and the variant is named to
   match. Ruling B's check reads the new key.
3. Tests: each case of point 1 on both sides of its line (the
   same text with and without the digit, the month word, the
   colon, the second group).
4. A new commit, a second dry run with the driver changed for
   the key alone, then the stop report.
5. Accepted as reported: the choices 1 to 7 marked [C]; the
   tool test moved from `DATE` to `LEFT` in the evaluator's
   commit; the day of the week following the serial. Choice 8
   is replaced by point 1 and stays [C].
6. For P2: `VALUE` and the arithmetic coercion read a number
   first and a date second, so a text such as `1.5` stays a
   number.

## Planning ruling D: P1's second dry run and the word (2026-12-13)

Planning read the commit b89f4c3 (four files of `emend-calc`
alone; the message ends with the Co-Authored-By line), the
reader's new code whole, the driver f5feb414... as a diff
against the first (35 lines) and the second dry log 99479e03...
(2105 lines; 180 as expected, 0 not, 0 FINDING, exit 0; no home
path; ASCII alone; the 16 lines of the new keys hold 0 and the
rest is byte-equal to part 3's compare output; budget 456360).
Planning worked the reader at its lines: a two-digit year, a
month of three digits, month 13, day 0, a time after a comma
form, a lone number.

1. Planning's word for the one logged run with the driver
   f5feb414... unchanged, then the independent check, the record
   commit local, STOP.
2. The driver's change beyond the key (the chain takes the fifth
   commit) is accepted: the run could not pass without it.
3. The refusal test keeps its name for the logged run. It is
   renamed in P2's first code commit, with the driver's line.
4. The record's README lists choices 1 to 8 marked [C] for part
   6's Excel check, and the sizes: the evaluator 137858, the
   pair 161910.

## Planning verification: P1 (2026-12-13)

Read from primaries, not from the report.

- The commits, all local: doc c8f6d12, the owed tests 99dbea1,
  the evaluator c9e170b, the tool 2e3ba10, the correction
  b89f4c3, the record 9813bee. Each message ends with the
  Co-Authored-By line alone; each address is the host's no-reply
  one. No file under `crates/emend` changed.
- The record 9813bee holds nine files under
  `records/logs/m11p4-p1/` and nothing else. Each blob's hash
  equals the reported one: `run.log` 55f6d480, `compare.txt`
  1b00a4e9, `proof.txt` fba4668d, the driver f5feb414, the first
  driver a99f9bd4, the dry logs 6e6e589f and 99479e03, the
  README 026803ce, the check's answer a4f1dfaf.
- `run.log` is byte-equal to the run directory's file: 2105
  lines, 180 as expected, 0 not, 0 FINDING, the gate's nine
  PASS, exit 0.
- The nine files hold no home path and ASCII alone.
- Planning's privacy scan of b89f4c3 to 9813bee: 1 commit, 3527
  blobs, 0 findings.
- Results: 43 functions; 138 tests on each target; the core
  budget 456360; the evaluator 137858 section bytes and
  `emend-calc` over emend with `refs` 161910 (part 3: 115962 and
  140014); part 3's compare output unchanged but for the 16
  lines of the two new keys, each 0.

## Planning ruling E: the check's points on P1 (2026-12-13)

1. A test for each of `EDATE`, `EOMONTH` and `NETWORKDAYS`
   reading a boolean as a number (choice 5), and the stale test
   comment corrected, go in P2's first code commit with ruling
   D 3's rename.
2. The driver's stale head comment is corrected in P2's driver.
3. A word as a run of ASCII letters, so that `5a` holds the word
   `a`, is accepted as the reading of ruling C 1.
4. A year of five digits is refused where Excel likely gives
   `#VALUE!`. A refusal writes no wrong value. Accepted.

## Planning ruling F: P2's brief (2026-12-13)

1. The doc commit holds this spec and ROADMAP as planning
   supplies them (rule GN), and nothing else.
2. The first code commit holds ruling E 1 and ruling D 3 and
   nothing else.
3. Decision 1 is one commit in `crates/emend` alone. A feature
   `numfmt`, off by default, which turns on `dates`; `autofit`
   turns it on. One public function, `emend::numfmt::render`,
   taking a format code, a number and the date system and
   giving the text or none. The renderer's file is moved, not
   rewritten: its lines change only where visibility and paths
   need it, and nothing is reformatted. The autofit tests pass
   unchanged and the core budget stays 456360.
4. The renderer was written to measure width. Before `TEXT` uses
   it the implementing session reads it whole and lists each
   place where its output is not the text Excel's `TEXT` gives
   (fill and space characters, colours, conditions, elapsed
   time). `TEXT` refuses a code that reaches such a place, under
   a new class with the key `format_code_not_read`, in the one
   list. The list goes in the stop report.
5. `TEXT` of a text value gives the text; of a boolean, its
   name; an error is the result. A rule not certain is marked
   [C].
6. `LEFT` and `LEN` count UTF-16 code units. What `LEFT` gives
   when the count ends inside a pair is chosen and marked [C].
7. A date text as a number. Wherever the evaluator reads a text
   as a number for an operator or for a function's number
   argument, and `VALUE`: a number is read first; if the text is
   no number, the date reader is asked. A serial is the number,
   a text not read is refused, anything else is `#VALUE!`. An
   aggregate over an area still skips texts. The stop report
   names each place changed.
8. `PMT` and `SLOPE` as the spec says. `SLOPE` joins the
   array-argument rule for both arguments.
9. The compare output: the lines of the three new keys number
   24 and each holds 0; the rest is byte-equal to part 3's. If
   point 7 changes a part 2 or first-set cell, that is a FINDING
   to report with ids and classes, not to fix in the run.
10. Sizes in the stop report: the evaluator, the pair, the core
    budget, and `numfmt` over a build with `dates` alone.
11. The driver is P1's with its constants changed, its head
    comment corrected (ruling E 2), the base 30b779d and the
    range from 9813bee. ONE dry run, then the stop report.

