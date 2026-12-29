"""The second reference (specs/0075 ruling U 1): for each case of 0075.txt whose emend-calc value is a number, the double
nearest the exact value of the inputs' doubles. Statistics by whole-number fractions; series, roots and logarithms by the
decimal module at 400 digits. Written apart from the crate; the definitions are those of Microsoft's pages, and where a
choice of the specs' rules decides which numbers are read, that choice. An argument's own arithmetic is done in doubles.
Usage: exact.py <case file> <results of --cases-results> [<id whose last bit is changed>]. Output: a line a case, then counts."""
import math, re, struct, sys
from decimal import Decimal as D, getcontext, Context, ROUND_HALF_EVEN, MAX_EMAX, MIN_EMIN
from fractions import Fraction as F
getcontext().prec = 400; getcontext().Emax = MAX_EMAX; getcontext().Emin = MIN_EMIN
def dec(q): return D(q.numerator) / D(q.denominator)
def fr(d): return F(d)
class Err(Exception): pass
def near(q):
    q = fr(q) if isinstance(q, D) else F(q)
    try: return q.numerator / q.denominator
    except OverflowError: raise Err('past the doubles')
def root(q): return dec(F(q)).sqrt()
def series(x, sgn, k):  # x^k/k! + sgn x^(k+2)/(k+2)! ...
    t = x ** k / math.factorial(k); s = D(0); n = k
    while t and abs(t) > abs(s) * D(10) ** -390: s += t; t = t * sgn * x * x / ((n + 1) * (n + 2)); n += 2
    return s
def atan(x):
    if x < 0: return -atan(-x)
    if x > 1: return PI / 2 - atan(1 / x)
    n = 0
    while x > D('0.05'): x = x / (1 + (1 + x * x).sqrt()); n += 1
    s, p, k = D(0), x, 1
    while p and abs(p) > D(10) ** -390 * x: s += p / k if k % 4 == 1 else -p / k; p *= x * x; k += 2
    return s * 2 ** n
def pi():
    a = lambda n: (lambda x: (sum(((-1) ** k * x ** (2 * k + 1) / (2 * k + 1)) for k in range(700)), 0)[0])(D(1) / n)
    return 4 * (4 * a(5) - a(239))
PI = pi()
def turn(x): x = dec(F(x)); return x - (x / (PI / 2)).to_integral_value() * (PI / 2), int((x / (PI / 2)).to_integral_value()) % 4
def sin(x): r, q = turn(x); return [series(r, -1, 1), series(r, -1, 0) if r else D(1), -series(r, -1, 1), -(series(r, -1, 0) if r else D(1))][q]
def cos(x): r, q = turn(x); c = series(r, -1, 0) if r else D(1); s = series(r, -1, 1); return [c, -s, -c, s][q]
def sinh(x): x = dec(F(x)); return series(x, 1, 1) if abs(x) < 1 else (x.exp() - (-x).exp()) / 2
def cosh(x): x = dec(F(x)); return (x.exp() + (-x).exp()) / 2
def ln1(q): return dec(F(q)).ln()
def asinh(x):
    x = dec(F(x))
    if abs(x) < 1:  # atanh(x / sqrt(1 + x^2)) as a series after halving is not needed at 400 digits
        with_prec = x + (x * x + 1).sqrt(); return with_prec.ln()
    return (abs(x) + (x * x + 1).sqrt()).ln().copy_sign(x)
def atan2(x, y):
    x, y = dec(F(x)), dec(F(y))
    if x == 0: return (PI / 2).copy_sign(y)
    a = atan(y / x); return a if x > 0 else a + PI if y >= 0 else a - PI
def asin(x): x = dec(F(x)); return (PI / 2).copy_sign(x) if abs(x) == 1 else atan(x / (1 - x * x).sqrt())
def d15(x): x = F(x); return x if x.denominator == 1 else F(D('%.14e' % float(x)))  # a whole number is kept
def whole(x): return math.trunc(d15(x))
# The arguments.
def num(s):
    try: return float(s)
    except ValueError: return None
