from decimal import Decimal as D,getcontext,MAX_EMAX,MIN_EMIN
import random
c=getcontext(); c.prec=1200; c.Emax=MAX_EMAX; c.Emin=MIN_EMIN
def ex(fn,a):
    if fn=='IPMT':
        r,k,n,v,f=map(D,a); g=(1+r)**int(n); p=-(v*g+f)*r/(g-1); G=(1+r)**(int(k)-1); return -r*(v*G+p*(G-1)/r)
    r,n,p,v=map(D,a); g=(1+r)**int(n)
    return -(v*g+p*(g-1)/r) if fn=='FV' else -(v/g+p*(1-1/g)/r)
L=[('FV',(.5,1800,-50.,100.)),('PV',(-.5,1100,-50.,-100.)),('FV',(1.,60,-1000.,1000.)),('FV',(.1,360,-100.,1000.)),('IPMT',(.5,1750,1845,0.,-1e20))]
R=random.Random(5)
for i in range(6000):   # a loan paid by its own PMT, rounded to the cent: what is still owed after k of n
    n=R.choice([60,120,240,360,480]); r=R.choice([R.randrange(1,300)/12000,R.randrange(1,300)/1000]); k=R.randrange(1,n+1); v=float(R.randrange(100,10**6))
    p=float(round(-D(v)*D(r)/(1-(1+D(r))**-n),2)); L.append(('FV',(r,k,p,v)))
with open('q.tsv','w') as w,open('x.tsv','w') as x:
    for i,(fn,a) in enumerate(L): w.write(f"q{i}\t{fn}\t{fn}({','.join(map(repr,a))})\t-\tn\t0\n"); x.write(f"{float(ex(fn,a))!r}\t{float((1+D(a[0]))**int(a[1]))!r}\n")
