# Independent check 1 of M14 part 3 P2 (code at 808dae6)

`<check>` is the folder given. My scripts and inputs are in `<check>/scratch`; the copies of the tree, the answers and all build directories are deleted.

## In short

- `paid` holds its claim over 77240 loans of my own, with one gap at the edge of its limit: `nper` exactly 2^190 (K1-2).
- `MIRR` gives wrong values, with no error, over a long flow at a rate as plain as 0.1. No limit in the module names it (K1-1).
- The scoring step of the logged run cannot fail on a wrong value of the other nine functions. I proved it by running it (section 2).
- README's sentence that three branches of `Growth`'s callers change no result in the tests is false for one of the three; the run's own log shows it.
- No call I found reaches `Growth::new` at -1 or below, or `with_root` at 0 or below. `with_root` can be reached with infinity; the result is `#NUM!`.

## Kind 1: a value wrong outside a limit the module states

**K1-1. `MIRR` over a long flow loses digits, then the sign.** Column A holds -100, then zeros, then 110 in the last row. All of these return a number and no error:

| Call | Gives | Right |
|---|---|---|
| `MIRR(A1:A7600,0.1,0.1)` | 1.2542542201859016E-5 | 1.2542542113310629E-5 |
| `MIRR(A1:A7750,0.1,0.1)` | 1.2241950223072973E-5 | 1.2299750412806E-5 |
| `MIRR(A1:A7800,0.1,0.1)` | -2.22686491167636E-6 | 1.22208952675E-5 |
| `MIRR(A1:A7810,0.1,0.1)` | -2.0857488896E-5 | 1.22052454150E-5 |
| `MIRR(A1:A675,0.1,2)` | 1.2620032382E-4 | 1.41419761153E-4 |
| `MIRR(A1:A1075,0.1,1)` | 0 | 8.874712196820E-5 |

- Cause: `first_worth` brings the positive values to the first place. Past about 7430 places at 0.1 (644 at 2, 1022 at 1) the discount is below the normal doubles and keeps few bits; `with_root` then takes the root of that ratio.
- The module names a cancelling of terms, and a step past the doubles giving `#NUM!`. This is neither: a step falls under the doubles and a wrong number comes out.
- It shows where the only positive values are late. The test `mirr_over_a_long_flow_stays_in_the_doubles` has 11 in every row, so the early places carry the sum and hide it.
- The same cause with few rows: -1E-200, 0, 1E-200 under `MIRR(A1:A3,0.1,1E75)` gives -1; right is 0.

**K1-2. `CUMIPMT` at `nper` = 2^190 exactly.** The module, README and stop report say "up to 2^190"; the code scales small rates only where `periods < 2^190`.

- `CUMIPMT(2E-292,N,1E308,N,N,0)` with N = 1.5692754338466702E57 gives 0; right is -1.274473528905962E-41. At the double below N it is right.
- 75 results of my draw are wrong there, all of `CUMIPMT` and all with a rate below 2^-600, from one last bit to the whole value.
- No test holds the number 190: the row "for few periods alone" is held by a call at 1E200 periods.
- The input is not a real loan. Either the words or the `<` should change.

**K1-3. Steps that fall under the doubles, unnamed in the module.** All need extreme arguments:

| Call | Gives | Right |
|---|---|---|
| `EFFECT(1E-17,1E307)` | 0 | 1E-17 |
| `EFFECT(1E-10,1E308)` | 9.999987485E-11 | 1.00000000005E-10 |
| `NOMINAL(1E-20,1E300)` | 9.99988867E-21 | 1E-20 |
| `NOMINAL(1E-30,1E300)` | 0 | 1E-30 |
| `EFFECT(1.5E-323,2)` | 2E-323 | 1.5E-323 |
| `ISPMT(1E-200,1E200,1,1E-200)` | 0 | 1E-200 |
| `DB(6.033456483012794E178,9.247483336547845E-164,61762.7128737287,5)` | 0 | 7.4435E176 |

The module says only "0 where it is a divisor". One sentence on steps below the least normal double would cover K1-1 and K1-3, but K1-1 deserves a fix or a limit of its own.

## Kind 2: statements false or loose

