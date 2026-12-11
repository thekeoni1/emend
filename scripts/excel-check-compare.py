#!/usr/bin/env python3
"""emend Excel check: the comparison of the opener's two modes
(specs/0058-excel-check-and-release-0-2-0.md, "The set, the scripts and the
stage (P2)" and the brief's points 5 and 6).

Usage: scripts/excel-check-compare.py <results-read.txt> <results-excel.txt> --out <file>

Reads the two results files scripts/excel-check-open.ps1 writes in its read
and excel modes (columns case, file, sheet, kind, item, text, shown, stored,
fitted, message) and writes one tab-separated row per item, keyed by case,
sheet, kind and item, in the read file's order, under the header

    case sheet kind item result emend_text excel_text emend_shown excel_shown
    emend_width excel_stored excel_fit digits

For a width the row compares emend's width, the stored width the read mode
saw in emend's output, with the width after Excel's own fit; digits is the
first minus the second, in the column width's own unit, one digit of the
default font, to two places. result is equal or differs (for a width: equal
when digits is 0.00); missing when the item is in one file alone (excel_*
or emend_* empty then); error when either side holds open-error or
read-error. It classes nothing further: planning classes the differences
(point 6).

Prints counts only: rows, and each result's count. Standard library only.
Errors print one "error: " line and exit 2; nothing is written then.
"""

import argparse
import os
import sys

OUT = ("case", "sheet", "kind", "item", "result", "emend_text", "excel_text", "emend_shown",
       "excel_shown", "emend_width", "excel_stored", "excel_fit", "digits")
ERRORS = ("open-error", "read-error")


class Refused(Exception):
    pass


def read(path):
    """[(key, fields)] in file order; key (case, sheet, kind, item)."""
    with open(path, newline="", encoding="ascii") as handle:
        lines = handle.read().split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    lines = [line.rstrip("\r") for line in lines]
    if not lines:
        raise Refused("a results file is empty")
    head = lines[0].split("\t")
    want = ["case", "file", "sheet", "kind", "item", "text", "shown", "stored", "fitted", "message"]
    if head != want:
        raise Refused("a results file has another header")
    rows, seen = [], set()
    for line in lines[1:]:
        cells = line.split("\t")
        if len(cells) != len(want):
            raise Refused("a results line has another number of fields")
        row = dict(zip(want, cells))
        key = (row["case"], row["sheet"], row["kind"], row["item"])
        if key in seen:
            raise Refused("a results file names an item twice")
        seen.add(key)
        rows.append((key, row))
    return rows


def number(text):
    try:
        return float(text)
    except ValueError:
        raise Refused("a width is not a number") from None


def compare(emend, excel):
    """The output rows, in the read file's order, then the excel file's
    items the read file lacks."""
    other = dict(excel)
    out = []
    for key, mine in emend:
        theirs = other.pop(key, None)
        out.append(row(key, mine, theirs))
    for key, theirs in excel:
        if key in other:
            out.append(row(key, None, theirs))
    return out


def row(key, mine, theirs):
    m = mine or {}
    t = theirs or {}
    width = key[2] == "width"
    digits = ""
    if mine is None or theirs is None:
        result = "missing"
    elif m["text"] in ERRORS or t["text"] in ERRORS:
        result = "error"
    elif width:
        d = number(m["stored"]) - number(t["fitted"])
        digits = "%.2f" % d
        if digits == "-0.00":
            digits = "0.00"
        result = "equal" if digits == "0.00" else "differs"
    else:
        same = (m["text"], m["shown"]) == (t["text"], t["shown"])
        result = "equal" if same else "differs"
    return key + (result, m.get("text", ""), t.get("text", ""), m.get("shown", ""), t.get("shown", ""),
                  m.get("stored", "") if width else "", t.get("stored", "") if width else "",
                  t.get("fitted", "") if width else "", digits)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("read")
    parser.add_argument("excel")
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    try:
        if os.path.exists(args.out):
            raise Refused("--out is already there")
        rows = compare(read(args.read), read(args.excel))
        with open(args.out, "x", encoding="ascii", newline="") as handle:
            handle.write("\t".join(OUT) + "\n")
            for r in rows:
                handle.write("\t".join(r) + "\n")
    except Refused as err:
        print("error: %s" % err, file=sys.stderr)
        return 2
    except (OSError, UnicodeError) as err:
        print("error: cannot read or write a file (%s)" % type(err).__name__, file=sys.stderr)
        return 2
    counts = {}
    for r in rows:
        counts[r[4]] = counts.get(r[4], 0) + 1
    print("rows %d; %s" % (len(rows), ", ".join("%s %d" % (k, counts.get(k, 0))
                                                for k in ("equal", "differs", "missing", "error"))))
    return 0


if __name__ == "__main__":
    sys.exit(main())
