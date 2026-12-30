"""score-r.py <values>: ruling R 4's score, from the dry run's values: rule 5, and rule 5 with each rate of
1 + rate at most 2E-7 refused. For each set and both measures of rates.py: the rates kept that are no root; the roots
refused, among those that rule 5 or the change refuses; and those that the change alone refuses."""
import os, sys
here = os.path.dirname(os.path.abspath(__file__)); d = sys.argv[1]; ns = {}
exec(open(here + "/rates.py").read().split("before, now =")[0], ns)
D = ns["D"]; answers = ns["answers"]; new = []
for k in ("calls", "near", "sweep", "fin", "wide", "held"):
    before, now = answers(f"{d}/{k}-before.out"), answers(f"{d}/{k}.out"); c = {5: [0] * 4, "R": [0] * 4}; more = [0] * 3
    for l in open(f"{d}/{k}.tsv"):
        q = l.rstrip("\n").split("\t")
        if q[1] != "RATE" or before[q[0]][0] != "n": continue
        r = float(before[q[0]][1]); a5 = now[q[0]][0] == "n"; close = a5 and 1.0 + r <= 2e-7; more[0] += close
        if r > -.5 or k == "held": continue
        terms = [D(float(x)) for x in q[2][5:].rstrip(")").split(",")[:5]]; e = 1 + D(r)
        for i, m in enumerate((ns["by_part"], ns["by_rate"])):
            root = m(terms, e)
            for rule, given in ((5, a5), ("R", a5 and not close)):
                if given != root: c[rule][i + 2 * (not given)] += 1
            if close and root: more[i + 1] += 1; new.append((k, i, q[2], r))
    print(k, "; ".join(f"rule {'5' if rule == 5 else '5 with R 3'}: given and no root {v[0]} {v[1]}, refused and a root {v[2]} {v[3]}" for rule, v in c.items()), f"; refused by the change alone {more[0]}, of them roots {more[1]} {more[2]}")
for k, i, q, r in new:
    if k in ("calls", "sweep", "fin"): print("STOP: a root of", k, "refused, measure", ("1E-6 of 1 + rate", "1E-7 of the rate")[i], q, r)
