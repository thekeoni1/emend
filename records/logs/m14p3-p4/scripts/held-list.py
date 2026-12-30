# The held Excel answers of the moved functions, one a line: id, formula, cells, kind, value.
import re,sys
R=sys.argv[1]
P=re.compile(r'(\^)|(?<![A-Z.0-9])(EXP|LN|LOG10|LOG|POWER|PV|FV|PMT|NPER|NPV|IRR|RATE|IPMT|PPMT)\(')
def rows(f):
    L=[l.rstrip('\r\n').split('\t') for l in open(R+'/records/logs/'+f,encoding='utf-8-sig')]
    return [dict(zip(L[0],r)) for r in L[1:]]
def col(s):
    n=0
    for c in s: n=n*26+ord(c)-64
    return n
cases={}
for f in ('0068','0070'):
    for l in open(f'{R}/tools/calc-survey/cases/{f}.txt',encoding='utf-8'):
        if l[0]!='#':
            i,fn,fo,inp,tag=l.rstrip('\n').split('\t'); cases[(f,i)]=(fn,fo,inp)
out={}
def add(key,fn,fo,cells,kind,val):
    if key in out: assert out[key][3:]==(kind,val),(key,out[key],kind,val)   # asked again: same answer
    out[key]=(fn,fo,cells,kind,val)
for r in rows('m11p6-round2/results-excel11.txt'):
    m=P.search(r['formula'])
    if m:
        fn=m.group(1) or m.group(2); c=[]
        if r['case']=='R84p001': c=['1:2:0.0045','2:2:36','3:2:'+('25000' if r['phase']=='pre' else '25001')]
        if 'A5' in r['formula']: c.append('5:1:"x"')
        if 'B5' in r['formula']: c.append('5:2:#DIV/0!')
        add('m11/'+r['case']+'/'+r['phase'],fn,r['formula'][1:],c,r['kind'],r['value'])
for n in (1,2,3):
    for r in rows(f'm12p4-excel/round{n}-results-cases12.txt'):
        m=P.search(r['formula'])
        f=r['file'][6:10]
        if not m: continue
        fn,fo,inp=cases[(f,r['case'])]
        if m.group(1) and fn!='POWER': fn='^'
        inp,_,block=inp.partition('^')
        fx=fo; c=[]
        def cell(k,v): 
            if v!='': c.append(k+':'+v)
        if inp!='-':
            for i,v in enumerate(inp.split('|')): cell(f'1:{i+3}',v)
        fx=re.sub(r'\$(\d)',lambda m:'CDEFGHIJK'[int(m.group(1))-1]+'1',fx)
        if block:
            fx=re.sub(r'#1:1\.(\d+)',r'AA1:AA\1',fx)
            for i,v in enumerate(block.split(';')): cell(f'{i+1}:27',v)
        add(f'{f}/{r["case"]}',fn,fx,c,r['kind'],r['value'])
for k,(fn,fo,c,kind,val) in out.items(): print('\t'.join((k,fn,fo,'|'.join(c) or '-',kind,val)))
