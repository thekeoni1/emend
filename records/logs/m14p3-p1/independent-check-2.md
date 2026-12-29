# Second independent check of M14 part 3 P1 (specs/0076), code at d93e9da

Summary. The new branch of `power` is right for every power of 2 I tried, and `2^-1075` is 0. But the logarithm's way gives the odd double on
exact middles among ordinary numbers too: `POWER(2424249,2.5)` is 9150462864199557 exactly and gives ...558, where 0.4.0 gave the even ...556 on both
targets. The claim's exception covers it, but the module's document says such middles lie "below 2^-1022", which is false. Two more corrected
sentences are false: the 1.4 last bits of `less_one` (I find 1.50) and the "108 2^-106" of `Discounts` (I find 1350 at a huge rate).

"src" is check2/src/crates/emend-calc/src. My programs are in check2/scratch, on copies of precise.rs built for the host and i686 musl; exact values from
Python's decimal and fractions. I also ran the crate's tests in copies, on the host, against the published emend 0.4.0 (531 pass unchanged).

## 1. Does the diff do what P1 and rulings A to E say, and nothing else? YES for the code; NO for three sentences of ruling E 2 and E 3

Ruling E, by item:
- E 1: done. precise.rs 449 to 455, the only code change in d93e9da. I tried all 112576 pairs of a base 2^k (k -1074 to 1023) and a double y with
  k y a whole number from -1100 to 1100: 0 wrong, the same bits on both targets.
- E 2: the texts are changed, with no other code. G1 to G6, `product`'s lower limit, `less_one` and the two comments (financial.rs 522, financial/tests.rs 312) are
  all touched. Two of the new texts are false: errors D2 and D3.
- E 3: the example is in the document, the test holds 121 (precise/tests.rs, `exact_powers_and_logarithms_are_exact`), 0.4.0's values are in the log (3450, 3458).
  The sentence around it is false: error D1.
- E 4: the second run is there, by the same driver with rows 57 and 58 and the lane's new part. See question 2 for its rows.
- E 5: done; what is still loose is under question 3.
Rulings A to D: I read the source at d93e9da against them and found nothing undone and nothing added.

Error D1. The class of ruling E 3 is wider than the ruling and the document say.
- precise.rs 63 to 65: "Another power can lie there too, below 2^-1022". It can among normal doubles: a square to 1.5, 2.5 or 3.5, a fourth power to 1.25,
  whenever the exact result is an odd whole number of 54 bits.
- Tried: 27164 such powers (every odd s with s^3, s^5 or s^7 of 54 bits, as s^2 to 1.5, 2.5, 3.5). 12986 give the odd double. The bits are the same on both targets.
- Against 0.4.0's way (the platform's `powf`): 13465 of them move on the host. 5454 were the even one on both targets and are the odd one now;
  6976 were the odd one on the host and are the even one now.
- `POWER(2424249,2.5)`: exact 9150462864199557; now 9150462864199558; before 9150462864199556 on both. (2424249 is 1557^2.) `POWER(44085301225,1.5)` is another
  that gives the odd one now.
- It is one last bit, inside the claim's exception, so the claim is not broken. design-note.md 72 and 73 says it rightly: "For other powers, such as x^1.5, a middle can give
  either." But planning ruled in E 3 on a class of "two subnormal doubles", and "gets no branch" was decided for that. This needs planning's word.

Error D2. `Growth::less_one`, precise.rs 67, 68, 495, 496: "below about 3.2E-307 can be 1.4 last bits off".
- 1.4 is too small: rate 5.192339239160683E-309, periods 1.365904407154401 is 1.505 off. Rate 1.29363251292443E-309, periods 2.161290515595515 is 1.501 off.
- 3.2E-307 is not where the claim starts to hold. Of 200000 results from 2^-1017 to 2^-1000, 262 are not the nearest double and lie farther than 2^-36 from a middle:
  up to 0.54 last bits off, and as high as 2.7E-304 (rate 1.09481004067209E-304, periods 2.5105436687216836). I found none from 2^-1005 up in 30000. No money amount shows it.

