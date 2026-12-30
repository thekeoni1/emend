from decimal import Decimal as D,getcontext,MAX_EMAX,MIN_EMIN
import random,sys
c=getcontext(); c.prec=1200; c.Emax=MAX_EMAX; c.Emin=MIN_EMIN
def ex(fn,a):
    r=D(a[0])
    if fn=='PMT': n,v,f=a[1:4]; k=None
    else: k,n,v=a[1:4]; f=a[4] if len(a)>4 else 0
    n,v,f=int(n),D(v),D(f); g=(1+r)**n; p=-(v*g+f)*r/(g-1)
    if fn=='PMT': return p
    G=(1+r)**(int(k)-1); i=-r*(v*G+p*(G-1)/r); return i if fn=='IPMT' else p-i
L=[('PMT',(-0.99,160,1000.0,500.0)),('PMT',(-0.5,1030,1000.0,500.0))]
for r,k,n,v in((.1,360,400,1000.),(1.,50,60,1000.),(.02,1800,2000,1e5),(.01,3600,3600,1e5)): L+=[('PPMT',(r,k,n,v)),('IPMT',(r,k,n,v))]
R=random.Random(77)
for i in range(6000):
    n=R.choice([12,60,120,240,360,480,600,1200]); r=R.choice([R.randrange(1,300)/12000,R.randrange(1,300)/1000]); k=R.randrange(1,n+1); v=float(R.randrange(100,10**6)); f=R.choice([0.0,0.0,-float(R.randrange(0,10**6))])
    for fn in('IPMT','PPMT'): L.append((fn,(r,k,n,v,f)))
if __name__=='__main__':
    with open('q.tsv','w') as w,open('x.tsv','w') as x:
        for i,(fn,a) in enumerate(L): 
            w.write(f"q{i}\t{fn}\t{fn}({','.join(map(repr,a))})\t-\tn\t0\n"); x.write(f"{float(ex(fn,a))!r}\t{float((1+D(a[0]))**int(a[1]))!r}\n")
