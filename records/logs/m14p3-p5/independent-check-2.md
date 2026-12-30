# The second independent check of M14 part 3 P5 (specs/0076, rulings S to W)

Counts: kind 1: 1. Kind 2: 5. Kind 3: 6.

## How independent this was

- I built emend-calc from the given source and worked my own expectations first, from the pages, the spec and
  arithmetic in 60 to 400 digits: 263 calls. They were written to a file before emend-calc's values were computed.
  `exact.py` was read only after that, and after my long-term calls.
- Not independent: before writing mine I had read the draft, the rulings, `compare.txt`, `exact-causes.txt`, both
  findings and `financial.rs` and `finance_more.rs`. So I knew the choices and the values of the case file. My calls
  are other calls, but where a rule is a choice my expectation is the ruled one, and shows only that the code follows
  it.
- LibreOffice, the corpus, i686, the size and the test runs: read from the logs, not run again.
- Not given, so not checked: the first trial's log (630, 0, 0 and its sha256) and `independent-check-1.md` (its
  sha256).

## Kind 1

K1-1. `PMT`, `IPMT` and `PPMT` give `#NUM!` for calls whose value is an ordinary number, and no sentence says so.
  Case: `PMT(-0.99,160,1000,500)` is `#NUM!`; right is -495. `PMT(-0.5,1030,1000,500)` is `#NUM!`; right is -250.
  How I know: PMT is -(r (fv s + pv)) / (1 - s); with s = (1 + r)^-n far above 1 it goes to r fv. s itself passes the
  doubles and the quotient is no number. At rates above 0 `IPMT` and `PPMT` do it where the growth to `per` passes
  them: `PPMT($1,544,544,0,-131650184)` at a rate of 60.16370331190923 is `#NUM!`; right is 129497760.6.
  How often: 1555 of 40000 calls of mine, 1208 of them at rates below 0; 946 have a value above 1E-6 in size. It is an
  error and not a wrong number, and the code before the fix gives the same in all 1555. I put it here since
  `financial.rs` calls `#NUM!` the answer for "a result that is not a finite number", and these results are finite.
  `finance_more.rs` states this very limit for its eleven ("where a step on the way passes the doubles the result is
  `#NUM!`"). A like sentence in `financial.rs` would make it a stated limit.

I found no line of the logs that is false.

## Kind 2

K2-1. The module's sentence on cancelling is too weak for `IPMT` and `PPMT`: "a result can lose digits". At long terms
  the result can have no right digit and the wrong sign, with no error:
  - `PPMT(0.1,360,400,1000)` gives -10.399999999999991; right is -2.008629832016363.
  - `PPMT(1,50,60,1000)` gives 24; right is -0.48828125.
  - `PPMT(0.02,1800,2000,100000)` gives 621.44; right is -37.35901967336064.
  - `PPMT(0.01,3600,3600,100000)` gives -1000.0000000000002; right is -990.0990099009904.
  How I know: with G = (1 + r)^(per - 1), type 0, `PPMT` is -r (pv + fv) s G / (1 - s), where nothing cancels. And
  emend-calc contradicts itself: `CUMPRINC(0.1,400,1000,360,360,0)` is -2.008629832016363. It is the cancelling ruling
  A 2 keeps (two terms near pv G, each rounded), it is older than P5, and the fix did not change these four. In 40000
  calls, 16000 of them of these two, 1380 were off by more than 1 percent. The module names no size and no call, as it
  does for `RATE` and `NPV`; the draft and its list for part 4 do not name it. Ordinary loans are safe:
  `PPMT(0.05/12,360,360,200000)` is right to 15 digits.

K2-2. The limit of a growth below 2.2E-308 is stated for `NPV` alone; `PV`, `FV` and `PMT` have it too, after the fix.
  `PV(1E64,5,0,-1E300)` gives 9.99988867182683E-21 for 1E-20, the module's own `NPV` figure. `IPMT` and `PPMT` are 0
  where the payment itself falls under the doubles (`IPMT(0.5,1419,2151,0,-99)` is 0 for -4.17E-128). The size of what
  is lost is as small as for `NPV`; the sentence is missing, no more.

K2-3. The draft cites "Eleven lines changed in a copy ... each run fails the test named for it (2907 to 2962)". Those
  lines hold the odd rows alone: 1, 3, 5, 7, 9 and 11. Rows 2, 4, 6, 8 and 10 are at 2977, 2987, 2997, 3008 and 3019.
  The claim is true, all eleven fail their test; the range should be 2907 to 3019.

K2-4. Four tags name a choice that is not what makes LibreOffice differ: dcounta-7 (`N1-empty-text-or-error`), and
  dproduct-8, dstdev-7 and dvar-7 (`C-area-error`). All use criteria whose second line is blank. LibreOffice's 2, 2,
  0.7071 and 0.5 are the values over the two "ab" records alone: it did not read the blank line as every record, which
  is the cause ruling T 2 names `C-blank-line-after`. So LibreOffice says nothing there of an empty text or of an
  error in the field, and the draft counts these as those choices. For Excel the same cases ask two things at once; if
  its answer differs, one cannot tell which choice failed. A criteria block with no blank line would ask one.
  emend-calc's values (4, `#N/A`, `#N/A`, `#N/A`) follow the rulings; no fault is hidden.

K2-5. No case of the file holds the fault that P5 fixed. No `PV`, `FV`, `PMT`, `IPMT` or `PPMT` case has a small
  growth with a lone future or present value; the three values that moved did so by last digits. So neither
  LibreOffice nor the second reference, nor later Excel, sees the fix, and the draft's list of what has no case does
  not say it. The fix is held by the crate's test alone (and by my calls below).

## Kind 3

K3-1. `RATE`'s limit is worded by the future value over the present value, which says little for a present value of 0
  (rate-20, any savings plan). There the growth over the term decides: of 9000 calls of mine with a true rate, those
  with a present value of 0 were wrong by more than 1E-10 only from a growth of 3.7E7.
K3-2. The cause of rate-4 in `exact-causes.txt`, "plain doubles round the powers", is loose. The miss goes away when
  the growth is worked by itself (`finding-rate.md` says so too), so it is the step of ruling W 1, by one last bit.
K3-3. The table of `RATE` by bands is in `finding-rate.md` alone. `rate-score.py` prints no bands, so no script of the
  record makes it. Its sums agree with `rate-score.txt`: 4255 right, 364 wrong, 1381 refused, 5280 with the growth.
K3-4. fixed-18 is tagged as a choice, though the page states it: "decimals can be as large as 127". LibreOffice's
  `#VALUE!` departs from the page there. dollar-13's page has no such sentence.
K3-5. The second reference holds 0 and -0 equal (`got == want`), so it cannot see a 0 with a sign. No value of
  `results.txt` is one.
K3-6. The draft gives the first trial's result with a sha256 and a path outside the record. A reader cannot check it.

## 1. Does the diff do what the spec says, and nothing else

Yes. Outside comments and tests `crates/` differs by one function and three lines. Rulings S 1 to S 3, T 2, T 3, V 2,
V 3, V 5, V 6, W 1 and W 4 each have their change. The seven new tests are four of ruling S 1 and three of V and W.
The fixed functions are read by `PV`, `FV`, `PMT`, `IPMT` and `PPMT` and no other. I found nothing the rulings do not
ask for.

## 2. Do the logs hold what the spec requires

Yes. I counted 669 lines ending `: as-expected` in `run-2.log`, none ending `: no`, no FINDING. The other logs: 635;
667 with the one `: no` at 4253; 614. Present: the gate, both targets, the budget, eleven rows, cases written and
read, the controls, the tables, the second reference with its block control, the older files, both sizes, the corpus
before and after. The held Excel count before and after the fix is in `held-count.txt` alone, not in the run. From the
source I made `results.txt` again byte for byte, and with `exact.py` 344 the same and 63 misses.

## 3. Does every number and string of the draft appear in a primary

Yes, but for K2-3, K3-3 and the two files not given. I checked every line number cited, the sha256 of each file given
(all equal), the table of 48 functions against `compare.txt` (650, 404, 209, 37), the 28, 4 and 2, the 41, 4, 3, 1, 12
and 2 of the 63, the 71 by hand, the sizes and their differences, and the values before and after the fix.

## The larger part

a. 263 calls of my own: 260 as expected or within 8 last digits, for each of the 24 and each limit of P4. The three
   others:
   - `XNPV(1E-6,...)` of -100, 50 and 51 is off by 60 last digits: terms cancel, stated.
   - `ISREF({1,2})` is refused where `FALSE` is right; the draft names it. The module does not.
   - `INDIRECT("RC[1]",TRUE)` is refused where I wrote `#REF!`: read as a table's text, the rule of R 2. The page's
     `ISREF(XYZ1)`, `FALSE`, and the pages' examples of `TYPE` and `AREAS` that I tried come out right. I found no
     wrong number in the 24.
b. All 34 `LO-` cases read. In each the sentence states what emend-calc gives, with two notes: log-5 rests on Excel's
   answer for an empty cell and not for a written 0, as the case file says; and for xnpv-9 two sentences hold, as the
   draft says.
c. No tag hides a wrong number that is not named as a fault or a limit (rate-14, -15, -18, -19, npv-8, irr-7). Two
   `#NUM!` stand where arithmetic has a value, both stated: mirr-19, a step past the doubles, exact 0.449; and
   mirr-16, where the sum is exactly 0 and the formula gives LibreOffice's -1, `#NUM!` by ruling N 2. See K2-4 for
   four tags.
d. The 63 causes are the true ones, with K3-2.
e. 60000 generated calls, the five functions, both types, 1 to 3000 periods, rates 1E-14 to 100 and -1E-14 to -0.99.
   - Where nothing cancels no value is wrong by more than 5 last digits, but for results below about 1E-290 and the
     underflows of K2-2, and but for the `#NUM!` of K1-1.
   - Before the fix 4172 of the last 40000 were wrong by more than 16 last digits where nothing cancels: it mends
     them.
   - The fix made 209 of those 40000 worse and 5457 better. Each of the 209 is within 3 last digits of the terms that
     cancel, so it is chance in lost digits, as `PPMT(0.1,9,113,-44882923.798107274)`: 202.2359351348132 now,
     202.23593513760716 before, 202.23593513632318 right.
   - No other function of the crate works a small growth as the growth less 1, plus 1, apart from `RATE`'s two places.
f. `NPV`'s numbers are right, and what is lost is below 2.2E-308 of the value. `RATE`'s two calls and three roots are
   right (0.10062365249687139, 0.10199999999999998 and 0.1 by bisection). Outside the limit: of 3557 calls with a
   future value below 1E6 times the present value none was wrong by more than 1E-10. 551 were refused, and none of
   those is given with the growth worked by itself, so their refusals are not this fault. From 1E6 on 56 of 1144 with
   a present value were wrong.
g. No verdict of the second reference that I could test is false. I worked 168 of its values by my own code: 167
   verdicts equal, and in the last, effect-16, my digits were too few and its verdict is right. It shares choices with
   the crate where it must (15 digits in `FIXED`, `DB`'s rounding to 15 places, `ISREF(+A1)` by hand), so agreement
   there proves the rule was followed and not that Excel does it. It reads no error value, as the draft says. The
   control shows what the draft says: ten functions, none off by more than 10 last digits, all ten far off when
   changed.
h. Beside the six gaps and those the first check named I found no choice of rulings A to S without a case. K2-5 is of
   ruling V, and K2-4 weakens four cases.
