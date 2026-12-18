# specs/0069 P2: independent check 1

A fresh subagent was given only these files, in a directory outside the
repository, and none of the conversation:
- the spec at ccf74ae (0069-calc-functions-fourth-set.md);
- planning's ruling E, the file planning gave (0069-ruling-E-draft.md);
- the diff c6c4eb1..059f744 (diff.patch);
- the logged run's and dry run 1's logs, and the driver;
- the draft of this record's README (README-draft.md).

It was asked the three questions of CLAUDE.md's independent check. Its
answer follows verbatim; it holds one character outside ASCII, U+00D7
(a multiplication sign), kept as written. The sha256 of the answer text,
from the line after the rule below to the end, is c961604bec86c72115a70c7e47f1164e617487cd7c184e1477b4cd98fcab4027.

---
# Independent check: specs/0069 P2 (date and time), diff c6c4eb1..059f744

Files read: `0069-calc-functions-fourth-set.md` (sha256 b78b20d3...), `0069-ruling-E-draft.md` (9b7d8001...), `diff.patch` (17a1f790...), `run.log` (bf21cd01...), `dry1-run.log` (057eaf3b...), `m12p2-p2-run.sh` (987611ee...) and `README-draft.md` (829c2f1e...). `git diff c6c4eb1..059f744` in the repository is byte-equal to `diff.patch` (checked with `cmp`). Read-only `git show` was used to look at code around the diff at 059f744.

## 1. Does the diff do what the spec (P2, ruling D, ruling E 1) says and nothing else?

**PARTLY.** The diff matches the spec in nearly every point. One requirement is not met as written: ruling D 4 asks for "1E308 and -1E308 in each number argument of the 11", and several arguments have only one of the two or neither.

What matches:

- **The eleven functions and their limits.** `FUNCTIONS` goes from 111 to 122 (diff.patch 1065-1085) and the count test asserts 122 (1144-1145). The limits are NOW 0-0, HOUR/MINUTE/SECOND 1-1, TIME 3-3, TIMEVALUE 1-1, DAYS360 2-3, WORKDAY 2-3, WEEKNUM 1-2, YEARFRAC 2-3 and DATEDIF 3-3. Each function has an `argument_count` assert at its lower edge, and some also at the upper edge (754, 810, 851, 880-881, 924, 959-960, 1013, 1046). The existing generic test `every_argument_count_at_each_side_of_its_limits` (aggregate/tests.rs at 059f744, line 199; it runs at run.log 1405) walks every `FUNCTIONS` entry at fewest-1, fewest and fewest+1. That covers the edges the new tests leave out, including HOUR, MINUTE and SECOND, which have no argument-count assert of their own.
- **NOW's API (D 1).**
  - `Cells::now`, default `None`, is added (diff.patch 9-16).
  - `dates::apply` takes `now()` for NOW and `today()` for TODAY, and refuses under `TodayNotGiven` when the value is missing (139-149). The `Class` doc is updated (22-25).
  - Every forwarder passes `now` on: SkipSubtotals (39-41), the test Grid (1162-1171), recalc's `Evaluated` (1269-1271), `Caller` in recalc/book.rs (1285-1295) and calc-survey's `Whole` (1405-1407).
  - calc-survey's own `Caller` (tools/calc-survey/src/compare.rs at 059f744, line 598) forwards `today` but not `now`. It therefore gives `None`, which keeps D 1's "the survey tool gives no time".
  - `recalculate`'s signature is unchanged. Its one `DateTime` becomes `now`, rounded to the millisecond, and `today = now.floor()` (1232-1237).
  - NOW leaves `READS_OUTSIDE` (7 to 6) and joins `RECALCULATED` with OFFSET and TODAY (1202-1214). The module doc says so (1183-1192).
  - Tests cover refusal with no value (744-745), refusal when only `today` is given (746-753), and a recalculation with and without a date and time that asserts the list membership (1309-1344).
