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
    print("excel-check-compare-test: %s" % ("FAIL" if FAILS else "PASS"))
    return 1 if FAILS else 0


if __name__ == "__main__":
    sys.exit(main())
