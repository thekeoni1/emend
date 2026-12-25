"""P4's checks of the documents of 0.4.0 against their records (specs/0071
rulings V and W), run by the P4 driver. Prints one line a check, "ok <what>",
"no <what>" or "finding <what>" (a figure of a page that is not the run's),
and "info <what>".

Usage: python3 -I -B texts.py <repo> <before> <note> <applied> <values>
                                <ironcalc record>
<before> holds the texts at the commit before P4's; <note> is the accepted
design note; <applied> is a copy of <before> to which apply-docs.py applied
the note; <values> holds "<name>\t<figure>" lines, what this run measured.
"""
import re
import sys
from pathlib import Path

repo, before, note, applied = map(Path, sys.argv[1:5])
values = dict(l.split("\t") for l in Path(sys.argv[5]).read_text().splitlines())
TEXTS = ["README.md", "docs/calculation.md", "docs/measurements.md", "docs/autofit.md",
         "CHANGELOG.md", "crates/emend-calc/README.md"]
now = {f: (repo / f).read_text() for f in TEXTS + ["crates/emend-calc/src/lib.rs"]}
was = {f: (before / f).read_text() for f in TEXTS}
fails = findings = 0


def say(good, what):
    global fails
    print(("ok " if good else "no ") + what)
    fails += not good


def figure(good, what):
    global findings
    print(("ok " if good else "finding ") + what)
    findings += not good


def flat(s):
    return " ".join(s.split())


# The note's text is the pages' text, whitespace aside.
for f in ("docs/calculation.md", "CHANGELOG.md"):
    want = flat((applied / f).read_text())
    if f == "CHANGELOG.md":  # rulings W 7 and X 3, after the note
        a, b = "- Measured comparisons with", "published crates. No library code changed (`specs/0067"
        assert want.count(b) == 1 and want.count(a) == 1
        want = want.replace(b, "published crates. The comparisons changed no library code (`specs/0067")
        want = want.replace(a, "- The comparison with `ironcalc` 0.9.1, run again at this release's code "
                            f"(`{sys.argv[6]}`). Every count is the one of the first run. " + a)
    say(want == flat(now[f]),
        f"{f}: the text before P4 with the note applied"
        + (", and rulings W 7 and X 3's words" if f == "CHANGELOG.md" else "") + ", whitespace aside")
n = note.read_text()
part = {"README.md": n[n.index("\nREADME.md:\n"):n.index("\ncrates/emend-calc/README.md:\n")],
        "crates/emend-calc/README.md": n[n.index("\ncrates/emend-calc/README.md:\n"):n.index("\ncrates/emend-calc/src/lib.rs:\n")],
        "crates/emend-calc/src/lib.rs": n[n.index("\ncrates/emend-calc/src/lib.rs:\n"):n.index("\ndocs/autofit.md line 10")]}
for f, s in part.items():
    text = flat(re.sub(r"(?m)^//! ?", "", now[f]))
    news = [flat(x) for x in re.findall(r'(?:New|a bullet): "(.*?[.\]9])"', s, re.S)]
    olds = [flat(x) for x in re.findall(r'Now: "(.*?)"', s, re.S)]
    news = [x[4:] if x.startswith("... ") else x for x in news]
    olds = [x.strip(". ") for x in olds]
    gone = [x for x in news if x not in text]
    say(news and not gone, f"{f}: each of the note's {len(news)} new sentences stands in it")
    left = [x for x in olds if x in text]
    say(olds and not left, f"{f}: none of the note's {len(olds)} old sentences is left")
    for x in gone + left:
        print("info   " + x[:100])

# The example's function, less its comment and the flag lines, is the
# snippet of both READMEs (specs/0066 ruling P 7).
example = (repo / "crates/emend-calc/examples/recalculate.rs").read_text()
body = example[example.index("use emend::CellRef;"):example.index("fn main()")]
body = re.sub(r"    // No date is given.*?\n    // keeps its cached value\.\n", "", body, flags=re.S)
body = re.sub(r"    if let Flag::Set.*?\n    }\n", "", body, flags=re.S)
body = body.replace("use emend_calc::recalc::{self, Edit, Flag, To};", "use emend_calc::recalc::{self, Edit, To};").strip()
for f in ("README.md", "crates/emend-calc/README.md"):
    snippets = [s.strip() for s in re.findall(r"```rust\n(.*?)```", now[f], flags=re.S) if "edit_and_recalculate" in s]
    say(snippets == [body], f"{f}: the one recalculate snippet is the example's function less its comment and flag lines")

