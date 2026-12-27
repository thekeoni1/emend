#!/usr/bin/env python3
"""elfdiff.py <a> <b>: one word for how two stripped 32-bit probes differ.

identical; build-id (the build id's section alone); data (some other section's
content, .text and every size equal); code (.text or a size differs)."""
import struct
import sys


def sections(path):
    b = open(path, "rb").read()
    assert b[:6] == b"\x7fELF\x01\x01", path
    off, = struct.unpack_from("<I", b, 32)
    size, count, strings = struct.unpack_from("<HHH", b, 46)
    rows = [struct.unpack_from("<10I", b, off + i * size) for i in range(count)]
    names = rows[strings][4]
    out = {}
    for r in rows:
        name = b[names + r[0]:b.index(b"\0", names + r[0])].decode()
        if r[2] & 2:
            out[name] = (r[5], b"" if r[1] == 8 else b[r[4]:r[4] + r[5]])
    return b, out


(a, x), (b, y) = map(sections, sys.argv[1:3])
differ = [k for k in sorted(set(x) | set(y)) if x.get(k) != y.get(k)]
sizes = any(x.get(k, (None,))[0] != y.get(k, (None,))[0] for k in differ)
print("identical" if a == b else "build-id" if differ == [".note.gnu.build-id"]
      else "code" if sizes or ".text" in differ else "data")
