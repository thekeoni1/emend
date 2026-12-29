import struct
from decimal import Decimal as D,getcontext
from collections import defaultdict
getcontext().prec=80; f=lambda h:D(struct.unpack(">d",bytes.fromhex(h))[0]); w=D(2)**-106
A=defaultdict(lambda:[D(0)]*4)
for l in open("list.txt"):
    n,e,x,a,b,c,d=l.split(); e=int(e); x=f(x)
    t={"asinh":lambda:(x+(x*x+1).sqrt()).ln(),"acosh":lambda:(x+(x*x-1).sqrt()).ln(),"atanh":lambda:((1+x)/(1-x)).ln(),"log":lambda:x.ln()}[n]()
    o,m=abs(f(a)+f(b)-t)/w,abs(f(c)+f(d)-t)/w
    k=(n,"smallest result" if e<-20 else "result to 1" if e<0 else "from 1"); q=A[k]; A[k]=[max(q[0],o),max(q[1],m),max(q[2],o/t),max(q[3],m/t)]
print("largest seen, in 2^-106: old error, new error, old relative, new relative")
for k,v in A.items(): print(*k,*(f"{x:.3g}" for x in v))
