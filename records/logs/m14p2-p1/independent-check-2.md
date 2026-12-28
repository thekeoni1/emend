# Second independent check: Milestone 14 part 2 P1 (specs/0075)

**Result: `ATANH` returns a wrong last digit for about one in seven of the doubles from 2^-54 up to 2^-53 in size.** This is an error of the code, new since the first check. c058210 caused it by removing a branch. The logged run is clean only because no test holds a value there. Under ruling G 4, "A wrong value stops it."

## What I read and ran

- **Read, the inputs:**
  - the spec with rulings A to G, and the word (its sha256 is the one given)
  - the 15 diffs, each equal to `git show` of its commit; of these, in full, `c058210`, `868ca17`, `dbd7493`, `6608788`, `5ba4bab` and `a7ccac9`
  - `precise.rs`, `angles.rs`, `whole.rs`, the tests of `precise.rs` and `whole.rs`, and the driver's table of rows
  - README.md, sizes-2.md, stop reports 3 to 5, the trial logs and the first check
- **Read in part:** `run-2.log` (its check lines, cited lines and summary, not every compile line), and the saved pages of `FACT`, `COMBIN`, `PERMUT`, `ATAN2`, `QUOTIENT`, `GCD` and `LCM` (the lines on errors and truncation).
- **Not re-read:** the diffs of the first five commits, beyond the equality above.
- **Ran, on the host and on i686-unknown-linux-musl:**
  - `precise.rs` over 295330 inputs of my own, against my own reference (Python `decimal`, 150 digits, other series than the code's). A sample of 5959, all but the exactly known misses among them, gave the same doubles at 260 digits.
  - a count by binade of every odd routine, and of `cos` and `cosh`, below 2^-27, about 74 million calls a target
  - 222443 calls of `FACT`, `COMBIN`, `PERMUT`, `GCD` and `LCM` through the evaluator, against Python's whole numbers
- **Ran on the host alone:** the same 295330 inputs through `precise.rs` as it was at f277c20.
- I did not run the driver, open the corpus, or use the phase's reference or its maker.

## 1. Do the diffs do what the spec and its rulings say, and nothing else?

**PARTLY.** The other changes since 0f32ae5 are as ruled. One is not.

**Error 1 (code): c058210 takes out a branch of `atanh` that changes results.**

- Ruling D 3 lets a branch come out only if it "changes no result over the reference inputs and the check's". That was so of those inputs, and it is not so of the function.
- For 2^-54 <= |x| < 2^-53, 57545 of 400000 random doubles come back one unit in the last place off. At f277c20 it was 0 of 400000. In every other binade below 2^-27 I found none.
- Through the evaluator, on both targets:

| Formula | Result | Nearest double |
|---|---|---|
| `ATANH(5.690547729478042E-17)` | 5.690547729478043e-17 | 5.690547729478042e-17 |
| `ATANH(6.934595166167239E-17)` | 6.93459516616724e-17 | 6.934595166167239e-17 |
| `ATANH(-7.835717991584214E-17)` | -7.835717991584216e-17 | -7.835717991584214e-17 |

- These are not near-midpoint cases. The true value differs from x by a relative 2^-109, so x itself is the answer, and the code misses it by a whole last bit.
- By my reading of the cause, `atanh` takes the logarithm of (1 + x) / (1 - x). A pair near 1 holds some 2^-106, which at x near 2^-54 leaves no digits to spare. `asinh` has the same weakness and keeps its branch.
- The trial missed it by chance: only 2 of the 12699 `atanh` inputs in `<phase>/d-trial/inputs.txt` lie in that binade.
- `sin`, `tan`, `asin`, `atan`, `sinh`, `tanh` and `asinh` returned the argument for all 8340000 inputs each, and `cos` and `cosh` gave 1 for all 3980000 each. Taking the branch out of the other five is therefore supported.

As ruled, by my reading of the diffs:

- the tests of the four rules (868ca17)
- the `past` condition and the two cubes out, `COSH(2^-26)` in (6608788)
- one order of factors, ln 2 as a pair, two `ATAN2` values (5ba4bab)
- `COMBIN(1040,690)` (a7ccac9)

In `divisors`, a result past 2^53 leaves 0, and each later step then gives 0, so ruling E 2's reason holds. The pages I read agree with the rules marked "as documented". `FACT` of a negative number is `#NUM!` on its page, which the first check could not confirm.

## 2. Do the logs contain every line required?

**YES for the lines. They do not show Error 1.** In `run-2.log`:

| Required | Lines |
|---|---|
| nothing pushed, the chain of 20 commits | 655 to 718 |
| gate, eight PASS and step 9 | 766 to 786 |
| emend-calc depends on emend alone | 777 to 780 |
| tests on both targets: 455, 150, 31 | 1269 to 2179 |
| budget 420120 | 2267, 2268 |
| 89 rows, one on both targets, the counts four ways: 94 changes | 2271 to 3525 |
| the loop's stop | 2422 to 2430 |
| manifest before and after | 3530, 4028 |
| whole-workbook output against the base | 4022 to 4025 |
| four older case files | 4071 to 4094 |
| sizes, 128-bit search | 4139 to 4175 |
| wider comparison and its control | 4179 to 4187 |
| reference tables and checksums made again | 4189 to 4209 |
| summary: 350, 0, 0, exit 0 | 4216 |

Gap: ruling D 3 asks for a reference value and a row for a branch that changes a result. `atanh`'s has neither. The table's `atanh` values step from about 1e-20 to 2^-27, and its checksum draws from -1 to 1, so neither tests that binade.

Remark: the comparison with the LibreOffice reference tool is P3's by the spec, so its absence here is right. The tool that made the reference values is named with its version (line 4191 on, and README 115).

## 3. Does every number and quoted string appear in a primary?

**PARTLY.** Every sha256 in README's two file tables equals its file, and those of the five row logs are right. The line numbers, counts, times and sizes I checked in README.md and sizes-2.md are right. The exceptions follow.

Errors, all of the text:

2. **stop-report-3.md line 58** gives `atanh` "0" results that differ and "out". The 0 is what `trial-vary.log` shows for its inputs. As a statement about the branch it is wrong (Error 1).
3. **README.md lines 113 and 114**, "The changes since then altered no result over its inputs", is true as worded. It will mislead unless the record says that they altered `ATANH`.
4. **README.md line 127**, "Steps, their code being right", heads the list of what no test holds. `atanh` below 2^-27 belongs in neither that list nor the claim, and the README does not name it.
5. **`precise.rs` lines 17 to 20 and 32 to 33** (comments):
   - They name `atan2` alone as known to miss. Part 4 shows misses in ten more routines.
   - They say that `sinh`, `tanh` and `asinh` need care near 0 and leave out `atanh`, whose identity loses it too.
6. **stop-report-5.md line 63**, "every test of the tree still passes". `trial-half.log` shows 10 passed and 446 filtered out. `trial-margins.log` line 6 shows 18. No log shows the whole tree with the limit at n / 1.5.
7. **stop-report-4.md lines 67 and 68** cite `<phase>/d-trial/margins.log` with sha256 ff32e975... The file there now has f4b7c6c3..., that of stop-report-5.md and of `trial-margins.log`. The version cited no longer exists under `d-trial`, and README.md does not say so.
8. **stop-report-5.md line 82**, 2^-27: "the series holds below it as well". `asinh` has no series in this code. README.md line 151 words it correctly.

Remarks:

- README.md line 138, "nothing failed", rests for `whole.rs` on runs of 18 tests, not of the 455.
- `trial-terms.log` and `trial-margins.log` do not print the commit they ran at. README.md states it for the first.
- stop-report-3.md line 143, "numbers to 2^120": the log shows only the count 423600. The range is in `back.py`, which is not recorded.
- 229294 is not in the trial logs. It is the line count of `inputs.txt`, also not recorded.
- README.md lines 10 to 11 call the second run "of the final code". If Error 1 is fixed, that ceases to be so.

## 4. The routines at the edges

Both targets gave the same bits for all 295330 inputs, for the whole count below 2^-27 (one hash), and for every whole-number call. **The claim of ruling A 1, the same bits on both targets, stands.**

| Routine | Inputs | Not the nearest double |
|---|---|---|
| sin | 29644 | 0 |
| cos | 32246 | 1 |
| tan | 29768 | 1 |
| asin | 18126 | 1 |
| acos | 18957 | 1 |
| atan | 22710 | 6 |
| atan2 | 22129 | 21 |
| sinh | 20363 | 2 |
| cosh | 23000 | 1 |
| tanh | 22496 | 2 |
| asinh | 18991 | 1057 |
| acosh | 18584 | 0 |
| atanh | 18316 | 1009 |

Each miss is one unit in the last place. They are of two kinds.

**Ordinary inputs: 2, both `atanh`, both Error 1.** The code of f277c20 has neither. No other ordinary or edge input missed. Those cover:

- subnormals, powers of 2, and 0.3, 2^-27, 1e8, 1000, 2^500, 2^-400 and 2^-60 with their neighbours
- multiples of pi/2 and the half way points between them, and the last doubles below 2^27
- near 1 for `asin`, `acos`, `atanh` and `acosh`
- the overflow edge of `sinh` and `cosh`, the largest doubles, and the quadrants and axes of `atan2`

**Inputs built to fail: 2100, the same number at f277c20.** I chose x so that the result lies very near the middle of two doubles.

- `asinh` and `atanh`, 1057 of 6071 and 1007 of 6345: for x from 2^-27 to about 2^-10 their logarithm loses digits in proportion to x, so they miss at 2^-35 of a last bit from the middle. Example: `asinh(0x3eda805b5fb5b984)` gives `...f7a3`, nearest `...f7a2`.
- The other nine that miss do so only within some 2^-53 of a last bit. Examples, as bits:
  - `cos(3e937b1311fb4936)` gives `3feffffffffffe84`, nearest `...fe85`
  - `cosh(3e5bb67ae8584caa)` gives `3ff0000000000002`, nearest `...0001`
  - `sinh(3e6bcee70ebe7ec9)` gives `...7ecc`, nearest `...7ecd`
  - `atan(42e7832b157bce0f)` gives `3ff921fb54442d02`, nearest `...2d03`

These do not contradict what ruling A 1 allows. They do show that "not the nearest double for every input" holds of eleven of the thirteen, not of `ATAN2` alone.

**`FACT`, `COMBIN`, `PERMUT`, `GCD`, `LCM`:**

- 219167 calls, 0 wrong. They include:
  - every `COMBIN` of 1015 to 1074
  - 17597 counts past the half, and 26674 calls of numbers whose middle passes the doubles
  - the largest number of each count and one past it, and exact middles of two doubles
  - numbers to about 2^1013

  The rewritten `choices` is right in all of them.
- 3276 calls built to fail: 844 wrong by one unit, all with numbers past 2^100. There n^k (or n^k / k!) is an exact middle and the true value a hair below it, too small for a pair. Example: `PERMUT` of 3.3790175148195958e44 and 3 gives 3.8580808875876697e133, where the nearest is 3.858080887587669e133. The same numbers below 2^80 gave 0 wrong.
- `whole.rs` says of a result from 2^53 up that it "is not proven for every number", so the text is right. It can now say that some are known to miss. Whether these count as wrong values under ruling G 4 is planning's to decide.

## Conclusion

- **Must be fixed (code):** `atanh` below 2^-27. The branch that c058210 removed gave the right result for all 8340000 inputs I tried. It needs a reference value from 2^-54 to 2^-53 and a row of the driver, as ruling D 3 asks of a branch that changes a result.
- **Should be corrected (text):** items 2 to 8, first the head of `precise.rs`.
- **Holds:** the same bits on both targets, the sizes, the gate, the corpus and older-case comparisons, and the rewritten `choices` for every number not built against it.

My scripts and short outputs are in `<phase>/check/work2/own`. The copies, build trees and large input files are deleted, and the repository's tree is clean.
