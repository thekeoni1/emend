"""Per function of the 28: the string literals in emend-calc's eval test
files that call it (first of the 28 it calls, as the extraction counts) and
that the extraction did not take, with where each stands: the same text
as a carried case of the same file (duplicate), in a format! call, in a for
loop's array, or elsewhere (another helper or form of assertion). argv: eval dir, carried.tsv"""
import re,sys,os,collections
ROOT,CARRIED=sys.argv[1:3]
F28=["NOT","TRUE","FALSE","ABS","MOD","ROUND","AVERAGE","MIN","MAX","COUNTA","LARGE","RANK",
 "SUMPRODUCT","COUNTIF","COUNTIFS","AVERAGEIF","ROWS","OFFSET","EDATE","EOMONTH","NETWORKDAYS",
 "DATEVALUE","LEFT","LEN","UPPER","TRIM","PMT","SLOPE"]
FILES=["tests.rs","functions/tests.rs","aggregate/tests.rs","criteria/tests.rs","dates/tests.rs",
 "text/tests.rs","numeric/tests.rs","lookup/tests.rs"]
lit=re.compile(r'"((?:[^"\\]|\\.)*)"')
def unrust(s):
    out=[];i=0
    while i<len(s):
        c=s[i]
        if c=='\\':
            n=s[i+1]
            if n=='u':
                j=s.index('}',i); out.append(chr(int(s[i+3:j],16))); i=j+1; continue
            out.append({'n':'\n','t':'\t','r':'\r','"':'"','\\':'\\','0':'\0',"'":"'"}[n]); i+=2; continue
        out.append(c); i+=1
    return ''.join(out)
taken=collections.Counter()
for l in open(CARRIED,encoding='ascii').read().split('\n')[1:]:
    if not l: continue
    f=l.split('\t')
    t=re.sub(r'\\u([0-9A-F]{4})',lambda m:chr(int(m.group(1),16)),f[4]).replace('\\\\','\\')
    t=t.encode('utf-16','surrogatepass').decode('utf-16')[1:]
    taken[(f[2],t)]+=1
out=collections.defaultdict(collections.Counter)
ever=set(taken)
for rel in FILES:
    src=open(os.path.join(ROOT,rel)).read()
    # spans of for-loop arrays: "for ... in [" to its matching "]"
    loops=[]
    for m in re.finditer(r'\bfor\b[^{;]*?\bin\s*\[',src):
        i=m.end(); d=1; j=i
        while d:
            c=src[j]
            if c=='[': d+=1
            elif c==']': d-=1
            elif c=='"':
                j+=1
                while src[j]!='"':
                    if src[j]=='\\': j+=1
                    j+=1
            j+=1
        loops.append((i,j))
    for m in lit.finditer(src):
        s=unrust(m.group(1))
        names=[f for f in F28 if re.search(r'(?<![A-Z_.])'+f+r'\(',s.upper())]
        if not names: continue
        fn=names[0]
        key=(rel,s)
        if taken[key]>0:
            taken[key]-=1; continue
        if key in ever:
            out[fn]['duplicate']+=1; continue
        # a count() criterion is taken under its COUNTIF form
        before=src[max(0,m.start()-12):m.start()]
        if re.search(r'format!\(\s*$',before): where='format'
        elif any(a<=m.start()<b for a,b in loops): where='loop'
        else: where='other'
        out[fn][where]+=1
for fn in F28:
    c=out[fn]
    print("%s duplicate %d format %d loop %d other %d" % (fn,c['duplicate'],c['format'],c['loop'],c['other']))
print("total duplicate %d format %d loop %d other %d" % tuple(sum(out[f][w] for f in F28) for w in ('duplicate','format','loop','other')))
