# Stop report: M12 part 4, round 3 (specs/0071 rulings K and L)

The code is done as sixteen local commits, and the one dry run passed: 242
checks and controls as expected, 0 not as expected, 0 FINDING lines.
Nothing is pushed; origin's main is 6f23cdd, 44 commits behind a9c0158. No
logged run was made. In "run.log N" below, N is a line of the dry run's log.

## Commits

- Doc commit of ruling L: 0fcdbeb, the spec alone, sha256 ffc615dc...
- 59ae5a8 K 1 MODE; dc88939 K 2 SMALL; 2071fe1 K 3 MROUND; 5e38e98 K 4 FIND
  and SEARCH; 8a25442 K 5 MID and REPLACE, with the class split_character;
  53e8008 K 6 SEARCH; 686f956 K 7 WEEKNUM's type; 04dadef K 8 WEEKNUM and
  YEARFRAC; a00eb7e K 9 ADDRESS; 0aea17a K 10 PV and FV; fe394d7 K 11 IRR;
  21c223d K 12 the field TRUE; fb308fc K 13 a database's last row; 9b050e5
  K 14 TIMEVALUE.
- e94b7a2 K 20 the cases tool; a9c0158 the case lines: 14, 16 and 9 new;
  pv-2, nper-2 and ppmt-2 take the tag XL-last-digits, rate-6 the tag
  A7-other-root.

Ruling L's three points against the note: recalc/book.rs is not changed
(L 9), and the two probes are dsum-14 (L 6) and weeknum-17 (L 10).

## The dry run

Log: 3895 lines, sha256
62d4ae19a6c1c1a0bad7ee946e2f0a3d03d9f92abb69ba86e177ecfeca6d5160; driver
sha256 f92e219151ac77cc32f3cddd6c1444b448c8a6e439d2634a2d688704c75f0c30.

- Gate: PASS on each of its nine steps.
- Tests, both targets: emend-calc 350, calc-survey 149, ref-survey 31.
- Core budget: 989560 - 533216 = 456344, unchanged.
- emend-calc's sizes: 330900 without recalculate (was 331064, -164) and
  479628 with it (was 480020, -392).
- The counts over the 39 are the record's. The --whole output gains six
  lines, one for each key of split_character, each 0; without them it is the
  base's byte for byte.

### The case files against LibreOffice

| File | Lines | agree | differ | refused | Over round 2's lines |
|---|---|---|---|---|---|
| 0068 | 432 | 336 | 94 | 0 | 418: 336, 80, 0, as the note expected |
| 0069 | 301 | 227 | 58 | 14 | 285: 222, 47, 14, as the note expected |
| 0070 | 146 | 85 | 50 | 9 | 137: 81, 45, 9, as the note expected |

No case differs or is refused untagged.

The new lines (emend-calc, then LibreOffice; run.log 3004 to 3017, 3215 to
3230 and 3383 to 3391):

- Agree: rept-9 to 11 `<>`, search-13 #VALUE!, search-14 1, pv-9 and pv-10
  #NUM!, fv-9 100, dsum-13 #VALUE!.
- mround-22 to 33 all differ: emend-calc gives the lower multiple and
  LibreOffice the upper in each of the twelve.
- The rest differ: mround-34 #VALUE!, 5; mode-8 #VALUE!, 1; rept-12 `<>`,
  #VALUE!; weeknum-15 #VALUE!, 1; weeknum-16 #VALUE!, 11; weeknum-17 #NUM!,
  #VALUE!; yearfrac-15 #VALUE!, 1.09166666666667; yearfrac-16 #VALUE!,
  1.09315068493151; workday-11 and workday-12 #VALUE!, 2; workday-13
  #VALUE!, 46456; find-11 3, 2; address-15 `.a!$C$2`, `'.a'.$C$2`; irr-19
  #VALUE!, #DIV/0!; irr-20 #VALUE!, 0.130662386291808; irr-21
  0.1306623862918075, 0.130662386291806; rate-18 #NUM!, #N/A; dsum-14
  #VALUE!, 0.

### Excel's earlier rounds read again

| Round | File | agree | differ | refused |
|---|---|---|---|---|
| 1 | 0068 | 385 | 0 | 0 |
| 2 | 0068r2 | 38 | 1 (mround-19) | 0 |
| 2 | 0069 | 268 | 1 (rept-7) | 14 |
| 2 | 0070 | 104 | 21 | 9 |

