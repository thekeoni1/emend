# Stop report: M12 part 4, round 2 (specs/0071 rulings F, G and H)

The code is done as nine local commits, and the one dry run passed: 210
checks and controls as expected, 0 not as expected, 0 FINDING lines.
Nothing is pushed; origin's main is 6f23cdd, 21 commits behind efebb7f.

## Commits

- Doc commit of ruling H: 11b343b, the spec alone, sha256 6b3ccff2...
- 8816ac6 N of an area; 68b9fe2 SMALL's k; d251855 PRODUCT's missing
  argument; 72377c3 INT; 11cbf7f FLOOR(0,0); bca04c4 MROUND's boolean in a
  cell; d98b965 MROUND's quotient; c14569d the cases tool; efebb7f the
  case lines.

## The dry run

Log: 3660 lines, sha256
3e288b1c79bd3ea6d45fcbfa0b6276ccc7910e42ffe344890be1ec6236187d0f; driver
sha256 6fbb99ebd1737e07665298079e2e604cfbdf522ca61547a50864dae0d348bb6a.

- Gate: PASS on each of its nine steps.
- Tests, both targets: emend-calc 345, calc-survey 147, ref-survey 31.
- Core budget: 989560 - 533216 = 456344, unchanged.
- emend-calc's sizes: 331064 without recalculate (was 329936, +1128) and
  480020 with it (was 478428, +1592).
- The counts over the 39 are the record's, and the --whole output is the
  base's byte for byte.

### The case files against LibreOffice

| File | Lines | agree | differ | refused | Over P1's lines |
|---|---|---|---|---|---|
| 0068 | 418 | 339 | 77 | 0 | 387: 317, 68, 0, as P1 |
| 0069 | 285 | 226 | 46 | 11 | 281: 224, 44, 11, as P1 |
| 0070 | 137 | 79 | 47 | 9 | 137: 79, 47, 9, as P1 |

No case differs or is refused untagged. In 0068, small-6, int-8, int-9 and
floor-13 now agree with LibreOffice; n-8, product-3, mround-2 and mround-15
now differ. 0070's workbook with dsum-11 in it is P1's byte for byte.

### LibreOffice's value for each new line (H 7)

Agree (emend-calc and LibreOffice the same): int-10 3, int-11 3, int-12 3,
int-13 2, int-14 3, int-15 -3, int-16 100, int-17 99, int-18
9007199254740991, small-8 3, small-9 5, small-11 9, mround-17 2,
weeknum-13 1, weeknum-14 11, and H 5's nine below.

Differ:

| Case | Formula | emend-calc | LibreOffice |
|---|---|---|---|
| int-19 | INT(123456789012345+0.5) | 123456789012346 | 123456789012345 |
| small-10 | SMALL($1:$3,0.9) | #NUM! | #VALUE! |
| n-10 | N($1:$2) | 0 | #VALUE! |
| product-7 | PRODUCT(2,) | 2 | 0 |
| floor-15 | FLOOR(5,0) | #DIV/0! | #VALUE! |
| mround-18 | MROUND($1,$2) | #VALUE! | 5 |
| mround-19 | MROUND(1.15,0.1) | 1.1 | 1.2 |
| mround-20 | MROUND(4.35,0.1) | 4.3 | 4.4 |
| mround-21 | MROUND(-6.05,-0.1) | -6 | -6.1 |
| yearfrac-13 | YEARFRAC($1,$2) | 1.0888888888888888 | 1.09166666666667 |
| yearfrac-14 | YEARFRAC(1,400,$1) | 1.0916552667578658 | 1.09315068493151 |

### H 5's nine lines, both readings

The missing argument as 0 (emend-calc today, and LibreOffice) / passed over
(worked by hand, in no log):

