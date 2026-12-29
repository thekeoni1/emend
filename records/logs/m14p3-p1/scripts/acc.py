import struct,sys
from decimal import Decimal as D,getcontext,Context
from fractions import Fraction as Fr
from multiprocessing import Pool
getcontext().prec=90; getcontext().Emin=-99999; getcontext().Emax=99999
f=lambda h:struct.unpack(">d",bytes.fromhex(h))[0]
def true(n,x,y):
    X,Y=D(x),D(y)
    if n=="exp": return X.exp()
    if n=="ln": return X.ln()
    if n=="log10": return X.ln()/D(10).ln()
    if n=="log2": return X.ln()/D(2).ln()
    if n=="ln1p": return (1+X).ln()
    if n=="pow": return X**int(y) if y==int(y) and abs(y)<=40 else (Y*X.ln()).exp()
    z=Y*(1+X).ln()
    return z.exp() if n=="at" else z.exp()-1
OV=D(2)**1024-D(2)**970
def near(t): return float("inf") if t>=OV else float(t)
def ulp(v):
    import math; return math.ulp(v)
def one(l):
    n,k,a,b,p,q,h,m,e=l.split()
    if n not in("exp","ln","log10","log2","pow","ln1p","at","less"): return None
    t=true(n,f(a),f(b)); w=near(t); r=[]
    for v in (f(p),f(q)):
        r.append((v==w, 0.0 if v==w else (1e9 if v in(float("inf"),) or w==float("inf") or v!=v else float(abs(D(v)-t)/D(ulp(w))))))
    rel=0.0
    if h!="-" and t!=0: rel=float(abs((D(f(h))+D(f(m)))*D(2)**int(e)/t-1)*D(2)**106)
    return n,k,r,rel
if __name__=="__main__":
    S={};M={}
    with Pool(6) as pool:
        for o in pool.imap(one,open(sys.argv[1]),400):
            if not o: continue
            n,k,r,rel=o; s=S.setdefault((n,k),[0,0,0.0,0,0.0]); s[0]+=1
            s[1]+=r[0][0]; s[2]=max(s[2],r[0][1]); s[3]+=r[1][0]; s[4]=max(s[4],r[1][1]); M[n]=max(M.get(n,0),rel)
    print("routine inputs | read | before: nearest, largest error of the rest (ulp) | after: the same")
    for k,s in S.items(): print(f"{k[0]} {k[1]} | {s[0]} | {s[1]}, {s[2]:.4g} | {s[3]}, {s[4]:.6g}")
    print("largest relative error of the pair, in 2^-106:",{k:round(v,1) for k,v in M.items()})
