#!/usr/bin/env python3
"""record.py <run> <commit> <date>: the size record of Milestone 13 part 2,
from the run's own figures. Read from <run>: rows (every build), verdicts,
c-s0/sizes and c-end/sizes (the consumers), moved-*.md (what moved, by the
attribution), consumers-trial.txt (ruling D 3). Read from the current directory, the repository: Milestone 8's
size record (the descriptions, its figures) and docs/measurements.md (the
costs the documents give). A figure that is missing, or a cost the documents
do not give as written here, is a refusal."""
import re
import sys

RUN, COMMIT, DATE = sys.argv[1:4]
M8 = "records/size-m8p2-2026-11-10-8065795.md"
CEILING, TARGET = 458752, 442752
LIMIT = 48  # ruling D 3
TREES = ["s0", "1a", "2a", "2b", "end"]
COMMITS = {"1a": "afc4581", "2a": "e7a5eb6", "2b": "5602138", "end": "6eaee2d"}
CORE, ZIPXML = "probe-emend-format-write-xml", "probe-zip-xml"
NEW = {
    "probe-emend-refs-write-xml": "`probe-emend-format-write-xml` with the `refs` feature, after `refs::spans` of the formula text from its command line; the counts of spans, references and qualified spans printed",
    "probe-emend-autofit-write-xml": "`probe-emend-format-write-xml` with the `autofit` feature, then its second output opened again and fitted: `fitted_column_width`, `autofit_column`, `autofit_columns` and `text_width`, all from its command line",
    "probe-emend-readautofit-write-xml": "`probe-emend-read-write-xml` with the `autofit` feature, then the work `probe-emend-autofit-write-xml` adds",
}
RC = "probe-emend-rowcol-write-xml"

rows = {}
with open(f"{RUN}/rows") as f:
    for line in f:
        t, i, p, feat, rc, *z = line.split()
        assert rc == "0" and len(z) == 3, line
        rows[t, p, "rowcol,refs" if feat == "rowcol,refs" else ""] = [feat] + [int(x) for x in z]
order = [k[1:] for k in rows if k[0] == "s0"]
assert len(order) == 33 and len(rows) == 165, "33 builds of five trees"
with open(f"{RUN}/verdicts") as f:
    verdicts = [line.split()[1] for line in f]
assert len(verdicts) == 33
used = {}
for t in ("s0", "end"):
    with open(f"{RUN}/c-{t}/sizes") as f:
        used[t] = {k: int(v) for k, v in (line.split() for line in f)}
    assert len(used[t]) == 9
m8, says = {}, {}
with open(M8) as f:
    for line in f:
        c = [x.strip() for x in line.split(" | ")]
        c[0], c[-1] = c[0].lstrip("| "), c[-1].rstrip("| \n")
        if len(c) == 5 and re.fullmatch(r"`probe-[a-z-]+`", c[0]) and c[2].isdigit() and not c[1].isdigit():
            m8[c[0].strip("`")], says[c[0].strip("`")] = [int(x) for x in c[2:]], c[1]
assert len(m8) == 29, len(m8)
says.update(NEW)


def sec(t, p, f=""):
    return rows[t, p, f][2]


def e(name):
    return f"probe-emend-{name}-write-xml"


def sign(n):
    return f"+{n}" if n > 0 else str(n)


def table(head, body):
    print("| " + " | ".join(head) + " |")
    print("|" + " --- |" * len(head))
    for r in body:
        print("| " + " | ".join(str(c) for c in r) + " |")
    print()


# Each cost: name, over what, the figure's two builds, the documents' figure.
over_core = [(n, n) for n in ("rowcol", "metadata", "rules", "tables", "comments", "images", "richtext", "sheetprops", "read", "copy", "charts", "refs")]
docs = {"dates": 4824, "rowcol": 76792, "metadata": 52048, "rules": 48872, "tables": 48608, "comments": 66516, "images": 58056,
        "richtext": 13640, "sheetprops": 27204, "read": 113224, "copy": 13508, "charts": 168160, "refs": 7236,
        "`refs` over `rowcol`": 58780, "numfmt": 52528, "autofit": 103960, "`autofit` over `read`": 53856, "cache": 11420}