class Area:
    def __init__(self, rows): self.rows = rows
    def cells(self): return [c for r in self.rows for c in r]
def cell(s):
    if s == '': return None
    if s[0] == '"': return s[1:-1]
    if s in ('TRUE', 'FALSE'): return s == 'TRUE'
    return float(s)
def parse(formula, inp):
    row, _, block = inp.partition('^'); row = [cell(x) for x in row.split('|')] if row != '-' else []
    block = [[cell(x) for x in r.split('|')] for r in block.split(';')] if block else []
    toks = re.findall(r'"[^"]*"|#\d+:\d+(?:\.\d+)?|#\d+\.\d+|\$\d|[A-Za-z_][\w.]*|\d[\d.]*(?:E[-+]?\d+)?|[-+*/^(),]', formula); assert ''.join(toks) == formula, formula
    pos = 0
    def peek(): return toks[pos] if pos < len(toks) else None
    def take():
        nonlocal pos; pos += 1; return toks[pos - 1]
    def prim():
        t = take()
        if t == '(': v = expr(); assert take() == ')'; return v
        if t == '-': return -one(prim_pow())
        if t[0] == '"': return ('typed', t[1:-1])
        if t == 'TRUE' or t == 'FALSE': return ('typed', t == 'TRUE')
        if t[0] == '$': return Area([[row[int(t[1]) - 1]]])
        if t[0] == '#':
            m = re.match(r'#(\d+)(?::(\d+))?(?:\.(\d+))?$', t); a, b = int(m[1]), int(m[2] or m[1])
            if m[2]: return Area([(r + [None] * 9)[a - 1:b] for r in (block + [[]] * int(m[3]))[:int(m[3])]])
            return Area([[block[int(m[3]) - 1][a - 1]]])
        if t[0].isdigit(): return float(t)
        assert take() == '('; args = []
        while True:
            args.append(None if peek() in (',', ')') else expr())
            if take() == ')': break
        if args == [None] : args = []
        return call(t.replace('_xlfn.', ''), args)
    def one(v): return v.rows[0][0] if isinstance(v, Area) else v
    def prim_pow():
        v = prim()
        while peek() == '^': take(); v = one(v) ** prim()
        return v
    def term():
        v = prim_pow()
        while peek() in ('*', '/'): o = take(); w = prim_pow(); v = one(v) * one(w) if o == '*' else one(v) / one(w)
        return v
    def expr():
        v = term()
        while peek() in ('+', '-'): o = take(); w = term(); v = one(v) + one(w) if o == '+' else one(v) - one(w)
        return v
    v = expr(); assert pos == len(toks); return v
def one(v):
    if isinstance(v, Area): v = v.rows[0][0]
    if isinstance(v, tuple): v = v[1]
    if v is None: return 0.0
    if isinstance(v, bool): return float(v)
    return float(v)
def lst(args, a=False):  # the numbers of a list; `a` counts booleans and texts of a reference
    out = []
    for v in args:
        if isinstance(v, Area):
            for c in v.cells():
                if isinstance(c, float): out.append(F(c))
                elif a and c is not None: out.append(F(1 if c is True else 0))
        else: out.append(F(one(v)))
    return out
def pairs(a, b):
    a, b = ([c for c in v.cells()] if isinstance(v, Area) else [v if isinstance(v, float) else None] for v in (a, b))
    return zip(*[(F(x), F(y)) for x, y in zip(a, b) if isinstance(x, float) and isinstance(y, float)]) if any(isinstance(x, float) and isinstance(y, float) for x, y in zip(a, b)) else ((), ())
def dev(v): m = F(sum(v), len(v)); return [x - m for x in v]
def P(a, b): return sum((x * y for x, y in zip(a, b)), F(0))
def rt(s, q): return root(q).copy_sign(D(1) if s > 0 else D(-1)) if s else D(0)
def even(x, odd):
    v = abs(d15(x)); n = math.ceil(v)
    if odd: n += 1 - n % 2
    else: n += n % 2
    return n if x >= 0 else -n