1. **README, "Growth's two conditions": "Taken out, each gives the same results in the tests, and only the assertion shows the change." False for `MIRR`'s ratio.**
   - I took out the assertions and each branch alone. For `DB` at a rate of 1, and for the discounts, all tests pass. For `ratio > 0.0`, `past_the_doubles_is_num` fails.
   - The log shows that second failing test itself, `run-1.log` 3506.
   - A plain value changes too: 100, -50 under `MIRR(A1:A2,-2,0.1)` is -3.2 with the branch and `#NUM!` without.
   - The message of 808dae6 says the same and is wrong in the same place. The branch is right and must stay.
2. **README: "Of 65678 calls ... no rule fails".** True of the errors only. The values of nine functions are not judged (section 2).
3. **README: the nine "lose last digits where terms cancel".** Too mild. The run's own table has `MIRR | ends` 1.9e+307 last bits off (4554) and `SYD(300,75,1E299,2)` giving 0 (4579). See K1-1 too.
4. **README and stop report: the sign of the middle example.** `CUMIPMT(1,360,152469.4,1,12,0)` gives -1829632.8 where the nearest is -1829632.7999999998. Both papers leave out the minus.
5. **README: "Five more were drawn ... So `CUMIPMT(1,360,152469.4,...)`".** This call and its two values are in no log, script or test, only in the stop report. I confirm them by my own arithmetic. Nothing shown says it is one of the five.
6. **Stop report, "Limits, written in the modules".** The module `finance_more.rs` does not say that `EFFECT` and `NOMINAL` lose digits at the least rates, nor that small amounts lose digits in all.
7. **`precise.rs`, document of `paid`:** a first period's interest "can lie on a middle exactly, and is that one product". Other results lie on one exactly too, and then get the odd double: `CUMIPMT(0.5,3,6083888463231545,1,3,0)` is -6884400103130432.5 exactly and gives ...433. It is inside the claim's exception, but the text reads as if the first period were the only case.
8. **`finance_more.rs`, `MIRR`:** "`#NUM!` where the root is no real number". 100, -50, 0, 30 under `MIRR(A1:A4,-2,0.1)` is a cube root of a negative number, which is real, and gives `#NUM!`. Say "where the ratio is below 0 and n is above 2".
9. **`finance_more.rs`, `DB`:** "a cost or life of 0 is `#DIV/0!`" and "a period more than 1 above the life is `#NUM!`" overlap. `DB(1000,100,0,2)` is `#NUM!`; the order is not stated.

## Question 1: the diff against the spec

- All eleven are there, in a file of their own, 219 to 230 names, none iterating, no new class. The argument places, the shared reading of `IRR`'s values and the shared walk by place are as rulings J 1 and J 10 ask.
- Every error rule of the module held in 45999 calls of my own, apart from the underflow cases above (three `MIRR` calls give -1 where the exact root is not real).
- Rulings J 4 to J 9: the rules for logicals, whole and other periods, salvage above cost, `XNPV`'s rate and empty cells, and `MIRR` at -1 are in the code and have tests.
- Ruling K 3: done as `#[cfg(test)]`; "which and why" is given, but the why is partly wrong (kind 2, item 1). Ruling I 3: both rows are there.
- Departures from the note are the ones ruling K 2 accepts. I found nothing extra: 12 files, all of the phase.
- Weak against "each new check and each argument limit": the limits 0.34, 2^-600 and 2^190 have no test. The stop report names the first two, not the third.

## Question 2: the logs

- The lines the spec asks for are there: gate, both targets, budget, platform routines, 148 rules each with its named test failing, the 39 with the manifest before and after, five older files, sizes, the bound, the table by kind of input.
- **The score is empty for nine of the eleven.** `eleven.py` marks any number as "ok" whatever its value, and exits 1 only for a wrong kind of result or for the two cumulative functions. I replaced all 36290 numbers of the nine by 3x + 7: it still printed "rules not held 0" and exited 0. So line 4583, "every rule holds in 65678 calls", would pass with every formula of the nine wrong. The one control changes a `CUMIPMT` answer.
- The table does show the errors to a reader, but its last list hides the worst: it says 211 values are far off (4578) and prints 4. The other 207 are of the kind `ends`, which the script leaves out without a word. README does not mention them.
- The score also accepts `#NUM!` for any value when some argument is above 1E250 or below 1E-250 ("a step past them": 324 of 1000 `MIRR`, 179 `SYD`, 49 `XNPV`, 42 `ISPMT`, 17 `DB`).
- The nine are held elsewhere, by the pages' examples, the changed rules and a checksum of the crate's own output. My comparison found their plain values right.
- The search for what can panic looks for assertions, `unwrap`, `expect` and the like. It does not see indexing, `split_off` or integer overflow. README's words ("an assertion or its like") are fair.

