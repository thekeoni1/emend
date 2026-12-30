# M14 part 3 P5: the second logged run is clean; the second check found one kind 1. No record commit

Second logged run at e744c9d: 669 as expected, 0 not, 0 FINDING, exit 0; <phase>/logged2/run.log, sha256 eaa71400...1db33a4.
The corpus equals its manifest before and after; its output is P4's byte for byte. The check's answer: independent-check-2.md.
It holds the fix of ruling V: over 60000 calls of its own nothing is wrong where no terms cancel, but for the two things below.
I confirmed both by my own arithmetic (1200 digits), and ran v0.4.0: neither was made in part 3.

## 1. `PMT` gives `#NUM!` for an ordinary number (K1-1)

`PMT(-0.99,160,1000,500)` is `#NUM!` and -495 is right; `PMT(-0.5,1030,1000,500)` is `#NUM!` and -250 is right. The shrink passes the
doubles at a rate below 0 over a long term. `IPMT` and `PPMT` do the same, at rates above 0 too where the growth passes them. An
error, not a wrong number. `finance_more.rs` states such a limit for its eleven; `financial.rs` does not.

## 2. `IPMT` and `PPMT` at long terms give wrong numbers with no error (K2-1, which I hold for the graver)

The balance B(per - 1) is the difference of two terms of the size of the present value times the growth. What is left of it has an
error of about 1E-16 of those terms, which passes the payment itself once the growth to `per` is near 1E16.

| Call | Now | 0.4.0 | Right |
|---|---|---|---|
| PPMT(0.1,360,400,1000) | -10.399999999999991 | 15.200000000000003 | -2.008629832016363 |
| IPMT(0.1,360,400,1000) | -89.60000000000001 | -115.2 | -97.99137016798365 |
| PPMT(1,50,60,1000) | 24 | -40 | -0.48828125 |
| IPMT(0.02,1800,2000,100000) | -2621.44 | -2621.44 | -1962.6409803266395 |
| IPMT(0.294,1132,1200,156214,-247710) | 2.3168379643479952E+115 | -0.0 | -45926.916508492286 |

12000 calls of mine (<phase>/k2/gen.py; rates above 0, 12 to 1200 periods, type 0), the error against the payment. No call was
left out; ten more are the calls of the table and their like:

| Growth (1 + rate)^per | Calls | Off by more than 1E-10 of the payment | 1E-6 | 1E-2 | The largest |
|---|---|---|---|---|---|
| below 1E4 | 8582 | 0 | 0 | 0 | 2.2E-12 |
| 1E4 to 1E8 | 1110 | 288 | 0 | 0 | 1.3E-8 |
| 1E8 to 1E12 | 608 | 496 | 226 | 0 | 1.8E-4 |
| 1E12 to 1E14 | 166 | 164 | 164 | 0 | 8.0E-3 |
| 1E14 and above | 1534 | 1534 | 1534 | 1498 | 5.0E+110 |

Ordinary loans are safe: 30 years at 2 percent a month is a growth of 1248. The module says only that "a result can lose digits", and ruling
A 2 keeps the formula. The check found that `CUMPRINC(0.1,400,1000,360,360,0)` is right where `PPMT` is not: a loan with no future value
can be asked of `paid`, which P2 made, but that covers a present above 0 alone.

A form with no cancelling exists for the principal: for type 0, `PPMT` is -rate * (pv + fv) * (1 + rate)^(per - 1 - nper) /
(1 - s). I have not tried it in the code. It is a change of formula, against ruling A 2, and moves values that Excel's answers are held for.

## 3. The other findings of the second check

- K2-2: `PV`, `FV` and `PMT` lose a growth below 2.2E-308 as `NPV` does: `PV(1E64,5,0,-1E300)` gives 9.99988867182683E-21 for 1E-20.
- K2-3: a range of lines in the draft, 2907 to 2962, is 2907 to 3019. Mended in the draft when you have ruled.
- K2-4: dcounta-7, dproduct-8, dstdev-7 and dvar-7 carry another choice's tag, but LibreOffice differs there by the blank line of
  criteria. Excel would be asked two things at once.
- K2-5: no case of 0076.txt holds the fault that ruling V fixed; the crate's test does.
- Kind 3, six; the answer has them.

## ASK

1. Items 1 and 2: (a) stated limits in financial.rs now, with these calls, the change left to the piece of work that ruling W 2 makes of
   `RATE`; or (b) fix now. I recommend (a), and that the changelog and the documents name `IPMT` and `PPMT` beside `RATE`. If that work
   comes before 0.5.0 they belong in it: a wrong number with no error, of any size.
2. K2-2: the same sentence as `NPV`'s for the three. I recommend it.
3. K2-4 and K2-5: change the case file now, or name them in the record and leave them to part 4? For K2-4 I recommend the record: a case
   more without the blank line can join part 4's own. For K2-5 I would add two cases in the same way.
4. If 1 (a) and 2: they are comments alone. May the second logged run stand as the record's run, with a check, outside a run, that
   without comments `crates` is e744c9d's, and the record name the commit? Tests of the limits would be code of tests only;
   I would leave them out, or else a third run is due.
