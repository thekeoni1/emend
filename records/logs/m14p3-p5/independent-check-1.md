# Independent check of M14 part 3 P5 (specs/0076, rulings S, T, U)

Counts: kind 1, 3 findings; kind 2, 5; kind 3, 7. None of the kind 1 findings is in one of the 24 functions.

## How independent this was

- My 330 cases and their expected values were written from the pages, the spec, the rulings and arithmetic, in exact
  fractions and 80-digit decimals, before I ran emend-calc or opened `exact.py`, `compare.txt` or `results.txt`.
- Not independent: I had read the draft, the case file and the module comments of `financial.rs` and `information.rs`
  first. The choices (a period out of range, a logical, R1C1 forms) I took from the rulings, so agreement on a choice
  shows that the code does what was ruled, not that Excel does it.
- Before any value was seen I changed the inputs of five cases: three of `RATE` (my bracket held no root), one of
  `FIXED`, and one `INDIRECT` text that the tool did not take.
- The probes under K1-2 and K1-3 were made after I had read `exact.py`, to follow what it showed.
- No i686 build, no LibreOffice run, no Excel. The corpus was not opened. The build directory is deleted.
- Some long outputs of my commands were cut by my own tool, which kept them in a file outside `scratch`. I did not
  open those files; I read the given files again in parts.

## Ruling U 2 a: my own cases

| Result of 330 | Count |
|---|---|
| number, the nearest double | 213 |
| number, within 5 last digits | 16 |
| same error, text or logical (and one intended refusal, below) | 97 + 1 |
| other | 3 |

They cover each of the 24, time texts in the four functions, R1C1 texts, `RATE` near -1, and no 0 with a sign. The
three others:

- `DB(6200,900,3,4)` is 0 and I expected `#NUM!`. My expectation was wrong: the page's formula for the last period
  with a month of 12 gives 0. It is `C-db-period`, and LibreOffice agrees (db-23).
- `MIRR({-10,4,9},0.1,0.1)` and `ISREF({1,2})` are refused; see K3-1.
- The intended refusal: `RATE(1,0,-100,0.00001,0,-0.999)`, 1 + rate 1E-7, a stated limit.

So I found no wrong value in the 24, nor in the limits P4 worked on.

## Question 1: does the diff do what rulings S and T say, and nothing else?

Yes. Under `crates/` only comments and tests change. The sentences of S 1, S 2, S 3 and T 3 are there, and the four
tests. The case file has 650 lines, no `LO-blank-condition`, and T 2's comment beside `LOG(0)`. rate-18 holds S 2's
call. The two other commits are the spec's alone. Each message ends with the one trailer.

## Question 2: do the logs hold every line the spec requires?

`run.log` has 4162 lines: 635 end in `: as-expected`, none in `: no`, and the summary says FINDING 0. `dry.log`: 614,
0, 0. The gate, tests on both targets, budget, reference run, controls, size and the 39 are all there. What is weak:

- the second reference has a hole that no control sees (K1-1);
- the check of a cause, or of a page's sentence, is that words stand in a file; it does not show that they fit the
  case (K2-1, K2-2).

## Question 3: is every number and quoted string of the draft in a primary?

All 17 sha256 of the files given are right. The function table is `compare.txt`'s, line for line; its columns add to
648, 404, 208 and 36. The sums 169+106+1+86+31+11 = 404, 28+4+2 = 34, 42+4+3+1+11+1 = 62 and the size subtractions
hold. The cited lines I read say what is claimed, but for K3-3. Not confirmed: the trial's full sha256 (the stop
report has its first eight digits). Wrong or unsupported: K1-1, K2-1, K2-3.

## Kind 1

