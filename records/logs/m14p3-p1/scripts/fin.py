import random,sys,math
from decimal import Decimal as D,getcontext
from multiprocessing import Pool
def gen():
    R=random.Random(1476); L=[]
    def add(fn,args,c=()): L.append((f"f{len(L)}",fn,args,c))
    for _ in range(2000):
        w=R.random()<.5
        r=R.randrange(1,3000)/R.choice([10000,120000,100]) if R.random()<.8 else -R.randrange(1,90)/100
        n=R.choice([R.randrange(1,61),R.choice([120,180,240,360]),R.randrange(1,2000)/100])
        m=lambda s=1:float(R.randrange(-100000,100001)) if w else R.randrange(-10000000,10000001)/100
        t=R.choice([0,0,1]); k=R.randrange(1,int(n)+1) if n>=1 else 1
        add("PV",(r,n,m(),R.choice([0,m()]),t)); add("FV",(r,n,m(),R.choice([0,m()]),t)); add("PMT",(r,n,m(),R.choice([0,m()]),t))
        if n>=1: v=m(); f=R.choice([0,m()]); add("IPMT",(r,k,n,v,f,t)); add("PPMT",(r,k,n,v,f,t))
        add("NPER",(r,-abs(m())-1,abs(m())+1,R.choice([0,-abs(m())]),t))
        add("NPV",(r,)+tuple(m() for _ in range(R.randrange(1,30))))
        b=R.choice([3,5,7,1.5,.5,R.randrange(2,100000)/100]); add("LOG",(R.choice([float(R.randrange(1,100000)),R.randrange(1,1000000)/100,float(b)**R.randrange(1,9)]),b))
    for _ in range(1000):
        k=R.randrange(2,40); v=[-float(R.randrange(100,100000))]; v+=[abs(v[0])/k*R.randrange(80,300)/100//.01/100 for _ in range(k)]
        add("IRR",(),tuple(v)); add("RATE",(R.choice([12,24,36,48]),-R.randrange(10000,50000)/100,R.randrange(200000,1000000)/100,0,R.choice([0,1])))
    return L
def text(x): return repr(x)
def exact(a):
    getcontext().prec=70; fn,args,c,got=a; A=[D(x) for x in args]
    if fn=="LOG": return A[0].ln()/A[1].ln()
    if fn=="NPV": return sum(v/(1+A[0])**i for i,v in enumerate(A[1:],1))
    if fn in("IRR","RATE"):
        x=D(got)
        def h(r):
            if fn=="IRR": return sum(D(v)/(1+r)**i for i,v in enumerate(c))
            n,p,v,f,t=A; g=(1+r)**n; return v*g+p*(1+r*t)*(g-1)/r+f
        d=D(10)**-25
        for _ in range(6):
            x-=h(x)*2*d/(h(x+d)-h(x-d))
        return x
    if fn=="NPER": r,p,v,f,t=A; q=p*(1+r*t)/r; return ((q-f)/(v+q)).ln()/(1+r).ln()
    fv=lambda r,n,p,v,t:-(v*(1+r)**n+p*(1+r*t)*((1+r)**n-1)/r)
    pmt=lambda r,n,v,f,t:-(v*(1+r)**n+f)*r/((1+r*t)*((1+r)**n-1))
    if fn=="FV": return fv(*A)
    if fn=="PMT": return pmt(*A)
    if fn=="PV": r,n,p,f,t=A; g=(1+r)**n; return -(f+p*(1+r*t)*(g-1)/r)/g
    r,k,n,v,f,t=A; p=pmt(r,n,v,f,t); i=r*fv(r,k-1,p,v,D(0)) if t==0 else (D(0) if k==1 else r*(fv(r,k-2,p,v,D(1))-p))
    return i if fn=="IPMT" else p-i
def one(a):
    i,fn,args,c,g=a; res=[]
    base=next((x for x in g if x),None)
    if base is None: return fn,None
    t=exact((fn,args,c,float(base)))
    for x in g:
        if x is None: res.append(None); continue
        v=float(x); res.append((v==float(t), float(abs(D(v)-t)/D(math.ulp(float(t)))) if t else (0.0 if v==0 else 1e99)))
    return fn,res
if __name__=="__main__":
    L=gen()
    if sys.argv[1]=="list":
        for i,fn,a,c in L:
            fo=f"{fn}(AA1:AA{len(c)})" if fn=="IRR" else f"{fn}({','.join(map(text,a))})"
            print("\t".join((i,fn,fo,"|".join(f"{j+1}:27:{x!r}" for j,x in enumerate(c)) or "-","n","0")))
    else:
        G=[{q[1]:(q[3] if q[2]=="n" else None) for q in (l.rstrip().split("\t") for l in open(f"fin-{t}.out") if l.startswith("HELD"))} for t in sys.argv[2:]]
        S={}
        with Pool(6) as p:
            for fn,r in p.imap(one,[(i,fn,a,c,[g.get(i) for g in G]) for i,fn,a,c in L],50):
                s=S.setdefault(fn,[0,[[0,[]] for _ in G]])
                if r is None or None in r: continue
                s[0]+=1
                for j,x in enumerate(r): s[1][j][0]+=x[0]; s[1][j][1].append(x[1])
        print("function | numbers in all | "+" | ".join(f"{t}: nearest, middle error, largest (ulp)" for t in sys.argv[2:]))
        for fn,(n,q) in S.items(): print(fn,"|",n,"|"," | ".join(f"{c}, {sorted(e)[n//2]:.2g}, {max(e):.3g}" for c,e in q))