def rank(v, x, sig):
    v = sorted(v); x = F(x); n = len(v) - 1
    if len(v) == 1: r = F(1)
    elif x in v: r = F(v.index(x), n)
    else:
        lo = max(i for i, t in enumerate(v) if t < x); lo = v.index(v[lo]); hi = min(i for i, t in enumerate(v) if t > x)
        r = (lo + (x - v[lo]) / (v[hi] - v[lo]) * (hi - lo)) / n
    if sig >= 16: return r
    return F(math.trunc((r if x in v else d15(r)) * 10 ** sig), 10 ** sig)
def corr(a, b): x, y = dev(a), dev(b); c = P(x, y); return rt(c, c * c / (P(x, x) * P(y, y)))
def slope(y, x): x, y = dev(x), dev(y); return P(x, y) / P(x, x)
def mean(v): return F(sum(v), len(v))
def var(v, s): return P(dev(v), dev(v)) / (len(v) - s)
def call(f, a):
    x = lambda i=0: F(one(a[i])) if i < len(a) else None
    A = f in ('STDEVA', 'STDEVPA', 'VARA', 'VARPA')
    if f == 'PI': return math.pi
    if f == 'SUBTOTAL': n = int(one(a[0])) % 100; f, a = {7: 'STDEV', 8: 'STDEVP', 10: 'VAR', 11: 'VARP'}[n], a[1:]
    if f in ('VAR', 'VARA', 'STDEV', 'STDEVA', 'VARP', 'VARPA', 'STDEVP', 'STDEVPA'):
        q = var(lst(a, A), 0 if 'P' in f else 1); return near(q) if f[0] == 'V' else near(root(q))
    if f in ('COVAR', 'COVARIANCE.P', 'COVARIANCE.S'): u, v = pairs(*a); return near(P(dev(u), dev(v)) / (len(u) - (f[-1] == 'S')))
    if f in ('CORREL', 'PEARSON'): return near(corr(*pairs(*a)))
    if f == 'RSQ': u, v = map(dev, pairs(*a)); return near(P(u, v) ** 2 / (P(u, u) * P(v, v)))
    if f == 'SLOPE': return near(slope(*pairs(*a)))
    if f == 'INTERCEPT': y, x_ = pairs(*a); return near(mean(y) - slope(y, x_) * mean(x_))
    if f == 'FORECAST': y, x_ = pairs(*a[1:]); return near(mean(y) + slope(y, x_) * (x() - mean(x_)))
    if f == 'STEYX': y, x_ = map(dev, pairs(*a)); return near(root((P(y, y) - P(x_, y) ** 2 / P(x_, x_)) / (len(y) - 2)))
    if f[:4] == 'SUMX': u, v = pairs(*a); return near(sum({'SUMX2MY2': p * p - q * q, 'SUMX2PY2': p * p + q * q, 'SUMXMY2': (p - q) ** 2}[f] for p, q in zip(u, v)) if u else 0)
    if f == 'AVEDEV': v = lst(a); return near(sum(map(abs, dev(v))) / len(v))
    if f == 'DEVSQ': v = dev(lst(a)); return near(P(v, v))
    if f == 'GEOMEAN': v = lst(a); return near((sum(dec(t).ln() for t in v) / len(v)).exp())
    if f == 'HARMEAN': v = lst(a); return near(len(v) / sum(1 / t for t in v))
    if f == 'SKEW': v = lst(a); n = len(v); e = dev(v); s = var(v, 1); c = sum(t ** 3 for t in e) * F(n, (n - 1) * (n - 2)); return near(rt(c, c * c / s ** 3))
    if f == 'KURT': v = lst(a); n = len(v); e = dev(v); s = var(v, 1); return near(sum(t ** 4 for t in e) / s ** 2 * F(n * (n + 1), (n - 1) * (n - 2) * (n - 3)) - F(3 * (n - 1) ** 2, (n - 2) * (n - 3)))
    if f == 'TRIMMEAN': v = sorted(lst(a[:1])); k = math.trunc(d15(len(v) * F(one(a[1]))) / 2) if one(a[1]) else 0; return near(mean(v[k:len(v) - k]))
    if f == 'PERCENTRANK': return near(rank(lst(a[:1]), one(a[1]), whole(one(a[2])) if len(a) > 2 else 3))
    if f == 'STANDARDIZE': return near((x(0) - x(1)) / x(2))
    if f == 'FISHER': q = x(); return near(ln1((1 + q) / (1 - q)) / 2)
    if f == 'FISHERINV': return near(sinh(x()) / cosh(x()))
    if f in ('SIN', 'COS'): return near((sin if f == 'SIN' else cos)(x()))
    if f == 'TAN': return near(sin(x()) / cos(x()))
    if f in ('SINH', 'COSH'): return near((sinh if f == 'SINH' else cosh)(x()))
    if f == 'TANH': return near(sinh(x()) / cosh(x()))
    if f == 'ASIN': return near(asin(x()))
    if f == 'ACOS': return near(PI / 2 - asin(x()))
    if f == 'ATAN': return near(atan(dec(x())))
    if f == 'ATAN2': return near(atan2(x(0), x(1)))
    if f == 'ASINH': return near(asinh(x()))
    if f == 'ACOSH': t = dec(x()); return near((t + (t * t - 1).sqrt()).ln())
    if f == 'ATANH': q = x(); return near(ln1((1 + q) / (1 - q)) / 2)
    if f == 'DEGREES': return near(dec(x()) * 180 / PI)
    if f == 'RADIANS': return near(dec(x()) * PI / 180)
    if f == 'SQRTPI': return near((dec(x()) * PI).sqrt())
    if f in ('EVEN', 'ODD'): return near(even(one(a[0]), f == 'ODD'))
    if f == 'FACT': return near(math.factorial(whole(one(a[0]))))
    if f == 'COMBIN': n, k = whole(one(a[0])), whole(one(a[1])); return near(math.comb(n, min(k, n - k)))
    if f == 'PERMUT': return near(math.perm(whole(one(a[0])), whole(one(a[1]))))
    if f == 'QUOTIENT': return near(math.trunc(d15(near(x(0) / x(1)))))
    if f in ('GCD', 'LCM'): v = [whole(t) for t in lst(a)]; return near((math.gcd if f == 'GCD' else math.lcm)(*v) if v else 0)
    if f == 'NA': raise Err('#N/A')
    raise Err('no definition of ' + f)
