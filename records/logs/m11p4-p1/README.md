# Milestone 11 part 4 P1: the ten date functions

Spec: `specs/0064-calc-functions-second-set.md`, "Dates (P1)", read
with planning's ruling A (in the spec at the doc commit) and rulings B,
C and D. Rulings B to D were given 2026-12-13 by message and drafted
outside the tree, so the tree stayed clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 30b779d | M11 part 3 close-out: commit planning docs (0063 rulings M to T, P4 verification; ROADMAP) |
| part 3's close-out record (local) | 7808221 | M11 part 3 close-out record: pre, post, push output, scripts, two dry runs, check |
| doc | c8f6d12 | M11 part 4 P1: commit planning docs (0064 approved, ruling A; 0063 rulings U to W, close-out verification; ROADMAP) |
| specs/0063 ruling S 1 | 99dbea1 | M11 part 4: what 0063 ruling S 1 owes (two merged-range sides, tool comment) |
| evaluator (ruling A) | c9e170b | M11 part 4 P1: the ten date functions and two refusal classes |
| tool (ruling A 6) | 2e3ba10 | M11 part 4 P1: the tool gives each workbook its date system and today |
| correction (ruling C) | b89f4c3 | M11 part 4 P1: a date text not read is refused, not #VALUE! (ruling C) |

The subjects are copied from `git log`. run.log's `git log -6` names the
base, 30b779d, as a parent hash alone; its subject here is from `git
log -1 30b779d`.

- The doc commit holds specs/0064, specs/0063 and ROADMAP.md. Their sha256s
  equal the brief's (run.log lines 788 to 794).
- The ruling S 1 commit changes `crates/emend-calc/src/eval/tests.rs` (two
  tests: B3:C3 and C2:C3 of the merged B2:C3) and the comment in
  `tools/calc-survey/src/compare.rs`.
- The evaluator's commit changes `crates/emend-calc`. It also changes one
  test in `tools/calc-survey/src/compare/tests.rs`, where `DATE(1)`, the
  example of a function outside the set, became `LEFT(1)`, so that each
  commit's tests pass. Planning accepted this (ruling C 5).
- The tool's commit changes `tools/calc-survey` alone.
- The ruling C commit changes `crates/emend-calc` alone.
- run.log's commits section checks every point above.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at b89f4c3 | 55f6d480454469eb4ed34bcfcbd872cea01282535733a49a7908324ac8d9bfa2 |
| compare.txt | calc-survey --compare's output | 1b00a4e9f90f079d68f3a351ecc45a4b7441bbeb5eeac29883f26b72fa88dc46 |
| proof.txt | calc-survey --proof's output | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p4-p1-run.sh | the driver of dry2 and of the logged run | f5feb414e140965deeb2910f9a559ce1795929e6104e12aca0657a91aac32e9d |
| m11p4-p1-run-dry1.sh | the driver of dry1 | a99f9bd434f4294262f0bd6cb2927193725aa848cc6f98d7601b62c28e26c4e9 |
| dry1-run.log | dry1 at 2e3ba10 | 6e6e589fca9965b87bd53652047969b60c48676e4441e1b324e6a04bce5a4c75 |
| dry2-run.log | dry2 at b89f4c3 | 99479e03d852e5bddde4d89403dbe447e4afa86b5999c2a04a1361d93919e800 |
| independent-check-1.md | the independent check's answer, verbatim | (named in the commit message) |

run.log, compare.txt and proof.txt are the files the logged run wrote,
copied unchanged. Each driver's sha256 is at line 12 of its log. Line
13 is the header `# this script, as run:`, and the driver's text follows
from line 14.

The dry1 driver is part 3 P4's driver 89d4f3f6 (its sha256 is in
`records/logs/m11p3-p4/README.md`) changed as ruling A 8
says, with the comparison check of ruling B 2 and the three points of
specs/0063 ruling W 6 that apply to a phase driver.

