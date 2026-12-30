"""limits.py: second implementations of P4's rules, apart from the crate's code.
  list <times|r1c1> <calls.tsv>             the calls: id, name, formula, cells
  score <times|r1c1> <calls.tsv> <answers>  each answer against the rule; exit 1 when one does not hold
The times are read by one expression and counted with integers; the R1C1 texts by another, from the cell C5 (row 5, column 3)."""
import sys, re, random, collections, itertools
mode, kind, calls = sys.argv[1:4]
DATES = ["", "2027-03-09 ", "9 March 2027 "]
def texts():
    seen = []
    hours = [str(h) for h in range(0, 102)] + [f"{h:02}" for h in range(0, 10)] + ["", "x", "-1", "240"]
    minutes = ["00", "01", "07", "15", "30", "59", "60", "61", "75", "99", "100", "5", ""]
    seconds = [None, "00", "01", "29", "59", "60", "99", "7", "00.5"]
    for h, m, s in itertools.product(hours, minutes, seconds):
        for half in ("", " AM", "pm"):
            seen.append(h + ":" + m + ("" if s is None else ":" + s) + half)
    return seen
TIME = re.compile(r"(\d\d?):(\d\d)(?::(\d\d))?(?: ?(am|pm))?\Z", re.I | re.A)
def seconds_of(text):
    """The seconds and whether every part is inside its range, or None for a text that is refused."""
    m = TIME.match(text)
    if not re.search(r"\d", text): return "none"   # no digit: not a time
    if not m: return None
    h, mi, s = int(m[1]), int(m[2]), int(m[3] or 0)
    if s > 59: return None
    if m[4]:
        if not 1 <= h <= 12 or mi > 59: return None
        return (h % 12 + (12 if m[4].lower() == "pm" else 0)) * 3600 + mi * 60 + s, True
    if h > 23 and mi > 59: return None
    return h * 3600 + mi * 60 + s, h < 24 and mi < 60
def forms():
    rnd = random.Random(76); out = []
    def number(top):
        return rnd.choice([0, 1, 2, 3, 5, 26, 27, 703, top - 1, top, top + 1, rnd.randint(1, top), rnd.randint(1, top), 10 ** 25])
    def part(letter, own, top):
        k = rnd.random(); letter = rnd.choice([letter, letter.lower()])
        if k < .25: return letter
        if k < .6: return letter + rnd.choice(["", "", "0"]) + str(number(top))
        n = rnd.choice([number(top) - own, -own, 1 - own, rnd.randint(-4, 4), top - own, top - own + 1, 0])
        return f"{letter}[{n if n < 0 else rnd.choice(['', '+']) + str(n)}]"
    def form():
        k = rnd.random(); r, c = part("R", 5, 1048576), part("C", 3, 16384)
        return r if k < .2 else c if k < .4 else r + c
    for i in range(40000):
        t = form() if rnd.random() < .5 else form() + ":" + form()
        if i % 4 == 3:
            p = rnd.randrange(len(t) + 1); t = t[:p] + rnd.choice("RC[]-+:0123456789(),.") + t[p + rnd.randrange(2):]
        out.append(rnd.choice(["", "", " "]) + t + rnd.choice(["", "", "  "]))
    return out
PART = r"(?:\[([+-]?\d+)\]|(\d+)|)"
ONE = re.compile(f"(?:(R){PART})?(?:(C){PART})?\\Z", re.I | re.A)
def area(text):
    """The first row and column and the counts of both, or #REF!."""
    ends = [[], []]; whole = [False, False]; parts = text.strip(" ").split(":")
    if len(parts) > 2: return "#REF!"
    for p in parts:
        m = ONE.match(p)
        if not p or not m: return "#REF!"
        for axis, (at, own, top) in enumerate(((1, 5, 1048576), (4, 3, 16384))):
            if not m[at]: whole[axis] = True; continue
            n = own + int(m[at + 1]) if m[at + 1] else int(m[at + 2]) if m[at + 2] else own
            if not 1 <= n <= top: return "#REF!"
            ends[axis].append(n)
    got = []
    for axis, top in enumerate((1048576, 16384)):
        got.append((1, top) if whole[axis] else (min(ends[axis]), max(ends[axis]) - min(ends[axis]) + 1))
    return f'"{got[0][0]},{got[1][0]},{got[0][1]},{got[1][1]}"'
rows = []
if kind == "times":
    for i, t in enumerate(texts()):
        d = DATES[i % 3]; q = f'"{d}{t}"'
        rows.append((f"V{i}", "TIMEVALUE", f"TIMEVALUE({q})", t)); rows.append((f"P{i}", "PARTS", f"HOUR({q})*10000+MINUTE({q})*100+SECOND({q})", t))
else:
    for i, t in enumerate(forms()):
        x = f'INDIRECT("{t}",FALSE)'; rows.append((f"R{i}", "R1C1", f'ROW({x})&","&COLUMN({x})&","&ROWS({x})&","&COLUMNS({x})', t))
if mode == "list":
    with open(calls, "w") as w: w.writelines(f"{a}\t{b}\t{c}\t-\n" for a, b, c, _ in rows)
    print(len(rows), "calls"); sys.exit()
got = dict((l.split("\t")[1], l.rstrip("\n").split("\t")[2:]) for l in open(sys.argv[4]) if l.startswith("HELD\t"))
bad = collections.Counter(); held = collections.Counter(); first = []
for i, name, formula, t in rows:
    if kind == "r1c1": want = ["v", area(t)]
    else:
        s = seconds_of(t)
        if s == "none" and not DATES[int(i[1:]) % 3]: want = ["v", "#VALUE!"]
        elif s in (None, "none") or name == "PARTS" and not s[1]: want = ["r", "date_text_not_read"]
        elif name == "PARTS": want = ["n", float(s[0] // 3600 * 10000 + s[0] % 3600 // 60 * 100 + s[0] % 60)]
        else: want = ["n", s[0] % 86400 / 86400]
    g = got.get(i, ["none", ""]); g = [g[0], float(g[1])] if g[0] == "n" else g
    if kind == "r1c1" and want[1] == "#REF!" and g == ["r", "table"] and any(not n or not ONE.match(n) for n in re.findall(r"(?:^|[ :(,])([\w.]*)\[", t)):
        held[name, "a table's name before a bracket, or none, refused"] += 1; continue
    if g == want: held[name, want[0] + (":" + want[1] if want[0] != "n" and want[1][0] != '"' else "")] += 1
    else:
        bad[name] += 1
        if len(first) < 12: first.append((formula, g, want))
for f in first: print("not held", *f)
print("calls", len(rows), "not held", sum(bad.values()), ";", " ".join(f"{a} {b} {n}" for (a, b), n in sorted(held.items())))
sys.exit(bool(bad))