- **One small behaviour change to TODAY in recalc.** TODAY is now the floor of the millisecond-rounded serial (1236-1237), where before it was the floor of the raw serial. The two differ only within half a millisecond of midnight. This is consistent with D 1 ("floored"), but nothing in the diff states or tests it.
- **The named choices against the code:**
  - Choice 1 (HOUR/MINUTE/SECOND rounding, half up, with under half a second before midnight reading as 00:00:00): `seconds_of_day` (238-244), tests 761-768.
  - Choice 2 (a time text in a number argument stays refused): test 782. The `number` function is not in the diff.
  - Choice 3 and the 32767 limit in TIME: 248-260, tests 788-810.
  - Choice 4 (TIMEVALUE forms; minute or second from 60 is `#VALUE!`): 262-346, tests 813-851.
  - Choice 5 (DAYS360, U.S. method, end on February's last day unchanged): 354-381, tests 855-881.
  - Choice 6 and D 3 (YEARFRAC gives `#NUM!` for a serial out of range): 425-445, tests 1007-1010.
  - Choice 7 (WORKDAY with 0 days, a weekend start, a negative count, booleans): 585-664, tests 885-924.
  - Choice 8 (WEEKNUM before 1 March 1900; serial 0 is week 0): tests 955-956.
  - Choice 9 (YEARFRAC basis 0 at February's end; basis 1 year length): 448-470, tests 970-994.
  - Choice 10 (DATEDIF MD may be negative; YD moves 29 February to 1 March): 473-510, tests 1033-1034.
  - WEEKNUM accepts types 1, 2, 11-17 and 21; others are `#NUM!` (383-415, tests 947-950).
- **Ruling E 5** (WEEKNUM type 21 in January 1900 gives `#NUM!`). The ISO branch (406-414) returns `#NUM!` when the Thursday falls before the system's first year. That matches what ruling E 5 records; there is no test, which is right since E 5 defers the case to P4.
- **WORKDAY and DATEDIF without a day-by-day walk (D 4).**
  - WORKDAY:
    - `add_working` jumps whole weeks and walks at most nine days (570-582).
    - A count above `last+1` is `#NUM!` before any arithmetic (613-616).
    - The holiday loop moves in steps of the holidays reached, so it is bounded by the number of holidays, not by the count (626-658).
    - Test `WORKDAY(1,2000000)` (908).
  - DATEDIF is closed-form arithmetic (483-509).
- **Two date systems.** Each of the ten functions with arguments has a `d4` (1904 system) assert (783-784, 850, 879, 923, 958, 1012, 1045). **NOW has no 1904-system test.** The serial conversion it relies on (`d.serial(book.epoch)`, 1235) is not new code.
- **The NETWORKDAYS refactor.** NETWORKDAYS's holiday reader moves into `holiday_days` (515-567, 692-707). I compared it against `network_days` at c6c4eb1 and found it behaviour-preserving: a single boolean holiday still becomes `#VALUE!`, and the sort and dedup still run after the error check. It is a shared helper, so it is within D 2/D 4, but it does change NETWORKDAYS's code.

The gaps:

- **D 4's 1E308 and -1E308 in each number argument is not met as written:**
  - HOUR has neither value. Only `MINUTE(1E308)` (776) and `SECOND(-1E308)` (777) exist. So MINUTE lacks -1E308, SECOND lacks 1E308, and HOUR lacks both.
  - DAYS360's start has -1E308 but not 1E308; its end has 1E308 but not -1E308 (876-877). The method argument has both (870-871).
  - YEARFRAC's start has -1E308 but not 1E308; its end has 1E308 but not -1E308 (1009-1010). The basis argument has both (1000).
  - Complete: TIME (803-808), WORKDAY (909-914), WEEKNUM (948, 952-953) and DATEDIF (1038-1041).
  - The missing cases go through the same `whole_day` range check as the tested ones, so the behaviour is very likely covered. But the ruling's literal requirement is not met, and the code commit's message ("1E308 and -1E308 in each number argument") overstates it.
- **WEEKNUM with an empty second argument is untested.** The default type 1 applies only to an absent argument (`n(1).unwrap_or(1.0)`, 223). `WEEKNUM(x,)` or an empty-cell type would read as 0 and give `#NUM!`. The spec does not decide this case and no test covers it.

Nothing else changed:

- **The core, manifests, lock file and other tools.** `git diff --stat c6c4eb1..059f744 -- Cargo.lock Cargo.toml crates/emend crates/emend-calc/Cargo.toml tools` shows only `tools/calc-survey/src/compare/whole.rs`, with 4 added lines (diff.patch 1397-1411). That is the one tool change ruling E 1 accepts. run.log 582-587 shows the same from 11d5812.
- **The spec change** is ruling D's text alone (1345-1396), equal to spec lines 338-380.
- **unsafe.** The only mention is the `forbid` in lib.rs (run.log 588-590).

## 2. Do the logs contain every line the spec and rulings D and E require?

**YES, with one caveat:** the number 122 is never printed.

- **Function count 122.** The string "122" does not appear anywhere in run.log. The count is shown only by the test `eval::functions::tests::the_functions_are_found_in_any_case_with_their_limits` passing on the host (run.log 711) and on i686 (1198); that test asserts `FUNCTIONS.len() == 122` (diff.patch 1145). P1's verification accepted the same method (spec 289-290). D 7 asks for "the function count (122 expected)". The log carries it by that assertion, not as a printed line.
- **Tests on both targets:**
  - host: emend-calc 293 (916-918), calc-survey 124 (1051-1053), ref-survey 31 (1093-1095);
  - i686-unknown-linux-musl: 293 (1415-1417), 124 (1550-1552), 31 (1592-1594);
  - by module on each target (1096-1113 and 1595-1612), with controls (1613-1614).
  - `eval::dates` 38 and `recalc` 25 agree with the 9 + 1 new tests in the diff.
- **The gate.** PASS on its nine steps (598-606), exit 0 (607), count of nine (608), control (609). emend-calc depends on emend alone (610-613).
- **The budget.** 989560 - 533216 = 456344, unchanged (1650, 1678, 1683-1684), with a reader control (1682).
- **Counts over the 39 against the record.** 39 workbooks, whole yes (1707-1724). The rows "1640 1633 3 2 2 0" and "263528 263043 175 277 3 30" (1725-1726) equal the record's lines 50 and 52 (1727-1730). Result "yes" (1732), with a control (1731).
- **Ruling D 5:**
  - the base is P1's logged output, 3f8d777a... (1734-1736);
  - the base names none of the 11 (1737);
  - 88 new lines, 11 × 7 total lines plus 11 function lines (1738-1739);
  - NOW's lines printed: all 0, the function line "unproven" (1740-1748);
  - no workbook lines of the 11 (1749);
  - the other ten are 0 or unproven (1750);
  - no workbooks call NOW (1751);
  - 0 changed lines (1752);
  - every changed line explained (1753-1754);
  - the rest byte-equal to the base (1755-1756);
  - six controls (1757-1762).
- **A weakness in D 5's "shows that the workbook calls NOW".** The driver (m12p2-p2-run.sh 351-353) decides that from the fresh output's own `<id> whole.fn.NOW.read` counters, which come from the code under test. It does not scan formula text independently. The controls (1757-1762) test only the awk readers on planted lines. With 0 changed lines, nothing depends on this, but the evidence for "no workbook calls NOW" is the survey's own counter.
- **Result 105/0/0.** 105 as expected, 0 not, 0 FINDING lines (1764-1766), "all as expected: yes" (1768), exit 0 (1770), 0 home paths (1771).
- **Ruling E 3.**
  - The run is at 059f744 (11) with driver 987611ee... (13), equal to the given file's sha256.
  - The driver refuses an existing run directory (m12p2-p2-run.sh 69).
  - dry1-run.log has the same invocation and sha256 (lines 11, 13) and the same 105/0/0/exit 0/0 home paths (1764-1771).
- **A check label that claims more than its test checks.** run.log 587 says "the survey's three places that name NOW stay (ruling D 1)". The check behind it (driver line 252) only tests that whole.rs's numstat shows 0 deleted lines. The claim holds only together with line 584, which shows no other tool file changed.

## 3. Does every number and quoted string in the report appear in a primary?

**PARTLY.** Every line citation checks out against run.log and dry1-run.log. These checked correctly: 546-552, 556-564, 567, 568, 571-573, 579-580, 574, 578, 581, 584, 587, 590, 591, 595, 607-608, 613, 918/1053/1095, 1417/1552/1594, 1096-1113, 1595-1612, 1683-1684, 1724, 1725-1726, 1732, 1736, 1738-1739, 1740-1748, 1749, 1750, 1751, 1752-1754, 1756, 1757-1762, 1764-1771, run.log 2/1767/1770, run.log 11 and 13, and dry1-run.log 2/1767/1764-1771. The sha256 values for run.log, dry1-run.log and the driver match the files. Ruling E's sha256 prefix 9b7d8001 matches the file I was given. The driver's lines 2-4 say it was made from P1's driver (README 74-75). Ruling E 5 is quoted verbatim.

The README's claim that the logs differ only in times, free space, test timings and line order (README 140-142) holds. A sorted diff of the two logs shows only the start and end times, the free-space figures, the `Finished ... in` timings and the `test result ... finished in` timings; the rest are reorderings.

Statements not fully supported, or cited imprecisely:

1. **README 71: design-note.md's full sha256** `233cf9b6635b737a52c9f6730ae82a1a59407c8e5fe0de37abd691594c87423a`. Only the prefix `233cf9b6...` appears in a primary (spec line 343, ruling D). The full hash cannot be checked from the files given.
2. **README 95: "the nine messages from 953ca91 to 059f744 (568)".** Line 568 does not say "nine". The figure follows from the chain at lines 547-564 (953ca91, 4fbb582, 616fbb5, 27da055, 6b5edef, f7ff44d, c6c4eb1, ccf74ae, 059f744 = 9), so it is derived rather than quoted.
3. **README 137-138: "the 88 lines of line 1739 include a function line for each of the 11".** The breakdown ("11 x 7 total lines, 11 function lines") is on line 1738; line 1739 only says "exactly 88". README 125-126 cites both lines correctly; this sentence cites only 1739.
4. **README 114-115: "eval::dates 38 and recalc 25, the code commit's ten tests".** Supported by the diff (9 `#[test]` in dates/tests.rs plus 1 in recalc/tests.rs) and by the driver's comment (m12p2-p2-run.sh 120-122). The log does not state "ten".
5. **README 36-38: ruling E "goes into the spec after this record".** This states a future step and cannot be checked from any primary.
6. **README 135-136: "The function count, 122, is fixed by emend-calc's test ...".** Accurate about the method. The README should add, as P1's verification did, that the log never prints 122 (see answer 2).
7. **README 102-103: "of the tools tools/calc-survey/src/compare/whole.rs alone changed, by added lines alone (584, 587)".** Correct. Note that line 587's further claim about "three places that name NOW" is only supported jointly with 584 (see answer 2). The README does not repeat that claim.

No number in the README was contradicted by a primary.
