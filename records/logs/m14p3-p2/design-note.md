# M14 part 3 P2: the design note (specs/0076)

Written at 473ecde. No code in the tree, no corpus run. The 11 financial
functions: `SLN`, `SYD`, `DB`, `DDB`, `EFFECT`, `NOMINAL`, `CUMIPMT`,
`CUMPRINC`, `ISPMT`, `MIRR`, `XNPV`.

In short: each function is one formula on P1's routines and none iterates.
`CUMIPMT` and `CUMPRINC` should use a closed form worked in pairs of doubles,
not the sum of `IPMT` and `PPMT`: over 6000 random loans every interest total
was the nearest double, where the sum's median error was 530 last bits. No new
refusal class; the core does not change. Microsoft's pages say little about
errors, so I also read the file format's standard, which says more and
contradicts the pages in two places. Ten ASKs are at the end.

Marks:

- [M] Microsoft's page of the function states it. The 11 pages, titled
  "<NAME> function", were read 2026-12-29 (`note-probe/pages/`, addresses in
  `sources.txt`).
- [E] ECMA-376 Part 1, 5th edition, December 2016, section 18.17.7, states it.
  Extract: `note-probe/ecma-the-11.txt`.
- [X] Excel gave it for another function, in our records.
- [C] a choice: a tagged case in P5, then part 4's Excel check.
- "LO": the pinned LibreOffice 25.2.3.2, over 236 fictional cases
  (`note-probe/lo/`). It writes `#VALUE!` for most errors, so it shows that a
  case is an error, not which one.

Where [M] and [E] differ I follow [M], the newer text, and say so.

## 1. The corpus

None of the 11 is called by a formula cell of the 39 workbooks. The survey
`records/calc-survey-2026-12-12-674f51a.md` names none of them, and its 207
calls under `function.other` are of names outside the tool's list, which holds
all 11 (`tools/ref-survey/src/functions.rs`). It does not count formulas of
defined names. So no corpus count should move, and one that does is news.

## 2. The routines

The trials are in `note-probe/num/`, built outside the tree from `precise.rs`
at 473ecde, with random draws, against 100-digit arithmetic. The outputs of the
host and i686 builds are the same bits. An error is in last bits of the true
result; "nearest" counts results that are the nearest double.

### CUMIPMT and CUMPRINC: 6000 loans

| Way | Nearest | Median | 99 percent | Largest |
|---|---|---|---|---|
| sum of `IPMT` | 942 | 530 | 4.5e61 | 2.6e256 |
| sum of `PPMT` | 1347 | 7.6 | 4.9e101 | wrong without limit |
| interest, closed form, doubles | 1518 | 1.8 | 2.3e7 | 1.7e9 |
| principal, closed form, doubles | 3183 | 0.46 | 1.97 | 14 |
| interest, closed form, pairs | 6000 | 0.25 | 0.497 | 0.5 |
| principal, closed form, pairs | 5998 | 0.24 | 0.494 | see below |

The sum fails because `IPMT` takes the balance as a difference of two grown
amounts, which cancel late in a long or dear loan. The closed form has no such
difference. With `g = 1 + rate`, `s` and `e` the periods, `m = e - s + 1`:

- principal: `-pv * g^(e - nper) * (1 - g^-m) / (1 - g^-nper) / (1 + rate *
  type)`;
- interest: `payment * m - principal`. This one does cancel when the rate is
  small, so it needs pairs;
- type 1: the payment of period 1 is all principal, so with `s` 1 the two
  formulas start at period 2 and the payment is added to the principal.

It also costs the same for any `nper`; the sum would take a step a period.

The two misses in pairs are true values of -1.7e-276 and -5.0e-319 that my
trial set to 0, since it cut the power below e^-600. The code will not have
that cut, and a row will hold it. `precise.rs` gains two methods of `Growth`,
the power and the power less 1 as a `Pair`; its present ones do not change.

The better digits are against the true value. Excel may sum in plain doubles
and show others (ASK 2).

### The others: 4000 cases each

