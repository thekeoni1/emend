# 0064: Milestone 11 part 4, functions, second set

Status: APPROVED 2026-12-13 (the maintainer, in the planning
session: decisions 1 to 3 A). DONE and PUSHED 2026-12-13 (main
at 8bd8b75). Follows `specs/0063-calc-functions-first-set.md`.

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
| P2 | text, `PMT`, `SLOPE` | DONE 2026-12-13 (doc cef8410, code 4a1a758 + 7868301 + 371623c + 58cbe2b + d476e49 + 3bfccd6 + 2ef3b92, record d415a59 local; rulings F to J) |
| P3 | the comparison, the size | DONE 2026-12-13 (doc 6e0b296, code 3c9df6a + 8362322 + e064240 + 5713851, record 6d86569 local; rulings K to O) |
| Close | the close-out push | DONE and PUSHED 2026-12-13 (main at 8bd8b75, no tag; record 4776b9b local; rulings P to R) |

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


## Planning ruling G: P2 dry run 1, word withheld (2026-12-13)

Read from primaries: the five commits cef8410, 4a1a758, 7868301,
371623c, 58cbe2b; text.rs and numeric.rs whole; the F 7 diff; the
renderer's render, render_number, render_date, is_minute and
date_parts; the dry log 010553cb (2616 lines, 224/0/0, exit 0, no
home path, ASCII); the two driver copies (2 lines differ, labels).
The doc commit holds the two briefed hashes. The renderer's file is
the same blob d54a7995 at its new path.

The word for the logged run is withheld. Planning's reading found
places where TEXT writes a text Excel does not, against F 4.

1. FINDING, percent and thousands scaling. render_number multiplies
   by 100 per percent sign (and divides by 1000 per scaling comma)
   in binary and rounds the shortest digits of the product. 0.285
   under a whole percent code gives 28 where Excel gives 29 (the
   product is 28.499999999999996). Fix in crates/emend, one commit
   there alone: the scaled magnitude is rounded to 15 significant
   digits before it is rounded to the code's places. Tests: 0.285,
   0.575 and 1.005 under percent codes. The autofit tests pass, the
   budget stays 456360.
2. FINDING, the date field test. text.rs takes an m beside an h or
   an s anywhere in the code as minutes. The renderer takes an m as
   minutes only when it follows an hour field or is followed by a
   seconds field, literals aside. A code of months then hours with a
   serial below 61 in the 1900 system is therefore written, as a
   calendar month or as General at 60. Fix: text.rs uses the
   renderer's rule. Tests: such a code at 0, 5 and 60 is refused; an
   hours and minutes code at 0.5 is still written.
3. FINDING, the last half second. A serial within half a second of
   the end of the last day rounds past it and the renderer writes
   General. Fix: the guard compares the serial rounded to the second.
   Test at 2958465.9999999, refused; 2958465.5 written.
4. A code with a date or time letter and more than one section is
   refused: the number section of such a code skips the 15-digit
   rule.
5. Not changed in P2. Criteria texts that are dates still compare as
   text. P3 counts the corpus's criteria operands by the reader's
   outcome (number, serial, not read, no date), by producer, counts
   only; the rule is decided from those counts. A currency sign or
   parentheses round a number in a text stays #VALUE! (part 2's
   documented rule) and joins P3's list of limits for the close.
6. Accepted: the calc-survey test changed in the functions commit;
   the two-digit-group text now refused; the driver's two labels; the
   [C] lists. Added to part 6's Excel list: TEXT General at 11
   characters, TEXT with an empty code, a date code within half a
   second of midnight, PMT and SLOPE choices.
7. Order: the crates/emend commit (1), then one emend-calc commit (2
   to 4). The driver changes by constants and counts alone. ONE
   second dry run, the fixes named in its head comment, then a stop
   report with the sizes. No logged run before planning's word.

## Planning ruling H: P2 dry run 2, word withheld again (2026-12-13)

