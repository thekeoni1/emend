# Milestone 11 part 2 P3: the comparison with cached values

Spec: `specs/0062-calc-values-and-operators.md`, "The comparison (P3)".
Planning's rulings J and K (the brief), L (dry1), M (dry2) and N (dry3,
the maintainer's decisions and the word) were given 2026-12-12 and
2026-12-13 by message and drafted outside the tree, so the tree stayed
clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 0228977 | M11 part 1 close-out: commit planning docs (0061 rulings C, D, P2 verification; ROADMAP) |
| P2 record (local) | 5d0161d | M11 part 2 P2 record: values and operators' run log, dry runs, drivers, size, check |
| doc | 64a76ff | M11 part 2 P3: commit planning docs (0062 rulings H to K, P2 verification; ROADMAP) |
| code | 657d88a | M11 part 2 P3: calc-survey --compare; ruling J's document edits |
| code (P3a, ruling L) | af2a4af | M11 part 2 P3a: two diagnostic counts for a number difference |
| code (P3b, ruling M) | 36c091b | M11 part 2 P3b: stored digits and the producer, for a number difference |

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at 36c091b: the environment, the commits, the gate, the tests on both targets, the survey at the doc and code commits, the parser's corpus proof, the comparison, the core's budget, the section bytes, the end checks | eeef4263c183a89493ab3e8320a8b0b169fd38b100dbb01dd9e2ccae3ea8cb08 |
| survey.txt | calc-survey's survey output at 36c091b | d6b96f2cb8a1d8b3fb9635dc567c2b2c38c8f525b896062352b12d4c04f09ce9 |
| proof.txt | calc-survey --proof's output | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| compare.txt | calc-survey --compare's output: ids, keys and counts | b156c3c1820fdfd39355bf42b9d2f488b3707904cbd084cd035f5edd763384aa |
| m11p2-p3-run.sh | the driver of dry3 and of the logged run | ad96320b05db48efde18510717ebdc46793e2a22df81dc6187e45525c82ec64e |
| m11p2-p3-run-dry2.sh | the driver of dry2 (at af2a4af) | 367ec7f71c8bbf4fcbefa623ab21a91cee2e796a55252d7ff6a55559877af8ec |
| m11p2-p3-run-dry1.sh | the driver of dry1 (at 657d88a) | cfd1f7aaa91e2ae8366d4a31b0d8a627d16dea394345bc4a712716b0fa2badee |
| dry1-run.log | dry1 at 657d88a: 116 as expected, 0 not, exit 0 | fccb1013997fdf31787ce801d2e88606222292fc97a54d887731ca2b20f61d15 |
| dry1-compare.txt | dry1's comparison | 469fbff5a20a349dfb5c36e177f11d941973330c4b61d7856eacc8b873c2de07 |
| dry2-run.log | dry2 at af2a4af: 121 as expected, 0 not, exit 0 | 3fff36c247ee5c17f3eca90e53d71088ee283c6c7eae093dbb7dbcc247b60568 |
| dry2-compare.txt | dry2's comparison | cae068be78fdd4e764c54ea99652954bda7409fb45ec495507289b4fa1419ad1 |
| dry3-run.log | dry3 at 36c091b: 127 as expected, 0 not, exit 0 | 7e425e994534a216dd07556fad7191a95acbfb88a0d64e24915dbba3736e212d |
| dry3-compare.txt | dry3's comparison, the same bytes as compare.txt | b156c3c1820fdfd39355bf42b9d2f488b3707904cbd084cd035f5edd763384aa |
| tables.awk | the script that computes the two tables below from compare.txt | 44632c787e0616bf10cb68c48beb107f1ea1295aabcc9385553d9ff1a5e6039f |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

Commit subjects are from `git log`. The independent check's findings
3 (a), (b), (c), (e), (f) and (g) were corrected in this file before the
commit; its answer is kept as it was given.

