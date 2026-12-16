"""M11 part 6 P3b, ruling I 12: the gate rows left, and the change from round 2.

Usage: gates.py <the new comparison's rows> <round 2's comparison's rows>

Both files are excel-check-compare.py's --out tables (a header, then one
row per source, case and phase). Prints every row the new comparison
gates (source, case, item, phase, class, emend's kind and value, Excel's
kind and value); then, joined on source, case and phase, the count of rows
by their gate in round 2 and now, each row gated now that round 2 did not
gate, and the count of rows by their class in round 2 and now where the
class changed. The set is generated and fictional (tools/excel-set), so
its values may be printed. Standard library only.
"""
import sys


def load(path):
    rows = {}
    with open(path, encoding="utf-8") as handle:
        header = handle.readline().rstrip("\n").split("\t")
        for line in handle:
            f = dict(zip(header, line.rstrip("\n").split("\t")))
            key = (f["source"], f["case"], f["phase"])
            if key in rows:
                raise SystemExit("error: a row is written twice")
            rows[key] = f
    return rows


def show(f):
    return "%s %s %s %s %s | emend %s %s | excel %s %s" % (
        f["source"], f["case"], f["item"], f["phase"], f["class"],
        f["emend_kind"], f["emend_value"], f["excel_kind"], f["excel_value"])


def main():
    new, old = load(sys.argv[1]), load(sys.argv[2])
    gated = [k for k in sorted(new) if new[k]["gate"] == "yes"]
    print("gate rows now: %d" % len(gated))
    for k in gated:
        print("gate: " + show(new[k]))
    print("rows: now %d, round 2 %d, both %d" % (len(new), len(old), len(set(new) & set(old))))
    moves = {}
    for k in set(new) & set(old):
        m = (old[k]["gate"], new[k]["gate"])
        moves[m] = moves.get(m, 0) + 1
    for (a, b), c in sorted(moves.items()):
        print("gate round 2 %s, now %s: %d" % (a, b, c))
    for k in sorted(set(new) & set(old)):
        if old[k]["gate"] != "yes" and new[k]["gate"] == "yes":
            print("newly gated: " + show(new[k]) + " | round 2 class " + old[k]["class"])
    classes = {}
    for k in set(new) & set(old):
        if old[k]["class"] != new[k]["class"]:
            m = (k[0], old[k]["class"], new[k]["class"])
            classes[m] = classes.get(m, 0) + 1
    for (s, a, b), c in sorted(classes.items()):
        print("class changed: %s %s -> %s: %d" % (s, a, b, c))


if __name__ == "__main__":
    main()
