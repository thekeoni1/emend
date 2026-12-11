# Ruling D 2: in every output file of the manifest, every width row comes
# before every cell row. Reads the manifest (tab-separated, header line);
# column 3 is the output file, column 7 the item kind. Prints counts only.
import sys

def late_widths(body):
    files = {}
    for i, r in enumerate(body):
        files.setdefault(r[2], []).append((i, r[6]))
    with_w = bad = 0
    for items in files.values():
        w = [i for i, k in items if k == "width"]
        c = [i for i, k in items if k == "cell"]
        if w:
            with_w += 1
            if c and max(w) > min(c):
                bad += 1
    return len(files), with_w, bad

rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="ascii")]
head, body = rows[0], rows[1:]
assert head[2] == "output" and head[6] == "kind", head
kinds = {}
for r in body:
    kinds[r[6]] = kinds.get(r[6], 0) + 1
print("manifest rows after the header:", len(body))
print("kinds:", " ".join(f"{k}={v}" for k, v in sorted(kinds.items())))
n, with_w, bad = late_widths(body)
print("output files:", n, "with width rows:", with_w)
print("files where a width row follows a cell row:", bad)
planted = [["", "", "x.xlsx", "", "", "", "width"], ["", "", "x.xlsx", "", "", "", "cell"],
           ["", "", "x.xlsx", "", "", "", "width"]]
print("control, the same function on a planted width after a cell, files counted:", late_widths(planted)[2])
