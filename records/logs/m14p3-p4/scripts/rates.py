"""rates.py <calls.tsv> <answers before> <answers now>: RATE's rates near -1 (specs/0076 ruling Q 9), judged by the
function in 400 digits. Two measures: a root where the function changes sign within 1E-6 of 1 + rate (P1's), and one
within 1E-7 of the rate (Microsoft's); a double root of two periods counts for both. Only a rate the two answers do not
share, or one now given at or below -0.5, is judged. Exit 1 when a rate that is given moved or a refusal became a rate."""
import sys
from decimal import Decimal as D, getcontext
getcontext().prec = 400
def value(q, r):
    n, p, v, f, t = q; s = (1 + r) ** -n
    return v + p * (1 + r * t) * (1 - s) / r + f * s if r else v + p * n + f
def double(q, e):
    n, p, v, f, t = q
    if n != 2 or t != 0 or p + f == 0: return False
    a = p + f; m = -p / (2 * a); w = abs(m * m - v / a)
    return abs(1 / e - m) <= D("1e-4") * abs(m) and w <= D("1e-12") * m * m
def by_part(q, e):
    d = max(e * D("1e-6"), D(2) ** -54 if e < D("1e-9") else 0)
    if e - d <= 0: d = e * D("0.9")
    a, b = value(q, e - d - 1), value(q, e + d - 1)
    return a == 0 or b == 0 or (a < 0) != (b < 0) or double(q, e)
def by_rate(q, e):
    w = D("1e-7"); lo = max(e - w, D(2) ** -53)
    places = [lo + (e + w - lo) * k / 20 for k in range(1, 21)] + [e / D(4) ** k for k in range(40) if e / D(4) ** k >= lo] + [lo, e * (1 - D("1e-6")), e * (1 + D("1e-6"))]
    signs = set()
    for x in places:
        if x >= D(2) ** -53 and x != 1:
            h = value(q, x - 1); signs |= {h > 0, h >= 0}
        if len(signs) > 1: return True
    return double(q, e)
def answers(path): return {q[1]: q[2:] for q in (l.rstrip("\n").split("\t") for l in open(path)) if q[0] == "HELD"}
before, now = answers(sys.argv[2]), answers(sys.argv[3]); n = bad = zeros = 0; T = {k: [0, 0] for k in ("kept", "refused")}; first = {}
rates = 0; near = 0
for q in (l.rstrip("\n").split("\t") for l in open(sys.argv[1])):
    if q[1] != "RATE":
        if before[q[0]] == ["n", "-0.0"] and now[q[0]] == ["n", "0.0"]: zeros += 1   # ruling Q 11
        elif before[q[0]] != now[q[0]]: bad += 1; print("moved, not RATE", q[2], before[q[0]], now[q[0]])
        continue
    n += 1; a, b = before[q[0]], now[q[0]]; rates += b[0] == "n"
    if a != b and not (a[0] == "n" and b == ["r", "iteration_not_settled"] and float(a[1]) <= -.5): bad += 1; print("moved", q[2], a, b)
    if a[0] != "n" or a == b and float(a[1]) > -.5: continue
    near += 1; terms = [D(float(x)) for x in q[2][5:-1].split(",")[:5]] if "^" not in q[2] else [D(float(x)) for x in q[2][5:].split(",")[:5]]; e = 1 + D(float(a[1])); k = "kept" if a == b else "refused"
    for i, m in enumerate((by_part, by_rate)):
        if m(terms, e) != (k == "kept"):
            T[k][i] += 1
            if (k, i) not in first: first[k, i] = f"{q[2]} {a[1]}"
print(f"RATE calls {n}, rates {rates}, judged {near}; given and no root {T['kept'][0]} by 1E-6 of 1 + rate, {T['kept'][1]} by 1E-7 of the rate; refused and a root {T['refused'][0]}, {T['refused'][1]}; 0 that lost its sign {zeros}; moved otherwise {bad}")
for (k, i), v in sorted(first.items()): print("   the first", k, ("by 1E-6 of 1 + rate:", "by 1E-7 of the rate:")[i], v)
sys.exit(bad > 0)
