# The size of the evaluator, i686 musl, profile `size`

Four commits in turn at one path, by `records/logs/m13p2-p2/consumers.sh` cut to four consumers. Section bytes.

| Commit | What | lexer | eval | edit | recalc | Not linked | Linked |
|---|---|---|---|---|---|---|---|
| 39461a2 | part 1's end | 393748 | 746900 | 851688 | 1340008 | 353152 | 488320 |
| bf26eef | P1's 24 | 393748 | 759664 | 851688 | 1351380 | 365916 | 499692 |
| ec8b926 | the fix of the two faults | 393748 | 762088 | 851688 | 1354608 | 368340 | 502920 |
| ed467b7 | all; the crates are dcd7f33's | 393748 | 779132 | 851688 | 1369296 | 385384 | 517608 |

| Step | Not linked | Linked |
|---|---|---|
| P1's 24 | 12764 | 11372 |
| the fix | 2424 | 3228 |
| P2's 23 | 17044 | 14688 |
| part 2 | 32232 | 29288 |

"Not linked" is `eval` less `lexer`: a program that has the formula lexer and adds the evaluator. "Linked" is `recalc` less `edit`: one that
edits a workbook and adds its recalculation. The place of the build moves a figure by up to 48 bytes (`specs/0073` ruling D 3): P2's run
had 32232 and 29256 for the whole part.
