"""settles.py <calls> <before> <after>: IRR and RATE, how many settle in one version and not in the other, and how far a rate moves."""
import sys
rd = lambda p: {q[1]: q[2:] for q in (l.rstrip("\n").split("\t") for l in open(p) if l.startswith("HELD"))}
H = {l.split("\t")[0]: l.rstrip().split("\t") for l in open(sys.argv[1])}; a, b = rd(sys.argv[2]), rd(sys.argv[3]); assert set(a) == set(b) == set(H)
wrong = 0
for fn in ("IRR", "RATE"):
    K = [i for i in a if H[i][1] == fn]; kind = [i for i in K if a[i][0] != b[i][0]]
    both = [abs(float(a[i][1]) - float(b[i][1])) for i in K if a[i][0] == b[i][0] == "n"]
    wrong += len(kind)
    print(f"{fn}: calls {len(K)}, refused before {sum(a[i][0] == 'r' for i in K)}, after {sum(b[i][0] == 'r' for i in K)}, settled in one alone {len(kind)}, rates moved {sum(x > 0 for x in both)}, by at most {max(both):.1e}")
    for i in kind: print("  ", *H[i][2:4], a[i], b[i])
sys.exit(wrong > 0)