def main():
    cases = {q[0]: q for q in (l.rstrip('\n').split('\t') for l in open(sys.argv[1]) if l[0] != '#')}
    plant = sys.argv[3] if len(sys.argv) > 3 else ''; n = {'read': 0, 'same_double': 0, 'miss': 0, 'not_computed': 0}
    for l in open(sys.argv[2]):
        q = l.rstrip('\n').split('\t')
        if q[0] not in cases or cases[q[0]][1] == 'control' or q[4] != 'n' or 'refused by emend-calc' in l: continue
        n['read'] += 1; ours = float(q[5])
        if q[0] == plant: ours = math.nextafter(ours, math.inf)
        c = cases[q[0]]
        try: e = parse(c[2], c[3])
        except (Err, ArithmeticError, ValueError, TypeError, AttributeError, IndexError, KeyError, AssertionError) as x: n['not_computed'] += 1; print('not_computed', q[0], c[2], repr(ours), type(x).__name__, x, sep='\t'); continue
        if ours == e: n['same_double'] += 1; continue
        n['miss'] += 1; u = abs(F(ours) - F(e)) / F(math.ulp(e)); print('miss', q[0], c[4], repr(ours), repr(float(e)), 'units %.3g' % (float(u) if u < 10 ** 300 else math.inf), c[2] + ' ' + c[3], sep='\t')
    for k, v in n.items(): print('count', k, v, sep='\t')
main()
