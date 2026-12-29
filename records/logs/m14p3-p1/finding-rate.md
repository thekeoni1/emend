# M14 part 3 P1: item 3 of ruling B fixed, and two faults of RATE found on the way

## IRR (item 3)

Your reading is right. From -1 + 2^-53 the halved step ties to -1. The logarithm of 0 came out as
-753.5, each discount infinite, the value and the sum of sizes infinite, and `settle`'s last
test compares inf <= 1e-8 * inf, which is true: `IRR` gave -1. So a value that is infinite is not
refused there, and the fix gives no number (NaN), as 0.4.0's was. Of 126 calls with a guess 1, 2 or 3
doubles above -1, d6db3fe gave -1 in 8; 0.4.0 in none, the fix in none. In 6600 more with guesses
from -1 + 2^-53 to -0.9 the fix refuses the calls 0.4.0 refuses and no other.

Other ways to such a rate in `settle`: a Newton step that lands on -1 + 2^-53 by itself and is
followed by a halving. The same guard holds it. The steps after settling keep r above -1, and a guess of -1 or below
is refused before the run. A rate that is not finite cannot come: `step` refuses it.

## The callers of the routines that state a range

| Routine | Caller | What keeps it |
|---|---|---|
| `ln`, `log10` | `LN`, `LOG10` | n <= 0 is #NUM! before |
| `ln`, `log2`, `log10` | `LOG` | n <= 0 or base <= 0 is #NUM! before |
| `ln` | `^` for `(-8)^(1/3)` | the branch l < 0, of -l |
| `ln` | `NPER`'s quotient | not above 0 is #NUM! before; an infinite one passes, gives no number, and is #NUM! as in 0.4.0; tested now |
| `Growth` | `NPER` | rate <= -1 is #NUM! before |
| `Growth` | `PV`, `FV`, `PMT`, `IPMT`, `PPMT`, `RATE` | `growth_less_one`'s branch rate > -1 |
| `Discounts` | `NPV` | made only where rate > -1 |
| `Discounts` | `IRR` | the guard of this fix |
| `logarithm` | `power` | 0, 1 and below 0 leave before it |
| `logarithm` | `ASINH`, `ACOSH`, `ATANH`, `FISHER` | an argument above 0 by its form; outside the domain is #NUM! before |
| `logarithm` | `GEOMEAN` | the product's m, from 1 to below 2 |
| `exponential` | the power and discount ways | the cut at 1000 |
| `exponential` | `SINH`, `COSH`, `TANH`, `FISHERINV` | size < 1000 |

## RATE, fault 1: it gives -1

`RATE(0.01,100,-1000,100,0,-0.9999999999999999)` is -1, in 0.4.0 (published) and now, on both
targets: 33 of 2304 calls. The same halving reaches -1; `growth_less_one` gives an infinite power, and
inf <= 1e-8 * inf passes. IRR's guard put in RATE's function removes all 33 (tried in a copy).
With a count of periods below 1 it needs no more than that guess.

## RATE, fault 2: a rate that is no root, near -1

Where pmt = -fv and the type is 0 the terms in (1 + r)^-n cancel in h but not in the sum of the sizes, so
near -1 any rate passes ruling C 3's test. `RATE(2,230,100,-230,0,-1+1*2^-53)` gives about -0.9999999999999998.
Of 6600 calls with a guess from -1 + 2^-53 to -0.9, 0.4.0 gives 419 rates and 138 of them are no
root (the function by 400 digits keeps its sign for 1e-6 of 1 + r each side); at the fix 420 and 139.

This is also a finding under the spec's own words, a case that settles in one version alone: 16 of the 2304
and 3 of the 6600. No rate gained is a root: 8 and 2 gained, each no root. The run's 12000
calls do not show it, their guesses being farther from -1.

## The 1078 reciprocals (ruling B 2)

No committed test holds all 1078. 90 of them stand in `powers.txt`, which
`the_powers_and_logarithms_give_the_nearest_double` reads; the driver tries all 1078, each at one power of 2.
They are the x of 53 bits with x y = 2^k + c or 2^k - c, y odd, k from 102 to 107 and c from 1 to 28:
1/x is then c 2^-k of itself from a middle, y / 2^k. At k = 107, where the search is tightest, 28 is
14 units of 2^-106; so every x nearer a normal middle than the 13 units a division can be off by is among them.
I can put all 1078 in a test, so that a committed test holds them.
