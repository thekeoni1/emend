"""squares.py calls | score <before> <after> <after, the other target>: squares, fourth and eighth powers to powers that are not whole, and neighbours that are no square; exact by whole numbers."""
import random, struct, sys
from fractions import Fraction as F
R = random.Random(5); hx = lambda x: struct.pack(">d", x).hex(); T = []
def exact(s, n):  # s a Fraction, n whole: the nearest double, even at a middle, and whether a middle
    v = s**n
    a, b = v.numerator, v.denominator
    e = max(a.bit_length() - b.bit_length() - 53, -1074)
    while True:
        w = v / F(2)**e; q = w.numerator // w.denominator
        if q >= 2**53: e += 1
        elif q < 2**52 and e > -1074: e -= 1
        else: break
    r = w - q; mid = r == F(1, 2)
    if r > F(1, 2) or mid and q & 1: q += 1
    try: return float(F(q) * F(2)**e), mid
    except OverflowError: return float("inf"), False
for q in (1, 2, 3):
    for _ in range(30000):
        root = R.choice([R.randrange(3, 4000), R.randrange(3, 2**R.randrange(2, 53 // 2**q + 1)) | 1]); k = R.choice([0, 0, R.randrange(-1060 // 2**q, 1000 // 2**q)])
        p = R.randrange(1, 70) | 1
        if R.random() < .3: p = -p
        s = F(root) * F(2)**k; x = s**(2**q)
        if x.numerator.bit_length() - (x.numerator & -x.numerator).bit_length() + 1 > 53 or not F(2)**-1074 <= x < F(2)**1024 or F(float(x)) != x: continue
        T.append((float(x), p / 2**q, s, p))
if sys.argv[1] == "calls":
    for i, (x, y, _, _) in enumerate(T): print(f"q{i}\tPOWER\tPOWER(A1,B1)\t1:1:{x!r}|1:2:{y!r}\tn\t0")
else:
    mids = 0; bad = [0] * 3; at = [0] * 3; odd = 0
    A = [{q[1]: q[2:] for q in (l.rstrip("\n").split("\t") for l in open(p) if l.startswith("HELD"))} for p in sys.argv[2:]]
    for i, (x, y, s, p) in enumerate(T):
        want, mid = exact(s, p); mids += mid
        for j, a in enumerate(A):
            k, v = a[f"q{i}"]
            if (float("inf") if v == "#NUM!" else float(v)) != want: bad[j] += 1; at[j] += mid
    print(f"powers of squares {len(T)}, on a middle {mids}; not the nearest, or not the even one at a middle: " + ", ".join(f"{n} {bad[j]} ({at[j]} at middles)" for j, n in enumerate(("before", "after", "after on the other target")[:len(A)])))
