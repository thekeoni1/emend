# M14 part 3 P1: the third logged run; the branch for a base of 0 lost its test

The third logged run at 30c8cc2: 327 as expected, 1 not, 0 FINDING, exit 1. The one is line 2418 of its log: control 13, "without a base of 0",
fails no test. It failed its test in the first two runs.

No result of the crate is wrong. The control takes out `power`'s branch `if x == 0.0`. Before ruling F, `0^0.3` was then wrong and the
test saw it. The new way by the root now takes 0 too, as its own root, and the powers of 0 that the test holds come out right without the branch.

The branch is still needed, for a 0 with a sign. Without it (-0)^3 is infinite: the sign's bit is read as part of the exponent. With it the
result is 0, as it is now. No test held that.

The fix is four lines of a test and no code: `a_negative_base_past_34_keeps_its_sign_and_size` also holds (-0) to 3, 2.5, 0.3 and -3. Tried in a copy:
532 tests pass on both targets, clippy clean, and control 13 fails that test again.

My slip: after the patch I ran the four new rows and the two before them, not all 62. The run did.

Patch: `<phase>/h/zero.diff`.
