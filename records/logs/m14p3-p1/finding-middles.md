# M14 part 3 P1: the second check; exact middles among ordinary numbers

The second logged run at d93e9da is clean (309, 0, 0). The second check finds `2^-1075` right, and one thing for planning.

`POWER(2424249,2.5)` is exactly 9150462864199557, the middle of two doubles. d93e9da gives ...558, the odd one; 0.4.0 gives ...556, the even
one, on both targets. 2424249 is 1557 squared. Ruling E 3 took such middles to lie below 2^-1022 alone, on my document's words and
planning's example. They lie among ordinary numbers too: squares to 1.5, 2.5, 3.5. The check tried 27164: 12986 give the odd
double now, and 13465 move against 0.4.0 on the host. The claim's exception covers it, but the module's sentence "below 2^-1022" is false.

The class can be closed whole. A power y that is not whole is p over 2^q, p odd, so x^y can be a double or a middle only where x is a square.
Its root to the power 2y is the same value; that goes on until the power is whole, which up to 34 is multiplied exactly. Past 34 only a power of 2 can
be so short, and that has its way since ruling E 1. The patch takes the root where it is exact: a function of six lines and one branch.

Tried in a copy, over 76380 powers of squares, fourth and eighth powers, 225 of them middles, by whole numbers in Python:

| | not the nearest, or not the even one at a middle |
|---|---|
| the platform's powf, host / i686 | 205 / 76 |
| d93e9da | 84, all at middles |
| with the root | 0, on both targets, the same bits |

532 tests on both targets, clippy clean. Four new rows, each fails its test. `POWER(9*2^-430,2.5)` then gives 6.03E-322, the even one, and
its test changes with it. Excel was not asked such a power; it stays on part 4's list.

The patch also corrects two false sentences of ruling E 2's (the check's D2 and D3), which were mine:

- `Growth::less_one`: more than a last bit off for the smallest results (1.51 seen, not 1.4); its product is not exact below 2^-969, about 2E-292, not 3.2E-307.
- `Discounts`: the i-th loses at most i (120 |ln(1 + rate)| + 108) 2^-106, not i 108 2^-106. The 2^-79 over 2^20 holds.

It words `product`, `parts` and `exponential` as the check asks, and takes out `whole.0.abs() < 1100.0`, which changed no result, as no test could show it.

If you would rather have no branch, the words alone can be corrected; then `POWER` differs from 0.4.0 in the last bit at such middles.

Patch: `<phase>/g/root.diff`. Check: `<phase>/check2/independent-check-2.md`.