| Function | Way | Nearest | Median | 99 percent | Largest |
|---|---|---|---|---|---|
| `DB` | loop over periods | 2306 | 0.40 | 7.9 | 53 |
| `DB` | `power` | 1457 | 0.79 | 12 | 27 |
| `DB` | `Growth` | 2414 | 0.38 | 1.75 | 2.9 |
| `DDB` | loop over periods | 2552 | 0.22 | 20 | 2.1e5 |
| `DDB` | `power` | 1934 | 0.61 | 37 | 5.8e5 |
| `DDB` | `Growth` | 2999 | 0.15 | 5.3 | 5.7e4 |
| `EFFECT` | `Growth` less 1 | 3401 | 0.26 | 0.97 | 5.5 |
| `EFFECT` | `power` - 1 | 80 | 38 | 3.5e10 | 4.1e12 |
| `NOMINAL` | `Growth` less 1 | 3257 | 0.29 | 1.0 | 1.6 |
| `NOMINAL` | `power` - 1 | 72 | 56 | 3.5e10 | 4.1e12 |
| `MIRR` | `Growth` less 1 | 1606 | 0.67 | 36 | 2.8e3 |
| `MIRR` | `power` - 1 | 674 | 1.9 | 62 | 2.5e3 |
| `XNPV` | `Growth` | 2200 | 0.45 | 18 | 3.7e3 |

I propose `Growth` in each. `DDB`'s largest error is in the last period before
the salvage, a difference of two near amounts: over the cost it is 1.2e-16.
`MIRR` near 0 and `XNPV` where flows cancel lose digits in their plain sums, as
`NPV` does; I leave that, as P1 did.

### Each function's source

| Function | Uses |
|---|---|
| `SLN`, `SYD`, `ISPMT` | `+ - * /` only |
| `DB` | `power` for the rate, `ROUND`'s `decimal_round` to 3 places, `Growth::at` |
| `DDB` | `Growth::at` |
| `EFFECT`, `NOMINAL` | `Growth::less_one` |
| `CUMIPMT`, `CUMPRINC` | the two new methods, `Pair` |
| `MIRR` | `Discounts` and `Growth`; `power` for a rate below -1 |
| `XNPV` | `Growth::at` |

## 3. The rules

