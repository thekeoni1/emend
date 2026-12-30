"""thirteen.py list <calls.tsv> | thirteen.py score <calls.tsv> <answers>
Calls of nine of the 13 functions of specs/0076 P3, the seven of databases over random tables and FIXED and DOLLAR
over random numbers and both ends of the doubles, each answer against a second implementation of the rules of the
note and ruling N, written here apart from the crate: exact fractions and decimals. Every value is compared.
Exits 1 where one does not hold. The other four are held by the tests' table of forms."""
import math,random,sys
from decimal import Decimal as D,getcontext,ROUND_HALF_UP
from fractions import Fraction as F
getcontext().prec=1200; getcontext().Emax=10**8; getcontext().Emin=-10**8
SEVEN="DCOUNTA DGET DPRODUCT DVAR DVARP DSTDEV DSTDEVP".split(); LEAST=F(2.3e-308); TOP=D(1.7976931348623157e308)*(1+D(2)**-54)
def lit(v): return "TRUE" if v is True else v if isinstance(v,str) else repr(v)   # texts are given with quotes, errors bare
def tables():
    R=random.Random(20763); C=R.choice; I=R.randrange; out=[]
    def num(kind): return {"whole":lambda:float(I(-20,21)),"cents":lambda:I(-10**7,10**7)/100,"random":lambda:R.uniform(-1e6,1e6),"ends":lambda:C([-1,1])*10**R.uniform(*C([(90,300),(-300,-90)])),"near":lambda:1e9+I(0,50)/7}[kind]()
    for i in range(6000):
        kind=C(["whole","cents","random","ends","near"]); rows=I(0,9); T=[]
        for _ in range(rows):
            mix=C([num(kind)]*5+['"x"','"7"','""',True,None,"#N/A","#DIV/0!"]) if i%2 else num(kind)
            T.append((C(["Apple","apricot","Pear","Plum"]),float(I(1,6)),mix))
        cells={(1,1):'"Tree"',(1,2):'"Age"',(1,3):'"Mix"'}
        for r,(a,b,m) in enumerate(T,2):
            cells[r,1]=f'"{a}"'; cells[r,2]=b
            if m is not None: cells[r,3]=m
        area=1+rows+C([0,0,2]); used=max(r for r,_ in cells)
        if I(4)==0: far=I(1,14); cells[far,20]=1.0
        nc=C([1,1,2,2]); nr=C([1,1,1,2]); heads=[C(["Tree","AGE"]) for _ in range(nc)]; crit=[]
        for c,h in enumerate(heads): cells[1,6+c]=f'"{h}"'
        for r in range(nr):
            row=[]
            for c,h in enumerate(heads):
                x=C([None,"Ap","=Apple","<>Pear","P","=Quince","plum"]) if h=="Tree" else C([None,3.0,float(I(1,6)),">2","<4",">=5","<>1","<=1"]); row.append((h,x))
                if x is not None: cells[2+r,6+c]=f'"{x}"' if isinstance(x,str) else x
            crit.append(row)
        used=max(r for r,_ in cells); field=C(['"Mix"','"mix"',"3","3.7","AB1",'"Tree"',"",'"None"',"4","0"]) if i%3==0 else '"Mix"'
        out.append((kind,T,min(area,used)-1,area,crit,nc,nr,field,cells))
    return out
def passes(rec,crit):
    def one(h,x):
        if x is None: return True
        a,b,_=rec if rec else (None,None,None); v=a if h=="Tree" else b
        if v is None: raise LookupError
        if h=="Tree":
            v=v.lower(); y=x.lower()
            return v==y[1:] if y[0]=="=" else v!=y[2:] if y[:2]=="<>" else v.startswith(y)
        if not isinstance(x,str): return v==x
        op=x.rstrip("0123456789"); n=float(x[len(op):]); return {">":v>n,"<":v<n,">=":v>=n,"<=":v<=n,"<>":v!=n}[op]
    return any(all(one(h,x) for h,x in row) for row in crit)
def database(f,t):
    kind,T,last,area,crit,nc,nr,field,_=t
    col={'"mix"':2,"3":2,"3.7":2,'"tree"':0,"":None,"ab1":None}.get(field.lower(),"bad")
    if col=="bad" or (col is None and f!="DCOUNTA"): return "#VALUE!"
    empty=any(all(x is None for _,x in row) for row in crit); P=[]
    for i in range(last):
        rec=T[i] if i<len(T) else None
        if rec is None:   # an empty record: only a row with no condition, or one of <> alone, takes it
            ok=empty or any(all(x is None or (isinstance(x,str) and x[:2]=="<>") for _,x in row) for row in crit)
        else: ok=passes(rec,crit)
        if ok: P.append(None if rec is None else f'"{rec[0]}"' if col==0 else rec[2])
    if f=="DCOUNTA": return len(P) if col is None else sum(v is not None for v in P)
    if f=="DGET": return "#VALUE!" if not P or (len(P)==1 and P[0] is None) else "#NUM!" if len(P)>1 else P[0]
    e=[v for v in P if isinstance(v,str) and v[0]=="#"]
    if e: return e[0]
    N=[F(v) for v in P if isinstance(v,float)]; n=len(N)
    if f=="DPRODUCT":
        w=math.prod(N) if n else F(0); y=1.0; ends=False
        for v in P:
            if isinstance(v,float): y*=v; ends|=y in(math.inf,-math.inf) or (y==0 and v!=0 and 0.0 not in P) or 0<abs(y)<2.3e-308
        return ("step","#NUM!" if not math.isfinite(y) else y+0.0) if ends else w   # a product on the way leaves the doubles, as PRODUCT's
    k=n if f[-1]=="P" else n-1
    if k<1: return "#DIV/0!"
    m=F(sum(N),n); v=F(sum((x-m)**2 for x in N))/k; return v if f[:4]=="DVAR" else ("root",v)
