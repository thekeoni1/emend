#!/usr/bin/env python3
"""The reference values of specs/0076 P1's tests, by Python's decimal module at
120 digits; nothing of emend-calc is read.
Usage: make-powers.py <directory>: writes powers.txt and checksums.txt."""
import math, random, struct, sys
from decimal import Decimal as D, getcontext
from multiprocessing import Pool
getcontext().prec = 120; getcontext().Emax = 10**8; getcontext().Emin = -10**8
MAX = sys.float_info.max; LEAST = 5e-324; NORMAL = sys.float_info.min
PAST = D(2) ** 1024 - D(2) ** 970
def small(f, second):  # f(x) = x + second x^2 + ..., for an x the 120 digits would lose
    return lambda x: x + second * x * x if abs(x) < D(10) ** -50 else f(x)
log1p = small(lambda x: (1 + x).ln(), D("-0.5"))
expm1 = small(lambda x: D(-1) if x < -300 else x.exp() - 1, D("0.5"))
def far(z): return D(0) if z < -800 else D(10) ** 400 if z > 800 else z.exp()
def power(x, y):
    if y == int(y) and abs(y) <= 64: return D(x) ** int(y)
    return far(D(y) * D(x).ln())
F = {"exp": lambda x, y: far(D(x)), "ln": lambda x, y: D(x).ln(), "log10": lambda x, y: D(x).ln() / D(10).ln(),
     "log2": lambda x, y: D(x).ln() / D(2).ln(), "power": power, "growth": lambda x, y: far(D(y) * log1p(D(x))),
     "growth_less": lambda x, y: D(10) ** 400 if D(y) * log1p(D(x)) > 800 else expm1(D(y) * log1p(D(x))),
     "growth_log": lambda x, y: log1p(D(x))}
bits = lambda x: struct.unpack(">Q", struct.pack(">d", x))[0]
def value(a):
    n, x, y = a; v = F[n](x, y)
    return bits(math.inf if v >= PAST else float(v) + 0.0)   # float() of a decimal rounds once and correctly
up, down = (lambda x: math.nextafter(x, math.inf)), (lambda x: math.nextafter(x, -math.inf))
E = {}
E["exp"] = [0.0, LEAST, 1e-300, 1e-17, up(2.0**-53), 1e-5, 0.1, 0.34, 0.35, 0.5, 1.0, 2.0, 10.0, 100.0, 700.0, 709.782712893384, up(709.782712893384), 710.0, up(710.0), 1000.0, 1e300]
E["exp"] += [-x for x in E["exp"][1:]] + [-708.3964185322641, down(-708.3964185322641), -720.5, -740.25, -744.4400719213812, down(-744.4400719213812), -745.0, -745.1332191019411, down(-745.1332191019411), -746.0, down(-746.0)]
one = [down(1.0), up(1.0), 1 - 2.0**-30, 1 + 2.0**-30, 0.999, 1.001, 0.9, 1.1, 0.75, 1.25, math.sqrt(2), up(math.sqrt(2)), math.sqrt(0.5), down(math.sqrt(0.5)), 1.5, 1.9999, 2.0, 0.5]
for n in ("ln", "log10", "log2"):
    E[n] = [LEAST, 1e-323, 3.3e-320, 1e-310, down(NORMAL), NORMAL, up(NORMAL), 1e-300, 1e-10, 0.001, 0.1, 3.0, 5.0, 10.0, 125.0, 1000.0, 12345.67, 1e10, 1e22, 1e23, 1e100, 1e300, MAX] + one
