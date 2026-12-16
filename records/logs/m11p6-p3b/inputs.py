"""M11 part 6 P3b, ruling I 12: the set's inputs against round 2's.

Usage: inputs.py <round 2's input directory> <the new input directory>

For each workbook of both directories prints nothing when the bytes are
the same. For one that differs it prints each zip entry that differs and,
for a worksheet, each cell whose element differs: its reference, whether
its formula element is the same, and the old and new value elements. The
set is generated and fictional (tools/excel-set), so its formulas and
values may be printed. A last line counts the workbooks: same, differing,
and on one side alone. Standard library only.
"""
import os
import re
import sys
import zipfile

CELL = re.compile(r'<c r="([A-Z]+[0-9]+)"[^>]*?(?:/>|>(.*?)</c>)', re.S)
FORMULA = re.compile(r"<f[^>]*>.*?</f>|<f[^>]*/>", re.S)
VALUE = re.compile(r"<v[^>]*>.*?</v>|<v[^>]*/>", re.S)


def cells(xml):
    return {m.group(1): m.group(0) for m in CELL.finditer(xml)}


def first(pattern, text):
    m = pattern.search(text or "")
    return m.group(0) if m else "-"


def main():
    old_dir, new_dir = sys.argv[1], sys.argv[2]
    old = set(os.listdir(old_dir))
    new = set(os.listdir(new_dir))
    same = differ = 0
    for name in sorted(old & new):
        a = open(os.path.join(old_dir, name), "rb").read()
        b = open(os.path.join(new_dir, name), "rb").read()
        if a == b:
            same += 1
            continue
        differ += 1
        print("workbook %s differs" % name)
        za, zb = zipfile.ZipFile(os.path.join(old_dir, name)), zipfile.ZipFile(os.path.join(new_dir, name))
        if za.namelist() != zb.namelist():
            print("  the entries' names or order differ")
        for entry in za.namelist():
            if entry not in zb.namelist():
                continue
            x, y = za.read(entry), zb.read(entry)
            if x == y:
                continue
            print("  entry %s differs" % entry)
            if not entry.startswith("xl/worksheets/"):
                continue
            ca, cb = cells(x.decode("utf-8")), cells(y.decode("utf-8"))
            if sorted(ca) != sorted(cb):
                print("    the cells' references differ")
            changed = [r for r in ca if r in cb and ca[r] != cb[r]]
            for r in changed:
                fa, fb = first(FORMULA, ca[r]), first(FORMULA, cb[r])
                print("    cell %s formula %s %s; value old %s new %s"
                      % (r, "same" if fa == fb else "DIFFERS", fa, first(VALUE, ca[r]), first(VALUE, cb[r])))
            print("    cells changed: %d; formula elements changed among them: %d"
                  % (len(changed), sum(1 for r in changed if first(FORMULA, ca[r]) != first(FORMULA, cb[r]))))
            rest_a = CELL.sub("", x.decode("utf-8"))
            rest_b = CELL.sub("", y.decode("utf-8"))
            print("    the part outside the cells is %s" % ("the same" if rest_a == rest_b else "DIFFERENT"))
    print("workbooks: same %d, differ %d, round 2 alone %d, new alone %d"
          % (same, differ, len(old - new), len(new - old)))


if __name__ == "__main__":
    main()