Each file in the table exits 0, as the note expected. Of the 22 changed lines 19 agree with
Excel's round 2; mid-9, replace-10 and timevalue-6 are refused. The 21 of
0070 are nine of the six functions of K 17 and twelve of IRR and RATE.
indirect-12 is refused, not stale. Round 1's 0069 and 0070 stay not read,
exit 1: Excel never opened them.

### The stage (dry, under the run's directory)

72 cases: 20 of 0068, 30 of 0069, 22 of 0070. The opener is P1's,
unchanged. The route without Excel gave agree 18, 24 and 20, one difference
(the planted weeknum-7) and three refusals (mid-9, replace-10,
timevalue-6). The zip is 19479 bytes, sha256
8b1f96daba0a8407879fb48d53424f6e03d11a9fba084d95d87b433a884f5391. In the
stage's 0070 workbook dcount-9 and dcount-10 must both give 18, not the
note's 17: ruling L 6's probe adds a row, so the last row in use is 22. In
the whole file they stay 237.

## Points for planning

1. Before the dry run the driver's checks were tried with the gate, tests,
   sizes, --whole and LibreOffice left out or stubbed. The first trial
   showed the driver reading emend-calc's value for a new line of 0070 one
   row off, since the results lines leave out dsum-11. All 114 of that
   trial's checks passed; I saw it by reading irr-19's value. The driver was
   corrected before the dry run; no code changed for it.
2. K 9: the emend core's lexer reads no name that begins with a full stop,
   so `bare` asks it about the name with each `.` as `_`. address-15 asks
   Excel.
3. K 10: `PV` at -1 divides by 0 and gives #NUM!, and `FV(-1,3,-100)` is
   100, as the note has them.
4. A logical a function gives is refused by K 3 and K 8, and its comment
   says it is unread (L 11). K 12's `TRUE` from a function is read as the
   first column; that is unread too, and the comment does not say so.

5. Gaps in the sixteen commits, found by the independent check and
   confirmed by me. No code behaviour is wrong; none is fixed yet:
   a. `eval/text.rs` still says, under `LEN`, that other text functions
      over characters outside the basic plane are unread. The note's K 5
      listed that text to change, and I missed it.
   b. The note's test of a cell with a style alone, through
      `recalculate`, is not there. I dropped it with the change to
      `recalc/book.rs`. L 9 keeps such a row in use, so a test of that
      rule, with the count the other way, would still be right.
   c. `financial.rs` cites irr-16 for a guess "at -1 or below", where
      Excel answered -1 alone; and it does not say that `#NUM!` for `PV`
      at -1 and for a power that is no real number is unread. irr-20,
      pv-9 and pv-10 ask these.
   d. `database.rs` does not say that a logical a function gives is
      unread (point 4).

## Asked

1. Whether to make one commit of comments and one test for point 5 before
   the logged run. I propose it: no value changes, emend-calc's tests go
   from 350 to 351, and the driver takes that commit and count.
2. The word for the ONE logged run, mode `run`, which stages under the work
   directory.

## The independent check, verbatim

A fresh subagent, given the spec, the design note, the diff, the log, the
driver and the draft of this report. After it, the draft gained the tag
changes, round 1's not-read files, point 1's third sentence, point 5 and
the first question.

**1. PARTLY: every ruled behaviour is in the diff and nothing unruled was found. One promised test and one promised comment are missing, and some comments are loose.**

I read the diff against the spec and compared the comments with Excel's round 2 results file.

