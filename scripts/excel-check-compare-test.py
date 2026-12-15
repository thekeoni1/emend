#!/usr/bin/env python3
"""The test of scripts/excel-check-compare.py (specs/0058-excel-check-and-
release-0-2-0.md, P2 point 6: "The comparison is a script with a test").

usage: excel-check-compare-test.py

Writes fictional results files in a temporary directory, in the form
scripts/excel-check-open.ps1 writes in its read and excel modes, runs the
comparison on them and asserts each output row: an equal cell, a cell whose
text differs, one whose shown value alone differs, a width wider than
Excel's fit, one narrower, one equal, an item in one file alone on each side,
an open-error and a read-error. Then each refusal: another header, a line
with another number of fields, an item named twice, a width that is not a
number, an existing --out; each exits 2 and writes nothing.

Prints one line per assertion, "ok" or "FAIL" then what was asserted, and a
last line "excel-check-compare-test: PASS" or "excel-check-compare-test:
FAIL"; exits 0 or 1. Everything it writes is fictional.

Change 1 (specs/0066, ruling C 8): the set11 mode on fictional files, one
line for each class it gives, its gates, a read11 row, the eight controls of
set11-controls, and two refusals.
"""
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.realpath(__file__))
SCRIPT = os.path.join(HERE, "excel-check-compare.py")
HEAD = "case\tfile\tsheet\tkind\titem\ttext\tshown\tstored\tfitted\tmessage"
FAILS = []


def say(ok, what):
    print("%s %s" % ("ok" if ok else "FAIL", what))
    if not ok:
        FAILS.append(what)


def line(case, sheet, kind, item, text="", shown="", stored="", fitted="", message=""):
    return "\t".join((case, "f.xlsx", sheet, kind, item, text, shown, stored, fitted, message))


def write(path, lines, crlf=False):
    end = "\r\n" if crlf else "\n"
    with open(path, "w", newline="") as handle:
        handle.write(end.join([HEAD] + lines) + end)


def run(tmp, read_lines, excel_lines, out="out.tsv", crlf=False):
    r, e, o = (os.path.join(tmp, n) for n in ("read.txt", "excel.txt", out))
    write(r, read_lines, crlf)
    write(e, excel_lines, crlf)
    done = subprocess.run([sys.executable, "-I", "-B", SCRIPT, r, e, "--out", o],
                          capture_output=True, text=True)
    rows = None
    if os.path.exists(o):
        with open(o) as handle:
            rows = [l.split("\t") for l in handle.read().split("\n") if l]
    return done, rows