The dry2 driver is dry1's with two changes:

- the class key `date_order_regional` became `date_text_not_read`
  (ruling C 2);
- the commit chain takes the ruling C commit on top of the tool's.
  Planning accepted this in ruling D 2.

## The logged run

run.log has 2105 lines and ran from 14:37:11Z to 14:47:57Z (lines 2 and
2094). It reports 180 checks and controls as expected, 0 not, 0
FINDING, STOP 0 and script exit status 0 (lines 2090 to 2104), and 0
home paths (line 2105).

- **Gate:** PASS for each of its nine steps (lines 893 to 901).
- **Tests:** each set passes on the host and on i686-unknown-linux-musl.

  | set | count | lines |
  |---|---|---|
  | lexer | 27 | 940, 977 |
  | repair | 31 | 1017, 1057 |
  | emend-calc | 138 | 1206, 1355 |
  | calc-survey | 66 | 1433, 1511 |
  | ref-survey | 31 | 1553, 1595 |

  The lexer's set skips `refs::repair::`, so the repair tests run once
  (line 1669).
- **emend-calc by module:** parser 17, eval 34, aggregate 14, area 7,
  criteria 8, dates 24, functions 15, lookup 9, value 10. Each count is
  checked on both targets; the dates line is 1603.
- **Dependencies:** emend-calc depends on emend with `refs` and `dates`
  alone (line 842), and no file of `crates/emend` changed in the range
  (line 845).
- **Proof:** proof.txt is the same bytes as
  `records/logs/m11p1-p2/proof.txt` (line 1724).
- **Comparison:** compare.txt has 1112 lines, sha256 1b00a4e9 (line 1731).
  - The 16 lines of the two new classes' keys each hold 0 (lines 1759 to
    1774; the count 16:0 is line 1775 and the check line 1776).
  - With those lines removed, the rest is the same bytes as
    `records/logs/m11p3-p4/compare.txt` (line 1779; rulings A 6 and B 2).
  - No compared cell calls a date function: P1 does not widen the
    comparison.
- **Core budget:** 456360, unchanged (line 1853).
- **i686 evaluator consumer:** `DATE(2020,1,15)+DAY(60)` gives 43874;
  `WEEKDAY(DATE(99,13,1),2)+EOMONTH(60,0)` gives 66; `TODAY()` is refused
  as `today_not_given` (lines 2070, 2074 and 2078).

dry2's compare.txt is the same bytes as the logged run's.

run.log differs from dry2-run.log only in these:

- the timestamps;
- the free space;
- the build and test times;
- the order of test and compile lines;
- the size of the run's target directory.

## Size

At b89f4c3, section bytes for information (run.log lines 2079 to 2082):

| figure | bytes | part 3 P4's record | change |
|---|---|---|---|
| the parser | 24052 | 24052 | 0 |
| the evaluator | 137858 | 115962 | +21896 |
| emend-calc over emend with refs alone (eval consumer less lexer consumer) | 161910 | 140014 | +21896 |

emend-calc now turns on emend's `dates` feature (ruling A 2). Cargo's
feature unification turns it on for the parser consumer's build too, but
the parser figure is unchanged at 24052, so only the eval consumer
links its code.

## The two refusal classes

- `today_not_given`: a call of `TODAY` when the caller gives no date
  (decision 2 A).
- `date_text_not_read` (ruling C, which replaced A's
  `date_order_regional`):
  - It covers a text outside the three forms `text_to_date` reads that
    holds an ASCII digit and one of these:
    - a month's English name (full, its first three letters, or
      `sept`);
    - a `:`;
    - a word `am`, `pm`, `a` or `p`;
    - two or more runs of digits.
  - Any other text is `#VALUE!`.
  - A text in a form read that names no day of the system's (30
    February, month 13, a date before the first day) is `#VALUE!`.

Both classes are in the one list, `Class::ALL`, now 14 classes (run.log
lines 884 and 887).

