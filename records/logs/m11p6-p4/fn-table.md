| # | Function | Proved by | Evidence | Excel cases calling it (excel11, P3b rows) |
|---|---|---|---|---|
| 1 | IF | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2748) | 12: refused 3, same 2, same_double 7 |
| 2 | IFERROR | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2749) | 7: same 2, same_double 5 |
| 3 | AND | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2750) | 6: same 6 |
| 4 | NOT | Excel check | F01: 16 cases, F01a to F01t014; same 16 | 18: same 18 |
| 5 | TRUE | Excel check | F02: 4 cases, F02a to F02t003; same 2, same_double 2 | 4: same 2, same_double 2 |
| 6 | FALSE | Excel check | F03: 2 cases, F03a to F03t001; same 2 | 2: same 2 |
| 7 | NA | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2754) | 22: refused 1, same 20, same_double 1 |
| 8 | ISNUMBER | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2755) | 3: same 3 |
| 9 | CHOOSE | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2756) | 5: same 4, same_double 1 |
| 10 | ABS | Excel check | F04: 11 cases, F04a to F04t010; same 2, same_double 9 | 12: same 2, same_double 10 |
| 11 | MOD | Excel check | F05: 16 cases, F05a to F05t014; same 7, same_double 9 | 18: same 8, same_double 10 |
| 12 | ROUND | Excel check | F06: 25 cases, F06a to F06t023; digits_15 2, same 2, same_double 21 | 29: digits_15 2, same 2, same_double 25 |
| 13 | SUM | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2760) | 25: refused 2, same 4, same_double 19 |
| 14 | AVERAGE | Excel check | F07: 5 cases, F07a to F07t004; same 1, same_double 4 | 7: same 1, same_double 6 |
| 15 | MIN | Excel check | F08: 6 cases, F08a to F08t006; same_double 6 | 6: same_double 6 |
| 16 | MAX | Excel check | F09: 4 cases, F09a to F09t004; same_double 4 | 4: same_double 4 |
| 17 | COUNTA | Excel check | F10: 7 cases, F10a to F10t006; same_double 7 | 8: same_double 8 |
| 18 | LARGE | Excel check | F11: 17 cases, F11a to F11t014; same 9, same_double 8 | 20: refused 1, same 9, same_double 10 |
| 19 | RANK | Excel check | F12: 12 cases, F12a to F12t012; same 3, same_double 9 | 14: same 4, same_double 10 |
| 20 | SUBTOTAL | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2767) | 10: same 2, same_double 8 |
| 21 | SUMPRODUCT | Excel check | F13: 14 cases, F13a to F13t012; same 4, same_double 10 | 21: refused 1, same 5, same_double 15 |
| 22 | SUMIF | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2769) | 2: same_double 2 |
| 23 | SUMIFS | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2770) | 1: same_double 1 |
| 24 | COUNTIF | Excel check | F14: 51 cases, F14a to F14t043; same_double 51 | 69: refused 2, same_double 67 |
| 25 | COUNTIFS | Excel check | F15: 5 cases, F15a to F15t005; same 1, same_double 4 | 5: same 1, same_double 4 |
| 26 | AVERAGEIF | Excel check | F16: 5 cases, F16a to F16t004; same 2, same_double 3 | 5: same 2, same_double 3 |
| 27 | INDEX | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2774) | 26: same 3, same_double 23 |
| 28 | MATCH | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2775) | 7: same 2, same_double 5 |
| 29 | VLOOKUP | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2776) | 3: same 1, same_double 2 |
| 30 | ROW | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2777) | 21: same_double 21 |
| 31 | ROWS | Excel check | F17: 6 cases, F17a to F17t005; same 1, same_double 5 | 10: refused 1, same 1, same_double 8 |
| 32 | COLUMN | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2779) | 3: same_double 3 |
| 33 | OFFSET | Excel check | F18: 31 cases, F18a to F18t032; same 14, same_double 17 | 38: same 15, same_double 23 |
| 34 | DATE | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2781) | 13: same 3, same_double 10 |
| 35 | DAY | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2782) | 1: same_double 1 |
| 36 | MONTH | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2783) | 1: same_double 1 |
| 37 | YEAR | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2784) | 3: same 2, same_double 1 |
| 38 | WEEKDAY | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2785) | 1: same_double 1 |
| 39 | EDATE | Excel check | F19: 25 cases, F19a to F19v002; same 8, same_double 17 | 27: same 9, same_double 18 |
| 40 | EOMONTH | Excel check | F20: 18 cases, F20a to F20v003; same 7, same_double 11 | 19: same 7, same_double 12 |
| 41 | NETWORKDAYS | Excel check | F21: 33 cases, F21a to F21v002; refused 2, same 13, same_double 18; refused by a stated limit: F21t003 (date_text_not_read), F21t021 (union_operator) | 37: refused 2, same 16, same_double 19 |
| 42 | TODAY | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2789) | 5: refused 2, same 2, same_double 1 |
| 43 | DATEVALUE | Excel check | F22: 17 cases, F22a to F22v005; same 7, same_double 10 | 29: refused 7, same 10, same_double 12 |
| 44 | LEFT | Excel check | F23: 17 cases, F23a to F23t017; same 17 | 18: same 18 |
| 45 | LEN | Excel check | F24: 11 cases, F24a to F24t010; same 1, same_double 10 | 11: same 1, same_double 10 |
| 46 | LOWER | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2793) | 1: same 1 |
| 47 | UPPER | Excel check | F25: 3 cases, F25a to F25t003; same 3 | 3: same 3 |
| 48 | TRIM | Excel check | F26: 7 cases, F26a to F26t006; same 7 | 7: same 7 |
| 49 | VALUE | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2796) | 4: refused 1, same 1, same_double 2 |
| 50 | TEXT | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2797) | 14: refused 4, same 10 |
| 51 | PMT | Excel check | F27: 23 cases, F27a to F27t023; digits_15 7, refused 1, same 9, same_double 6; refused by a stated limit: F27t023 (date_text_not_read) | 30: digits_15 9, refused 1, same 11, same_double 9 |
| 52 | SLOPE | Excel check | F28: 14 cases, F28a to F28t014; same 6, same_double 8 | 16: same 7, same_double 9 |

Counts: corpus 24, Excel check 28, neither 0.