costs = [("`dates`", "the styles probe", lambda t: sec(t, e("dates")) - sec(t, e("styles")), docs["dates"])]
costs += [(f"`{n}`", "the core probe", lambda t, n=n: sec(t, e(n)) - sec(t, CORE), docs[n]) for n, _ in over_core]
costs += [
    ("`refs`", "a build that has `rowcol`", lambda t: sec(t, RC, "rowcol,refs") - sec(t, RC), docs["`refs` over `rowcol`"]),
    ("`numfmt`", "a build that has `dates`", lambda t: used[t]["nf-numfmt"] - used[t]["nf-dates"], docs["numfmt"]),
    ("`autofit`", "the core probe", lambda t: sec(t, e("autofit")) - sec(t, CORE), docs["autofit"]),
    ("`autofit`", "a build that has `read`", lambda t: sec(t, e("readautofit")) - sec(t, e("read")), docs["`autofit` over `read`"]),
    ("`cache`", "the core's consumer", lambda t: used[t]["k-cache"] - used[t]["k-core"], docs["cache"]),
    ("`emend-calc`", "`emend` with `refs`, `recalculate` not linked", lambda t: used[t]["c-eval"] - used[t]["c-lexer"], 332940),
    ("`emend-calc`", "`emend` with `refs`, `recalculate` linked", lambda t: used[t]["c-recalc"] - used[t]["c-edit"], 481428),
]
with open("docs/measurements.md") as f:
    text = f.read()
for name, over, _, given in costs:
    if name == "`emend-calc`":
        assert re.search(rf"\b{given}\b", text), name
    else:
        row = [x for x in text.split("\n") if x.startswith(f"| {name} |")]
        assert len(row) == 1 and re.search(rf"\b{given}\b", row[0]), (name, given)

b0, b1 = (sec(t, CORE) - sec(t, ZIPXML) for t in ("s0", "end"))
moved = [(sec("end", *k) - sec("s0", *k), k) for k in order]
grew = [(d, k) for d, k in moved if d > 0]
label = lambda k: f"`{k[0]}`" + (" with `rowcol,refs`" if k[1] else "")

print(f"# Size, Milestone 13 part 2: {DATE}-{COMMIT[:7]}\n")
print("The stripped `i686-unknown-linux-musl` sizes of the thirty-two size")
print("probes, one of them built twice, after the four trims of")
print("`specs/0073-core-trims.md` (phase P2, rulings C and D). Every figure is this")
print("run's own, `records/logs/m13p2-p2/run.log`, but where a table names an")
print("earlier record. It follows")
print(f"`{M8}`, whose form it takes.\n")
print(f"- Commit: {COMMIT}; its crates and probes are those of the last")
print("  trim, 6eaee2d")
print("- The start: 3f9997c, the code of 0.4.0, built again in this run")
print(f"- Date: {DATE} (UTC)")
print("- Toolchain: rustc 1.98.1; target i686-unknown-linux-musl")
print("- Profile: `size` in the workspace `Cargo.toml`")
print("- Each probe is built alone with its own feature set\n")
print("## The budget\n")
print(f"The core's budget is {b1} section bytes: `{CORE}`")
print(f"{sec('end', CORE)} less `{ZIPXML}` {sec('end', ZIPXML)}. It was {b0} at the start,")
print(f"{b0 - b1} more. It is {CEILING - b1} under the ceiling of {CEILING} and {TARGET - b1}")
print(f"under this part's target of {TARGET}.\n")
print("## The probes\n")
table(("Binary", "Features", "What it does", "File bytes", "Section bytes", ".text bytes"),
      [(f"`{k[0]}`", f"`{rows[('end',) + k][0]}`" if rows[("end",) + k][0] != "-" else "none",
        "the same, built with `refs` too" if k[1] else says[k[0]], *rows[("end",) + k][1:]) for k in order])
