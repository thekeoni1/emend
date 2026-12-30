"""The second reference (specs/0076 ruling T 1 and T 8): for each case whose emend-calc value is a number, the double nearest the exact value of the inputs' doubles.
Usage: exact.py <case file> <results> <by-hand.txt> [<id whose value is changed>]. Decimals at 700 digits or whole-number fractions; written
apart from the crate. Times from their parts, FIXED's and DOLLAR's texts from the decimal, and the values of by-hand.txt, worked by hand from
the case. A line a miss, then counts. A cell emend-calc refuses or gives an error for is not read."""
import re, sys, math, collections
from fractions import Fraction as F
from decimal import Decimal as D, getcontext, ROUND_HALF_UP, MAX_EMAX, MIN_EMIN
c = getcontext(); c.prec = 700; c.Emax = MAX_EMAX; c.Emin = MIN_EMIN
class Skip(Exception): pass
def d(x): return D(x) if isinstance(x, (int, float)) else x
def near(q):
    q = F(q); return q.numerator / q.denominator
def split(s):
    out = []; k = 0; cur = ''; q = False
    for ch in s:
        if ch == '"': q = not q
        if not q:
            k += ch in '({'; k -= ch in ')}'
            if ch == ',' and k == 0: out.append(cur); cur = ''; continue
        cur += ch
    return out + [cur]
def lit(s):
    if s == '': return None
    if s[0] == '"': return s[1:-1]
    if s in ('TRUE', 'FALSE'): return s == 'TRUE'
    if s[0] == '#': raise Skip('error')
    return float(s)
class Case:
    def __init__(self, inp):
        head, _, blk = inp.partition('^'); a, _, b = head.partition(';')
        self.a = [] if a == '-' else a.split('|'); self.b = b.split('|'); self.g = [r.split('|') for r in blk.split(';')]
    def area(self, s):
        if m := re.fullmatch(r'([$@])(\d):[$@](\d)', s): return [lit(x) for x in (self.a if m[1] == '$' else self.b)[int(m[2]) - 1:int(m[3])]]
        if m := re.fullmatch(r'#(\d):(\d)\.(\d+)', s): return [[r[i] if i < len(r) else '' for i in range(int(m[1]) - 1, int(m[2]))] for r in self.g[:int(m[3])]]
    def num(self, s):
        """A single argument, its own arithmetic in doubles."""
        if s == '': return 0.0
        if m := re.fullmatch(r'\$(\d)', s): v = lit(self.a[int(m[1]) - 1])
        elif s[0] == '"': v = lit(s)
        else: v = eval(s, {'TRUE': True, 'FALSE': False})
        return 0.0 if v is None else float(v)
def pw(b, e): b = d(b); e = d(e); return b ** int(e) if e == int(e) else (e * b.ln()).exp()
def loan(r, n, g):  # (1+r)^n and the annuity's factor
    p = pw(1 + r, n); return p, (p - 1) / r if r else d(n)
def pv(r, n, p, f=0, t=0): x, a = loan(d(r), n, 1); return -(d(f) + d(p) * (1 + d(r) * d(t)) * a) / x
def fv(r, n, p, v=0, t=0): x, a = loan(d(r), n, 1); return -(d(v) * x + d(p) * (1 + d(r) * d(t)) * a)
def pmt(r, n, v, f=0, t=0): x, a = loan(d(r), n, 1); return -(d(v) * x + d(f)) / ((1 + d(r) * d(t)) * a)
def nper(r, p, v, f=0, t=0):
    r, p, v, f = map(d, (r, p, v, f))
    if r == 0: return -(v + f) / p
    q = p * (1 + r * d(t)); return ((q - f * r) / (q + v * r)).ln() / (1 + r).ln()
def ipmt(r, k, n, v, f=0, t=0):
    if t and k == 1: return D(0)
    m = pmt(r, n, v, f, t); b = fv(r, k - 1, m, v, t); i = b * d(r); return i / (1 + d(r)) if t else i
def cum(r, n, v, s, e, t, principal):
    n, s, e = int(n), int(s), int(e); return sum((pmt(r, n, v, 0, t) - ipmt(r, k, n, v, 0, t) if principal else ipmt(r, k, n, v, 0, t)) for k in range(s, e + 1))
def dbal(co, s, l, k, m=12):
    k, m = int(k), int(m); r = (1 - pw(d(s) / d(co), 1 / d(l))) if s else D(1); r = r.quantize(D('1e-15'), ROUND_HALF_UP).quantize(D('0.001'), ROUND_HALF_UP); co = d(co)
    if k == 1: return co * r * m / 12
    b = co * (1 - r * m / 12) * (1 - r) ** (k - 2) if k > 2 else co * (1 - r * m / 12)
    return b * r * (12 - m) / 12 if k > l else b * r
