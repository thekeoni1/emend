"""roots.py <calls> <answers now> <answers with the growth itself>: the long-term calls again, each rate against EVERY root of its call (ruling X 8).
A root is a change of sign of the equation, or a touch of 0, over 1 + rate from 1E-6 to 1E4, on 2400 places, each then halved to 1E-40 of 1 + rate."""
import sys,collections,bisect
from decimal import Decimal as D,getcontext
from multiprocessing import Pool
getcontext().prec=80
P=[D(10)**(D(i)/D(240)-6) for i in range(2401)]
def h(q,e):
    n,p,v,f,t=q; r=e-1; s=e**-n
    return v+p*(n if r==0 else (1+r*t)*(1-s)/r)+f*s
def halve(q,a,b):
    x=h(q,a)
    while b-a>D(10)**-40*a:
        m=(a+b)/2; y=h(q,m)
        if y==0: return m
        if (y<0)==(x<0): a=m
        else: b=m
    return (a+b)/2
def roots(q):
    q=[int(q[0])]+[D(z) for z in q[1:]]; V=[h(q,e) for e in P]; o=[]; S=[]
    for i in range(1,len(P)):
        if (V[i]<0)!=(V[i-1]<0): S.append((P[i-1],P[i]))
        elif i<len(P)-1 and abs(V[i])<=abs(V[i-1]) and abs(V[i])<=abs(V[i+1]) and (V[i]<0)==(V[i+1]<0):
            a,b=P[i-1],P[i+1]            # near 0 and no change of sign seen: the least |h| between, for two roots close by
            for _ in range(90):
                c,d=a+(b-a)/3,b-(b-a)/3
                if (h(q,c)<0)!=(V[i]<0) : a=b=c; break
                if (h(q,d)<0)!=(V[i]<0) : a=b=d; break
                if abs(h(q,c))<abs(h(q,d)): b=d
                else: a=c
            m=(a+b)/2
            if (h(q,m)<0)!=(V[i]<0): S+=[(P[i-1],m),(m,P[i+1])]
    return [halve(q,a,b)-1 for a,b in S]
def one(a):
    fo,x,y=a; z=fo[5:-1].split(","); q=[float(c) for c in z[:5]]; R=roots(q); k=[]
    for g in (x,y): k.append("refused" if g is None else "right" if any(abs(D(g)-r)<=D("1e-10")*abs(r) for r in R) else "wrong")
    ratio=abs(q[3]/q[2]); return ratio,len(R),k[0],k[1],fo,x,[float(r) for r in R]
if __name__=="__main__":
    A=[{q[1]:float(q[3]) if q[2]=='n' else None for q in (l.rstrip('\n').split('\t') for l in open(f))} for f in sys.argv[2:4]]
    C=[(q[2],A[0][q[0]],A[1][q[0]]) for q in (l.rstrip('\n').split('\t') for l in open(sys.argv[1])) if q[0][0]=='L']
    with Pool(8) as pool: R=pool.map(one,C,50)
    print("calls",len(R),"by the number of roots",sorted(collections.Counter(r[1] for r in R).items()))
    B=[1e6,1e10,1e14]; N=["below 1E6","1E6 to 1E10","1E10 to 1E14","1E14 and above"]; T=[collections.Counter() for _ in N]
    for r in R: t=T[bisect.bisect_right(B,r[0])]; t["calls"]+=1; t[r[2]]+=1; t["with "+r[3]]+=1; t["two roots"]+=r[1]==2; t["refused, no root"]+=r[2]=="refused" and r[1]==0
    for n,t in zip(N,T): print(n,"| calls",t["calls"],"right",t["right"],"wrong",t["wrong"],"refused",t["refused"],"| with the growth itself right",t["with right"],"wrong",t["with wrong"],"refused",t["with refused"],"| two roots",t["two roots"],"| refused and no root",t["refused, no root"])
    for r in R:
        if r[4].startswith("RATE(400,-0.029063"): print(*r)
        if r[3]=="wrong": print("wrong with the growth itself",*r)