| Case | Formula | As 0 | Passed over |
|---|---|---|---|
| stdev-7 | STDEV(2,,4) | 2 | 1.4142135623730951 |
| stdevp-7 | STDEVP(2,,4) | 1.632993161855452 | 1 |
| var-7 | VAR(2,,4) | 4 | 2 |
| varp-7 | VARP(2,,4) | 2.6666666666666665 | 1 |
| median-7 | MEDIAN(2,,4) | 2 | 3 |
| mode-7 | MODE(0,,1) | 0 | #N/A |
| averagea-7 | AVERAGEA(2,,4) | 2 | 3 |
| maxa-7 | MAXA(-1,,-3) | 0 | -1 |
| mina-7 | MINA(2,,4) | 0 | 2 |

### Round 1's results read again

- 0068: 387 read, agree 385, differ 0, refused 0, controls 2 of 2.
- 0069 and 0070: 281 and 137 not_read with the open-error message,
  mismatched 0.

### The stage (dry, under the run directory)

excel-check-m12-2026-12-22-r2: 462 cases (0068r2 41, 0069 285, 0070 136;
dsum-11 is not sent). With emend-calc's values standing in for Excel's: 39
agree; 271 agree, 1 planted difference (weeknum-1), 11 refused; 125 agree,
9 refused, not_sent 1. Dropping weeknum-1's line makes it missing, exit 1.

- Zip: 39504 bytes, sha256
  7a52b82e9c247faadad56d9b8ca1fa027b73f6b1dd296c17ac232d915edfdf33. The
  zip stores file times, so the logged run's will differ.
- cases-0068r2.xlsx
  f0408e233bfd4ed63a0c42afd2b16fe30e1018ffec74d38c8a238cdfb12d24b6
- cases-0069.xlsx
  10575baf268952fe16fe1f51ae380e277ceaadb2171fea462a682c1f563c0755
- cases-0070.xlsx
  cff00fd66131a5db007f9f43fe48c1cdc07530dae942c1f55c32bd69785dbb35
- manifest.tsv
  53d6c74b30d9aa73eb6ee74bb8519924c1ef7009d77e75da98443c4e10c990b6
- opener, unchanged:
  cc797d5e7a531cfe0a6abf1741f0bca03b4afb8fa5edb92e440bbbcd7276f256

## Apart from the note

1. When dsum-11 is left out, the later cases' blocks keep their columns
   (the note said they move). The later cases stand one row higher.
2. The driver runs the gate as two processes side by side: steps 1 to 8
   with --ci, and step 9 with --only privacy.
3. Before the dry run the driver's checks were tried with the gate, tests,
   sizes, --whole and LibreOffice left out or stubbed. That trial's log is
   not a record.

4. A second new tag, H5-missing, on H 5's nine lines; no ruling names it.
5. README step 4 (open a workbook that gives open-error by hand) is not in
   the note's section 9.

## After the check: two points, both looked into

1. **A wrong statement about N, for planning to rule.** The note (1.1), the
   message of 8816ac6 and the module comment in information.rs say a
   defined name of more than one cell stays refused. Run in scratch copies
   of the two commits (not in the log), with Whole naming three cells
   holding 1, 2, 3 and no own cell: N(Whole) was refused as Area at
   11b343b, not as NameArea, and is 1 at efebb7f. A name whose own text is
   N(<area>) is refused as NameArea at both. The behaviour fits G 1's "N of
   an area"; the words are wrong and no test covers it. Named fix: correct
   the comment and add a test of both forms. It is not made, since the word
   was for one dry run. It changes no case file and no staged workbook. The
   message of 8816ac6 can stay, corrected by the fix's own message.
2. **LibreOffice's digits.** The log prints emend-calc's value for a line
   that agrees. Read afterwards from the dry run's LibreOffice copies, the
   24 are the same but for digits past 15: stdevp-7 1.63299316185545 and
   varp-7 2.66666666666667. The driver can print LibreOffice's own value in
   the logged run.

## The independent check, verbatim

**Independent check, M12 part 4 round 2**

I read code and logs only; I ran no build, test or driver. HEAD is efebb7f and the tree is clean. code.diff equals `git diff 11b343b efebb7f`. The spec, note, log and driver hashes match those cited.

**1. The diff against F, G and H: yes, with one wrong statement about N and small additions.**

