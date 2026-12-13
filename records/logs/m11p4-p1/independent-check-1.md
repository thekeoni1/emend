**Independent check: M11 part 4 P1 (specs/0064, rulings A to D)**

**Verdict:** The diffs do what ruling A and rulings B, C and D ask, and I found no change outside that scope. The logs hold every line the spec and rulings require, and every summary count I recounted matches. Every number and hash in draft-README.md that I could trace appears in a primary. Four things need attention:

- one README subject that no primary in <scratch> supports;
- one imprecise line range in the README;
- an incomplete list of what this check was given;
- a few small gaps in tests and comments.

None of them is a defect in the code that I could show. I disagree with nothing that planning ruled.

## 1. Do the diffs do what ruling A and rulings B, C and D say, and nothing else?

**Scope: yes.**
- **c8f6d12** touches ROADMAP.md, specs/0063 and specs/0064 and nothing else (commit-c8f6d12.stat; run.log 788-794).
  - spec-0064.md's sha256 is dd971ef9... and spec-0063.md's is 62bb9a59.... Both equal the hashes in the commit message.
  - The added spec text equals spec-0064.md line for line; the diff's only difference is the hunk header.
  - I could not recompute the ROADMAP hash (87c598ea...), because that file is not in <scratch>.
- **99dbea1** holds ruling S 1 (spec-0063.md 832-835) and nothing of P1:
  - two tests, B3:C3 and C2:C3 of the merged range B2:C3 (commit-99dbea1.diff 20-46);
  - the corrected comment in compare.rs (diff 53-60).
  - This satisfies ruling A 7. I cannot see the `merged()` fixture, so I cannot settle that C3 holds 5. The tests passed on both targets (run.log, the test lines for the two merged-range tests).
- **c9e170b** touches only emend-calc's files plus one tool test (commit-c9e170b.stat). In the tool test, `DATE(1)` became `LEFT(1)` (diff 1305-1322), which ruling C 5 accepted.
  - The `SkipSubtotals` delegation in aggregate.rs (diff 118-135) is needed so that the new trait methods pass through. It is not out of scope.
- **2e3ba10** touches only tools/calc-survey, which matches ruling A 6.
- **b89f4c3** touches only crates/emend-calc (stat). It is a new commit, not an amend, as ruling C 4 asks.

**Rule by rule:**
- **Ruling A 2:** Cargo.toml adds `"dates"` and nothing else (c9e170b diff 21-32). run.log 842-843 checks it, including `dates = []`. No file of crates/emend changed in the range (run.log 845).
- **Ruling A 3:** the trait gains `date_system` (default Y1900) and `today` (default None), both with default bodies (c9e170b diff 72-89).
- **Ruling A 4 and B 1:** the two classes are appended to `Class::ALL`, which now holds 14 (diff 92-125). Each has a test:
  - `today_is_the_callers_date_or_refused`;
  - the DATEVALUE refusal test;
  - `the_new_classes_are_in_the_one_list`.
  - Part 2's coercion is unchanged: `DAY("2020-01-15")` gives #VALUE! (dates tests, c9e170b diff 815).
- **Ruling C 2:** the class is renamed to `DateTextNotRead` with key `date_text_not_read` (b89f4c3 diff 20-52). No `Regional` or `date_order_regional` survives in any context or added line of b89f4c3. I grepped the diff and found none.

**Date arithmetic, worked at the boundaries** (dates.rs, c9e170b diff 223-680). I assume emend's `DateTime::serial` uses Excel's numbering. emend::dates is not in <scratch>, so that assumption rests on the tests' expected values (for example 2020-01-01 = 43831), which passed.
- **Serials 0, 59, 60 and 61:**
  - `civil` special-cases 0 as (1900,1,0) and 60 as (1900,2,29).
  - `first_of_month(1900,2)` = 32 and `(1900,3)` = 61, so `DATE(1900,2,29)` = 32+29-1 = 60.
  - WEEKDAY is `(day+6) mod 7`. It gives serial 0 = Saturday (7), serial 1 = Sunday (1), serial 60 = 4 and serial 61 = Thursday (5). In the 1904 system, 0+1462 gives Friday.
  - The tests at c9e170b diff 776-787 and 879-881 agree.
- **Serial 2958465:** `last()` is 2958465 in the 1900 system and 2957003 (= 2958465 - 1462) in the 1904 system.
  - `whole_day` accepts ms < (last+1)*86400000. So 2958465 is read and 2958466 is #NUM!.
  - `DATE(9999,13,1)` reaches year 10000, `first_of_month` gives None, and the result is #NUM!.
- **Month 0 and month 13:** `add_months(2020,1,-1)` = (2019,12) and `add_months(2020,1,12)` = (2021,1).
  - Before 1900: `DATE(1900,0,31)` takes base -30 (cycle shift 2299, minus 146097, minus the phantom day) and gives 0. `DATE(1900,0,30)` gives -1, so #NUM!.