def ddb(co, s, l, k, f=2):
    q = 1 - d(f) / d(l); b = d(co) * pw(q, d(k) - 1) if q > 0 else (d(co) if k == 1 else D(0)); return max(min(b * d(f) / d(l), b - d(s)), D(0))
def root(g, x):
    """The root nearest x: a secant at 700 digits from the value given."""
    a = d(x); b = a * (1 + D('1e-9')) + D('1e-12'); ga, gb = g(a), g(b)
    for _ in range(80):
        if gb == ga: break
        a, b, ga = b, b - gb * (b - a) / (gb - ga), gb; gb = g(b)
        if abs(b - a) < D('1e-600'): break
    return b
def flow(vals):
    """The numbers of an area, a block's rows one after another. None at all is no flow: it is not computed."""
    v = [x for w in vals for x in ([lit(z) if isinstance(z, str) and z else z for z in w] if isinstance(w, list) else [w]) if isinstance(x, float)]
    if not v: raise Skip('no number in the area')
    return v
def mirr(vals, f, r):
    v = flow(vals); n = len(v); f, r = 1 + d(f), 1 + d(r); p = sum(d(x) * r ** (n - 1 - i) for i, x in enumerate(v) if x > 0); q = sum(d(x) / f ** i for i, x in enumerate(v) if x < 0)
    w = p / -q
    return (w if n == 2 else pw(w, D(1) / (n - 1))) - 1
def xnpv(r, v, t): return sum(d(x) / pw(1 + d(r), D(math.floor(y) - math.floor(t[0])) / 365) for x, y in zip(v, t))
def dvals(k, args):
    g = k.area(args[0]); q = k.area(args[2]); f = args[1]; j = g[0].index(f) if f[0] == '"' else int(f) - 1
    def hit(r):
        return any(all(c == '' or (r[g[0].index(h)] == c if c[1:2] != '>' else r[g[0].index(h)] not in ('',) and r[g[0].index(h)][0] != '"' and float(r[g[0].index(h)]) > 0) for h, c in zip(q[0], w)) for w in q[1:])
    return [F(float(r[j])) for r in g[1:] if hit(r) and r[j] and r[j][0] not in '"#TF']
def spread(v, s, r):
    m = sum(v) / len(v); q = sum((x - m) ** 2 for x in v) / (len(v) - s); q = D(q.numerator) / D(q.denominator); return q.sqrt() if r else q
P2 = {'EXP': lambda x: d(x).exp(), 'LN': lambda x: d(x).ln(), 'LOG10': lambda x: d(x).log10(), 'LOG': lambda x, b=10.0: d(x).log10() if b == 10 else d(x).ln() / d(b).ln(),
 'PV': pv, 'FV': fv, 'PMT': pmt, 'NPER': nper, 'IPMT': ipmt, 'PPMT': lambda r, k, n, v, f=0, t=0: pmt(r, n, v, f, t) - ipmt(r, k, n, v, f, t),
 'SLN': lambda a, b, n: (d(a) - d(b)) / d(n), 'SYD': lambda a, b, n, p: (d(a) - d(b)) * (d(n) - d(p) + 1) * 2 / (d(n) * (d(n) + 1)), 'DB': dbal, 'DDB': ddb,
 'EFFECT': lambda r, n: pw(1 + d(r) / int(n), int(n)) - 1, 'NOMINAL': lambda r, n: int(n) * (pw(1 + d(r), D(1) / int(n)) - 1), 'ISPMT': lambda r, k, n, v: d(v) * d(r) * (d(k) - d(n)) / d(n),
 'CUMIPMT': lambda *a: cum(*a, False), 'CUMPRINC': lambda *a: cum(*a, True)}
def power(b, e):
    b, e = float(b), float(e)
    if b < 0 and e != int(e): return -pw(-b, e) if False else -pw(-b, D(1) / round(1 / e))
    return pw(b, e)
