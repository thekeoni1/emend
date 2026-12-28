# M14 part 2 P1: the stop report after the second dry run (specs/0075, rulings A and B)

The second dry run is clean: 251 checks as expected, 0 not, 0 findings, exit 0.
Nothing is pushed. The first report, `stop-report.md`, still holds for the tests, the
readers and the departures; its sizes and its list of what no test holds are
replaced here.

## The commits, on 6216500

- b00c772: ruling B, the spec at planning's sha256.
- e7d3a7d: ruling B 1, the two cases of `fix-1.diff` as they are.
- f277c20: ruling B 2, the 128-bit steps taken out.

## The run

`<phase>/dry2/run.log`, 3588 lines, sha256
b862f590e73ed597d0801f764b0744b3171939209c1b5b7186590c4b26950a1e,
06:08:48Z to 06:23:04Z on 2026-12-28, at f277c20. Driver
`<phase>/scripts/m14p2-p1-run.sh`, sha256
de28b5dd1661df931f93a447dd61f03dfeafc6277b00ebf9e364b49f9b2c8dbb; its head names both changes.

- The gate: nine PASS, privacy included.
- Both targets: emend-calc 455, calc-survey 150, ref-survey 31.
- Core budget 420120, unchanged.
- The 39, on copies: no count changed; the manifest holds before and after.
- 0068, 0069, 0070, 0074: every value is the one of 39461a2.

## Ruling B, by item

- 1: done.
- 2, the test in the tree: `eval::whole::tests::every_result_below_2_53_is_exact`, on
  `eval/whole/exact.txt`: every COMBIN(n,k), k from 0 to n, for n 0 to 100, and every
  PERMUT(n,k) for n 1 to 100, whose result is below 2^53; and each such FACT(n) from
  n = 1. FACT(0) to FACT(170) are in the older table, by the nearest double.
  The maker is Python 3.14.4's whole numbers; the run made the table again: equal.
- 2, the wider comparison: 349634 values (COMBIN, n to 1100, k to n / 2; PERMUT, n to
  400), 0 not the nearest double (log line 3553). With the low part of the quotient
  dropped, 254920 are not (3556).
- 2, the module says: shown for the values compared, not proven for every number.
- 4: row 44. With the stop at a factor from 2^996 taken out,
  `eval::whole::tests::fact_combin_and_permut_and_their_limits` runs out of its 60
  seconds (exit 124, line 2478); with it, the same command passes.
- 5: by command, before the dry run:
  `RUN_DIR=<phase>/rows1 bash m14p2-p1-run.sh rows f277c20`, the same driver with its
  three lanes of rows alone: 128 as expected, 0 not, exit 0. Log sha256
  ca5d92dd453ba986b223fa05b5c2a58acd22495809fb71be102d54b7321770d3.
  44 rows, one of them on i686 too, and the 24 counts moved four ways: 49 changes.

The rows: the one of the 128-bit division is gone. Three are new: the low part
of the quotient, the low part of a product, the loop's stop.

## The sizes on i686 musl, bytes, measured again

| | recalculate not linked | linked |
|---|---|---|
| the 24, over 39461a2 | 13180 | 11788 |
| the 128-bit steps, now gone | 2564 | 2596 |
| own routines against std's in their place | -3166 | -3278 |

No 128-bit division, remainder or conversion is linked; at 6216500 the same search
finds three conversions.

## What no test holds

Nothing I know of among the rules. The nearest double for every n is not proven.
