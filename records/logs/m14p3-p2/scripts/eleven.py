"""eleven.py list <calls.tsv> | eleven.py score <calls.tsv> <answers> [quiet]
Calls of the 11 functions of specs/0076 P2 over the kinds of input ruling J 3 names, and each answer against
a second implementation: the rules of the note and the ruling, written here apart from the crate, in decimals
of 80 digits and more. A call: id, kind, formula, cells, arguments. Exits 1 where a rule or a claim does not hold."""
import math,random,sys
from decimal import Decimal as D,getcontext,ROUND_HALF_UP,localcontext
from fractions import Fraction as Fr
from multiprocessing import Pool
MONEY="CUMIPMT CUMPRINC".split()
def calls():
    R=random.Random(20760); L=[]
    def add(kind,fn,args,cells=()): L.append((kind,fn,tuple(args),tuple(cells)))
    U=R.uniform; C=R.choice; I=R.randrange
    def money(k):
        return {"whole":lambda:float(I(1,1000001)),"cents":lambda:I(1,100000001)/100,"random":lambda:U(1,1e6),"ends":lambda:C([10**U(-307,-250),10**U(250,307),5e-324*I(1,1000),1.7976931348623157e308])}[k]()
    def rate(k):
        return {"whole":lambda:float(I(1,6)) if R.random()<.3 else I(1,101)/C([100,1200,400,36500]),"cents":lambda:I(1,3001)/10000,"random":lambda:10**U(-12,1),"ends":lambda:C([10**U(-307,-20),5e-324*I(1,1000),10**U(2,298)])}[k]()
    for kind in("whole","cents","random","ends"):
        for _ in range(3000):
            n=C([1,2,3,12,36,60,120,240,360,360,480,1200,I(1,5000)]) if kind!="ends" else C([1,3,360,10**6,2**40,10**12])
            s=C([1,1,I(1,n+1)]); e=C([s,n,I(s,n+1),min(n,s+11)]); t=I(2); r=rate(kind); v=money(C([kind,"cents"]) if kind=="ends" else kind)
            for f in MONEY: add(kind,f,(r,n,v,s,e,t))
        for _ in range(1000):
            c=money(kind); s=C([0.0,c*U(0,1),c,c*U(0,.2)]); s=float(round(s)) if kind=="whole" else round(s,2) if kind=="cents" else s
            n=C([1,3,5,6,10,25,60,I(1,200)]); p=I(1,n+1)
            if kind=="random": n=C([n,U(1,40)]); p=U(1,n)
            add(kind,"SLN",(c,s,n)); add(kind,"SYD",(c,s,n,p)); add(kind,"ISPMT",(rate(kind),p,n,c))
            add(kind,"DDB",(c,s,n,p)+C([(),(1.5,),(2.0,),(1.0,),(round(U(.1,4),2),)]))
            add(kind,"DB",(c,s,n,I(1,int(n)+2))+C([(),(I(1,12),),(12,)]))
            m=C([1,2,4,12,52,365,8760,10**9]); add(kind,"EFFECT",(rate(kind),m)); add(kind,"NOMINAL",(rate(kind),m))
            k=C([2,3,6,12,60]); w=lambda:money(kind); q=[-w()]+[C([1,1,-1,0])*w() for _ in range(k-2)]+[w()]
            add(kind,"MIRR",("@",)+tuple(C([0.0,rate("cents"),rate("whole")]) for _ in "ab"),[(q,1)])
            d=[39448]+[39448+I(0,9000) for _ in range(k-1)]; r=rate(kind) if kind!="ends" else rate("whole"); add(kind,"XNPV",(r,"@","@"),[(q,1),(d,2)])
    for _ in range(3000):  # rates of 100 percent a period and over: the interest a hair under a product, which can be on a middle
        n=C([12,60,120,360,I(2,500)]); s=C([1,I(1,n+1)]); add("rates 1 to 5","CUMIPMT",(float(I(1,6)),n,I(1,100000001)/100,s,C([s,I(s,n+1),min(n,s+11)]),I(2)))
    # The edges: every argument in turn takes each of these.
    base={"SLN":(300,75,10),"SYD":(300,75,10,2),"DB":(1000,100,6,2,7),"DDB":(2400,300,10,2,1.5),"EFFECT":(.05,4),"NOMINAL":(.05,4),"CUMIPMT":(.1,5,100,2,4,1),"CUMPRINC":(.1,5,100,2,4,0),"ISPMT":(.1,1,3,4000),"MIRR":("@",.1,.12),"XNPV":(.1,"@","@")}
    edge=[-1e308,-2,-1.5,-1.0000000000000002,-1,-.5,-5e-324,0,5e-324,.5,.9999999999999999,1,1.0000000000000002,1.5,2,2.9,3.5,4,5,5.5,6,6.5,6.999,7,7.5,8,10,10.5,11,12,12.9,13,300,400,1e10,1e17,1e299]
    for f,b in base.items():
        cells={"MIRR":[([-100,-20,60,90],1)],"XNPV":[([-100,60,70],1),([39448,39600,39900],2)]}.get(f,[])
        for i,a in enumerate(b):
            if a=="@": continue
            for x in edge: add("edges",f,b[:i]+(x,)+b[i+1:],cells)
        if f in("DB","DDB"):
            for p in edge: add("edges",f,b[:3]+(p,),cells); add("edges",f,(1000,0)+(b[2],p)+b[4:]); add("edges",f,(100,250)+(b[2],p)+b[4:]); add("edges",f,(1000,100,6.5,p)+b[4:]); add("edges",f,(1000,100,1,p)+b[4:])
    for x in edge: add("edges","XNPV",(.1,"@","@"),[([-100,60],1),([x,39448],2)]); add("edges","XNPV",(.1,"@","@"),[([-100,60],1),([1,x],2)])
    for r in edge:
        for v in([-100,60,-10,90],[-100,250],[100,-60,-10],[5,6,7],[-5,-6]): add("edges","MIRR",("@",r,.1),[(v,1)]); add("edges","MIRR",("@",.1,r),[(v,1)]); add("edges","MIRR",("@",r,r),[(v,1)])
    for _ in range(120):  # a long flow whose only values of one sign are late or early
        n=C([2,40,675,1075,3000,7600,7800,9000,I(3,9000)]); q=[0.0]*n; s=C([1,1,-1])
        for i in {0,*(I(0,min(n-1,5)) for _ in "ab")}: q[i]=-s*money("cents")
        for i in {n-1,*(I(max(1,n-6),n) for _ in "ab")}: q[i]=s*money("cents")
        add("late","MIRR",("@",)+tuple(C([.1,.0075,1.0,2.0,.5,-.3,0.0]) for _ in "ab"),[(q,1)])
    # A rate that rounds on a half: life 1.
    for i in range(1,200): add("edges","DB",(10000,10000-10*i+5,1,1))
    return L