def numbers():
    R=random.Random(20764); C=R.choice; I=R.randrange; out=[]
    for i in range(12000):
        k=C(["cents","half","random","whole","ends","large"]); s=C([1,1,-1])
        x=s*{"cents":lambda:I(0,10**9)/100,"half":lambda:(2*I(0,10**6)+1)*5/10**I(1,8),"random":lambda:10**R.uniform(-8,16),"whole":lambda:float(I(0,10**I(1,16))),"ends":lambda:C([5e-324*I(1,1000),10**R.uniform(-307,-100),10**R.uniform(100,308.2),1.7976931348623157e308,0.0]),"large":lambda:10**R.uniform(14,30)}[k]()
        d=C([None,"",0,1,2,3,4,8,-1,-2,-3,-6,-20,15,20,127,128,1.9,-1.9,-308,-309,300,-1e10]); out.append((k,C(["FIXED","FIXED","DOLLAR"]),x,d,C([None,"TRUE","FALSE","0","2"])))
    return out
def written(f,x,d,no):
    d=2 if d is None else 0 if d=="" else math.trunc(d)
    if d>127: return "#VALUE!"
    v=D(f"{x:.14e}"); q=max(d,-400); v=v.quantize(D(1).scaleb(-q),ROUND_HALF_UP)
    if abs(v)>=TOP and (x==0 or D(f"{x:.14e}").adjusted()+1+q<=15): return "#NUM!"   # past 15 figures nothing is rounded
    if v==0: v=D(0)
    commas=f=="DOLLAR" or no in(None,"FALSE","0"); t=format(abs(v),f"{',' if commas else ''}.{max(d,0)}f")
    return '"'+(t if v>=0 else "-"+t)+'"' if f=="FIXED" else '"$'+t+'"' if v>=0 else '"($'+t+')"'
def calls():
    for i,t in enumerate(tables()):
        kind,T,last,area,crit,nc,nr,field,cells=t; g="|".join(f"{r}:{c}:{lit(v)}" for (r,c),v in cells.items())
        for f in SEVEN: yield f,kind,f"{f}(A1:C{area},{field},F1:{'FG'[nc-1]}{1+nr})",g,lambda f=f,t=t:database(f,t)
    for k,f,x,d,no in numbers():
        a=[repr(x)]+([] if d is None else [str(d)]); no=no if f=="FIXED" and d is not None else None
        if no: a.append(no)
        yield f,k,f"{f}({','.join(a)})","-",lambda f=f,x=x,d=d,no=no:written(f,x,d,no)
def holds(want,got):
    if isinstance(want,str): return got==["v",want],None
    if isinstance(want,tuple) and want[0]=="step": return (got==["v",want[1]] if isinstance(want[1],str) else got[0]=="n" and float(got[1])==want[1] and math.copysign(1,float(got[1]))==math.copysign(1,want[1])),None
    if want is True: return got==["v","TRUE"],None
    root=isinstance(want,tuple); w=want[1] if root else F(want); w=D(w.numerator)/D(w.denominator); w=w.sqrt() if root else w
    if abs(w)>=TOP or (root and w*w>=TOP): return got==["v","#NUM!"],None   # the variance past the doubles, as STDEV's
    if got[0]!="n": return False,None
    x=float(got[1])
    if 0<w*w<D(2.3e-308) and root: return abs(D(x)**2-w*w)<=D(1e-323) and x>=0,None   # the variance under the normal doubles
    if 0<abs(w)<D(2.3e-308): return abs(D(x)-w)<=D(1e-323),None
    e=abs(D(x)-w); return e<=D("1e-14")*abs(w)+D(5e-324) and not(x==0 and math.copysign(1,x)<0),float(e/abs(w)) if w else 0.0
if __name__=="__main__":
    L=list(calls())
    if sys.argv[1]=="list":
        with open(sys.argv[2],"w") as w:
            for i,(f,k,t,g,_) in enumerate(L): w.write(f"{f}-{i}\t{k}\t{t}\t{g}\n")
        sys.exit()
    G={q[1]:q[2:] for q in (l.rstrip("\n").split("\t") for l in open(sys.argv[3]) if l.startswith("HELD"))}
    S={}; bad=[]; most={}
    for i,(f,k,t,g,o) in enumerate(L):
        want=o(); got=G[f"{f}-{i}"]; ok,e=holds(want,got); s=S.setdefault(f,[0]*6); s[0]+=1; s[5]+=isinstance(want,tuple) and (want[0]=="step" or want[1]>=F(TOP) or 0<want[1]<LEAST)
        s[1 if not isinstance(want,str) else 2 if want[0]=='"' else 3]+=1; s[4]+=not ok
        if ok and e: most[f]=max(most.get(f,0),e)
        if not ok: bad.append((f,i,t,g,got,want if isinstance(want,(str,bool)) else str(want)[:60]))
    print("function | calls | a number or a logical | a text | an error | not held | a step past the doubles | largest relative step")
    for f,s in S.items(): print(f,"|"," | ".join(map(str,s)),"|",f"{most.get(f,0):.1e}")
    print("calls",len(L),"not held",len(bad),"; by function:",*[f"{f} {S[f][4]}" for f in S])
    for b in bad[:25]: print(*b)
    sys.exit(bool(bad))
