"""MIRR with a rate below -1: `make` writes the calls, `score <answers>...` judges them against 120-digit arithmetic.
Way B is judged from the exact sizes of the steps the code of 9e78794 takes: #NUM! where one is under 2.3E-308 or past 1.7E308."""
import random,sys
from decimal import Decimal as D,getcontext
getcontext().prec=120; getcontext().Emax=10**9; getcontext().Emin=-10**9
def calls():
    r=random.Random(76); out=[]
    low=lambda:r.choice([-1.1,-1.5,-2.0,-2.1,-3.5,-1.0001,-10.0,-1.0-2.0**-r.randint(3,52),-2.0+2.0**-r.randint(2,50),-2.0-2.0**-r.randint(2,50),round(-1-r.random()*4,r.randint(1,4)),-10.0**r.randint(1,12)])
    up=lambda:r.choice([0.0,0.1,0.05,1.0,-0.5,round(r.random(),3)])
    def rates(): return r.choice([lambda:(low(),up()),lambda:(up(),low()),lambda:(low(),low())])()
    amt=lambda s:s*round(10**r.uniform(0,6),2)
    for _ in range(1500):
        n=r.randint(2,60); v=[r.choice([0.0,amt(1),amt(-1)]) for _ in range(n)]; v[0]=amt(-1); v[r.randrange(1,n)]=amt(1); out.append(("short",v,*rates()))
    for _ in range(500):
        n=r.choice([300,325,400,801,1500,4000,7800])+r.randint(0,1); v=[0.0]*n
        for _ in range(r.randint(1,6)): v[r.randrange(n)]=amt(r.choice([1,-1]))
        v[r.choice([0,r.randrange(n)])]=amt(-1); k=r.choice([2,n-1,r.randrange(n)]); v[k]=amt(1)
        if min(v)<0<max(v): out.append(("long",v,*rates()))
    for x in ([-100.0,0.0,110.0]+[0.0]*322,.1,-1.1),([-100.0]+[0.0]*323+[110.0],.1,-1.1),([110.0]+[0.0]*807+[-100.0],-3.5,.1): out.append(("long",*x))
    return out
def exact(v,fin,rei):
    n=len(v)-1; q,g=1+D(rei),1+D(fin); size=[]; S=lambda b,s:sum((D(x)*b**k for x,k in s),D(0))
    if q==0 or g==0: return "#DIV/0!",0,size
    inc=[(x,n-i) for i,x in enumerate(v) if x>0]; cost=[(x,i) for i,x in enumerate(v) if x<0]
    a=S(q,inc); c=S(1/g,cost); lost=min(abs(a)/S(abs(q),inc),abs(c)/abs(S(1/abs(g),cost)))
    # the steps of 9e78794 for a rate below -1
    if rei<-1:
        for i,x in enumerate(v):
            if x>0: size+=[q**-i,D(x)*q**-i]
        size.append(q**n); a0=a/q**n
    else: a0=a; 
    if fin<-1: size+=[g**-i for i,x in enumerate(v) if x<0]+[D(x)*g**-i for i,x in enumerate(v) if x<0]
    if a!=0 and c!=0: size+=[a0/c]
    if c==0: return "#DIV/0!",0,size
    t=a/-c
    if t<0 and n>1: return "#NUM!",lost,size
    return ((t if n==1 else (t.ln()/n).exp() if t>0 else D(0))-1),lost,size
if __name__=="__main__":
    C=calls()
    if sys.argv[1]=="make":
        for i,(k,v,f,g) in enumerate(C): print(i,k,f"MIRR(A1:A{len(v)},{f!r},{g!r})","|".join(f"{j+1}:1:{x!r}" for j,x in enumerate(v)),sep="\t")
    else:
        E=[exact(*c[1:]) for c in C]
        lo,hi=D("2.3e-308"),D("1.7e308")
        B=["#NUM!" if any(s!=0 and not lo<abs(s)<hi for s in e[2]) else None for e in E]
        got={}
        for p in sys.argv[2:]:
            got[p]={int(l.split("\t")[1]):l.rstrip("\n").split("\t")[2:] for l in open(p) if l.startswith("HELD")}
        rows=[(p,got[p]) for p in got]; rows.append(("B, from the first file",{i:(["v","#NUM!"] if B[i] else rows[0][1][i]) for i in range(len(C))}))
        for p,g in rows:
            for kind in("short","long"):
                t=dict(right=0,wrong=0,num_for_value=0,value_for_error=0,error_right=0); worst=0; ex=[]
                for i,c in enumerate(C):
                    if c[0]!=kind: continue
                    w=E[i][0]; a=g[i]
                    if isinstance(w,str): t["error_right" if a[0]=="v" else "value_for_error"]+=1; continue
                    if a[0]=="v": t["num_for_value"]+=1; ex.append(E[i][1]); continue
                    d=abs(D(float(a[1]))-w)/(1+abs(w)); worst=max(worst,d); t["right" if d<D("1e-9") else "wrong"]+=1
                print(p.split("/")[-1],kind,t,f"worst {float(worst):.2g}", f"of the errors for a value, {sum(x<D(2)**-20 for x in ex)} cancel past 2^-20" if ex else "")
        if len(got)==2:
            a,b=[got[p] for p in got]; m=[i for i in a if a[i]!=b[i] and a[i][0]==b[i][0]=="n" and abs(D(float(a[i][1]))-E[i][0])/(1+abs(E[i][0]))<D("1e-9")] if True else []
            print("numbers right in both that move",len(m),"largest move",max((abs(float(a[i][1])-float(b[i][1]))/(1+abs(float(b[i][1]))) for i in m),default=0))
