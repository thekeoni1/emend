#!/usr/bin/env python3
"""units-diff.py <start units> <end units> <start total> <end total>: what
moved between two builds of one probe, from the piece lists the attribution
script writes (--units). Bytes are code or constants with the unwind records.
By owner, then every named piece that is new, gone or of another size. The
part of the probe's section bytes that is in no piece is one row."""
import collections
import sys


def read(path):
    owners, names = collections.Counter(), collections.defaultdict(lambda: [0, 0])
    with open(path) as f:
        assert f.readline() == "section bytes unwind owner name\n"
        for line in f:
            sec, z, u, owner, name = line.rstrip("\n").split(" ", 4)
            n = int(z) + int(u)
            owners[owner] += n
            k = names[(owner, name if name != "-" else f"({sec}, no name)")]
            k[0] += 1
            k[1] += n
    return owners, names


(ao, an), (bo, bn) = read(sys.argv[1]), read(sys.argv[2])
at, bt = int(sys.argv[3]), int(sys.argv[4])
rest = "in no piece: padding, whole sections"
ao[rest], bo[rest] = at - sum(ao.values()), bt - sum(bo.values())
print("| Owner | Start | End | Moved |\n| --- | --- | --- | --- |")
for k in sorted(set(ao) | set(bo), key=lambda k: (bo[k] - ao[k], k)):
    if ao[k] != bo[k]:
        print(f"| {k} | {ao[k]} | {bo[k]} | {bo[k] - ao[k]} |")
assert sum(bo.values()) - sum(ao.values()) == bt - at
print(f"| **sum** | **{at}** | **{bt}** | **{bt - at}** |\n")
rows = [(bn[k][1] - an[k][1], k, an[k], bn[k]) for k in set(an) | set(bn) if an[k] != bn[k]]
rows.sort(key=lambda r: (-abs(r[0]), r[1]))
print(f"pieces that moved: {len(rows)}\n")
print("| Moved | Start (pieces) | End (pieces) | Owner | Piece |\n| --- | --- | --- | --- | --- |")
for d, (o, n), a, b in rows[:int(sys.argv[5]) if len(sys.argv) > 5 else None]:
    n = n.replace("|", "\\|")
    print(f"| {d} | {a[1]} ({a[0]}) | {b[1]} ({b[0]}) | {o} | `{n if len(n) <= 150 else n[:147] + '...'}` |")