def main():
    with tempfile.TemporaryDirectory() as tmp:
        read_lines = [
            line("1a", "Main", "cell", "A2", "='New Data'!B2*2", "20"),
            line("1a", "Main", "cell", "A3", "=SUM('New Data'!B2:B4)", "60"),
            line("1a", "Main", "cell", "A4", "=A1", "5"),
            line("5", "Text", "width", "A", "", "", "12.5"),
            line("5", "Text", "width", "B", "", "", "8.25"),
            line("5", "Text", "width", "C", "", "", "10"),
            line("9", "History", "cell", "A1", "x", "x"),
            line("2", "Main", "cell", "A2", "open-error", "", "", "", "a fictional message"),
            line("2", "Main", "cell", "A3", "=1", "1"),
        ]
        excel_lines = [
            line("1a", "Main", "cell", "A2", "='New Data'!B2*2", "20"),
            line("1a", "Main", "cell", "A3", "=SUM(New_Data!B2:B4)", "60"),
            line("1a", "Main", "cell", "A4", "=A1", "6"),
            line("5", "Text", "width", "A", "", "", "8.43", "11.25"),
            line("5", "Text", "width", "B", "", "", "8.43", "9.5"),
            line("5", "Text", "width", "C", "", "", "8.43", "10"),
            line("4", "Rules", "rule", "1", "=B2>5", "B2:B9"),
            line("2", "Main", "cell", "A2", "=#REF!B2", "#REF!"),
            line("2", "Main", "cell", "A3", "read-error", "", "", "", "a fictional message"),
        ]
        done, rows = run(tmp, read_lines, excel_lines, crlf=True)
        say(done.returncode == 0, "the comparison exits 0 (CRLF input, as PowerShell writes)")
        say(done.stdout.strip() == "rows 10; equal 2, differs 4, missing 2, error 2",
            "it prints the counts: %r" % done.stdout.strip())
        say(rows is not None and rows[0][4] == "result" and len(rows) == 11, "a header and ten rows")
        got = {tuple(r[:4]): r for r in (rows or [])[1:]}

        def check(key, result, what, **cols):
            r = got.get(key)
            ok = r is not None and r[4] == result
            names = ("case", "sheet", "kind", "item", "result", "emend_text", "excel_text", "emend_shown",
                     "excel_shown", "emend_width", "excel_stored", "excel_fit", "digits")
            for name, value in cols.items():
                ok = ok and r[names.index(name)] == value
            say(ok, what)

        check(("1a", "Main", "cell", "A2"), "equal", "an equal cell is equal")
        check(("1a", "Main", "cell", "A3"), "differs", "a text that differs differs",
              emend_text="=SUM('New Data'!B2:B4)", excel_text="=SUM(New_Data!B2:B4)")
        check(("1a", "Main", "cell", "A4"), "differs", "a shown value alone that differs differs",
              emend_shown="5", excel_shown="6")
        check(("5", "Text", "width", "A"), "differs", "a width wider than Excel's fit: +1.25 digits",
              emend_width="12.5", excel_stored="8.43", excel_fit="11.25", digits="1.25")
        check(("5", "Text", "width", "B"), "differs", "a width narrower than Excel's fit: -1.25 digits",
              digits="-1.25")
        check(("5", "Text", "width", "C"), "equal", "an equal width is equal, 0.00 digits", digits="0.00")
        check(("9", "History", "cell", "A1"), "missing", "an item in the read file alone is missing",
              excel_text="")
        check(("4", "Rules", "rule", "1"), "missing", "an item in the excel file alone is missing",
              emend_text="", excel_text="=B2>5")
        check(("2", "Main", "cell", "A2"), "error", "an open-error is an error")
        check(("2", "Main", "cell", "A3"), "error", "a read-error is an error")
        order = [tuple(r[:4]) for r in (rows or [])[1:]]
        say(order[-1:] == [("4", "Rules", "rule", "1")], "the excel file's extra item comes last")

        refusals = [
            ("another header", lambda r: r.replace(HEAD, HEAD.replace("shown", "seen"))),
            ("a line with another number of fields", lambda r: r + "1a\tf\tMain\tcell\n"),
            ("an item named twice", lambda r: r + line("9", "History", "cell", "A1", "x", "x") + "\n"),
        ]
        for n, (what, change) in enumerate(refusals):
            sub = os.path.join(tmp, "r%d" % n)
            os.mkdir(sub)
            write(os.path.join(sub, "read.txt"), read_lines)
            write(os.path.join(sub, "excel.txt"), excel_lines)
            path = os.path.join(sub, "read.txt")
            with open(path) as handle:
                text = handle.read()
            with open(path, "w") as handle:
                handle.write(change(text))
            out = os.path.join(sub, "out.tsv")
            done = subprocess.run([sys.executable, "-I", "-B", SCRIPT, path, os.path.join(sub, "excel.txt"),
                                   "--out", out], capture_output=True, text=True)
            say(done.returncode == 2 and done.stderr.startswith("error: ") and not os.path.exists(out),
                "refused, exit 2, nothing written: %s" % what)
        sub = os.path.join(tmp, "w")
        os.mkdir(sub)
        done, rows = run(sub, [line("5", "T", "width", "A", "", "", "wide")],
                         [line("5", "T", "width", "A", "", "", "8.43", "9")])
        say(done.returncode == 2 and rows is None, "refused, exit 2, nothing written: a width that is not a number")
        done = subprocess.run([sys.executable, "-I", "-B", SCRIPT, os.path.join(tmp, "read.txt"),
                               os.path.join(tmp, "excel.txt"), "--out", os.path.join(tmp, "out.tsv")],
                              capture_output=True, text=True)
        say(done.returncode == 2 and "already there" in done.stderr, "refused, exit 2: an existing --out")
    set11()
    print("excel-check-compare-test: %s" % ("FAIL" if FAILS else "PASS"))
    return 1 if FAILS else 0


