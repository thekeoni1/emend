# specs/0074 P1: stop report after the second dry run

2026-12-27, the implementing session. The second dry run (ruling B 3)
passed: 90 checks and controls as expected, 0 not, 0 FINDING, exit 0.
Nothing is pushed; origin main is dd3c9f7, local is 4 ahead, the tree clean.

Log `<phase>/dry2/run.log`, 1653 lines, sha256
049dfe2a56678066847beaa3afebd2d53012152d151f58b6fdf3e1dd1b70cc10, from
20:03:50Z to 20:15:08Z.

It ran at 8456dcc, ruling B's doc commit. The code is f920245's: the driver
checks that nothing but the spec differs between the two.

## The two counts (ruling A 3)

Over copies of the 39 workbooks: `NETWORKDAYS.INTL` 0, `WORKDAY.INTL` 0
(log 1587 to 1589).

The controls: the planted workbook gives 2 and 2, as planted, a UTF-16 part
and a binary part that does not decode among its parts (1575 to 1577). The
first dry run's script ends on it with a UnicodeDecodeError (1585).

## The rest

- The gate: nine PASS (301 to 308 and 320).
- Tests, on each of the two targets: emend-calc 356, calc-survey 149,
  ref-survey 31.
- The core's budget: 953336 - 533216 = 420120, unchanged (1566).
- The counts over the 39: the `--whole` output, less the new class's six
  lines, each 0, is Milestone 12's last logged output byte for byte (1641).
- The corpus equals its manifest before and after (1571, 1643); the copies
  are deleted (1647).

## The driver since the first stop report

`m14p1-p1-run.sh` is 7fbb9b8b..., where the first report gave f5e164e7....
Added after ruling B: its doc commit in the chain with the spec's sha256, the
check that nothing but the spec differs from f920245, the control that the
first dry run's script fails, and that script's hash in the header.
`count-bare.py` is the first report's, 6f78974e.... Before the run the driver
was tried on fictional workbooks, with the gate, the tests and the budget
left out.

For the logged run the chain takes one more doc commit, if your ruling makes
one; nothing else changes.

## Asked

The word for the ONE logged run.