- **K 1 to K 4:** done. In K 2, moving the check before the rounding cannot change `LARGE`.
- **K 5, L 1, L 2:** the code is done; `split_character` is 22nd and last. **Gap:** the note's K 5 lists "the text on `LEN`" among the comments to change. It was not changed: `eval/text.rs` line 24 still says "other text functions over such characters are unread". That is now false for `FIND`, `SEARCH`, `MID`, `REPLACE` and `RIGHT`.
- **K 6 to K 9:** done. K 8's comment was added inside entry 9, not as the "new entry" the note names.
- **K 10:** done. The shared helper now has a branch for rates of -1 and under. Its other callers (`payment`, `RATE`'s iteration) stay above -1, so they do not change.
- **K 11, L 5; K 12, L 6:** done.
- **K 13, L 9:** the code is done and `recalc/book.rs` is untouched. The survey's caller already counts every cell, so it needed no change. **Gap:** the note lists a test of "a cell with a style alone below the data, through `recalculate`". L 9 keeps that behaviour and `database.rs` states it, but no such test is in the diff, and `recalc/tests.rs` has no `DCOUNT` test.
- **K 14:** done.
- **K 15, K 16, L 3, L 4, L 6 to L 8, L 10:** 39 new lines (14, 16, 9), as ruled. mround-19 is staged again.
- **K 17, K 18:** the four tags are changed; no code change, as ruled.
- **K 19:** needs no code.
- **K 20:** done, with tests of both arms and their opposites.
- **K 21:** the stage has the ruled composition.
- **L 11:** done for K 3 and K 8.

Comments on Excel:

- `financial.rs` says a guess "at -1 or below" is `#VALUE!` in `IRR`, "as Excel gave (irr-16)". Excel answered -1 alone; irr-20 (-2) is still to be asked.
- `financial.rs` states `#NUM!` for a power that is no real number and for a division by 0 without marking it unread. pv-9 and pv-10 still ask it.
- `database.rs` says a logical a function gives "is read alike", without saying it is unread. The report admits this.
- I found no comment giving a value Excel did not give for a case it cites.

Cosmetic: three edited comment lines, two in `financial.rs` and one in `lookup.rs`, were left unwrapped.

**2. YES: the log holds the lines sections 5 and 6 require, with the required results.**

| Requirement | Log line(s) | Result |
|---|---|---|
| Gate | from 1119 | PASS on nine steps, privacy run separately |
| Tests, host and i686 | 1499, 1659, 1701; 2083, 2243, 2285 | 350, 149, 31 on each |
| Core budget | 2379 | 456344 |
| Sizes | 2726, 2727 | 330900 and 479628; each moved by less than 3000 |
| Counts over the 39 | 2729 to 2792 | the record's; six new keys, each 0; the rest byte-identical to the base |
| LibreOffice over the older lines | 2985 to 3376 | 336/80/0, 222/47/14, 81/45/9, as the note expects |
| Round 1 again | 3422 to 3503 | 385 agree, 0 differ |
| Round 2 again | 3504 to 3660 | 38/1/0, 268/1/14, 104/21/9, each exit 0 |
| Route without Excel | 3661 to 3857 | planted weeknum-7 found; dropped line gives exit 1 |
| Stage and zip | 3858 to 3886 | seven files, hashes, 72 cases |
| Summary | 3887 to 3895 | 242, 0, 0; exit 0; 0 home paths |

Limits, not failures:

- The log gives hashes for the README and checklist, not their text. I read both in the dry stage: the checklist has no recheck by hand, as required.
- The log does not print the staged formulas, so planning must read them from the workbooks (K 21).
- Round 1's 0069 and 0070 comparisons exit 1, as the driver expects, because Excel never opened those workbooks.

**3. YES, with small remarks: I found no wrong number or misquoted string.**

- **Hashes:** I recomputed the log's, the driver's and the spec's; all match. The zip's hash and 19479 bytes are the log's.
- **Commits:** the sixteen hashes and their items match git; 44 commits ahead of origin.
- **242:** I counted the lines ending "as-expected" from line 899 on: 242.
- **Line ranges:** 3004 to 3017, 3215 to 3230 and 3383 to 3391 begin and end on the right cases.
- **LibreOffice values:** all 39 new lines match, including the twelve lower and upper multiples.
- **Tables:** the figures match. File sizes derive as 418+14, 285+16 and 137+9.
- **"19 agree" of 22:** derived as 3 of 3, 9 of 12 and 7 of 7; the other three are refused, as named.
- **"nine" and "twelve":** I counted the 21 differ lines: nine for the six functions, twelve for `IRR` (4) and `RATE` (8).
- **Stage:** 20, 30 and 22 cases; 18, 24 and 20 agree; three refusals. The 18 for dcount-9 and dcount-10 is checked in the log.

Points for planning:

- **Point 1:** supported by the trial logs, not by the dry run's log. In t1, irr-19 shows `#NUM!`; in t2 and the dry run it shows `#VALUE!`. The driver text in t2 adds the reason about "a case not sent". The trial driver leaves out the gate, tests and sizes and stubs `--whole` and LibreOffice. Both trials name the code commit a9c0158. The report omits that t1 also ended "all as expected: yes" (114 checks), so no check caught the slip.
- **Point 2:** supported by the core's `refs.rs`, where an identifier cannot start with a full stop.
- **Point 3:** supported by the note's K 10, the new test and log lines 3383 to 3385. The log has no line for `FV(-1,3,-100)`; the note alone gives its 100.
- **Point 4:** true of the comments.

Omissions: the report does not mention the four tag changes in a9c0158, the missing style-only test, or the stale `LEN` sentence.
