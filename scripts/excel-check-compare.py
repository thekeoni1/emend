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

Change 1 (specs/0066-excel-check-and-release-0-3-0.md, "The set, the scripts
and the stage (P2)" and planning's ruling C 3 and C 8): two modes for the set
of Milestone 11, chosen by a first word; the mode above is unchanged.

    excel-check-compare.py set11 <results-emend.txt> <results-excel11.txt>
        --manifest <manifest.tsv> --cases <cases.tsv> --edits <edits.tsv>
        --out <file> [--read11 <results-read11.txt>]
    excel-check-compare.py set11-controls <results-emend.txt>
        --manifest <manifest.tsv> --cases <cases.tsv> --edits <edits.tsv>

set11 writes one row per case and phase (pre, post; read for read11) with
one class:
- agree: same_double (the same double), digits_15 (equal to 15 significant
  digits, specs/0062 decision 1), same (a text, boolean or error by value and
  kind);
- gate: differ_value, differ_kind, missing (in one file alone), error (Excel
  could not open or read it), not_calculated (Excel holds the sentinel
  "not computed"), control_differ (a control cell of a proven function
  differs: the round stops), recalc_differ (a recalculation file's post
  value differs), pre_differ (a recalculation file's value before the edit
  differs from the input's, C 3);
- apart, gating nothing: array (Excel took the cell as an array formula:
  HasArray or HasSpill, A 7), refused (emend-calc refused or kept the cell by
  a ruling; Excel's value recorded, A 8), after_pre_differ (a post difference
  in a file that holds a pre_differ, counted once under that cause, C 3; the
  comparison does not trace references, so every post difference of such a
  file is put here and the row names the pre_differ cases), eye (error in a
  file Excel would not write, A 3);
- read11 rows are recorded under the same classes and gate nothing (C 7).
The columns: source, case, item, file, sheet, cell, phase, class, gate,
emend_kind, emend_value, emend_class, excel_kind, excel_value,
excel_formula, excel_formula2, note. It prints the rows and each class's
count, and "gate N".

set11-controls plants copies of results-emend.txt as Excel's, one change
each, and runs set11's classing on each: a number moved in its 14th
significant digit (differ_value), one moved in its 16th (digits_15), a
number turned into its text (differ_kind), a line removed (missing), a line
marked HasSpill (array), a control cell changed (control_differ), a cell left
at the sentinel (not_calculated), a recalculation value before the edit
changed (pre_differ). It prints one line per control, "control <n> <name>:
yes" or ": no", and exits 1 if any is no.

Change 2 (specs/0066 ruling G 8, the design note's item d): both modes
take --edits <edits.tsv>, and set11 classes three things more, apart,
gating nothing:
- created: an Excel pre row of a cell an edit of kind f sets, with no pre
  row from emend, where Excel's value is empty (the cell held no formula
  before the edit); with any other value it stays missing;
- in group cycle alone, a cell emend refused or left stale (emend's kind
  -) where Excel holds the sentinel is refused; outside the group, or for
  a cell emend wrote, the sentinel stays not_calculated;
- repaired: a row whose message begins "repaired" (the opener opened the
  file only with repair); in group probe such a row is not_loaded when
  Excel's formula does not begin with "=" (Excel removed the formula),
  and is classed by its value as any other row when the formula is kept.
  A probe that did not open even with repair is not_loaded too.
set11-controls plants ten controls more, for these: numbers 9 to 18.
"""

import argparse
import math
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


SENTINEL = "not computed"
EDITS11 = ["file", "sheet", "cell", "kind", "value"]
EMEND11 = ["case", "file", "sheet", "cell", "phase", "kind", "value", "class", "flag"]
EXCEL11 = ["case", "file", "sheet", "cell", "phase", "kind", "value", "formula", "formula2",
           "hasarray", "hasspill", "message"]
OUT11 = ("source", "case", "item", "file", "sheet", "cell", "phase", "class", "gate",
         "emend_kind", "emend_value", "emend_class", "excel_kind", "excel_value",
         "excel_formula", "excel_formula2", "note")
GATE = ("differ_value", "differ_kind", "missing", "error", "not_calculated", "control_differ",
        "recalc_differ", "pre_differ")
CLASSES = ("same_double", "digits_15", "same") + GATE + ("array", "refused", "after_pre_differ",
                                                         "eye", "created", "repaired",
                                                         "not_loaded")


def table(path, want, skip_first=None):
    """The rows of a tab-separated file with the header want, as dicts in
    file order; skip_first, when given, must be the file's first line."""
    with open(path, newline="", encoding="ascii") as handle:
        lines = handle.read().split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    lines = [line.rstrip("\r") for line in lines]
    if skip_first is not None:
        if not lines or lines[0] != skip_first:
            raise Refused("a file does not begin with %r" % skip_first)
        lines = lines[1:]
    if not lines:
        raise Refused("a file is empty")
    head = lines[0].split("\t")
    if want is not None and head != want:
        raise Refused("a file has another header")
    rows = []
    for line in lines[1:]:
        cells = line.split("\t")
        if len(cells) != len(head):
            raise Refused("a line has another number of fields")
        rows.append(dict(zip(head, cells)))
    return rows


def keyed(rows, what):
    out = {}
    for r in rows:
        key = (r["case"], r["phase"])
        if key in out:
            raise Refused("%s names a case and phase twice" % what)
        out[key] = r
    return out


def fifteen(x):
    return float("%.15g" % x)


def value_class(mine, theirs):
    """same_double, digits_15, same, differ_value or differ_kind."""
    if mine["kind"] != theirs["kind"]:
        return "differ_kind"
    if mine["kind"] == "n":
        try:
            a, b = float(mine["value"]), float(theirs["value"])
        except ValueError:
            raise Refused("a number does not read") from None
        if a == b:
            return "same_double"
        if fifteen(a) == fifteen(b):
            return "digits_15"
        return "differ_value"
    return "same" if mine["value"] == theirs["value"] else "differ_value"


def created_cells(edits):
    """The (file, sheet, cell) each edit of kind f sets."""
    return {(e["file"], e["sheet"], e["cell"]) for e in edits if e["kind"] == "f"}


def classify(emend, excel, manifest, cases, edits, source="excel11"):
    """The rows of set11, for one Excel file (excel11 or read11)."""
    group = {m["case"]: m["group"] for m in manifest}
    created = created_cells(edits)
    item = {c["case"]: c["item"] for c in cases}
    mine, theirs = keyed(emend, "results-emend.txt"), keyed(excel, "the Excel results")
    if source == "read11":
        # The read mode reads each output once: against emend's post.
        mine = {(c, "read"): r for (c, p), r in mine.items() if p == "post"}
    # A file that did not open has one line a case, phase "-": it stands for
    # each of the case's phases.
    for (c, p), r in list(theirs.items()):
        if p == "-":
            del theirs[(c, p)]
            for (c2, p2) in mine:
                if c2 == c:
                    theirs[(c2, p2)] = dict(r, phase=p2)
    rows = []
    for key in list(mine) + [k for k in theirs if k not in mine]:
        m, t = mine.get(key), theirs.get(key)
        case, phase = key
        g = group.get(case, "")
        note = ""
        message = (t or {}).get("message", "")
        if m is None and t is not None and phase == "pre" and t["kind"] == "empty" and (
                t["file"], t["sheet"], t["cell"]) in created:
            cls = "created"
        elif m is None or t is None:
            cls = "missing"
        elif t["kind"] == "open-error" and g == "probe":
            cls = "not_loaded"
            note = message
        elif t["kind"] in ("open-error", "read-error"):
            cls = "eye" if g == "eye" else "error"
            note = message
        elif message.startswith("repaired") and g != "probe":
            cls = "repaired"
            note = message
        elif message.startswith("repaired") and not t.get("formula", "").startswith("="):
            cls = "not_loaded"
            note = message
        elif t.get("hasarray") == "True" or t.get("hasspill") == "True":
            cls = "array"
        elif g == "cycle" and m["kind"] == "-" and t["kind"] == "s" and t["value"] == SENTINEL:
            cls = "refused"
        elif t["kind"] == "s" and t["value"] == SENTINEL:
            cls = "not_calculated"
        elif m["kind"] == "-":
            cls = "refused"
        else:
            cls = value_class(m, t)
            if cls not in ("same_double", "digits_15", "same"):
                if item.get(case) == "C":
                    cls = "control_differ"
                elif phase == "pre":
                    cls = "pre_differ"
                elif g == "recalc" or (m.get("file", "") and has_edits(manifest, m["file"])):
                    cls = "recalc_differ"
        r = m or {}
        x = t or {}
        rows.append({
            "source": source, "case": case, "item": item.get(case, ""),
            "file": r.get("file", x.get("file", "")), "sheet": r.get("sheet", x.get("sheet", "")),
            "cell": r.get("cell", x.get("cell", "")), "phase": phase, "class": cls,
            "emend_kind": r.get("kind", ""), "emend_value": r.get("value", ""),
            "emend_class": r.get("class", ""), "excel_kind": x.get("kind", ""),
            "excel_value": x.get("value", ""), "excel_formula": x.get("formula", ""),
            "excel_formula2": x.get("formula2", ""), "note": note})
    # C 3: a post difference in a file that holds a pre_differ is counted
    # apart, under that cause.
    pre = {}
    for r in rows:
        if r["class"] == "pre_differ":
            pre.setdefault(r["file"], []).append(r["case"])
    for r in rows:
        if r["phase"] == "post" and r["file"] in pre and r["class"] in ("recalc_differ",
                                                                        "differ_value",
                                                                        "differ_kind"):
            r["class"] = "after_pre_differ"
            r["note"] = "pre_differ: " + ",".join(pre[r["file"]])
    for r in rows:
        r["gate"] = "yes" if (r["class"] in GATE and source == "excel11") else "no"
    return rows


def has_edits(manifest, file):
    return any(m["file"] == file and m["edits"] == "yes" for m in manifest)


def load11(args):
    emend = table(args.emend, EMEND11)
    manifest = table(args.manifest, None, skip_first="# set m11")
    cases = table(args.cases, None)
    edits = table(args.edits, EDITS11)
    return emend, manifest, cases, edits


def plant(emend):
    """A copy of emend's results as Excel's: each value as it stands, a
    refused cell given the number 0."""
    out = []
    for r in emend:
        kind, value = (r["kind"], r["value"]) if r["kind"] != "-" else ("n", "0")
        out.append({"case": r["case"], "file": r["file"], "sheet": r["sheet"], "cell": r["cell"],
                    "phase": r["phase"], "kind": kind, "value": value, "formula": "",
                    "formula2": "", "hasarray": "False", "hasspill": "False", "message": ""})
    return out


def controls(emend, manifest, cases, edits):
    """[(number, name, caught)] for the eight controls of C 8 and the ten of
    G 8."""
    item = {c["case"]: c["item"] for c in cases}
    group = {m["case"]: m["group"] for m in manifest}

    def first(test):
        for i, r in enumerate(emend):
            if test(r):
                return i
        raise Refused("the results hold no line a control needs")

    def plain(r):
        return (r["phase"] == "post" and item.get(r["case"]) != "C"
                and group.get(r["case"]) in ("function", "rule") and r["class"] == "written")

    def number_at(r):
        return plain(r) and r["kind"] == "n" and float(r["value"]) != 0

    def moved(r, by):
        x = float(r["value"])
        e = math.floor(math.log10(abs(x)))
        return repr(x + 10.0 ** (e - by))

    out = []

    def run(n, name, change, want, at, mine=None):
        planted = plant(emend)
        change(planted, at)
        rows = classify(mine or emend, planted, manifest, cases, edits)
        got = [r["class"] for r in rows if r["case"] == emend[at]["case"]
               and r["phase"] == emend[at]["phase"]]
        out.append((n, name, got == [want]))

    i = first(number_at)
    run(1, "a number moved in its 14th digit", lambda p, k: p[k].update(value=moved(emend[k], 13)),
        "differ_value", i)
    run(2, "a number moved in its 16th digit", lambda p, k: p[k].update(value=moved(emend[k], 15)),
        "digits_15", i)
    run(3, "a number turned into its text", lambda p, k: p[k].update(kind="s"), "differ_kind", i)
    run(4, "a line removed", lambda p, k: p.pop(k), "missing", i)
    run(5, "a line marked HasSpill", lambda p, k: p[k].update(hasspill="True"), "array", i)
    c = first(lambda r: item.get(r["case"]) == "C" and r["kind"] == "n")
    run(6, "a control cell changed", lambda p, k: p[k].update(value=repr(float(emend[k]["value"]) + 1)),
        "control_differ", c)
    run(7, "a cell left at the sentinel", lambda p, k: p[k].update(kind="s", value=SENTINEL),
        "not_calculated", i)
    q = first(lambda r: r["phase"] == "pre" and r["kind"] == "n")
    run(8, "a value before the edit changed", lambda p, k: p[k].update(value=repr(float(emend[k]["value"]) + 1)),
        "pre_differ", q)
    # G 8, item d 1: a cell an edit creates. Excel reads a pre row of it;
    # emend writes none.
    made = created_cells(edits)
    cell_case = {(m["file"], m["sheet"], m["cell"]): m["case"] for m in manifest}
    new = [cell_case[k] for k in sorted(made) if k in cell_case]
    a = first(lambda r: r["case"] in new and r["phase"] == "post"
              and not any(x["case"] == r["case"] and x["phase"] == "pre" for x in emend))

    def pre_row(value_kind, value):
        def change(p, k):
            p.append(dict(p[k], phase="pre", kind=value_kind, value=value))
        return change

    def run_pre(n, name, change, want, at, mine=None):
        planted = plant(emend)
        change(planted, at)
        rows = classify(mine or emend, planted, manifest, cases, edits)
        got = [r["class"] for r in rows if r["case"] == emend[at]["case"] and r["phase"] == "pre"]
        out.append((n, name, got == [want]))

    run_pre(9, "a pre row of a created cell, empty", pre_row("empty", ""), "created", a)
    run_pre(10, "a pre row of a created cell, a number", pre_row("n", "1"), "missing", a)
    b = first(lambda r: r["phase"] == "pre" and (r["file"], r["sheet"], r["cell"]) not in made)
    run(11, "a pre row of a cell no edit sets, gone from emend", lambda p, k: p[k].update(kind="empty", value=""),
        "missing", b, mine=[r for j, r in enumerate(emend) if j != b])
    # G 8, item d 2: a cycle cell both sides leave.
    sentinel = lambda p, k: p[k].update(kind="s", value=SENTINEL)
    c1 = first(lambda r: group.get(r["case"]) == "cycle" and r["kind"] == "-")
    run(12, "a cycle cell emend refused, Excel at the sentinel", sentinel, "refused", c1)
    c2 = first(lambda r: group.get(r["case"]) == "cycle" and r["kind"] != "-")
    run(13, "a cycle cell emend wrote, Excel at the sentinel", sentinel, "not_calculated", c2)
    c3 = first(lambda r: group.get(r["case"]) != "cycle" and r["kind"] == "-")
    run(14, "a refused cell outside group cycle, Excel at the sentinel", sentinel, "not_calculated", c3)
    # G 8, item d 3: a file opened only with repair.
    run(15, "a row of a repaired file", lambda p, k: p[k].update(message="repaired; first: x"),
        "repaired", i)
    pr = first(lambda r: group.get(r["case"]) == "probe" and r["kind"] == "n" and r["class"] == "written")
    run(16, "a probe repaired with its formula removed",
        lambda p, k: p[k].update(message="repaired; first: x", formula="7"), "not_loaded", pr)
    run(17, "a probe repaired with its formula kept",
        lambda p, k: p[k].update(message="repaired; first: x", formula="=1"), "same_double", pr)
    run(18, "a probe that does not open even with repair",
        lambda p, k: p[k].update(kind="open-error", value="", message="x; repair: y"), "not_loaded", pr)
    return out


def main11(argv):
    parser = argparse.ArgumentParser(prog="excel-check-compare.py " + argv[0])
    parser.add_argument("emend")
    if argv[0] == "set11":
        parser.add_argument("excel")
        parser.add_argument("--out", required=True)
        parser.add_argument("--read11")
    parser.add_argument("--manifest", required=True)
    parser.add_argument("--cases", required=True)
    parser.add_argument("--edits", required=True)
    args = parser.parse_args(argv[1:])
    try:
        emend, manifest, cases, edits = load11(args)
        if argv[0] == "set11-controls":
            results = controls(emend, manifest, cases, edits)
            for n, name, caught in results:
                print("control %d %s: %s" % (n, name, "yes" if caught else "no"))
            return 0 if all(c for _, _, c in results) else 1
        if os.path.exists(args.out):
            raise Refused("--out is already there")
        rows = classify(emend, table(args.excel, EXCEL11), manifest, cases, edits)
        if args.read11:
            rows += classify(emend, table(args.read11, EXCEL11), manifest, cases, edits, "read11")
        with open(args.out, "x", encoding="ascii", newline="") as handle:
            handle.write("\t".join(OUT11) + "\n")
            for r in rows:
                handle.write("\t".join(r[k] for k in OUT11) + "\n")
    except Refused as err:
        print("error: %s" % err, file=sys.stderr)
        return 2
    except (OSError, UnicodeError) as err:
        print("error: cannot read or write a file (%s)" % type(err).__name__, file=sys.stderr)
        return 2
    for source in ("excel11", "read11"):
        mine = [r for r in rows if r["source"] == source]
        if not mine:
            continue
        counts = {}
        for r in mine:
            counts[r["class"]] = counts.get(r["class"], 0) + 1
        print("%s rows %d; %s; gate %d" % (source, len(mine), ", ".join(
            "%s %d" % (k, counts.get(k, 0)) for k in CLASSES),
            sum(1 for r in mine if r["gate"] == "yes")))
    return 0


def main():
    if len(sys.argv) > 1 and sys.argv[1] in ("set11", "set11-controls"):
        return main11(sys.argv[1:])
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
