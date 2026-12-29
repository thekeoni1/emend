# M14 part 3 P1: ruling C item 2 as written refuses correct rates; a form that does not

The line asked for, that the value and the size be finite, turns one test of 0.4.0 red:
`IRR(H1:H2)` over -1E308 and 1E308, which is 0, and is given as 0 to 15 digits. The sum of the sizes
passes the doubles there though the value does not. Ruling A 9 and ruling C 2 both stop me on it.

| Call | 8af3f80 | item 2 as written | the capped form |
|---|---|---|---|
| IRR of -1E308, 1E308 | 3.83E-17 | refused | 3.83E-17 |
| IRR of -9E307, 9.9E307 | 0.1 | refused | 0.1 |
| IRR of -1E308, 6E307, 6E307 | 0.1306623862918075 | refused | the same |
| RATE(1,0,-1E308,1.1E308) | 0.1 | refused | 0.1 |

The capped form: `value.abs() <= ROOT * size.min(f64::MAX)`. A sum past the doubles counts as the
largest double. It is stricter than the true sum would be, so it lets nothing through that ruling C 3 of 0071
would not; an infinite value never passes; and a value that is a root to its rounding still does,
being at most some 1e293 against 1.8e300.

Tried in a copy with items 1 and 5, 531 tests pass on both targets, clippy clean. Over the 126 and 2304,
the 6600 and 6600, and the 12000: item 1's guard changes 33 and 5 calls, each -1 to refused; the capped line changes none.
Without the cap its test fails.

Two more points on the commit:

- With item 2 in either form, a guard at -1 changes no function's result: the infinite size is refused anyway.
  So that each guard has a test that fails without it, the two functions that `settle` iterates are
  taken out of their closures (`discounted`, `equation`), the lines the same, and tested at -1 and -1.5.
- The 1078 reciprocals: each with its nearest double worked by whole numbers, and at six powers of 2 more
  against the division. With a reciprocal by the logarithm in place of the division the test fails.

The patch is `<phase>/c/ruling-c-cap.diff`; the form as written is `<phase>/c/ruling-c-letter.diff`. Neither
is committed.
