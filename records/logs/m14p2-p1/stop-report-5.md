# M14 part 2 P1: the stop report after the dry run of ruling F (specs/0075)

The dry run is clean: 342 checks as expected, 0 not, 0 findings, exit 0. I stop, and
the logged run is not made: four steps in `precise.rs` are held by no test and are not
on ruling F 4's list, and one limit in `whole.rs` changes results that no test covers
(item 5's condition). Nothing is pushed.

## The commits, on 6608788

- 8f4ec17: ruling F, the spec at planning's sha256.
- 5ba4bab: items 1 to 3.

## The runs

- The rows alone at 5ba4bab, before the dry run: 218 as expected, 0 not, exit 0.
  `<phase>/rows4/run.log`, sha256
  d758e732f2f59ff3ab8b372cbd0ca7be048a4a0de6231373d465aa7b5e217f7e.
- The dry run at 5ba4bab, 08:12:54Z to 08:27:59Z on 2026-12-28: `<phase>/dry5/run.log`,
  4190 lines, sha256
  81e4b6767b690ba089ebee9848925b1d1fd8f5c7bbbf1786ef78a4f424a08797.
  Driver `<phase>/scripts/m14p2-p1-run.sh`, sha256
  bf478be419efb02e49ff6aaca9a565bbd87e8a4a37336d0212a0afc8031bd768.
- The gate: nine PASS. Both targets: emend-calc 455, calc-survey 150, ref-survey 31. Core budget 420120.
- The 39, on copies: no count changed; the manifest holds before and after. The four
  older case files give the values of 39461a2.
- 88 rows of rules, each seen: the test fails, or for the loop's stop it goes past its
  time. `COMBIN` by the smaller count now fails by its value, not by its time.

## Ruling F, by item

- 1: `COMBIN` and `PERMUT` take their factors from n down. The branch is out.
- 2: the third part of ln 2 is out; ln 2 is a pair, and pi/2 a pair and a third double.
- 3: two `ATAN2` inputs are in the table, now 513 values; rows 87 and 88 take out the
  last low part of the sum and the step before it, and the test fails for each.
- 4: the numbers stay; the list is below.

## The terms of precise.rs, each changed (`<phase>/d-trial/terms.log`)

Over the 513 reference values and the 229294 inputs of ruling D's trial; sha256
fcbd5d48cc78a15de98f40391ee2baaed4dda69d5ac0cc095d162f9cbd2891fc.
Every term fails the table when changed, but these four, the closing step of an
operation, which brings a pair back to its form (the second double at most half a last
bit of the first):

| Step | Table | Of the inputs, results that differ |
|---|---|---|
| `add`: `ordered(u.0, u.1 + t.1)` to a plain pair | passes | 0 |
| `mul`: the same | passes | 0 |
| `div`: on its first two quotients | passes | 0 |
| `sqrt`: the same | passes | 0 |

All 15 ways of taking them out, all four at once among them, change 0 results
(`<phase>/d-trial/closing.log`, sha256
d0ec1910ba11449a38788bd34a5882613a1494389b70172d31dc691adc1e029a).
I had not tried these in the sweep of ruling E; its report should have named them.

## The limit n / 2 in COMBIN (`<phase>/d-trial/half.log`, sha256
6290a938a5fb9f129772dca1008e2211a92fb5aae81cf4e02bfd3769e2fafa31)

Since item 1, this limit decides values: with the factors from n down, a k past the
middle passes the top of the doubles on the way to a result within them. The code is
right: COMBIN(1040,690) is 7.995246393366281e286, as Python's whole numbers give it. With
the limit moved to n / 1.5 it is #NUM!, and every test of the tree still passes. The row that
takes the limit out whole does fail its test. Moved to n / 1.9, the four calls tried are
unchanged.

## Item 4's list: numbers whose exact size no test holds

Each was moved as shown, and nothing failed (`terms.log`; the last two
`<phase>/d-trial/margins.log`, sha256
f4b7c6c360bd6792134891733ee39256445db3a68d141109eac6f7b917a67c1a).

| Number | Moved to | Why it has room |
|---|---|---|
| the stop of the two series, 1e-33 | 1e-20 | a result needs some 20 digits, but near a midpoint |
| a sixteenth and 4 doublings | an eighth and 3 | the series takes more terms instead |
| 21 and 17 terms of the first values | 6 and 5 | the correction after them doubles the digits |
| two halvings of the angle | one | the same |
| 2^500, 2^-400 | 2^900, 2^-900 | they keep a square off the ends of the range |
| 2^600, 2^-600 | 2^900, 2^-300 | the same |
| 2^-60 | 2^-54, 2^-70 | it is less than the last bit's half either way |
| 2^-27 | 2^-30 | the series holds below it as well |
| 0.3 | 0.1 | both ways hold between the two |
| 1e8 | 1e6, 1e12 | both ways hold between the two |
| 1000 in `sinh` and `cosh` | 720 | past 710.5 the result is past the doubles |
| 1000 in `tanh` | 50 | past 19.1 the result is 1 |
| -1000 | -500 | the smaller half is lost by then |
| 2^-100 in `whole.rs` | 2^-60 | it keeps the last products off the top of the range |
| the factor 2 in `most` | 1 | the last division still ends within the doubles |

The reasons are my reading, not measured. Also held by nothing, as no call reaches it:
`unwrap_or(0.0)` in `whole.rs` and `angles.rs`, the value for a call with no argument.

## The sizes on i686 musl, bytes

| | recalculate not linked | linked |
|---|---|---|
| the 24, over 39461a2 | 12748 | 11356 |
| own routines against std's in their place | -3582 | -3694 |

## ASK

1. The four closing steps: they stay, listed in the record as held by no test? I
   recommend it. The reason: `double()` gives a pair's first double as the nearest to the
   sum, which is so only in that form. The trial shows no input that needs them, not that none exists. The other way
   is to take all four out, by ruling D 3's rule.
2. `unwrap_or(0.0)`: stays, listed the same way? I recommend it: without it the line is
   an index that could panic.
3. COMBIN(1040,690) into the tests, with a row that moves the limit to n / 1.5? I
   recommend it. It changes a test, so the rows and a dry run follow, as before.
