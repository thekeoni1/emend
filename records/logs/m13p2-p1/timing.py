"""Times two binaries in turn on copies of the scale workbooks.
usage: timing.py <copies dir> <work dir> <host start> <host now> <i686 start> <i686 now> [quick]
One line for each run, then the medians. Exit 1 when an output differs or a
median is worse by more than a tenth."""
import hashlib, os, statistics, subprocess, sys, time
copies, work, *bins = sys.argv[1:7]; quick = sys.argv[7:] == ["quick"]
CASES = [("c", "456ab96bc553", None, 5), ("d", "35ad8624513a", None, 5),
         ("a", "1b014c92bd83", "--edit-sample", 5), ("d", "35ad8624513a", "--edit-sample", 3)]
if quick: CASES = [("a", "1b014c92bd83", None, 2), ("a", "1b014c92bd83", "--edit-sample", 1)]
def sha(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        while b := f.read(1 << 22): h.update(b)
    return h.hexdigest()
bad = 0
for tier, wid, flag, n in CASES:
    src = f"{copies}/{wid}.xlsx"; out = f"{work}/timing-out.xlsx"
    with open(src, "rb") as f:
        while f.read(1 << 22): pass
    for target, pair in (("host", bins[:2]), ("i686", bins[2:])):
        t = {"start": [], "now": []}; seen = set()
        for r in range(n):
            order = [("start", pair[0]), ("now", pair[1])]
            for which, b in order if r % 2 == 0 else order[::-1]:
                if os.path.exists(out): os.remove(out)
                os.sync()
                s = time.perf_counter()
                p = subprocess.run([b, src, out] + ([flag] if flag else []), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                e = time.perf_counter() - s
                assert p.returncode == 0, "a run failed"
                seen.add(sha(out)); t[which].append(e); os.remove(out)
        a, b = statistics.median(t["start"]), statistics.median(t["now"])
        name = f"tier {tier} {flag or 'roundtrip'} {target}"
        for w in t: print(f"{name} {w}: " + " ".join(f"{x:.3f}" for x in t[w]))
        same, worse = len(seen) == 1, b > a * 1.1
        print(f"{name}: medians {a:.3f} to {b:.3f} s, ratio {b / a:.3f}; outputs {'equal' if same else 'DIFFER'}, sha256 {sorted(seen)[0]}{'; WORSE BY MORE THAN A TENTH' if worse else ''}", flush=True)
        bad |= (not same) or worse
sys.exit(bad)
