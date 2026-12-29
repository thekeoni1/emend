# M14 part 3 P1: the independent check found a wrong value, 2^-1075

The logged run at 0cff57b is clean (298, 0, 0) and stands. The independent check then found this; I tried it myself and it is so.

`2^-1075`, `POWER(2,-1075)`, `POWER(0.5,1075)`, `POWER(32,-215)` and `POWER(4,-537.5)` give 4.94E-324, and `POWER(-2,-1075)` its
negative. 0.4.0 gives 0 for each. The exact value is the middle of 0 and the least double, so the even one is 0. No other
wrong result came of some 4 million inputs of the check's own.

Why no test showed it: the test of ruling A 8 states 0 for every power of 2 from -1075 down, but its loop stops at
n = 1074, and no base in its list lands on -1075. The slip is mine. The value lies in the claim's exception for middles, but it goes against
ruling A 8 (the whole range) and was in no list of moved values.

The fix: in `power`, a power of 2 whose result is a power of 2 is worked exactly and not by the logarithm. Tried in a copy: 531
tests on both targets, clippy clean. The test's loop goes to 1080, with base 32, `4^-537.5`, `4^268.5` and `8^(1000/3)` added. Two
rows, 57 and 58; each fails that test. The patch also corrects two comments that cite ruling C 2 for the
cap, which is ruling D 2. The other findings are of words in the draft README, and I correct them in the record.

The patch: `<phase>/f/tie.diff`. The check: `<phase>/check/independent-check.md`. Nothing is committed since 0cff57b.