**K1-1. npv-10 is counted as "the same", and it is a miss.** `NPV(8796093022207,<25 cells: 24 zeros, 1E300>)`: 1 +
rate is 2^43, so the value is 1E300 * 2^-1075 = 2.470328229206233E-24. emend-calc gives 0. `exact.py` wants 0 too, but
by a fault of its own: `area()` gives a block as a list of rows, `flow()` keeps only floats, so every cell is dropped
and the sum of nothing is 0. I ran its `value()` on the case and it returned 0.0. (`MIRR` unpacks a block; `NPV` does
not. npv-10 is the one `NPV` case with a block.) So lines 3815 and 3816, and the draft, should read **343 the same and
63 misses**, and line 3820's "computes each" is not true of this case. By ruling T 8 a miss with no cause in the file
is a finding. LibreOffice gives 0 too, which is why `compare.txt` shows an agreement.

**K1-2. `NPV` gives a wrong number, with no error, where a discount falls under the normal doubles.** No sentence in
`financial.rs` states it. The sentence on steps below 2.2E-308 is in `finance_more.rs`, for its eleven functions.

| Call | Given | Right |
|---|---|---|
| npv-8 | 4.940656458412466E-24 | 2.470328229206233E-24 |
| npv-10 | 0 | 2.470328229206233E-24 |
| `NPV(99,<157 zeros, 1E300>)` | 9.999999836597145E-17 | 1E-16 |
| `NPV(99,<164 zeros, 1E300>)` | 0 | 1E-30 |
| `NPV(1E64,0,0,0,0,1E300)` | 9.99988867182683E-21 | 1E-20 |

The inputs are extreme. The tags `H1-near-the-middle` and `H1-discount-at-half-least` cover which of two doubles the
DISCOUNT rounds to, not the wrong RESULT. The least remedy is a stated limit.

**K1-3. `PV` of a future value alone loses its digits at ordinary inputs.** The shrink is worked as `(s - 1) + 1`, so
a small s keeps only what is left above 1.1E-16.

| Call | Given | Right |
|---|---|---|
| `PV(0.1,200,0,-1000000)` | 0.005265783142860414 | 0.005265783124294592 |
| `PV(0.02,1200,0,-1000000000)` | 0.04784028728721523 | 0.047840299042580116 |
| `PV(0.1,380,0,-1E15)` | 0.2220446049250313 | 0.18654329338356757 |
| `PV(0.1,400,0,-1E20)` | 0 | 2772.847191210572 |

`PV` is outside the 24. Ruling A 2 keeps the formula and the module says s is "worked from `s - 1`" and that "where
terms cancel a result can lose digits". That does not tell a reader that the result can be 0, and these calls have one
term. If planning reads the sentence as covering this, it is a kind 2: a limit stated too weakly. The case file has no
such case (pv-10, a long term, has no future value), and it should be on part 4's list.

## Kind 2

**K2-1. The cause of npv-8 is not the true reason.** The file says "a discount beside a middle, times 1E300", and the
draft lists it so among the stated limits. The exact discount is about 2.47E-324; its two neighbours are 0 and
4.94E-324. Either one misses the value, by all of it. The cause is that the discount is below the doubles' range, not
which side it rounds to. The words cited in `precise.rs` speak of the last bit and do not explain a value twice too
large. So the draft's 11 stated limits are 10. See K1-2.

**K2-2. xnpv-9 has two sentences of the page, and they give different errors.** `XNPV` with dates 45000 and -1 is
tagged `LO-no-error`; emend-calc gives `#VALUE!`. -1 is "not a valid date" (`#VALUE!`), but it also "precedes the
starting date" (`#NUM!`). The page does show LibreOffice wrong, since it gives a number. It does not state `#VALUE!`
for this very case: which error comes first is a choice, and needs a `C-` tag or a line on part 4's list. xnpv-8 and
xnpv-10 have one sentence each and are right.

**K2-3. "a logical read as a number (`LO-type`, 2)" is false for one of the two.** type-3, `TYPE(TRUE)`, is 1 in
LibreOffice. type-8, `TYPE` of a cell holding `FALSE`, is 8, which is not the code of a number (1), nor any code on
Microsoft's page. The tag stands for both, since the page gives 4; the draft's words do not.

**K2-4. No control of the second reference can see a hole such as K1-1.** The four controls change pv-4, fixed-1,
isref-1 and hour-1, none with a block. The draft's "It reads each of the 406 values" says more than is so. A control
over a block case of each function that takes one, or a refusal of an empty flow, would have shown it.

