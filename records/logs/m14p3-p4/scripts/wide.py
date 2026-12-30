"""wide.py: RATE calls near -1 with roots planted, payments that cancel and double roots; one a line, from a fixed seed."""
import random
R = random.Random(7640); out = []
def w(k, a): out.append(f"{k}{len(out)}\tRATE\tRATE({','.join(a)})\t-\tn\t0")
amt = lambda: R.choice([-1, 1]) * round(10 ** R.uniform(0, 6), 2)
for _ in range(9000):   # a root planted at -1 + e: pv from it; the guess near it or anywhere below 0
    e = 10 ** R.uniform(-15, 0); n = R.choice([1, 2, 3, 5, 12, 24, 60, 1.5, .5, .01, 120]); t = R.choice([0, 1]); p = R.choice([0, amt(), amt()]); f = R.choice([0, -p, -p * (1 + 10 ** R.uniform(-15, -1)), amt()]); r = e - 1
    try: s = e ** -n; v = -(p * (1 + r * t) * (1 - s) / r + f * s) if r else 0
    except OverflowError: continue
    if not abs(v) < 1e300: continue
    g = min(-1e-9, max(-1 + 2 ** -53, -1 + e * 10 ** R.uniform(-3, 1))); w("p", [repr(x) for x in (n, p, v, f, t, g)])
for _ in range(9000):   # nothing planted
    p = amt() * R.choice([1, 1, 0]); f = R.choice([0, -p, -p * (1 + 10 ** R.uniform(-16, -1)), amt()]); w("q", [repr(x) for x in (R.choice([1, 2, 3, 5, 12, 24, 60, 1.5, .5, .01, .99, 120, 1000]), p, amt(), f, R.choice([0, 0, 1]), -1 + 10 ** R.uniform(-15.9, -.05))])
for _ in range(2000):   # two periods, a double root at x = 1/(1+r), exact or a little split
    x = R.choice([2.5, 3, 4, 5, 8, 10, 16, 100, 1024]); c = float(R.choice([1, -1, 3, 100])); d = R.choice([0, 0, 1e-9, 1e-6, -1e-9]); p = -2 * x * c; w("d", [repr(z) for z in (2, p, c * x * x * (1 + d), c - p, 0, 1 / x - 1 + R.choice([.05, -.01, .001]) * R.random())])
print("\n".join(out))
