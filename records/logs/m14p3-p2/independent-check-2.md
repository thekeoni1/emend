# Independent check 2 of M14 part 3 P2 (code at 9e78794)

`<check>` is the folder given. I built `src` with `held.rs` appended to the tests of `finance_more`: a debug build on the host and a release build on
i686-unknown-linux-musl. My references are my own, in decimals of 130 digits and more. The builds, the copied tree and the answers are deleted; my scripts stay in `<check>/scratch/py`.

## In short

- With both rates above -1 the new `MIRR` is right. In 13450 calls of my own every number is within 1.3 units of 2^-53 of (1 + |value|). No wrong value without an error.
- **With a rate below -1 the fault of the first check is still there.** A flow of 325 plain amounts at a rate of -1.1 gives -1, and right is -0.8985. The formula for that case was kept as it was.
- The module's general sentence on steps below the least normal double covers it, so I found no kind 1 in the strict reading. The next sentence, that amounts and rates of ordinary size do not come near, is false for it (K2-1).
- The mended score judges all eleven. It has no long flow at a rate below -1, so it cannot show this.
- Every line number cited in README is right, and every sha256 matches. One quotation is not in its source (K2-3).

## Kind 1: a value wrong outside a limit the module states

None in the strict reading. K2-1 is the nearest: planning should decide whether a general sentence is enough for it.

## Kind 2: statements false or loose

**K2-1. `finance_more.rs`, lines 16 and 17: "Amounts and rates of ordinary size do not come near either end."** False for `MIRR` with a rate below -1, which the module says is worked. Amounts are -100 and 110, all else zeros:

| Call | Cells | Gives | Right |
|---|---|---|---|
| `MIRR(A1:A325,0.1,-1.1)` | A1 -100, A3 110 | -1 | -0.89853865977 |
| `MIRR(A1:A321,0.1,-1.1)` | A1 -100, A3 110 | -0.8985202620606 | -0.8985202585301 |
| `MIRR(A1:A330,0.1,-1.1)` | A1 -100, A3 110 | -1 | `#NUM!` (a negative number, root to 329) |
| `MIRR(A1:A809,-3.5,0.1)` | A1 110, A809 -100 | 1.75032312119 | 1.75032440403 |
| `MIRR(A1:A325,0.1,-1.1)` | A1 -100, A325 110 | `#NUM!` | 2.942104930383E-4 |

- Cause: below -1 `worth` brings a sum to place 0, and `mirr` works `power(1 + reinvest, steps - from) * ratio` in plain doubles. At -1.1 the power is (-0.1)^324, which is 0. At -3.5 the cost's discount 2.5^-808 has few bits.
- Rates like these with another draw, at 400 to 7800 rows: `MIRR(A1:A810,-1.1,-2)` with 935647.24 in A1 and -530659.11 in A406 gives -1; right is -0.6840.
- The third row also contradicts the module's rule for `MIRR` ("`#NUM!` where a number below 0 has a root to 2 or more"). In 42 of 3250 calls with a rate below -1 a number came where `#NUM!` is right, -1 in each I looked at (33). Some have 60 rows, and one 13, at a rate a last bit from -1.
- It is not new: the patch kept this way on purpose (`finding-mirr.md`, "Rates below -1 keep the formula"). README and the message of 9e78794 do not say so.
- Remedy: name it at `MIRR` ("over some hundred rows a rate below -1 can give a wrong number or -1"), or keep the size as a logarithm and the sign apart, as above -1. Rates below -1 are not real rates; a stated limit would do.

**K2-2. README, "The fix. Each sum is brought to a place of its own where one discount is 1, and the growth from there is kept as a logarithm."** True for rates above -1 alone. Below -1 the place is the first and no logarithm is kept. The message of 9e78794 has the same gap.

**K2-3. README, "'Up to 2^190' in `stop-report.md` and in ruling K 4 is wrong".** The words are in `stop-report.md` (line 53). Ruling K 4 does not have them: it says "within the limits the module names". Ruling L 4 quotes K 4 the same wrong way.

