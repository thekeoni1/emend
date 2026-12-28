# M14 part 2 P1: the sizes (specs/0075 rulings A 11, B 6 and C 4)

Measured in the logged run at 96ab708, the code f277c20's. The evaluator's
consumers, i686-unknown-linux-musl, profile `size`, section bytes; each built in
a directory whose name has one length. Line numbers are `run.log`'s.

| Program | 39461a2 | The code | 6216500, with the 128-bit steps | The code, std's routines in place of the twelve and ATAN2's |
|---|---|---|---|---|
| lexer | 393748 | 393748 | 393748 | 393748 |
| eval | 746900 | 760096 | 762644 | 763230 |
| edit | 851688 | 851688 | 851688 | 851688 |
| recalc | 1340008 | 1351780 | 1354392 | 1355074 |

`recalculate` not linked is eval less lexer; linked is recalc less edit.

| | Not linked | Linked | Line |
|---|---|---|---|
| 39461a2 | 353152 | 488320 | 3516 |
| the code | 366348 | 500092 | 3523 |
| the 24, over 39461a2 | 13196 | 11772 | 3540 |
| the 128-bit steps, taken out by f277c20 | 2548 | 2612 | 3541 |
| the crate's routines less std's | -3134 | -3294 | 3542 |

- The start is the figure recorded for 87c826f
  (`records/logs/m14p1-p4/README.md`), to the byte.
- The second dry run gave 13180 and 11788 for the 24, 2564 and 2596 for the steps,
  -3166 and -3278 against std's. The same code's figures differ by up to 32
  bytes between the two runs; the cause was not looked for.
- No 128-bit division, remainder or conversion is linked (3549). At 6216500 the
  same search finds three conversions: `__fixunsdfti`, `__floattidf`,
  `__floatuntidf` (3545 to 3547).
- The core's budget is 420120, unchanged (2154).
