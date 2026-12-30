# Fictional flows and loans for IRR and RATE: does a run settle before and not after, or the other way?
import random
R=random.Random(76); n=0
def line(fn,fo,c):
    global n; n+=1; print("\t".join((f"s{n}",fn,fo,"|".join(c) or "-","n","0")))
G=["","0.05","0.3","-0.5","-0.9","-0.99","2","10","0.01"]
for _ in range(6000):
    k=R.choice([2,3,4,5,6,12,24,60]); m=R.randrange(5)
    v=[-R.randrange(1,100000)/R.choice([1,100])]+[R.randrange(0,20000)/R.choice([1,100]) for _ in range(k-1)]
    if m==1: v=[R.randrange(-5000,5001)/R.choice([1,100]) for _ in range(k)]
    if m==2: v=[-1000.0]+[R.randrange(1,2000)/k for _ in range(k-1)]
    if m==3 and k>2: v[-1]=-R.randrange(1,20000)
    g=R.choice(G); line("IRR",f"IRR(AA1:AA{k}{','+g if g else ''})",[f"{i+1}:27:{x!r}" for i,x in enumerate(v)])
for _ in range(6000):
    p=R.choice([12,24,36,48,120,240,360,2.5,3,5]); g=R.choice(G); a=[p,-R.randrange(1,500000)/100,R.randrange(1,3000000)/100,R.choice([0,0,0,-1000,5000,-250.5]),R.choice([0,0,1])]
    line("RATE","RATE("+",".join(map(repr,a+([float(g)] if g else [])))+")",[])
