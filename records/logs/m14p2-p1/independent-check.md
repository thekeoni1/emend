# Independent check: Milestone 14 part 2 P1 (specs/0075)

## What I read and ran

- Read:
  - the spec with rulings A, B and C; the word (its sha256 is the one given)
  - the five diffs, each equal to `git show` of its commit
  - the code of `precise.rs`, `angles.rs` and `whole.rs`, the change to `math.rs`, and the tests
  - the driver, README.md, sizes.md, both stop reports, the design note and fix-1.diff
  - 16 of Microsoft's saved pages
- Of the logs, I read the cited lines, the summaries and the check lines, not every compile line.
- Ran, in copies under `<phase>/check/work`, on the host and on i686-unknown-linux-musl:
  - `precise.rs` over my own inputs, against my own reference (Python `decimal` at 160 digits, my own series and argument reductions). A sample of 9512 at 260 digits gave the same doubles.
  - `FACT`, `COMBIN`, `PERMUT`, `GCD` and `LCM` against Python's whole numbers.
- Ran on the host alone: 29 changes of the code, against the tree's own tests.
- I did not run the driver, open the corpus or use the phase's reference maker.

## 1. Do the diffs do what the spec and its rulings say, and nothing else?

**YES for what the code computes. PARTLY for what its text says.**

Evidence for the code:

- The 24 are in `FUNCTIONS` with the note's counts. The domains, `ATAN2(0,0)`, the 2^27 limit, `PERMUT` at 0, the four boolean refusals and the 2^53 limits are as ruled.
- The pages I read agree with the rules marked "as documented" in `angles.rs` and `whole.rs`. For `FACT` below 0 my extract of the page did not reach the examples, so I did not confirm that one.
- `one_value_each` reads every argument before it returns an error, as the loop it replaces in `math.rs` did.
- No 128-bit number is left in `whole.rs`. No `unsafe` is in the crate but the forbid line (run.log 648 to 650).
- d36eef0 makes a panic a failure. e7d3a7d is fix-1's two cases.

Errors, all in text:

1. `precise.rs` line 15 says the tests compare "with a value of 60 digits". The table's header, `precise/tests.rs` and the maker say 90.
2. `whole.rs` says "A factor from 2^996 leaves no number in the pair". That is not so between 2^996 and about 2^997: 134217729 x 2^996 is 8.99E307, a finite double. `1E300` is itself above 2^996 (2^996.58) and is computed. The code is right; the bound in the comment is not. README.md, both stop reports and ruling B 4 repeat it.
3. The message of 6216500 names four checks. Its diff also takes `.max(0.0)` out of `ODD`, and moves the step that makes -0 a 0 from the two inputs to the result. Neither is named there or in stop-report.md's departure 3. I found no value changed by them.

## 2. Do the logs contain every line required?

**PARTLY.** Every lane is there and clean. The rule "each new check changed in a copy" is not met in full.

Present in run.log:

| Required | Lines |
|---|---|
| gate, nine PASS | 654 to 673 |
| emend-calc depends on emend alone | 665 to 668 |
| tests on both targets, 455, 150 and 31 | 1155 to 2064 |
| budget 420120 | 2153, 2154 |
| 44 rules, the counts four ways | 2157 to 2903 |
| the loop's stop (ruling B 4) | 2479 to 2487 |
| manifest before and after | 2907, 3405 |
| whole-workbook output against the base | 3399, 3402 |
| four older case files | 3447 to 3470 |
| sizes, 128-bit search | 3510 to 3551 |
| wider comparison and its control | 3557, 3560 |
| reference tables made again | 3566 to 3585 |
| summary, 255, 0, 0, exit 0 | 3592 |

Error:

4. "What carries from part 1" asks that for each new check the driver changes the rule and shows the named test fail. Several new checks have no row. I changed 29 places, one of them a control that alters nothing. 13 fail a test. 16, the control included, fail none. Four of the 16 matter:
   - **`ATANH` below -1.** With `x.abs() >= 1.0` made `x >= 1.0`, all tests pass, but `ATANH(-1.5)` then panics in a debug build. The tests hold -1, 1 and 2, and nothing below -1. The driver's row 8 takes the whole check out, so it does not see this.
   - **`RADIANS`'s one factor**, a documented choice. With `x * PI / 180.0` all tests pass, yet 29187 of 100000 values I tried differ. `DEGREES` has a row; `RADIANS` has none.
   - **`COMBIN`'s smaller of k and n - k.** With k alone all tests pass, but `COMBIN(1E10,9999999999)` does not return in 30 seconds.
   - **The exact sum `Pair::sum(n, -back)`.** With `Pair::new(n - back)` all tests pass, but 611 of 12000 `COMBIN` and `PERMUT` values of numbers past 2^53 are then not the nearest double.

   The code as committed is right in all four. What is missing is the test and the row.

Remarks:

- In `precise.rs` these can also go with no test failing:
  - the 2^-27 branch of `sin`, `tan`, `asin`, `sinh` and `atanh`
  - the series below 0.3 of `sinh` and `tanh`
  - the 2^-60 branch of `angle`
  - the second term for large `asinh` and `acosh`

  Over my inputs the first two groups change no result. The 2^-60 branch does: without it 324 `ATAN2` results are off, not 124. Ruling B 2 says "Code that no test holds does not stay", so planning may want to rule on these.