Error D3. `Discounts`, precise.rs 541 to 544: "The i-th loses at most i times 108 2^-106 of itself".
- False for a large rate. The first discount alone loses 125 2^-106 at a rate of 1.27E31 and 1350 2^-106 at 1.77E246. The logarithm's error is of its own size, and
  that size, up to 623 there, is left out of the 108.
- "less than 2^-79 over 2^20" still holds: such a run leaves the pairs after few periods. No wrong discount came of it.

My other inputs for `power`, each against 130 digits, on both targets: 0 results off outside a middle.
- Powers of 2: to random exponents (6000), to t/k rounded (6000), to eighths (7200).
- One to three doubles from a power of 2, with results at both ends (6000); bases next to 1 with exponents to about 7E18 (6000).
- Subnormal bases (8000), exponents from 2^-1074 (6000), whole exponents 35 to 2000 (6000), whole ones to 34 with results at the low end (6000).
- Exponents from 2^900 to 2^1023 (2500): infinite or 0, as they should be.

Remark R1. `whole.0.abs() < 1100.0` (453) changes nothing: without it the 531 tests pass and 200000 powers of 2 give the same bits. No test can show it. The report does not say so.

## 2. Do the logs contain every line required, and do run-2.sh and the printed script agree? YES, with one gap in the rows

- run-2.sh and run-2.log 5 to 466 are the same 462 lines but for `<drive>`, in two of them. The sha256 on line 3 is run-2.sh's.
- I counted 309 "as-expected"; none other; 0 FINDING; exit 0 (3523). run-1.log has 298, dry-1.log 249. All ten lanes ran to their end.
- 60 control lines, rows 1 to 58, rows 40 and 42 on both targets.
- Tests 531, 151, 31 on each target; budget 2323; search 2237; size 3224; held answers 3479 to 3516; the middles 3444 to 3477.

Gap R2. The spec asks a row for "each new check". The branch has four conditions. Row 57 takes away the whole branch and row 58 `whole.1 == 0.0`. `m.0 == 1.0`, `fract()` and
`< 1100.0` have no row. I tried them: without the first, five tests fail; without `fract()` one fails, `p1_each_of_the_moved_functions_is_computed_and_written`; without the
third none (R1).

## 3. Does every number and quoted string appear in a primary? NO, one sentence does not hold; six are loose

I read every cited line of run-2.log: each holds the number given for it; what is wrong is the wording below. Every sha256 in the tables is right.

Error (README.md 67 to 69). The limit is put as "with the payment the future value with its sign turned and the type 0", and then counts "all 47 in 0.4.0, the 33 of -1
among them". The README's own example of a rate of -1, `RATE(0.01,100,-1000,100,0,...)`, has payment 100 and future value 100, of one sign. So those calls are not all in that
region. The counts themselves are right (3404, 3423). The 138 also holds the 5 of -1, which is not said.

Loosely worded:
- README 31, 32: "432000 of 432000 are" stands under `EXP`, `LN`, `LOG10`, `LOG`, `POWER` and `^`. Those are 25 of the 36 kinds, 300000 inputs. The other 132000 are (1 + rate)^n,
  the same less 1, and ln(1 + rate) (3317 to 3327).
- README 35: "below about 3.2E-307" and "1.4" are what the first check wrote, and are not right (D2).
- README 42 to 48: the section names subnormal middles alone, as the document does (D1). `POWER(25*2^-430,2.5)` "is another, and moves" reads as if few do.
- README, table: README.head is in record/ and not in the table. It seems to be a leftover.
- callers.md 27: `product`'s lower limit is put to `Growth::less_one` alone; other callers go below it (G2 below).
- callers.md 22: "the cut past 1000" does not keep `Growth::less_one` to 1000 (G1 below).

The corrected documents of precise.rs:

