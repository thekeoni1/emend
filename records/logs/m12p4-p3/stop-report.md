# Stop report: M12 part 4, round 3's differences (specs/0071 ruling O)

The seven changes are seven local commits, and the one dry run passed: 159
checks and controls as expected, 0 not as expected, 0 FINDING lines.
Nothing is pushed; origin's main is 6f23cdd, 57 commits behind db93d17. No
logged run was made and nothing is staged for Excel.

## Commits

- Doc commit of ruling O: a670e73, the spec alone, sha256 66e59db8...
- 6d43e2c O 1 MROUND; 8634cda O 2 REPT; c436468 O 3 RATE; 9d61e1d O 4 PV;
  393d992 O 5 SEARCH; f37eedb O 6 ADDRESS; db93d17 O 7 the field TRUE in a
  cell.

Each holds its change and its unit tests; fmt, clippy and emend-calc's 352
tests passed before each commit (the outputs of clippy and the tests are
kept as per-commit/ beside this report; fmt printed nothing to keep). The two notes of round 3's verification
went with f37eedb (the long comment line of eval/lookup.rs) and db93d17 (a
row with a style alone, eval/database.rs), so there is no commit of
comments.

## The dry run

Log: 2621 lines, sha256
aa44df882b27b17d34c150c1826ed459dbacaceabdd54dcaead31297d9c8e3e1; driver
sha256 eb521ea624b473e364a82a269443800776e46e864da790671ae53f45b6e81f6a.

- Gate: PASS on each of its nine steps.
- Tests, both targets: emend-calc 352 (was 351), calc-survey 149,
  ref-survey 31.
- Core budget: 989560 - 533216 = 456344, unchanged.
- emend-calc's sizes: 332940 without recalculate (was 330900, +2040) and
  481412 with it (was 479628, +1784).

### The three rounds read again

| Round | Cases file | Read | Agree | Differ | Refused | Agree now and not before |
|---|---|---|---|---|---|---|
| 1 | 0068 | 387 | 385 | 0 | 0 | none |
| 2 | 0068r2 | 41 | 39 | 0 | 0 | mround-19 |
| 2 | 0069 | 285 | 269 | 0 | 14 | rept-7 |
| 2 | 0070 | 136 | 104 | 21 | 9 | none |
| 3 | 0068r3 | 20 | 18 | 0 | 0 | mround-19, mround-22 to mround-28 |
| 3 | 0069r3 | 30 | 25 | 0 | 3 | address-15, rept-12, search-14 |
| 3 | 0070r3 | 22 | 16 | 4 | 0 | dsum-14, pv-9, rate-18 |

Read counts the two controls. In round 3 the differences are pv-2, nper-2,
ppmt-2 and rate-6 and the refusals mid-9, replace-10 and timevalue-6, the
seven of O 8. In rounds 1 and 2 no case that agreed before differs or is
refused now; "before" is the comparison with the code of 2bc2757. Round 1's
0069 and 0070 stay not read, since Excel never opened them.

## Points for planning

1. "Its case lines' expectations" (O 9): the case files hold no expected
   values, so no case line changes. The expected figures are in the driver.
2. O 5: a question mark or a star may now begin inside a pair. So
   `SEARCH("*x",<pair>x,2)` is 2 where it was 3, and
   `SEARCH("*",<pair>,2)` is 2 where it was #VALUE!. Both follow from the
   rule; Excel was not asked, and the comment says so.
3. O 6 is read by its words: the sheet text's own first character. A name
   that begins with a full stop after a workbook part, `[Book1].a`, stays
   bare, as it was. The comment says it is unread.
4. O 4 holds at the rate -1 with a count above 0, whatever the payment and
   the future value. `PV(-1,0,-100,50)` is -50 and `PV(-1,-3,-100)` -100,
   by the formula as before.
5. The dry run leaves out what O 10 does not name: the counts over the 39,
   the LibreOffice run, the route without Excel and a stage. The LibreOffice
   figures are not measured since values changed.
6. The driver runs its three parts side by side. Its checks were tried
   once before the dry run with the gate, tests and sizes left out: 82 as
   expected, 0 not. It has no check that can print a FINDING line, so
   that count of 0 says nothing.
7. O 1's rule now applies to every multiple, though Excel was asked 0.1
   alone; math.rs states it.
8. Two comments fall short, found by the independent check and confirmed
   by me; no value is wrong and neither is fixed yet. financial.rs: "A
   power that is no real number is `#NUM!`" covers FV too, where Excel was
   not asked, and FV's own division by 0 (rate -1, a count below 0),
   `#NUM!`, is no longer mentioned. database.rs: FALSE in a cell was not
   asked, and the comment does not say so.

## Asked

1. Whether to make one commit of comments for point 8 before the logged
   run. I propose it; no value changes.
2. Whether the logged run is this driver's as it stands, or adds the
   LibreOffice run and the counts over the 39.
