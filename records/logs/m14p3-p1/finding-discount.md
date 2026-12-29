# M14 part 3 P1: the third check; a discount of 2^-1075

The fourth logged run at f2dc6c8 is clean: 335 as expected, 0 not, 0 FINDING. The third check finds `power` right on every middle it tried (431 of
some 142000 inputs, both targets). It finds the fault of ruling E 1 left in one other routine.

`NPV` and `IRR` take a discount past 2^-900 from `Growth::at`, by the logarithm. At a rate of 1 with n 1075, 31 with 215, 2^25 - 1 with 43 and
2^43 - 1 with 25 the discount is exactly 2^-1075, the middle of 0 and the least double. The crate gives the least double, 0.4.0 gives 0, on both targets.
Only a value near 1E308 shows it: `NPV(8796093022207, 24 zeros, 1E308)` is 4.94E-16, and 0 in 0.4.0. The exact value is 2.47E-16, as far from both.
The module's sentence that every other power on a middle goes to the even double is false for it.

I asked where else (ruling F 1):

- A discount lies on a middle only where 1 + rate is a power of 2, since 1 over an odd number above 1 has no last bit. Those above 2^-900 are normal powers of 2 and exact.
  So these four pairs are the whole of it.
- `Growth::at` gives the odd double for growth on a middle too: 4840 of 8675, as 3^34 by a rate of 2. Nothing calls it upward: its one caller outside the tests is the discounts.
- `Growth::less_one` can give the odd double as well. `PV`, `FV`, `PMT`, `IPMT`, `PPMT` and `RATE` take it in formulas of plain doubles, with no claim, and the claim's exception covers it.

The patch: past 2^-900, where 1 + rate is a double, the discount is `power`'s. One field and one branch. The module says that `Growth` itself takes no
such care, and two sentences the check calls loose are put right.

Tried in a copy: 533 tests on both targets, clippy and docs clean, all 63 rows fail their tests, the new one among them. Of 24000000 discounts of 60000
rates, 1147058 past 2^-900, none moves and both targets agree; the four pairs give 0.

One more point for a ruling: the condition `y.fract() != 0.0` of ruling F's branch has no row, since no result changes without it, and the spec asks
a row for each new check. I would keep it: it says which powers can lie on a middle and keeps `2.0 * y` in the doubles. The report would say so.

The other way is words alone: the module's sentence leaves discounts out, and `NPV` keeps the move above, listed as one.

Patch: `<phase>/k/discount.diff`. Check: `<phase>/check3/independent-check-3.md`.
