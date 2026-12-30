# M14 part 3 P5: the logged run is clean, the check found three kind 1; no record commit

Logged run at c7f0aab: 635 as expected, 0 not, 0 FINDING, exit 0; <phase>/logged/run.log, sha256 f154b03a...3e49e2dc.
The corpus equals its manifest before and after. The check's answer is <phase>/independent-check-1.md. It worked 330 cases
of its own and found no wrong value in the 24, nor in P4's limits. I confirmed each kind 1 by my own arithmetic.
No code was committed. All the wrong values below are the same in v0.4.0, which I built: P5, and part 3, did not make them.

## 1. The second reference counts one miss as "the same" (K1-1): my fault

`exact.py` drops every cell of a block for `NPV`, so it wanted 0 for npv-10, where emend-calc gives 0 and
2.470328229206233E-24 is right. Mended (finding-exact.diff, one line) it gives 343 the same and 63 misses, not 344 and 62.
npv-10 is the only case so read; `MIRR`'s two with a block are unpacked. So two count lines of the logged run are false,
though the run passed. No control had a case with a block.

## 2. `PV`, `FV` and `PMT` lose a small growth (K1-3, and wider than the check says)

`s = (1 + rate)^-nper` is worked as `(s - 1) + 1`, so a small s keeps only what lies above 1.1E-16. `FV` has it at a rate
below 0 and `PMT` with a future value; `IPMT` and `PPMT` use both. The error grows with the term at ordinary rates.

| Call | Now and 0.4.0 | Right | With the trial patch |
|---|---|---|---|
| PV(0.1,100,0,-1000000) | 72.56571590152916 | 72.56571590148197 | 72.56571590148197 |
| PV(0.1,200,0,-1000000) | 0.005265783142860414 | 0.005265783124294592 | 0.005265783124294592 |
| PV(0.1,400,0,-1E20) | 0 | 2772.847191210572 | 2772.847191210572 |
| FV(-0.1,200,0,-1000000) | 0.0007055078743434251 | 0.0007055079108655324 | 0.0007055079108655324 |
| FV(-0.5,60,0,-1000000) | 0 | 8.673617379884035E-13 | 8.673617379884035E-13 |
| FV(-0.1,400,0,-1E20) | 0 | 49.774141229384796 | 49.7741412293848 |
| PMT(0.1,200,0,-1000000) | 0.0005265783170588887 | 0.0005265783152023065 | 0.0005265783152023064 |
| PMT(0.1,400,0,-1E20) | 0 | 277.2847191210572 | 277.2847191210572 |

The trial patch is finding-growth.diff: where the growth itself is wanted it is worked as `Growth::at`, which P1 made. It is
one new function and three lines. With it, on the host: 611 of 612 tests of emend-calc pass, and the one that fails is the
checksum of the financial functions, which must be made again. Over all six case files three values move, each by last
digits: pv-2 of 0070 to 503.8255407940255 from ...547, nearer Excel's ...576; pv-3 of 0076, 7 last bits off, to 3; pmt-3 of 0076, 1 off, to right.
Not tried: i686, the size, the 39, the rows. `RATE` works s the same way in its own steps (financial.rs 500 and 534); I left
it out of the trial and have not measured what it does there.

## 3. `NPV` where a discount falls under the normal doubles (K1-2)

`NPV(99,<164 zeros>,1E300)` gives 0 and 1E-30 is right; npv-8 gives twice the right value. It takes an amount of about
1E290 or more to matter. No sentence in financial.rs says it. With it goes the cause of npv-8 (K2-1), which is not the true
one: the discount is below the range of the doubles, so both its neighbours miss.

## Kind 2 of the check, for the record's README or for you

- K2-2: xnpv-9 has two sentences of the page, one `#VALUE!` and one `#NUM!`. LibreOffice, which gives a number, is wrong by
  both; which error comes first is a choice.
- K2-3: type-8 in LibreOffice is 8 and not a number's 1; the draft's words are wrong. I mend them.
- K2-5: with no case besides the six gaps: `ISREF` and `AREAS` of a defined name and of a table reference, `TYPE` of linked data, a
  database field that refers to an empty cell. The README will name them.

## ASK

1. `PV`, `FV`, `PMT`: fix now or state the limit and leave it to part 4? I recommend the fix: a wrong number with no error at
   ordinary rates, by a small patch, in formulas P1 already moved. It changes code after the logged run, so it needs its test and
   rows, size and corpus measured again, and a second logged run.
2. `RATE`: may I measure the same step there before the fix is made?
3. `NPV`: a stated limit in financial.rs? I recommend that, as the check does.
4. exact.py: the mend, a cause for npv-10, the true cause for npv-8, and a control with a block case. This too needs the
   reference lane run again, whatever you rule on 1.
5. xnpv-9: keep `LO-no-error`, with the choice on part 4's list in the README? I recommend that; the case file stays as it is.
