"""Apply the accepted P4 note (rulings V, W) to docs/calculation.md and
CHANGELOG.md, taking the page text from the note byte for byte."""
import re, sys, hashlib
from pathlib import Path
note = Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(note).hexdigest() == "610f4755c4cd7425050ee45cffad6d245daa69633e9e65d7023bf98da6d0ba6c"
note = note.decode()
repo = Path(sys.argv[2])

def between(a, b):
    assert note.count(a) == 1, a
    i = note.index(a) + len(a)
    j = note.index(b, i)
    return note[i:j].strip("\n") + "\n"

page = repo / "docs/calculation.md"
L = page.read_text().split("\n")
def lines(a, b): return "\n".join(L[a-1:b]) + "\n"
call = between("### Replaces lines 24 to 28 (the call, first paragraph)\n", "### Replaces lines 57 to 127")
funcs = between("### Replaces lines 57 to 127 (the section on the functions)\n", "\n(The group tables come from")
after = "A function outside the 141 keeps its cached value and is reported.\n"
assert after in note
kept1 = between("### Replaces line 135 (What keeps its cached value, first bullet)\n", "### Replaces lines 138")
today = between("### Replaces lines 138 to 140 (the TODAY bullet)\n", "### Replaces lines 157")
fed = between("### Replaces lines 157 to 160 (What the write refuses or flags)\n", "### Two new sections")
new2 = between('### Two new sections after "Formulas Excel does not load", before "Other limits"\n', '### Added to "Other limits"')
other = between('### Added to "Other limits"\n', "\n(These were two of the four choices")
meas = between("### Replaces lines 256 to 269 (What has been measured)\n", "### Replaces lines 10 and 11")
src = between("### Sources (add)\n", "## (b)")

# W 3: the 0.4.0 rows cite the run's committed output, source 10.
old = "The last column gives the item of the 0.3.0 check, or for 0.4.0 the\ncases that agree of the cases read.\n"
assert funcs.count(old) == 1
funcs = funcs.replace(old, "The last column gives the item of the 0.3.0 check, or for 0.4.0 the\ncases that agree of the cases read [10].\n")
src += "10. `records/logs/m12p4-p4/functions.txt`\n"

# W 4: two lines in "Formulas Excel does not load".
w4 = """
Excel does not store these two either [7]. `emend-calc` computes both:

- A constant above 9.99999999999999E+307.
- A number where a database function's database goes.
"""
excel3 = lines(258, 263)
assert meas.startswith("- The Excel check of 0.3.0 [2]: unchanged text.\n")
meas = meas.replace("- The Excel check of 0.3.0 [2]: unchanged text.\n", excel3)

out = (lines(1, 9) + 'emend = "0.4"\nemend-calc = "0.4"\n' + lines(12, 23) + call + lines(29, 56)
       + funcs + "\n" + after + lines(128, 133) + kept1 + lines(136, 137) + today + lines(141, 156)
       + fed + lines(161, 225) + w4 + "\n" + new2 + "\n" + lines(227, 254) + other + lines(255, 257)
       + meas + lines(270, 277) + src)
page.write_text(out)

cl = repo / "CHANGELOG.md"
c = cl.read_text()
sec = between("## (d) CHANGELOG.md, 0.4.0\n", "## Item 5: every other place")
sec = sec.replace("## 0.4.0 (OPEN: the date the maintainer gives)", "## 0.4.0 (2026-12-26)")
hold = "- OPEN: the `ironcalc` comparison rerun at the release's code\n  (OPEN-I).\n\n"
moved = '- (The present "Unreleased" bullet on the comparisons of specs/0067\n  moves here unchanged, ruling E 6.)\n'
assert sec.count(hold) == 1 and sec.count(moved) == 1
i = c.index("- Measured comparisons with `ironcalc`"); j = c.index("\n## 0.3.0 ")
sec = sec.replace(hold, "").replace(moved, c[i:j].rstrip("\n") + "\n")
head = "# Changelog\n\n"
assert c.startswith(head + "## Unreleased\n\n### Added\n\n- Measured")
cl.write_text(head + sec + "\n" + c[j+1:])
for f in (page, cl):
    assert "OPEN" not in f.read_text(), f
