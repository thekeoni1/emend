import sys
from decimal import Decimal as D
H=[l.rstrip("\n").split("\t") for l in open("held.tsv")]
def rd(p): return {q[1]:q[2:] for q in (l.rstrip("\n").split("\t") for l in open(p) if l.startswith("HELD"))}
A={t:rd(f"held-{t}.out") for t in sys.argv[1:]}
g=lambda x:format(D(x),".14e")
from collections import OrderedDict
T=OrderedDict(); moved=[]; lost=[]; gained=[]
for i,fn,fo,c,k,v in H:
    row=T.setdefault(fn,{"cases":0,"num":0,**{t:[0,0,0.0,"",0] for t in A}}); row["cases"]+=1; row["num"]+=k=="n"
    st=[]
    for t,m in A.items():
        kk,vv=m[i]; s=row[t]
        if k!="n": s[4]+=(kk=="v" and vv==v); st.append(None); continue
        if kk!="n": st.append(kk); continue
        x,y=float(vv),float(v)
        eq=x==y; s[0]+=eq; s[1]+=g(x)==g(y)
        rel=0 if eq else abs(x-y)/abs(y) if y else 9
        if rel>s[2]: s[2]=rel; s[3]=i
        st.append((eq,x))
    if k=="n" and len(st)>1 and st[0]!=st[1]:
        moved.append((i,fo,v,st)); 
        if st[0][0] and not st[1][0]: lost.append(i)
        if st[1][0] and not st[0][0]: gained.append(i)
for fn,r in T.items(): print(fn,"cases",r["cases"],"numbers",r["num"],*[f"| {t}: double {s[0]}, 15 digits {s[1]}, largest {s[2]:.2g} {s[3]}, errors {s[4]}" for t,s in ((t,r[t]) for t in A)])
print("all",len(H),"numbers",sum(r["num"] for r in T.values()),*[f"{t}: double {sum(r[t][0] for r in T.values())} 15 digits {sum(r[t][1] for r in T.values())}" for t in A])
print("moved",len(moved)); [print("  ",*m) for m in moved]; print("lost",lost); print("gained",gained)
ids=[i for i,*_ in H]
print("refusals or kinds changed:",[i for i in ids if len({a[i][0] for a in A.values()})>1])
print("differ in kind from Excel:",[(i,A[sys.argv[1]][i]) for i,fn,fo,c,k,v in H if (k=="n")!=(A[sys.argv[1]][i][0]=="n") or (k!="n" and A[sys.argv[1]][i][1]!=v)])
