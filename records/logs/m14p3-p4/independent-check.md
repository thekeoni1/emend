# Independent check of P4 (0076, rulings Q and R)

## Summary

- The diff does what rulings P 1, Q and R ask. I found no departure from a ruling.
- Kind 1: none. No wrong value in what P4 set out to change, but see K2-3: `RATE` above -0.5 still gives wrong rates in
  rare calls, as before P4.
- Kind 2: six. Two are errors of the report's words, two are limits of `RATE` that are not stated, one is a set of R1C1
  texts, one is a list of rules that no test holds.
- `run.log` has 649 lines as expected, 0 not, 0 findings, and every line number the report cites is right.
- About 457000 calls of my own. Time texts, R1C1 texts and the 0 with a sign: 0 faults. `RATE`: see part c.

**How independent this was.** My scorers for a, b and d were written before I opened `limits.py`, but after I had read the
diff. For c that failed: `rates.py`, `wide.py` and `sweep.py` were on my screen before I wrote my own, and I took the
tolerance for a double root from `rates.py`. So for c I rest on two exact solutions made without it: the root of a one
period loan, `e = -(pmt + fv) / pv`, and the two roots of the quadratic of two periods, both in 60 digits.

## 1. The diff against the spec and its rulings

Done as asked:

- P 1: the limit of `DPRODUCT`, `DSTDEV` and `DSTDEVP` in the module; rows for the four fewest arguments and for
  `calc-survey`; the test of a sheet that is no worksheet; `worth`'s comment; the empty branch taken out.
- Q 2 to Q 4: hours and minutes to 99, one past its range at most, seconds from 60 refused; `HOUR`, `MINUTE` and `SECOND`
  refuse a part past its range; no other reader takes a time.
- Q 1, Q 5 to Q 8: the comma is `#REF!`, 22 classes, the R1C1 style, the file name with no brackets, the spaces.
- Q 9, Q 10, R 3, R 4: rule 5, the refusal at 1 + rate at most 2E-7, the narrowing branch gone, a true rate tested on each
  side, the changed tests named in the commit.
- Q 11: one place at the end of `evaluate`.

Done and not in the note: a name or a table after `'[Book1.xlsx]Data'!` was `#REF!` and is refused. The stop report says so
and ruling R 1 accepts it. The draft does not say it (K3-1).

Asked and not done: nothing. The two sentences of `docs/calculation.md` on the R1C1 style are old, and are part 4's.

## 2. The logs