## Rules marked [C] for part 6's Excel check

Each is a rule chosen where Excel's behaviour was not certain, written
in `crates/emend-calc/src/eval/dates.rs`'s module document under
"Choices", items 1 to 8. Planning accepted them as reported (ruling C 5).
Ruling C 1 replaced item 8, which stays [C].

1. Arguments that are not whole are truncated toward 0, a negative
   month or day included. `DATE(2020,-0.5,1)` is month 0, that is
   2019-12-01.
2. In the 1904 system a year from 0 to 1899 is added to 1900, and a
   date before 1904-01-01 is `#NUM!`.
3. In the 1900 system `EDATE` and `EOMONTH` take February 1900 as 29
   days long. `EOMONTH(DATE(1900,1,15),1)` is 60.
4. `EDATE` and `EOMONTH` read serial 0 of the 1900 system as 1899-12-31.
   `EDATE(0,1)` is 31.
5. `EDATE`, `EOMONTH` and `NETWORKDAYS` read a boolean as a number.
6. `NETWORKDAYS`'s holidays:
   - a text or a boolean in an area is `#VALUE!`;
   - an empty cell is skipped;
   - a holiday below 0 or past the last serial is `#NUM!`;
   - a holiday given as one value is read as arithmetic reads it.
7. `DATEVALUE` reads 29 February 1900 in the 1900 system as 60.
8. The text reader (ruling C 1). A text outside the forms read is
   refused by the test above, and is `#VALUE!` otherwise. A text in a form
   read that names no day is `#VALUE!`. A word is a run of ASCII letters,
   so `5PM` holds `pm` and `5a` holds `a`.

Two more points:

- **WEEKDAY:** in the 1900 system `WEEKDAY` follows the serial, so serial
  1 is a Sunday and the days before 1900-03-01 are one off the calendar.
  It is not marked [C]; planning accepted it (ruling C 5).
- **Date texts in P1:** a date text in a serial argument (`DAY("2020-01-15")`)
  is `#VALUE!`, because P1 keeps part 2's coercion (ruling A 4). P2 makes
  `VALUE` and the arithmetic coercion read a number first and a date
  second (ruling C 6).

## Open for P2

- **Test name:** the refusal test `datevalue_refuses_an_order_the_region_decides`
  keeps its P1 name for this run. It is renamed in P2's first code
  commit, with the driver's line (ruling D 3).

## The dry runs

- **dry1:** at 2e3ba10 with driver a99f9bd4. 2083 lines; 177 as
  expected, 0 not, 0 FINDING, exit 0 (dry1-run.log lines 2068 to 2082).
  After reading it, planning ruled that a date text the reader does not
  read must be refused, not `#VALUE!` (ruling C). The fix is the commit
  b89f4c3.
- **dry2:** at b89f4c3 with driver f5feb414. 2105 lines; 180 as
  expected, 0 not, 0 FINDING, exit 0 (dry2-run.log lines 2090 to 2104).
  Planning gave its word in ruling D.

## The independent check

A fresh agent was given only these:

- specs/0064 and specs/0063 as committed;
- rulings B to D as their messages give them;
- the five commits' diffs and stats;
- part 3 P4's compare.txt;
- run.log, dry1-run.log and dry2-run.log;
- compare.txt and both drivers;
- this README as a draft.

It answered the three questions of CLAUDE.md. Its answer is
independent-check-1.md, verbatim. Its README points (the base's subject,
the P4 driver's hash, the line range of the 16 lines, the list of what
it was given, the `dates` sentence and item 8) were fixed in this README
before the commit. Its points on the code are open for planning:

- no test of a boolean read as a number by `EDATE`, `EOMONTH` or
  `NETWORKDAYS`'s start and end (choice 5);
- a stale test comment above the `NETWORKDAYS` union case;
- a stale head comment in the driver (line 33 still says the code
  commit's parent is the evaluator's commit; line 6 counts four code
  commits).
