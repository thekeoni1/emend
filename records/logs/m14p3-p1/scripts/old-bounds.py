"""old-bounds.py: the bounds of the old callers with e7eda0b's logarithm and with the new one, w = 2^-106.
An error bound is given relative to the result. add 3, product 8, division 13, root 6 and half its argument's."""
from math import log2, exp, log
L2 = log(2)
E = 45                                    # e^x with k 0 or 1, relative; 95 to the ends
def logs(L, A):                           # ln of an argument off by A w of itself, result L: old, new, in w of L
    e_old, e_new = max(0, L / L2) if L >= L2 else 0, max(0, (L + L2 / 2) / L2) if L > L2 / 2 else 0
    # old: 2q off by 51 absolute, y up to ln 2; e ln 2 off by 5.6 e, the last sum 3 of the sizes
    old = 51 + 3 * L2 + 5.6 * e_old + 3 * (L2 * e_old + L2) + A
    # new: 2q off by 76 of 1 - e^-y, y up to ln 2 / 2 in size; f is exact
    y = L if not e_new else L2 / 2
    new = 76 * (exp(y) - 1) + 3 * y + ((5.6 * e_new + 3 * (L2 * e_new + y)) if e_new else 3 * y) + A
    return old / L, new / L
def show(n, where, o, c): print(f"{n} | {where} | {o:.3g} w, 2^{log2(o) - 106:.1f} | {c:.3g} w, 2^{log2(c) - 106:.1f}")
print("function | result | old bound of it | new")
for n, A, low, half in (("ASINH", 10.5, 2**-27, 1), ("ACOSH", 1.1, 2**-25.5, 1), ("ACOSH", 13.5, 1, 1), ("ASINH", 10.5, 1, 1), ("ATANH, FISHER", 13, 2**-26, .5), ("ATANH, FISHER", 13, 2, .5)):
    show(n, f"from {low * half:.3g}", *logs(low, A))
for c in (1, 2, 1000): show("GEOMEAN", f"{c} numbers", *(13 * L2 + 8 * (c > 1) + 7.7 + a / c + E + 5 for a in (55, 42)))
up, dn, x = E * exp(.3), (E + 13) * exp(-.3), .3
s = (up + dn + 3 * (exp(x) + exp(-x))) / (exp(x) - exp(-x)); c = (up + dn + 3 * (exp(x) + exp(-x))) / (exp(x) + exp(-x))
show("SINH", "all", s, s); show("COSH", "all", 98, 98); show("TANH, FISHERINV", "all", s + c + 13, s + c + 13)
