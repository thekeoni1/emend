# Third independent check of M14 part 3 P1 (specs/0076), code at f2dc6c8

Summary. `power` is right on every exact middle I tried, but the running discounts of `NPV` and `IRR` still have the fault of `2^-1075`: (1 + rate)^-n on the middle of 0
and the least double gives the least double. `NPV(8796093022207, 24 zeros, 1E308)` is 4.94E-16; 0.4.0's formula gives 0 on both targets, and `POWER` gives 0 there now. No bound
is claimed for `NPV`, but the module's sentence "so does every other power there" is false for it, and the move is in no list. I found no other error of code, log or number.

"src" is check3/src/crates/emend-calc/src. My programs are in check3/scratch, on a copy of precise.rs built for the host and i686 musl; exact values from Python's
fractions, or decimal at 150 digits. I ran the crate's tests in a copy, on the host, against the published emend 0.4.0: all 532 pass.

## 1. Does the diff do what P1 and rulings A to G say, and nothing else? YES for the rulings' letter; one wrong result of a ruled class is left, in `Growth`

Error T1. `Growth::at`, and so `Discounts::next` (precise.rs 508, 585 to 595), works each power by the logarithm.
- With 1 + rate = 2^k and k n = 1075 the exact value is 2^-1075, whose even neighbour is 0. All four such pairs of a rate and a count give 5E-324, on both targets: rate 1, n 1075;
  rate 31, n 215; rate 2^25 - 1, n 43; rate 2^43 - 1, n 25.
- Through the evaluator, on the host: the `NPV` above is 4.9406564584124655E-16, and `POWER(8796093022208,-25)*1E308` is 0. 0.4.0's `exp(-n * ln_1p(rate))` is 0 for all four, on both targets.
- It is the first check's E1 in the other routine. Ruling E 1 names `2^-1075` "and its like", and the fix went into `power` alone.
- precise.rs 62 to 64 is false for it: "goes to the even double, and so does every other power there". The same text's "the powers" take in [`Growth`] (43, 66).
- Weight: only a value near 1E308 shows it, and the exact term, 2.47E-16, is as far from 0 as from what is given. Planning may accept it, but then the sentence must leave `Growth` out.
- `Growth::at` upward and `Growth::less_one` give the odd double on other middles too: 161 of 334 and 245 of 460 I tried (3^34, by a rate of 2). `at` is called upward by nobody.
  For `less_one` it is inside the stated exception.

Ruling F, by item:
- F 1, F 2: done. precise.rs 410 to 417 and 468 to 475. `POWER(2424249,2.5)` is the even one, and 1557^5 is 9150462864199557.
- F 2's reasoning: true of `power`, not of `Growth` (T1). I worked it again and tried it:
  - x^(p/2^q), p odd, can be a whole number over a power of 2 only where x is a 2^q-th power, so each root is exact, has at most 27 bits and is a double.
  - Whole powers up to 34: a middle has at most 54 bits, so every partial product is exact as a pair. 167 middles near 2^53, 0 wrong.
  - Whole powers past 34: 3^35 has 56 bits, a middle at most 54 and fewer below 2^-1022. Negative ones are no such number but for powers of 2. 0 middles in 8000 tried.
- F 3: the limit is gone, and the reason holds (question 3). Exponents of 2^31, 2^32 and up to the largest double: right, with the overflow checks on.
- F 4: done. F 5, F 6: the record's and part 4's.

Ruling G: G 1, the failed run is kept as such. G 2, the test is the four lines and no code changes. G 3, the fourth run is there.
I found nothing in either commit beyond the rulings.

