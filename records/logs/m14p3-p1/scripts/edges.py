"""edges.py <calls> <before> <after>: IRR and RATE next to -1: the kinds, each call that settles in one version alone with
both results, and the rates given that are no root: the function by 400 digits keeps its sign for 1e-6 of 1 + r each side."""
import sys
from decimal import Decimal as D, getcontext
getcontext().prec = 400
H = {q[0]: q for q in (l.rstrip("\n").split("\t") for l in open(sys.argv[1]))}
rd = lambda p: {q[1]: q[2:] for q in (l.rstrip("\n").split("\t") for l in open(p) if l.startswith("HELD"))}
def value(q, r):
    if q[1] == "IRR": return sum(D(float(p.split(":")[2])) * (1 + r)**-i for i, p in enumerate(q[3].split("|")))
    n, p, v, f, t = (D(float(x)) for x in q[2][5:-1].split(",")[:5])
    s = (1 + r)**-n; return v + p * (1 + r * t) * (1 - s) / r + f * s if r else v + p * n + f
def root(q, r):
    e = 1 + D(float(r))
    if e <= 0: return False
    d = max(e * D("1e-6"), D(2)**-54 if e < D("1e-9") else 0)
    if e - d <= 0: d = e * D("0.9")
    a, b = value(q, e - d - 1), value(q, e + d - 1); return a == 0 or b == 0 or (a < 0) != (b < 0)
A = [rd(p) for p in sys.argv[2:4]]; assert set(H) == set(A[0]) == set(A[1])
for fn in ("IRR", "RATE"):
    K = [i for i in H if H[i][1] == fn]; one = [i for i in K if A[0][i][0] != A[1][i][0]]
    minus = [i for i in one if A[0][i] == ["n", "-1.0"]]; rest = [i for i in one if i not in minus]
    gained = [i for i in rest if A[1][i][0] == "n"]
    S = []
    for m in A:
        g = [i for i in K if m[i][0] == "n"]
        S.append(f"rates {len(g)}, no root {sum(not root(H[i], m[i][1]) for i in g)}, -1 {sum(float(m[i][1]) == -1 for i in g)}, refused {sum(m[i][0] == 'r' for i in K)}")
    print(f"{fn}: calls {len(K)}; before: {S[0]}; after: {S[1]}; -1 now refused {len(minus)}; settled in one alone besides {len(rest)}, gained {len(gained)}, of them a root {sum(root(H[i], A[1][i][1]) for i in gained)}")
    for i in rest: print("  ", H[i][2], H[i][3] if H[i][3] != "-" else "", "before", A[0][i][1], "after", A[1][i][1])