- **Day 0:** `DATE(1900,1,0)` gives 0, as Excel does. In a text, day 0 is #VALUE! (`day_of`, b89f4c3 diff 245-258).
- **Other rules:**
  - WEEKDAY takes types 1, 2, 3 and 11 to 17; any other type is #NUM!.
  - EDATE and EOMONTH clamp to the month's length.
  - NETWORKDAYS takes its holidays as an area or as one value, removes duplicates, and gives a negative count when the end is before the start.
  - TODAY is refused when the caller gives no date.
  - These all match the spec (spec-0064.md 98-104) and the module document (c9e170b diff 157-221).

**Ruling C 1, the text reader** (b89f4c3 diff 270-352):
- `read_form` reads only the three forms:
  - year, month, day with a 4-digit year, a 1-2 digit month and day, and the same separator twice;
  - day, month name, year with a 1-2 digit day and a 4-digit year;
  - month name, day, a comma and year.
- `day_of` gives #VALUE! for:
  - month 0 or month 13 (13 passes `number(m,2)`, then fails `1..=12`);
  - day 0;
  - 30 February;
  - 1899-12-31 in the 1900 system (serial 0 is rejected by `s >= 1`).
- `may_be_a_date` requires an ASCII digit and then one of: a month word or `sept`, `:`, am/pm/a/p as a run of letters, or two or more digit runs. Worked cases:
  - "12345" has one run, so #VALUE!.
  - "1.5" has two runs, so it is refused.
  - "15 Jan 20" has a 2-digit year; `year()` fails, and the month word plus a digit make it refused.
  - "January 15, 2020 10:00": the year part fails, so it is refused (colon and month).
  - "10000-01-01" is refused; Excel gives #VALUE!. This is a conservative refusal, not a wrong value.
- Reading a "word" as a run of ASCII letters (so `5PM` holds `pm`, and `5a` holds `a`) is the implementer's reading. It is stated as choice 8 (b89f4c3 diff 76-81), and planning did not rule on it explicitly. Flagged for planning.

**Ruling C 3, the tests** (b89f4c3 diff 354-388): every case has a refused text and its #VALUE! twin. I checked each twin:
- the digit: ("Jan 5","Jan"), ("5 pm","pm"), (":5",":"), ("1 Jan","one Jan");
- the month word: ("15 Jan","15 Jab"), ("15 sep","15 se"), ("15 Sept","15 Septe"), ("15 September","15 Septembe");
- the colon: ("10:","10"), ("1:","1;");
- am/pm/a/p: ("5 pm","5 pn"), ("5 AM","5 AN"), ("5 a","5 b"), ("5 p","5 q"), ("5PM","5PMX");
- the second run: ("1 2","12"), ("1.5","15"), ("1-2","12-"), ("1/15/2020","1152020").

Each "not" text lacks exactly the feature under test and falls to #VALUE!. The commit message's claim that the test count is unchanged holds: `refused_as_not_read` is a helper, not a `#[test]`, and the dates count is 24 (run.log 1603).

**Ruling A 6, the tool** (2e3ba10):
- The epoch comes from `workbook.date1904`. I cannot see where that field is parsed.
- Today's date is the cached value of cells whose whole text is `TODAY()`, the master's text for a member. It is given only when there is at least one such cell and every one holds the same number (`today_of`, diff 117-125). Tests are at diff 162-204.
- The comparison is not widened.

**Small gaps (not defects):**
- **Choice 5 has no direct test.** Nothing tests a boolean read as a number in EDATE, EOMONTH, or NETWORKDAYS's start and end. `NETWORKDAYS(...,TRUE)` = 23 (c9e170b diff 953) shows only that a TRUE holiday is not #VALUE!: serial 1 lies outside the range, so a skipped TRUE would also give 23. The spec asks for a test of "each argument rule" (spec-0064.md 107).
- **A stale test comment.** The comment "The same date twice counts once" (c9e170b diff 940-941) sits above an assertion that the union `(A3,A3)` is refused. The duplicate rule is actually tested in `networkdays_holidays_duplicated_in_an_area`.
- **A stale driver comment.** m11p4-p1-run.sh line 33 says the code commit's "parent is the evaluator's commit". For dry2 and the logged run that is no longer true: the parent is the tool's commit. The check itself is right (run.log 774). Line 6 also still lists four code commits.
- **Things I cannot settle from these files:** emend::dates' conversion, the `merged()` fixture, `workbook.date1904`'s parsing, and how Excel itself treats the choices marked [C].

## 2. Do the logs contain every line the spec and rulings require?

