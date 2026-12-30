# The fourth, narrow check of M14 part 3 P5 (specs/0076, ruling Y 5)

Counts: kind 1: none. Kind 2: 2. Kind 3: 8. I came upon no wrong value of the crate outside the rulings and the
stated limits, and no false line in a log.

## How independent this was

- A fresh session with the brief and the given files. I built emend-calc from the given source and worked exact
  values in 400-digit decimals by code of my own, on the doubles that each call holds. The build is deleted.
- Not independent: I had read the draft, the rulings, the findings and the three earlier answers first. For the
  table of `FV` I took the seed and the way of drawing the calls from `balance-calls.py`; the exact values, the
  running and the scoring were mine.
- Read from the logs, not run: LibreOffice, i686, the size, the suites, the corpus, 0.4.0. The 0.4.0 column of
  `balance-score.txt`, and the tables of `RATE` and of `IPMT` and `PPMT`, I compared with their files only.

## Kind 1

None.

## Kind 2

K2-1. **"`docs/calculation.md` still says that `PV`, `FV`, `IPMT` and `PPMT` differ from Excel in the last digits,
  which is false for these calls" says more than its primaries.**
  - The page's sentence is under "Limits the 0.4.0 Excel check leaves", for "the cases Excel was given": the six
    functions "`PV`, `FV`, `NPV`, `NPER`, `IPMT` and `PPMT` differ from Excel in the last digits in nine cases". It
    counts nine cases, and none of the draft's calls is among them.
  - No file given holds an answer of Excel for these calls. The fault is measured against exact values. Ruling X 2
    leaves the formula to "part 4's answers of Excel", so what Excel gives there is not known.
  - Ruling Y 4 has the same words, so the draft follows it; I disagree with both. What is true: the page names the
    last digits alone, and a reader is not told that at long terms the result can be wrong by any amount.

K2-2. **What made `balance-score.txt` is not all kept, and what the file table says of it is not so.**
  - `balance-score.py` prints its first block, seven calls with exact, present and 0.4.0 values, from a file
    `module-calls.txt`. No such file is in the record and no script kept makes it. `balance-calls.py` has five calls
    in that place, among them `PV(-.5,1100,-50.,-100.)`, which is not the call of the module or the block.
    "What made ... balance-score.txt" is therefore true of the five bands only.
  - The table calls the block "the calls the module names". It lacks five that the module names:
    `PPMT(0.1,360,400,1000)`, `IPMT(0.294,...)`, `PMT(-0.99,...)`, `PMT(-0.5,1030,...)` and `PV(1E64,...)`. It has two
    that the module does not name, `FV(1,60,-1000,1000)` and `PPMT(0.5,1750,1845,0,-1E20)`.
  - No value is in doubt: I ran all seven and each has the exact and present value the block gives.

## Kind 3

K3-1. "The two commits after the run are of the module's text alone": four commits follow e744c9d, two of the spec
  and two of the module (`after-2.log` says so). Say "the two commits of comments".
K3-2. "A growth or a payment below 2.2E-308 is lost, in all five": the payment is a step of `IPMT` and `PPMT` alone,
  and the first example is not lost but keeps five digits. The module has both right ("the payment inside `IPMT` and
  `PPMT`", "keeps few digits or is 0").
K3-3. "`FV` is the difference of two terms, and `IPMT` and `PPMT` are worked from it" gives no reason for `PV`, which
  is in the table below it. The module does: `PV` so with s at a rate below 0.
K3-4. "In all but `PMT`" holds against the size of the terms. Against its own value `PMT` loses digits too where its
  two terms nearly cancel: `PMT(0.1,200,1000,-189905276460.46)` gives -1.0686562802105029E-12, right is
  -1.0660195143644732E-12. The module's general sentence on cancelling covers it, and the amount is nothing.
K3-5. "One is refused without it, a call that every rate solves": `rate-score.txt` counts that call as wrong with the
  step. The draft leaves out that half, so "it costs last figures alone" stands beside an unexplained call.
  `finding-rate.md` explains it: wrong only by the measure.
K3-6. The first trial's full sha256 is in no file given; `stop-report.md` has its first eight digits, which agree.
  The draft does say that the run is not in the record.
K3-7. A blank line is missing before "## What differs from the papers here".
K3-8. The module's sentence on the counts gives `IPMT` and `PPMT` their high band (1498 of 1534) and `FV` its low band
  alone. `balance-score.txt` has 502 of 503 for `FV` at 1E14 or above. Not false; a reader of `FV` gets the good half.

## 1. Every number and string in a primary

Yes, but for the findings above. Checked:

- The sha256 of all 51 files in the two tables: right. The spec and `0076.txt` have those in the commits' messages.
- Lines counted by me, as expected / no / FINDING: `after-1.log` 20/0/0 (1814 lines), `after-2.log` 20/0/0 (1823),
  `run-1.log` 635/0/0, `run-2.log` 669/0/0, `trial-2.log` 667/1/0, `dry.log` 614/0/0.
- Every line of `run-2.log` cited, and 4253 of `trial-2.log`: each says what the draft says.
- The 48 rows by function against `compare.txt`; their sums 650, 404, 209, 37; 169, 106, 1, 86, 31, 11; 28, 4, 2.
- 344 and 63; 355, 39, 13; the causes 41, 4, 3, 1, 12, 2; 71 by hand; 75, 99 and 98 of 125.
- The sizes, with the row new since the third check: 410712 - 385384 = 25328, 542860 - 517592 = 25268,
  410412 - 385400 = 25012, 543056 - 517608 = 25448.
- The three tables by band against `rate-roots.txt`, `periods-score.txt` and `balance-score.txt`.
- The counts of the earlier checks: 3, 5, 7; 1, 5, 6; 1, 4, 7.
- `results.txt`, made again from the source as the driver does it: the same byte for byte.

## 2. The sentences changed since the third check

Each says what its primary says, but for K2-1, K2-2 and K3-1 to K3-5. What the draft says of the third check is true:

| Its finding | The draft | True |
|---|---|---|
| K1-1, K2-1, K2-2 | limits now | yes, in the module at 455cb46 and in the draft |
| K2-3, K2-4 | mended | yes (K2-1 above is on the wording of the first) |
| K3-1, K3-2, K3-4 to K3-7 | mended | yes; K3-5 in part (K3-5 above) |
| K3-3 | not mended | yes; the seventh and the fourth digit are right |

`after-2.log` shows what the draft says of it: the four commits in turn, `crates` without comments the same as
e744c9d's, nine gate steps, 615, 154 and 31 tests on both targets.

## 3. The text of 455cb46

- All ten calls it gives, run and worked exactly: the values given and the right values are as written, `#NUM!` too.
- `FV` over the 6000 loans: 4500, 578, 302, 117 and 503 calls, the same counts in every column, and the largest
  9.03E-11, 9.0E-8, 1.14E-3, 0.104 and 3.38E+37. "Not more than 9.1E-11" is right, and 106 of 503 also.
- 8582, 2.3E-12, 1534 and 1498 agree with `periods-score.txt` (2.23E-12), and the scope it gives is the scripts'.
- The draft and the module agree but for K3-2 and K3-3, where the module is the better of the two.
- 6000 random calls of the five functions, both types, rates 0.00008 to 0.3 and -0.001 to -0.899, to 1200 periods:
  no result is off by more than 1E-14 of its largest term. 203 are `#NUM!`, all at rates below 0, the stated limit.
