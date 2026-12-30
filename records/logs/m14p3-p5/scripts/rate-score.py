"""score.py <calls> <answers now> <answers with s worked as the growth itself>: each rate against the exact root nearest it (120 digits)."""
import sys,math,collections
from decimal import Decimal as D,getcontext
from multiprocessing import Pool
getcontext().prec=120
def h(q,r):
    n,p,v,f,t=q
    if r==0: return v+p*n+f
    s=(1+r)**-n; return v+p*(1+r*t)*(1-s)/r+f*s
def root(q,x):
    x=D(x); d=D(10)**-40
    try:
        for _ in range(60):
            a=h(q,x); g=(h(q,x+d)-h(q,x-d))/(2*d)
            if g==0: return None
            y=x-a/g
            if y<=-1: return None
            if abs(y-x)<=D(10)**-34*max(abs(y),D(10)**-20): return y
            x=y
    except Exception: return None
def one(a):
    i,fo,x,y=a; q=[D(float(z)) for z in fo[5:-1].split(",")[:5]]; o=[]
    for z in (x,y):
        if z is None: o.append(None); continue
        r=root(q,z)
        o.append(math.inf if r is None else float(abs(D(z)-r)/D(math.ulp(float(r) or 5e-324))))
        if o[-1]!=math.inf and r!=0: o[-1]=(o[-1],float(abs((D(z)-r)/r)))
        elif o[-1]!=math.inf: o[-1]=(o[-1],0.0)
        else: o[-1]=(math.inf,math.inf)
    return i,fo,x,y,o
if __name__=="__main__":
    A=[{q[1]:float(q[3]) if q[2]=='n' else None for q in (l.rstrip('\n').split('\t') for l in open(f))} for f in sys.argv[2:4]]
    C=[(q[0],q[2],A[0][q[0]],A[1][q[0]]) for q in (l.rstrip('\n').split('\t') for l in open(sys.argv[1]))]
    with Pool(8) as P: R=P.map(one,C,200)
    for name,pre in(("P1's and P4's sets","R"),("long terms","L")):
        S=[r for r in R if r[0][0]==pre]; print(name,"calls",len(S))
        T=collections.Counter(); w=[]
        for i,fo,x,y,(a,b) in S:
            k=lambda o:"refused" if o is None else "to 1E-13" if o[1]<=1e-13 else "to 1E-10" if o[1]<=1e-10 else "to 1E-6" if o[1]<=1e-6 else "wrong"
            T[k(a),k(b)]+=1
            if a and a[1]>1e-13 and (b is None or b[1]<a[1]/10): w.append((a[1],fo,x,y,b and b[1]))
        for k,v in sorted(T.items()): print("  now",k[0],"| with the growth itself",k[1],":",v)
        w.sort(key=lambda z:-z[0]); print("  off now by more than 1E-13 and ten times better or refused with it:",len(w))
        for z in w[:12]: print("   ",*z)
