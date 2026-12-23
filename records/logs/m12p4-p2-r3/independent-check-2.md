# M12 part 4 round 3: the independent check of the logged run

A fresh subagent, given the files below, the trial logs, the repository and
none of the conversation, answered CLAUDE.md's three questions. The first
check, of the dry run at a9c0158, is in stop-report.md. The inputs, by
sha256 (README.md is the draft, before the fixes its question 3 named):

    ab785a14106a215feb674c01601208f80cae93be9f10f89d2020b926f08bb3f5  code2.diff
    2ee416d70c6b0daa2a8c630385edf88027e25b65592bafeb655d398de0909526  m1.diff
    5b9492237f3922730a0c963349717d94c384e2477e81e5a23f0158701625ea34  driver.diff
    a599c98a32290fd8a9ed2c0c11d95ab09acaf84959bd368f4fa5b11040fc09d5  README-as-checked.md
    70f59cca4f6352e60513e135b05befd487ee317903c3cadb26bf3f047a7d9bf6  run.log
    62d4ae19a6c1c1a0bad7ee946e2f0a3d03d9f92abb69ba86e177ecfeca6d5160  dry1-run.log
    1066a82c3616f66a48a0cb6d3e936145bccf1a7adb0bf937674e4a5e91db5fdc  m12p4-r3-run.sh
    9d1550b74ad6c353fb66780f9c6e5d88582636061a65479c9c7658c0803584f9  design-note.md
    7752e8e91d1278ef87c20fd461363990de321a087e0f914d7a9ac0532e205776  stop-report.md
    606bf2147d83575cde0eb5cc4ec80151606575b1af74936651a881ad5cec8ab7  0071-excel-check-and-release-0-4-0.md

Its answer, verbatim:

**1. YES: the diff does what rulings K, L and M say, and I found nothing unruled. One cosmetic part of M 1 is only partly done.**

`code2.diff` and `m1.diff` are byte-identical to git's own diffs. I read the non-test code of K 1 to K 14 and the cases tool's two arms. Each change is its item's, `recalc/book.rs` is untouched, and `split_character` is the 22nd class and last. The case files gain 14, 16 and 9 lines, and four tags change.

`m1.diff` against M 1:

- **`LEN` sentence:** closed. `eval/text.rs` now says `FIND`, `SEARCH`, `MID` and `REPLACE` count two units and `RIGHT` one, as the code does.
- **`financial.rs`:** closed. irr-16 is cited for -1 alone, and below -1 is "unread". A power that is no real number and `PV` at -1 are "both unread". irr-20, pv-9 and pv-10 ask these.
- **`database.rs`:** closed. A logical a function gives is "unread".
- **The test:** it tests the rule, through `recalculate`. The header is row 1. Without A9 the last row in use is 5, so 4 records; with A9 it is 9, so 8. The first half is the control. Its style is `s="0"`, the default format; `book.rs` counts any cell held, so this does not weaken it.
- **No value changed:** outside the test file only `//!` lines change.
- **Three long lines wrapped:** two of three. In `financial.rs` the lines of 131 and 91 characters are gone. In `lookup.rs` the line of 88 is wrapped, but the rewrap leaves a new one of 92 ("text takes its text as..."). The commit message's "three long lines are wrapped" is loose there.

The first check's gaps are closed, that line apart. Its remark that K 8's comment sits inside entry 9 still holds; M did not ask for a change.

Small remark: `database.rs` says a row with a style alone is in use "(ruling L 9)", but not that Excel has not been asked it.

**2. YES: the logged run's log holds what the spec and sections 5 and 6 require, with the required results.**

| Requirement | run.log | Result |
|---|---|---|
| Tree clean, HEAD, commits, M's two commits | 932 to 1190 | as expected |
| Gate | 1193-1200, 1204 | nine PASS |
| Tests, host and i686 | 1572, 1732, 1774; 2157, 2317, 2359 | 351, 149, 31 on each |
| Core budget | 2453 | 456344 |
| Sizes | 2800, 2801 | -164 and -392, each under 3000 |
| Counts over the 39; `--whole` | 2843 to 2866 | the record's; six new keys, each 0; the rest identical |
| LibreOffice over round 2's lines | 3067, 3269, 3442 | 336/80/0, 222/47/14, 81/45/9 |
| Round 1 again | 3496 to 3577 | 385 agree, 0 differ |
| Round 2 again | 3578 to 3734 | 38/1/0, 268/1/14, 104/21/9, each exit 0 |
| Route without Excel | 3735 to 3931 | planted weeknum-7 found; dropped line gives exit 1 |
| Stage and zip | 3932 to 3960 | seven files, 72 cases |
| Summary | 3961 to 3969 | 246, 0, 0; exit 0; 0 home paths |

The note's 70 cases and its 17 for dcount-9 and dcount-10 became 72 and 18 through ruling L; the log checks both (3769, 3925).

Limits, not failures: the log gives hashes, not text, for the staged README and checklist. I read both; there is no recheck by hand. It does not print the staged formulas, so planning reads them from the workbooks. Round 1's 0069 and 0070 exit 1, as expected.

**3. YES, with remarks: I found no wrong number.**

- **Hashes:** I recomputed the twelve given in the file table; all match. The seven staged files and the zip (19479 bytes) match on disk. The stage folder holds no results or machine file.
- **39 new lines:** compared by script with the log at the line numbers cited; all 39 match in id, formula, both values and state.
- **Counts:** I counted 246 and 242 "as-expected" lines in the two logs. 46 commits; 351 = 350 + 1; 19 of the 22 changed lines agree and three are refused.
- **Case files:** every case line of the three subsets is a line of its full file, unchanged; only the `not-sent` line is left out.
- **"byte for byte" with the dry run's stage:** the seven hashes are the same in both logs.
- **Trials:** t1 and t2 passed 114 checks, t3 118. t1 shows irr-19 as `#NUM!`; t2, t3 and the logged run show `#VALUE!`. t1 and t2 precede the dry run, t3 the logged run.

Remarks:

- **"one row off":** loose. In t1 the results lines carry the right rows and formulas, but the LibreOffice workbook's inputs sit one row lower. The formulas were therefore worked over the wrong row's inputs; no value was copied from a neighbour. In t1's 0070 results irr-19 alone differs from t2's.
- **`--whole` citation:** 2864-2866 omits the six lines and the check that each is 0, which are at 2857-2863.
- **"72 cases: 20, 30 and 22 (3769)":** that line gives 72 alone; the parts are in the section beginning at 3735.
- **`independent-check-2.md`:** listed, but not there yet; its hash is left to the commit message.
- **"It was seen by reading irr-19's value":** rests on the stop report; no log can show it.
