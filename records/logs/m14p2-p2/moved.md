# The older case values that move

`0068.txt`, `0069.txt`, `0070.txt` and `0074.txt`, 1251 lines, at 39461a2 and at dcd7f33
(`run-5.log` 7312 to 7343). Two values move, both of `0074.txt`:

| Case | 39461a2 | dcd7f33 | Excel |
|---|---|---|---|
| covariance-p-9 | -1.3333333333333337 | -1.3333333333333333 | has not answered |
| covariance-s-6 | -2.0000000000000004 | -2.0 | has not answered |

The cause of both is the fix: the sum of the products is worked out in pairs of doubles, and
rounded once. Ruling L 4 accepts them.

The same two move at 45ee742 (`run-1.log` 6184 to 6256), at 7bacec2 (`run-2.log` 6690 to 6762), at a9cde2c (`run-3.log` 7214 to 7245) and at adc11cf (`run-4.log` 7272 to 7303), to the same values.
