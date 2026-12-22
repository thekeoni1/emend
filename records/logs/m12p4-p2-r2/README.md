# M12 part 4, round 2 of the Excel check: the code and the stage (specs/0071)

The record of round 2's set under planning's rulings F, G, H and I of
`specs/0071-excel-check-and-release-0-4-0.md`: the seven changes to
emend-calc that round 1 called for, the new case lines, the one dry run,
the one logged run and the stage. The three workbooks and the zip are not
in the record. Excel has not run round 2 yet.

## Commits (local; origin main 6f23cdd, 23 behind 6c477ab)

- Doc commits of specs/0071: 698839a (ruling F), 8d2a1fc (G), 11b343b
  (H) and de65abb (I).
- emend-calc: 8816ac6 (`N` of an area), 68b9fe2 (`SMALL`'s k), d251855
  (`PRODUCT`'s missing argument), 72377c3 (`INT`), 11cbf7f (`FLOOR(0,0)`),
  bca04c4 (`MROUND`'s boolean in a cell), d98b965 (`MROUND`'s quotient).
- The tool and the cases: c14569d and efebb7f.
- 6c477ab, ruling I 1: the comment on `N` of a name corrected, and one
  test of both forms. The message of 8816ac6 is wrong on this point.

The logged run ran at 6c477ab with the tree clean.

## Files

| file | what | sha256 |
|---|---|---|
| run.log | the logged run | 3a133d78c20a35f33f62c390b65dbef3ad4d56794e2356ee105ae149a7aaa57a |
| dry1-run.log | the one dry run | 3e288b1c79bd3ea6d45fcbfa0b6276ccc7910e42ffe344890be1ec6236187d0f |
| m12p4-r2-run.sh | the driver of the logged run | 43767334f0794569b00eb08264e08eb1126ea84185f19b260c4a17e38ac70616 |
| m12p4-r2-run-dry1.sh | the driver of the dry run | 6fbb99ebd1737e07665298079e2e604cfbdf522ca61547a50864dae0d348bb6a |
| design-note.md | the design note ruling H accepted | f55a8966f2fc1f96668080759cf6e694b6de63f428da2c9fc9fc00dc73a6391a |
| stop-report.md | the dry run's stop report, with the first independent check verbatim | 911203b708eedc848325689d80adedd499840309ccfa58b1d02b54f6af19980d |
| stage-README.txt | the staged README.txt | 55e7f00a85356551bcb2c08193f00f4f30f0a700103f75f3ae4c5c734d5467e6 |
| stage-checklist.txt | the staged checklist.txt | 93847445e618c3aa4c58997b34c095627bbf59cec6db3b1e852d26dcdd50a221 |
| stage-manifest.txt | the staged manifest.tsv, byte for byte (`.gitignore` ignores `.tsv` names) | 53d6c74b30d9aa73eb6ee74bb8519924c1ef7009d77e75da98443c4e10c990b6 |
| cases-0068r2.txt | the cases of 0068r2: 41 lines of 0068.txt, unchanged, under its header (design note, section 9) | 6cba97bca6001fc697d0ada11d727cb137e25c6950af98436ab39184f5d679fa |
| independent-check-2.md | the independent check of the logged run | (in the commit message) |

## The logged run (run.log)

It ran from 23:41:03Z to 23:54:59Z on 2026-12-22 in mode `run`: 217 checks
as expected, 0 not, 0 FINDING lines, script exit status 0, 0 home paths
(run.log 3717-3724).

- The gate: nine PASS (1073-1084, 1086).
- Tests on host and i686: emend-calc 346, calc-survey 147, ref-survey 31
  (1447, 1605, 1647, 2025, 2183, 2225). emend-calc's count is the dry
  run's 345 and ruling I 1's one test.
- The core's budget: 989560 - 533216 = 456344, unchanged (2319).
- emend-calc's sizes: 331064 without recalculate, +1128 on specs/0070 P3,
  and 480020 with it, +1592 (2666-2667).
- The counts over the 39 are the record's (2716-2717), and the `--whole`
  output is the base's byte for byte (2723).
- LibreOffice, keyed by case id; no case differs or is refused untagged
  (2907 for 0068, and the like for the others):

  | file | lines | agree | differ | refused | run.log | over P1's lines |
  |---|---|---|---|---|---|---|
  | 0068 | 418 | 339 | 77 | 0 | 2905 | 387: 317, 68, 0, as P1 (2908) |
  | 0069 | 285 | 226 | 46 | 11 | 3111 | 281: 224, 44, 11, as P1 (3114) |
  | 0070 | 137 | 79 | 47 | 9 | 3254 | 137: 79, 47, 9, as P1 (3257) |

  The counts over P1's lines are P1's; in 0068 the cases are not all the
  same: small-6, int-8, int-9 and floor-13 came to agree, and n-8,
  product-3, mround-2 and mround-15 to differ (2908-2918).
- Round 1's results read again with the case files of 698839a: 0068 agree
  385, differ 0 of 387 lines (3316); 0069 and 0070 not_read 281 and 137,
  none mismatched (3342, 3368).
- The Excel route, emend-calc's values standing in for Excel's: agree 39,
  271 and 125; one difference, the planted weeknum-1 (3582); refused 0, 11
  and 9; dsum-11 not sent (3680).
- The stage, 462 cases (3400): 41 of 0068, 285 of 0069 and 136 of 0070,
  (3374, 3383, 3392).

### LibreOffice's own value for each of the 35 new lines (ruling I 3)

| case | formula | emend-calc | LibreOffice | state | run.log |
|---|---|---|---|---|---|
| int-10 | INT(3-2^-50) | 3.0 | 3 | agree | 2922 |
| int-11 | INT(3-2^-49) | 3.0 | 3 | agree | 2923 |
| int-12 | INT(3-2^-48) | 3.0 | 3 | agree | 2924 |
| int-13 | INT(3-2^-47) | 2.0 | 2 | agree | 2925 |
| int-14 | INT(3+2^-51) | 3.0 | 3 | agree | 2926 |
| int-15 | INT(-3-2^-51) | -3.0 | -3 | agree | 2927 |
| int-16 | INT(100-2^-46) | 100.0 | 100 | agree | 2928 |
| int-17 | INT(100-2^-44) | 99.0 | 99 | agree | 2929 |
| int-18 | INT(2^53-1) | 9007199254740991.0 | 9007199254740991 | agree | 2930 |
| int-19 | INT(123456789012345+0.5) | 123456789012346.0 | 123456789012345 | differ | 2931 |
| small-8 | SMALL($1:$3,1.1) | 3.0 | 3 | agree | 2932 |
| small-9 | SMALL($1:$3,2.5) | 5.0 | 5 | agree | 2933 |
| small-10 | SMALL($1:$3,0.9) | #NUM! | #VALUE! | differ | 2934 |
| small-11 | SMALL($1:$3,3.5) | 9.0 | 9 | agree | 2935 |
| n-10 | N($1:$2) | 0.0 | #VALUE! | differ | 2936 |
| product-7 | PRODUCT(2,) | 2.0 | 0 | differ | 2937 |
| floor-15 | FLOOR(5,0) | #DIV/0! | #VALUE! | differ | 2938 |
| mround-17 | MROUND(TRUE,2) | 2.0 | 2 | agree | 2939 |
| mround-18 | MROUND($1,$2) | #VALUE! | 5 | differ | 2940 |
| mround-19 | MROUND(1.15,0.1) | 1.1 | 1.2 | differ | 2941 |
| mround-20 | MROUND(4.35,0.1) | 4.3 | 4.4 | differ | 2942 |
| mround-21 | MROUND(-6.05,-0.1) | -6.0 | -6.1 | differ | 2943 |
| stdev-7 | STDEV(2,,4) | 2.0 | 2 | agree | 2944 |
| stdevp-7 | STDEVP(2,,4) | 1.632993161855452 | 1.63299316185545 | agree | 2945 |
| var-7 | VAR(2,,4) | 4.0 | 4 | agree | 2946 |
| varp-7 | VARP(2,,4) | 2.6666666666666665 | 2.66666666666667 | agree | 2947 |
| median-7 | MEDIAN(2,,4) | 2.0 | 2 | agree | 2948 |
| mode-7 | MODE(0,,1) | 0.0 | 0 | agree | 2949 |
| averagea-7 | AVERAGEA(2,,4) | 2.0 | 2 | agree | 2950 |
| maxa-7 | MAXA(-1,,-3) | 0.0 | 0 | agree | 2951 |
| mina-7 | MINA(2,,4) | 0.0 | 0 | agree | 2952 |
| weeknum-13 | WEEKNUM($1) | 1.0 | 1 | agree | 3119 |
| weeknum-14 | WEEKNUM(45000,$1) | 11.0 | 11 | agree | 3120 |
| yearfrac-13 | YEARFRAC($1,$2) | 1.0888888888888888 | 1.09166666666667 | differ | 3121 |
| yearfrac-14 | YEARFRAC(1,400,$1) | 1.0916552667578658 | 1.09315068493151 | differ | 3122 |

### The stage

`<home>/emend-testing/work/excel-check-m12-2026-12-22-r2/`, its zip beside
it: 39504 bytes, sha256
baa4b1a193f7ac513b88ef2edca55bcf403a8ba8a8b5e8c1b1488cd1c5ecfb27 (3715).

| file | sha256 |
|---|---|
| README.txt | 55e7f00a85356551bcb2c08193f00f4f30f0a700103f75f3ae4c5c734d5467e6 |
| checklist.txt | 93847445e618c3aa4c58997b34c095627bbf59cec6db3b1e852d26dcdd50a221 |
| excel-check-open.ps1 | cc797d5e7a531cfe0a6abf1741f0bca03b4afb8fa5edb92e440bbbcd7276f256 |
| files/cases-0068r2.xlsx | f0408e233bfd4ed63a0c42afd2b16fe30e1018ffec74d38c8a238cdfb12d24b6 |
| files/cases-0069.xlsx | 10575baf268952fe16fe1f51ae380e277ceaadb2171fea462a682c1f563c0755 |
| files/cases-0070.xlsx | cff00fd66131a5db007f9f43fe48c1cdc07530dae942c1f55c32bd69785dbb35 |
| manifest.tsv | 53d6c74b30d9aa73eb6ee74bb8519924c1ef7009d77e75da98443c4e10c990b6 |

Each is the dry run's staged file. The zips differ because a zip stores
each file's modification time.

## The dry run (dry1-run.log)

At efebb7f: 210 as expected, 0 not, 0 FINDING. The logged run's driver
adds three checks on ruling I's two commits and the two checks on
LibreOffice's own values for each of 0068 and 0069; the parts are listed by
`diff` of the two drivers. Before each run the driver's checks were tried
with the long parts left out or stubbed; those trials are not in the
record.

## Notes

- From the independent check, left as they are, for planning:
  - The comment on `N` does not name one case, seen by reading and not
    run: an area that `INDIRECT` gives inside a name's text carries no
    mark, so `N` would read its first cell there. Every one-value place
    tests the same mark.
  - The message of 6c477ab says "never as name_area"; `N(Whole)` inside
    another name's text was refused as name_area and still is, by
    reading. With no own cell the refusal before 8816ac6 was Area.
  - The logged driver's header comment does not describe ruling I's two
    commits, which its checks cover.

- One line of each log holds a character outside ASCII, LibreOffice's
  value for the fictional case char-5 (run.log 3063).
- stop-report.md is the report as sent to planning at the dry run, before
  ruling I; its figures are the dry run's.
