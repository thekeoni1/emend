"""count.py: the 793 calls the first score did not hold, by function and cause. Reads thirteen-0.py (the first scorer),
thirteen.py (the scorer as run) and first.out, the answers of 113c8c7 without its fix of a 0 with a sign."""
import sys,importlib.util as u
from collections import Counter
def load(n,p):
    s=u.spec_from_file_location(n,p); m=u.module_from_spec(s); s.loader.exec_module(m); return m
a,b=load("a",sys.argv[1]),load("b",sys.argv[2])
G={q[1]:q[2:] for q in (l.rstrip("\n").split("\t") for l in open(sys.argv[3]) if l.startswith("HELD"))}
C=Counter()
for i,((f,k,t,g,o),(_,_,t2,_,o2)) in enumerate(zip(a.calls(),b.calls())):
    got=G[f"{f}-{i}"]
    if a.holds(o(),got)[0]: continue
    c="a field meant empty that was not" if t!=t2 else "a figure past the largest double" if f in("FIXED","DOLLAR") else "a 0 with a sign (the code's)" if got==["n","-0.0"] else "a step past or under the doubles" if b.holds(o2(),got)[0] else "OTHER"
    C[f,c]+=1
for k,v in sorted(C.items()): print(*k,v,sep=" | ")
print("all",sum(C.values()))
