"""bound.py: the worst relative error of precise::paid, in units of 2^-106, worked from its operations.
From specs/0076 P1: a logarithm 135, the exponential 95, a pair's sum 3 of the sizes added (u^2 terms), a product 8.
A quotient: each residue off by a product's 8 and a sum's 6 of the numerator, and two sums of 2: 20 at the most."""
from math import exp,log
LOG,EXP,ADD,MUL,DIV=135,95,3,8,20
def add(*t): # (value, relative error)...: folded from the left
    v,e=t[0]
    for w,f in t[1:]:
        s=v+w; e=(abs(v)*e+abs(w)*f+ADD*(abs(v)+abs(w)))/abs(s) if s else 0; v=s
    return v,e
def shares(y): # A and B of y, each with its error; y carries the logarithm's and a product's
    if y==0: return (1,0),(0,0)
    if abs(y)<.34:
        ey=LOG+MUL; t=y/2; e=ey; tot=(t,e); i=3
        while abs(t)>abs(tot[0])*1e-33: t=t*y/-i; e+=ey+MUL+DIV; i+=1; tot=add(tot,(t,e))
        b=(tot[0],tot[1]+MUL+.1); return add((1,0),(-b[0],b[1])),b
    p=exp(-y) if y<700 else 0; gone=add((1,0),(-p,abs(y)*(LOG+MUL)+EXP)); a=(gone[0]/y,gone[1]+DIV+LOG)  # over n: the same error
    return a,add((1,0),(-a[0],a[1]))
worst={}
def see(k,e,at): 
    if e>worst.get(k,(0,))[0]: worst[k]=(e,at)
grid=[0]+[10**(i/12) for i in range(-1440,39)]+[.3399,.34,.3401,1000]
S={y:shares(y) for y in grid}
H=grid+[1200,1599.9]
for L in [y for y in grid if 0<y<=690]:
    r=exp(L)-1 if L>1e-9 else L; D=shares(-L)[1]; D=(-D[0],D[1]); see("(rate - L) / L",D[1],L)
    for m in {1,2,12,360,2**20}|{y/L for y in(.3,.339,.341,1,10,700)}:
        if m<1: continue
        y=m*L; a,b=S.get(y) or shares(y); see("A",a[1],y); see("B",b[1],y)
        for h in(0,1,12,360,1e6,.1/L,1/L,40/L,1599/L):
            if 0<h<1: continue
            x=h*L
            if x>1600: x=1600
            ah,_=shares(min(x,1000)); gone=(ah[0]*x,ah[1]+LOG+2*MUL) if x else (0,0)
            whole=(1,(shares(min((m+h)*L,1000)))[0][1]+3*MUL+DIV)  # n A(n), the turn, the money, the quotient
            I=add((D[0],D[1]+MUL),b,(a[0]*gone[0],a[1]+gone[1]+MUL)); see("interest",I[1]+whole[1],(L,m,h))
            P=(1,a[1]+x*(LOG+MUL)+EXP+MUL); see("principal",P[1]+whole[1],(L,m,h))
            F=add((a[0]*m*(exp(-x) if x<700 else 0),P[1]),add(D,(1,0))); see("principal with the first payment",F[1]+whole[1],(L,m,h))
print("the worst relative error, units of 2^-106 | as a power of 2 | where (L, m, h)")
for k,(e,at) in worst.items(): print(f"{k} | {e:.4g} | 2^{log(e,2)-106:.2f} | {at}")
top=max(worst[k][0] for k in worst); print("all below 2^-88:",top<2**18)
