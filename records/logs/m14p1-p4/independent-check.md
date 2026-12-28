# Independent check: Milestone 14 part 1 P4 (specs/0074)

Judged from files only. The word's sha256 is 87110477... as given, and the
spec in the tree is 172ba933..., as the word says. Short names: "cases" is
`tools/calc-survey/cases/0074.txt`; "P2 note" and "P3 note" are
`records/logs/m14p1-p2/design-note.md` and `m14p1-p3/design-note.md`; "log"
is `<phase>/record/run.log`; "c95" and the like are lines of a probe's
`lo-read.txt`. I ran a few tests in a copy of 87c826f, since deleted.

## Question 1: do the diffs do what the spec says, and nothing else?

PARTLY. The diffs hold only what the rulings ask for. I found no computed
value that is wrong against a rule stated without ambiguity. But one tag
hides an open question against Microsoft's page, one stated cause is false as
written, and some recorded choices have no case that tests them.

### What holds

- The three saved diffs equal `git show` of the commits. 76a2f23 changes four
  test files, 27d51b7 and 87c826f the case file and its test. No code outside
  tests changes. 87c826f changes three case lines, each in its tag alone, the
  header's text and lists, and the test's list, as ruling Q 5 says.
- The four carried tests hold their rules. Log 2223 to 2543 shows each fail
  with its rule changed. In my copy, `COVARIANCE.S` alone left unchecked also
  fails its test. The driver does not show that: its change is in the line
  both names share.
- Every tag in the case file equals the map's. Every probe line the map names
  has the formula and the LibreOffice value the map gives, and each `LO-` case
  got the probe's value again.
- Each function has at least five cases; the fewest is 5.

### Tags that are not right, or say more than is shown

1. quartile-inc-3 (cases 237), `QUARTILE.INC(...,-0.5)`: 1 here, tagged
   `LO-quart-negative`. Microsoft's saved page (`quartile.inc.txt` 26 and 27)
   says a quart that is no integer is truncated, and that quart < 0 is
   `#NUM!`. It does not say which comes first. Range first gives `#NUM!`, so
   LibreOffice's error may be the page's rule and the 1 may be wrong. Excel
   was not asked for the older name either: `0068.txt`'s QUARTILE cases have
   no negative quart. This is a choice of emend-calc, not a cause in
   LibreOffice, and neither note marks it as one.
2. `LO-separators`, numbervalue-9 and -10: the cause "LO fails with one
   argument" is false. With one argument LibreOffice gave 0 for " " (c89),
   0.0009 for "9%%" (c94), 0.05 for "5 %" (c96), 1000 for "1e3" (c108) and -5
   for "-5" (c111). Of the texts emend-calc reads as numbers, it failed only
   on those that hold a `.` or a `,` and on the empty text. The tag as a
   LibreOffice cause stands, since the page gives 0.035 for "3.5%". The
   sentence does not.
3. By the test ruling Q 3 applied to numbervalue-19 (the page does not name
   the case, so it is a choice), these are choices too:
   - xmatch-4, `XMATCH(3,3)`: the page says "array or range";
   - xmatch-8, "" under mode 2 finding a cell that holds "";
   - xor-8, which of two arguments' errors comes first.
   percentile-inc-6 is a different case: Excel gave the array's error for the
   older name (percentile-8, `m12p4-excel/round1-results-cases12.txt` 206),
   though `0068.txt` tagged that form as a choice, `A6-percentile-error-order`.
4. xmatch-8's cause, "LO reads a cell holding the empty text as empty", is one
   of two readings. That LibreOffice finds nothing for an empty lookup value
   fits the same two values.

The other `LO-` causes fit their two values, their probe line and, where the
page speaks, the page.

### Choices with no tagged case, or none that tests them

- `ISFORMULA` of a cell that an array formula or a data table fills (P2 note
  184, [C]): no case. The P4 note says it cannot be planted, and ruling P
  accepted that note. But it is not in the note's section 6 either, so part 4
  would not ask Excel.
- `NUMBERVALUE` with `,` alone leaving no group separator (P2 note 110, [C]).
  numbervalue-7, `("1.5",",")`, does not test it: it is `#VALUE!` as well if
  the group separator stays `,` and the two are alike. `("1,5",",")` would
  separate them: 1.5 here, 1.5 in LibreOffice (c124). It is not in the file.
- `NUMBERVALUE` of a time (P2 note 103, [C]): no case.
- `COVARIANCE`: the first error by place (P3 note 70, [C]). covariance-p-7
  has one error only and no tag. No case has two different errors.
