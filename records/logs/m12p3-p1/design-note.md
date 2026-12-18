# specs/0070 P1 design note: the eight financial functions

The phase is `specs/0070-calc-functions-fifth-set.md`, "Financial (P1)",
under planning's brief for part 3 P1. It covers `PV`, `FV`, `NPV`, `IRR`,
`RATE`, `NPER`, `IPMT` and `PPMT`. Line numbers are at 80a6af9, P1's
carry. Paths are under `crates/emend-calc/src` unless named otherwise.

Marks:
- [D] Microsoft's documentation of the function states the rule.
- [P] PMT's rule since 0.3.0 (eval/numeric.rs module doc, specs/0064 and
  specs/0066 rulings G 2 and J 7), shared here.
- [C] a named choice: stated by a test, given a tagged case in P3,
  decided by part 4's Excel values.

No function code is written before planning's word.

## Argument limits and registration

| Function | Limits | `Function` variant |
|---|---|---|
| PV(rate, nper, pmt, [fv], [type]) | 3-5 | `Pv` |
| FV(rate, nper, pmt, [pv], [type]) | 3-5 | `Fv` |
| NPV(rate, value1, ...) | 2-255 | `Npv` |
| IRR(values, [guess]) | 1-2 | `Irr` |
| RATE(nper, pmt, pv, [fv], [type], [guess]) | 3-6 | `Rate` |
| NPER(rate, pmt, pv, [fv], [type]) | 3-5 | `Nper` |
| IPMT(rate, per, nper, pv, [fv], [type]) | 4-6 | `Ipmt` |
| PPMT(rate, per, nper, pv, [fv], [type]) | 4-6 | `Ppmt` |

The limits are Microsoft's [D].
- Each is appended to `FUNCTIONS` (eval/functions.rs 118), taking it from
  128 to 136.
- The eight live in a new module, `eval/financial.rs`, with its own
  tests in `eval/financial/tests.rs`. The dispatch at eval/functions.rs
  695-696 gains them.
- `IRR`'s first argument is an array place: `Function::Irr => i == 0` in
  `as_array` (eval.rs 1207). The other seven read every argument as one
  value; `NPV`'s values are read as `SUM` reads its arguments (below).
- No new refusal class: the count of classes stays 19.

## The code shared with PMT

`PMT` (eval/numeric.rs 73-106) has three pieces. Each moves into
`financial.rs` as a function, and `PMT` calls them. Its arithmetic,
operation by operation, does not change, so it gives the same bits.
`PMT`'s five tests (eval/numeric/tests.rs 40-121)
do not change, and they must pass as they are.

1. The reader: each argument is one value (`scalar`), read as
   arithmetic reads it (`number`, a date text included). The first
   argument's error comes first, and it is the result. An argument
   written empty reads as 0 [P].
2. The type: 0 when it reads as 0, and 1 otherwise [P, its choice 2].
3. The growth: with `s = (1 + rate)^-nper`, both `s` and `s - 1` are
   computed as `exp(-nper * ln_1p(rate))` and `exp_m1` of the same
   [P, specs/0066 ruling G 2].

Rules all five of PV, FV, NPER, IPMT and PPMT share with PMT:
- A rate of -1 or below is `#NUM!` [P, specs/0066 ruling J 7: Excel's
  values for PMT(-1,...) and PMT(-2,...)].
- A result that is not a finite number is `#NUM!` (`Value::number`)
  [P, its choice 1].

### Sign and type conventions [D]

The documentation of `PV` states these conventions, and they are PMT's:
- money paid out is negative and money received is positive;
- `type` 0 (the default) pays at each period's end, and 1 at its start;
- every function solves one equation, Microsoft's (`PV`'s documentation):

  pv * (1 + rate)^nper + pmt * (1 + rate * type) * ((1 + rate)^nper - 1)
  / rate + fv = 0, for rate not 0;

  pv + pmt * nper + fv = 0, for rate 0.