- The acceptance names the counts of `records/logs/m14p1-p3/README.md`. The run compares with Milestone 12's output plus 446 lines. That record says its own rest was Milestone 12's byte for byte, so the comparison is indirect but sound.
- Step 9 of the gate is one line, "PASS privacy" (673). The log shows no count of what it read.

## 3. Does every number and quoted string appear in a primary?

**PARTLY.** All sha256 values, line numbers, counts, times and sizes I checked in README.md, sizes.md and the two stop reports are right. The exceptions are below.

Errors:

5. sizes.md: "a build moves by some 16 bytes with its directory's name". Its own figures show 32 in one case: -3166 in the second dry run (dry2-run.log 3538), -3134 in the logged run (run.log 3542). The cause given is not shown by this run either.
6. stop-report-2.md, "What no test holds": "Nothing I know of among the rules." Item 4 shows four that no test holds.
7. README.md and stop-report.md say 6216500 took out four checks. See item 3.
8. README.md, stop-report.md and stop-report-2.md give "a factor from 2^996" as the bound. See item 2.

Sentences with no primary in the record:

- stop-report.md: "the row failed as it should before 6216500", and "I tried again only some of the rows". No log shows either.
- stop-report.md: the trial of fix-1.diff "in a copy", 454 on both targets. No log of that trial is among the recorded files. The second dry run shows the same result later.
- stop-report-2.md cites `<phase>/rows1/run.log`. It exists, has the sha256 given and says 128, 0, 0, exit 0, but it is not among the files to be recorded.
- `make-reference.py` made all three tables. The record holds its sha256 (run.log 3565) and not the file, so a later reader cannot make the tables again.

Remarks:

- README.md's "Choices for part 4 to ask Excel" is shorter than the modules' lists. It leaves out:
  - the one factor of `DEGREES` and `RADIANS`
  - `EVEN(0)`, `ODD(0)` and `ODD` from 2^53
  - `COMBIN` and `PERMUT` of any size
  - `GCD` of no number
- `SQRTPI(6E307)` is `#NUM!` because the product passes the doubles, though the root is about 1.37E154. A test holds it for 1E308. No report names it, and it is not in the module's list of choices.
- README.md's claim on the nearest double is kept to the inputs a test holds. That is as ruling A 1 asks.

## 4. The routines at the edges

218790 inputs, 12631 to 34484 a routine. Both targets gave the same bits for every one. So did 1040000 further random inputs, compared between the targets only, and 10000 inputs of `cosh` just above a midpoint.

| Routine | Inputs | Not the nearest double |
|---|---|---|
| sin, cos, tan | 17605, 17947, 17734 | 0, 0, 0 |
| asin, acos, atan | 12631, 12667, 13001 | 0, 0, 0 |
| sinh, cosh, tanh | 18676, 18676, 15402 | 0, 0, 0 |
| asinh, acosh, atanh | 13001, 14303, 12663 | 0, 0, 0 |
| atan2, ordinary and edge inputs | 32384 | 0 |
| atan2, inputs built to fail | 2100 | 124 |
| cosh, 1 + m^2 2^-53 and a hair, m odd | 10000 | 0 |

The inputs cover:

- subnormals and both sides of 2^-27
- the doubles closest to multiples of pi/2, by continued fractions
- the last 400 doubles below 2^27
- 700 doubles below 1 for `asin`, `acos` and `atanh`, and 1500 above 1 for `acosh`
- 1000 doubles each side of the overflow edge of `sinh` and `cosh`
- the largest doubles for `asinh`, `acosh`, `tanh` and `atan`
- quadrants, axes and extreme ratios of `atan2`

The 124 are each one unit in the last place off, in two kinds:

- **Subnormal results, 100 of 600.** y / x is an exact tie, and the angle is a hair below it. The code rounds the quotient to even. Example: y = 3 x 2^-1074, x = 2 gives 2 x 2^-1074, where the nearest is 1 x 2^-1074.
- **y / x built to lie within about 2^-107 of a midpoint, 24 of 1500.** The ratios were from 2^-40 to 2^-59. Example (y, x, result, nearest):
  - `0x1.168dd96aaa73fp+0`, `0x1.57fac23f3a031p+52`
  - `0x1.9e9de822c2397p-53`, `0x1.9e9de822c2398p-53`

These do not contradict the claim ruling A 1 allows. They show that `ATAN2` is not the nearest double for every input, so no later document should say so. My inputs do not include the known hardest cases of the other routines, and I claim nothing about those.

`FACT`, `COMBIN`, `PERMUT`, `GCD` and `LCM`, on both targets:

- 60630 calls, 0 wrong. They include every `FACT` to 174, the largest number each count allows and one past it, numbers to 2^53, and `GCD` and `LCM` about 2^53.
- 12000 calls of `COMBIN` and `PERMUT` with numbers from 2^53 to 2^120, 0 wrong.

## Conclusion

I found no wrong value but the 124 built cases of `ATAN2`. The logged run is clean and its figures are reported correctly. What I would correct before the record:

- the sentence on 16 bytes in sizes.md
- the account of 6216500
- the 2^996 bound and the "60 digits" comment
- a statement of the rules no test holds, `ATANH` below -1 first

My scripts and short outputs are in `<phase>/check/work/own`. The copies and build trees are deleted, and the repository's tree is clean.
