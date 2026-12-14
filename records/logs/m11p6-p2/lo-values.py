#!/usr/bin/env python3
"""LibreOffice's values for the set of Milestone 11, information only
(specs/0066 ruling C 9): for each line of manifest.tsv, the cell's cached
value in LibreOffice's recalculated copy of the file's input, written in the
form of the opener's results-excel11.txt, so that the comparison's set11
mode classes it. A file with edits gives phase pre (LibreOffice makes no
edit); any other file phase post. A copy that is missing gives open-error.

usage: lo-values.py <manifest.tsv> <copies dir> <out>

The copy of <file> is <copies dir>/<stem>-input.xlsx. Standard library
only; it prints one count line.
"""
import os
import sys
import zipfile
import xml.etree.ElementTree as ET

M = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
R = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}"
PR = "{http://schemas.openxmlformats.org/package/2006/relationships}"
HEAD = ("case\tfile\tsheet\tcell\tphase\tkind\tvalue\tformula\tformula2\thasarray\thasspill"
        "\tmessage")


def escape(text):
    out = []
    data =text.encode("utf-16-le", "surrogatepass")
    for i in range(0, len(data), 2):
        u = data[i] | (data[i + 1] << 8)
        if u == 92:
            out.append("\\\\")
        elif 32 <= u <= 126:
            out.append(chr(u))
        else:
            out.append("\\u%04X" % u)
    return "".join(out)


def text_of(si):
    return "".join(t.text or "" for t in si.iter(M + "t"))


class Book:
    def __init__(self, path):
        self.z = zipfile.ZipFile(path)
        wb = ET.fromstring(self.z.read("xl/workbook.xml"))
        rels = ET.fromstring(self.z.read("xl/_rels/workbook.xml.rels"))
        target = {r.get("Id"): r.get("Target") for r in rels.iter(PR + "Relationship")}
        self.parts = {}
        for s in wb.iter(M + "sheet"):
            t = target[s.get(R + "id")]
            t = t.lstrip("/")
            if not t.startswith("xl/"):
                t = "xl/" + t
            self.parts[s.get("name").lower()] = t
        self.shared = []
        if "xl/sharedStrings.xml" in self.z.namelist():
            sst = ET.fromstring(self.z.read("xl/sharedStrings.xml"))
            self.shared = [text_of(si) for si in sst.iter(M + "si")]
        self.sheets = {}

    def cell(self, sheet, ref):
        part = self.parts[sheet.lower()]
        if part not in self.sheets:
            cells = {}
            root = ET.fromstring(self.z.read(part))
            for c in root.iter(M + "c"):
                cells[c.get("r")] = c
            self.sheets[part] = cells
        c = self.sheets[part].get(ref)
        if c is None:
            return ("empty", "")
        t = c.get("t", "n")
        v = c.find(M + "v")
        if t == "inlineStr":
            return ("s", escape(text_of(c.find(M + "is"))))
        if v is None or v.text is None:
            return ("empty", "") if t != "str" else ("s", "")
        if t == "s":
            return ("s", escape(self.shared[int(v.text)]))
        if t == "str":
            return ("s", escape(v.text))
        if t == "b":
            return ("b", "TRUE" if v.text == "1" else "FALSE")
        if t == "e":
            return ("e", v.text)
        return ("n", repr(float(v.text)))


def main():
    manifest, copies, out = sys.argv[1:4]
    with open(manifest, encoding="ascii") as handle:
        lines = handle.read().split("\n")
    head = lines[1].split("\t")
    rows = [dict(zip(head, l.split("\t"))) for l in lines[2:] if l]
    books = {}
    written = [HEAD]
    counts = {}
    for r in rows:
        stem = r["file"][:-5]
        path = os.path.join(copies, stem + "-input.xlsx")
        phase = "pre" if r["edits"] == "yes" else "post"
        if r["file"] not in books:
            books[r["file"]] = Book(path) if os.path.exists(path) else None
        b = books[r["file"]]
        if b is None:
            kind, value, message = "open-error", "", "no copy"
        else:
            try:
                kind, value = b.cell(r["sheet"], r["cell"])
                message = ""
            except (KeyError, ValueError) as err:
                kind, value, message = "read-error", "", type(err).__name__
        counts[kind] = counts.get(kind, 0) + 1
        written.append("\t".join((r["case"], r["file"], r["sheet"], r["cell"], phase, kind, value,
                                  "", "", "False", "False", message)))
    with open(out, "x", encoding="ascii", newline="") as handle:
        handle.write("\n".join(written) + "\n")
    print("lo-values: %d lines; %s" % (len(written) - 1,
                                       ", ".join("%s %d" % kv for kv in sorted(counts.items()))))
    return 0


if __name__ == "__main__":
    sys.exit(main())