The forms below are that equation divided by the growth `(1 + rate)^nper`
where that keeps the numbers finite. With `s = (1 + rate)^-nper` and
`k = 1 + rate * type`, the equation for rate not 0 is

  pv + pmt * k * (1 - s) / rate + fv * s = 0.   (E)

## PV and FV

- `PV`: pv = -(pmt * k * (1 - s) / rate + fv * s); at rate 0,
  -(pmt * nper + fv) [D, the equation].
- `FV`: fv = -(pv * g + pmt * k * (g - 1) / rate), with `g =
  (1 + rate)^nper` and `g - 1` as `exp_m1(nper * ln_1p(rate))`; at rate
  0, -(pv + pmt * nper) [D, the equation]. FV cannot be divided by the
  growth: its value grows with it. A growth that overflows gives `#NUM!`.
- nper 0 gives PV = -fv and FV = -pv. A negative or fractional nper is
  taken as given, since the equation holds for it [C].
- Errors: an argument's error; a rate of -1 or below; a result that is
  not finite.

## NPER

The equation solved for nper.
- At rate 0: nper = -(pv + fv) / pmt. A pmt of 0 is `#NUM!` [C: no
  number of periods solves it, or every number does].
- Otherwise, with `a = pmt * k / rate`, the equation is
  `(pv + a) * g = a - fv`. So nper = ln((a - fv) / (pv + a)) /
  ln_1p(rate).
- `#NUM!` where no nper solves the equation [the spec; D for the error]:
  - `pv + a` is 0;
  - `(a - fv) / (pv + a)` is 0 or below;
  - the quotient, its logarithm or the result is not finite;
  - the rate is -1 or below.
- A negative result is given as it is (paying a loan already over) [C].
- pmt 0 and rate not 0 is not an error in itself: nper =
  ln(-fv / pv) / ln_1p(rate) when that is defined.

## IPMT and PPMT

`per` must be from 1 to `nper` inclusive, and outside that is `#NUM!`
[D]. A fractional `per` inside the range is used as it is, with no
rounding [C]. `pmt` is PMT's value for the same rate, nper, pv, fv and
type, worked by PMT's code. With `B(j)` = FV(rate, j, pmt, pv, type)
from the code above:
- `IPMT`, type 0: rate * B(per - 1). For per 1 that is -pv * rate [C:
  the balance before payment `per`, carried one period].
- `IPMT`, type 1: 0 for per 1 [C: the first payment is at time 0, so
  no interest has accrued]. For per above 1: rate * (B(per - 2) - pmt),
  that is, the interest on the balance after the payment at the start
  of the period before.
- `PPMT` = pmt - IPMT, worked from the same pmt and IPMT [D: the
  principal part of the payment].
- At rate 0: IPMT is 0 and PPMT is pmt.
- Errors: an argument's error; a per outside 1 to nper; PMT's errors,
  nper 0 among them; a result that is not finite.
- The identity PPMT + IPMT = PMT holds to within one rounding of the
  subtraction; the tests check it to a relative 1e-15.

## NPV

