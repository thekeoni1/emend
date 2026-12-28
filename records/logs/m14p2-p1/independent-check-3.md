# Third independent check: Milestone 14 part 2 P1 (specs/0075)

**Result: I found no wrong value of the code in the sense of rulings G 4 and H 4.** `ATANH` is right again. No ordinary input missed except one class of `ATAN2` whose true value is a hair from an exact middle of two doubles. f277c20 misses the same inputs, and the first check already saw this class. The host and i686 gave the same bits for every input. What I found wrong is text: four items, below.

## What I read and ran

**Read in full:**
- the spec with rulings A to I, and the word (its sha256 is the one given)
- the 13 diffs since 0f32ae5, each equal to `git show`; of these, the six code diffs before 8d3fd18, and 8d3fd18 itself, line by line
- `precise.rs`, `angles.rs` and `whole.rs`
- README.md, sizes-2.md, stop reports 3, 4, 6 and 7, and the second check

**Read in part:**
- run-3.log: check lines, cited lines and summary, not every compile line
- the driver: its difference from run 2's, with the lane `dense` in full
- stop report 5, the first check, and the trial logs

**Ran, in `<phase>/check/work3`:**
- `precise.rs` of HEAD and of f277c20 on 238210441 inputs of my own, against the system's MPFR (libmpfr.so.6.2.2), which rounds correctly, subnormals included.
- A sample of 11820 of those values against my own Python `decimal` series at 120 digits: 0 differ. For quotients of `ATAN2` below 1e-60 that script uses the fact that the angle is just under the quotient.
- The same inputs on i686-unknown-linux-musl, compared by a hash of inputs and results.
- Dense counts where the property gives the answer (part 4).
- Ten formulas through the evaluator, on both targets.

I did not run the driver or use the phase's reference or its maker. One early search for a library by file name started at `/`, so it walked the names in the private directory too. It opened no file there and printed only library paths.

## 1. Do the diffs do what the spec and its rulings say, and nothing else?

**YES.**

- 8d3fd18 does ruling H items 1, 2 and 4:
  - the branch is back in `atanh`
  - there are two reference values, one of each sign, and the count goes from 513 to 515
  - the test covers the eight odd routines in 1047 powers of 2
  - the comments are changed in both modules

  It changes nothing else.
- eeb86ee and d10eec8 change the spec alone. run-3.log 895 shows that nothing but the spec differs between 8d3fd18 and HEAD.
- The earlier code commits do what rulings D to G say. The one harm, `atanh` in c058210, is undone.
- The other things taken out under the withdrawn rule changed none of my results. HEAD and f277c20 missed the same number of inputs in every set.

The new comment follows ruling H 4's wording, but that wording loses a fact: see error 1.

## 2. Do the logs contain every line required?

**YES.** In run-3.log:

| Required | Lines |
|---|---|
| nothing pushed, the chain of 23 commits | 823 to 895 |
| gate: eight PASS, then step 9 | 945 to 955, 964, 965 |
| emend-calc depends on emend alone | 957 to 959 |
| tests on both targets: 456, 150, 31 | 1450 to 2361 |
| budget 420120 | 2451, 2452 |
| 91 rows, one on both targets, the counts four ways | 2455 to 3734 |
| the loop's stop | 2608, 2614 |
| `ATANH`'s branch: the new test, the table | 2806, 3466 |
| manifest before and after | 3739, 4239 |
| whole-workbook output against the base | 4233, 4236 |
| four older case files | 4286 to 4304 |
| sizes, 128-bit search | 4350 to 4383 |
| wider comparison and its control | 4391, 4394 |
| reference tables and checksums made again | 4398 to 4419 |
| the lane of ruling H 3 and its control | 4422 to 4596 |
| summary: 371, 0, 0, exit 0 | 4603 |

Remarks:
- The LibreOffice reference run is P3's by the spec, so its absence is right.
- The lane prints only the first 20 of the control's 28919 differences. For the code itself it would print all, and there are none.
- The gate's step 9 is one line, "PASS privacy", with no count of what it read.

## 3. Does every number and quoted string appear in a primary?

**PARTLY.** These I checked, and they are right:
- every sha256 in README's file tables, and every file of the folder is listed
- the six sha256 values and counts of the row logs
- the cited lines of run-3.log
- the counts of the dry runs
- the figures and differences of sizes-2.md
- the hashes and figures I checked in stop reports 6 and 7; the sixth dry run's driver, rebuilt from its log, has the sha256 given

Errors, all of the text:

1. **`precise.rs`, head, and README "The same bits": the misses are not only of inputs "built" to fail.**
   - Where `ATAN2`'s quotient is subnormal it can be an exact middle of two doubles. The angle is a hair below it, and the code rounds the middle to even.
   - Of `ATAN2(2,y)` for the 100000 smallest positive y, 25000 are one unit off, on both targets. `ATAN2(2,1.5E-323)` gives 1E-323, where the nearest is 4.94E-324.
   - It also happens with ordinary y and a large power of 2 as x, as (y, x) = (0.24999999999999475, 1.1235582092889474e307).
   - The comment at a7ccac9 named this class: "one that is such a middle among the subnormal doubles". 8d3fd18 took that out. README names it nowhere.
   - The comment in `angle`, "A quotient below 2^-60 is that angle as it is", is not so for these.