Read: d476e49 (format.rs alone, 14 lines in), 3bfccd6 (text.rs and
its tests), dry log 693d3bae (2654 lines, 230/0/0, exit 0, no home
path, ASCII), driver 55d8bc38 (70 diff lines from the word-1 copy).
G 1, G 2 and G 4 are as ruled.

1. FINDING, planning's own rule G 3 was wrong for a code with a
   seconds fraction. The renderer rounds to the fraction's places,
   finer than the second. 60.9999999 under a code with a day and a
   three-place fraction passes the guard (61 to the second) and the
   renderer keeps day 60 and writes General. -0.000001 under such a
   code passes likewise. Fix: the two lower tests refuse when the
   serial or the serial to the second is below the line; the upper
   test refuses when either reaches the day after the last. The test
   that wrote a time for -0.000001 now asserts the refusal.
2. The scaling comma after the decimal point (impl's finding): option
   (a). TEXT refuses a number code with a comma after the point
   outside quotes. The renderer is not changed in part 4; that it
   writes such a comma is a note for autofit, kept in P3's list.
3. One emend-calc commit holds 1 and 2 with tests at each line. The
   driver's stale label is corrected. ONE third dry run, then a stop
   report. No logged run before planning's word.

## Planning ruling I: P2 dry run 3 and the word (2026-12-13)

Read: 2ef3b92 (text.rs and its tests, parent 3bfccd6), dry log
f1efc83f (2677 lines, 233/0/0, exit 0, no home path, ASCII), driver
2781a185 (912 lines). The guard was tried at each line: just under 0,
just under 61 and just under the day after the last, with and
without a seconds fraction; each is refused. compare.txt is fb4c74ad
in all three dry runs.

1. The word: ONE logged run of driver 2781a185 at HEAD 2ef3b92, then
   the independent check, the record commit (local), and stop.
2. The message of 2ef3b92 has a body line that begins with a word
   and a colon. It is not in the last paragraph, so git reads no
   trailer from it; the message ends with the Co-Authored-By line
   alone. Left as recorded, no new commit.
3. Three dry runs: each after the first followed a named fix to a
   defect planning's reading found (rulings G, H), the pattern of P1.
4. For P3's first code commit: one doc comment line in text.rs runs
   past the file's width; wrap it. The record's README lists the [C]
   choices and the notes for P3 (G 5, H 2).

## Planning verification: P2 (2026-12-13)

From primaries, after the record commit d415a59 (local, parent
2ef3b92).

- Commits on 9813bee: doc cef8410 (this spec eb6f57bc, ROADMAP
  babbf56d, as briefed), 4a1a758, 7868301, 371623c, 58cbe2b,
  d476e49, 3bfccd6, 2ef3b92, record d415a59. Each message ends
  with the Co-Authored-By line alone.
- 7868301: the renderer's file is blob d54a7995 at both paths;
  `numfmt.rs` holds one public function; `autofit.rs` changes by
  one line.
- Read whole: `text.rs`, `numeric.rs`, the F 7 diff, the three
  fix commits. Rulings G and H name what the reading found.
- Logged run: run.log 9b2262b9, 2677 lines, 16:15:15Z to
  16:26:48Z, 233 as expected, 0 not, 0 FINDING, STOP 0, exit 0,
  nine PASS; equal to the run directory's copy. Budget 456360.
- Tests per target: lexer 27, repair 31, autofit with numfmt 40,
  emend-calc 159, calc-survey 66, ref-survey 31.
- compare.txt fb4c74ad, 1120 lines, the same bytes in the three
  dry runs and the logged run. proof.txt fba4668d.
- Sizes (i686): evaluator 186334, emend-calc over emend with
  `refs` 210386, parser 24052, `numfmt` over `dates` 52528.
- Record: 11 files, each blob's sha256 equal to the report's
  (README 1b73ca9b, independent-check-1.md 694b2af5). No home
  path with a name, ASCII, no office file name in the two texts.
- Privacy scan of 9813bee..d415a59: 9 commits, 3566 blobs, 0
  findings, PASS.

P2 is DONE. 52 functions, 15 refusal classes.

## Planning ruling J: the check's points on P2 (2026-12-13)

1. The two width lines (`eval.rs`, `text.rs`) and the short line
   in `functions.rs` go in P3's first code commit, comments only.
2. The driver's head comment and its non-ASCII scan: P3's driver
   names its true chain, and scans every file its range changes,
   with no file exempt.
3. The `PMT` test's last digit joins part 6's Excel list.
4. The message of d476e49 says "scaled"; the code rounds every
   magnitude, which is Excel's 15 digits. Left as recorded.
5. The check's file quotes the bare home prefix with no name
   after it. A file may; a commit message may not (0063 W 4).

## Planning ruling K: P3's brief (2026-12-13)

1. Doc commit: this spec and ROADMAP, named with their sha256.
2. First code commit: ruling J 1 alone.
3. Tool: `calc-survey --compare` widened as "The comparison and
   the size (P3)" says, by producer and by function. The lines
   the P2 output already holds stay byte-equal to fb4c74ad's;
   the check extracts them and compares, with a control.
4. Tool, counts only: the corpus's criteria operands that are
   texts, by the reader's outcome (number, serial, not read, no
   date) and by producer. Its own output file.
