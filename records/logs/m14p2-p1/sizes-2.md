# M14 part 2 P1: the sizes of the final code (specs/0075 ruling I 4)

Measured in the third logged run, at eeb86ee, the code 8d3fd18's, as `sizes.md` tells.
Section bytes on i686-unknown-linux-musl, profile `size`. Line numbers are `run-3.log`'s.

| Program | 39461a2 | The code | 6216500, with the 128-bit steps | The code, std's routines in place of the thirteen |
|---|---|---|---|---|
| lexer | 393748 | 393748 | 393748 | 393748 |
| eval | 746900 | 759648 | 762644 | 763214 |
| edit | 851688 | 851688 | 851672 | 851688 |
| recalc | 1340008 | 1351380 | 1354376 | 1355074 |

`recalculate` not linked is eval less lexer; linked is recalc less edit.

| | Not linked | Linked | Line |
|---|---|---|---|
| 39461a2 | 353152 | 488320 | 4350 |
| the code | 365900 | 499692 | 4357 |
| the 24, over 39461a2 | 12748 | 11372 | 4374 |
| 6216500 over the code | 2996 | 3012 | 4375 |
| the crate's routines less std's | -3566 | -3694 | 4376 |

- The first logged run had 13196 and 11772 for the 24 (`sizes.md`): the final code is
  448 and 400 smaller.
- The dry run of the same code gave the same figures for the 24. Figures of one code have
  differed by up to 32 bytes between runs; the cause was not looked for.
- No 128-bit division, remainder or conversion is linked (4383).
- The core's budget is 420120, unchanged (2451).
