#!/usr/bin/env python3
# Milestone 10 part 5 P3, specs/0058-excel-check-and-release-0-2-0.md,
# planning ruling G 3: the five variants of the case 2 output (the sheet
# removal) for the maintainer to open in Excel. Standard library alone; run
# as: python3 -I -B m10p5-p3-variants.py <case 2 output> <stage> <out>
#
# <out> is a new directory beside the stage (never under it). The script
# writes into it the five variants, the five-line sheet to fill and, beside
# <out>, the zip <out>.zip of the two, every file mode 600. It reads the
# input and writes nothing else.
#
# V0: the input, its bytes unchanged, the control.
# V1: Main!A5 reads SUM(First!B2), Excel's own form.
# V1b: Main!A5 reads SUM(#REF!B2).
# V2: every c:f of the chart part that names the removed sheet has #REF! in
#     place of the sheet name and its "!".
# V3: V1 and V2 together.
#
# A variant is written entry by entry from the input's own zip records: an
# entry the variant does not change is copied as its raw local record (local
# header, name, extra field and compressed data, byte for byte); a changed
# entry is deflated again with its local and central header fields kept but
# for the CRC-32 and the two sizes. The check reads each variant back
# against V0, entry by entry.
import os
import re
import struct
import sys
import zipfile
import zlib
import hashlib
import xml.dom.minidom

SHEET = "xl/worksheets/sheet1.xml"
CHART = "xl/charts/chart1.xml"
REMOVED = "Gone"
A5_BEFORE = b'<c r="A5"><f>SUM(First:Gone!B2)</f></c>'
A5_V1 = b'<c r="A5"><f>SUM(First!B2)</f></c>'
A5_V1B = b'<c r="A5"><f>SUM(#REF!B2)</f></c>'
PREFIX = "c02-remove-"
SHEET_NAME = "fill-in.txt"


def die(msg):
    print("refused: " + msg)
    sys.exit(2)


def sha(b):
    return hashlib.sha256(b).hexdigest()


def records(data):
    """The zip's entries in central-directory order: name, central header
    bytes (fixed part, name, extra, comment), raw local record bytes."""
    eocd = data.rfind(b"PK\x05\x06")
    if eocd < 0:
        die("no end record")
    (_, disk, cd_disk, n_here, n_all, cd_size, cd_off, clen) = struct.unpack(
        "<IHHHHIIH", data[eocd:eocd + 22])
    if disk or cd_disk or n_here != n_all or cd_off == 0xFFFFFFFF or n_all == 0xFFFF:
        die("multi-disk or zip64 archive")
    if eocd + 22 + clen != len(data):
        die("bytes after the end record")
    out = []
    p = cd_off
    for _ in range(n_all):
        if data[p:p + 4] != b"PK\x01\x02":
            die("bad central header")
        f = struct.unpack("<IHHHHHHIIIHHHHHII", data[p:p + 46])
        flags, csize, nlen, xlen, klen, loff = f[3], f[8], f[10], f[11], f[12], f[16]
        name = data[p + 46:p + 46 + nlen].decode("utf-8")
        cen = data[p:p + 46 + nlen + xlen + klen]
        p += 46 + nlen + xlen + klen
        if flags & 0x0809:
            die("entry %s has encryption, a data descriptor or a flag this script does not keep" % name)
        if data[loff:loff + 4] != b"PK\x03\x04":
            die("bad local header")
        lf = struct.unpack("<IHHHHHIIIHH", data[loff:loff + 30])
        lnlen, lxlen = lf[9], lf[10]
        end = loff + 30 + lnlen + lxlen + csize
        out.append((name, cen, data[loff:end]))
    if p != cd_off + cd_size:
        die("central directory size disagrees")
    trailer = data[eocd:]
    return out, trailer