5. Each difference by class, function and workbook id, with its
   cause, in the stop report. No fix before planning rules. A
   difference in a workbook Excel wrote goes to the maintainer
   through planning.
6. The record's README lists the 52 as proven (an Excel-written
   cell calls it and every such cell agrees) or unproven, from
   the tool's output, and part 4's limits: texts with a currency
   sign or parentheses, the two date-text outcomes, the codes
   `TEXT` refuses, the criteria rule as it stands, the autofit
   note of H 2.
7. Sizes: evaluator, emend-calc over `refs` beside 140014 and
   161910, `numfmt` over `dates`, budget 456360.
8. Driver: P2's with constants changed and J 2 applied; base
   30b779d, range from d415a59. ONE dry run, then a stop report.

## Planning ruling L: P3 dry run 1; today's date; criteria (2026-12-13)

Read: 6e0b296 (the two briefed hashes), 3c9df6a (comments only),
8362322 (tools/calc-survey alone), dry log ce033615 (2798 lines,
230/0/0, exit 0, nine PASS, no home path, ASCII), compare.txt
1b266b83 (1573 lines), criteria.txt 35d99276 (190 lines). The
second set: read 297, agree 271, differ 0, refused 26, each
refusal `today_not_given` (25 in two workbooks Excel wrote).

1. The maintainer decided on 2026-12-13: the comparison tool, not
   the evaluator, takes today's date from the workbook's own
   last-modified date in its document properties when no cell is
   `TODAY()` alone. It tries that day and the day either side, one
   value for the whole workbook: the candidate under which every
   cell that calls `TODAY` agrees, else the saved day itself, the
   differences reported. The output counts each workbook's source
   by key (cell, saved day, day before, day after, none) and
   prints no date. A workbook with no saved date stays refused.
2. "Proven" is by compared cells. The README lists four groups:
   proven; compared with a refusal; called by Excel-written cells
   only in cells no set holds (names and tables, part 5); called
   by no Excel-written cell. The list is final at part 5.
3. Criteria. No criterion operand in the corpus reads as a date
   or as a text not read (0 and 0 of 126 texts). So the rule
   costs the corpus nothing: a criterion's text, its operator
   taken off, that reads as no number is asked of the date
   reader; a serial is a number criterion, a text not read is
   refused as `date_text_not_read`, any other stays a text. [C].
4. One emend-calc commit (3), one tool commit (1). The lines of
   the output outside the second set stay byte-equal to
   fb4c74ad's; a changed line is a FINDING. ONE second dry run,
   then a stop report.

## Planning ruling M: P3 dry run 2, a driver fault (2026-12-13)

Read: e064240 (criteria.rs, its tests, one line of functions.rs),
5713851 (the tool's saved day), dry log 65dd8327 (2876 lines, 240
as expected, 1 not, exit 1, 0 FINDING). The one check not as
expected is the driver's list of the date reader's callers, which
L 3 lengthens by `criteria.rs` as ruled. The code is as ruled.