for n in ("ln", "log10"): E[n] += [1 + k * 2.0**-52 for k in range(2, 40)] + [1 - k * 2.0**-53 for k in range(2, 40)]
PW = [(MAX, 34.0), (LEAST, 34.0), (1e300, 3.0), (1e300, -3.0), (1e200, -20.0), (0.5, 1e308), (2.0, 1e308), (0.5, -1e308), (2.0, -1e308), (1.0, 1e308), (1.0, -5.0), (up(1.0), 1e18), (down(1.0), 1e18), (up(1.0), 5e18), (down(1.0), 9e18), (LEAST, 1.0), (MAX, 1.0), (MAX, 2.0), (LEAST, 2.0), (LEAST, 0.3), (MAX, 0.3), (1e-310, -0.9), (10.0, 308.0), (10.0, 309.0), (10.0, -308.0), (10.0, -320.0), (10.0, -323.0), (10.0, -324.0), (10.0, 23.0), (10.0, -5.0), (3.0, 34.0), (3.0, 35.0), (3.0, 33.0), (5.0, 23.0), (5.0, -34.0), (1.005, 120.0), (1.0045, 36.0), (1.1, 2.5), (2.0, 0.5), (4.0, 1.5), (0.1, 3.0), (0.1, -3.0), (7.0, 1/3), (8.0, 1/3), (1000.0, 1/3), (1e-200, 1.6), (0.3, 612.5), (0.3, 600.25)]
# The nearest root and quotient lie a hair from the middle of two doubles.
PW += [(x, y) for x in (up(1.0), down(1.0), up(up(1.0)), 1 - 3 * 2.0**-53, 1 + 3 * 2.0**-52, 1 - 5 * 2.0**-53, 4 - 2.0**-51, 4 + 2.0**-50, 9.0, 0.7, LEAST, 2e-320, MAX) for y in (0.5, -1.0, -0.5)]
R = random.Random(76)
NEAR = [4526458347800502, 4543885306550786, 4619723575576654, 4663060627120798, 4691463364816860, 4696637379339158, 4732570949897334, 4764758390727204, 4797136447748302, 4799436974858658, 4826740803455362, 4853175449558581, 4889509067008578, 5017593869129758, 5059465667261026, 5078160416645382, 5259296635906338, 5276938686109394, 5298352502788820, 5316991813459108, 5322981989608814, 5359079149933474, 5384724193248396, 5433304946044738, 5440503800133692, 5481939640292082, 5527402342438382, 5532337980645058, 5584820410479762, 5633797035358998, 5778203295494220, 5813097674954626, 5852518495683566, 6004799503160660, 6015585163436338, 6028126993990242, 6080991238998918, 6195114542651238, 6223412073831755, 6258053705355746, 6260414481236258, 6428029221663302, 6457373739988182, 6468322654107666, 6525673443791140, 6583997076838894, 6628645658878754, 6629242916101340, 6743444718440206, 6762858185200722, 6789477085927202, 6825891612808598, 6836844636365422, 7118995707580124, 7120733955830052, 7143133470683622, 7209683550988788, 7210714368219586, 7302143716234066, 7331062497459854, 7341008258195058, 7367710770432518, 7440678027627698, 7502829227184258, 7571806663240402, 7637721365894914, 7857326865746386, 7923715856877378, 7941263984545340, 7943203006394820, 7966213734168822, 7997569094099302, 8042426583074580, 8263449212651198, 8340967600624526, 8413745725510706, 8414153661196722, 8480179861092514, 8573369051977618, 8599630430979522, 8614211686276086, 8712776903364457, 8716460134775102, 8837852221345158, 8852837397806754, 8974540322080660, 9002296740580796, 9007199120523265, 9007199254740989, 9007199254740991]
# 1/x within 13 2^-106 of the middle of two doubles: every such x, by scripts/reciprocal.py.
PW += [(float(x), -1.0) for x in NEAR]
PW += [(R.randrange(3, 200) / R.choice([1, 10, 100]), float(R.randrange(-33, 34) or 7)) for _ in range(20)]
PW += [(R.uniform(0.01, 50), R.uniform(-60, 60)) for _ in range(20)]
# Subnormal results.
PW += [(R.uniform(1.5, 9), float(-R.randrange(1, 34))) for _ in range(4)]
for _ in range(60):
    x = R.uniform(1.5, 40); e = R.uniform(-1074, -1022) * math.log(2) / math.log(x); PW.append((x, R.choice([e, float(round(e))])))
for _ in range(10):
    n = R.randrange(3, 34); PW.append((math.exp(R.uniform(-1074, -1022) * math.log(2) / n), float(n)))
