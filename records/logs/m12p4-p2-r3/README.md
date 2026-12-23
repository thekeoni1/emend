# M12 part 4, round 3 of the Excel check: the code and the stage (specs/0071)

The record of round 3's set under planning's rulings K, L and M of
`specs/0071-excel-check-and-release-0-4-0.md`: the fourteen changes to
emend-calc that round 2 called for, the cases tool's change, the new case
lines, the one dry run, the one logged run and the stage. The three
workbooks and the zip are not in the record. Excel has not run round 3 yet.

## Commits (local; origin main 6f23cdd, 46 behind 2bc2757)

- Doc commits of specs/0071 since round 2's record: 9c6832f (round 2
  verified), 9cb4688 (ruling J), ea7f9b4 (K), 0fcdbeb (L), 71aab34 (M).
- emend-calc, K 1 to K 14 in order: 59ae5a8 (`MODE`), dc88939 (`SMALL`),
  2071fe1 (`MROUND`), 5e38e98 (`FIND`, `SEARCH`), 8a25442 (`MID`,
  `REPLACE`, the class `split_character`), 53e8008 (`SEARCH` of an empty
  text), 686f956 (`WEEKNUM`'s type), 04dadef (`WEEKNUM`, `YEARFRAC`),
  a00eb7e (`ADDRESS`), 0aea17a (`PV`, `FV`), fe394d7 (`IRR`), 21c223d (the
  field `TRUE`), fb308fc (a database's last row), 9b050e5 (`TIMEVALUE`).
- The tool and the cases: e94b7a2 (K 20) and a9c0158.
- 2bc2757, ruling M 1: comments, and one test of a cell with a style alone.

The dry run ran at a9c0158 and the logged run at 2bc2757, each with the
tree clean.

## Files

| file | what | sha256 |
|---|---|---|
| run.log | the logged run | 70f59cca4f6352e60513e135b05befd487ee317903c3cadb26bf3f047a7d9bf6 |
| dry1-run.log | the one dry run | 62d4ae19a6c1c1a0bad7ee946e2f0a3d03d9f92abb69ba86e177ecfeca6d5160 |
| m12p4-r3-run.sh | the driver of the logged run | 1066a82c3616f66a48a0cb6d3e936145bccf1a7adb0bf937674e4a5e91db5fdc |
| m12p4-r3-run-dry1.sh | the driver of the dry run | f92e219151ac77cc32f3cddd6c1444b448c8a6e439d2634a2d688704c75f0c30 |
| design-note.md | the design note ruling L accepted, with its changes | 9d1550b74ad6c353fb66780f9c6e5d88582636061a65479c9c7658c0803584f9 |
| stop-report.md | the dry run's stop report, with the first independent check verbatim | 7752e8e91d1278ef87c20fd461363990de321a087e0f914d7a9ac0532e205776 |
| stage-README.txt | the staged README.txt | 1187e6005069f0eb70c0f8a66cc24e92288904b1c462a8f82980b98771a8e1b6 |
| stage-checklist.txt | the staged checklist.txt | 4be33aa39b7dd2fbdda9142b561f6e5d3b68d5950407e87c22fa24d55a57c984 |
| stage-manifest.txt | the staged manifest.tsv, byte for byte (`.gitignore` ignores `.tsv` names) | 8131d8321df34e4d01d45c951713181ad2322180bdd1ee180679e596a9f7f7ac |
| cases-0068r3.txt | the cases of 0068r3: 20 lines of 0068.txt, unchanged, under its header | 92d9c0b80eadbb9333b4155650e38a5cf5cee5a4b8377dac2b8b7c299646ce35 |
| cases-0069r3.txt | the cases of 0069r3: 30 lines of 0069.txt, the same way | 837205a28447b02d49feeb51a81d1920cbf5600a47fe89565454a8650c94c71a |
| cases-0070r3.txt | the cases of 0070r3: 22 lines of 0070.txt, the same way, less its `not-sent` line | b58fdbcb347203a1516de7b5ed6c31cf520ebb86429474a34c0343b1f78c2f38 |
| independent-check-2.md | the independent check of the logged run | (in the commit message) |

## The logged run (run.log)

It ran from 21:56:10Z to 22:09:18Z on 2026-12-23 in mode `run`: 246 checks
as expected, 0 not, 0 FINDING lines, script exit status 0, 0 home paths
(run.log 3962-3969).

- The gate: nine PASS (1193-1200, 1204).
- Tests on host and i686: emend-calc 351, calc-survey 149, ref-survey 31
  (1572, 1732, 1774, 2157, 2317, 2359). emend-calc's count is the dry run's
  350 and ruling M 1's one test.
- The core's budget: 989560 - 533216 = 456344, unchanged (2453).
- emend-calc's sizes: 330900 without recalculate, 164 under round 2's, and
  479628 with it, 392 under (2800-2801).
- The counts over the 39 are the record's (2843-2851). The `--whole` output
  gains six lines, one for each key of `split_character`, each 0; without
  them it is the base's byte for byte (2857-2866).
- LibreOffice, keyed by case id; no case differs or is refused untagged:

  | file | lines | agree | differ | refused | run.log | over round 2's lines |
  |---|---|---|---|---|---|---|
  | 0068 | 432 | 336 | 94 | 0 | 3064 | 418: 336, 80, 0 (3067) |
  | 0069 | 301 | 227 | 58 | 14 | 3266 | 285: 222, 47, 14 (3269) |
  | 0070 | 146 | 85 | 50 | 9 | 3439 | 137: 81, 45, 9 (3442) |

  Over round 2's lines the figures are the ones the design note expected.
- Excel's rounds 1 and 2 read again with today's emend-calc (3496-3734):
  round 1's 0068 agree 385, differ 0; its 0069 and 0070 stay not read, since
  Excel never opened them. Round 2, agree, differ and refused: 0068r2 38, 1
  (mround-19), 0; 0069 268, 1 (rept-7), 14; 0070 104, 21, 9. Of the 22 lines
  round 3 changes, 19 agree with Excel's round 2; mid-9, replace-10 and
  timevalue-6 are refused.
- The Excel route, emend-calc's values standing in for Excel's: agree 18,
  24 and 20; one difference, the planted weeknum-7; refused 0, 3 and 0.

### LibreOffice's own value for each of the 39 new lines

| case | formula | emend-calc | LibreOffice | state | run.log |
|---|---|---|---|---|---|
| mround-22 | `MROUND(0.15,0.1)` | 0.1 | 0.2 | differ | 3078 |
| mround-23 | `MROUND(0.35,0.1)` | 0.3 | 0.4 | differ | 3079 |
| mround-24 | `MROUND(0.95,0.1)` | 0.9 | 1 | differ | 3080 |
| mround-25 | `MROUND(1.45,0.1)` | 1.4 | 1.5 | differ | 3081 |
| mround-26 | `MROUND(1.65,0.1)` | 1.6 | 1.7 | differ | 3082 |
| mround-27 | `MROUND(2.05,0.1)` | 2.0 | 2.1 | differ | 3083 |
| mround-28 | `MROUND(3.15,0.1)` | 3.1 | 3.2 | differ | 3084 |
| mround-29 | `MROUND(3.55,0.1)` | 3.5 | 3.6 | differ | 3085 |
| mround-30 | `MROUND(5.05,0.1)` | 5.0 | 5.1 | differ | 3086 |
| mround-31 | `MROUND(6.85,0.1)` | 6.8 | 6.9 | differ | 3087 |
| mround-32 | `MROUND(9.35,0.1)` | 9.3 | 9.4 | differ | 3088 |
| mround-33 | `MROUND(12.95,0.1)` | 12.9 | 13 | differ | 3089 |
| mround-34 | `MROUND(5,TRUE)` | #VALUE! | 5 | differ | 3090 |
| mode-8 | `MODE(1,,1)` | #VALUE! | 1 | differ | 3091 |
| rept-9 | `"<"&REPT("",32767)&">"` | <> | <> | agree | 3289 |
| rept-10 | `"<"&REPT("",32768)&">"` | <> | <> | agree | 3290 |
| rept-11 | `"<"&REPT("",2147483647)&">"` | <> | <> | agree | 3291 |
| rept-12 | `"<"&REPT("",2147483648)&">"` | <> | #VALUE! | differ | 3292 |
| weeknum-15 | `WEEKNUM(TRUE)` | #VALUE! | 1 | differ | 3293 |
| weeknum-16 | `WEEKNUM(45000,TRUE)` | #VALUE! | 11 | differ | 3294 |
| weeknum-17 | `WEEKNUM($1,$2)` | #NUM! | #VALUE! | differ | 3295 |
| yearfrac-15 | `YEARFRAC(TRUE,400)` | #VALUE! | 1.09166666666667 | differ | 3296 |
| yearfrac-16 | `YEARFRAC(1,400,TRUE)` | #VALUE! | 1.09315068493151 | differ | 3297 |
| workday-11 | `WORKDAY($1,1)` | #VALUE! | 2 | differ | 3298 |
| workday-12 | `WORKDAY(TRUE,1)` | #VALUE! | 2 | differ | 3299 |
| workday-13 | `WORKDAY(DATE(2027,3,9),TRUE)` | #VALUE! | 46456 | differ | 3300 |
| find-11 | `FIND($1,$2,3)` | 3.0 | 2 | differ | 3301 |
| search-13 | `SEARCH("","")` | #VALUE! | #VALUE! | agree | 3302 |
| search-14 | `SEARCH("?b",$1)` | 1.0 | 1 | agree | 3303 |
| address-15 | `ADDRESS(2,3,1,TRUE,".a")` | .a!$C$2 | '.a'.$C$2 | differ | 3304 |
| pv-9 | `PV(-1,3,-100)` | #NUM! | #NUM! | agree | 3457 |
| pv-10 | `PV(-2,2.5,-100)` | #NUM! | #NUM! | agree | 3458 |
| fv-9 | `FV(-2,3,-100)` | 100.0 | 100 | agree | 3459 |
| irr-19 | `IRR($1:$3)` | #VALUE! | #DIV/0! | differ | 3460 |
| irr-20 | `IRR($1:$3,-2)` | #VALUE! | 0.130662386291808 | differ | 3461 |
| irr-21 | `IRR($1:$3,-0.99)` | 0.1306623862918075 | 0.130662386291806 | differ | 3462 |
| rate-18 | `RATE(48,-200,8000,0,0,-1)` | #NUM! | #N/A | differ | 3463 |
| dsum-13 | `DSUM(#1:5.7,FALSE,#7:7.2)` | #VALUE! | #VALUE! | agree | 3464 |
| dsum-14 | `DSUM(#1:5.7,$1,#7:7.2)` | #VALUE! | 0 | differ | 3465 |

### The stage

`<home>/emend-testing/work/excel-check-m12-2026-12-23-r3/`, its zip beside
it: 19479 bytes, sha256
ea24888117401bab6832dbdcc75b07e30de095e590e17b3d82c370054d8d3fbf (3960).
72 cases (3769): 20 of 0068, 30 of 0069 and 22 of 0070 (3735-3768). In its 0070 workbook the last row in use is
22, so dcount-9 and dcount-10 give 18 there, and 237 in the whole file.

| file | sha256 |
|---|---|
| README.txt | 1187e6005069f0eb70c0f8a66cc24e92288904b1c462a8f82980b98771a8e1b6 |
| checklist.txt | 4be33aa39b7dd2fbdda9142b561f6e5d3b68d5950407e87c22fa24d55a57c984 |
| excel-check-open.ps1 | cc797d5e7a531cfe0a6abf1741f0bca03b4afb8fa5edb92e440bbbcd7276f256 |
| files/cases-0068r3.xlsx | 509b96c6b5c229c2743d735353f62cf14d78f4371cd29a8b13054e97cc34bc73 |
| files/cases-0069r3.xlsx | 4430c3ff4fc3775e676f0d399391c81ae0569fcbbc7caae144cfcf26e3671394 |
| files/cases-0070r3.xlsx | 5b50ad12aca72510803bc0f831f160725903860cf7688f84294f39c89202ec1c |
| manifest.tsv | 8131d8321df34e4d01d45c951713181ad2322180bdd1ee180679e596a9f7f7ac |

Each is the dry run's staged file, byte for byte. The zips differ because a
zip stores each file's modification time.

## The dry run (dry1-run.log)

At a9c0158: 242 as expected, 0 not, 0 FINDING. The logged run's driver adds
the checks on ruling M's two commits; `diff` of the two drivers lists the
parts.

## The driver's trials (ruling M 3)

Before each run the driver's checks were tried with the gate, the tests, the
sizes, `--whole` and LibreOffice left out or stubbed. Those trials are not
in the record. In the first one the driver worked the formulas of 0070's lines
after dsum-11 over the inputs of the row above the case's own, because the
results lines leave out dsum-11 and the LibreOffice workbook holds it. All 114 of that trial's checks passed: no
check on a named case's value caught it. It was seen by reading irr-19's
value, `#NUM!` where the design note has `#VALUE!`. The driver was corrected
before the dry run, and no code changed for it.

## Notes

- run.log and dry1-run.log hold characters outside ASCII, in values
  LibreOffice and Excel gave for fictional cases.
- stop-report.md is the report as sent to planning at the dry run, before
  ruling M; its figures are the dry run's, and its point 5's gaps are closed
  by 2bc2757.
- From the independent check of the logged run, left as they are, for
  planning: the rewrap in `eval/lookup.rs` (2bc2757) leaves one comment line
  of 92 characters, so that commit's message is loose on it; and
  `eval/database.rs` does not say that Excel has not been asked whether a
  row with a style alone is in use.
