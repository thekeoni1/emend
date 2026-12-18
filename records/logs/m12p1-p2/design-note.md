# specs/0068 P2 design note: math (16)

Implementing session, 2026-12-18. At HEAD ad0d005 (the carry commit of
ruling C 3, local). No P2 code written. Authority: specs/0068 at
be1e30b (sha256 8f786e51...), its "Math (P2)" section and ruling C 4 to
C 6. Paths are repo-relative.

## 0. Terms and what every function here shares

- "one-value place" and "arithmetic read" are as in P1's note
  (records/logs/m12p1-p1/design-note.md, section 0): `eval::scalar`
  then `eval::number`. A number; a boolean 1 or 0; an empty cell or a
  missing argument 0; a text that reads as a number or a date gives it;
  any other text `#VALUE!`; an error is itself.
- Every argument of the 16 but SUMSQ's is a one-value place read
  arithmetically, left to right; the first argument's error comes
  first (as MOD and ROUND do today, `functions::apply`).
- A result that is not finite is `#NUM!` (spec), by `Value::number`
  as everywhere.
- Refusals reachable by every function, not repeated per row:
  `argument_count`, `cell_refused`, and for a one-value place `area`
  (more than one cell, no own cell known), `name_area`,
  `date_text_not_read` and `today_not_given` (a text read as a date).
  SUMSQ adds `unbounded_area`.

## 1. ROUND's decimal and the three that share it (ruling C 5)

ROUND today is `functions::round(n, digits)` (crates/emend-calc/src/eval/functions.rs,
the function under "/// `ROUND(n, digits)`"):

1. digits truncated toward 0 and clamped to -400..400;
2. `format!("{:.14e}", n.abs())`: the number as its 15 significant
   digits, which is the decimal Excel shows; the mantissa's figures
   and the exponent are read from that text;
3. keep = exponent + 1 + digits figures stay; past 15 the number is
   returned unchanged; exactly 15 gives the 15-digit decimal itself;
   below 0 gives 0;
4. the kept figures as an integer, plus 1 when the next figure is 5 or
   more (half away from 0); the magnitude parsed back from
   `"{kept}e{scale}"` and given the number's sign.

P2 makes steps 1 to 4 one function with a rounding mode,
`decimal_round(n, digits, Mode)`, Mode one of HalfAway (ROUND, its
results unchanged and its tests the check), Up (ROUNDUP) and Down
(ROUNDDOWN, TRUNC). In step 4:

- HalfAway: as today.
- Up: plus 1 when any figure after the kept ones is not 0. With keep
  at or below 0 every figure is dropped, so the result is one unit of
  the place, 10^(-digits), with the sign: ROUNDUP(5,-2) is 100,
  ROUNDUP(0.004,2) is 0.01.
- Down: the kept figures alone; keep at or below 0 gives 0.

So all three read the same 15-digit decimal ROUND reads: ROUNDDOWN
(2.675,2) is 2.67 and ROUNDUP(2.675,2) is 2.68, and neither falls to the
binary neighbour 2.67499999999999982236431605997495353221893310546875.
Negative digits work as ROUND's do (ROUNDDOWN(1250,-2) is 1200).

## 2. Per function