NPV(rate, value1, ...) = sum over i from 1 of value_i / (1 + rate)^i,
the values in the order they are taken [D: from period 1, at each
period's end].
- The rate is one value, read as arithmetic reads it.
- The values are read by `SUM`'s reader (aggregate.rs 248, `numbers`),
  in argument order, an area row by row:
  - in an area, a number is taken; a text, a logical and an empty cell
    are skipped; an error is the result [the spec; C where Microsoft's
    text says an error in an area is ignored];
  - a value written as an argument is taken when it is a number, a
    logical or a text that reads as a number; any other text is
    `#VALUE!`; an error is the result [C: Microsoft's text says such
    values are ignored, and SUM's reading is the one the evaluator
    already holds];
  - a value is counted by the place it is taken at, so a skipped cell
    takes no period [D].
- The discount for rate above -1 is `exp(-i * ln_1p(rate))`. For a rate
  below -1, it is `(1 + rate).powf(-i)`, sign and all.
- A rate of exactly -1 is `#DIV/0!` [C].
- No value taken gives 0 [C].
- A sum that is not finite is `#NUM!` [P, choice 1].

## IRR

IRR(values, guess) is the rate r at which sum over i from 0 of
value_i / (1 + r)^i is 0. That is, NPV(r, values) is 0 for the values
counted from period 1, since dividing by 1 + r does not move the root.
- `values` is an array place: an area, a name or a table reference.
  `{...}` is refused as `array` (eval.rs 1132), and any other
  expression as `array_argument` [specs/0063 ruling I]. A single value
  is an array of one.
- The values are read as `NPV` reads an area: numbers taken; text,
  logicals and empty cells skipped [D]; an error is the result [C].
  The numbers taken are kept in a list for the iteration, as `LARGE`
  keeps its numbers.
- At least one positive and one negative value, or `#NUM!` [D].
- `guess` is one value, read as arithmetic reads it. Not given, it is
  0.1 [D]. Written empty, it reads as 0, as any argument written empty
  does [C]. A guess of -1 or below is `#NUM!` [C].

### The method [C, for the method; D, for the 20 and the tolerance]

Newton's method on f(r) = sum v_i * d_i, with `d_i = exp(-i *
ln_1p(r))` and f'(r) = sum -i * v_i * d_i / (1 + r). Starting at
`guess`:
1. Each step works f and f' over the list, then the step is
   `delta = f / f'` and the next rate is `r - delta`.
2. A step whose f' is 0 or not finite, or whose f, delta or next rate
   is not finite, ends the run with `#NUM!`. A next rate of -1 or below
   ends it the same way.
3. The run settles at the first step where |delta| <= 1e-7. That is
   Microsoft's "accurate within 0.00001 percent", taken as an absolute
   change in the rate.
4. After settling, the run takes up to 3 more steps. They stop early
   once |delta| is 0 or no smaller than the step before. The rate
   given is the last one reached. Settling ends at a step size near
   1e-7, which leaves a result good to only about 7 digits. Newton's
   convergence makes the next step's error about the square of the
   last one, so these 3 steps carry the rate to the last bit.
5. A run that has not settled after 20 steps is `#NUM!` [D: "after 20
   tries"].

So a run costs at most 23 passes over the list, whatever the guess.

What a run that does not settle gives: `#NUM!`, the same for a run cut
by step 2.

### Where it can reach another root than Excel's [C]

Values whose sign changes more than once can have more than one root.
Newton's method from a guess settles on a root in that guess's basin.
If Excel's method is not Newton's from the same guess, it can settle on
another root, or settle where this one gives `#NUM!`, or the other way.

Excel's method is not documented beyond the 20 tries and the tolerance.
P3 gives such inputs tagged cases:
- two sign changes, with the default guess and with a guess near each
  root;
- a flat start, where f' is near 0 at the guess.

Where the values change sign once, there is one root above -1, and the
method settles on it from a guess in its basin.

## RATE

RATE(nper, pmt, pv, fv, type, guess) is the rate solving the equation.
- Newton's method on (E): the equation divided by the growth, h(r) =
  pv + pmt * k * (1 - s) / r + fv * s, with its derivative.
  - h is used, not the equation itself, so that a large nper does not
    overflow. Above -1 it has the same roots.
  - At r = 0, h(0) = pv + pmt * nper + fv.
  - Its derivative there is pmt * (type * nper - nper * (nper + 1) / 2)
    - nper * fv, from the first term of the series for (1 - s) / r.
  - Near 0, (1 - s) is worked as -exp_m1(-nper * ln_1p(r)), as PMT
    works it.
- The guess is read as IRR's: 0.1 when not given [D], 0 when written
  empty [C], and -1 or below is `#NUM!` [C].
- The stop is IRR's: settled at |delta| <= 1e-7 within 20 steps [D:
  "do not converge to within 0.0000001 after 20 iterations"], then up
  to 3 more steps, and `#NUM!` when unsettled [D]. That is at most 23
  steps.