My inputs for `power`, some 142000, 431 of them on a middle, the same bits on both targets: 0 wrong on a middle, 0 wrong anywhere farther than 2^-36 of a last bit from one.
- Squares, fourth, 8th and 16th powers times powers of 2; squares times odd powers of 2; subnormal bases; subnormal middles (134); the upper end; whole powers to 700.
- Powers of 2 to exponents of up to 53 bits; squares to exponents down to 2^-1073; random pairs.
- A base of 0 with either sign, and bases below 0, to 18 exponents: as documented. (-0)^3 is 0 and (-0)^-3 infinite, where the C library keeps the sign: ruled so by G 2's test.
- Depth: a root halves the power of 2 or the bits, so at most 10 roots are taken (2^-1024 to a tiny exponent), 5 for a number that is no power of 2 (3^32). Nothing can run away.

Remark T2. Doubles next to a square land very near middles without being built for it. 28 of 19172 miss, each within 5E-16 of a last bit of the middle, so inside the claim.
`POWER(0.9999999999999998,0.25)` gives 1; the nearest is 0.9999999999999999. The host's `powf` misses 68 of 11172 where the crate misses 18.

## 2. Do the logs contain every line required, and do run-4.sh and the printed script agree? YES, with one condition without a row

- The script printed in run-4.log is run-4.sh but for `<drive>`, in two lines. The sha256 on line 3 is run-4.sh's. The spec's sha256 is the one the driver holds for 0aa92dd.
- 335 as expected, 0 not, 0 FINDING, exit 0 (3604). All ten lanes ran to their end. run-3.log has 327, 1, 0 and exit 1; run-2.log 309, run-1.log 298, dry-1.log 249.
- 64 control lines for 62 rules, rows 40 and 42 on both targets; row 13 fails its test again (2429).
- Tests 532, 151, 31 on each target; search 2266 and 2284; budget 2352; corpus 3129, 3172, 3174; size 3294, 3297; held answers 3560 to 3596; middles 3518 to 3558.

Remark T3. The new branch's condition `y.fract() != 0.0` (471) has no row. Without it all tests pass: a whole power past 34 then goes by the root and gives the same. So it saves
work and changes no result I could find. `square.0 == m` (416) and `m.0 == 1.0` (465) have no row either, but tests do fail without them (1 and 6).

## 3. Does every number and quoted string appear in a primary? YES for the numbers; five places are loose

I read every cited line of run-4.log, run-3.log 2418 and precise.rs 358 to 363 and 466: each holds what is said of it, but for the first point below. Every sha256 in the tables is
right, and every file in the record but README.md is in them. rows-56, rows-58 and rows.tsv hold 56, 58 and 62 rules.

README's reasoning for ruling F 3 (61 to 64) holds: `as` stops at the ends, m is 1, `e` is the number itself, and past -1080 and 1023 `rounded` gives 0 and infinite, as the limit's other way did.

Loosely worded:
- README 68: "as Excel gives it (3222)". Line 3222 has the two values and not Excel's; that is 3577.
- README 44: 1.51 is put to `independent-check-2.md`, D2. That has 1.505; 1.51 is in `finding-middles.md`. (The most I saw is 1.47.)
- README 51 to 60: names no power of (1 + rate) on a middle (T1). README 40, "A power exactly on the middle goes to the even double", is true of the functions named there.
- callers.md 28: the list leaves out `COS`, `TAN`, `ACOS`, `COSH` and `FISHERINV` of a tiny number, which go below 2^-969 the same way.
- callers.md 22: "the result is infinite" is the upper side alone; a hair below -1000 it is -1, also right. `parts` and `rounded`, new in P1, have no row.

The changed documents of precise.rs:

| Line | Sentence | True? |
|---|---|---|
| 41 to 43 | the power: the logarithm's way but for whole exponents up to 34 and 1/2 | loose: powers of 2 and squares are ways of their own now |
| 62 to 64 | every other power on a middle goes to the even double | no, for `Growth::at` (T1) |
| 66 to 68, 515, 516 | `less_one` below 2^-969 | yes: 0 of 30000 miss from 2^-1000 up, 3386 of 15000 miss from 2^-1040 to 2^-1010 |
| 81 | 3^34 has 54 bits and no larger power so few | yes |
| 101 to 108 | `product` | yes; `List`'s products of small distances go below 2^-969 too, which `BELOW` states and this does not |
| 311, 312, 318, 319 | `exponential`, `parts` | yes |
| 410, 419 | `exact_root`, `power` | yes |
| 461 | 2^-1075 goes to 0 | yes, in `power` |
| 468 to 470 | "is then twice the power of the root" | loose: it is the root to twice the power |
| 561 to 564 | `Discounts`, 120 and 108 | yes for the running ones. One worked by itself has a product more, 128 by the design note's own table; none of 4400 I tried is off |