| Fn | Args | Takes | Errors | Notes |
|---|---|---|---|---|
| ROUNDUP | 2 | n, digits; arithmetic read | each argument's error, n's first; `#NUM!` past the largest double (as ROUND) | away from 0, section 1 |
| ROUNDDOWN | 2 | as ROUNDUP | as ROUNDUP | toward 0, section 1 |
| TRUNC | 1-2 | n, digits (missing or written empty: 0) | as ROUNDUP | ROUNDDOWN with digits 0 by default |
| INT | 1 | n | its error | `floor` of the double: toward negative infinity, INT(-0.5) is -1 |
| CEILING | 2 | n, significance | each argument's error, n's first; `#NUM!` for n > 0 with significance < 0 | significance 0 gives 0 (spec); sign table below |
| FLOOR | 2 | n, significance | as CEILING; `#DIV/0!` for significance 0 with n not 0 (spec) | sign table below |
| MROUND | 2 | n, multiple | each argument's error; `#NUM!` when n and multiple differ in sign (spec) | multiple 0 gives 0; n 0 gives 0; half away from 0 |
| SQRT | 1 | n | its error; `#NUM!` for n < 0 | `sqrt` of the double |
| POWER | 2 | n, power | each argument's error, n's first; the `^` operator's errors: `0^0` `#NUM!`, 0 to a negative power `#DIV/0!`, a negative number to a power that is not whole `#NUM!` but where the power's reciprocal is an odd whole number, overflow `#NUM!` | by the operator's own code, `eval::arithmetic(Binary::Power, ..)` made `pub(crate)`, so POWER cannot drift from `^` (spec: "the errors the `^` operator gives") |
| EXP | 1 | n | its error; `#NUM!` on overflow (n above about 709.78) | `exp` |
| LN | 1 | n | its error; `#NUM!` for n <= 0 | `ln` |
| LOG | 1-2 | n, base (not given: 10) | each argument's error; `#NUM!` for n <= 0 or base <= 0; `#DIV/0!` for base 1 | base 10 by `log10`, base 2 by `log2`, others `ln(n) / ln(base)` (3.3) |
| LOG10 | 1 | n | its error; `#NUM!` for n <= 0 | `log10` |
| SIGN | 1 | n | its error | -1, 0 or 1 (0 for -0) |
| PI | 0 | - | - | `std::f64::consts::PI` |
| SUMSQ | 1-255 | as SUM (`aggregate::numbers`): an area's numbers alone, a written value by arithmetic read, a missing argument 0 | the first error in reading order | sum of squares, left to right; no number gives 0 |

### Pairs of signs (spec, ruling C 4)

n and the significance or multiple; "0" in a column means that value
is 0. Examples in brackets.

| n | s | CEILING(n, s) | FLOOR(n, s) | MROUND(n, s) |
|---|---|---|---|---|
| > 0 | > 0 | up, away from 0 (CEILING(2.5,1) 3) | down, toward 0 (FLOOR(2.5,1) 2) | nearest, half away (MROUND(2.5,1) 3) |
| < 0 | < 0 | away from 0 (CEILING(-2.5,-2) -4) | toward 0 (FLOOR(-2.5,-2) -2) | nearest, half away (MROUND(-2.5,-1) -3) |
| < 0 | > 0 | toward 0, up (CEILING(-2.5,2) -2) | away from 0, down (FLOOR(-2.5,2) -4) | `#NUM!` (spec) |
| > 0 | < 0 | `#NUM!` | `#NUM!` | `#NUM!` (spec) |
| 0 | any | 0 | 0 (s not 0); `#DIV/0!` for s 0 | 0 |
| any | 0 | 0 (spec) | `#DIV/0!` (spec; FLOOR(0,0) too, 3.4) | 0 |

The rows for n < 0 with s > 0 are Excel 2010 and later's legacy
CEILING and FLOOR (Microsoft's documentation of CEILING: a negative
number with a positive significance is rounded up, toward 0; of FLOOR:
rounded down, away from 0); Excel 2007 gave `#NUM!`. The row for
n > 0, s < 0 is `#NUM!` in the documentation of both.

How the multiple is found: q = n / s, then q is taken as its 15-digit
decimal (step 2 of section 1) before it is rounded up, down or to the
nearest, so CEILING(0.3,0.1) does not step from 2.9999999999999996 to
3 and back: q reads 3, the result is 3 * 0.1. The product is then
given as ROUND gives a result of 15 digits (the 15-digit decimal of
3 * 0.1, 0.3), so the result reads as Excel shows it. A choice (3.1).

## 3. Where LibreOffice and Excel are believed to differ, and choices

3.1 Near-whole quotients and products (CEILING, FLOOR, MROUND, INT).
LibreOffice rounds by its `approxFloor` and `approxCeil`, which snap a
value within a few units of the last place to the whole number;
Excel's exact rule is not documented. The 15-digit decimal of the
quotient is my choice; P3 holds cases at 0.3/0.1, 0.7/0.1 and 1.1/0.1.