survey.txt, proof.txt and compare.txt are the files the logged run
wrote, copied unchanged. survey.txt is the same bytes at the doc commit
(run.log line 1451). proof.txt is the same bytes as
`records/logs/m11p1-p2/proof.txt` (run.log line 1491).

## The logged run

run.log: 127 checks and controls as expected, 0 not, 0 FINDING lines,
STOP 0, script exit 0, 0 home paths (lines 1882 to 1903). Started
2026-12-13T00:57:30Z, ended 01:08:04Z.

- The gate printed PASS for each of its nine steps (line 815).
- calc-survey has 48 tests on each target (lines 1217, 1277), 15 of them in compare (line 1383).
- The survey's plan.part2 is 260730 (line 1417).
- The proof: read 262987, printed back equal 262987, refused 0 (line 1487).
- The comparison (lines 1497 to 1598): formulas read 260730, equal to the survey's plan.part2; evaluated 260727, refused 3, unparsed 0, agree 260709, differ 18; read = evaluated + refused + unparsed and evaluated = agree + differ.
- The core's budget is 456360, unchanged (lines 1669, 1670).
- Ruling K 8: the consumer that links emend-calc with its evaluator is 84934 section bytes over the one that links emend with refs alone, 478682 - 393748 (line 1874), measured at 36c091b. The parser's section bytes are 24052 and the evaluator's 60882 (lines 1871, 1872).

## By producer (ruling N 3)

Computed from compare.txt with:

    awk -F'\t' -f records/logs/m11p2-p3/tables.awk records/logs/m11p2-p3/compare.txt

The producer is read from the zip entry `docProps/app.xml`, the entry
name Excel writes; the package's root relationship is not followed
(ruling N 4). `excel` is an Application element whose text is
Microsoft Excel, `other` is any other text, `absent` is a missing
entry or element. The text is compared and dropped; it is in no output.

| producer | workbooks | read | same_double | digits_15 | text | boolean | error | differ | refused | unparsed |
|---|---|---|---|---|---|---|---|---|---|---|
| excel | 17 | 148 | 132 | 0 | 13 | 0 | 0 | 0 | 3 | 0 |
| other | 17 | 260492 | 195608 | 64870 | 0 | 0 | 0 | 14 | 0 | 0 |
| absent | 5 | 90 | 86 | 0 | 0 | 0 | 0 | 4 | 0 | 0 |
| all | 39 | 260730 | 195826 | 64870 | 13 | 0 | 0 | 18 | 3 | 0 |

The workbooks Excel wrote: 148 formulas read, 132 agree as the same
double, 13 as text, 0 differ, 3 refused.

## By workbook (ruling L 3)

