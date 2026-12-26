"""Compares two lists of lines "key value". Every starting key must be there
with its starting value; new keys are listed, or refused with --exact.
usage: compare-lists.py <key fields> <start> <now> [--exact]"""
import sys
k = int(sys.argv[1])
def read(p):
    d = {}
    for l in open(p):
        f = l.split(); key = tuple(f[:k])
        assert key not in d, "a key twice"
        d[key] = f[k:]
    return d
a, b = read(sys.argv[2]), read(sys.argv[3])
gone = [x for x in a if x not in b]; other = [x for x in a if x in b and a[x] != b[x]]; new = sorted(x for x in b if x not in a)
print(f"start {len(a)}, now {len(b)}: equal {len(a) - len(gone) - len(other)}, differ {len(other)}, missing {len(gone)}, new {len(new)}")
for t, l in (("differs", other), ("missing", gone), ("new", new)):
    for x in l[:40]: print(f"  {t}: {' '.join(x)}")
sys.exit(1 if not a or gone or other or (new and "--exact" in sys.argv) else 0)
