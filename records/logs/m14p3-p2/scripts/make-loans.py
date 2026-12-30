"""make-loans.py: loans.txt, the doubles nearest what 600 loans pay, for precise/tests.rs. Values of 80 digits and more by eleven.py's oracle."""
import math,random,struct,sys
import eleven as e
from fractions import Fraction as Fr
h=lambda x:struct.pack(">d",float(x)).hex(); R=random.Random(7602); C=R.choice; U=R.uniform; n=near=0
print("# rate, periods, present, first, last, 1 for a payment at the start; then the interest and the principal, each the nearest double of the exact value.\n# Made by make-loans.py (specs/0076 P2) in Python 3.14's decimals; fictional loans. Numbers are the bits of doubles.")
while n<600:
    k=n%6; N=C([1,2,3,12,60,360,360,480,1200,R.randrange(1,5000)]); s=C([1,1,R.randrange(1,N+1)]); t=n//6%2; v=C([125000.0,R.randrange(1,10**8)/100])
    r=[lambda:R.randrange(1,101)/1200,lambda:R.randrange(1,3001)/10000,lambda:10**U(-12,1),lambda:float(R.randrange(1,6)),lambda:C([10**U(-307,-13),5e-324*R.randrange(1,99)]),lambda:10**U(1,270)][k]()
    if n%11==0: v=C([10**U(-307,-280),5e-324*R.randrange(1,99),1.7976931348623157e308])
    if n%13==0: N=C([10**6,2**40,10**12]); s=C([1,N-5,N//2])
    q=(r,N,v,s,C([s,N,R.randrange(s,N+1),min(N,s+11)]),t)
    a=[-e.oracle(f,q,()) for f in e.MONEY]
    if max(a)>1.79e308: continue
    # One nearer the middle of two doubles than the routine claims: whole rates, whose interest is a hair under a product.
    if any(abs(abs(x-e.D(float(x)))/e.D(math.ulp(float(x)))-e.D("0.5"))<e.D(2)**-35 for x in a if x): near+=1; continue
    n+=1; print(*map(h,q),*map(h,a))
print("left out, near a middle:",near,file=sys.stderr)