def rebuild(recs, trailer, changes):
    """A new archive: the same entries in the same order, each entry named in
    <changes> (name -> new bytes) deflated again, every other one copied."""
    body = bytearray()
    cens = bytearray()
    for name, cen, loc in recs:
        off = len(body)
        cf = list(struct.unpack("<IHHHHHHIIIHHHHHII", cen[:46]))
        tail_c = cen[46:]
        if name in changes:
            new = changes[name]
            if cf[4] != 8:
                die("entry %s is not deflated" % name)
            c = zlib.compressobj(9, zlib.DEFLATED, -15)
            comp = c.compress(new) + c.flush()
            crc = zlib.crc32(new) & 0xFFFFFFFF
            lf = list(struct.unpack("<IHHHHHIIIHH", loc[:30]))
            lnlen, lxlen = lf[9], lf[10]
            lf[6], lf[7], lf[8] = crc, len(comp), len(new)
            loc = struct.pack("<IHHHHHIIIHH", *lf) + loc[30:30 + lnlen + lxlen] + comp
            cf[7], cf[8], cf[9] = crc, len(comp), len(new)
        cf[16] = off
        body += loc
        cens += struct.pack("<IHHHHHHIIIHHHHHII", *cf) + tail_c
    e = list(struct.unpack("<IHHHHIIH", trailer[:22]))
    e[5], e[6] = len(cens), len(body)
    return bytes(body) + bytes(cens) + struct.pack("<IHHHHIIH", *e) + trailer[22:]


def chart_v2(chart):
    """Every c:f naming the removed sheet, with #REF! in place of the sheet
    name and its "!"; returns the new part and the (before, after) pairs."""
    pat = re.compile(r"(?<![A-Za-z0-9_.'])(?:" + REMOVED + r"|'" + REMOVED + r"')!")
    pairs = []

    def one(m):
        before = m.group(1)
        after = pat.sub("#REF!", before)
        if after != before:
            pairs.append((before, after))
        return "<c:f>" + after + "</c:f>"

    text = chart.decode("utf-8")
    new = re.sub(r"<c:f>(.*?)</c:f>", one, text, flags=re.S)
    return new.encode("utf-8"), pairs