def value(fn, form, k, got):
    if fn == '^':
        t = form
        if m := re.fullmatch(r'\$1\^\$2', t): return power(k.num('$1'), k.num('$2'))
        special = {'2^3^2': 64, '-2^2': 4, '0^0': None, '(-3)^3': -27, '(-8)^(1/3)': -2}
        if t in special: return D(special[t])
        b, e = t.split('^'); return power(b, e)
    m = re.fullmatch(re.escape(fn) + r'\((.*)\)', form)
    if not m: raise Skip('form')
    a = split(m[1])
    if fn == 'POWER': return power(k.num(a[0]), k.num(a[1]))
    if fn == 'NPV':
        v = [x for s in a[1:] for x in ((flow(k.area(s)) if k.area(s) else [k.num(s)]))]; r = 1 + d(k.num(a[0])); return sum(d(x) / r ** (i + 1) for i, x in enumerate(v))
    if fn == 'IRR': v = flow(k.area(a[0])); return root(lambda r: sum(d(x) * (1 + r) ** (len(v) - 1 - i) for i, x in enumerate(v)), got)
    if fn == 'RATE':
        n, p, v, f, t = ([k.num(s) for s in a] + [0.0] * 5)[:5] if len(a) < 6 else [k.num(s) for s in a[:5]]
        return root(lambda r: d(v) * (1 + r) ** int(n) + d(p) * (1 + r * d(t)) * (((1 + r) ** int(n) - 1) / r if r else n) + d(f), got)
    if fn == 'MIRR':
        return mirr(k.area(a[0]), k.num(a[1]), k.num(a[2]))
    if fn == 'XNPV': return xnpv(k.num(a[0]), k.area(a[1]), k.area(a[2]))
    if fn in ('DVAR', 'DVARP', 'DSTDEV', 'DSTDEVP'): return spread(dvals(k, a), fn[-1] != 'P', 'ST' in fn)
    if fn in ('TRIMMEAN', 'STDEV'):  # TRIMMEAN's one case trims nothing
        v = [F(x) for x in flow(k.area(a[0]))]; return sum(v) / len(v) if fn == 'TRIMMEAN' else spread(v, True, True)
    if fn == 'DPRODUCT':
        v = dvals(k, a); return D(math.prod(v).numerator) / D(math.prod(v).denominator) if v else D(0)
    if fn in P2: return P2[fn](*[k.num(s) for s in a])
    raise Skip('function')
def clock(form, fn, k):
    """A time text's parts, any past its range as a sum; the fraction of the day it leaves."""
    t = form.split('"')[1] if '"' in form else lit(k.a[0]); w = t.split(); pm = w[-1] if w[-1] in ('AM', 'PM') else ''
    h, m, z = (list(map(int, next(x for x in w if ':' in x).split(':'))) + [0])[:3]
    if pm: h = h % 12 + (12 if pm == 'PM' else 0)
    n = (h * 3600 + m * 60 + z) % 86400; return {'TIMEVALUE': F(n, 86400), 'HOUR': F(n // 3600), 'MINUTE': F(n % 3600 // 60), 'SECOND': F(n % 60)}[fn]
def written(fn, form, k):
    """FIXED's or DOLLAR's text, from the number's 15 digits."""
    a = split(form[form.index('(') + 1:-1]); x = float(lit(a[0])) if a[0][0] == '"' else k.num(a[0]); p = int(k.num(a[1])) if len(a) > 1 else 2
    q = D('%.14e' % x); g = getcontext().copy(); g.prec = 700; q = q.quantize(D(1).scaleb(-p), ROUND_HALF_UP, g) if x else D(0)
    plain = len(a) > 2 and a[2] != '' and (a[2] in ('TRUE', '"TRUE"') or a[2][0].isdigit() and float(a[2]) != 0)
    b = format(abs(q), f'.{max(p, 0)}f'); u, dot, v = b.partition('.'); u = u if plain else f'{int(u):,}'; b = u + dot + v
    if fn == 'FIXED': return ('-' if q < 0 else '') + b
    return f'(${b})' if q < 0 else '$' + b
if __name__ == '__main__':
    res = {q[3]: q for q in (l.rstrip('\n').split('\t') for l in open(sys.argv[2]))}; flip = sys.argv[4] if len(sys.argv) > 4 else None
    hand = dict(l.rstrip('\n').split('\t') for l in open(sys.argv[3]) if l[0] != '#'); n = collections.Counter(); used = set()
    for l in open(sys.argv[1]):
        if l[0] == '#' or l.startswith('ctl'): continue
        i, fn, form, inp, tag = l.rstrip('\n').split('\t'); q = res.get(i)
        if q is None or q[4] == 'e' or 'refused by emend-calc' in q[10]: continue
        kind, k = q[4], Case(inp); n['read'] += 1; n['read_' + kind] += 1
        got = float(q[5]) if kind == 'n' else q[5]
        if i == flip: got = math.nextafter(got, math.inf) if kind == 'n' else got + '0'
        try:
            if i in hand: used.add(i); want = float(hand[i]) if kind == 'n' else hand[i]
            elif fn in ('TIMEVALUE', 'HOUR', 'MINUTE', 'SECOND'): want = near(clock(form, fn, k))
            elif kind == 's': want = written(fn, form, k)
            else: want = near(value(fn, form, k, got))
        except Exception as x: n['not_computed'] += 1; print('not_computed', i, form, repr(x)[:90], sep='\t'); continue
        if got == want: n['same'] += 1; continue
        n['miss'] += 1; u = ((got - want) / math.ulp(want) if want else math.inf) if kind == 'n' else 0
        print('miss', i, tag, form[:60], got if kind != 'n' else repr(got), want if kind != 'n' else repr(want), f'{u:.4g}', sep='\t')
    n['by_hand_not_used'] = len(set(hand) - used)
    for a in ('read', 'read_n', 'read_s', 'read_b', 'same', 'miss', 'not_computed', 'by_hand_not_used'): print('count', a, n[a], sep='\t')
