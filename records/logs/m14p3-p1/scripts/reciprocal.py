# Every double x (as a whole number of 53 bits) whose 1/x lies within 28 2^-k of the middle of two doubles (k 102 to 107): x y = 2^k +- c, y odd of 54 bits, or fewer for a subnormal result.
import sys
from decimal import Decimal as D,getcontext
getcontext().prec=60
X={}
for l in open(sys.argv[1]):
    N,f=l.split(":"); N=int(N); f=list(map(int,f.split())); m=1
    for p in f: m*=p
    assert m==N; k=min(range(102,108),key=lambda k:abs(N-2**k)); S={1}
    for p in f: S|={a*p for a in S}
    for x in S:
        y=N//x
        if 2**52<=x<2**53 and y&1 and 2**49<=y<2**54: X.setdefault(x,[]).append((N-2**k,k,y.bit_length()))
for x,v in sorted(X.items()): print(x,*(f"{c}/2^{k}/{b}" for c,k,b in v))
