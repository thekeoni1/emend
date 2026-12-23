# M12 part 4, round 3: the design note (specs/0071 ruling K)

Written at ea7f9b4 (the doc commit of ruling K, parent 9cb4688, 27 ahead
of origin 6f23cdd). No code is written. Points marked ASK go beyond the
ruling's words or read them one way of two, and need planning's answer.

"Today" values were printed by calc-survey (its code is 6c477ab's, the
same as HEAD's) over draft cases files outside the tree, but find-11's,
which is read from the code. "After" values are worked by hand; no
changed code has run. "LO" is LibreOffice's value in the logged run of
round 2.

## 0. What needs an answer

1. ASK 1 (K 5): the refusal class. None of the 21 fits. I propose a new
   one, `Class::SplitCharacter`, key `split_character`, appended last.
2. ASK 2 (K 5): a piece of no characters inside a pair, `MID` with count
   0. I propose the empty text, as today, since no half is given.
3. ASK 3 (K 4): a start inside a pair, and `?` and `*` beside one. I
   propose the smallest rule and one probe (search-14).
4. ASK 4 (K 4, K 6, K 9): three more probes: find-11, search-13,
   address-15. Each tests a word of the ruling no case has asked.
5. ASK 5 (K 11): an error written as `IRR`'s first argument. I propose
   that it stays the result, and that `#VALUE!` is for an error in the
   area.
6. ASK 6 (K 12): a logical in a cell as the field. I propose that it
   stays `#VALUE!`; K 12 says "written".
7. ASK 7 (K 16): `WORKDAY` with a logical as its days in a cell is
   workday-5, which Excel answered in round 2 (`#VALUE!`, agrees). I
   propose three new lines, not four.
8. ASK 8 (K 15): send mround-19 again beside its twelve probes.

## 1. Does an item's wording change a case that agrees today

With Excel: no. For each of K 1 to K 14 I went through the case lines of
the functions it touches, in the three files. Every line whose value
changes is one of the 22 of section 3.1, and each of them differs from
Excel today or was not read.

Uses no case holds, where the words do more than the cases show:

| Item | Use | Today | By the words |
|---|---|---|---|
| K 1 | MODE(1,,1) | 1 | #VALUE! (asked, mode-8) |
| K 4 | FIND("b","\u{1F600}b",3) | #VALUE! | 3 (ASK 4) |
| K 5 | MID("\u{1F600}ab",2,0) | "" | refused (ASK 2 keeps "") |
| K 6 | SEARCH("","") | 1 | #VALUE!: 1 is one past the end (ASK 4) |
| K 9 | ADDRESS(2,3,1,TRUE,".a") | '.a'!$C$2 | .a!$C$2 (ASK 4) |
| K 11 | IRR(#N/A) | #N/A | #VALUE!, if a written error counts (ASK 5) |

With LibreOffice ten lines that agree today stop agreeing; all are
tagged. They are counted in section 6.

## 2. The changes in emend-calc (K 1 to K 14)

One commit each, with its tests and its comments. Paths are under
`crates/emend-calc/src/eval/`.

### K 1. MODE's missing argument: statistics.rs

- Change: `MODE` reads its arguments one by one; `Item::Missing` is
  `#VALUE!` at its place in reading order, so an error before it comes
  first. `numbers`, shared with `SUM`, is not changed. `MEDIAN` keeps 0
  (median-7 agrees).
- Kept: an empty value a function gives is still 0 to `MODE`. Unread.
- Test: `MODE(0,,1)`, `MODE(1,,1)` and `MODE(1,1,)` are `#VALUE!`;
  `MODE(1/0,)` is `#DIV/0!`; `MEDIAN(2,,4)` is 2.
- Comment: the last choice of the module's list.

### K 2. SMALL's k: aggregate.rs

- Change: in `large`, the check against the count moves before the
  rounding of k. `LARGE` cannot change by it: for a whole count n, k
  rounded up is over n exactly when k is over n.
- Test: small-6 and small-8 to small-11; `LARGE` with k 2.1 and 4.01.
- Test that changes: aggregate/tests.rs 506, `SMALL(C1:C4,4.5)`, from 5
  to `#NUM!`.
- Comment: `SMALL`'s choice, "which is unread" removed.

### K 3. MROUND's logical: math.rs

- Change: the condition that the argument is an area goes; a boolean in
  either argument is `#VALUE!`. That is less code than today.
- A boolean a function gives, `MROUND(1=1,2)`, is refused alike. The
  rule reads values and cannot tell the two apart.
- Tests that change: math/tests.rs 207 and 208, `MROUND(TRUE,2)` and
  `MROUND(5,TRUE)`, to `#VALUE!`; and the table test of the 14
  functions over a written boolean.
- Comments: the module's second paragraph, the `MROUND` entry, its
  choice.

### K 4. FIND and SEARCH in UTF-16 units: text.rs

- Change: `position` takes `start` in units and gives its result in
  units. Inside, it still compares whole characters. The units are
  counted on the text as given, not on its lower case.
- ASK 3, a start inside a pair. With an empty text to find, the start is
  given back, as K 4 and K 6 say. Otherwise the search begins at the next
  whole character: no text to find can begin with a half. Only `?` or
  `*` first in the pattern could match one, and that is unread.
- `?` matches one character, as today. In units it would match one half,
  and `SEARCH("?b","\u{1F600}b")` would be 2 where emend-calc gives 1.
  search-14 asks.
- Tests: find-10, search-12, find-11, a start inside a pair, a result
  after two pairs.
- Tests that change: text/tests.rs 382 (2 to 3), 383 (`FIND` of x from 3:
  4 to 3) and 426 (2 to 3).
- Comment: choice 1 of ruling A.

### K 5. MID and REPLACE in UTF-16 units: text.rs, eval.rs

- Change: start and count are units; one helper turns a unit's place into
  a place in the text, or says it is inside a pair. Then the call is
  refused at the function's name.
- ASK 1, the class. The nearest are `code_page_not_read` (the machine's
  character set) and `cell_refused` (the caller refused a cell). Neither
  is true here. A new class makes 22: the enum (which is
  `non_exhaustive`), `ALL` and its length, `key`, and the test of the
  keys. No existing key moves.
- ASK 2: `MID` with count 0 inside a pair gives the empty text. `REPLACE`
  with count 0 inside a pair would leave two halves, so it is refused.
- `RIGHT` and `LEFT` do not change.
- Tests: mid-9 and replace-10 refused; `MID` of the whole pair (start 1,
  count 2); a piece beginning at a pair's end; a count past the end; the
  two of ASK 2.
- Tests that change: text/tests.rs 362 and 363 (`MID`) and 515
  (`REPLACE`), each to a refusal.
- Comments: choice 1; the text on `LEN`.

### K 6. SEARCH with an empty text to find: text.rs

- Change: for `SEARCH` the start may be at most the length; for `FIND`
  the length plus 1, as today.
- `SEARCH("","")` becomes `#VALUE!` by the words; search-13 asks.
- Test: search-10, search-11, find-7 to find-9, and `SEARCH("","")`.
- Comment: choice 3 of ruling A.

### K 7. WEEKNUM's missing type: dates.rs

- Change: a second argument written empty is 1. A reference to an empty
  cell is still 0, so `#NUM!`; unread.
- Test that changes: dates/tests.rs 941, `WEEKNUM(DATE(2020,1,1),)`, from
  `#NUM!` to 1. Line 940, the type given by reference, stays.

### K 8. WEEKNUM's and YEARFRAC's logical: dates.rs

- Change: the two join `EDATE` and `EOMONTH` in the condition that is
  there already, so in a cell, written, and from a function alike.
- Test: each argument of each, by reference and written; an error before
  the logical comes first.
- Comment: a new entry in the choices.

### K 9. ADDRESS and a full stop: lookup.rs

- Change: in `bare`, a full stop is allowed beside `_` and the
  alphanumerics. emend's lexer takes one in an unquoted qualifier
  (`refs.rs` 396), so the check by the lexer passes it.
- A name that begins with a digit is still quoted. One that begins with
  a full stop is bare by the words; address-15 asks.
- `ADDRESS` then departs from the core's reference repairer, which
  quotes `a.b`. The core is not touched; the comment says so.
- Test: address-10; `[Book1]a.b`; `1.5` still quoted.
- Test that changes: lookup/tests.rs 570, `a.b`, to bare.
- Comments: the module's `ADDRESS` choice, `sheet_text`, `bare`.

### K 10. PV and FV at a rate of -1 and under: financial.rs

- Change: `pv` and `fv` alone take the growth as `(1 + rate)` to the
  power `nper` where the rate is -1 or under; above -1 nothing changes.
  A power that is no real number (`nper` 2.5) or a division by 0 gives a
  value that is not finite, so `#NUM!`, by the check there already.
- `NPER`, `IPMT`, `PPMT` and `PMT` keep their own checks. `IPMT` and
  `PPMT` reach the shared `future_value` only after `PMT`'s check.
- Test: pv-7 (-100), fv-6 (100), pv-9, pv-10, fv-9; and ipmt-8, ppmt-7
  and nper-7 still `#NUM!`.
- Test that changes: `a_rate_of_minus_1_and_below_is_num`, for the two at
  -2. At -1 `FV(-1,3,-100)` becomes 100 and `PV` stays `#NUM!`. In the
  overflow table the lines at a rate of -1E308 stay `#NUM!`: the payment
  times `k` overflows in `pv`, and the growth in `fv`.

### K 11. IRR's error and guess: financial.rs

- Change: an error among the area's values is `#VALUE!`; a guess of -1 or
  under is `#VALUE!`. The order stays: the values' error, the guess's
  own error, no change of sign (`#NUM!`), the guess's range.
- ASK 5: `IRR(#N/A)` stays `#N/A`.
- `RATE`'s guess of -1 stays `#NUM!` until rate-18 is answered.
- Tests that change: financial/tests.rs 270, 272 and 486, to `#VALUE!`.

### K 12. A written logical as the field: database.rs

- Change: `TRUE` is column 1. `FALSE` is column 0, so `#VALUE!` by the
  rule for a number; dsum-13 asks.
- ASK 6: by reference it stays `#VALUE!`.
- Test that changes: database/tests.rs 188, the five with `TRUE`.
- Comment: the field's list.

### K 13. A database's records end at the last row in use: database.rs

- What it costs: code goes. The addition of the rows past those in use
  and `take_empty`, used by nothing else, are removed (about 20 lines).
- How the evaluator learns the row: `Cells::used`, which it asks today
  through `extent_of`. It gives the sheet's last row and column in use,
  over the whole sheet and not the area alone, which is what Excel's 237
  shows. No change to the trait.
- One correction there: `extent_of` gives no row when the area lies
  right of the last column in use, though the sheet has rows. The rows
  must come from the sheet's last row alone. About five lines, and only
  `DCOUNT` with no field can show it.
- "In use" today: the recalculation counts every cell the sheet's XML
  holds, one with a style alone included, and each cell an edit sets.
  K 13 wants a cell with a value or a formula. So `recalc/book.rs`
  leaves out a cell with neither when it works out `used`. That is safe
  for every other reader, since such a cell is empty to all of them.
  The survey's own caller has its own `used`; it takes the same rule, so
  that the two stay one.
- When the caller gives no `used`, the records run to the area's end, as
  today. That is a limit, stated in the comment.
- Test: dcount-9 and dcount-10 in small; an area right of the cells in
  use; a cell with a style alone below the data, through `recalculate`.
- Tests that change: `whole_columns_are_read_to_their_extent`,
  1048575 to 6 and 1048572 to 3.
- The criteria area past its rows in use still takes every record: that
  is another rule, and dcount-13 agrees.

### K 14. TIMEVALUE's minute and second: dates.rs

- Change: `time_alone`'s two kinds of failure become one, so the text is
  refused as `date_text_not_read`. Less code.
- Tests that change: dates/tests.rs 827 and 828, `#VALUE!` to refused.
- Comment: choice 4 of ruling D.

## 3. The case lines

### 3.1 Lines there already whose value changes (22)

| Id | Formula | Today | After | Excel, round 2 |
|---|---|---|---|---|
| mode-7 (0068) | MODE(0,,1) | 0 | #VALUE! | #VALUE! |
| small-11 | SMALL($1:$3,3.5) | 9 | #NUM! | #NUM! |
| mround-17 | MROUND(TRUE,2) | 2 | #VALUE! | #VALUE! |
| find-10 | FIND($1,$2) | 2 | 3 | 3 |
| search-12 | SEARCH($1,$2) | 2 | 3 | 3 |
| mid-9 | MID($1,2,1) | "a" | refused | half a pair |
| replace-10 | REPLACE($1,2,1,"x") | the pair, "xb" | refused | half a pair, "xab" |
| search-10 | SEARCH("",$1,4) | 4 | #VALUE! | #VALUE! |
| weeknum-7 | WEEKNUM($1,) | #NUM! | 11 | 11 |
| weeknum-13 | WEEKNUM($1) | 1 | #VALUE! | #VALUE! |
| weeknum-14 | WEEKNUM(45000,$1) | 11 | #VALUE! | #VALUE! |
| yearfrac-13 | YEARFRAC($1,$2) | 1.0888888888888888 | #VALUE! | #VALUE! |
| yearfrac-14 | YEARFRAC(1,400,$1) | 1.0916552667578658 | #VALUE! | #VALUE! |
| address-10 | ADDRESS(2,3,1,TRUE,$1) | 'a.b'!$C$2 | a.b!$C$2 | a.b!$C$2 |
| timevalue-6 | TIMEVALUE($1) | #VALUE! | refused | 0.4583333333333333 |
| pv-7 | PV(-2,3,-100) | #NUM! | -100 | -100 |
| fv-6 | FV(-1,5,-100) | #NUM! | 100 | 100 |
| irr-14 | IRR($1:$3) | #N/A | #VALUE! | #VALUE! |
| irr-16 | IRR($1:$3,-1) | #NUM! | #VALUE! | #VALUE! |
| dsum-9 | DSUM, field TRUE | #VALUE! | 0 | 0 |
| dcount-9 | DCOUNT, whole columns | 1048572 | 237 | 237 |
| dcount-10 | DCOUNT, 1000 rows | 996 | 237 | 237 |

Their text and tags do not change.

### 3.2 Lines whose tag alone changes (4, 0070.txt)

pv-2, nper-2 and ppmt-2 from `-` to `XL-last-digits`, a new name in the
file's list; rate-6 from `-` to `A7-other-root`.

### 3.3 New lines the ruling names (33, or 34 without ASK 7)

`0068.txt`, 14. K 15's twelve, tag `D5-mround-half`. "Nearest" is the
answer if Excel takes the quotient as the half it stands one unit under:

| Id | Formula | Quotient | Today | Nearest |
|---|---|---|---|---|
| mround-22 | MROUND(0.15,0.1) | 1.4999999999999998 | 0.1 | 0.2 |
| mround-23 | MROUND(0.35,0.1) | 3.4999999999999996 | 0.3 | 0.4 |
| mround-24 | MROUND(0.95,0.1) | 9.499999999999998 | 0.9 | 1 |
| mround-25 | MROUND(1.45,0.1) | 14.499999999999998 | 1.4 | 1.5 |
| mround-26 | MROUND(1.65,0.1) | 16.499999999999996 | 1.6 | 1.7 |
| mround-27 | MROUND(2.05,0.1) | 20.499999999999996 | 2 | 2.1 |
| mround-28 | MROUND(3.15,0.1) | 31.499999999999996 | 3.1 | 3.2 |
| mround-29 | MROUND(3.55,0.1) | 35.49999999999999 | 3.5 | 3.6 |
| mround-30 | MROUND(5.05,0.1) | 50.49999999999999 | 5 | 5.1 |
| mround-31 | MROUND(6.85,0.1) | 68.49999999999999 | 6.8 | 6.9 |
| mround-32 | MROUND(9.35,0.1) | 93.49999999999999 | 9.3 | 9.4 |
| mround-33 | MROUND(12.95,0.1) | 129.49999999999997 | 12.9 | 13 |

I tried nine forms over the five answers with the multiple 0.1 or -0.1.
None gives all five, as planning found. The twelve do separate some of
them: adding half the multiple and then dividing, for one, gives 0.2,
1, 1.5, 1.7, 9.4 and 13 and the lower value for the other six. One more
fact: Excel's 1.2000000000000002 and 7.1000000000000005 are the doubles
of 12 * 0.1 and 71 * 0.1, so Excel does not round its product to 15
digits as emend-calc does. They agree at 15 digits; I propose no change.

The other two of `0068.txt`, and the 11 of `0069.txt`:

| Id | Formula | Inputs | Tag | Today | After |
|---|---|---|---|---|---|
| mround-34 | MROUND(5,TRUE) | | G6-mround-logical | 5 | #VALUE! |
| mode-8 | MODE(1,,1) | | H5-missing | 1 | #VALUE! |
| rept-9 | "<"&REPT("",32767)&">" | | A6-rept-empty | <> | <> |
| rept-10 | "<"&REPT("",32768)&">" | | A6-rept-empty | <> | <> |
| rept-11 | "<"&REPT("",2147483647)&">" | | A6-rept-empty | <> | <> |
| rept-12 | "<"&REPT("",2147483648)&">" | | A6-rept-empty | <> | <> |
| weeknum-15 | WEEKNUM(TRUE) | | G6-logical-cell | 1 | #VALUE! |
| weeknum-16 | WEEKNUM(45000,TRUE) | | G6-logical-cell | 11 | #VALUE! |
| yearfrac-15 | YEARFRAC(TRUE,400) | | G6-logical-cell | 1.0888888888888888 | #VALUE! |
| yearfrac-16 | YEARFRAC(1,400,TRUE) | | G6-logical-cell | 1.0916552667578658 | #VALUE! |
| workday-11 | WORKDAY($1,1) | TRUE | D7-workday | #VALUE! | #VALUE! |
| workday-12 | WORKDAY(TRUE,1) | | D7-workday | #VALUE! | #VALUE! |
| workday-13 | WORKDAY(DATE(2027,3,9),TRUE) | | D7-workday | #VALUE! | #VALUE! |

`G6-logical-cell` then holds written logicals too; the file's header
says so, and the name stays.

`0070.txt`, 8:

| Id | Formula | Inputs | Tag | Today | After |
|---|---|---|---|---|---|
| pv-9 | PV(-1,3,-100) | | A2-rate-below-1 | #NUM! | #NUM! |
| pv-10 | PV(-2,2.5,-100) | | A2-rate-below-1 | #NUM! | #NUM! |
| fv-9 | FV(-2,3,-100) | | A2-rate-below-1 | #NUM! | 100 |
| irr-19 | IRR($1:$3) | -100, #DIV/0!, 60 | A3-irr-error | #DIV/0! | #VALUE! |
| irr-20 | IRR($1:$3,-2) | -100, 60, 60 | A6-guess-below-1 | #NUM! | #VALUE! |
| irr-21 | IRR($1:$3,-0.99) | -100, 60, 60 | A6-guess-below-1 | 0.1306623862918075 | the same |
| rate-18 | RATE(48,-200,8000,0,0,-1) | | A6-guess-below-1 | #NUM! | #NUM! |
| dsum-13 | DSUM, field FALSE | dsum-9's block | F7-logical-field | #VALUE! | #VALUE! |

### 3.4 New lines I ask for (4, ASK 3 and ASK 4, 0069.txt)

| Id | Formula | Inputs | Tag | Today | After | What another answer shows |
|---|---|---|---|---|---|---|
| find-11 | FIND($1,$2,3) | "b", "\u{1F600}b" | A1-astral | #VALUE! | 3 | the start is not counted in units |
| search-13 | SEARCH("","") | | A4-empty-find | 1 | #VALUE! | 1: K 6 does not hold for an empty text |
| search-14 | SEARCH("?b",$1) | "\u{1F600}b" | A1-astral | 1 | 1 | 2: `?` takes half of a pair |
| address-15 | ADDRESS(2,3,1,TRUE,".a") | | G1-address-quote | '.a'!$C$2 | .a!$C$2 | a full stop first is quoted |

`0068.txt` goes from 418 lines to 432, `0069.txt` from 285 to 300 and
`0070.txt` from 137 to 145, dsum-11 included. dcount-9 and dcount-10
keep 237 in the whole workbook: its last row stays 241.

## 4. The tool (K 20): cases.rs

Two small changes, no new state and no new output line:

- indirect-12. One arm of `compare_core` before the one for `Stale`: from
  Excel, with the tag `H2-indirect-self`, and refused by emend-calc, the
  case goes on to the comparison and is counted and listed `refused`,
  its class (`cycle`) beside the word `stale`. Any other stale case, and
  this one if emend-calc gave it a value, stays `stale` and not whole.
- Half of a pair. `results_by_id` gives such a text as `Theirs::Unknown`,
  the state for a value the tool cannot hold, which equals nothing. If
  emend-calc refuses the case it is `refused`, with Excel's text shown
  as the opener escaped it; if it gives a value it is `differ`. An
  escape that does not read stays `not_read`.
- Tests: each of the two, whole; the same two with a value from
  emend-calc, `stale` and `differ`; another tag stale.
- The tool's tests of the case files' counts and tags take the new
  figures.

Expected of round 2's results read again, with the case files of 6c477ab
and the staged workbooks, each file whole (exit 0):

| File | Agree | Differ | Refused | What still differs |
|---|---|---|---|---|
| 0068r2 | 38 | 1 | 0 | mround-19 |
| 0069 | 268 | 1 | 14 | rept-7 |
| 0070 | 104 | 21 | 9 | K 17's nine and K 18's twelve |

Round 1's 387 stay at agree 385, differ 0.

## 5. The stage (K 21)

`<corpus>/work/excel-check-m12-<utc-date>-r3/`, its zip beside it, made
as round 2's was: the opener unchanged, a README, a checklist, the
manifest, three workbooks.

| Workbook | Cases | What |
|---|---|---|
| cases-0068r3.xlsx | 20 | 2 controls, 3 changed, 14 new, mround-19 |
| cases-0069r3.xlsx | 29 | 2 controls, 12 changed, 15 new |
| cases-0070r3.xlsx | 21 | 2 controls, 7 changed, 4 of new tag, 8 new |

70 cases; 65 if ASK 4's three, search-14 and mround-19 are not taken.

- The three are subsets the driver takes from the case files by a list
  of ids, as `0068r2.txt` was. The subset of `0070.txt` leaves out the
  header line `# not-sent: dsum-11`: the tool refuses an id that is no
  case.
- In the small workbook of 0070 the sheet's last row in use is 21, so
  dcount-9 and dcount-10 must both give 17 there, not 237. That is a
  second reading of K 13 at another size.
- mid-9 and replace-10 come back as halves again, and are read by
  section 4's rule.
- The checklist has round 1's first lines and no recheck by hand: J 3
  and J 4 settled both.

## 6. The dry run and the logged run

One driver, from round 2's, with these changes:

- The gate, the tests on the host and i686, the core's budget and the
  counts over the 39, as before. No corpus workbook calls one of the 89,
  so the counts stay. The `--whole` output gains six lines of 0 if ASK 1
  is accepted, one for each key a class has; the driver compares it with
  the base after taking out those six and names them.
- The LibreOffice reference run of all three files, since each changes.
  Expected over the lines there already, from LO's values today:

  | File | Agree | Differ | Refused | Against round 2 |
  |---|---|---|---|---|
  | 0068 | 336 | 80 | 0 | mode-7, small-11, mround-17 stop agreeing |
  | 0069 | 222 | 47 | 14 | find-10, search-12, mid-9, replace-10, weeknum-13, weeknum-14 stop; search-10 and weeknum-7 begin; timevalue-6 refused |
  | 0070 | 81 | 45 | 9 | irr-14 stops; pv-7, fv-6 and dsum-9 begin |

  LO's values for the 37 new lines are not known; every one is tagged.
- Round 1's and round 2's results read again (section 4's table).
- The Excel route without Excel over the three staged workbooks, one
  value planted, and the control with a line dropped.
- The stage, its sha256 list and the zip.

## 7. The sizes

- The core: 456344, unchanged; nothing under `crates/emend` is touched.
- `emend-calc`: 331064 and 480020 now. Round 2's seven changes added 1128
  and 1592. These are twice as many and small, three of them take code
  away, and K 5 adds a class and a helper. I expect each to move by less
  than 3000 bytes. That is a guess from round 2, not a measurement; the
  driver prints the figures for P4.

## 8. The commits

1 to 14. K 1 to K 14 in order, each with its tests and comments; K 5's
holds the new class, K 13's the survey caller's `used` too.
15. The cases tool (K 20), with its tests.
16. The three case files, with the counts in the tool's tests.

Nothing is run against LibreOffice between them. All stay local.

## 9. Carried to P4, no code

The documents state K 13's formats and K 14, K 17, K 18 and K 19. K 14
and K 17 to K 19 are not in the P4 note, which was written before them.
