"""turned.py <answers before> <answers after>: each call of MIRR of eleven.py's list that gave a number before and is
#NUM! after, judged against eleven.py's exact value: right before (to 1E-12 of 1 and the value), or not."""
import sys
from decimal import Decimal as D
import os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import eleven as e
r=lambda p:{q[1]:q[2:] for q in (l.rstrip("\n").split("\t") for l in open(p) if l.startswith("HELD"))}
a,b=r(sys.argv[1]),r(sys.argv[2]); T={"right":0,"wrong":0}; back=0; other=0
for i,(k,f,x,c) in enumerate(e.calls()):
    u,v=a[f"{f}-{i}"],b[f"{f}-{i}"]
    if f!="MIRR": other+=u!=v; continue
    if u[0]=="v" and v[0]=="n": back+=1
    if not(u[0]=="n" and v==["v","#NUM!"]): continue
    try: w=e.oracle(f,x,c)
    except e.E as z: T["wrong"]+=1; print("wrong before",k,x[1:],"was",u[1],"right",z); continue
    ok=abs(D(float(u[1]))-w)<=D("1e-12")*(1+abs(w)); T["right" if ok else "wrong"]+=1
    if ok: print(f"right before: MIRR(A1:A{len(c[0][0])},{x[1]!r},{x[2]!r}) was {u[1]}, exact {w:.16e}; A = {[y for y in c[0][0]]}")
print(f"MIRR: a number before and #NUM! now {sum(T.values())}: right before {T['right']}, wrong before {T['wrong']}; #NUM! before and a number now {back}; calls of the other ten that moved {other}")