For all 11: an argument that is one value is read as arithmetic reads it, an
error returned, the first argument's first; written empty it is 0; a text that
reads as no number is `#VALUE!` ([M] for `EFFECT`, `NOMINAL`, `XNPV`: "If
either argument is nonnumeric" and "If any argument is nonnumeric"). A result
that is not finite is `#NUM!`. A result of -0 is written 0. Logicals are ASK 3.

"Not truncated" below means that the value is used as given.

### SLN(cost, salvage, life)

`(cost - salvage) / life` [M]. Nothing truncated. A life of 0 is `#DIV/0!`, as
the spec says; the page states no error. A negative life is computed [C]; LO
does so.

### SYD(cost, salvage, life, per)

`(cost - salvage) * (life - per + 1) * 2 / (life * (life + 1))` [E]; the page
shows it as an image. Nothing truncated: a `per` or `life` that is not whole
goes into the formula [C], as LO does. Neither text states an error (ASK 5):

| Case | Proposed | LO |
|---|---|---|
| `life` 0 or below | `#NUM!` [C] | error at 0, computed below |
| `per` below 1, or above `life` | `#NUM!` [C] | computed |
| `salvage` above `cost`, negative amounts | computed [C] | computed |

### DB(cost, salvage, life, period, month)

Rate `1 - (salvage / cost)^(1 / life)`, "rounded to three decimal places" [M],
rounded as `ROUND` rounds: with a life of 1 the page's formula meets exact
halves such as 0.0005, which plain doubles can put on either side [C]. Period
1, `cost * rate * month / 12`; the last, the balance times `rate * (12 - month)
/ 12` [M]. Between them the balance is `cost * (1 - rate * month / 12) * (1 -
rate)^(period - 2)`, which is the page's sum of prior periods worked out.

A month not given is 12 [M]; written empty it is 0, so `#NUM!`. `period` and
`month` are truncated [C]; LO does so, and the prior periods can only be
counted whole. `life` is not truncated; the last period is the first one above
`life`.

| Case | Gives | Source |
|---|---|---|
| `cost`, `salvage`, `life` or `period` below 0 | `#NUM!` | [E] "cost, salvage, life, or period < 0" |
| `month` outside 1 to 12 | `#NUM!` | [E] "month is outside the range 1-12" |
| `cost` 0, or `life` 0 | `#DIV/0!` | [C] the division it is; LO an error |
| `period` 0 | `#NUM!` | [C] LO: 0 for 0.5, an error for 0 |
| `period` more than 1 above `life` | `#NUM!` | [C] LO an error |
| the period after `life`, month 12 | 0 | the formula; LO 0 |
| `salvage` above `cost` | computed, negative | [C] LO an error; ASK 6 |
| `salvage` 0 | rate 1: the rest falls in period 2 | the formula |

A rate of 1 has no logarithm, so the code takes that balance by itself.

### DDB(cost, salvage, life, period, factor)

`Min((cost - prior) * (factor / life), (cost - salvage - prior))` [M]. The
closed form: the balance is `cost * (1 - factor / life)^(period - 1)`, and the
result the smaller of the balance times the rate and the balance less the
salvage, and at least 0. Once the balance would pass the salvage all later
periods are 0. With `factor / life` of 1 or more, period 1 gives `cost -
salvage` or the cost times the rate if smaller, and later periods 0.

A factor not given is 2 [M]; written empty it is 0, so `#NUM!`. The page: "All
five arguments must be positive numbers", and the salvage "can be 0".

| Case | Gives | Source |
|---|---|---|
| `salvage` below 0; `life`, `period` or `factor` 0 or below | `#NUM!` | [E], [M] without naming the error |
| `cost` below 0 | `#NUM!` | [E], in a garbled line, "cost life <= 0" |
| `cost` 0 | `#NUM!` | [M] "must be positive", [E]; LO 0 with salvage 0 |
| `period` above `life` | `#NUM!` | [C] LO an error |
| `period` between 0 and 1 | `#NUM!` | [C] LO an error |
| `period` 1.5 | the closed form at 1.5 | [C] LO the same, 429.325...; ASK 4 |
| `salvage` above `cost` | 0 | [C] the spec's "never below the salvage"; LO an error; ASK 6 |

Nothing truncated.

### EFFECT(nominal, npery) and NOMINAL(effect, npery)

`(1 + nominal / npery)^npery - 1`, and its inverse `npery * ((1 +
effect)^(1 / npery) - 1)` [E]; images on the pages. "Npery is truncated to an
integer" [M]. The rate not truncated. `#NUM!` "If nominal_rate <= 0 or if npery
< 1", and the same for `effect_rate` [M]. LO gives 0 for `EFFECT(0,4)`; the page
decides. For an `npery` of 1E300 LO gives 0 and we give the limit, 0.10517...
for a rate of 0.1.

### CUMIPMT and CUMPRINC(rate, nper, pv, start, end, type)

The closed form of section 2.

| Case | Gives | Source |
|---|---|---|
| `rate`, `nper` or `pv` 0 or below | `#NUM!` | [M] |
| `start` or `end` below 1, `start` above `end` | `#NUM!` | [M] |
| `type` "any number other than 0 or 1" | `#NUM!` | [M]; so 0.5 and 1.5 too |
| `end` above `nper` | `#NUM!` | [C] as `IPMT`'s `per`; LO an error |
| `nper` truncated | | [E] "truncated to integer"; LO keeps 3.9 |
| `start` and `end` truncated | | [C] LO does so; both texts silent |

[E] also truncates `type`, so that 0.5 would be 0; the page's sentence and LO
say it is an error. The limits are read after truncation: `nper` 0.5 is 0, so
`#NUM!`. An empty `type` is 0, though LO refuses it.

### ISPMT(rate, per, nper, pv)

`pv * rate * (per - nper) / nper`. Neither text states the formula. This one
gives both [E]'s examples (-64814.81, -533333.33), LO's values, and 0 at `per`
= `nper`, as the page's "counts each period beginning with zero" needs. Nothing
truncated: a `per` or `nper` that is not whole goes into the formula [C], as LO
does. `nper` 0 is `#DIV/0!`, the division it is, as in `NPER` [C]; LO `#NUM!`.
A `per` outside 1 to `nper` is computed (ASK 5).

### MIRR(values, finance_rate, reinvest_rate)

`((-NPV(rrate, positives) * (1 + rrate)^n) / (NPV(frate, negatives) * (1 +
frate)))^(1 / (n - 1)) - 1` [E], each value keeping its place among the `n`
numbers. `values` is read as `IRR` reads it: numbers of an area taken, texts,
logicals and empty cells skipped, zeros counted [M]; an error in an area
`#VALUE!` [X, irr-14], one written there returned. Nothing truncated.

| Case | Gives | Source |
|---|---|---|
| no positive or no negative value | `#DIV/0!` | [M] |
| a rate of -1 | `#DIV/0!` | [C] our `NPV` at -1; LO: a value for `frate`, `#NUM!` for `rrate` |
| a rate below -1 | the formula; `#NUM!` where the root is not real | [C] as `PV`, `FV` and `NPV` [X, ruling K 10 of specs/0071]; LO computes |

### XNPV(rate, values, dates)

The sum of `P_i / (1 + rate)^((d_i - d_1) / 365)` [E]; "365-day year" [M]. The
days are whole, so their difference is exact. "Numbers in dates are truncated
to integers" [M], read by the crate's whole-day rule (`dates.rs`: to the
millisecond, then its day). The workbook's date system gives the last valid
day.