| id | producer | read | same_double | digits_15 | text | boolean | error | differ | refused | unparsed |
|---|---|---|---|---|---|---|---|---|---|---|
| 054df34b1472 | other | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 0d7a34c16e9d | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 0fbf4e5e3be9 | other | 24 | 15 | 9 | 0 | 0 | 0 | 0 | 0 | 0 |
| 15205770ae5c | absent | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |
| 16c3be622455 | other | 107 | 72 | 28 | 0 | 0 | 0 | 7 | 0 | 0 |
| 18d1e8ba72b5 | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2adafe76df11 | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 3084c0591814 | excel | 15 | 6 | 0 | 9 | 0 | 0 | 0 | 0 | 0 |
| 40d747fb5d9e | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 453a166dcdfe | absent | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 495c7b79b183 | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 4bd861696651 | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 63e820d98612 | other | 75 | 62 | 13 | 0 | 0 | 0 | 0 | 0 | 0 |
| 6778a242d1f9 | excel | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 6e0be3d0f2b1 | absent | 82 | 82 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7055450ada76 | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 75387404b8af | excel | 33 | 33 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7935c5119065 | excel | 67 | 67 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 80adab651c77 | other | 40 | 27 | 13 | 0 | 0 | 0 | 0 | 0 | 0 |
| 885819a9642e | other | 24 | 15 | 9 | 0 | 0 | 0 | 0 | 0 | 0 |
| 8aaebea134fb | excel | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 90a5b01f9541 | absent | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 9132ce5303d8 | other | 130000 | 97628 | 32372 | 0 | 0 | 0 | 0 | 0 | 0 |
| 91d2bdffa46a | absent | 6 | 3 | 0 | 0 | 0 | 0 | 3 | 0 | 0 |
| 9956034c4326 | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 9ada43d71c80 | other | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 9de2ee20fc6a | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| a72460f992a8 | other | 75 | 62 | 13 | 0 | 0 | 0 | 0 | 0 | 0 |
| ab0e6a529465 | other | 130000 | 97628 | 32372 | 0 | 0 | 0 | 0 | 0 | 0 |
| ae7e17525a35 | other | 107 | 72 | 28 | 0 | 0 | 0 | 7 | 0 | 0 |
| bdfe649d5b97 | other | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| d8245b84086f | other | 40 | 27 | 13 | 0 | 0 | 0 | 0 | 0 | 0 |
| ed2fbd304d51 | other | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ed4c55f07c69 | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| f2ba081da509 | other | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| f3a462783621 | excel | 29 | 22 | 0 | 4 | 0 | 0 | 0 | 3 | 0 |
| f56906d42e0a | other | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| f8459281d739 | other | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| f9efcac9808f | excel | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

Two workbooks, 9132ce5303d8 and ab0e6a529465, hold 130000 formulas each:
260000 of the 260730. The other 730 are in 18 workbooks; 19 workbooks
hold none. The two account for 64744 of the 64870 agreements to 15
digits. Both are `other`; the cached value of every formula compared in
them is stored with 12 or fewer significant digits (compare.txt,
digits.cached.*; other cells are not measured).

## The two limits (maintainer, 2026-12-13, ruling N 1 and 2)

1. 14 number differences, 7 each in 16c3be622455 and ae7e17525a35, both
   `other`. Each reads a formula precedent. In these two the cached value
   of every compared formula is stored with 13 to 15 significant digits,
   and so are the fewest-digit and most-digit numeric precedents of each
   of the 14 (compare.txt, digits.*); other cells are not measured. Gaps against the result: 12 in 1e-15 to 1e-12, 2 in 1e-12
   to 1e-9; against the largest operand: 12 in 1e-15 to 1e-12, 2 under
   1e-15 (compare.txt, gap.* and opgap.* by id). Decision: a stated
   limit; the producer is not Excel and stores each value rounded to 13
   to 15 digits. No evaluator change.
2. 4 number differences, 3 in 91d2bdffa46a and 1 in 15205770ae5c, both
   `absent`. None reads a formula precedent; 15205770ae5c's reads no
   numeric precedent. Their stored values have 12 or fewer digits. All
   4 gaps are in 1e-12 to 1e-9 against the result and against the
   largest operand alike.
   Decision: a stated limit whose cause the counts could not determine.
   No cell of them was read by either session.

Comparisons in this part and in parts 3 to 5 report the Excel-written
workbooks apart from the rest; a published sentence about agreement
cites the Excel-written figure (ruling N 3).

## The 3 refused (part 3)

3 formulas in f3a462783621 (`excel`) are refused with class `area`:
a stated limit taken up with areas in part 3 (ruling L 1).

## The dry runs

- dry1 at 657d88a, driver cfd1f7aa: 116/0/0. The totals it had keys for
  are the logged run's; 18 differ. Ruling L asked for the operand gap and formula
  precedent counts (P3a).
- dry2 at af2a4af, driver 367ec7f7: 121/0/0. Ruling M asked for stored
  digits and the producer (P3b).
- dry3 at 36c091b, driver ad96320b: 127/0/0. Ruling N gave the word with
  the driver unchanged.
