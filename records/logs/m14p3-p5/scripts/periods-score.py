"""IPMT and PPMT against exact values, the error against the payment, by the growth to the period (finding-periods.md).
Usage: python3 score.py <answers>, with periods-calls.py beside it as gen.py and the x.tsv it writes; an answer a line: kind, value."""
import collections, sys
from decimal import Decimal as D
import gen
a = [l.rstrip('\n').split('\t') for l in open(sys.argv[1])]; x = [l.split() for l in open('x.tsv')]
T = collections.defaultdict(lambda: [0, 0, 0, 0, 0.0, ''])
for i in range(10, len(gen.L)):
    fn, q = gen.L[i]; y, g = map(float, x[i]); n, v, f = q[2:5]; s = (1 + q[0]) ** -n; p = abs(q[0] * (f * s + v) / (1 - s))
    e = abs(float(a[i][1]) - y) / p; t = T[sum(g >= b for b in (1e4, 1e8, 1e12, 1e14))]; t[0] += 1
    for k, b in ((1, 1e-10), (2, 1e-6), (3, 1e-2)): t[k] += e > b
    if e > t[4]: t[4] = e; t[5] = f"{fn}{q} gives {a[i][1]}, right {y!r}"
for k in sorted(T): print(('below 1E4', '1E4 to 1E8', '1E8 to 1E12', '1E12 to 1E14', '1E14 and above')[k], '| calls', T[k][0], '| off by more than 1E-10 of the payment', T[k][1], '1E-6', T[k][2], '1E-2', T[k][3], '| the largest %.3g' % T[k][4], T[k][5])