## 4. Does any routine of precise.rs get a number outside what it states? YES, five gaps, none with a wrong result

| | Routine and what it states | Who goes outside | Result |
|---|---|---|---|
| H1 | `less_one`, "at most half of ln 2"; `small_angle`, "from -1 to 1" | `logarithm`, `exponential`; `angle`: by a rounding alone | harmless; as both checks found, read and not tried |
| H2 | `product`, "0 or from 2^-969" | `List` with small distances; the tiny arguments and `less_one`, which the document names | right; for `less_one` as its document says |
| H3 | `product`, "below 2^996.9" | `power`'s exponent, `COMBIN`, `PERMUT`, `line_at`: all named in the document | as it says |
| H4 | `Pair::scale`, "exact" (167) | `less_one` takes a sixteenth of a subnormal number: `EXP(5E-324)`, `COSH` of it; `Discounts::new` for a rate past about 2^969 | right: the result is 1; such a first discount is not used for the running product |
| H5 | `power_of_two`, "k from -1022 to 1023" (260) | `raised` at -2045, the end it states itself, asks for 2^-1023 and gets 0. `slope` can give it that: `y` subnormal and `x` near 1E308 | 0, right; older than P1; read, not run |

`ln` and `logarithm` name `NPER`'s infinite quotient, and `parts` now does too. The callers' guards are in the code as callers.md says: `growth_less_one`, `payment`, `nper`, `npv`,
`discounted`, `equation` (financial.rs), `log` (math.rs), `arithmetic` (eval.rs).

## 5. The two earlier checks, one by one

The second:

| Item | Now |
|---|---|
| D1, middles among ordinary numbers | fixed in `power`; its new sentence is false for `Growth` (T1) |
| D2, `less_one`'s figures | fixed: 2^-969 and 1.51 |
| D3, `Discounts`' bound | fixed |
| R1, `< 1100.0` changes nothing | gone; the README says why |
| R2, conditions without a row | `fract()` has row 59 and `< 1100.0` is gone; `m.0 == 1.0` still has none, though tests fail without it. One new one: T3 |
| README, the region of `RATE`'s limit | fixed; the 5 of -1 are named |
| Loose: 432000 under six functions | fixed: 300000 and 132000 |
| Loose: 3.2E-307 and 1.4 | fixed |
| Loose: subnormal middles alone; `POWER(25*2^-430,2.5)` | fixed; the sentence is gone |
| Loose: README.head | gone from the record |
| Loose: callers.md on `product`'s lower limit | mostly fixed; five functions are missing |
| Loose: callers.md on the cut past 1000 | fixed, for the upper side |
| `product`: no upper limit of the product; `COMBIN` from k 2 | fixed, both |
| G1, `exponential` | in the document |
| G2, `product` below | in the document, but for `List` |
| G3, `product` above | in the document |
| G4, `parts` | in the document |
| G5, by a rounding | still so, harmless, in no document (H1) |

The first, what the second said still holds:

| Item | Now |
|---|---|
| E1, `2^-1075` | fixed in `power`; still so in `Growth::at` (T1) |
| R1, `less_one` | in the documents, with the right figures |
| R3, no run shows that the cap changes no call | still so; README 90 says it and names finding-size.md |
| callers.md's title leaves out the older routines | still so, on purpose; line 3 sends the reader to the checks |
| `less_one` and `small_angle` by a rounding | still so, harmless |

Not checked: Excel's own answers, the private corpus, and the drivers, which I did not run.
