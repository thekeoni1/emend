"""M11 part 6 P3a, ruling G 10 (used again by P3b, ruling I 12): the corpus measure's change, by count.

Usage: transitions.py <old cells> <new cells> <keys out>

Reads two files of calc-survey's cell sink (lines mode, id, set, sheet
hash, row, column, outcome, functions), the old commit's and the new
one's, joins them on mode, id, set, sheet, row and column, and prints
counts alone: per mode the cells of each side and of both; the change of
each cell's class (agree, differ, refused, other) from old to new; the
cells that agreed and now differ by workbook id and the functions they
call; the cells newly refused by their refusal; the cells that differed
and now agree by functions; the cells whose outcome changed within its
class. It writes the keys of the cells that agreed and now differ to
<keys out> (id, sheet hash, row, column), for merged-cells.py; that file
holds corpus positions and stays outside any record. Prints no formula,
value or sheet name. Standard library only.
"""
import sys


def load(path):
    out = {}
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            f = line.rstrip("\n").split("\t")
            if len(f) != 8:
                raise SystemExit("error: a line has another number of fields")
            key = tuple(f[:6])
            if key in out:
                raise SystemExit("error: a cell is written twice")
            out[key] = (f[6], f[7])
    return out


def kind(outcome):
    if outcome.startswith("agree."):
        return "agree"
    if outcome == "differ":
        return "differ"
    if outcome.startswith("refused."):
        return "refused"
    return "other"


def main():
    old, new, keys_out = load(sys.argv[1]), load(sys.argv[2]), sys.argv[3]
    keys = []
    for mode in ("compare", "whole"):
        o = {k: v for k, v in old.items() if k[0] == mode}
        n = {k: v for k, v in new.items() if k[0] == mode}
        both = set(o) & set(n)
        print("%s cells: old %d, new %d, both %d, old alone %d, new alone %d"
              % (mode, len(o), len(n), len(both), len(set(o) - both), len(set(n) - both)))
        moves, to_differ, refused, to_agree, within = {}, {}, {}, {}, {}
        for k in sorted(both):
            (a, fa), (b, _) = o[k], n[k]
            ka, kb = kind(a), kind(b)
            moves[(ka, kb)] = moves.get((ka, kb), 0) + 1
            if ka == "agree" and kb == "differ":
                w = (k[1], fa)
                to_differ[w] = to_differ.get(w, 0) + 1
                keys.append((mode,) + k[1:2] + k[3:6])
            if kb == "refused" and ka != "refused":
                refused[(ka, b)] = refused.get((ka, b), 0) + 1
            if ka == "differ" and kb == "agree":
                to_agree[fa] = to_agree.get(fa, 0) + 1
            if ka == kb and a != b:
                within[(a, b)] = within.get((a, b), 0) + 1
        for (ka, kb), c in sorted(moves.items()):
            print("%s class %s -> %s: %d" % (mode, ka, kb, c))
        print("%s agreed and now differ: %d" % (mode, sum(to_differ.values())))
        for (w, fa), c in sorted(to_differ.items()):
            print("%s agreed and now differ: workbook %s functions %s: %d" % (mode, w, fa, c))
        print("%s newly refused: %d" % (mode, sum(refused.values())))
        for (ka, b), c in sorted(refused.items()):
            print("%s newly refused: from %s to %s: %d" % (mode, ka, b, c))
        print("%s differed and now agree: %d" % (mode, sum(to_agree.values())))
        for fa, c in sorted(to_agree.items()):
            print("%s differed and now agree: functions %s: %d" % (mode, fa, c))
        print("%s outcome changed within its class: %d" % (mode, sum(within.values())))
        for (a, b), c in sorted(within.items()):
            print("%s outcome changed within its class: %s -> %s: %d" % (mode, a, b, c))
    with open(keys_out, "x", encoding="ascii") as handle:
        for k in keys:
            handle.write("\t".join(k) + "\n")


if __name__ == "__main__":
    main()