def main():
    if len(sys.argv) != 4:
        die("usage: m10p5-p3-variants.py <case 2 output> <stage> <out>")
    src, stage, out = sys.argv[1], os.path.realpath(sys.argv[2]), os.path.realpath(sys.argv[3])
    if not os.path.isdir(stage):
        die("the stage is not a directory")
    if out == stage or out.startswith(stage + os.sep):
        die("<out> is under the stage")
    if os.path.exists(out) or os.path.exists(out + ".zip"):
        die("<out> or <out>.zip exists; each is written once")
    data = open(src, "rb").read()
    print("input: %d bytes, sha256 %s" % (len(data), sha(data)))
    recs, trailer = records(data)
    names = [r[0] for r in recs]
    print("input entries, in order: %d" % len(names))
    for n in names:
        print("  " + n)
    z = zipfile.ZipFile(src)
    sheet = z.read(SHEET)
    chart = z.read(CHART)

    # The control on the rebuild itself: rebuilt with no change it must be
    # the input, byte for byte.
    same = rebuild(recs, trailer, {})
    print("control: the rebuild with no change equals the input byte for byte: %s" % ("yes" if same == data else "no"))
    if same != data:
        die("the rebuild does not reproduce the input")

    if sheet.count(A5_BEFORE) != 1:
        die("Main!A5 as written by the removal occurs %d times in %s" % (sheet.count(A5_BEFORE), SHEET))
    s_v1 = sheet.replace(A5_BEFORE, A5_V1)
    s_v1b = sheet.replace(A5_BEFORE, A5_V1B)
    c_v2, pairs = chart_v2(chart)
    print("c:f elements in %s: %d" % (CHART, len(re.findall(rb"<c:f>", chart))))
    for f in re.findall(r"<c:f>(.*?)</c:f>", chart.decode("utf-8"), flags=re.S):
        print("  c:f in V0: " + f)
    print("c:f changed for V2: %d" % len(pairs))
    for b, a in pairs:
        print("  before: %s" % b)
        print("  after:  %s" % a)
    if not pairs:
        die("no c:f names the removed sheet")
    caches = re.findall(rb"<c:ser>.*?</c:ser>", chart, flags=re.S)
    for i, s in enumerate(caches):
        print("  series %d: c:f %s, cache (numCache or strCache) %s" % (
            i + 1, ", ".join(x.decode() for x in re.findall(rb"<c:f>(.*?)</c:f>", s)),
            "present, left as it is" if (b"<c:numCache>" in s or b"<c:strCache>" in s) else "none"))
    for label, part in (("V1 " + SHEET, s_v1), ("V1b " + SHEET, s_v1b), ("V2 " + CHART, c_v2)):
        xml.dom.minidom.parseString(part)
        print("well-formed XML: %s" % label)

    variants = [
        ("V0", {}, "unchanged, the control"),
        ("V1", {SHEET: s_v1}, "Main!A5 reads SUM(First!B2)"),
        ("V1b", {SHEET: s_v1b}, "Main!A5 reads SUM(#REF!B2)"),
        ("V2", {CHART: c_v2}, "the chart's c:f naming the removed sheet read #REF!"),
        ("V3", {SHEET: s_v1, CHART: c_v2}, "V1 and V2 together"),
    ]
    built = {}
    for label, ch, _ in variants:
        built[label] = data if not ch else rebuild(recs, trailer, ch)

    # The check: each variant against V0, entry by entry.
    v0 = built["V0"]
    v0z = zipfile.ZipFile(src)
    v0recs, _ = records(v0)
    ok = True
    print("the check, each variant against V0, entry by entry:")
    for label, ch, _ in variants:
        b = built[label]
        tmp = zipfile.ZipFile(__import__("io").BytesIO(b))
        bad = tmp.testzip()
        brecs, _ = records(b)
        if [r[0] for r in brecs] != names:
            print("  %s: entry names or order differ from V0" % label)
            ok = False
            continue
        differ = []
        rawok = True
        for (n, _, loc0), (_, _, loc1) in zip(v0recs, brecs):
            c0, c1 = v0z.read(n), tmp.read(n)
            if c0 != c1:
                differ.append(n)
                if c1 != ch.get(n):
                    print("  %s: %s is not the planned bytes" % (label, n))
                    ok = False
            elif loc0 != loc1:
                print("  %s: %s same content, raw local record differs" % (label, n))
                rawok = False
                ok = False
        want = sorted(ch)
        good = sorted(differ) == want and bad is None and rawok
        ok = ok and good
        print("  %s: entries differing from V0: %s; every other entry (%d) byte-identical to V0's raw local record: %s; CRC test: %s; as planned: %s" % (
            label, ", ".join(differ) if differ else "none", len(names) - len(differ),
            "yes" if rawok else "no", "ok" if bad is None else "bad " + bad, "yes" if good else "no"))
    if v0 != data:
        ok = False
    print("V0 is the input byte for byte: %s" % ("yes" if v0 == data else "no"))
    if not ok:
        die("the check did not pass; nothing written")

    os.mkdir(out, 0o700)
    files = []
    for label, _, _ in variants:
        fn = PREFIX + label + ".xlsx"
        p = os.path.join(out, fn)
        fd = os.open(p, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        os.write(fd, built[label])
        os.close(fd)
        files.append(fn)
        print("%s %s: %d bytes, sha256 %s" % (label, fn, len(built[label]), sha(built[label])))
    lines = ["%s %s (%s): repair or clean: ; the notice's words: " % (label, PREFIX + label + ".xlsx", what)
             for label, _, what in variants]
    sheet_text = ("\r\n".join(lines) + "\r\n").encode("ascii")
    p = os.path.join(out, SHEET_NAME)
    fd = os.open(p, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    os.write(fd, sheet_text)
    os.close(fd)
    files.append(SHEET_NAME)
    print("%s: %d lines, %d bytes, sha256 %s" % (SHEET_NAME, len(lines), len(sheet_text), sha(sheet_text)))
    for l in lines:
        print("  " + l)

    top = os.path.basename(out)
    zp = out + ".zip"
    fd = os.open(zp, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "wb") as fh:
        with zipfile.ZipFile(fh, "w", zipfile.ZIP_DEFLATED) as zz:
            for fn in files:
                zi = zipfile.ZipInfo(top + "/" + fn, (2026, 12, 11, 0, 0, 0))
                zi.compress_type = zipfile.ZIP_DEFLATED
                zi.external_attr = 0o100600 << 16
                zz.writestr(zi, open(os.path.join(out, fn), "rb").read())
    zb = open(zp, "rb").read()
    back = zipfile.ZipFile(zp)
    rb = all(back.read(top + "/" + fn) == open(os.path.join(out, fn), "rb").read() for fn in files)
    print("zip %s.zip: %d bytes, sha256 %s, mode %o, members %d, each the file written: %s" % (
        top, len(zb), sha(zb), os.stat(zp).st_mode & 0o777, len(back.namelist()), "yes" if rb else "no"))
    print("modes: " + ", ".join("%s %o" % (fn, os.stat(os.path.join(out, fn)).st_mode & 0o777) for fn in files))


main()