print("## Each probe against the start\n")
print("The start is built again in this run. The last column says how the two")
print("files differ: `identical`; `build-id`, in the build id alone; `data`,")
print("in the content of sections other than `.text`, every size equal; `code`,")
print("in `.text` or in a section's size.\n")
table(("Probe", "File, start", "now", "Sections, start", "now", "Moved", "Differs"),
      [(label(k), rows[("s0",) + k][1], rows[("end",) + k][1], sec("s0", *k), sec("end", *k), sign(d), v) for (d, k), v in zip(moved, verdicts)])
print(f"{sum(d < 0 for d, _ in moved)} of the thirty-three builds shrank, {sum(d == 0 for d, _ in moved)} kept their section bytes and")
print(f"{len(grew)} grew: " + ", ".join(f"{label(k)} by {d}" for d, k in grew) + ".\n")
print("## The cause of each move, by commit\n")
print("Every build was made at every trim's commit. Each column is the move of")
print("the section bytes at that commit over the one before it.\n")
table(["Probe"] + [f"{'2c' if t == 'end' else t}, {COMMITS[t]}" for t in TREES[1:]] + ["Together"],
      [[label(k)] + [sign(sec(b, *k) - sec(a, *k)) for a, b in zip(TREES, TREES[1:])] + [sign(d)] for d, k in moved if d or len({sec(t, *k) for t in TREES}) > 1])
print("1a boxes the worksheet rewriter's reader, 2a drops a bulk sort in")
print("`remove_sheet`, 2b the sort of the custom number formats, 2c the sort of")
print("an xf's two edits.\n")
print("## The features' costs\n")
print("A cost is a build with the feature less the same build without it. The")
print("last two columns set the figure the documents give (`README.md` and")
print("`docs/measurements.md`, not changed in this part) against the code's now.\n")
body, lower, higher, still, apart = [], [], [], [], []
for name, over, f, given in costs:
    a, b = f("s0"), f("end")
    outside = name in ("`numfmt`", "`cache`", "`emend-calc`")
    near = outside and given != b and abs(given - b) <= LIMIT
    body.append((name + (" *" if outside else ""), over, a, b, sign(b - a), given,
                 f"within the limit, {given - b:+d}" if near else "lower" if given < b else "higher" if given > b else "equal"))
    (apart if near else lower if given < b else higher if given > b else still).append((name, over, a, b, given))
table(("Feature", "Over", "Start", "Now", "Moved", "The documents", "The documents' figure is"), body)
print(f"Of these {len(costs)} costs the documents give {len(lower)} lower than the code measures:\n")
for name, over, a, b, given in lower:
    print(f"- {name} over {over}: {given} in the documents, {b} now, {a} at the start.")
print(f"\nThey give {len(higher)} higher and {len(still)} equal. {len(apart)} are within the limit below. The")
print(f"core's figure, {b0} in the documents, is {b0 - b1} higher than the code's.\n")
print("### The limit of the rows marked *\n")
print("The rows `numfmt`, `cache` and `emend-calc` come from nine consumers")
print("built outside the workspace, their sources taken from the committed")
print("driver `records/logs/m12p4-p4/m12p4-p4-run.sh`. Such a cost can move by up")
print(f"to {LIMIT} section bytes with the directory the build is in, the code being the")
print("same (`specs/0073`, ruling D 3), even with that directory's name replaced")
print("in the binary's texts. A difference of that size between two records is")
print("not a change of the code. In this run both trees are built in turn at one")
print("and the same path, so what moved between them is the trims'.\n")
print("The trial's figures (`records/logs/m13p2-p2/consumers-trial.txt`; `calc`")
print("is `emend-calc`):\n")
with open(f"{RUN}/consumers-trial.txt") as f:
    trial = f.read().split("\n")