| Line | Sentence | True? |
|---|---|---|
| 62, 63 | a power of a power of 2 that is one itself goes to the even double | yes |
| 63 to 65 | another power can lie there too, below 2^-1022 | no, D1; the example itself is right |
| 67, 68, 495, 496 | `less_one` | no, D2 |
| 101 to 107 | `product` | in the main; two loose points below |
| 252 to 255 | `BELOW`, to 2^50 numbers | yes: 2^150 times 2^-1070 is below 2^-900 |
| 309 | `exponential`, at most 1000 | yes of what it takes; see G1 |
| 541 to 544 | `Discounts` | no, D3 |

- `product` names no upper limit for the product itself: two numbers below 2^996.9 can pass the doubles.
- "so for `COMBIN` and `PERMUT` of such an n ... the result is `#NUM!`" holds from k 2. `COMBIN(1E300,1)` is 1E300 (whole.rs, `choices`).

## 4. Does any routine of precise.rs get a number outside what it states? YES, five gaps, none with a wrong result

| | Routine and what it states | Who goes outside | Result |
|---|---|---|---|
| G1 | `exponential`, "at most 1000 in size" | `Growth::less_one`: `exponent` cuts by the product in doubles, and the pair can be one double above 1000 (rate 0.6868959249399134, periods 1912.4477251874398) | infinite, right |
| G2 | `product`, "0 or from 2^-969" | `power` itself, e times y for a tiny y (`POWER(3,1E-300)`), and the logarithm times it; `EXP`, `SIN`, `ASIN`, `SINH`, `TANH` of a tiny number, by its square or its series; `Growth::at` of a tiny rate | right: what is lost is far below the result. For `less_one` it is D2 |
| G3 | `product`, "below 2^996.9" | `power` with a huge exponent; `COMBIN`, `PERMUT`; `line_at`. All now named in the document | as it says |
| G4 | `parts`, "a finite number above 0" (315) | `NPER`'s infinite quotient, through `ln` and `logarithm`, which name the case; `parts` does not | no number, #NUM! |
| G5 | by a rounding alone: `less_one`, "at most half of ln 2"; `small_angle`, "from -1 to 1" | `logarithm` and `exponential`; `angle` | harmless, as the first check found; read, not tried again |

`Discounts` and `List` now state that nothing limits the count, so a long list is no longer outside. I found no other: the guards named in callers.md are in the code as it says
(financial.rs `growth_less_one`, `nper`, `payment`, `npv`, `discounted`, `equation`; math.rs `log`; angles.rs; statistics.rs; numeric.rs).

## 5. The first check's answer, one by one

| Item | Now |
|---|---|
| E1, `2^-1075` | fixed. Its words "no other wrong result" do not hold in one sense: it did not try the middles of D1 |
| R1, `less_one` and `product` | put into the documents; its figures 3.2E-307 and 1.4 are too low (D2) |
| R2, "ruling C 2" for D 2 | fixed in both places |
| R3, the run does not show that the cap changes no call | still so; README now says it and names finding-size.md, as ruling E 5 asks |
| E2, the claim for `(-8)^(1/3)` | fixed in README |
| The 38 | fixed: 33 and 5, with lines |
| 516 and 527 | fixed: dry-1-trees.txt |
| Loose: 2330 for 2306; 3101 for 3100 | fixed: 2352 to 3048, and 3109, are right |
| Loose: -1 for `IRR` at d6db3fe | fixed: finding-rate.md is named |
| Loose: irr-5 not named as the case lost | fixed: 3489 and 3498, with ruling A 5 |
| callers.md: "below 1000" | fixed to "at most 1000"; a hair is left (G1) |
| callers.md: rows of `logarithm` | fixed |
| callers.md: its title leaves out the older routines | still so; it now sends the reader to the first check. Its two rows for `product` are not all of that routine's callers |
| G1 `exponential` | the document fixed; a new small gap by rounding |
| G2, G3 `product` | now in the document; harmless as before |
| G4 `logarithm`, `ln` | as before, in the document; `parts` is not |
| G5 `List` | the document fixed, and true |
| G6 `Discounts` | the document changed; its new bound is false for large rates (D3) |
| By a rounding alone: `less_one`, `small_angle` | still so, harmless, in no document |

Not checked: Excel's own answers, the private corpus, and the drivers, which I did not run.