## Question 3: README's numbers

- All line numbers cited are right: 638, 653, 654, 812 to 831, 1427 to 2478, 2531, 2616, 2638 to 4309, 4367, 4420 to 4467, 4494, 4497, 4501, 4511, 4518, 4520, 4577, and the nine of `dry-1.log`.
- The totals (516/9/0, 349/0/0, 540/0/0), 568, 151, 31, 420120, 394376, 525536, 15028, 14028, 88, 148, 65678, 600 and 2^-88.19 are in the logs.
- The sha256 of every file I was given matches. `run-1.sh` and `dry-1.sh` were not in the folder; their hashes match line 3 of the two logs.
- "35 of them new" rests on 533, which the log has only in the script's comment (line 51).
- Not in a log, or false or loose: kind 2, items 1 to 5.

## Question 4: what I ran

- **`paid`:** 77240 loans (154480 calls) against closed forms in decimals of 110 digits and more, themselves checked against a period-by-period recursion in exact fractions. Whole and two-decimal rates, exact rational results, zeros, rates 5E-324 to 1E296, periods to 2^190, both types, amounts at both ends, and exponents within 4 last bits of 0.34, 1000 and 1600.
  - Below 2^190 periods every result is the nearest double or within 2^-35 of a middle, results below the normal doubles included. Misses: 75 at exactly 2^190 (K1-2) and 73 at the next double, which is outside the claim.
- **The nine:** 45999 calls against my own formulas. With plain arguments every value is within 4E-13 of itself but one `MIRR` near 0 (5.9E-11, terms that cancel, as stated). 479 far calls could not be judged: my reference overflowed.
- **Targets:** the host build (debug, overflow checks on) and the i686 musl release build gave the same bits in every set. No panic.

## Question 5: `Growth::new` and `with_root`

- `DB` guards a rate of 1, and a rate is never above 1; `DDB` guards `factor / life` from 1; `EFFECT`, `NOMINAL`, `CUMIPMT`, `CUMPRINC` and `XNPV` refuse a rate of 0 or below.
- `MIRR`, `NPV` and `growth_less_one` (`PV`, `FV`, `PMT`, `IPMT`, `PPMT`, `RATE`) test `rate > -1`; `NPER` and `PMT` return first; `IRR` and `RATE` return no numbers at -1 or below, and their steps are checked to be finite.
- 60006 calls of 17 functions with rates at -1, both its neighbours, below it and at both ends of the doubles, assertions on: none fired.
- Not finite: literals and texts such as 1E400, "INF" and "NaN" are stopped before. `with_root` can get infinity, from an overflowing ratio: -1E-200, 0, 1E200 under `MIRR(A1:A3,0.1,0.1)`. The assertion lets it by (infinity is above 0); the logarithm is then no number and the result `#NUM!`, though the value itself is finite. That is the stated limit.
- If a later change broke a guard, a consumer would get no panic. With the ratio's guard out I saw `#NUM!` for -3.2; with the other two out, the calls I tried gave the same values.

## Kind 3: other

- The eleven's checksum test holds the crate's own output, as its comment says: it shows equal bits on the targets, not right values.

## Not checked

- Claims about Microsoft's pages, the standard, LibreOffice or Excel; the corpus; P1's older logs; the sizes; the gate. I did not run the 148 changed rules again, only the three of `Growth`.
- A caller that implements the public trait `Cells` and hands over an infinite number: read, not run.
- No proof of `paid` between the inputs tried; `bound.py` was read, not worked again.