# Change 1 (specs/0066, ruling C 8): the set11 and set11-controls modes, on
# fictional results files.
E_HEAD = "case\tfile\tsheet\tcell\tphase\tkind\tvalue\tclass\tflag"
X_HEAD = ("case\tfile\tsheet\tcell\tphase\tkind\tvalue\tformula\tformula2\thasarray\thasspill"
          "\tmessage")
M_LINES = ["# set m11", "case\tfile\tgroup\tbuilt\tsheet\tcell\tedits"]
C_LINES = ["case\titem\tfile\tsheet\tcell\tformula\trule\tsource"]


def e11(case, file, phase, kind, value, cls="written"):
    return "\t".join((case, file, "S", "A1", phase, kind, value, cls, "untouched"))


def x11(case, file, phase, kind, value, spill="False", message="", formula="=1"):
    return "\t".join((case, file, "S", "A1", phase, kind, value, formula, "=1", "False", spill, message))


def write11(path, head, lines):
    with open(path, "w", newline="") as handle:
        handle.write("\n".join(([head] if head else []) + lines) + "\n")


def set11():
    # (case, item, file, group, edits)
    cases = [("Fa", "F01", "f.xlsx", "function", "none"), ("Fb", "F01", "f.xlsx", "function", "none"),
             ("Fc", "F01", "f.xlsx", "function", "none"), ("Fd", "F01", "f.xlsx", "function", "none"),
             ("Fe", "F01", "f.xlsx", "function", "none"), ("Ff", "F01", "f.xlsx", "function", "none"),
             ("Fg", "F01", "f.xlsx", "function", "none"), ("Fh", "F01", "f.xlsx", "function", "none"),
             ("Fi", "F01", "f.xlsx", "function", "none"), ("Ca", "C", "f.xlsx", "function", "none"),
             ("Ra", "R12", "f.xlsx", "rule", "none"), ("Ya", "R9", "eye.xlsx", "eye", "none"),
             ("Ga", "G1", "r.xlsx", "recalc", "yes"), ("Gb", "G1", "r.xlsx", "recalc", "yes"),
             ("Ha", "G2", "h.xlsx", "recalc", "yes"),
             # G 8: a created cell, a cycle file, a repaired file, probes.
             ("Na", "R82", "n.xlsx", "prompt", "yes"), ("Ka", "R79", "k.xlsx", "cycle", "none"),
             ("Kb", "R79", "k.xlsx", "cycle", "none"), ("Qa", "R1", "q.xlsx", "rule", "none"),
             ("Pa", "R14", "pa.xlsx", "probe", "none"), ("Pb", "R14", "pb.xlsx", "probe", "none"),
             ("Pc", "R14", "pc.xlsx", "probe", "none"), ("Pd", "R14", "pd.xlsx", "probe", "none")]
    manifest = M_LINES + ["\t".join((c, f, g, "calls", "S", "A1", e)) for c, _, f, g, e in cases]
    case_lines = C_LINES + ["\t".join((c, i, f, "S", "A1", "=1", "r", "list")) for c, i, f, _, _ in cases]
    emend = [e11("Fa", "f.xlsx", "post", "n", "0.30000000000000004"),
             e11("Fb", "f.xlsx", "post", "n", "0.1"),
             e11("Fc", "f.xlsx", "post", "n", "2.0"),
             e11("Fd", "f.xlsx", "post", "n", "2.0"),
             e11("Fe", "f.xlsx", "post", "s", "x\\u00E9"),
             e11("Ff", "f.xlsx", "post", "n", "1.0"),
             e11("Fg", "f.xlsx", "post", "n", "1.0"),
             e11("Fh", "f.xlsx", "post", "b", "TRUE"),
             e11("Ca", "f.xlsx", "post", "n", "3.0"),
             e11("Ra", "f.xlsx", "post", "-", "", "refused:name"),
             e11("Ya", "eye.xlsx", "post", "-", "", "refused:argument_count"),
             e11("Ga", "r.xlsx", "pre", "n", "1.0"), e11("Ga", "r.xlsx", "post", "n", "2.0"),
             e11("Gb", "r.xlsx", "pre", "n", "5.0"), e11("Gb", "r.xlsx", "post", "n", "6.0"),
             e11("Ha", "h.xlsx", "pre", "n", "1.0"), e11("Ha", "h.xlsx", "post", "n", "2.0"),
             e11("Na", "n.xlsx", "post", "n", "5.0"),
             e11("Ka", "k.xlsx", "post", "-", "", "refused:cycle"),
             e11("Kb", "k.xlsx", "post", "n", "3.0"),
             e11("Qa", "q.xlsx", "post", "n", "1.0"),
             e11("Pa", "pa.xlsx", "post", "n", "1.0"), e11("Pb", "pb.xlsx", "post", "n", "1.0"),
             e11("Pc", "pc.xlsx", "post", "n", "1.0"), e11("Pd", "pd.xlsx", "post", "n", "1.0")]
    excel = [x11("Fa", "f.xlsx", "post", "n", "0.30000000000000004"),
             x11("Fb", "f.xlsx", "post", "n", "0.10000000000000001"),
             x11("Fc", "f.xlsx", "post", "n", "2.0000000000000004"),
             x11("Fd", "f.xlsx", "post", "n", "2.0000000000001"),
             x11("Fe", "f.xlsx", "post", "s", "x\\u00E9"),
             x11("Ff", "f.xlsx", "post", "s", "1"),
             x11("Fg", "f.xlsx", "post", "n", "1", spill="True"),
             x11("Fh", "f.xlsx", "post", "s", "not computed"),
             x11("Ca", "f.xlsx", "post", "n", "4"),
             x11("Ra", "f.xlsx", "post", "n", "1"),
             x11("Ya", "eye.xlsx", "-", "open-error", "", message="cannot open"),
             x11("Ga", "r.xlsx", "pre", "n", "9"), x11("Ga", "r.xlsx", "post", "n", "10"),
             x11("Gb", "r.xlsx", "pre", "n", "5"), x11("Gb", "r.xlsx", "post", "n", "7"),
             x11("Ha", "h.xlsx", "pre", "n", "1"), x11("Ha", "h.xlsx", "post", "n", "3"),
             x11("Zz", "f.xlsx", "post", "n", "1"),
             x11("Na", "n.xlsx", "pre", "empty", "", formula=""), x11("Na", "n.xlsx", "post", "n", "5"),
             x11("Ka", "k.xlsx", "post", "s", "not computed"),
             x11("Kb", "k.xlsx", "post", "s", "not computed"),
             x11("Qa", "q.xlsx", "post", "n", "1", message="repaired; first: bad"),
             x11("Pa", "pa.xlsx", "post", "n", "1", message="repaired; first: bad", formula=""),
             x11("Pb", "pb.xlsx", "post", "n", "1", message="repaired; first: bad"),
             x11("Pc", "pc.xlsx", "post", "n", "2", message="repaired; first: bad"),
             x11("Pd", "pd.xlsx", "-", "open-error", "", message="bad; repair: worse")]
    want = {("Fa", "post"): "same_double", ("Fb", "post"): "same_double",
            ("Fc", "post"): "digits_15", ("Fd", "post"): "differ_value", ("Fe", "post"): "same",
            ("Ff", "post"): "differ_kind", ("Fg", "post"): "array", ("Fh", "post"): "not_calculated",
            ("Fi", "post"): "missing", ("Ca", "post"): "control_differ", ("Ra", "post"): "refused",
            ("Ya", "post"): "eye", ("Ga", "pre"): "pre_differ",
            ("Ga", "post"): "after_pre_differ", ("Gb", "pre"): "same_double",
            ("Gb", "post"): "after_pre_differ", ("Ha", "pre"): "same_double",
            ("Ha", "post"): "recalc_differ", ("Zz", "post"): "missing",
            ("Na", "pre"): "created", ("Na", "post"): "same_double", ("Ka", "post"): "refused",
            ("Kb", "post"): "not_calculated", ("Qa", "post"): "repaired", ("Pa", "post"): "not_loaded",
            ("Pb", "post"): "same_double", ("Pc", "post"): "differ_value",
            ("Pd", "post"): "not_loaded"}
    emend.append(e11("Fi", "f.xlsx", "post", "n", "1.0"))
    with tempfile.TemporaryDirectory() as tmp:
        paths = {n: os.path.join(tmp, n) for n in ("e.txt", "x.txt", "m.tsv", "c.tsv", "r.txt", "o.tsv",
                                                   "d.tsv")}
        write11(paths["d.tsv"], "file\tsheet\tcell\tkind\tvalue", ["n.xlsx\tS\tA1\tf\t=1"])
        write11(paths["e.txt"], E_HEAD, emend)
        write11(paths["x.txt"], X_HEAD, excel)
        write11(paths["m.tsv"], None, manifest)
        write11(paths["c.tsv"], None, case_lines)
        write11(paths["r.txt"], X_HEAD, [x11("Fa", "f.xlsx", "read", "n", "7")])
        base = [sys.executable, "-I", "-B", SCRIPT]
        done = subprocess.run(base + ["set11", paths["e.txt"], paths["x.txt"], "--manifest", paths["m.tsv"],
                                      "--cases", paths["c.tsv"], "--edits", paths["d.tsv"], "--read11", paths["r.txt"], "--out",
                                      paths["o.tsv"]], capture_output=True, text=True)
        say(done.returncode == 0, "set11 exits 0")
        with open(paths["o.tsv"]) as handle:
            rows = [l.split("\t") for l in handle.read().split("\n") if l]
        head = rows[0]
        got = {}
        for r in rows[1:]:
            d = dict(zip(head, r))
            got[(d["source"], d["case"], d["phase"])] = d
        for (case, phase), cls in sorted(want.items()):
            d = got.get(("excel11", case, phase))
            say(d is not None and d["class"] == cls, "set11 %s %s is %s" % (case, phase, cls))
        say(got[("excel11", "Ga", "post")]["note"] == "pre_differ: Ga",
            "set11 an after_pre_differ row names its cause")
        gates = {k[1:]: d["gate"] for k, d in got.items() if k[0] == "excel11"}
        say(gates[("Ca", "post")] == "yes" and gates[("Ga", "pre")] == "yes"
            and gates[("Ra", "post")] == "no" and gates[("Ga", "post")] == "no"
            and gates[("Fg", "post")] == "no" and gates[("Ya", "post")] == "no"
            and ("Ya", "-") not in gates and gates[("Na", "pre")] == "no"
            and gates[("Ka", "post")] == "no" and gates[("Kb", "post")] == "yes"
            and gates[("Qa", "post")] == "no" and gates[("Pa", "post")] == "no"
            and gates[("Pd", "post")] == "no" and gates[("Pc", "post")] == "yes",
            "set11 gates as C 8 and G 8 give")
        say(got[("excel11", "Pd", "post")]["note"] == "bad; repair: worse",
            "set11 a probe that did not open carries both messages")
        r11 = got.get(("read11", "Fa", "read"))
        say(r11 is not None and r11["class"] == "differ_value" and r11["gate"] == "no",
            "set11 a read11 difference is recorded and gates nothing")
        say("gate " in done.stdout, "set11 prints the gate count")
        done = subprocess.run(base + ["set11-controls", paths["e.txt"], "--manifest", paths["m.tsv"],
                                      "--cases", paths["c.tsv"], "--edits", paths["d.tsv"]], capture_output=True, text=True)
        lines = [l for l in done.stdout.split("\n") if l.startswith("control ")]
        say(done.returncode == 0 and len(lines) == 18 and all(l.endswith(": yes") for l in lines),
            "set11-controls catches its eighteen controls")
        # Refusals: an existing --out; a manifest without its first line.
        done = subprocess.run(base + ["set11", paths["e.txt"], paths["x.txt"], "--manifest", paths["m.tsv"],
                                      "--cases", paths["c.tsv"], "--edits", paths["d.tsv"], "--out", paths["o.tsv"]],
                              capture_output=True, text=True)
        say(done.returncode == 2 and "already there" in done.stderr, "set11 refused, exit 2: an existing --out")
        write11(paths["m.tsv"], None, manifest[1:])
        out2 = os.path.join(tmp, "o2.tsv")
        done = subprocess.run(base + ["set11", paths["e.txt"], paths["x.txt"], "--manifest", paths["m.tsv"],
                                      "--cases", paths["c.tsv"], "--edits", paths["d.tsv"], "--out", out2], capture_output=True, text=True)
        say(done.returncode == 2 and not os.path.exists(out2),
            "set11 refused, exit 2, nothing written: a manifest without # set m11")


if __name__ == "__main__":
    sys.exit(main())
