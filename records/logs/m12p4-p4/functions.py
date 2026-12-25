"""The cases of each of the 141 functions over the three Excel rounds
(specs/0071 ruling W 3), and the check of docs/calculation.md's rows.

Usage: python3 -I -B functions.py <functions.rs> <calculation.md>
           <counts out> <round>:<cases file>:<comparison output> ...

A comparison output is calc-survey --cases-excel's. A round's file whose
cases Excel never read (every line not_read) counts nothing, and neither
does a case its comparison names not_sent. A case is its id in its own
cases file, 0068, 0069 or 0070 (mode-7 is an id in two). It is counted once, by its latest round's state; the two controls are left out.
Writes the counts to <counts out>, one line a function in the crate's
order; prints the checks, "ok <what>" or "no <what>". Exit 1 on a "no".
"""
import re
import sys

src, page, out = sys.argv[1:4]
fails = 0


def say(good, what):
    global fails
    print(("ok " if good else "no ") + what)
    fails += not good


text = open(src, encoding="utf-8").read()
start = text.index("pub const FUNCTIONS")
names = re.findall(r'\("([A-Z0-9]+)", Function::', text[start:text.index("];", start)])
say(len(names) == len(set(names)) == 141, f"the crate's list names 141 functions, each once ({len(names)})")

latest = {}
for arg in sorted(sys.argv[4:]):
    rnd, cases, comparison = arg.split(":")
    fn = {}
    for line in open(cases, encoding="utf-8"):
        if line.startswith("#") or line.startswith("ctl-"):
            continue
        cell = line.rstrip("\n").split("\t")
        fn[cell[0]] = cell[1]
    state, printed, summary = {}, {}, {}
    for line in open(comparison, encoding="utf-8"):
        c = line.rstrip("\n").split("\t")
        if c[0] in ("differ", "refused", "not_read", "stale", "mismatched", "not_sent"):
            state[c[1]] = c[0]
        elif c[0] == "function":
            printed[c[1]] = tuple(map(int, c[2:6]))
        elif c[0] == "summary":
            summary[c[1]] = c[2]
    base = cases.rsplit("/", 1)[-1]
    home = re.search(r"00[0-9]{2}", base).group()
    unread = sum(1 for i in fn if state.get(i) == "not_read")
    if unread == len(fn):
        print(f"info round {rnd}, {base}: Excel read none of its {len(fn)} cases; not counted")
        continue
    unsent = [i for i in fn if state.get(i) == "not_sent"]
    if unsent:
        print(f"info round {rnd}, {base}: not sent to Excel, not counted: {' '.join(unsent)}")
    fn = {i: f for i, f in fn.items() if i not in unsent}
    odd = [i for i in fn if state.get(i, "differ") not in ("differ", "refused")]
    say(not odd, f"round {rnd}, {base}: each case sent agrees, differs or is refused")
    if odd:
        continue
    mine = {}
    for i, f in fn.items():
        s = state.get(i, "agree")
        latest[(home, i)] = (f, s, rnd)
        t = mine.setdefault(f, [0, 0, 0, 0])
        t[0] += 1
        t[("agree", "differ", "refused").index(s) + 1] += 1
    say({f: tuple(t) for f, t in mine.items()} == printed,
        f"round {rnd}, {base}: the counts by function are the comparison's own function lines ({len(printed)})")
    print(f"info round {rnd}, {base}: {len(fn)} cases counted")

count = {n: [0, 0, 0, 0] for n in names}
for f, s, _ in latest.values():
    if f not in count:
        say(False, f"{f} is in the crate's list")
        continue
    count[f][0] += 1
    count[f][("agree", "differ", "refused").index(s) + 1] += 1

with open(out, "w", encoding="ascii") as h:
    h.write("# function\tread\tagree\tdiffer\trefused, over Excel's three rounds; a case counted once, by its latest answer\n")
    for n in names:
        h.write("\t".join([n] + [str(x) for x in count[n]]) + "\n")
    t = [sum(c[k] for c in count.values()) for k in range(4)]
    h.write("\t".join(["all"] + [str(x) for x in t]) + "\n")

# The page's rows.
rows = {}
doubled = []
p = open(page, encoding="utf-8").read()
for m in re.finditer(r"^\| `([A-Z0-9]+)` \| (0\.[34]\.0) \| ([^|]+) \| ([^|]*)\|$", p, re.M):
    if m.group(1) in rows:
        doubled.append(m.group(1))
    rows[m.group(1)] = (m.group(2), m.group(3).strip(), m.group(4).strip())
say(set(rows) == set(names) and not doubled, f"the page has one row for each of the 141 ({len(rows)})")
new = [n for n in names if rows.get(n, ("",))[0] == "0.4.0"]
old = [n for n in names if rows.get(n, ("",))[0] == "0.3.0"]
say((len(old), len(new)) == (52, 89), f"52 rows are 0.3.0 and 89 are 0.4.0 ({len(old)}, {len(new)})")
bad = []
for n in new:
    read, agree, differ, refused = count[n]
    want = f"{agree} of {read}"
    whole = read > 0 and agree == read
    _, by, cell = rows[n]
    if cell != want or (by == "Excel check") != whole or not (whole or by.startswith("not proved: ")):
        bad.append(n)
        print(f"info {n}: the page has {by!r}, {cell!r}; the run {want}, differ {differ}, refused {refused}")
say(not bad, "each 0.4.0 row's cases are this run's, and it is named as proved exactly when every case agrees")
say(all(count[n][0] > 0 for n in new), "Excel read a case of each of the 89")
proved = [n for n in new if rows[n][1] == "Excel check"]
print(f"info proved by the 0.4.0 check: {len(proved)}; not named as proved: {len(new) - len(proved)}: "
      + " ".join(n for n in new if n not in proved))
say((len(proved), len(new) - len(proved)) == (72, 17), "72 are proved and 17 are not")
say("72 functions." in p and "The other 17 of 0.4.0 are not named as proved." in p, "the page's sentences say 72 and 17")
corpus = sum(1 for n in old if rows[n][1] == "corpus")
say(corpus == 24 and all(rows[n][1] in ("corpus", "Excel check") for n in old), "of the 52, 24 are proved by the corpus and 28 by the 0.3.0 check")
say(f"{t[2]} differ from `emend-calc` and {t[3]} are" in p, f"the page's totals are this run's: {t[2]} differ, {t[3]} refused")
heads = re.findall(r"^### .+ \((\d+)\)$", p, re.M)
say(sum(map(int, heads)) == 141 and len(heads) == 10, "the ten groups' headings add up to 141")
print(f"info all: read {t[0]}, agree {t[1]}, differ {t[2]}, refused {t[3]}")
sys.exit(1 if fails else 0)
