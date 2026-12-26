"""name and sha256 of every file in a keep directory, sorted. usage: keep-hash.py <dir>"""
import hashlib, os, sys
for n in sorted(os.listdir(sys.argv[1])):
    print(n, hashlib.sha256(open(os.path.join(sys.argv[1], n), "rb").read()).hexdigest())
