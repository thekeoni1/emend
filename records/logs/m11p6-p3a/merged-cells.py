"""M11 part 6 P3a, ruling G 10: of the corpus cells that agreed and now
differ, how many hold a formula that is exactly a reference to a merged
range (the three cells of ruling G 3), as the design note's merged2.py
read them.

Usage: merged-cells.py <corpus dir> <keys>

<keys> holds lines mode, workbook id, sheet hash (FNV-1a 64 of the
sheet's name in lower case, UTF-8), row, column, as transitions.py writes
them. Prints counts and workbook ids alone: no formula, value or sheet
name. Standard library only.
"""
import os
import re
import sys
import zipfile


def fnv1a(data):
    h = 0xcbf29ce484222325
    for b in data:
        h ^= b
        h = (h * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
    return "%016x" % h


def col(s):
    n = 0
    for ch in s:
        n = n * 26 + ord(ch) - 64
    return n


def a1(row, column):
    s = ""
    while column:
        column, r = divmod(column - 1, 26)
        s = chr(65 + r) + s
    return "%s%d" % (s, row)


def unxml(s):
    return (s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", '"')
            .replace("&apos;", "'").replace("&amp;", "&"))


def sheets_of(z):
    wb = z.read("xl/workbook.xml").decode("utf-8", "replace")
    rels = z.read("xl/_rels/workbook.xml.rels").decode("utf-8", "replace")
    rid = {}
    for tag in re.findall(r"<Relationship [^>]*>", rels):
        i = re.search(r'Id="([^"]+)"', tag)
        t = re.search(r'Target="([^"]+)"', tag)
        if i and t:
            rid[i.group(1)] = t.group(1)
    out = {}
    for tag in re.findall(r"<sheet [^>]*>", wb):
        name = re.search(r'name="([^"]*)"', tag)
        r = re.search(r'r:id="([^"]+)"', tag)
        if not name or not r:
            continue
        t = rid.get(r.group(1), "").lstrip("/")
        t = t if t.startswith("xl/") else "xl/" + t
        if t in z.namelist():
            out[unxml(name.group(1))] = z.read(t).decode("utf-8", "replace")
    return out


def main():
    corpus, keys = sys.argv[1], sys.argv[2]
    rows = [l.rstrip("\n").split("\t") for l in open(keys, encoding="ascii") if l.strip()]
    found = merged = unread = 0
    books = {}
    for mode, wid, sh, row, column in rows:
        path = None
        for ext in (".xlsx", ".xlsm", ".xltx"):
            if os.path.isfile(os.path.join(corpus, wid + ext)):
                path = os.path.join(corpus, wid + ext)
        if path is None:
            unread += 1
            continue
        z = zipfile.ZipFile(path)
        sheets = sheets_of(z)
        by_hash = {fnv1a(n.lower().encode("utf-8")): n for n in sheets}
        name = by_hash.get(sh)
        if name is None:
            unread += 1
            continue
        body = sheets[name]
        ref = a1(int(row), int(column))
        m = re.search(r'<c r="%s"[^>]*>(.*?)</c>' % ref, body, re.S)
        f = re.search(r"<f[^>]*>(.*?)</f>", m.group(1), re.S) if m else None
        if not f:
            unread += 1
            continue
        found += 1
        text = unxml(f.group(1)).strip()
        mm = re.fullmatch(r"(?:'?([^'!]+)'?!)?(\$?[A-Z]+\$?[0-9]+):(\$?[A-Z]+\$?[0-9]+)", text)
        if not mm:
            continue
        target = mm.group(1) or name
        span = (mm.group(2).replace("$", ""), mm.group(3).replace("$", ""))
        ranges = set(tuple(x.split(":")) for x in
                     re.findall(r'<mergeCell ref="([^"]+)"', sheets.get(target, "")))
        if span in ranges:
            merged += 1
            books[(mode, wid)] = books.get((mode, wid), 0) + 1
    print("keys %d; formula read %d; not read %d; exactly a merged range %d"
          % (len(rows), found, unread, merged))
    for (mode, wid), c in sorted(books.items()):
        print("exactly a merged range: %s workbook %s: %d" % (mode, wid, c))


if __name__ == "__main__":
    main()