3. The word for the ONE logged run.

## The independent check

A fresh subagent, given ruling O, the diff, the messages, the log, the
driver and the draft of this report. After it, the draft gained the place
of the per-commit outputs, point 4's condition, point 6's last sentence,
points 7 and 8 and the first question, and lost a forecast in point 5. Its
answer, verbatim:

**1. Does the diff do what ruling O says, and nothing else? PARTLY.** The code does; two comments fall short. I read the code and ran no tests. code.diff equals git's a670e73..db93d17.

- **O 1:** matches (math.rs, `multiple`). I recomputed the sixteen quotients. The eight rounded up fall short of a half by 2^-52 to 2^-48. The seven rounded down fall short by 2^-47 or more. 7.05 is exact. The limit is stated.
- **O 2:** matches. Counts are truncated first, so 2147483647.9 is accepted.
- **O 3:** matches. The comment says below -1 is unread for RATE. A count of 0 or below still gives #NUM! first.
- **O 4:** matches. Only PV, at exactly -1 with a count above 0, changes.
- **O 5:** matches. `?` is one unit and `*` any run of units. The matcher moved from criteria.rs to text.rs; the shared `wildcard` is unchanged. The limit for other functions is stated.
- **O 6:** matches. A last full stop, and one after a workbook part, stay bare and are marked unread.
- **O 7:** matches: TRUE in a cell is column 1, FALSE is #VALUE!.
- **O 8:** nothing in the diff touches these cases.
- **O 9:** one commit per change, each with tests. Both notes went in with f37eedb and db93d17. No case file changed; the driver holds the expected counts and ids.

Comment defects:
- **financial.rs:** the old text marked two outcomes "unread". The new text says a power that is no real number is #NUM! "as Excel gave for `PV(-2,2.5,-100)`". That sentence covers PV and FV, but Excel was not asked the FV case. The division by 0 left in FV (rate -1, negative count), #NUM! by my reading, is no longer mentioned.
- **database.rs:** it says Excel gave #VALUE! for a written FALSE (dsum-13), but not that FALSE in a cell was never asked.

The other Excel claims I checked in the new comments match the results files (mround-15, 16, 19, 20, 22 to 33; rept-7, 9 to 12; rate-18; irr-16, 20; pv-9, 10; search-14; address-15; dsum-9, 13, 14).

**2. Does run.log hold every line O 10 requires, with the wanted results? YES.**

- Gate: nine PASS lines after 630, checks at 640, 643, 644.
- Tests: host 1013, 1173, 1215; i686 1599, 1759, 1801 (352, 149, 31 on each).
- Budget: 1899-1900 (456344). Sizes: 2246-2247 (332940, 481412).
- Round 1: 2300, 2304; 0069 and 0070 not read, 2330, 2356.
- Round 2: 2387, 2391; 2432, 2436; 2493, 2497.
- Round 3: 2528, 2532-2534; 2564, 2568-2570; 2601, 2605-2607. The only differences are pv-2, rate-6, nper-2, ppmt-2 (2592-2595). The only refusals are mid-9, replace-10, timevalue-6 (2556-2558).
- Totals: 2614-2616 (159, 0, 0). Exit status 0: 2620.

Checks weaker than their words:
- "FINDING lines: 0" cannot be anything else: the driver defines `finding` but never calls it.
- "PASS once for each of its nine steps" counts distinct names, so a repeated PASS would not be caught.
- "they are seven" and "the last doc commit is ruling O's" compare the driver's own constants.
- Round 1's 0069 and 0070 say "as before", but no earlier output is compared.
- "Agree" includes agreement to 15 digits: MROUND(1.15,0.1) is 1.2 here and 1.2000000000000002 in Excel.

None of these hides a failure that I found. The lost-agreement check is sound: its states are tied to both summaries, and it has a control.

**3. Does every number and quoted string in draft-report.md appear in a primary? PARTLY.** The hashes, line count, test counts, budget, sizes and deltas, the three-round table, the commit list, 57 commits, and the trial's 82 and 0 all check.

- **Unsupported:** "fmt, clippy and emend-calc's 352 tests passed before each commit". No log I was given or found shows it. run.log tests only the final commit. The seven commits are stamped 08:47:19 to 08:47:55, 5 to 9 seconds apart, so any such runs were made earlier and need their own log.
- **Misleading:** "0 FINDING lines" is offered as a result, but the driver cannot print one.
- **Incomplete:** point 4 says O 4 holds "whatever the payment and the future value" but omits the condition of a count above 0. By the tests, PV(-1,0,-100,50) is -50 and PV(-1,-3,-100) is -100.
- **Prediction stated as fact:** the LibreOffice figures "will have moved". The report does say they are not measured.
- **Omitted:** the two comment defects above. Also, the O 1 rule now applies to every multiple though Excel was asked 0.1 alone; math.rs says so, the report does not.
