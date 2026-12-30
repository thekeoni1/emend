"""FV as what is owed on a loan after k periods, the payment rounded to the cent, against exact values (finding-balance.md), by the growth (1 + rate)^k.
Usage: python3 score.py <answers>, with q.tsv and x.tsv of balance-calls.py and the module's calls beside it; an answer a line: kind, value."""
import sys
q = [l.split('\t')[2] for l in open('q.tsv')]; x = [l.split() for l in open('x.tsv')]; a = [l.rstrip('\n').split('\t') for l in open(sys.argv[1])]
print("Seven calls at long terms: exact, now (kind, value), 0.4.0 (kind, value)"); print(open("module-calls.txt").read(), end="")
T = {}
for i in range(5, len(q)):
    p = abs(float(q[i][3:-1].split(',')[2])); y, g = map(float, x[i]); e = abs(float(a[i][1]) - y)
    t = T.setdefault(sum(g >= b for b in (1e4, 1e8, 1e12, 1e14)), [0, 0, 0, 0, 0.0, '', 0]); t[0] += 1
    for k, b in ((1, 1e-10), (2, 1e-6), (3, 1e-2)): t[k] += e / p > b
    t[6] += e > 1e-2 * abs(y)
    if e / p > t[4]: t[4] = e / p; t[5] = f"{q[i]} gives {a[i][1]}, right {y!r}"
for k in sorted(T): t = T[k]; print(('below 1E4', '1E4 to 1E8', '1E8 to 1E12', '1E12 to 1E14', '1E14 and above')[k], '| calls', t[0], '| off by more than 1E-10 of the payment', t[1], '1E-6', t[2], '1E-2', t[3], '| the largest %.3g' % t[4], t[5], '| off by more than 1E-2 of the value', t[6])