1. The named fix is in the driver alone: the expected callers are
   `eval.rs`, `criteria.rs` and `dates.rs` (rulings F 7 and L 3),
   and the head comment names the fix. No code change.
2. ONE third dry run, then a stop report.

## Planning ruling N: P3 dry run 3 and the word (2026-12-13)

Read: driver 16862d42 (two hunks from dry2's, the comment and the
callers list), dry log a1d4dd06 (2881 lines, 241/0/0, exit 0, nine
PASS, no home path, ASCII), compare.txt 7fc932cf (1609 lines),
criteria.txt 35d99276. HEAD 5713851, tree clean.

1. The word: ONE logged run of driver 16862d42 at HEAD 5713851,
   the independent check, the record commit (local), and stop.
2. The README holds ruling K 6's lists with L 2's four groups,
   the today sources by key with the note that the saved day also
   counts workbooks with no `TODAY` call, the one refusal's cause,
   the criteria counts, the [C] rule of L 3, the sizes, and the
   three dry runs with dry 2's driver fault named.

## Planning verification: P3 (2026-12-13)

From primaries, after the record commit 6d86569 (local, parent
5713851).

- Commits on d415a59: doc 6e0b296 (this spec 26e34a68, ROADMAP
  8e3e3630, as briefed), 3c9df6a (comments only), 8362322 (the
  tool), e064240 (ruling L 3), 5713851 (ruling L 1), record
  6d86569. Each message ends with the Co-Authored-By line alone.
- Logged run: run.log 9630830c, 2881 lines, 17:42:32Z to
  17:54:16Z, 241 as expected, 0 not, 0 FINDING, STOP 0, exit 0,
  nine PASS; equal to the run directory's copy. Budget 456360.
- compare.txt 7fc932cf, 1609 lines, equal to dry 3's. Second set:
  read 297, agree 296, differ 0, refused 1 (`today_not_given`,
  a workbook with no producer and no saved day that reads). In
  workbooks Excel wrote: 84 read, 84 agree. Today's sources over
  39 workbooks: cell 1, saved day 16, day before 0, day after 0,
  none 22. The lines outside the second set equal P2's.
- criteria.txt 35d99276: 126 criterion texts read, none a date
  and none a text not read.
- The 52: proven 14; compared with a refusal 0; called by
  Excel-written cells only in cells no set holds 10; called by
  no Excel-written cell 28.
- Sizes (i686): evaluator 186846, emend-calc over emend with
  `refs` 210898 (part 3: 140014), parser 24052, `numfmt` over
  `dates` 52528.
- Record: 12 files, each blob's sha256 equal to the report's
  (README 37fa9093, independent-check-1.md 0b77000b). No home
  path, ASCII, no office file name in the two texts.
- Privacy scans: d415a59..6d86569, 6 commits, 3566 blobs, 0
  findings; 30b779d..6d86569, 22 commits, 3611 blobs, 0 findings.

P3 is DONE.

## Planning ruling O: the check's points on P3 (2026-12-13)

1. D1: the wrap is ruling I 4 here. Planning's message numbered
   it 5; the message and this spec differed, planning's slip. The
   subject of 3c9df6a stays as recorded.