Yes.
- **Commits (ruling A 9):** run.log 766-890. It holds `git log -6`, each parent from b89f4c3 back to 7808221 and 30b779d, each commit's files, and the message and ASCII checks with their controls. This includes the ruling C commit's files and message (lines 34-35 of the dry2 additions).
- **Tests on both targets:** I recounted the `test ... ok` lines per cargo block myself:
  - lexer 27 and 27;
  - repair 31 and 31;
  - emend-calc 138 and 138;
  - calc-survey 66 and 66;
  - ref-survey 31 and 31.
  - By module, my counts match the log: parser 17, eval 34, aggregate 14, area 7, criteria 8, dates 24, functions 15, lookup 9, value 10. They sum to 138.
  - Every dates test appears on both targets 2 times.
  - The repair tests run once (run.log 1669), as ruling W 6 asks.
- **Section bytes:** run.log 2079-2082. I redid the arithmetic:
  - parser 417800 - 393748 = 24052;
  - evaluator 555658 - 417800 = 137858;
  - the pair 555658 - 393748 = 161910;
  - each difference from part 3 is 21896.
- **Core budget:** 989576 - 533216 = 456360, unchanged (run.log 1852-1853).
- **Ruling B 2, the comparison check:**
  - I filtered compare.txt on keys ending in `refused.today_not_given` or `refused.date_text_not_read` and got 16 lines, all 0.
  - The remaining 1096 lines are cmp-equal to p4-compare.txt.
  - The line classes are id 653, total 439 and summary 20, which matches run.log 1731.
  - The file hashes match: 1b00a4e9 and 8a0c05ba.
  - The control with a planted nonzero line is present (run.log after 1779: "the one with a count other than 0 is counted (2:1), so the check fails on it").
- **The gate's nine steps:** run.log 893-901 print PASS for host, i686, fmt, clippy, doc, native, licences, hygiene and privacy, followed by the count check and its control.
- **Dry run summaries:**
  - dry1: 177/0/0, STOP 0, exit 0, 0 home paths (dry1-run.log 2068-2083); `grep -c ': as-expected$'` = 177. The script hash is a99f9bd4 and the log hash is 6e6e589f; both match ruling C.
  - dry2: 180/0/0, exit 0 (dry2-run.log 2090-2105). The script hash is f5feb414 and the log hash is 99479e03; both match ruling D.
  - The three checks beyond dry1's are the ruling C commit's checks, which I confirmed by diffing the as-expected lines.
  - The driver's diff against dry1's is 35 changed lines (24 in, 11 out), matching ruling D.
- **The logged run:** 180/0/0, STOP 0, exit 0, 0 home paths (run.log 2090-2105).
- **Ruling W 6:** the home-path count is the log's last line, the head comment names both checks, and the repair tests run once.

## 3. Does every number, hash and quoted string in draft-README.md appear in a primary?

The recomputed sha256s match for:
- run.log (55f6d480);
- compare.txt (1b00a4e9);
- m11p4-p1-run.sh (f5feb414);
- m11p4-p1-run-dry1.sh (a99f9bd4);
- dry1-run.log (6e6e589f);
- dry2-run.log (99479e03).

proof.txt is not in <scratch>. Its hash, fba4668d..., matches run.log line 1691, but I could not recompute it.

Every cited run.log line says what the README claims: 2, 12-14, 788-794, 842, 845, 884, 887, 893-901, the test result lines 940/977/1017/1057/1206/1355/1433/1511/1553/1595, 1603, 1669, 1724, 1731, 1776, 1779, 1853, 2070/2074/2078, 2079-2082 and 2090-2105. The dry1 and dry2 line ranges and the line counts (2083, 2105, 2105) also match.

The README's list of differences between dry2 and the logged run is complete. I checked it by diff: timestamps, free space, build and test times, the order of test and Compiling lines, and the target directory size. dry2's compare hash equals the logged run's (dry2-run.log 1731).

**Not found in a primary:**
- **README line 10.** The base commit 30b779d's subject, "M11 part 3 close-out: commit planning docs (0063 rulings M to T, P4 verification; ROADMAP)", appears nowhere in <scratch>. run.log's `git log -6` stops at 7808221 and shows 30b779d only as a parent hash. Line 18 ("The subjects are copied from git log") therefore cannot be checked for that row.
- **README line 51.** "part 3 P4's driver 89d4f3f6" appears only in the driver's own head comment (run.log 16). The P4 driver is not in <scratch>.

**Imprecisions:**
- **README lines 91-92.** "lines 1758 to 1775" for the 16 lines is off by one at each end. Line 1758 is the header, the 16 lines are 1759-1774, and line 1775 is the count line "16:0".
- **README lines 200-207, the list of what this check was given.** It omits spec-0063.md, p4-compare.txt and the commits' .stat files, all of which were in <scratch>.
- **README lines 122-123.** "The eval consumer now also links emend's dates feature" is true. But cargo's feature unification also turns `dates` on in the parser consumer, whose `calc` feature pulls in emend-calc. The parser figure stays 24052, so the unused code is not linked. The sentence is not wrong, just narrower than the build.
- **README line 168.** Item 8 states the refusal test but leaves out the other half of the module's choice 8: a text in a form read that names no day is #VALUE!. That half is stated elsewhere in the README (lines 139-140).
