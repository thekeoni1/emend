"""edge-calls.py <calls|near>: IRR and RATE from guesses 1, 2 or 3 doubles above -1 (calls), and from there to -0.9 (near)."""
import random, sys
n = 0
def w(p, fn, f, c="-"):
    global n; n += 1; print(f"{p}{n}\t{fn}\t{f}\t{c}\tn\t0")
if sys.argv[1] == "calls":
    for g in ("-0.9999999999999999", "-0.99999999999999978", "-0.9999999999999997"):
        for a in ("-1E20", "1E20", "-1E40", "-3E16", "-1E17", "-1E300", "-1E16"):
            for r in (["1"], ["-1"], ["1", "1"], ["0", "1"], ["-1", "1"], ["5", "-1", "3"]):
                v = [a] + r; w("e", "IRR", f"IRR(A1:{chr(64 + len(v))}1,{g})", "|".join(f"1:{i + 1}:{x}" for i, x in enumerate(v)))
        for np in ("0.01", "0.001", "0.1", "0.5", "1", "2", "1E-9", "1E-300"):
            for pm in ("100", "0", "-100", "1E-10"):
                for pv in ("-1000", "1000", "-1E20", "1E20"):
                    for fv in ("100", "0", "-100"):
                        for t in "01": w("e", "RATE", f"RATE({np},{pm},{pv},{fv},{t},{g})")
else:
    R = random.Random(76)
    for g in [f"-1+{m}*2^-53" for m in (1, 2, 3, 5, 9, 33, 1000)] + [f"-1+1E-{k}" for k in range(1, 16)]:
        for _ in range(300):
            np = R.choice([1, 2, 3, 5, 12, 24, 60, 0.5, 0.01, 1.5, 7.25]); pm = R.choice([0, 100, -100, 230, -1]) * R.choice([1, 1, .01]); pv = R.choice([-1000, 1000, -362, 1e6, -1e20, 100]); fv = R.choice([0, 100, -100, -1000, 1000, -230, 1]); t = R.choice([0, 0, 1])
            w("n", "RATE", f"RATE({np},{pm},{pv},{fv},{t},{g})")
            k = R.choice([2, 3, 4, 6, 12]); v = [R.choice([-1, 1]) * 10**R.uniform(0, R.choice([3, 6, 20])) for _ in range(k)]
            w("n", "IRR", f"IRR(A1:{chr(64 + k)}1,{g})", "|".join(f"1:{i + 1}:{x!r}" for i, x in enumerate(v)))