**K2-4. README, "The other nine", does not say that the score accepts `#NUM!` for any value** when an argument is above 1E250 or below 1E-250. The first check named this. The table counts them ("a step past them"): 386 of `MIRR`, 181 `SYD`, 49 `XNPV`, 43 `ISPMT`, 18 `DB`, 1 `CUMIPMT`.
README's sentence is on numbers and is true, but a reader does not learn of the 678. I held the 386 of `MIRR` against the exact sums: in 383 a sum passes the doubles, and the other 3 have a rate of -1E308. So nothing is hidden there.

**K2-5. README, "No call was found that reaches `Growth::new` at -1 or below (`independent-check-1.md`, question 5)".** That check was of 808dae6, and 9e78794 adds three callers. The sentence holds at 9e78794 too, by question 5 below; cite this check for it.

**K2-6. README, "prints the far values of ordinary kinds only".** The three printed (after 4669) are of the kind `edges`, with arguments of 1E10 and 1E17. "Of every kind but `ends`" is exact.

## Kind 3: other

- `precise.rs`, document of `paid`: the reworded sentence runs far past the width of the lines around it. Same in the `DB` item of `finance_more.rs`. Appearance alone.
- `XNPV(0.1,...)` over dates some 7900 years apart gives 0 for 2.77E-322. The result itself is below the least normal double; nobody will meet it.

## Question 1: the diff against the spec, and the first check's findings

- 9e78794 changes three files: `finance_more.rs` (its documents, `mirr`, `worth` for `first_worth`), `precise.rs` (`with_root` out; `of`, `over`, `and`, `root` in; the document of `paid`) and the tests. That is ruling L 1 and L 4 and nothing else. Rulings J and K are as the first check found them.
- K1-1: answered by code for rates above -1. I ran nine of its `MIRR` calls again (all six of its table, the -1E-200 one, and the two at -2): each is right to the last digits. Below -1 only by the general limit (K2-1).
- K1-2, K1-3: answered by the words "below 2^190" and by the new sentence of the module.
- Kind 2, items 1 to 9: each answered in README or in the documents.
- The empty score, and the values it left unprinted: answered by the new comparison, its control, and README.
- **Not answered in any paper:** the `#NUM!` that the score accepts (K2-4), and its remark that the limits 0.34, 2^-600 and 2^190 have no test of the number itself. The rows hold that the branches are there, not where they lie. A line in README is enough.

## Question 2: the logs

- `run-2.log` has 559 lines ending "as-expected", none ending "no", no FINDING, exit 0. The gate has nine PASS lines. 153 changed rules each show the named test failing. Both targets, the budget, the 39 with the manifest, the five older files, the size, the bound, the table by kind and the same bits are there.
- **The score judges the values of all eleven.** I multiplied the numbers of the nine (kind `ends` left out) by 1 + m and scored each. At m = 1E-9 nearly every number that is not 0 is caught; at 1E-11 it is 3052 of 3054 for `EFFECT`, 2438 of 3504 for `MIRR`, 820 of 3187 for `DDB`.
- **The tolerance.** 1E-12 of the sum of the terms' sizes is loose where a result is small beside them: a late `MIRR` near 1E-5 is judged to 1E-7 of itself. My own comparison, without that slack, finds nothing hidden there.
- **The exemption** takes 1336 calls. In 1328 the result itself is below 2.3E-295, near the least normal double or under it. The other 8 are `MIRR` with results of plain size, some 5E-6 off, from amounts near the least double: the stated limit.
- **What the score cannot see:** rates below -1 are only in the kind `edges`, with flows of two to four rows. The kind `late` draws no rate below -0.3. So the run does not show K2-1.
- The controls have meaning: 3x + 7 fails for each of the nine and for none of the two; the score at 808dae6 fails with 46, all `MIRR`.
- **`turned.py` lists what ruling L 3 asks:** the 37 calls right before and `#NUM!` now, with cells, old value and exact value. I worked the sums of the 37 in fractions: in each a sum passes the doubles, as README says.