- F 3: done (0069.txt, rept-7 is 9E307).
- F 4: done (0070.txt header line; `for_excel` in cases.rs).
- F 5: the opener is unchanged (log 906-1000 region, hash cc797d5e).
- G 1: done for a written area. **Disagreement:** the note (1.1), the message of 8816ac6 and the new comment in information.rs say a defined name of more than one cell stays refused as name_area.
  - The code refuses only inside a name's text. `Task::Leave` clears the mark when the name is left (eval.rs 570-572, 918; the class text at 348-352 says so).
  - names/tests.rs shows `Whole` and `Amounts+0` giving a value by intersection, not a refusal.
  - So, by reading, `N(Whole)` was not refused before and now gives the first cell. That fits G 1, but the three statements are wrong. No test covers N of a name, and I did not run it.
- G 2: done. LARGE keeps `ceil`; its Milestone 11 evidence is in results-excel11.txt 139-141.
- G 3: done, for PRODUCT alone.
- G 4 with H 1: done (`int` in math.rs). My arithmetic agrees: eleven steps under 3 give 3 and twelve give 2; under 100, three give 100 and four give 99.
- G 5, G 6, G 7 and H 4: done, with tests.
- G 8: each change has a test and the old comments are rewritten. SMALL is tested over 5, 3, 5, 1, not the note's 5, 3, 9. INT of a cell (int-9) has a case but no unit test.
- G 9, H 2, H 3, H 5: 31 lines in 0068.txt and 4 in 0069.txt, as listed. mround-2 changes its tag alone.
- G 10: done, tested for both kinds.
- Beyond the words: a second new tag, `H5-missing`, which no ruling names and the report does not mention; header comments in the case files; new digests and counts in cases/tests.rs, a necessary result. In the stage, README step 4 (open a failed workbook by hand) is not in the note's section 9. None changes a computed value.

**2. The log: all nine steps of the note have output, with one shortfall.**

- Commits 835-1012; gate 1015-1026; tests 1390 on, both targets; budget 2259; sizes 2606-2607; the 39 before 2700; LibreOffice totals 2845, 3049, 3190; plant after 3200; round 1 results 3238-3290; Excel route to 3622; stage and zip 3623-3651; summary 3653-3655.
- **Shortfall:** H 7 asks for LibreOffice's value for each new line. For the 24 that agree, the log prints emend-calc's value in both columns, and says so (2861, 3056). LibreOffice's own digits are not logged. Agreement can be at 15 digits, so "the same" is not shown to the last digit for stdevp-7 and varp-7.
- The round 1 not_read messages are not printed; only a check that counts them is.
- The checklist and README text appear only in the script listing. I hashed those texts and they match the staged files. Both rechecks are there.
- Tests ran at the last commit only, not at each of the nine.

**3. The report: I found no wrong number.**

- 3660 lines, both hashes, 210 / 0 / 0 (I also counted 210 lines), 345 / 147 / 31, the budget, both sizes and changes, the case table, the 11 differing lines, the 24 agreeing lines, the round 1 counts, 462 (41, 285, 136), 39 / 271 / 125, the zip and every sha256 match the log. The commits and "21 commits" match git.
- H 5, worked by me: with 0, the values are 2, 1.632993161855452, 4, 2.6666666666666665, 2, 0, 2, 0, 0. Passed over: 1.4142135623730951, 1, 2, 1, 3, #N/A, 3, -1, 2. All 18 agree with the report, and each pair differs.
- "The missing argument as 0 (emend-calc today, and LibreOffice)" is supported by agreement, not by printed LibreOffice digits, as above.
- "Apart from the note" 1 is supported by the code and by the test of a case not sent. Point 2 is supported by the log.
- **Not in a primary I was given:** point 3, the trial with parts left out or stubbed. I could not check it.
- The report omits the N-of-a-name point and the `H5-missing` tag. Both belong under "Apart from the note".

**Could not check:** Excel's behaviour, whether any other dry run was made, and that the masked driver differs from the original in nothing else (its hash equals the one the log prints).

Stopped here. No logged run before planning's reading.