- nper of 0 or below is `#NUM!` [C]. A fractional nper is taken as
  given.
- Another root: the equation can have two roots, for example with fv
  and pv of the same sign. That is named as for IRR and given a tagged
  case [C].
- Errors: an argument's error; nper of 0 or below; a guess of -1 or
  below; a run that does not settle or is cut by a non-finite value,
  `#NUM!`.

## Overflow and the edges

- A rate of -1: PV, FV, NPER, IPMT and PPMT give `#NUM!` [P]; NPV gives
  `#DIV/0!` [C]; IRR and RATE never reach it, since a step to -1 or
  below is `#NUM!`.
- 1E308 in each number argument, where the result overflows, is `#NUM!`,
  never an infinity or NaN written [P, choice 1].
  - rate 1E308: ln_1p is about 709.2, so s is 0 for nper of 2 or more.
    PV is then -pmt * k / rate, finite, or `#NUM!` where k overflows
    with type 1.
  - nper 1E308: s is 0 for a rate above 0, so PV is finite. In FV, g
    overflows to `#NUM!`. In RATE, h(r) has s = 0 and stays finite. For
    NPER the argument is not a count.
  - pmt, pv or fv 1E308: the products overflow to `#NUM!` where the
    result does.
  - per 1E308: outside 1 to nper, so `#NUM!`.
  - guess 1E308: the first step's d_i underflows to 0 for i of 1 or
    more, f' is 0, and the result is `#NUM!` in at most one step.
- No argument makes a function walk or allocate by its size. A nper or
  per of any size is one value in a closed form. IRR and RATE take at
  most 23 steps. IRR's list and NPV's walk are the areas' cells in use,
  as `SUM` walks them.

## Refusal classes

None new. The ones that can be reached:
- `array` and `array_argument`: IRR's values;
- `date_text_not_read` and `today_not_given`: a date text in any number
  argument, through `number`;
- the classes an area's reading already gives: `name`, `table` and
  `cell_refused`.

## Tests, on the host and i686-unknown-linux-musl

Each function is checked against values worked by the closed form,
written in the test as the formula with its digits.
- PV, FV and NPER: both types; rate 0; fv given and not; nper 0 and
  fractional; each #NUM! of NPER; and NPER and PV each recovering the
  other's input (FV of PV's result is the fv).
- IPMT and PPMT:
  - per 1, a middle per and per = nper, with both types;
  - type 1's per 1 is 0;
  - per 0, per nper + 1 and a fractional per;
  - rate 0;
  - the identity PPMT + IPMT = PMT over a table of rates and pers;
  - the sum of PPMT over every per is -(pv + fv) for type 0.
- NPV:
  - written values; an area with a text, a logical, an empty cell and
    an error;
  - a written text, a logical and a number text;
  - rate -1 and a rate below -1;
  - no value.
- IRR:
  - values with one sign change against the root worked by hand;
  - NPV at the IRR is 0 to 1e-9 of the values' scale;
  - no positive value, and no negative value;
  - a guess;
  - two sign changes from two guesses;
  - an array literal (`array`) and an expression (`array_argument`);
  - a run that does not settle.
- RATE:
  - against PMT: RATE of PMT's result recovers the rate;
  - rate 0;
  - both types;
  - a guess;
  - nper 0;
  - a run that does not settle.
- Every function:
  - an error in each argument place, the first one given;
  - a rate of -1;
  - 1E308 in each number place;
  - a date text in a number place.
- The function count 136, by the test
  `the_functions_are_found_in_any_case_with_their_limits`.
- PMT's tests, unchanged and passing.

## The corpus

The counts over the 39 are P3's to check against the record, by the
spec. No corpus content is read for this note.