E["power"] = PW
RATES = [LEAST, 1e-320, 1e-310, 1e-300, 1e-100, 1e-30, 2.0**-61, 2.0**-60, up(2.0**-60), 1e-15, 1e-9, 1e-7, 0.0001, 0.0045, 0.005, 0.01, 0.05, 0.1, 0.5, 1.0, 10.0, 1e10, 1e300, 1e308]
RATES += [-r for r in RATES if r < 1] + [-0.9, -0.99, down(1.0) * -1]
E["growth_log"] = RATES + [0.0]
# A subnormal rate times 2.5 is the middle of two doubles, but for a hair.
G = [(r, n) for r in RATES for n in (1.0, -1.0, 12.0, -120.0, 2.5 if abs(r) >= NORMAL else 3.0)]
G += [(1e-9, 1e9), (1e-9, 1e13), (1e-15, -1e18), (LEAST, 1e308), (LEAST, -1e308), (1e-300, 1e299), (1e-300, 1e303), (1e-307, 1e308), (-1e-307, 1e308), (0.1, 1e308), (0.1, -1e308), (-0.1, 1e308), (0.5, 1750.0), (0.5, 1751.0), (0.5, -1750.0), (0.5, -1800.0), (0.5, -1838.0), (1.0, 1023.0), (1.0, 1024.0), (1.0, -1074.0), (1.0, -1076.0), (3.0, -511.5), (0.4, 1.0), (0.41, 1.0), (0.05, -2.0), (0.0, 5.0), (0.0, 1e308)]
# Rates of 2^-59 to 2^-40; and rates times periods in the middle of two doubles, but for a hair.
G += [(R.choice([1, -1]) * R.uniform(1, 2) * 2.0**R.randrange(-59, -40), R.choice([1.0, 2.0, -3.0, 0.7])) for _ in range(60)]
G += [((2**52 + 2 * R.randrange(2**49) + 1) * 2.0**-R.randrange(114, 140), n) for _ in range(6) for n in (0.75, 3.0)]
E["growth"] = E["growth_less"] = G
RANGES = [("exp", (-745.0, 709.0), None), ("ln", (0.0, 1000.0), None), ("log10", (0.0, 1000.0), None), ("log2", (0.0, 1000.0), None), ("power", (0.0, 100.0), (-100.0, 100.0)), ("growth", (0.0, 0.3), (-480.0, 480.0)), ("growth_less", (0.0, 0.3), (-480.0, 480.0)), ("growth_log", (-1.0, 1.0), None)]
def inputs(a, b):
    s = 0x9E3779B97F4A7C15; M = 0xFFFFFFFFFFFFFFFF; out = []
    def r(lo, hi):
        nonlocal s
        s ^= s << 13 & M; s ^= s >> 7; s ^= s << 17 & M
        return lo + (s >> 11) / 2.0**53 * (hi - lo)
    for _ in range(10000): x = r(*a); out.append((x, r(*b) if b else 0.0))
    return out
if __name__ == "__main__":
    out = sys.argv[1]
    print("python", sys.version.split()[0], "libmpdec", __import__("decimal").__libmpdec_version__)
    with Pool(12) as pool:
        jobs = []
        for n, v in E.items():
            for x in dict.fromkeys(v): jobs.append((n, *(x if isinstance(x, tuple) else (x, 0.0))))
        with open(out + "/powers.txt", "w") as f:
            f.write("# Made outside the repository by Python's decimal module at 120 digits, and not by the\n# code under test (specs/0076, \"The crate's own routines (P1)\").\n# routine, input, second input (the power or the periods), result: the bits of doubles\n")
            for (n, x, y), g in zip(jobs, pool.map(value, jobs, 20)): f.write(f"{n} {bits(x):016x} {bits(y):016x} {g:016x}\n")
        with open(out + "/checksums.txt", "w") as f:
            for n, a, b in RANGES:
                h = 0xCBF29CE484222325
                for g in pool.map(value, [(n, x, y) for x, y in inputs(a, b)], 200): h = (h ^ g) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
                f.write(f"{n} {a} {b} {h:016x}\n")
