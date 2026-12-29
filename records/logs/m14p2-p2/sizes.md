# The sizes, i686-unknown-linux-musl, profile size

The evaluator in a consumer, in bytes, by the way of `records/logs/m13p2-p2/consumers.sh`
(`run-5.log` 7353 to 7409). A directory's name alone can move a figure by up to 48 bytes; linked
figures differ by some 16 to 32 from one run to the next.

| Code | recalculate not linked | linked |
|---|---|---|
| 39461a2, the start | 353152 | 488352 |
| bf26eef, P1's code | 365900 | 499692 |
| ec8b926, the fix of the two faults | 368324 | 502904 |
| dcd7f33, the 23 and all the remedies | 385384 | 517608 |

| Added | not linked | linked |
|---|---|---|
| P1's 24 | 12748 | 11340 |
| the fix | 2424 | 3212 |
| the 23, with the remedies | 17060 | 14704 |
| all, over 39461a2 | 32232 | 29256 |

An added figure takes away what the same consumer weighs without the evaluator at each code.
All over 39461a2 was 30048 and 26800 at 45ee742 (`run-1.log` 6307), and 30904 and 27592 at 7bacec2
(`run-2.log`), 32120 and 29160 at a9cde2c (`run-3.log`), and 32136 and 29192 at adc11cf (`run-4.log`).

No 128-bit division, remainder or conversion is linked. The core's budget is 420120, unchanged.