`values` and `dates` are array places, walked by place as `SLOPE`'s two are, so
a row pairs with a column. Order of tests: errors of the arguments, the count,
the rate, the dates.

| Case | Gives | Source |
|---|---|---|
| different numbers of values | `#NUM!` | [M] (`SLOPE` gives `#N/A`) |
| a date below 0 or past the last | `#VALUE!` | [M]; [E] says `#NUM!` |
| a date before the first | `#NUM!` | [M]; LO computes |
| `rate` 0 or below | `#NUM!` | [E]; the page silent; LO computes above -1 (ASK 7) |
| a text, a logical or an empty cell in either area | `#VALUE!` | [M] "any argument is nonnumeric"; ASK 8 |
| an error in an area | that error | [C] as `NPV`; not `IRR`'s `#VALUE!` |
| no positive or no negative value, or one pair | computed | [M] "must contain", no error named; ASK 9 |

## 4. The examples

All the pages' and the standard's examples that my trial covers come out to the
digits printed: `DB` periods 1 to 7, `DDB`'s five, `EFFECT`, `NOMINAL`, `MIRR`'s
three and `XNPV` (`num/pages-examples.txt`). `SLN`, `SYD`, `ISPMT`, `CUMIPMT` and
`CUMPRINC` were not in that list; LO gives their examples by the formulas above,
and the tests will hold them.

## 5. The code, and its readers

| Changed | Its readers | After |
|---|---|---|
| `FUNCTIONS` (219 to 230), `find` | `eval::call`; `reference_or_literal`; `graph`'s walk and `function_name`; `functions::known`; `calc-survey` | 11 entries more, 8 lines more a name in the tool |
| `known` | `recalc::classify` | a cell calling one of the 11 is evaluated, where it was kept as `other_function` |
| the array places in `eval.rs` | `eval::call` | `MIRR`'s first; `XNPV`'s second and third. Arithmetic over an area there is refused as `array_argument` |
| `financial::irr`'s reading of values | `IRR` | a function of its own, read by `MIRR` too; no value moves |
| `numeric::pairs`' walk by place | `SLOPE` and the paired functions | the walk is shared with `XNPV`, which tests each pair itself; no value moves |
| `functions::decimal_round`, `dates::whole_day` | their present ones | unchanged, read by `DB` and `XNPV` |
| `Growth` | the financial functions | two methods more |