def write(p):
    with open(p,"w") as w:
        for i,(k,f,a,c) in enumerate(calls()):
            at=iter("AB"); t=[]
            for x in a:
                if x=="@": col=next(at); q=c["AB".index(col)][0]; t.append(f"{col}1:{col}{len(q)}")
                else: t.append(repr(x))
            g="|".join(f"{r}:{col}:{v!r}" for q,col in c for r,v in enumerate(q,1)) or "-"
            w.write(f"{f}-{i}\t{k}\t{f}({','.join(t)})\t{g}\n")
def fifteen(x):  # ROUND's: 15 digits, then half away
    return D(f"{x:.14e}")
class E(Exception): pass
def need(*c):
    if not all(c): raise E("#NUM!")
def oracle(f,a,c):
    fl=[x for x in a if x!="@"]; digits=80+2*max([0]+[-math.log10(abs(x)) for x in fl if x and abs(x)<1])
    getcontext().prec=int(min(digits,760)); getcontext().Emax=10**15; getcontext().Emin=-10**15
    d=[x if x=="@" else D(x) for x in a]
    if f=="SLN":
        if a[2]==0: raise E("#DIV/0!")
        return (d[0]-d[1])/d[2]
    if f=="SYD": need(a[2]>0,1<=a[3]<=a[2]); return (d[0]-d[1])*(d[2]-d[3]+1)*2/(d[2]*(d[2]+1))
    if f=="ISPMT":
        if a[2]==0: raise E("#DIV/0!")
        return d[3]*d[0]*(d[1]-d[2])/d[2]
    if f in("EFFECT","NOMINAL"):
        n=int(a[1]); need(a[0]>0,n>=1)
        getcontext().prec+=2*int(math.log10(n))
        return (1+d[0]/n)**n-1 if f=="EFFECT" else n*((1+d[0]).ln()/n).exp()-n
    if f=="DB":
        m=int(a[4]) if len(a)>4 else 12; p=int(a[3]); need(a[0]>=0,a[1]>=0,a[2]>=0,a[3]>=0,1<=m<=12,p>=1,p<=d[2]+1)
        if a[0]==0 or a[2]==0: raise E("#DIV/0!")
        q=(d[1]/d[0])**(1/d[2]) if a[1] else D(0)
        r=float(fifteen(float(1-q)).quantize(D("0.001"),ROUND_HALF_UP)); r=D(r)
        if p==1: return d[0]*r*m/12
        b=d[0]*(1-r*m/12)*((1-r)**(p-2) if p>2 else 1)*r
        return b*(12-m)/12 if p>d[2] else b
    if f=="DDB":
        k=d[4] if len(a)>4 else D(2); need(a[0]>0,a[1]>=0,a[2]>0,k>0,1<=a[3]<=a[2]); r=k/d[2]
        b=d[0] if a[3]==1 else (d[0]*(1-r)**(d[3]-1) if r<1 else D(0)); return max(D(0),min(b*r,b-d[1]))
    if f in MONEY:
        n,s,e=int(a[1]),int(a[3]),int(a[4]); need(a[0]>0,n>=1,a[2]>0,s>=1,s<=e,e<=n,a[5] in(0,1))
        getcontext().prec+=2*int(math.log10(n)); r,v=d[0],d[2]; g=1+r; over=1-(-n*g.ln()).exp(); t=int(a[5]); pay=v*r/over/(1+r*t); z=2 if t and s==1 else s; m=e-z+1
        P=v*(-(n-e)*g.ln()).exp()*(1-(-m*g.ln()).exp())/over/(1+r*t); J=pay*m-P
        if t and s==1: P+=pay
        return -(J if f=="CUMIPMT" else P)
    if f=="MIRR":
        v=[D(x) for x in c[0][0]]; n=len(v)
        if not(any(x>0 for x in v) and any(x<0 for x in v)) or -1 in a[1:]: raise E("#DIV/0!")
        q=sum(x*(1+d[2])**(n-1-i) for i,x in enumerate(v) if x>0)/-sum(x*(1+d[1])**-i for i,x in enumerate(v) if x<0)
        if n==2: return q-1
        need(q>=0); return (q.ln()/(n-1)).exp()-1 if q else D(-1)
    v,t=c[0][0],c[1][0]; need(a[0]>0); w=[]
    for x in t:
        k=math.floor(Fr(round(Fr(x)*86400000),86400000))  # to the millisecond, then its day
        if not 0<=k<=2958465: raise E("#VALUE!")
        w.append(k); need(k>=w[0])
    return sum(D(x)*(1+d[0])**(D(w[0]-k)/365) for x,k in zip(v,w))