# Versions, dates, marks.
for f, k in (("README.md", 4), ("docs/calculation.md", 2), ("docs/autofit.md", 1), ("crates/emend-calc/README.md", 2)):
    lines = re.findall(r'(?m)^emend(?:-calc)? = .*"(0\.\d+)"', now[f])
    say(lines == ["0.4"] * k, f"{f}: its {k} install lines read 0.4")
say(not any(re.search(r"\bOPEN\b|@P4:", t) for t in now.values()), "no OPEN mark and no figure marker is left")
c = now["CHANGELOG.md"]
say(c.startswith("# Changelog\n\n## 0.4.0 (2026-12-26)\n") and "Unreleased" not in c.split("## 0.3.0")[0],
    "CHANGELOG.md: its first section is 0.4.0 (2026-12-26), and none is Unreleased")
w = was["CHANGELOG.md"]
say(c[c.index("\n## 0.3.0 "):] == w[w.index("\n## 0.3.0 "):], "CHANGELOG.md: from 0.3.0 on, byte for byte what it was")
i = w.index("- Measured comparisons with")
bullet = flat(w[i:w.index("\n\n", i)]).replace("No library code changed", "The comparisons changed no library code")
say(bullet in flat(c), "CHANGELOG.md: the bullet that was Unreleased stands, but for ruling X 3's words")

# Figures of the pages that this run measured.
m, r, d = now["docs/measurements.md"], now["README.md"], now["docs/calculation.md"]
v = values
fm, fr, fd = flat(m), flat(r), flat(d)
figure(f"It is {v['budget']} section bytes, {v['under']} under the ceiling of 458752" in fm, f"measurements: the core's budget {v['budget']}, {v['under']} under")
figure(f"the core itself measures {v['budget']} section bytes" in fr and f"{v['under']} under its ceiling" in fr, "README: the same two")
figure(f"it turns on: {v['calc_eval']} section bytes with the evaluator linked and the call `recalculate` not, and {v['calc_recalc']} with" in fm,
       f"measurements: emend-calc's sizes {v['calc_eval']} and {v['calc_recalc']}")
for name, text in (("README", r), ("measurements", m)):
    row = {k: re.search(rf"(?m)^\| `{k}` \|.*$", text).group() for k in ("numfmt", "autofit", "cache")}
    figure(f"{v['numfmt']} over a build that has `dates`" in row["numfmt"], f"{name}: numfmt {v['numfmt']}")
    figure(f"{v['autofit']}, or {v['autofit_read']} over a build that has `read`" in row["autofit"], f"{name}: autofit {v['autofit']}, {v['autofit_read']}")
    figure(f"| {v['cache']} " in row["cache"], f"{name}: cache {v['cache']}")
e = [int(v[k]) for k in ("excel_agree", "excel_differ", "excel_kept", "excel_refused")]
say(sum(e) == int(v["excel_read"]), f"agree + differ + kept + refused = read: {' + '.join(map(str, e))} = {v['excel_read']}")
figure(f"in {e[0]} of {v['excel_read']} formula cells. {e[1]} differ" in fr and f"{e[2]} keep their cached value; and {e[3]} are refused as `name_area`" in fr, "README: the Excel-written cells")
figure(f"{e[0]} of {v['excel_read']} formula cells agree with Excel's cached value, {e[1]} differ by the merged-range rule, {e[2]} keep their cached value, and {e[3]} are refused as `name_area`" in fd,
       "calculation: the Excel-written cells")
figure(f"of the {v['all_read']} formula cells" in fr and f"`emend-calc`'s in {v['all_agree']}" in fr, f"README: all cells, {v['all_agree']} of {v['all_read']}")

# The Excel check's figures, against its record.
x = flat((repo / "records/excel-check-m12-2026-12-24.md").read_text())
for s in ("805", "387", "462", "72", "21", "23", "17932", "4.0e-14", "1.0e-10", "9.99999999999999E+307"):
    say(re.search(rf"(?<![\d.]){re.escape(s)}(?!\d)", x) and re.search(rf"(?<![\d.]){re.escape(s)}(?!\d)", fd), f"{s} stands in the page and in the Excel record")
n = sum(1 for l in open(repo / "records/logs/m12p4-excel/round1-results-cases12.txt", encoding="utf-8") if "\topen-error" in l)
say(n == 805 - 387 and f"the other {n} did not open" in fd, f"the page's {n} unread cases of round 1 are the results file's open-error lines")
p4 = flat((repo / "records/logs/m12p4-p4/README.md").read_text())
for s in ("456360", "2392", "103960", "53856", "52528", "481428", "332940", "456344", "103976", "53872", "52544", "481412"):
    say(s in p4 and s in fm, f"{s} stands in docs/measurements.md and in P4's record")
