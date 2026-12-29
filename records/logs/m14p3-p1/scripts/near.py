import struct,math
from decimal import Decimal as D,getcontext
from collections import defaultdict
getcontext().prec=80; f=lambda h:struct.unpack(">d",bytes.fromhex(h))[0]; w=D(2)**-106
A=defaultdict(lambda:[0]+[0.0,0]*3)
for l in open("near.txt"):
    q=l.split(); e=int(q[1]); t=D(f(q[2])).ln(); r=A[(("above 1","below 1")[q[0]=="true"],"2^-53 to 2^-41" if e<-40 else "2^-40 to 2^-21" if e<-20 else "2^-20 to 2^-2")]; r[0]+=1
    for i in range(3):
        a,b=f(q[3+2*i]),f(q[4+2*i]); r[1+2*i]=max(r[1+2*i],float(abs((D(a)+D(b)-t)/t)/w)); r[2+2*i]+=a!=float(t)
print("numbers | read | old: largest relative error in 2^-106, not the nearest double | new range, m and e^y | the crate's now")
for k,r in A.items(): print(*k,"|",r[0],"|"," | ".join(f"{r[1+2*i]:.3g}, {r[2+2*i]}" for i in range(3)))