## Question 3: README's numbers

- I read every cited line of `run-2.log`, `run-1.log` (3506, 4583) and `dry-1.log` (the nine): all are right and say what README says.
- All sha256 match. 142, 148 and 153 rows, and nine of the 142 with an empty new text, are right. 27444 and 27006 are the sums of the table's rows.
- "36 of them new (533 ...)" rests on P1's `run-5.log`, which was not in the folder; the arithmetic is right.
- "59 is a difference of two counts": 383 less 324, both in the log.
- False or loose: K2-2 to K2-6.

## Question 4: what I ran

- **`MIRR`, both rates above -1: 13450 calls.** 850 long flows of 300 to 20000 rows (values of either sign first, last, early, middle, late or anywhere, one to 40 of them, zeros between; 150 of them with amounts from 1E-290 to 1E290), 100 dense ones, 9000 short ones, 2500 with results near 0 and 1000 near -1.
  - Rates 0, 1E-300 to 1E-12 of either sign, ordinary, 1, 2, up to 1E300, between -1 and 0, and -1 + 2^-3 to -1 + 2^-53, in each argument.
  - The largest error is 1.28 units of 2^-53 of (1 + |value|). `#NUM!` came only where the exact result passes the doubles. Results near 0 keep their digits to the size of 1.
- **`MIRR` with a rate below -1: 3250 calls.** 2020 numbers, 14 of them more than 16 such units off; 117 `#NUM!` for a value; 42 where the kind of answer is wrong. All by steps past or under the doubles.
- **Ends:** 420 calls with amounts at 1.8E308 and 5E-324: `#NUM!` where a sum passes the doubles, no wrong number with both rates above -1. A rate of -1 I ran through the driver's own calls alone: `#DIV/0!`.
- **The other ten:** 23000 calls with plain arguments. The worst error over the size of the terms is 5.1E-16 (`DB`), 2.3E-14 for `EFFECT` at a result of 1.6E167. `CUMIPMT` and `CUMPRINC`: 5000 loans of up to 20000 periods, each the nearest double.
- **Long `XNPV`:** 60 flows of 5000 to 20000 rows, a third with late values alone: 3.0E-15 of the terms at the worst, but for the results below the least normal double.
- **i686 musl:** the same bits as the host in every set, and in the driver's own 65798 calls.

## Question 5

- **`CUMIPMT`, `CUMPRINC` and older functions:** the code of `paid`, `Growth::new`, `at`, `less_one` and `Discounts` is untouched, and `with_root` had `MIRR` as its only caller. The log shows that no call of the other ten moved (4729) and that the five older files hold. No value altered.
- **`Growth::new` at -1 or below:** not reached. `mirr` returns at -1; `worth` leaves below -1 before either `Growth::new` or `Discounts::new`; `finance` is used only where `to` is above 0, which `worth` gives only above -1. The assertions were on in both builds: none fired in some 110000 calls.
- **Not finite:** `DB(100,1E308,0.001,1)` and the like, whose rate passes the doubles, give `#NUM!`.
- **`Growth::of` at 0 or below:** not reached. Above -1 a sum holds one value at a discount of 1, so the income is above 0; the cost is tested.
- **`Growth::of` at infinity:** reached, where a sum passes the doubles, as -100, 1.8E308, 1.8E308 under `MIRR(A1:A3,0,0)`. The assertion lets it by; what comes out is `#NUM!` in every case I tried, never a number.

## Not checked

- Microsoft's pages, the standard, LibreOffice, Excel, the corpus, P1's records, the sizes and the gate. I did not run the 153 changed rules again.
- A caller of the public trait `Cells` that hands over an infinite number: read, not run. Flows above 20000 rows. `bound.py`: read, not worked again.
