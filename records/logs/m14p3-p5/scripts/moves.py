"""moves.py <results before> <results now>: each case whose value moved, both values, and the largest relative step.
Exits 1 when a case that calls none of the moved names moved or a kind changed, but for a case refused before that calls
INDIRECT, HOUR or TIMEVALUE and has a value or an error now (specs/0076 rulings N 3 and Q), each of which is counted."""
import re, sys
P = re.compile(r"\^|(?<![A-Z.0-9])(EXP|LN|LOG10|LOG|POWER|PV|FV|PMT|NPER|NPV|IRR|RATE|IPMT|PPMT)\(")
O = re.compile(r"(?<![A-Z.0-9])(INDIRECT|HOUR|TIMEVALUE)\(")
rows = [[l.rstrip("\n").split("\t") for l in open(p)] for p in sys.argv[1:3]]
assert len(rows[0]) == len(rows[1])
moved = bad = opened = 0; most = 0.0; calls = 0
for a, b in zip(*rows):
    calls += bool(P.search(a[6]))
    if a == b: continue
    moved += 1; rel = None
    if "refused by emend-calc" in "\t".join(a) and "refused by emend-calc" not in "\t".join(b) and O.search(a[6]) and a[:4] + a[6:7] == b[:4] + b[6:7]:
        opened += 1; print("opened", a[0], a[6], "refused, to", b[4], b[5]); continue
    if a[4] == b[4] == "n":
        x, y = float(a[5]), float(b[5]); rel = abs(x - y) / abs(x) if x else 9.0; most = max(most, rel)
    if rel is None or not P.search(a[6]) or a[:5] + a[6:] != b[:5] + b[6:]: bad += 1
    print("moved", a[0], a[6], a[5], "to", b[5], f"by {rel:.1e} of it" if rel is not None else "KIND " + a[4] + b[4])
print(f"cases {len(rows[0])}, calling a moved name {calls}, moved {moved}, by at most {most:.1e} of the value, wrong {bad}, refused before and read now {opened}")
sys.exit(bad > 0)
