# Milestone 11 part 5 P4b: the recalculation harness and the second proof

Spec: `specs/0065-calc-recalculation.md`, "Recalculation after an edit
(P4)", read with planning's rulings Q to W (in the spec at the doc
commits) and ruling X. Planning gave X by message after dry5 (the logs give UTC: dry5 started
2026-12-14T02:47:20Z, the logged run 2026-12-14T03:07:59Z, each log's line 2). It is
written into the spec after this record, so the tree stayed clean for
the run. P4b is ruling M 11 and M 12, with P 3's two points and ruling
Q's code items first (R 2).

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 8bd8b75 | (part 4 close-out; not shown) |
| P4a's record (local) | 56117a2 | M11 part 5 P4a record: run log, outputs, drivers, two dry runs, check |
| rulings P to R's doc (R 1) | 7f22523 | M11 part 5 P4b: commit planning docs (0065 rulings P to R, P4a verification; ROADMAP) |
| Q 4, Q 5 in emend | eac782b | M11 part 5 P4b: emend cache, the check public, no chain (0065 Q 4, Q 5) |
| P 3, Q 1 to Q 5 in emend-calc | c002f35 | M11 part 5 P4b: recalculate, filled bound, order, kinds, unwritable (0065 P 3, Q 1 to Q 5) |
| ruling S's doc | 79baa76 | M11 part 5 P4b: commit planning docs (0065 ruling S, the design note) |
| the harness (R 4 to R 11, S) | 0f9fffa | M11 part 5 P4b: the recalculation harness in calc-survey (0065 R 4 to R 11, S) |
| the gap and kind counts | 0e0187f | M11 part 5 P4b: the second pass counts each difference's kinds and gap |
| ruling T's doc | fb93c5d | M11 part 5 P4b: commit planning docs (0065 ruling T, the cause split) |
| T 3 to T 5, the split | 963a3da | M11 part 5 P4b: the second pass splits each new difference (0065 T 3 to T 5) |
| ruling U's doc | 2c18272 | M11 part 5 P4b: commit planning docs (0065 ruling U, the third control) |
| U 2, U 4, U 5, U 7 | d9752d9 | M11 part 5 P4b: the third control and the count under each difference (0065 U 2, U 4, U 5, U 7) |
| ruling V's doc | 5e1bd4e | M11 part 5 P4b: commit planning docs (0065 ruling V, the root is PMT) |
| V 3, V 4, the PMT fix | f845497 | M11 part 5 P4b: PMT keeps the digits of its growth (0065 V 3, V 4) |
| ruling W's doc | 2992b70 | M11 part 5 P4b: commit planning docs (0065 ruling W, two-step rounding) |
| W 4 (code commit) | a4f466d | M11 part 5 P4b: the second pass reads a copy's two-step rounding (0065 W 4) |

The subjects but the base's are copied from `git log --format=%s`. The
run.log line numbers cited below are for the logged run. The log
checks each of the fourteen commits of the range from 56117a2, their
parents, files and messages.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at a4f466d | c712e56843dfd127735b93dab1dca4bbaf7c769c339f1a61933830c6814b275b |
| harness.txt | calc-survey --recalc-harness, the first pass | 04dfa80b61b0325ffda6c34c4ba35eed775b34b607ecae58ce0c5b2e0fd9531e |
| lo.txt | calc-survey's second pass over LibreOffice's copies | 3a9a2b03cf24b1761ba9c348363e6ea5ad0b21db42dfa59b9bb2748c2096eecd |
| control-3-values.txt | control 3's values (fictional; ruling U 9) | e7ce147ee7ac2c62d53b7dba7ca28ffe76caa3d5944e892f044ed8523a57cc22 |
| whole.txt | calc-survey --whole's output | dec858d804caaabbdf72e5567cd7781ef1f63dd56e94c15c0aa418785b5c32b1 |
| compare.txt | calc-survey --compare's output | 3ea401306fb30cfbef8357e3c9953d002e5a035eb00df01ce75c312d29b2bac0 |
| criteria.txt | calc-survey --criteria's output | eb36d239e943ff4f9f4969d64b6259869b70818fdcdda5db1569f4d705a2720b |
| graph.txt | calc-survey --graph's output | c8f25d927cb43b0a6283415e3d8455279b90e0f2f1c657bb4b8acf2ef80473f8 |
| survey.txt | calc-survey's survey | d6b96f2cb8a1d8b3fb9635dc567c2b2c38c8f525b896062352b12d4c04f09ce9 |
| functions.txt | calc-survey --functions's output | 41e3d00c021dd689f28f88ba5e7e506eb4baaed6ee6f4cd5c621fdfae91e8a15 |
| proof.txt | the parser's corpus proof | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p5-p4b-run.sh | the driver of the logged run | 17eb87736bc9f027d7b848fb810dd5bbf5d7ce4b2527b9a3f68cb3ec4d5ab01e |
| m11p5-p4b-run-dry5.sh | the driver of dry5 (the same bytes) | 17eb87736bc9f027d7b848fb810dd5bbf5d7ce4b2527b9a3f68cb3ec4d5ab01e |
| m11p5-p4b-run-dry4.sh | the driver of dry4 | 97f36196ae6a2228505449e75a5e8280f5296d47457cdf0ead638ed8a233041d |
| m11p5-p4b-run-dry3.sh | the driver of dry3 | c02061cbb4ab692101f142e21a1b2baf26700176e1fc0f6213e04c8f90a34ed5 |
| m11p5-p4b-run-dry2.sh | the driver of dry2 | a38338f04e101c50c1617b118ee78c47b8e7a3119ba9fa47c7f6181dcdd05c7c |
| m11p5-p4b-run-dry1.sh | the driver of dry1 | d6f9a8c7f188a613edd619585f175ac1c5ef0db0527897ca09ce7d62297c14e5 |
| dry5-run.log | dry5 at a4f466d | 84d859f83b5db462a7412fc8459bd866b0aeb14817db3ec694853fc35eb89350 |
| dry4-run.log | dry4 at f845497 | d1a5255bfb75f9fd8319f80c87d5d9010b26bc2ed1663368ff2c6eac4c87cfda |
| dry3-run.log | dry3 at d9752d9 | ef344f599946d4e0ca96cffa2427846282a08836bddae5d721b313f5ef10001d |
| dry2-run.log | dry2 at 963a3da | 672eb182c814896f4f45e98f1413e63344a631e112b68b02ba9f2207b6ba2548 |
| dry1-run.log | dry1 at 0e0187f | ef46b25a2d169036274bfaa8a94e96090a776559d64ac483d0779e5ba14ba99f |
| rehearsal-run.log | the rehearsal at 0f9fffa (ruling T 8) | b912eb93daee81ff3440e781208d3e3724e430facef02c9f5a3dc72b0e46c3d6 |
| independent-check-1.md | the independent check's answer, verbatim | (named in the commit message) |

The outputs are the files the logged run wrote, copied unchanged. Each
is the same bytes as dry5's, by `cmp` outside the logs. For the nine
outputs the two logs give the same sha256; no log gives one for
control-3-values.txt, whose content is the 303 `control3` lines the log
prints (run.log lines 5685 to 5987). control-3-values.txt is the run's
`<run>/scratch/control-3-values.tsv` under another name, since the
repository's `.gitignore` leaves out `*.tsv` (its line 32, by `git
check-ignore -v`). Each log's line 12 gives
its driver's sha256. The drivers have 1339, 1339, 1324, 1291, 1263 and
1231 lines by `wc -l`. Each driver prints its invocation as
`<phase>/scripts/m11p5-p4b-run.sh`; the dry runs and the logged run ran
frozen copies of it (`-dryN.sh`, `-logged.sh`). That is this README's
statement and no log shows it; what each log shows is its line 12, the
sha256 of the script it ran, which is the sha256 of the driver kept
for it here.

Ruling X 3 leaves out the manifest, the runs' outputs and LibreOffice's
copies: they hold corpus content and stay in the scratch directory. The
rehearsal's log is in the record because it passes the same line checks
as the others: by the driver's own `harness_bad` over its harness.txt
and lo.txt, 0 lines; 0 home paths; no character outside ASCII; and no
corpus name but the workbooks' ids, which are the corpus files' names.
The same holds for every log of the record.

## The runs

| Run | Follows | Driver | Commit | As expected | Not | STOP | FINDING | Exit | run.log sha256 |
|---|---|---|---|---|---|---|---|---|---|
| rehearsal | ruling S | a copy of the first driver | 0f9fffa | 70 | 0 | 0 | 5 | 0 | b912eb93daee81ff3440e781208d3e3724e430facef02c9f5a3dc72b0e46c3d6 |
| dry1 | ruling S | d6f9a8c7 | 0e0187f | 234 | 0 | 0 | 5 | 0 | ef46b25a2d169036274bfaa8a94e96090a776559d64ac483d0779e5ba14ba99f |
| dry2 | ruling T | a38338f0 | 963a3da | 245 | 0 | 1 | 5 | 1 | 672eb182c814896f4f45e98f1413e63344a631e112b68b02ba9f2207b6ba2548 |
| dry3 | ruling U | c02061cb | d9752d9 | 255 | 1 | 0 | 5 | 1 | ef344f599946d4e0ca96cffa2427846282a08836bddae5d721b313f5ef10001d |
| dry4 | ruling V | 97f36196 | f845497 | 258 | 2 | 0 | 6 | 1 | d1a5255bfb75f9fd8319f80c87d5d9010b26bc2ed1663368ff2c6eac4c87cfda |
| dry5 | ruling W | 17eb8773 | a4f466d | 270 | 0 | 0 | 1 | 0 | 84d859f83b5db462a7412fc8459bd866b0aeb14817db3ec694853fc35eb89350 |
| logged | ruling X | 17eb8773 | a4f466d | 270 | 0 | 0 | 1 | 0 | c712e56843dfd127735b93dab1dca4bbaf7c769c339f1a61933830c6814b275b |

The counts are each log's summary lines (rehearsal-run.log lines 480 to
485; dry1 5823 to 5838; dry2 5944 to 5959; dry3 6353 to 6368; dry4 6634
to 6649; dry5 and logged 6643 to 6658).

- **The rehearsal (ruling T 8).** A copy of the driver ran over the
  corpus before dry1, and its result led to the code commit 0e0187f
  (the gap and kind counts). By content it was a dry run, and it is
  named as one. Its driver is not kept; its log is.
- **The two development passes, dev1 and dev2.** Before the rehearsal,
  two passes of the harness over the corpus during development. Their
  directories were deleted and no log of them is kept.
- **dry1.** The five FINDING lines are 267 cells where emend-calc and
  LibreOffice differ after the edit and did not before it (dry1-run.log
  lines 5164 to 5168). Ruling T withheld the word; their cause was not
  measured.
- **dry2.** The split of T 3 to T 5: run A 207 new differences, run B
  60 (dry2-run.log lines 5280 and 5282). The STOP of T 7 (line 5284), a
  cell counted `own` whose formula calls no function, is answered by U 2.
- **dry3.** The same 267 (lines 5363 and 5365). Control 3 put the root
  in emend-calc's PMT (ruling V 1). Its one check not as expected was
  the driver's: its count of xlsx files left out of the text check was
  2 and the range held 3 (V 9).
- **dry4.** After the PMT fix the new differences are 11: run A 5, run B
  6 (dry4-run.log lines 5643 and 5645). Control 3's PMT form had 9
  cells that differ (line 5670). Its two checks not as expected were the
  driver's: two emend-calc test names were in calc-survey's list (W 7).
- **dry5.** W 4's agreement and the driver with W 5 and W 7. One new
  difference is left, closed by V 7.
- **logged.** The same driver and commit as dry5: 270, 0, STOP 0, 1
  FINDING (run.log lines 6643 to 6646), exit 0 (line 6657), 0 home paths
  (line 6658). The FINDING is line 5988, workbook 91d2bdffa46a run A,
  the end ruling X 2 expects.

## Test counts (both targets)

| Set | Passed | run.log lines (host, i686) |
|---|---|---|
| lexer | 27 | 1693, 1730 |
| repair | 31 | 1770, 1810 |
| autofit (autofit 27, numfmt 13) | 40 | 1860, 1910 |
| emend lib, feature `cache` off | 546 | 2467, 3024 |
| emend lib, feature `cache` on | 558 | 3593, 4162 |
| emend-calc | 226 | 4399, 4636 |
| calc-survey | 109 | 4756, 4876 |
| ref-survey | 31 | 4918, 4960 |

emend-calc by module (lines 4963 to 4977): parser 17, eval 35,
eval::aggregate 14, eval::area 7, eval::criteria 9, eval::dates 29,
eval::functions 15, eval::lookup 11, eval::names 14, eval::numeric 6,
eval::table 6, eval::text 13, value 10, graph 17, recalc 23. The
feature's tests: 12 (line 4978). calc-survey's harness tests: 18 (line
5026). The gate exits 0 with PASS for each of its nine steps (lines 1655
and 1656).

## The first pass (ruling R 5)

From the run's first pass (run.log lines 5399 to 5463; harness.txt).
39 workbooks read; 14 with no cell to edit; 25 runs A, 7 runs B, 32
outputs written; 0 findings (line 5463).

| Producer, run | Runs | Fed | Written | Unchanged | Kept | Stale | Flag set |
|---|---|---|---|---|---|---|---|
| excel, A | 8 | 607 | 153 | 62 | 454 | 382 | 4 |
| excel, B | 3 | 389 | 168 | 124 | 221 | 174 | 2 |
| other, A | 12 | 450 | 448 | 90 | 2 | 0 | 2 |
| other, B | 4 | 378 | 378 | 4 | 0 | 0 | 0 |
| absent, A | 5 | 41 | 10 | 2 | 31 | 30 | 1 |
| all, A | 25 | 1098 | 611 | 154 | 487 | 412 | 7 |
| all, B | 7 | 767 | 546 | 128 | 221 | 174 | 2 |

Workbooks by producer: excel 17, other 17, absent 5. No run B for
`absent`. A key with 0 is left out of the table as harness.txt leaves
it out of the log's list.

Kept by class: run A, stale 412, refused `today_not_given` 73, kept
`array` 2; run B, stale 174, refused `today_not_given` 47. No call
returned an error and no write failed: in harness.txt,
`write_fails` is 0 for each run kind and producer, and `finding.error`,
counted per run kind only, is 0 for each. Workbooks where every edit sets
the flag (O 7, Q 1): 5 (excel 4, absent 1).

## The second pass (ruling R 6)

The pinned LibreOffice image, by id and digest (line 5478), with no
network (line 5471), ran 59 times with none unclean (line 5539), and
60 with control 3's (line 5541). Controls 1 and 2: each input caches
999 and each copy holds 6 (lines 5549 to 5552). The open check: ok 32,
fail 0, error 0 (line 6023). The pass read 32 runs and 1157 written
cells (lo.txt; run.log lines 5560 to 5650).

Agreement of each written cell with LibreOffice's copy of the output:

| Producer, run | Cells | same_double | digits_15 | digits_15_two_step | text | error | new difference |
|---|---|---|---|---|---|---|---|
| excel, A | 153 | 116 | 32 | 0 | 4 | 1 | 0 |
| excel, B | 168 | 164 | 2 | 0 | 2 | 0 | 0 |
| other, A | 448 | 364 | 76 | 4 | 4 | 0 | 0 |
| other, B | 378 | 164 | 208 | 6 | 0 | 0 | 0 |
| absent, A | 10 | 6 | 3 | 0 | 0 | 0 | 1 |
| all, A | 611 | 486 | 111 | 4 | 8 | 1 | 1 |
| all, B | 546 | 328 | 210 | 6 | 2 | 0 | 0 |

The formula cells the report did not write, by how the copy agrees with
the output (T 4): run A same_double 261808, digits_15 71,
digits_15_two_step 2, text 293, error 4, differ 675; run B same_double
825, digits_15 21, digits_15_two_step 2, text 53, error 4, differ 161.

### The new differences: 267 before the PMT fix, 1 after

A new difference is a written cell where emend-calc and the copy of the
output differ and the input's cached value and LibreOffice's copy of
the unedited input do not. dry1 to dry3 gave 267: run A 207, run B 60.
Ruling V 1 found the root of 266 of them in emend-calc's PMT, which
raised one plus the rate to a power and took 1 from it; f845497
computes the growth less 1 as `exp_m1(periods * ln_1p(rate))` (V 3).
dry4 gave 11. With W 4's agreement, dry5 and the logged run give 1
(lines 5652 to 5659, and the totals at lines 5615 and 5616):

- workbook 91d2bdffa46a, run A: gap band e12_to_e9, number against
  number; split `reads` 1, as `digits_15`; under it `under.fn.sum` 1 and
  `under.not_written_differ` 1.

It is closed by its cause (V 7): it reads a formula cell the edit does
not feed, whose cached value LibreOffice's own calculation differs
from. The driver keeps it as a FINDING line (W 6).

The lines of V 5. criteria, functions and graph are the same bytes as
P4a's record (lines 5238, 5248, 5258); proof and survey too (lines 5107,
5243). compare.txt differs from P4a's in 66 lines, 7 of whose keys name
PMT (line 5233): the comparison's `third_agree` 1179 to 1181 and
`third_differ` 2 to 0 (lines 5228 to 5232). whole.txt differs in 82
lines, 8 of whose keys name PMT (line 5383): `whole.differ` 372 to 172
(lines 5362 and 5365) and `whole.differ.set_agree`, the carried cells,
222 to 32 (lines 5372 and 5375). Every line that differs is of the two
workbooks with PMT, 16c3be622455 and ae7e17525a35, or a summary or
total line (W 8).

### The agreement digits_15_two_step (W 3, W 4)

LibreOffice's writer gives a double to 15 significant digits in two
steps: it rounds the double to 16 significant digits, then rounds that
decimal to 15 with halves away from 0. Where the double lies just under
a 15-digit midpoint and its 16-digit form sits on it, the copy holds a
15th digit one higher than the double rounded once. Planning found this
on control 3's quoted pairs: rounded once, 0 of 10 gave LibreOffice's
value; in two steps, 10 of 10 (W 3). Such a cell does not show that
the doubles differ.

The second pass tries `digits_15_two_step` after `digits_15` for every
value read from a LibreOffice copy (`agreement_lo` and `two_step_15` in
`tools/calc-survey/src/harness.rs`) and counts it on a line of its own.
The comparison of cached values does not use it. Its counts in the
logged run: written cells, run A 4 and run B 6 (all producer `other`);
cells not written, run A 2 and run B 2 (all `excel`); control 3, the
PMT form 9 and the number form 4.

## Control 3 (rulings U 4 to U 6, V 6, W 5)

Fictional; its values are in control-3-values.txt (303 lines). PMT
form: same_double 7, digits_15 129, digits_15_two_step 9, differ 0.
Number form: same_double 12, digits_15 128, digits_15_two_step 4,
differ 0 (lines 5661 to 5683). Each form gates (W 5); both are as
expected (lines 5682 and 5683). Near 0: LibreOffice gives 0 for 13 of
the 14 sums and differences and the IEEE result to 15 digits for 1;
emend-calc gives the IEEE double in all 14.

## Sizes (ruling R 11; information, gates nothing)

| Figure | How | Bytes | run.log line |
|---|---|---|---|
| emend-calc over emend with refs, without the public call linked | eval consumer 635762 - lexer consumer 393748 | 242014 | 6630 |
| emend-calc over emend with refs, with the public call linked | recalc consumer 1262246 - edit consumer 863648 | 398598 | 6631 |
| the feature `cache` turned on, its calls not linked | core consumer with the feature 873908 - without 863424 | 10484 | 6633 |
| the feature's three calls linked | cache consumer 874744 - core with the feature 873908 | 836 | 6634 |
| the feature's own cost over the core | cache consumer 874744 - core without the feature 863424 | 11320 | 6635 |

The first figure is 992 over P4a's record's 241022 (line 6630). The
core's budget is 989576 - 533216 = 456360, unchanged (lines 6093 and
6094).

## Rules chosen (T 10)

Planning accepted these. [C] marks those part 6's Excel check must
confirm.

1. A written cell may gain a `t` attribute and a value element, or lose
   `t`; nothing else in its start tag changes and its formula element is
   byte-equal (S 3).
2. The probe for "every edit sets the flag" is an edit of the last cell
   of the first sheet that gives a cell, not written.
3. No date is given, so TODAY and NOW are refused: a date given would
   differ from LibreOffice's own clock. Refused `today_not_given`: run A
   73 cells, run B 47.
4. Agreement is the comparison's rule, the same double or equal to 15
   significant digits; for a value read from a LibreOffice copy, also
   `digits_15_two_step` (W 4). [C]: whether Excel's values after the
   same edits fall on emend-calc's side or LibreOffice's.
5. The unedited input is converted only for a workbook with a run A.

## Limits

1. Q 1: a data table or array formula with no formula text is reported
   kept by its kind (`data_table`, `array`) and stays fed by every edit,
   since a data table's input cells give no edge. A workbook that holds
   a data table has the flag set by every edit. In the logged run: kept
   `array` 2 cells (run A), and 5 workbooks where every edit sets the
   flag.
2. Q 5: a computed value the format cannot carry (a text holding a
   character XML forbids, a number not finite) is not written. The cell
   is kept with a reason of its own, the flag is set, and its readers
   are stale. None in the logged run.
3. U 2: the split's `own` is not reliable for a formula that subtracts.
   LibreOffice's copy holds its doubles rounded to 15 digits, and the
   difference of two rounded numbers is not the rounded difference. The
   count stays in the tool.
4. V 7: a cell the edit does not feed is read as its cached value. When
   LibreOffice's own calculation of that cell differs from the cache, a
   written cell that reads it may differ from LibreOffice's (the one
   new difference above).
5. V 8: near 0, LibreOffice gives 0 for 13 of control 3's 14 sums and
   differences, and emend-calc gives the IEEE result in all 14. Nothing
   changes. [C]: what Excel gives for the same cells.

## The independent check

`independent-check-1.md` holds the answer, verbatim, of a fresh subagent
given only: the spec; ruling X's text in a file of its own; the diff
from 56117a2 to a4f466d; the range's commits and their messages; this
README in draft; the logged run's log and the five dry runs' logs;
harness.txt, lo.txt and control-3-values.txt; and the sha256 of the
record's files (the README excepted). It was not given the rehearsal's
log or the drivers, and says which claims rest on them alone.

Its report points 1 to 5 and 7 to 9 are corrected in this README (the
harness's mode, the hash of control 3's values, the frozen copies, the
`.gitignore` line, the date of X, `finding.error`, the cited lines and
the check's inputs). Point 6: the rehearsal's figures are in
rehearsal-run.log, which is in the record. Its code points are for
planning: `two_step_15` panics on a number that is not finite (not
reached in this run); the harness's module doc and the fixtures' README
do not name the two-step keys, and that README still says "Both are
fictional" over three controls; the log's title names rulings Q, R and
S alone (Q 7), and the test checks cite older rulings; the first pass's
read-back accepts `digits_15`; `classify` also reports the kind before
`unparsed`.