3.2 MROUND at a binary half. Excel is reported to give MROUND(6.05,0.1)
6 and MROUND(7.05,0.1) 7.1, the doubles below and above the half;
with the quotient taken as its 15-digit decimal, emend-calc gives 6.1
and 7.1. I believe LibreOffice gives 6.1 (its own snapping), so this
is a likely place where LibreOffice and Excel differ; P3 records it and
part 4's Excel check decides.

3.3 LOG with a base that is not 10 or 2: ln(n) / ln(base) can miss a
whole result by one unit (LOG(125,5) may give 3.0000000000000004).
Excel's and LibreOffice's results at such points are unread; P3 holds
LOG(125,5), LOG(8,2) and LOG(1000).

3.4 FLOOR(0,0): the spec gives `#DIV/0!` for a zero significance; I
apply it for n 0 too. Unread; a P3 case.

3.5 ROUNDUP and ROUNDDOWN at a value whose double lies past its
15-digit decimal (ROUNDUP(0.1+0.2,1)): emend-calc reads 0.3 and gives
0.3; a reading of the double would give 0.4. I believe LibreOffice
gives 0.3 (it snaps); Excel unread. P3 case, part 4 case.

3.6 INT works on the double, not on its 15-digit decimal, so
INT(2.9999999999999996) is 2. LibreOffice's approxFloor would give 3.
A likely difference; P3 case.

3.7 LOG(8,) (a base written empty) is the number 0, so `#NUM!`, as a
missing argument is 0 to arithmetic everywhere; whether Excel takes it
as 10 is unread. TRUNC(n,) is TRUNC(n,0).

3.8 SIGN, SQRT, EXP, LN, LOG10, PI, SUMSQ and POWER: no difference
known; POWER inherits every choice of the `^` operator
(crates/emend-calc/src/eval.rs, "Choices where Excel's behaviour was
not certain").

## 4. Code placement, the table, the graph

- `eval/math.rs` (new, private): the 16. It calls
  `functions::decimal_round` (ROUND's code with its mode, section 1),
  `eval::arithmetic` for POWER, and `aggregate::numbers` for SUMSQ.
- `eval/functions.rs`: ROUND's `round` becomes `decimal_round` with a
  mode, ROUND calling it with HalfAway; FUNCTIONS grows 81 -> 97, 16
  variants; `apply` sends the 16 to `math::apply`.
- `eval.rs`: `arithmetic` becomes `pub(crate)`; no new array place (no
  argument of the 16 is read as an array: SUMSQ's are number places, as
  SUM's).
- The graph: unchanged; every argument is a precedent by default and
  none of the 16 is volatile.
- calc-survey: its output gains 16 x 8 = 128 lines for the 16, each 0
  on the corpus, as P1's 232 (ruling A 5).

## 5. Tests (both targets)

In `eval/math/tests.rs`, with the existing `Grid` helpers:

- each function over a number, a boolean, an empty cell, a numeric
  text, a date text, another text (`#VALUE!`) and an error, by
  reference and written;
- each error in section 2 and the order of two arguments' errors;
- the sign table of section 2, every cell of it, and the zero rows;
- ROUNDUP, ROUNDDOWN and TRUNC at 2.675 (2 digits), at negative
  digits, at keep 0 and below, at 15 digits and past them; ROUND's
  existing tests unchanged as the check of the shared code;
- the choices of section 3, each stated by a test, not proved (ruling
  A 6's form);
- refusals: `area` with no own cell, `date_text_not_read`,
  `argument_count` (the existing all-functions loop);
- PI at 0 arguments; SUMSQ over an area with texts, booleans and an
  error.

Constraints kept: emend-calc depends on emend alone, no `unsafe`, the
core untouched, no new dependency, no corpus content. The driver's
expected figures come from the latest record, each cited by path in a
comment (ruling C 6).
