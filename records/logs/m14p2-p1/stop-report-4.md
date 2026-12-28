# M14 part 2 P1: the stop report after the dry run of ruling E (specs/0075)

The dry run is clean: 333 checks as expected, 0 not, 0 findings, exit 0. I stop, and
the logged run is not made: I changed each term of `precise.rs` too, and three are
held by no test, beyond ruling E 3's (item 6's condition). Nothing is pushed.

## The commits, on dbd7493

- 1b37501: ruling E, the spec at planning's sha256.
- 6608788: items 2 and 4. Item 5 is the driver's, which is outside the tree.

## The runs

- The rows alone at 6608788, before the dry run: 209 as expected, 0 not, exit 0; the
  mode reads no remote. `<phase>/rows3/run.log`, sha256
  f7f3b49ce2c6315e3ae5df4ef495e681eb745231915d3079c01fa9d34e98dc02.
- The dry run at 6608788, 07:49:29Z to 08:04:54Z on 2026-12-28: `<phase>/dry4/run.log`,
  4161 lines, sha256
  b4d21644b554cbcc1f687f0d57cd24af7a785f10e6d0c986060b6c6ca3c9cea1.
  Driver `<phase>/scripts/m14p2-p1-run.sh`, sha256
  7858e6ca20c0b59fdc888f884b0992cc12bf0c80c8042355eae71b37026e5e65.
- The gate: nine PASS. Both targets: emend-calc 455, calc-survey 150, ref-survey 31. Core budget 420120.
- The 39, on copies: no count changed; the manifest holds before and after. The
  four older case files give the values of 39461a2. 349634 values of COMBIN and
  PERMUT: 0 not the nearest double.
- 86 rows, one of them on i686 too, and the counts moved four ways: 91 changes.

## Ruling E, by item

- 2: `|| past` is out of `LCM`'s condition.
- 3: COMBIN's order of factors stays, held by no test, with planning's reason: every
  product is a whole number. One fact beside it: going down, each product is whole as
  well, n (n - 1) ... (n - j + 1) / j! being COMBIN(n, j). So the reason holds for both
  orders and does not tell them apart.
- 4: COSH(2^-26) is in the table, now 511 values; row 86 takes the third quotient out,
  and the test fails. The two cubes are out.
- 5: done.

The branches and what holds them are as `stop-report-3.md` lists them, less `|| past`.

## The terms of precise.rs, each changed (`<phase>/d-trial/terms.log`)

Over the 511 reference values, and the 229294 inputs of ruling D's trial. sha256
02d3e2a12382e5036c61d55f66167f8fa02aae0a11e4196a1c60029347d086c3.

Held by the table: the third part of pi/2; both low parts in `add` together; the
low part of `sum` and of `product`; the cross terms of `mul`; the second and third
quotients; the root's correction; the square in the doublings; the corrections of the
logarithm and of the angle; the second parts of ln 2 and pi/2; the two steps of a large
exponent; the smaller half of `half_sums`.

Held by nothing:

| Term | Of the inputs, results that differ |
|---|---|
| the third part of ln 2 | 0 |
| `add`: the last low part, `t.1` | 6, all ATAN2 built near a midpoint |
| `add`: the renormalising between the two | the same 6 |

Of the 6, the code is right in 5 and the change in 1 (`<phase>/d-trial/add.log`, sha256
1419a378dc5744c83e4a814bc5c90afc7c60b5f3e9bea6c37dc9dd1b1a9b3602).

Numbers with room to spare, which no test holds to their exact size: the stop of the
two series at 1e-33 (1e-20 changes nothing); the 21 and 17 terms of the two first values
(6 and 5 change nothing); the limits 0.3, 1e8, 2^500 and 2^-400; in `whole.rs` the 2^-100 of
`DOWN` (2^-60 passes, 1 fails) and the factor 2 in `most`
(`<phase>/d-trial/margins.log`, sha256
ff32e97545ab4b66775089bc98f6ea3694b161972c3913e2802449197e6bda2b).

## The sizes on i686 musl, bytes

| | recalculate not linked | linked |
|---|---|---|
| the 24, over 39461a2 | 12732 | 11356 |
| in the third dry run | 13020 | 11644 |
| own routines against std's in their place | -3614 | -3726 |

## ASK

1. The third part of ln 2: out, by ruling D 3's rule? I recommend it.
2. `t.1` and the renormalising in `add`: two of the 5 ATAN2 inputs into the table, and a
   row for each? I recommend it.
3. The numbers with room to spare: stay as they are, listed in the record? I
   recommend it. A test cannot hold a margin, and the 1e-33 is what makes the pairs' 32
   digits hold.
