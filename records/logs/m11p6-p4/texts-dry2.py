"""P4's text checks (specs/0066 ruling P), run by the P4 driver on the tree
at HEAD. Reads files under the repository given and prints one line per
check, "ok <what>" or "no <what>", and information lines "info <what>".

Usage: python3 -I -B texts.py <repo> <values-file>
<values-file> holds "<name>\t<figure>" lines, the figures the run measured.
"""
import re
import sys
from pathlib import Path

repo = Path(sys.argv[1])
values = {}
for line in Path(sys.argv[2]).read_text().splitlines():
    name, figure = line.split("\t")
    values[name] = figure

TEXTS = ["README.md", "docs/calculation.md", "docs/measurements.md",
         "docs/autofit.md", "CHANGELOG.md", "crates/emend-calc/README.md"]
fails = 0


def say(good, what):
    global fails
    print(("ok " if good else "no ") + what)
    if not good:
        fails += 1


# The example's function, less its comment and the flag lines, is the
# snippet of both READMEs (ruling P 7).
example = (repo / "crates/emend-calc/examples/recalculate.rs").read_text()
body = example[example.index("use emend::CellRef;"):example.index("fn main()")]
body = re.sub(r"    // No date is given.*?\n    // keeps its cached value\.\n", "", body, flags=re.S)
body = re.sub(r"    if let Flag::Set.*?\n    }\n", "", body, flags=re.S)
body = body.replace("use emend_calc::recalc::{self, Edit, Flag, To};",
                    "use emend_calc::recalc::{self, Edit, To};").strip()
for f in ["README.md", "crates/emend-calc/README.md"]:
    text = (repo / f).read_text()
    snippets = [s.strip() for s in re.findall(r"```rust\n(.*?)```", text, flags=re.S)
                if "edit_and_recalculate" in s]
    say(snippets == [body], f"{f}: the one recalculate snippet is the example's function less its comment and flag lines")

# The markers the release commit's run fills.
total = 0
names = set()
for f in TEXTS:
    found = re.findall(r"@P4:([a-z_]+)@", (repo / f).read_text())
    total += len(found)
    names.update(found)
    print(f"info {f}: {len(found)} markers")
print(f"info markers in all: {total}; names: {' '.join(sorted(names))}")
say(names <= set(values), "every marker name has a figure the run measured")
for n in sorted(names):
    print(f"info marker {n} = {values.get(n, 'NOT MEASURED')}")

# Every record path the texts cite exists at HEAD, but P4's own record.
cited = set()
for f in TEXTS:
    cited.update(re.findall(r"records/[A-Za-z0-9._/-]+[A-Za-z0-9]", (repo / f).read_text()))
missing = sorted(c for c in cited if not (repo / c).exists())
# The Excel-written cells' five figures (ruling Q 3): the four parts sum
# to the cells read, and every text that gives the agreement gives all five.
parts = [int(values[k]) for k in ("excel_agree", "excel_differ", "excel_kept", "excel_refused")]
say(sum(parts) == int(values["excel_read"]),
    f"agree + differ + kept + refused = read: {' + '.join(map(str, parts))} = {values['excel_read']}")
for f in ["README.md", "docs/calculation.md", "docs/measurements.md"]:
    text = (repo / f).read_text()
    say(all(f"@P4:{k}@" in text for k in ("excel_read", "excel_agree", "excel_differ", "excel_kept", "excel_refused"))
        and "`name_area`" in text, f"{f}: gives the five Excel-written figures and names name_area")
print(f"info record paths cited: {len(cited)}; missing: {' '.join(missing) or 'none'}")
say(missing == ["records/logs/m11p6-p4/README.md"], "the one cited record not yet in the tree is P4's own")

# Each text: ASCII, no U+2014.
for f in TEXTS:
    raw = (repo / f).read_bytes()
    say(all(b < 128 for b in raw), f"{f}: ASCII")

print(f"info text checks not as expected: {fails}")
sys.exit(1 if fails else 0)