- The order of errors in the two `.INTL` (P3 note 141, [C]): the weekend
  before a date out of range is tagged. A date out of range before a bad
  holiday, and the start or the days before the weekend, have no case.
- Of equally near values, the first (P2 note, [C]): only under match mode -1.
  xlookup-13, mode 1, has no tie. The P4 note's table promised both modes.
- Refusing a lookup value of more than one cell (P2 note 138, ruling H 1): no
  case.
- `XMATCH`'s modes -1, 1, 2 with a binary search, 2 and -2, and a mode not
  listed: no case. They are tagged through `XLOOKUP` alone.

Every other choice I found in the notes and in rulings H, L and M 2 has a
tagged case.

### Coverage of the argument rules and errors

Mostly there. Beside the above, I found no case for: `UNICHAR` below 0; a
number of 0 in the two `.MATH` functions; an error cell in `COVARIANCE.S`;
`XMATCH`'s own `#N/A` for a value not there; `DAYS` with the start out of
range. Of the 14 weekend numbers only 1, 7, 11 and 17 are run. The other ten
rest on the unit test alone, and the P4 note's planned weekend 10 is missing.

## Question 2: do the logs contain every line required?

YES.

- Controls: 377 written and read (2805); both came back 6 (2807); a planted
  wrong value is one difference more, by its id (2835).
- Older files: same bytes for all three (2586 to 2603); the control (2604).
- Totals 265, 99, 11, none untagged (3062). No `LO-` case agrees (3005).
- Size: both commits at one path; the start within 48 (3085 to 3088).
- The condition for no corpus run (657) and its control (658).
- The gate: eight PASS and privacy (666 to 685). Tests: 434, 150 and 31 on
  each target (1148 to 2020). Budget 420120 (2095).
- 308 as expected, 0 not, 0 FINDING, exit 0 (3095). My own count of the log's
  lines gives 308, none of them from the driver's printed text.

One limit: the linked start is exactly 48 bytes off, so that check passed with
nothing to spare.

## Question 3: does every number and quoted string appear in a primary?

PARTLY. The numbers do. Some sentences are wider than their evidence.

- Correct: every sha256 in the README's table, the commits' roles, the times,
  every cited line number, the test names, the counts and the size table. The
  recorded sizes are in `records/size-m13p2-2026-12-26-531c777.md` 176 and
  177. The dry run's 299, 0, 3, its lines 3036 to 3038, 463284 and 25036 are
  in its log. All 110 rows of `reference.md` equal the comparison and the case
  file in formula, values and tag, and its table by function is right. The
  map differs from the one the run read in that one character.
- README 91, "their tests hold those", for `NETWORKDAYS`, `RANK` and `SLOPE`:
  no test is named. Ruling O 2 requires the name. Candidates are
  `networkdays_counts_monday_to_friday`,
  `rank_ties_order_and_a_number_not_in_the_list` and `slope_reads_pairs`.
- `reference.md`, the cause of `LO-separators`: false as written (question 1,
  point 2). The stop report has the same sentence.
- `reference.md`, "Causes in LibreOffice", holds quartile-inc-3 and the cases
  of question 1, point 3. The heading "Choices: for part 4's Excel check"
  then leaves them out, as if Excel had nothing to say on them.
- `reference.md` says it was made from the log's `function`, `differ` and
  `refused` lines. The causes and the probe column are not in those lines.
  "p4 dry1" in that column is not explained.
- README 26, "the probe line it was made from": 49 of the map's 375 rows say
  "new" and 2 say "p4 dry1". Those have no probe line.
- README, "The comparison's output is the dry run's but for those tags and
  their count": true by my own diff of the two files, but no log line shows it.
- README, "The image computes all 31" (2811): the check is that no printed
  value is `#NAME?`. That supports the sentence, by inference.

## Other points for planning

1. quartile-inc-3 matters most. `QUARTILE`, published in 0.4.0, gives the same
   1 for -0.5 (I ran both). If Excel gives `#NUM!`, it is a fault of a
   published version too. Part 4 should read that case by name.
2. The test of the counts treats a panic as "not refused", so a function that
   panics at a legal count passes it. I planted a panic in `covariance` and
   the test still passed. The test proves the counts, not that a legal call
   works. Its comment speaks only of counts let through by mistake.
3. The probes had already shown two of the three dry-run findings for the
   form with one argument: c88 (the empty text) and c90 (an empty cell). The
   P2 note's section 6 lists the empty text as a known difference.
4. 265 cases agreeing is agreement with LibreOffice, and 55 of them are tagged
   choices, still open until Excel answers.
5. The record gives no list of the 55 tagged choices that agree, only counts
   by tag in the log (2981 to 3004). Part 4 has to take them from the case
   file.
