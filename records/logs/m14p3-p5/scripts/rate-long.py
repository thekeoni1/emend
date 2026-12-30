"""RATE over long terms with a future value: the growth s small beside the others. A true rate, the present made from it."""
import random
from decimal import Decimal as D, getcontext
getcontext().prec=60; R=random.Random(5076)
for i in range(6000):
    r=D(R.choice([1,2,5,8,10,15,20,50,100]))/100*(1+D(R.randrange(0,1000))/1000); n=R.choice([30,60,120,240,360,400,600])
    f=D(R.randrange(100,10**6))*D(10)**R.choice([0,3,6,9,12]); t=R.choice([0,1]); m=i%3
    s=(1+r)**-n; p=D(0) if m==0 else D(R.randrange(1,10**5))*(-1 if m==1 else 1)*(D("1e-6") if R.random()<.5 else 1)
    v=-(p*(1+r*t)*(1-s)/r+f*s); g=float(r)*R.choice([1,.8,1.2,.5])
    print("\t".join((f"L{i}","RATE",f"RATE({n},{float(p)!r},{float(v)!r},{float(f)!r},{t},{g!r})","-","n","0")))
