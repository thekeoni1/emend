#!/usr/bin/env python3
# Counts the calls of the two newer functions stored without a prefix, over
# every part of every workbook of a directory (specs/0074 ruling A 3).
# Prints the workbooks read and the two counts, and nothing else: no name, no
# text. Every part is searched, not only the formulas, in any case and with
# any prefix, so the counts can only be too high.
import re, sys, zipfile
from pathlib import Path
N = [re.compile(rb"NETWORKDAYS\.INTL\s*\(", re.I), re.compile(rb"WORKDAY\.INTL\s*\(", re.I)]
books, counts = 0, [0, 0]
for p in sorted(Path(sys.argv[1]).iterdir()):
    with zipfile.ZipFile(p) as z:
        for i in z.infolist():
            b = z.read(i)
            if b[:2] in (b"\xff\xfe", b"\xfe\xff"):
                b = b.decode("utf-16").encode()
            for k, r in enumerate(N):
                counts[k] += len(r.findall(b))
    books += 1
print(f"workbooks {books}\nNETWORKDAYS.INTL {counts[0]}\nWORKDAY.INTL {counts[1]}")