at = next(i for i, x in enumerate(trial) if x.startswith("tree "))
table(("Tree", "Where", "`numfmt`", "`cache`", "`calc`", "`calc` with `recalculate`"),
      [[c.strip() for c in re.split(r"  +", x.strip())] if len(re.split(r"  +", x.strip())) == 6 else ["the documents", ""] + x.split()[1:] for x in trial[at + 1:trial.index("", at)]])
print("The dry run and the first trial built each tree in a directory of its")
print("own; the rows \"one place\" are both trees in turn at one path. The first")
print("trial was made before the dry run, the rows \"one place\" after it; the")
print("file's first line, which puts the whole after the dry run, is wrong in that.\n")
if apart:
    print("Within the limit, and so listed neither as lower nor as higher: " + "; ".join(f"{n} over {o}, {g} in the documents, {b} now, {a} at the start" for n, o, a, b, g in apart) + ".\n")
off = [(n, o, a, g) for n, o, a, b, g in lower + higher + still if a != g and n not in ("`numfmt`", "`cache`", "`emend-calc`")]
print("In the other rows, where the start does not give the documents' figure, that")
print("figure is from an earlier commit: " + ("; ".join(f"{n} over {o}, {a} against {g}" for n, o, a, g in off) or "none") + ".\n")
print("Two features together, over the build with the first alone:\n")
table(("Pair", "Start", "Now", "Moved"),
      [(n, sec("s0", a) - sec("s0", b), sec("end", a) - sec("end", b), sign(sec("end", a) - sec("end", b) - sec("s0", a) + sec("s0", b))) for n, a, b in (
          ("`richtext` over `comments`", e("richcomment"), e("comments")),
          ("`sheetprops` over `metadata`", e("printnames"), e("metadata")),
          ("`copy` over `comments`", e("copycomments"), e("comments")))])
print("## What moved in the core probe\n")
print("By the attribution script's pieces, start against now: code and")
print("constants with their unwind records. The twenty-five largest moves.\n")
with open(f"{RUN}/moved-{CORE}.md") as f:
    got = f.read().split("\n")
at = next(i for i, x in enumerate(got) if x.startswith("| Moved |"))
print("\n".join(got[:at + 2 + 25]).rstrip() + "\n")
print("## The two probes that grew\n")
print("Neither links a function a trim changed: the run searches both lists of")
print("pieces for them. What moved in each, whole:\n")
for p in ("probe-emend-edit", "probe-emend-edit-xml"):
    with open(f"{RUN}/moved-{p}.md") as f:
        print(f"`{p}`:\n\n" + f.read().rstrip() + "\n")
print("The attribution shows where the bytes went and not why. The pieces that")
print("moved are the probe's `main`, a slice function of the standard library")
print("that is a copy of its own in one build and not in the other, constants,")
print("and three functions no trim edits. That fits another choice by the")
print("compiler of what to inline, made over the whole program after the crate")
print("changed. It is an inference and was not tested.\n")
print("## Since Milestone 8's record\n")
print(f"`{M8}` measured 29 of the probes at 8065795.")
print("The moves between that commit and this part's start belong to the parts")
print("in between and are not explained here.\n")
table(("Probe", "Sections at 8065795", "Start", "Now", "Now over 8065795"),
      [(label(k), m8[k[0]][1], sec("s0", *k), sec("end", *k), sign(sec("end", *k) - m8[k[0]][1])) for k in order if k[0] in m8 and not k[1]])
print("## Where the core's bytes go now\n")
print("The attribution script ran again at this commit. Its output, whole, is")
print("`records/logs/m13p2-p2/attribution.md`; part 1's is")
print("`records/size-attribution-m13-2026-12-26-ac2758a.md`. The four merged")
print("constant sections are not split (ruling C 1).\n")
print("## Reading these figures\n")
print("File sizes on this target change in whole 4096-byte steps, so a change")
print("under a page can be invisible in them. The section totals, from")
print("`size -A`, resolve to the byte, and the budget is stated in them.")
