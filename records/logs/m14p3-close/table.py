"""Usage: python3 table.py <calls.txt> <dir> <commit>...: what each commit wrote for each call, or the class it was refused with."""
import re, sys, zipfile
F = [f for f in open(sys.argv[1]).read().split('\n') if f]; T = []
for v in sys.argv[3:]:
    x = zipfile.ZipFile(f'{sys.argv[2]}/{v}.xlsx').read('xl/worksheets/sheet1.xml').decode()
    w = dict(re.findall(r'<c r="B(\d+)"[^>]*>.*?<v>(.*?)</v>', x)); assert len(w) == len(F)
    k = {}
    for l in open(f'{sys.argv[2]}/{v}.txt'):
        if l.startswith('kept '):
            m = re.search(r'row: (?:Row\()?(\d+)', l); c = re.search(r'Refused\((\w+)\)', l); k[int(m[1])] = c[1]
    T.append((w, k))
print('| Call | ' + ' | '.join(sys.argv[3:]) + ' |\n|---|' + '---|' * len(T))
for i, f in enumerate(F, 2):
    c = []
    for w, k in T:
        v = w[str(i)]; assert (v == '999') == (i in k), (f, v, k); c.append(f'refused, {k[i]}' if i in k else v)
    print(f'| `{f}` | ' + ' | '.join(c) + ' |')