- The counts, the gate (eight PASS and privacy's), the tests (608, 153, 31 on both targets), the budget, the 39, the older
  case files, the size and the controls are all there. There are 93 lines of changed rules, each as expected.
- Weak: the R1C1 set has one own cell, C5, no sheet before a text, and asks only for the place and size of the area. My set
  has other own cells, sheets, and sums. The 39 hold no call that P4 changes, so they show only that nothing else moved.
- 16 changes of my own, each with the whole `emend-calc` library suite. 7 failed a test. 9 did not (K2-6, K3-2).

## 3. The report's numbers

All 29 sha256 of files that I was given are right. The figures of the tables and the cited lines agree with `run.log`,
`score-r.txt`, `rate-rules.txt` and `first-score.txt`. 664 is 762 less 98. The example `-0.862140942719905` is right for the
guess -0.9981353420693326. The exceptions are K2-1, K2-4, K3-3 and K3-4.

## Ruling R 7

**a. Time texts: 97600 calls scored, 0 not held.** 24400 texts, each in the four functions: every hour and minute from 0 to
99, AM and PM, seconds past 59, five forms of date before them, dates that do not exist. 196 calls more on 49 malformed
texts, read by eye: none gives a wrong number.

**b. R1C1 texts: 40000 forms, 0 not held**, each against the A1 reference it means, from seven fixed own cells, corners among
them, and random ones: rows, columns, ranges of two kinds, six sheets, 21999 off the sheet or on a sheet not held. 20000
malformed texts: 19856 `#REF!`, 144 refused, none read as a reference. My first run showed differences. All came from my side:
`COUNT` ignores an error, and the test `Grid` tells `data` from `Data`. I took that sheet out, so the case of a sheet's name
is not tried here.

**c. `RATE`: 81000 calls, 64081 rates given.**

- No rate with 1 + rate at most 2E-7 was given.
- Each rate given at -0.5 or below has a root within 1E-7, but for 148, all of one period. In each the small amount is at most
  1.4E-10 of the others, inside the stated limit. The worst is 1.7E-4 off.
- Refused roots: those at 1 + rate at most 2E-7 and double roots, as stated, and two kinds not stated (K2-2).
- Runs that never settle were refused before P4 too. I did not judge them.

**d. A 0 with a sign: 198231 calls, 0 found**, 20283 of them a plain 0. All 243 functions with 500 calls each, 60000 nested
calls, and the operators over pairs. In 19999 calls a cell of -0 in place of a cell of 0 changed no result. Through
`recalculate`, 24 formulas in a workbook of my own, with A1 set to 0 and to -0: no result is written as -0.

The bits are the same on i686 and x86_64 in all five of my large sets.

## Kind 1

None.

## Kind 2

**K2-1. The report gives a sha256 for this file before it existed.** Its table lists `independent-check.md` as
45fc7ab7...7c8a870. I had not written it, so the number has no primary. It must be made from the final file.

**K2-2. `RATE` refuses true roots that the limits do not name.** The report and `financial.rs` name a double root, "where the
function touches 0 and does not cross". Two more kinds are refused, with 1 + rate far above 2E-7:

- Two distinct roots up to about 1E-7 apart. The function crosses 0 twice between the two ends, so they have one sign.
  `RATE(2,-600.0000347749481,900.0001043248444,700.0000347749481,0,-0.6667)` settles at -0.6666667061034752 and is
  refused. Its roots are -0.6666667045648 and -0.6666666674074. My set had 2058 such refusals, 1309 of them with
  roots more than 1E-8 apart.
- A single root where an amount is lost. The report says only that a wrong rate can be given there.
  `RATE(1,6.767650188704712,-1.6974602201137456E-08,-6.767650182471437,0,-0.846462713233505)` settles at
  -0.6327882209277785, 8.0E-8 from its root, and is refused.

**K2-3. Above -0.5 the same fault stands, and the module does not say so.** Its text puts the lost amount under "`RATE` at -0.5
or below". `RATE(1,782342.4807041663,-5.459894911324844E-10,-782342.4807041655,0,0.4757717898047935)` gives
0.1424384564714602; the root is 0.4925328527812386. In a set made to cancel, 665 of 11859 rates have no root within 1E-7.
Ruling Q 9 leaves these as they were, so it is no fault of P4. But it is a wrong number and a larger one than any at -0.5 or
below, where the check now holds the error to 1.7E-4 in my sets. It should be a stated limit and go to part 4's list.

**K2-4. "About 1E-9 of the others or less" is not true by P1's measure.** The report's table counts by that measure too, 1E-6 of
1 + rate. `RATE(1,2792.3794839404527,-4790.503488709629,-2792.3777001464114,0,-0.9999993488909893)` gives
-0.9999996276747803. What two amounts leave is 3.7E-7 of the largest, and 1 + rate is 9.5E-5 of itself off. The rate is right
to 3.5E-11, so the harm is small. The message of e9e92f1 named this limit, "can be far from it as a part of 1 + rate". The
module and the report no longer do.

**K2-5. Some R1C1 texts are `#REF!` where the A1 reader reads the same reference.** From H2:

| A1 text | Gives | R1C1 text | Gives |
|---|---|---|---|
| `(A1:A3)` | read | `(R1C1:R3C1)` | `#REF!` |
| `A1 : A3` | read | `R1C1 : R3C1` | `#REF!` |
| `A1:A2:A3` | read | `R1C1:R2C1:R3C1` | `#REF!` |
| `Data!A1:Data!A3` | read | `Data!R1C1:Data!R3C1` | `#REF!` |

The note says any other text is `#REF!`, and tests hold the parentheses and the three references. But no answer of Excel is
held for them, they have no `[C]` in `r1c1.rs`, and neither the report's limits nor the stop report's tagged cases name them.
If Excel reads one, this is a wrong value and not a refusal. They need tagged cases for part 4.

**K2-6. Rules that no test holds.** Each change below leaves the `emend-calc` library suite passing:

- `NEAR` from -0.5 to -0.6. The driver's row tries -0.8 only.
- The joined terms of type 0 written `future * r - payment`. The module says the terms that cancel are joined first, and this
  form does not do so. It changes 5 answers of "wide" and 5 of mine, each from a rate to a refusal.
- The end of a quoted sheet's name in `r1c1.rs`, found from the left and not the right: no test has a name with `'!` in it.
- A caller that does not know its sheets and a text `Book1.xlsx!A1`: `!= Some(true)` changed to `== Some(false)`.

## Kind 3

- K3-1. The report does not say that a name after `'[Book1.xlsx]Data'!` was `#REF!` and is now refused.
- K3-2. Five more changes pass the suite, at edges that hardly matter: `<` for `<=` at 2E-7, `>=` for `>` at -0.5, strict signs
  in `crosses`, and two conditions on a range of sheets in `reference_form`.
- K3-3. Of the 664 texts of the third row of the report's first scores, 12 also have a bracket after no form: the logged scorer
  leaves 652 on the old code. The row's words fit them only in part.
- K3-4. "A fault of the trial" has no log behind it. Its source is `stop-report.md` alone.
- K3-5. The report gives the guess of its `RATE` example as `g` near -0.998. With -0.998 itself the answer is
  -0.862083539779518. The full guess would let a reader repeat it.
- K3-6. `TIMEVALUE("2020-02-30 10:30")` is `#VALUE!`, and `HOUR` of the same text is refused.
- K3-7. An edit that sets a cell to -0 writes `<v>-0</v>`. It is the caller's own value and no result, so ruling Q 11 does not
  reach it.
- K3-8. `RATE(1,34.9,-34.9,0,1,g)` has every rate as a root, and gives back its guess.
- K3-9. The heading "Choices for part 4 and P5" runs into the next heading with no blank line between.