**K2-5. The list of six gaps is not whole.** `ISREF` and `AREAS` of a defined name and of a table reference have no
case. The spec's P3 asks what each gives, and a sheet can hold both. Nor have `TYPE` of linked data (a stated limit in
`information.rs`) and a database function whose field is a reference to an empty cell (marked `[C]` in `database.rs`).
None is a numbered ruling's item, so ruling T 7 is met to the letter; the draft should say that these too have no
case. Every other choice I looked for in rulings A to S has a case or is among the six.

## Kind 3

- **K3-1.** `MIRR` of an array constant is refused, though the page's words are "An array or a reference to cells",
  and `ISREF({1,2})` is refused, though `information.rs` says a value is no reference. `docs/calculation.md` states
  the refusal of array constants in general, so no value is wrong. No case holds either, and neither module says it.
- **K3-2.** The cause of nper-8 and nper-9, "terms cancel at a small rate": what is lost is in the quotient, a double
  close to 1 whose logarithm is taken. No two terms cancel. "The logarithm of a quotient near 1" is exact.
- **K3-3.** Line 2917 says LibreOffice ran and wrote its copy. That there was no network is in line 2915, and "25.2.3"
  is in no line of `run.log`, which names the image by its hash. Cite 2915, and `records/libreoffice-2026-09-15.md`,
  which has the hash and the version.
- **K3-4.** The words held for `LO-type` are "Logical value |", without the 4 that the page has on the next line.
- **K3-5.** The words held for effect-7, effect-8, nominal-7 and nominal-8 begin at "or if npery < 1"; the part that
  applies, the rate at or below 0, stands before them. The first words held for `CUMIPMT` and `CUMPRINC` name no
  condition.
- **K3-6.** The table of size says "the same code" of 1d80e66 and P4's run. It is the same but for comments and tests.
- **K3-7.** Two of the "six rules changed in a copy" are lines of the case file, not rules of the code (rows 5 and 6).

## Ruling U 2 b: the 34 cases with an `LO-` tag, each read

- `LO-error-kind`, 28: all stand. ln-5, ln-6, log-5, log-6, log-7, log10-7, nper-5 and rate-5 have Excel's held answer
  for the same value or the same formula. For effect-8, effect-9, nominal-7, nominal-8, nominal-9; cumipmt-5 to
  cumipmt-11; cumprinc-5 to cumprinc-8; mirr-5, mirr-6; xnpv-7; dget-2: the page states emend-calc's error for that
  very case.
- `LO-no-error`, 4: effect-7, xnpv-8 and xnpv-10 stand; xnpv-9 in part (K2-2).
- `LO-type`, 2: both stand (4 for a logical); the draft's description does not (K2-3).

## Ruling U 2 c: does another tag hide a fault?

I read all 208 differing and 36 refused lines. Apart from npv-8 (K1-2) and rate-18, which the draft names as a fault,
no. Three where arithmetic or a page gives another answer, each a stated limit or a ruled choice, for part 4 to put
first:

- mirr-16, `N2-cancel`: the formula gives -1 exactly, as LibreOffice does; emend-calc gives `#NUM!`.
- xnpv-3 and xnpv-4, `J6`: at rates 0 and -0.5 the sum has a value (10 and 120); the page is silent, and the ruling
  rests on the standard, which I was not given.
- areas-9, `N8-space`: the page's own like example gives 1; emend-calc refuses.

An agreement can hide one too: npv-10 did.

## Ruling U 2 d: the causes

I read the 62 against their cases and their distances. The 42 of plain doubles are 1 to 7 last digits off. The four of
`LOG`, the three roots, irr-7, ddb-5 (20 last digits, by a true subtraction), xnpv-11, effect-16, the three of
squares, rate-14, rate-15 and rate-18 are true. nper-8 and nper-9 are loosely worded (K3-2). npv-8 is not true (K2-1).
npv-10 has none (K1-1).