say(fm.count("at the 0.4.0 manifests") + fm.count("At the 0.4.0 manifests") >= 3 and "At the 0.4.0 manifests" in fr, "both pages say at the 0.4.0 manifests")
p3 = flat((repo / "records/logs/m12p4-p3/README.md").read_text())
for s in ("332940", "481412", "456344"):
    say(s in p3 and s in fm, f"{s} stands in docs/measurements.md and in the record of P3 it cites")

# The comparison with ironcalc, against the committed record the pages cite.
ic = (repo / sys.argv[6]).read_text()
rows = [[c.strip() for c in l.strip("| ").split(" | ")] for l in ic.splitlines() if l.startswith("| ")]
sec = m[m.index("## Comparison with ironcalc"):]
fs = flat(sec)
say(ic.startswith("# ironcalc comparison, specs/0071 P4\n") and all(sys.argv[6] in now[f] for f in ("README.md", "docs/measurements.md", "CHANGELOG.md")),
    "the ironcalc record is titled for this spec, and the three pages name it")
rt = [q for q in rows if q[0] == "roundtrip" and len(q) == 26]
say(len(rt) == 4 and rt[1][23] == rt[3][23] and f"largest wall time was {rt[1][23]} s and the largest peak RSS {rt[1][25]} kB" in fs, f"ironcalc: wall time {rt[1][23]} s, RSS {rt[1][25]} kB")
for q, tool in ((rt[0], "emend"), (rt[1], "ironcalc")):
    say(f"| {tool} roundtrip | {q[4]} | " + " | ".join(q[9:14]) + " |" in sec, f"ironcalc: the round trips of {tool} over the 39")
say(f"wrote {rt[3][4]}, changed {rt[3][11]} entries, dropped {rt[3][12]} and added {rt[3][13]}" in fs, "ironcalc: the round trips over the 27")
seen = 0
for q in rows:
    if q[0] not in ("written by Excel", "all"):
        continue
    name = "all 39" if q[0] == "all" else q[0]
    if len(q) == 11:
        want = [name, q[2].split()[0], q[3], q[4], q[5], q[7]]
    elif len(q) == 7 and q[2].isdigit() and int(q[2]) == int(q[3]) + int(q[4]):
        want = [name, q[1].split()[0], *q[2:]]
    else:
        continue
    seen += 1
    say("| " + " | ".join(want) + " |" in sec, "ironcalc: the row " + " | ".join(want))
say(seen == 8, "ironcalc: eight rows of values compared")
day = re.search(r"TODAY and NOW: (\S+)", ic).group(1)
say(f"run day, {day}" in fs, f"ironcalc: the run day {day}")

# The refusal classes, against the code.
ev = (repo / "crates/emend-calc/src/eval.rs").read_text()
k = re.search(r"const ALL: \[Class; (\d+)\]", ev)
say(k and k.group(1) == "22" and "one of 22 classes" in fd, "the code has 22 refusal classes, as the page says")
five = re.findall(r"(?m)^- `([a-z_]+)`: ", d[d.index("## Refusal classes"):d.index("## Limits the 0.4.0")])
old = (before / "eval-0.3.0.rs").read_text()
say(len(five) == 5 and all(f'"{q}"' in ev and f'"{q}"' not in old for q in five), f"the five named as new are in the code and were not at v0.3.0: {' '.join(five)}")
say(all(f'"{q}"' in ev for q in re.findall(r"\(`([a-z_]+)`(?:, `[a-z_]+`)?\)", d) if q not in ("cache",)), "every class key the page names in brackets is in the code")

# The records cited exist, but this run's own output; the citations and
# the lists of sources agree.
cited = set()
for f in TEXTS:
    cited.update(re.findall(r"(?:records|specs)/[A-Za-z0-9._/-]+[A-Za-z0-9]", now[f]))
missing = sorted(q for q in cited if not (repo / q).exists() and not re.fullmatch(r"specs/\d{4}", q))
print(f"info paths cited: {len(cited)}; missing: {' '.join(missing) or 'none'}")
say(missing == [], "every path cited is in the tree")
for f in ("README.md", "docs/calculation.md", "docs/measurements.md"):
    main_, src = now[f].split("\n## Sources\n")
    listed = {int(a) for a in re.findall(r"(?m)^(\d+)\. ", src)}
    used = {int(a) for a in re.findall(r"\[(\d+)\]", main_)}
    say(listed == used, f"{f}: each of its {len(listed)} sources is cited and each citation has a source"
        + ("" if listed == used else f" (not cited {sorted(listed - used)}, no source {sorted(used - listed)})"))
for f, t in now.items():
    say(t.isascii(), f"{f}: ASCII")
print(f"info text checks not as expected: {fails}; figure findings: {findings}")
sys.exit(1 if fails or findings else 0)
