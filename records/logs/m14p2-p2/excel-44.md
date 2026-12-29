# Excel's 44 recorded answers for the functions of the fix

The answers stand in `records/logs/m12p4-excel/`, `round1-results-cases12.txt` to `round3`; the
second column is the round and the line. The other two are the values of `emend-calc` at 39461a2
and at dcd7f33 over `0068.txt`. "Equal" is the same double. 41 are equal at both commits, and
no value moves (`run-5.log` 7345 to 7349).

| Case | Round, line | Excel | 39461a2 | dcd7f33 | |
|---|---|---|---|---|---|
| stdev-1 | round1, 157 | 1.2583057392117916 | 1.2583057392117916 | 1.2583057392117916 | equal |
| stdev-2 | round1, 158 | #DIV/0! | #DIV/0! | #DIV/0! | equal |
| stdev-3 | round1, 159 | 1.4142135623730951 | 1.4142135623730951 | 1.4142135623730951 | equal |
| stdev-4 | round1, 160 | 0.57735026918962584 | 0.5773502691896257 | 0.5773502691896257 | other |
| stdev-5 | round1, 161 | #N/A | #N/A | #N/A | equal |
| stdev-6 | round1, 162 | #DIV/0! | #DIV/0! | #DIV/0! | equal |
| stdevp-1 | round1, 163 | 1.0897247358851685 | 1.0897247358851685 | 1.0897247358851685 | equal |
| stdevp-2 | round1, 164 | 0 | 0.0 | 0.0 | equal |
| stdevp-3 | round1, 165 | 1 | 1.0 | 1.0 | equal |
| stdevp-4 | round1, 166 | 0.47140452079103168 | 0.4714045207910317 | 0.4714045207910317 | equal |
| stdevp-5 | round1, 167 | #N/A | #N/A | #N/A | equal |
| stdevp-6 | round1, 168 | #DIV/0! | #DIV/0! | #DIV/0! | equal |
| var-1 | round1, 169 | 1.5833333333333333 | 1.5833333333333333 | 1.5833333333333333 | equal |
| var-2 | round1, 170 | #DIV/0! | #DIV/0! | #DIV/0! | equal |
| var-3 | round1, 171 | 2 | 2.0 | 2.0 | equal |
| var-4 | round1, 172 | 0.33333333333333348 | 0.3333333333333333 | 0.3333333333333333 | other |
| var-5 | round1, 173 | #N/A | #N/A | #N/A | equal |
| var-6 | round1, 174 | #DIV/0! | #DIV/0! | #DIV/0! | equal |
| varp-1 | round1, 175 | 1.1875 | 1.1875 | 1.1875 | equal |
| varp-2 | round1, 176 | 0 | 0.0 | 0.0 | equal |
| varp-3 | round1, 177 | 1 | 1.0 | 1.0 | equal |
| varp-4 | round1, 178 | 0.22222222222222221 | 0.2222222222222222 | 0.2222222222222222 | equal |
| varp-5 | round1, 179 | #N/A | #N/A | #N/A | equal |
| varp-6 | round1, 180 | #DIV/0! | #DIV/0! | #DIV/0! | equal |
| intercept-1 | round1, 187 | 0.28947368421052633 | 0.2894736842105263 | 0.2894736842105263 | equal |
| intercept-2 | round1, 188 | 0.19999999999999996 | 0.19999999999999996 | 0.19999999999999996 | equal |
| intercept-3 | round1, 189 | #N/A | #N/A | #N/A | equal |
| intercept-4 | round1, 190 | #DIV/0! | #DIV/0! | #DIV/0! | equal |
| intercept-5 | round1, 191 | 5 | 5.0 | 5.0 | equal |
| intercept-6 | round1, 192 | #N/A | #N/A | #N/A | equal |
| correl-1 | round1, 193 | 0.99339926779878274 | 0.9933992677987828 | 0.9933992677987828 | other |
| correl-2 | round1, 194 | 1 | 1.0 | 1.0 | equal |
| correl-3 | round1, 195 | #N/A | #N/A | #N/A | equal |
| correl-4 | round1, 196 | #DIV/0! | #DIV/0! | #DIV/0! | equal |
| correl-5 | round1, 197 | #DIV/0! | #DIV/0! | #DIV/0! | equal |
| correl-6 | round1, 198 | #N/A | #N/A | #N/A | equal |
| subtotal-1 | round1, 385 | 2 | 2.0 | 2.0 | equal |
| subtotal-2 | round1, 386 | 4 | 4.0 | 4.0 | equal |
| subtotal-3 | round1, 387 | 2 | 2.0 | 2.0 | equal |
| subtotal-4 | round1, 388 | 4 | 4.0 | 4.0 | equal |
| stdev-7 | round2, 16 | 2 | 2.0 | 2.0 | equal |
| stdevp-7 | round2, 17 | 1.6329931618554521 | 1.632993161855452 | 1.632993161855452 | equal |
| var-7 | round2, 18 | 4 | 4.0 | 4.0 | equal |
| varp-7 | round2, 19 | 2.6666666666666665 | 2.6666666666666665 | 2.6666666666666665 | equal |

stdev-4, var-4 and correl-1 are ruling L 5's: missed in a last digit before and after the fix.