def natural(f,a,c,w):  # the size a plain formula's rounding is measured against: the sum of the sizes of its terms
    d=[x if x=="@" else abs(D(x)) for x in a]
    if f=="SLN": return (d[0]+d[1])/d[2]
    if f=="SYD": return (d[0]+d[1])*(d[2]+d[3]+1)*2/(d[2]*(d[2]+1))
    if f=="ISPMT": return d[3]*d[0]*(d[1]+d[2])/d[2]
    if f=="DDB": return d[0]
    if f=="MIRR": return 1+abs(w)
    if f=="XNPV": return sum(abs(D(x))*(1+d[0])**(D(int(c[1][0][0])-int(k))/365) for x,k in zip(c[0][0],c[1][0]))
    return abs(w)
def score(j):
    (k,f,a,c),g=j
    try: w=oracle(f,a,c)
    except E as e: return k,f,"error","ok" if g==["v",str(e)] else f"wants {e}",None
    big=D(1.7976931348623157e308)*(1+D(2)**-54)
    if abs(w)>=big: return k,f,"past","ok" if g==["v","#NUM!"] else "wants #NUM!",None
    z=[abs(y) for y in a if y!="@"]+([abs(y) for y in c[0][0]] if c else [])  # a number near an end of the doubles
    if g==["v","#NUM!"] and any(y>1e250 or 0<y<1e-250 for y in z): return k,f,"step","ok",None
    if g[0]!="n": return k,f,"value",f"wants {w:.17e}",None
    x=float(g[1])
    if math.isinf(float(w)): return k,f,"past","ok",None
    if x==0 and math.copysign(1,x)<0: return k,f,"value","gives -0",None
    u=D(math.ulp(float(w))); e=abs(D(x)-w)/u; size=D(max([abs(y) for y in a if y!="@"]+[abs(y) for q,_ in c for y in q if _==1]))
    if f not in MONEY and abs(D(x)-w)>D("1e-12")*natural(f,a,c,w):
        if not any(y>1e150 or 0<y<1e-150 for y in z): return k,f,"value",f"wants {w:.17e}",None
        return k,f,"end","ok",None  # a step under the doubles: the module's limit
    return k,f,"value","ok",(float(e),w==0,float(abs(D(x)-w)/size) if size else 0.0)