2. **The same two places: "In any of the thirteen".** No check has shown a miss of `sin` or `acosh`. The second check's 2100 are of eleven routines, as README's own sentence adds up ("the rest of nine others"). Mine are of `asin`, `atan`, `sinh`, `cosh`, `tanh`, `asinh`, `atanh` and `atan2`. For `sin` and `acosh` the sentence is a likely inference, not a finding, and should say so.
3. **README, "607840909 inputs, 200000 in each power of 2 of the argument from 2^-120 to 2^70 and 10000 in each other one".** That accounts for 562300000. The other 45540909 are the draws near 1 for `asin`, `acos`, `atanh` and `acosh`, and those beside the multiples of pi/2 for `sin`, `cos` and `tan`. stop-report-7.md names them; README does not.
4. **stop-report-7.md, "50000 numbers beside the multiples of pi/2, for each power of 2 of the multiple".** Over 27 powers that would be 1350000 a routine. The counts in the logs leave 1313668, 1313459 and 1313782 for `sin`, `cos` and `tan`. The lane drops those past 2^27, which falls on the last power. README's list of slips does not name it.

Remarks:
- README names every slip that the second check listed for stop reports 3 to 5.
- `trial-vary.log`, `trial-add.log`, `trial-closing.log` and `trial-half.log` print no commit, and README gives none for them.
- "about one in 100000" is worded fairly. By my arithmetic, a fault at that rate would escape 200000 draws about one time in seven.
- The line "CHECK3" is still to be filled.

## 4. The thirteen routines

**The ranges the lane tried thinly.** Each count is 150000 random numbers of either sign in each power of 2, on the host. I repeated them with 20000 on i686, with the same bits as the host at that count.

| Property | Numbers | Off |
|---|---|---|
| the eight odd routines give x back, below 2^-27 | 157050000 each | 0 |
| `cos` and `cosh` give 1, below 2^-27 | 157050000 each | 0 |
| `atan` is pi/2, from 2^54 | 145500000 | 0 |
| `tanh` is 1, from 32 | 152850000 | 0 |
| `sinh` is infinite, from 1024 | 152100000 | 0 |
| `acos` is pi/2, below 2^-55 (20000 a power) | 20380000 | 0 |

As a control, the same count at a7ccac9 (20000 a power) finds 2953 misses, all of `atanh`.

Against MPFR, in the same ranges:
- `asinh`, `acosh`, `atan` and `tanh` from 2^70 up, 12000 a power: 0 of 11448000 each.
- `atan2` over **every pair** of a power of 2 for y and one for x, 3 draws each: 0 of 13204812. The lane went by the quotient's power alone.
- `atan2` with a quotient near or in the subnormal numbers, random: 0 of 1320000.

**All inputs against MPFR.** "Ordinary" holds:
- random numbers in each power of 2 from 2^-60 to 2^70, and near 1
- numbers of few bits, and decimals of up to 4 digits
- 6000 doubles to each side of some 70 edges, those you name among them
- the doubles beside every multiple of pi/4 up to 60000, and beside 200000 random ones
- for `acosh`, each of the first 19999999 doubles above 1

| Routine | Ordinary | Not nearest | Built near a middle | Not nearest |
|---|---|---|---|---|
| sin | 9811284 | 0 | 9360000 | 0 |
| cos | 11011276 | 0 | 360000 | 0 |
| tan | 9811328 | 0 | 9360000 | 0 |
| asin | 7049947 | 0 | 9360000 | 5 |
| acos | 7050061 | 0 | 360000 | 0 |
| atan | 18281471 | 0 | 9360000 | 9 |
| sinh | 6833423 | 0 | 9360000 | 3 |
| cosh | 8033536 | 0 | 360000 | 2 |
| tanh | 18281535 | 0 | 9360000 | 1 |
| asinh | 18281517 | 0 | 360000 | 1818 |
| acosh | 36176264 | 0 | none | - |
| atanh | 7049979 | 0 | 360000 | 2830 |
| atan2 | 22338832 | 144 | 239988 | 22852 |

The built sets hold some numbers more than once. f277c20 misses the same count in every set, and gave the same wrong double in every miss I printed.

- **The 144 of `atan2`** are the class of error 1: x a power of 2, the result subnormal, the quotient an exact middle. Example, as bits: y `1f5ffffff3098927`, x `5f40000000000000` gives `000ffffff984c494`, nearest `...c493`. f277c20 gives `...c494` too. The 22852 are the same class, with y among the least doubles and x one of 2, 4, 6, 8, 10 and 1024.
- **The other misses** all lie within 2^-32 of a last bit from a middle. `asinh` and `atanh` miss from 2^-54 up to 2^-32.5; the rest only within 2^-53. Examples, as bits; f277c20 gives the same:
  - `tanh(3e5250bfe1b082f5)` gives `...82f4`, nearest `...82f5`
  - `atan(3e60a402fcc79299)` gives `...9298`, nearest `...9297`
  - `asin(3e57137449123ef6)` gives `...3ef6`, nearest `...3ef7`
- **Both targets:** the same bits for all 238210441 inputs and all the property counts. A first comparison of the built sets differed, because my generator used the standard library's cube root and logarithm. With a generator of the four operations alone it agrees.

What this does not show: I did not search for the hardest inputs of `sin`, `acosh` or the large arguments, and random draws cannot find them.

## Conclusion

- **Code:** nothing to fix. Ruling A 1's claim, the same bits on both targets, holds for all I tried.
- **Text, before the record:** errors 2 and 3 in README, and error 4 in its list of slips. Error 1 needs a sentence in README.
- **For planning:** whether the head of `precise.rs` names the subnormal middles of `ATAN2` again, and says "eleven" or "likely any" for "any of the thirteen". Both are comments, and changing them now would move HEAD past the logged run.

My scripts and short outputs are in `<phase>/check/work3/own`. The copies and build trees are deleted, and the repository's tree is clean at eeb86ee.