Argument counts: `SLN` 3; `SYD` 4; `DB` and `DDB` 4 to 5; `EFFECT` and
`NOMINAL` 2; `CUMIPMT` and `CUMPRINC` 6; `ISPMT` 4; `MIRR` 3; `XNPV` 3. The 11
go in a new file, `eval/finance_more.rs`, since `financial.rs` holds the eight.
No function departs from the rules of the 219 by its nature; `XNPV`'s strict
reading of cells is the one difference, and the page asks for it. The documents'
figures stay until part 4.

## 6. The tests

On both targets, in the evaluator: every example of both texts to the digits
printed; every line of section 3's tables, at the limit and one step to each
side; every argument truncated and every one not; results of exactly 0
(`CUMIPMT` of period 1 at type 1, `ISPMT` at `per` = `nper`, `DDB` past the
salvage); amounts at both ends of the doubles; one checksum over a generated
list for all 11; the nearest double for the two cumulative functions, from
100-digit values; the whole loan's principal is `-pv`; the array places; the
argument counts; the first error in argument order.

Of `recalculate`: each of the 11 computed and written, and each fed by an edit
in every argument and in a cell inside an area.

That older behaviour does not move is shown by the present tests of `IRR`,
`SLOPE` and their like, the corpus counts, and the five older case files `0068`
to `0075` at e7eda0b and at the code commit, where the only moves are P1's.

The driver changes each rule in a copy and shows its test fail on both targets,
with ruling I 3's two rows (`m.0 == 1.0`, `square.0 == m`). All rows are tried
before the dry run, and the stop report lists every branch with its test.

## 7. For P5

Differences from LO to expect: `#VALUE!` for our `#NUM!`; `EFFECT(0,4)`;
`EFFECT` and `NOMINAL` at a huge count; `SYD` outside its periods; `CUMIPMT`
with `nper` 3.9 or an empty type; `MIRR` at -1 and with an error in its area;
`XNPV` at a rate of 0 or below, with a date before the first, with cells that
are no number, and with one pair; logicals in ASK 3's five.

## 8. ASKs

No primary I have answers these.

1. The standard as a source. May [E] stand as "stated" where Microsoft's page is
   silent? Rules that rest on it alone: `DB`'s errors, part of `DDB`'s, `nper`
   truncated, `XNPV`'s rate. It dates from 2016 and describes what Excel should
   do. I propose yes, each with a case for Excel in part 4.
2. The closed form in pairs for `CUMIPMT` and `CUMPRINC`, though Excel may show
   other last digits. I propose it.
3. A logical in `EFFECT`, `NOMINAL`, `CUMIPMT`, `CUMPRINC` and `XNPV`'s rate.
   Excel gave `#VALUE!` for one in `EDATE`, `EOMONTH`, `NETWORKDAYS`, `MROUND`,
   `WEEKNUM`, `YEARFRAC` and `WORKDAY`. That these five behave alike is my
   inference, not a reading. I propose `#VALUE!` for them and arithmetic's 1 and
   0 for the other six.
4. Periods that are not whole: used as given in `SYD`, `DDB` and `ISPMT`,
   truncated in `DB`, `CUMIPMT` and `CUMPRINC`. I propose this, which is LO's.
5. Periods out of range where no error is stated: `#NUM!` in `SYD`, computed in
   `ISPMT`, whose page numbers periods from 0 and from 1 at once. I propose this;
   the other way is to compute both, as LO does.
6. A salvage above the cost: `DB` computed (negative), `DDB` 0. I propose this;
   the other way is `#NUM!` in both, as LO refuses both.
7. `XNPV` at a rate of 0 or below: `#NUM!` by the standard, where the page is
   silent and LO computes. I propose the standard.
8. `XNPV` with an empty cell in an area: `#VALUE!`, with texts and logicals, or
   the pair skipped? I propose `#VALUE!`: a pair dropped silently changes money.
9. `XNPV` without both a positive and a negative value: computed, or `#NUM!` as
   in `IRR`? I propose computed, since no error is named.
10. `MIRR` at a rate of -1 or below: the formula, as `NPV` does, or `#NUM!`? I
    propose the formula.