if __name__=="__main__":
    if sys.argv[1]=="list": write(sys.argv[2]); sys.exit()
    L=calls(); G={q[1]:q[2:] for q in (l.rstrip("\n").split("\t") for l in open(sys.argv[3]) if l.startswith("HELD"))}
    J=[(c,G[f"{c[1]}-{i}"]) for i,c in enumerate(L)]
    with Pool() as p: S=p.map(score,J,50)
    bad=[(i,s) for i,s in enumerate(S) if s[3]!="ok"]; T={}
    for s in S: T.setdefault((s[1],s[0]),[]).append(s)
    print("function | kind | calls | errors as ruled | past the doubles | a step past them | a step under them, digits lost | values | nearest double | of them 0 | median | 99 percent | largest, last bits | largest over the largest argument")
    for (f,k),q in sorted(T.items()):
        v=[s[4] for s in q if s[4]]; e=sorted(x[0] for x in v); n=len(e)
        print(f"{f} | {k} | {len(q)} | {sum(s[2]=='error' and s[3]=='ok' for s in q)} | {sum(s[2]=='past' for s in q)} | {sum(s[2]=='step' for s in q)} | {sum(s[2]=='end' for s in q)} | {n} | {sum(x<=.5 for x in e)} | {sum(x[1] for x in v)} | {e[n//2] if n else 0:.2g} | {e[n*99//100] if n else 0:.3g} | {e[-1] if n else 0:.3g} | {max((x[2] for x in v),default=0):.2g}")
    off=[(i,s) for i,s in enumerate(S) if s[1] in MONEY and s[4] and s[4][0]>.5]
    tie=[q for q in off if q[1][4][0]-.5<2**-33]; off=[q for q in off if q not in tie]  # the difference as a double: 2^-33 here, 2^-35 the claim
    print("calls",len(S),"rules not held",len(bad),"; CUMIPMT and CUMPRINC not the nearest double:",len(off),"; given the other double of a middle a hair away:",len(tie),"of them with a rate of 1 to 5:",sum(L[i][0]=="rates 1 to 5" or L[i][2][0] in(1,2,3,4,5) for i,_ in tie))
    print("rules or values not held, by function:",*[f"{f} {sum(x[1]==f for _,x in bad)}" for f in sorted({x[1] for x in S})])
    for i,s in (bad+off)[:60]: print(f"{s[1]}-{i}",s[0],L[i][2],L[i][3],G[f"{s[1]}-{i}"],s[3],s[4])
    far=sorted(((s[4][0],i) for i,s in enumerate(S) if s[4] and s[1] not in("CUMIPMT","CUMPRINC") and (s[4][2]>1e-11 or s[4][0]>1e6)),reverse=True)
    print("values off by more than 1E-11 of the largest argument, or 1E6 last bits:",len(far))
    for e,i in [q for q in far if L[q[1]][0]!='ends'][:40]: print(f"{L[i][1]}-{i}",L[i][0],L[i][2],L[i][3] if len(str(L[i][3]))<200 else "...",G[f"{L[i][1]}-{i}"],e)
    sys.exit(bool(bad or off))
