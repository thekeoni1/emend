# The callers of the routines of `eval/precise.rs` that specs/0076 P1 added, and what keeps each to what the routine takes

At ffe764a (rulings B 3, C 6, E 2, F and H). Question 4 of each independent check covers the older routines too.

| Routine, and what it takes | Caller | What keeps it |
|---|---|---|
| `exp`: any finite number | `EXP`; `^` for `(-8)^(1/3)` | a value read is finite; the product r ln(-l), r at most 1 in size |
| `ln`, `log10`: above 0 | `LN`, `LOG10` | n <= 0 is #NUM! before |
| `ln`, `log2`, `log10`: above 0 | `LOG` | n <= 0 or base <= 0 is #NUM! before, and base 1 is #DIV/0! |
| `ln` | `^` for `(-8)^(1/3)` | the branch l < 0, of -l |
| `ln`, whose document names the infinite case | `NPER`'s quotient | not above 0, or no number, is #NUM! before; an infinite one gives no number, so #NUM!, as in 0.4.0 |
| `power`: any two finite numbers | `POWER`, `^`; `PV`, `FV`, `NPV` at a rate of -1 or below | 0, 1 and numbers below 0 have branches of their own |
| `Growth::new`: a finite rate above -1 | `NPER` | rate <= -1 is #NUM! before |
| `Growth::new` | `PV`, `FV`, `PMT`, `IPMT`, `PPMT`, and `RATE` by `equation` | `growth_less_one`'s branch rate > -1; `equation` has no numbers at -1 or below |
| `Discounts::new`: a finite rate above -1 | `NPV` | made only where rate > -1 |
| `Discounts::new` | `IRR` by `discounted` | no numbers at -1 or below |
| `logarithm`: a finite number above 0 | `ln`, `log10`, `log2` | their callers, as above; `NPER`'s infinite quotient gives no number |
| `logarithm` | `power` | 0, 1 and below 0 leave before it |
| `logarithm` | `Growth::new` | 1 + rate as a pair, above 0 for a rate above -1 |
| `logarithm` | `ASINH`, `ACOSH`, `ATANH`, `FISHER` | an argument above 0 by its form; outside the domain is #NUM! before |
| `logarithm` | `GEOMEAN` | the product's m, from 1 to below 2 |
| `exponential`: at most 1000 in size | `exponential_of`, `Growth` | the cut past 1000; by a rounding `Growth::less_one` can give the double next above 1000, and the result is infinite, as it should be; the one next below -1000 gives -1, as it should |
| `exponential` | `Discounts::new` | ln(1 + rate) is from -37 to 710 |
| `exponential` | `SINH`, `COSH`, `TANH`, `FISHERINV` | size < 1000 |
| `exponential` | `GEOMEAN` | a logarithm over a count, below 1 |
| `product`: each number below 2^996.9 | `power`, the exponent times the power of 2 | nothing for an exponent past that: the second double is no number, the exact way is not taken, and the logarithm's is |
| `product`: exact from 2^-969 | `Growth::less_one` | nothing: the smallest results can be more than a last bit off, as its document says |
| `product` | `power` with a tiny exponent, `Growth::at` of a tiny rate, `EXP`, `SIN`, `ASIN`, `SINH`, `TANH`, `COS`, `TAN`, `ACOS`, `COSH` and `FISHERINV` of a tiny number; `List`, for small distances | nothing: what is lost is far below the result |
| `power` | `Discounts::next` | past 2^-900 or 2^900, where 1 + rate is a double above 0 |
| `parts`: a finite number above 0 | `logarithm`, `power` | theirs; `NPER`'s infinite quotient gives an infinite m, as its document says |
| `rounded`: a pair above 0 | `power`, `exponential_of`, `Growth::less_one` | a product of pairs or its reciprocal, or an exponential, each above 0 |
| `exact_root`: m from 1 to below 2 | `power` | `parts` gives m; the power is not whole |

`settle` hands its function a finite rate: `step` refuses a step to one that is not. It can hand it -1, from the double
next above -1, by the half-way step alone: a Newton step to -1 or below is replaced, and the steps after settling
are taken only to a rate above -1.