2. D2: the stale statements in the driver's head comment are
   corrected in the next driver built from it (part 5 P1's).
3. O1: the candidate test counts a cell refused for another cause
   as not agreeing. No corpus workbook is touched. Part 5's first
   tool change makes the test read the evaluated cells alone.
4. O2, E1 to E5 and the remark: the README of the P3 record is
   corrected by the close-out's doc commit, a new commit, each
   point as the check words it. The remark is added as written:
   25 of `TODAY`'s 69 cells agree under a date the tool took from
   the saved day, which proves the arithmetic round `TODAY` and
   not its source.

## Planning ruling P: the close-out's brief (2026-12-13)

1. Doc commit: this spec, ROADMAP and the corrected README of
   `records/logs/m11p4-p3`, each named with its sha256.
2. No README, CHANGELOG or docs text changes in this close-out.
   Owed to part 6's release texts: a `numfmt` row with its cost,
   the sentences that say what `autofit` turns on, a CHANGELOG
   bullet for `numfmt` and one for ruling G 1's rounding, and the
   `autofit` cost measured again.
3. The driver is part 3's close-out driver with constants changed
   and 0063 ruling W 6 applied: the home-path check reads the
   whole log; the head comment names the log; the repair tests
   run once. Base 30b779d; the range is every commit after it.
4. One pre dry run, then a stop report. Planning's word covers
   the logged pre and the push. The push of main, with no tag,
   needs the maintainer's authorisation typed in the implementing
   session. Then post, the independent check, the record commit
   (local).

## Planning ruling Q: the close-out's pre dry run and the word (2026-12-13)

Read: doc commit 8bd8b75 (three files; this spec 6d2c13d2, ROADMAP
e4aa5a12, the P3 README a9117935 with ruling O 4's corrections, 41
diff lines), the driver close.sh 91cc0533 (834 lines; it pushes
nothing and makes no tag), the pre dry log 97b1d822 (2357 lines,
215/0/0, exit 0, no home path in the whole log, ASCII). The range
30b779d..8bd8b75 is 23 commits; origin's main is 30b779d.

1. The word: ONE logged pre run of driver 91cc0533 at HEAD
   8bd8b75. When it is clean, and the maintainer has typed the
   authorisation in the implementing session, the push of main to
   8bd8b75 with no tag. Then post, the independent check, the
   record commit (local), and stop. This word covers the pre and
   the push; it is not the maintainer's authorisation.
2. A pre run that is not clean stops everything; no push.
3. W 6 is applied as the driver's diff shows. Dropping the
   per-commit home-line checks is right: no message in the range
   quotes one.
4. The record commit's message names the independent check's
   file and its sha256 and quotes no searched pattern.

## Planning verification: the close-out (2026-12-13)

Read from primaries, not from the report.

- Logged pre: pre.log 02eef90d, 2357 lines, 215/0/0, exit 0,
  ended 18:34:52Z. Privacy 23 commits, 3614 blobs, 0 findings.
- The authorisation: the implementing session's transcript holds
  the maintainer's typed "push" at 18:35:24Z; the push command
  follows at 18:35:30Z.
- The push: push-output.txt de706cb4; the pre-push scan 23
  commits, 3614 blobs, 0 findings; 30b779d..8bd8b75 to main.
- Planning's own reading of the remote: main is 8bd8b759; the
  tags are v0.1.0 cf727f70, v0.1.1 635aabad, v0.1.2 8bc601f0 and
  v0.2.0 fcc73104, unchanged; no new tag.
- CI on 8bd8b759: ci run 49148057283 and msrv run 49148057220,
  both success.
- Post: post.log 0f3ae506, 1479 lines, 193/0/0, exit 0.
- Record 4776b9b (local, parent 8bd8b75): 7 files under
  `records/logs/m11p4-close`, each blob equal to its reported
  sha256 (README a7c5ba5c, independent-check-1.md 0b043374,
  close.sh 91cc0533, dry1-pre.log 97b1d822). No home path, ASCII,
  the trailer is the Co-Authored-By line alone. Privacy scan
  8bd8b75..4776b9b: 1 commit, 3561 blobs, 0 findings.
- The check: Q1 yes with exceptions, Q2 yes, Q3 yes with
  exceptions. Its points 3 E1 and E2 were corrected in the README
  before the commit.

Part 4 is DONE and PUSHED.

## Planning ruling R: the check's points on the close-out (2026-12-13)

1. D1 and D2: line 16 of close.sh cites specs/0063 for ruling
   P 2 and is over the column limit. The script stays as run. The
   next driver built from it (part 5 P1's) carries the corrected
   line, beside ruling O 2.
2. The two observations need no action.
