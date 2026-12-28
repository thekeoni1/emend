# M14 part 2 P1: the stop report after the dry run of ruling H (specs/0075)

The dry run is clean: 367 checks as expected, 0 not, 0 FINDING, exit 0. `ATANH` is right
again, and nothing else that was taken out changed a result. I stop, as ruled: the
logged run waits for planning's word. Nothing is pushed.

## The commits, on a7ccac9

- d10eec8: ruling H, the spec at planning's sha256.
- 8d3fd18: items 1, 2 and 4.

## The runs

- The rows alone at 8d3fd18, before the dry run: 235 as expected, 0 not, exit 0.
  `<phase>/rows6/run.log`, sha256
  35b1ea2d9dafecbe6b0963563b0391ad3a1cb92d8690f76db3dc52ae65f05ce2.
- The dry run at 8d3fd18, 09:13:55Z to 09:29:56Z on 2026-12-28: `<phase>/dry6/run.log`,
  4599 lines, sha256
  900edb85d63ab3dc050f405e5ebf6ad0edeea9c8b25af58b284aba0c23e978a4.
  Driver `<phase>/scripts/m14p2-p1-run.sh`, sha256
  290605e1e49f4d83e898af02526e6a8405afcb3feaadae6fed42b6e858b2aaee.
- The gate: nine PASS. Both targets: emend-calc 456, calc-survey 150, ref-survey 31. Core budget 420120.
- The 39, on copies: no count changed; the manifest holds before and after. The four
  older case files give the values of 39461a2. Of 349634 values of COMBIN and PERMUT none is
  not the nearest double.
- 91 rows, one of them on i686 too, and the counts moved four ways: 96 changes.

## Ruling H, by item

- 1: `atanh` gives its argument back below 2^-27, as at f277c20. The table has
  5.690547729478042e-17 and its negative, 515 values now. Row 90 takes the branch out, and the
  test fails.
- 2: `an_odd_routine_gives_a_small_argument_back`: the eight odd routines, 2000 numbers in each
  of the 1047 powers of 2 from the least double to 2^-27, half of them below 0. Row 91 takes
  `atanh`'s branch out, and this test fails as well.
- 3: the lane `dense` (lines 4418 to 4594 of the log). The thirteen routines as
  at f277c20 and as at 8d3fd18, on the host:

| | |
|---|---|
| inputs | 607840909 |
| in each power of 2 from 2^-120 to 2^70 | 200000 |
| in each other power of 2 | 10000 |
| results that differ | 0 |
| the control, 8d3fd18 without `atanh`'s branch | 28919 differ, all of `atanh` |

  For `atan2` the powers of 2 are those of the quotient y / x. Beside the ruling: also each
  power of 2 of the distance from 1 for `asin`, `acos`, `atanh` and `acosh`, and 50000 numbers
  beside the multiples of pi/2, for each power of 2 of the multiple, for `sin`, `cos` and `tan`.
  The log gives the value to 60 digits for an input that differs; there is none but the first
  20 of the control's, and f277c20 has the nearest double in each. So nothing more comes back.
- 4: `precise.rs` says it of any of the thirteen, `whole.rs` of numbers past 2^100.
- 5: the rows, the dry run, this report. 6 and 7 are the record's.

## What this does not show

- It is a sample too, if a dense one: a fault in fewer than about one in 100000 of a
  power's numbers could pass it, or one in 5000 where 10000 were tried.
- The lane holds the thirteen routines alone, as item 3 lists them. `COMBIN`'s order of factors
  (ruling F 1) and `LCM`'s condition (ruling E 2) came out for a reason, not under
  the withdrawn rule. `COMBIN` is held by the 349634 exact values, and the second check found
  0 wrong in its 219167 calls of the whole-number functions.

## A slip on the way

The lane's first trial, before any run, had its control fail: the copy without the branch was
not made, by an escape in my script. The comparison's own result was the same 0. Mended, and
tried again, before the rows and the dry run.

## The sizes on i686 musl, bytes

| | recalculate not linked | linked |
|---|---|---|
| the 24, over 39461a2 | 12748 | 11372 |
| own routines against std's in their place | -3566 | -3694 |

## ASK

None. For the word: one logged run at 8d3fd18, by this driver, and then the third
independent check of the diffs since 0f32ae5 and of the final record.
