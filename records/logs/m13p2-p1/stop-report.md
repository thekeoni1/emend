# specs/0073 P1: stop report after the dry run

2026-12-26, the implementing session. Dry run at 6eaee2d, 21:06:41Z to
21:54:45Z: 150 checks and controls as expected, 0 not, 0 FINDING lines, exit 0.
Log `<phase>/dry1/run.log`, 1013 lines, sha256
26a557ff5daaf9bdda236831fccf761482207e825d7310a4421447c8ece8db4a. Driver
`<phase>/scripts/m13p2-p1-run.sh`, sha256
e45d0ca25557465ff04f898f59717d1be4a3d13f7e4071f7709b7ec076ed01bf.
Nothing is pushed; origin main is a887013, local is 13 ahead, the tree clean.

## The trims

| Trim | Commit | Budget | Less | Estimate |
|---|---|---|---|---|
| start | 3f9997c | 456360 | | |
| 1a | afc4581 | 437680 | 18680 | 19982 |
| 1b, on 1a | not committed | 438160 | -480 | 318 |
| 2a | e7a5eb6 | 429996 | 7684 | 5421 |
| 2b | 5602138 | 424864 | 5132 | 4611 |
| 2c | 6eaee2d | 420120 | 4744 | 4537 |

The end is 38632 under the ceiling and 22632 under the target of 442752. 1b
grows the budget, so by ruling A 3 it is not committed.

## The proof

- Tests at each of the five trees, on both targets: the workspace's, 2230 at
  the start and 2232 at the end, and emend's with every feature, 1408 and
  1410; 0 failed.
- The files the tests keep: all 4488 starting names with their starting hash
  after each trim, on both targets. The four new names are the two new tests'.
- The corpus, on copies: 2652 runs for each tree and target, every line equal
  to the start's (exit 0 for 2645, exit 2 for 7, as at the start). The host's
  and the static target's lists are equal too. The corpus equals its manifests
  before and after.
- The public documentation: 294 pages, all equal; a planted public function is
  seen.
- The 32 size probes: two grow, `probe-emend-edit` by 40 and
  `probe-emend-edit-xml` by 108; the limit is 2000. I have not looked for the
  cause. The others are equal or smaller. `rowcol` falls by 52564.
- The gate: nine PASS. The range's privacy scan: 13 commits, 0 findings.

Medians in seconds, start to end:

| Run | Host | Static target |
|---|---|---|
| tier c roundtrip | 1.995 to 2.047 | 1.967 to 1.996 |
| tier d roundtrip | 0.360 to 0.367 | 0.390 to 0.362 |
| tier a edit | 3.586 to 3.528 | 5.308 to 5.218 |
| tier d edit | 57.221 to 57.619 | 84.872 to 83.730 |

The worst ratio is 1.026 (limit 1.1). Every timed output is equal, start
against end. The load average was 8.15 when the timing began: the one-minute
figure of the stage just ended, not other work of this run.

## The new tests

- `several_new_codes_are_written_in_id_order` (2b) and
  `a_base_with_the_protection_first_has_each_child_replaced_where_it_stands`
  (2c). Both pass on the starting code too. In a trial outside the driver,
  with the swap taken out and the codes recorded backwards, both failed; the
  first by the debug assertion.

## Said plainly

- Before the dry run I rehearsed the driver's parts on short lists, outside
  the tree (5 probes, 4 operations). It showed one fault of the driver, a
  control that wrote over its own input list, fixed before the dry run.
- No one but me has read the code or the driver. The independent check comes
  after the logged run, as the spec says.
- The documents' size figures are now higher than the code's, as the spec
  allows until the next release.
- For the logged run the driver needs the coming doc commit in its list and
  takes about 48 minutes again, 17 of them the timing.
