# M12 part 4, round 3's differences: the code and the logged run (specs/0071)

The record of the changes that round 3 of the Excel check called for, under
planning's rulings O, P and Q of
`specs/0071-excel-check-and-release-0-4-0.md`: seven changes to emend-calc,
one commit of comments, two dry runs and the one logged run. Nothing was
staged for Excel, and ruling O asks no further Excel round.

## Commits (local; origin main 6f23cdd, 60 behind 998594b)

- Doc commits of specs/0071 since round 3's record 3eacd82: ad99fe4 (round 3
  verified, with ROADMAP.md), 9e75cf0 (ruling N), a670e73 (O), a85f985 (P),
  998594b (Q).
- emend-calc, O 1 to O 7 in order: 6d43e2c (`MROUND`), 8634cda (`REPT`),
  c436468 (`RATE`), 9d61e1d (`PV`), 393d992 (`SEARCH`), f37eedb (`ADDRESS`),
  db93d17 (a database's field).
- 293dbfe, ruling P 3: comments alone.

Dry run 1 ran at db93d17, dry run 2 at 293dbfe and the logged run at
998594b, each with the tree clean.

## Files

| file | what | sha256 |
|---|---|---|
| run.log | the logged run | b431eb7c62686e135a58824657c720e3c0cfa24165e1978d24c3f04d6042eae0 |
| dry1-run.log | dry run 1, at db93d17 | aa44df882b27b17d34c150c1826ed459dbacaceabdd54dcaead31297d9c8e3e1 |
| dry2-run.log | dry run 2, at 293dbfe | a06156ea697d8b27408e3fe4e66a5073945be5b0cde9bba368863f2de350c4d5 |
| m12p4-p3-run.sh | the driver of the logged run | faf433b6af6285588887da3f8629c37c85ee98aba04fbede46a6c83b40925010 |
| m12p4-p3-run-dry1.sh | the driver of dry run 1 | eb521ea624b473e364a82a269443800776e46e864da790671ae53f45b6e81f6a |
| m12p4-p3-run-dry2.sh | the driver of dry run 2 | 3c73fb2b6cd05c8d94bde87fca594d29c2fc0aaab61de116820c038df40b6296 |
| stop-report.md | dry run 1's stop report, with the first independent check verbatim | 8677e86003a9c1be9066f80ff2dba4282fb7c93f50b5d11ac7549451fc0cc2e6 |
| independent-check-2.md | the independent check of the logged run | (in the commit message) |

## The logged run (run.log)

It ran from 17:18:55Z to 17:29:48Z on 2026-12-24 in mode `run`: 272 checks
as expected, 0 not, script exit status 0, 0 home paths (run.log 3819-3826).

- The gate: nine PASS (975-982, 2169).
- Tests on host and i686: emend-calc 352, calc-survey 149, ref-survey 31
  (1352, 1512, 1554, 1938, 2098, 2140).
- The core's budget: 989560 - 533216 = 456344, unchanged (2245).
- emend-calc's sizes: 332940 without recalculate, 2040 over round 3's, and
  481412 with it, 1784 over (2592-2593).
- The counts over the 39 are the record's (2641-2642), and the `--whole`
  output is round 3's byte for byte (sha256 790b2c0d..., 2621).
- LibreOffice, keyed by case id; no case differs or is refused untagged, and
  no case tagged with a cause in LibreOffice agrees:

  | file | round 3: agree, differ, refused | now | run.log | to agree | from agree |
  |---|---|---|---|---|---|
  | 0068 | 336, 94, 0 | 344, 86, 0 | 2854 | mround-19, mround-22 to mround-28 | none |
  | 0069 | 227, 58, 14 | 228, 57, 14 | 3056 | rept-7, rept-12 | search-14 |
  | 0070 | 85, 50, 9 | 85, 50, 9 | 3221 | dsum-14 | pv-9 |

  Where Excel and LibreOffice part, emend-calc follows Excel: search-14 and
  pv-9 differ from LibreOffice under their tags. These figures and cases were
  worked out from round 3's output before any LibreOffice run on this code;
  the driver's comment says "before any run", but dry run 1, which had no
  LibreOffice run, came first.
- Excel's rounds 1, 2 and 3 read again with today's emend-calc. No case that
  agreed before differs or is refused now:

  | round | cases | read | agree | differ | refused | run.log |
  |---|---|---|---|---|---|---|
  | 1 | 0068 | 387 | 385 | 0 | 0 | 3306 |
  | 2 | 0068r2 | 41 | 39 | 0 | 0 | 3393 |
  | 2 | 0069 | 285 | 269 | 0 | 14 | 3438 |
  | 2 | 0070 | 136 | 104 | 21 | 9 | 3499 |
  | 3 | 0068r3 | 20 | 18 | 0 | 0 | 3534 |
  | 3 | 0069r3 | 30 | 25 | 0 | 3 | 3570 |
  | 3 | 0070r3 | 22 | 16 | 4 | 0 | 3607 |

  "Read" holds the two controls of each file. Round 1's 0069 and 0070 stay
  not read, since Excel never opened them (3336, 3362). Round 3's four
  differences are nper-2, ppmt-2, pv-2 and rate-6 (3612), and its three
  refusals mid-9, replace-10 and timevalue-6 (3576): those of ruling O 8.
- Round 3's route without Excel again, emend-calc's values standing in for
  Excel's, nothing staged: agree 18, 24 and 20 (3664, 3707, 3765); one
  difference, the planted weeknum-7; refused 0, 3 and 0.

## The dry runs

- Dry run 1: 159 as expected, 0 not. Its driver had not the counts over the
  39, the LibreOffice run or the route without Excel.
- Dry run 2, of the whole driver: 271 as expected, 0 not. The logged run's
  driver differs from it in the chain alone: ruling Q's doc commit, its
  sha256, the two counts of commits and one line of its opening comment. Its
  one more check is that commit's.

Before each run the driver's checks were tried with the slow lanes stubbed.
Those trials are not in the record.

## Checks weaker than their words (ruling P 4)

From the first independent check, left as they are:

- The count of FINDING lines can only be 0: the driver defines `finding` and
  never calls it. That line of the log says nothing.
- "PASS once for each of its nine steps" counts distinct names, so a repeated
  PASS would not be caught.
- "they are seven" and "the last doc commit is ruling O's" compare the
  driver's own constants. The words of the second (916) are no longer true:
  the doc commits of rulings P and Q come later, and are checked at 925 and 952.
- Round 1's 0069 and 0070 say "as before", but no earlier output is compared.
- "Agree" includes agreement to 15 digits: `MROUND(1.15,0.1)` is 1.2 here and
  1.2000000000000002 in Excel.

## Limits, marked in the comments (ruling P 2)

- `MROUND`'s rule applies to every multiple, though Excel was asked 0.1 alone.
- A question mark or a star of `SEARCH` may begin inside a pair, which Excel
  was not asked.
- A full stop after a workbook part stays bare in `ADDRESS`, which Excel was
  not asked.

## Notes

- The three logs hold characters outside ASCII, in values given for
  fictional cases.
- stop-report.md is the report as sent to planning at dry run 1. Its point 8
  is closed by 293dbfe and its point 5 by dry run 2, but for the stage, which
  ruling P 5 leaves out.
- run.log 3456 shows `untagged_differ 4` in round 2's 0070: pv-2, rate-6,
  nper-2 and ppmt-2, untagged in that round's older cases file. They are
  ruling O 8's four.
