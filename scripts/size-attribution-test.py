#!/usr/bin/env python3
"""The test of scripts/size-attribution.py
(specs/0072-core-size-attribution.md, P1 and ruling A).

usage: size-attribution-test.py

Builds small fictional 32-bit ELF files and GNU ld maps in a temporary
directory, no compiler needed, runs size-attribution.py on them, and asserts
the owner of each piece (by object, by the implementing type's crate, by the
trait's, "std for" a crate), the constants with no name (one owner, several,
none, through a vtable, merged strings one by one, through the offset
table), the unwind records, the padding, the sums, a row below 0, the copies
of a generic function, the ladder, and that no path is printed. Then the
findings (a section of another content, of another size, a crate in no
group) and the refusals.

Prints one line per assertion, "ok" or "FAIL" then what was asserted, and a
last line "size-attribution-test: PASS" or "size-attribution-test: FAIL";
exits 0 or 1. Everything it writes is fictional.
"""
import os
import runpy
import struct
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "size-attribution.py")
FAILED = []

OPEN = "_RNvNtCs1_5emend7package4open"
REWRITE_U8 = "_RINvNtCs1_5emend7package7rewritehE"
REWRITE_U16 = "_RINvNtCs1_5emend7package7rewritetE"
DISPLAY = "_RNvXNtCs1_5emend3xmlNtNtCs1_5emend3xml6StreamNtNtCs2_4core3fmt7Display3fmt"
DROP = "_RINvNtCs2_4core3ptr9drop_glueNtNtCs1_5emend7package5PartsE"
MARK = "_RNvXNtCs4_3zip4readhNtNtCs4_3zip4read6Marker4mark"
PANICKING = "_RNvNtCs2_4core9panicking5panic"
MAIN = "_RNvCs3_9probe_abc4main"
TABLE = "_RNvNtCs2_4core3num5TABLE"
RUST = "/secret/place/deps/probe.rcgu.o"


def ok(what, good):
    print(("ok " if good else "FAIL ") + what)
    if not good:
        FAILED.append(what)


def align(n, a):
    return (n + a - 1) // a * a


class Fixture:
    """Pieces in; the stripped file, the file with symbols and the map out.
    A piece is (key, section, input section, symbol or None, bytes, object);
    a reference is (from key, offset, to key, addend, relocation kind)."""

    def __init__(self, pieces, refs=()):
        self.pieces, self.refs = pieces, list(refs)

    def write(self, stem, text_note=b"\1", grow=b""):
        base, addr, where = 0x08049000, {}, {}
        body = {".text": b"", ".rodata": b"", ".data.rel.ro": b""}
        start = {".text": base, ".rodata": base + 0x10000, ".data.rel.ro": base + 0x20000}
        got = base + 0x30000
        for key, sec, _, _, data, _ in self.pieces:
            size = align(len(body[sec]), 4 if sec != ".rodata" else 1)
            body[sec] = body[sec].ljust(size, b"\xcc") + data
            addr[key], where[key] = start[sec] + size, (sec, size)
        table = b"\0" * 12
        rels = {s: b"" for s in body}
        for a, off, b, addend, kind in self.refs:
            sec, at = where[a]
            target = addr[b] + addend
            if kind == 9:
                value = target - got
            elif kind == 3:
                value = len(table)
                table += struct.pack("<I", target)
            else:
                value = target
            at += off
            body[sec] = body[sec][:at] + struct.pack("<I", value & 0xFFFFFFFF) + body[sec][at + 4:]
            rels[sec] += struct.pack("<II", addr[a] + off, kind)
        frames, frame_at = struct.pack("<II", 12, 0) + b"\0" * 8, base + 0x40000
        count = 0
        for key, sec, _, _, data, _ in self.pieces:
            if sec == ".text":
                here = frame_at + len(frames)
                frames += struct.pack("<IIiI", 20, 4, addr[key] - (here + 8), len(data)) + b"\0" * 8
                count += 1
        frames += b"\0" * 4
        sections = [
            (".note.gnu.build-id", 7, 2, base - 0x100, text_note),
            (".text", 1, 6, start[".text"], body[".text"]),
            (".rodata", 1, 2, start[".rodata"], body[".rodata"] + grow),
            (".eh_frame_hdr", 1, 2, frame_at - 0x1000, b"\0" * (12 + 8 * count)),
            (".eh_frame", 1, 2, frame_at, frames),
            (".data.rel.ro", 1, 3, start[".data.rel.ro"], body[".data.rel.ro"]),
            (".got", 1, 3, got, table),
        ]
        strings, symbols = b"\0", b"\0" * 16
        order = [s[0] for s in sections]
        for key, sec, _, name, data, _ in self.pieces:
            if name:
                symbols += struct.pack("<IIIBBH", len(strings), addr[key], len(data),
                                       2 if sec == ".text" else 1, 0, order.index(sec) + 1)
                strings += name.encode() + b"\0"
        symbols += struct.pack("<IIIBBH", len(strings), got, 0, 1, 0, order.index(".got") + 1)
        strings += b"_GLOBAL_OFFSET_TABLE_\0"
        extra = [(".rel" + s, 9, 0, 0, r) for s, r in rels.items() if r]
        extra += [(".symtab", 2, 0, 0, symbols), (".strtab", 3, 0, 0, strings)]
        paths = [stem + ".stripped", stem + ".symbols", stem + ".map"]
        self.elf(paths[0], sections)
        self.elf(paths[1], sections + extra)
        with open(paths[2], "w") as f:
            f.write("Archive member included\n\nLinker script and memory map\n\n")
            for sec in body:
                f.write(f"{sec}  0x{start[sec]:08x}  0x{len(body[sec] + (grow if sec == '.rodata' else b'')):x}\n")
                for key, s, inp, _, data, obj in self.pieces:
                    if s == sec and data:
                        f.write(f" {inp}\n                0x{addr[key]:08x} 0x{len(data):x} {obj}\n")
        self.addr = addr
        return paths

    @staticmethod
    def elf(path, sections):
        names, blob, headers = b"\0", b"", [b"\0" * 40]
        sections = sections + [(".shstrtab", 3, 0, 0, None)]
        index = {s[0]: i + 1 for i, s in enumerate(sections)}
        offs = {}
        for s in sections:
            offs[s[0]] = len(names)
            names += s[0].encode() + b"\0"
        for name, kind, flags, addr, data in sections:
            data = names if data is None else data
            link = index.get(".strtab", 0) if name == ".symtab" else 0
            headers.append(struct.pack("<10I", offs[name], kind, flags, addr, 52 + len(blob), len(data), link, 0, 1, 0))
            blob += data
        head = b"\x7fELF\x01\x01\x01" + b"\0" * 9 + struct.pack(
            "<HHIIIIIHHHHHH", 2, 3, 1, 0, 0, 52 + len(blob), 0, 52, 0, 0, 40, len(headers), len(headers) - 1)
        with open(path, "wb") as f:
            f.write(head + blob + b"".join(headers))


def text(key, name, size, obj=RUST):
    return (key, ".text", ".text." + name, name, b"\x90" * size, obj)


def constant(key, size, sec=".rodata", inp=None, name=None, data=None):
    return (key, sec, inp or f"{sec}..Lanon.0123.{key}", name, data or b"\7" * size, RUST)


def core_fixture():
    pieces = [
        text("open", OPEN, 40), text("rw8", REWRITE_U8, 101), text("rw16", REWRITE_U16, 60),
        text("show", DISPLAY, 24), text("drop", DROP, 16), text("mark", MARK, 32),
        text("panic", PANICKING, 20), text("main", MAIN, 200),
        text("c", "memcpy", 28, "/secret/lib/libc.a(memcpy.lo)"),
        text("unw", "_Unwind_X", 36, "/secret/lib/libunwind.a(unwind.o)"),
        constant("one", 11), constant("several", 13), constant("nobody", 17),
        constant("byvtable", 19), constant("bygot", 23),
        constant("named", 29, inp=".rodata." + TABLE, name=TABLE),
        constant("strings", 0, inp=".rodata.str1.1", data=b"abc\0defgh\0ij\0"),
        constant("vtable", 12, sec=".data.rel.ro"),
        constant("label", 31, inp=".rodata.cst32", name=".Lanon.0123.9"),
    ]
    refs = [
        ("open", 0, "one", 0, 1), ("rw8", 0, "one", 4, 9),
        ("open", 4, "several", 0, 1), ("mark", 0, "several", 0, 1),
        ("show", 0, "vtable", 0, 9), ("vtable", 0, "byvtable", 0, 1), ("vtable", 4, "drop", 0, 1),
        ("mark", 4, "bygot", 0, 3),
        ("mark", 8, "strings", 0, 1), ("open", 8, "strings", 4, 1),
        ("open", 12, "named", 0, 1), ("open", 16, "label", 0, 1), ("mark", 12, "label", 0, 1),
    ]
    return Fixture(pieces, refs)


def base_fixture():
    return Fixture([text("main", MAIN, 300), text("mark", MARK, 32), text("panic", PANICKING, 20)],
                   [("main", 0, "main", 0, 1)])


def run(core, base, *more):
    return subprocess.run([sys.executable, "-I", "-B", SCRIPT, "--core", *core, "--base", *base, *more],
                          capture_output=True, text=True)


def rows(out, title):
    """The first table after the heading `title`: name to its cells."""
    got, inside = {}, False
    for line in out[out.index(title):].split("\n"):
        if line.startswith("|"):
            inside = True
            cells = [c.strip() for c in line.strip("|").split(" | ")]
            got.setdefault(cells[0].strip("*` "), [c.strip("* ") for c in cells[1:]])
        elif inside:
            break
    return got


def main():
    with tempfile.TemporaryDirectory() as d:
        core, base = core_fixture(), base_fixture()
        cp, bp = core.write(os.path.join(d, "core")), base.write(os.path.join(d, "base"))
        units = os.path.join(d, "units")
        r = run(cp, bp, "--units", units, "--commit", "0123abc", "--date", "2026-12-26")
        out = r.stdout
        ok("the script exits 0 on the fixture, with nothing on standard error", (r.returncode, r.stderr) == (0, ""))
        if r.returncode:
            print(r.stderr)
            return
        kinds = rows(out, "By kind of byte")
        with open(units) as f:
            pieces = [line.split(" ", 4) for line in f.read().split("\n")[1:] if line]
        owner = lambda size, sec=".rodata": sorted(p[3] for p in pieces if p[0] == sec and int(p[1]) == size)
        frame = 24 + 8

        # Owners of functions, and their unwind records.
        ok("a core function, two copies of a generic one and a std trait's impl for a core type are emend's",
           kinds["emend"][0] == str(40 + 101 + 60 + 24))
        ok("their four unwind records, 8 bytes of the header with each, are emend's", kinds["emend"][3] == str(4 * frame))
        ok("a std function for a core type is \"std for emend\"", kinds["std for emend"][0] == "16")
        ok("a crate's trait for u8 is that crate's", kinds["zip"][0] == "32")
        ok("a plain std function is std's", kinds["std"][0] == "20")
        ok("a function of libc.a is musl's, by its object", kinds["musl"][0] == "28")
        ok("a function of libunwind.a is libunwind's, by its object", kinds["libunwind"][0] == "36")
        ok("a probe's function is the probe's", kinds["probe"][0] == "200")

        # Owners of constants.
        ok("a constant with no name that one owner's functions refer to is that owner's", owner(11) == ["emend"])
        ok("one that two owners refer to is shared", owner(13) == ["shared"])
        ok("one that nothing refers to is unreferenced", owner(17) == ["unreferenced"])
        ok("one reached through a vtable is the vtable's referrer's", owner(19) == ["emend"] and owner(12, ".data.rel.ro") == ["emend"])
        ok("one reached through the offset table is its referrer's", owner(23) == ["zip"])
        ok("a named constant is its name's, whoever refers to it", owner(29) == ["std"])
        ok("merged strings are given one by one: 4 bytes to zip, 6 to emend, 3 to nobody",
           (owner(4), owner(6), owner(3)) == (["zip"], ["emend"], ["unreferenced"]))
        ok("a compiler's label is no name, in a merged section too: that constant is shared", owner(31) == ["shared"])
        ok("shared and unreferenced are the bytes that could not be attributed: 64",
           "64 bytes of the core probe and 0 of the zip-xml probe, 64 added" in out)

        # The sums. .text: only the piece of 101 bytes leaves a gap, of 3.
        total = rows(out, "## The owners")
        size = lambda paths: sum(z for _, z in runpy.run_path(SCRIPT)["Elf"](paths[0], "x").counted())
        c, b = size(cp), size(bp)
        ok("the padding is measured from the addresses: 3 in the core probe, 0 in the other",
           total["padding between the pieces"] == ["3", "3", "0"])
        ok("the common unwind records are the CIE, the end and the header's 12", total["unwind records in common"][1] == str(16 + 4 + 12))
        ok("the last row is the two files' section bytes and their difference", total["sum"] == [str(c - b), str(c), str(b)])
        ok("the budget line is that difference", f"the one less the other: {c - b}\n" in out)
        ok("the probe's row is below 0", int(total["the probe"][0]) == -100)
        ok("the record says what a row below 0 means, and not that it is code", "a\nrow below 0 says that the zip-xml probe holds more bytes, of any of\nthe four kinds, under that owner than the core probe does." in out and "is code the zip-xml probe" not in out)
        ok("main's bytes are stated for both probes", "is 200 bytes of code in the core probe and\n300 in the zip-xml probe" in out)
        ok("no owner is in no group", "Owners in no group: none." in out)

        # The lists.
        more = rows(out, "## Functions held more than once")
        cells = more[str(161 + 2 * frame)]
        ok("the two copies are one function, with their count, bytes and arguments",
           cells[0] == "2" and cells[1] == str(161 + 2 * frame) and "`emend::package::rewrite`" in cells[3]
           and "101: `u8`; 60: `u16`" in cells[4])
        ok("a function with one copy is not in that list", "1 functions are held more than once" in out)
        largest = out[out.index("## The 40 largest"):out.index("## Functions held")]
        ok("the largest symbols leave the probe's main out and hold no symbol that did not grow",
           "probe_abc" not in largest and "Marker" not in largest and "emend::package::rewrite::<u8>" in largest)
        machine = rows(out, "## Formatting and panic machinery")
        ok("the core type's Display is formatting; panic is libunwind's and core::panicking's",
           machine["formatting"][1] == str(24 + frame) and machine["panic"] == [str(36 + frame), str(36 + 20 + 2 * frame), str(20 + frame)])
        ok("no path is printed, though the map holds them", "/secret" not in out and d not in out)
        ok("both files' sections are said to be equal", out.count("equal in size and, the build id's apart, in content") == 2)
        ladder = os.path.join(d, "ladder")
        with open(ladder, "w") as f:
            f.write(f"probe-one {c - 90}\nprobe-two {c}\n")
        r = run(cp, bp, "--ladder", ladder)
        ok("the ladder gives each step's growth", r.returncode == 0 and f"| `probe-two` | {c} | 90 |" in r.stdout)

        # Names.
        g = runpy.run_path(SCRIPT)
        name = "<emend[1]::xml::Stream<zip[2]::read::ZipFile<alloc[3]::boxed::Box<dyn Fn(u8) -> u8>>>>::next::{closure#0}"
        ok("fold takes generic arguments and hashes away and keeps the qualified type",
           g["fold"](name) == "<emend::xml::Stream>::next::{closure#0}" and g["family"](name) == "<emend::xml::Stream>::next")
        ok("a type's arguments do not own its function", g["owner_of"](name, RUST) == "emend"
           and g["owner_of"]("<zip[2]::Decompressor<emend[1]::Reader> as std[4]::io::Read>::read", RUST) == "zip")

        # Findings: exit 1, the record still written.
        def variant(stem, path_index, change):
            paths = list(cp)
            with open(paths[path_index], "rb") as f:
                data = f.read()
            new = change(data)
            assert new != data, "the planted change changed nothing"
            paths[path_index] = os.path.join(d, stem)
            with open(paths[path_index], "wb") as f:
                f.write(new)
            return paths

        e = g["Elf"](cp[1], "x")
        at = e.by_name[".text"][4] + 30
        r = run(variant("content", 1, lambda x: x[:at] + bytes([x[at] ^ 1]) + x[at + 1:]), bp)
        ok("a byte changed in .text is a finding", r.returncode == 1 and "FINDING: the core probe: .text: the same size, another content" in r.stderr)
        note = e.by_name[".note.gnu.build-id"][4]
        r = run(variant("note", 1, lambda x: x[:note] + bytes([x[note] ^ 1]) + x[note + 1:]), bp)
        ok("another build id is not", r.returncode == 0)
        grown = core.write(os.path.join(d, "grown"), grow=b"\0" * 5)
        r = run([cp[0], grown[1], grown[2]], bp)
        ok("a section of another size is a finding, with the bytes it is off by",
           r.returncode == 1 and "the attribution is off by 5 bytes" in r.stdout and "FINDING: the core probe: .rodata: size" in r.stderr)
        core.write(os.path.join(d, "core"))
        odd = [p if p[0] != "open" else text("open", OPEN.replace("5emend", "5other"), 40) for p in core.pieces]
        r = run(Fixture(odd, core.refs).write(os.path.join(d, "odd")), bp)
        ok("a crate in no group is a finding", r.returncode == 1 and "FINDING: an owner in no group: other" in r.stderr
           and "Owners in no group: other." in r.stdout)

        # Refusals: exit 2, a reason, no record's sum.
        def refused(what, paths, reason, *more):
            r = run(paths, bp, *more)
            ok(f"refused: {what}", r.returncode == 2 and reason in r.stderr)

        refused("a 64-bit ELF file", variant("wide", 1, lambda x: x[:4] + b"\2" + x[5:]), "is not a 32-bit")
        refused("a file with no symbols", [cp[0], cp[0], cp[2]], "no symbol table")
        refused("another probe's map", [cp[0], cp[1], bp[2]], "the map is not this file's")
        refused("a map that is no GNU ld map", variant("text", 2, lambda x: b"no map\n"), "not a GNU ld map")
        line = f" .text.{OPEN}\n                0x{core.addr['open']:08x} 0x28 {RUST}\n".encode()
        refused("a map with a function's line removed", variant("short", 2, lambda x: x.replace(line, b"")), "leaves out a symbol")
        refused("a map that gives a function another function's place",
                variant("swap", 2, lambda x: x.replace(OPEN.encode(), DROP.encode() + b"_").replace(DROP.encode() + b"\n", OPEN.encode() + b"\n")),
                "a function is elsewhere")
        refused("a missing section", variant("nogot", 1, lambda x: x.replace(b".got\0", b".gut\0")), "has no section .got")
        with open(ladder, "w") as f:
            f.write(f"probe-two {c + 1}\n")
        refused("a ladder that does not end at the core probe", cp, "the ladder ends at", "--ladder", ladder)
        with open(ladder, "w") as f:
            f.write("probe-two\n")
        refused("a ladder's line with no bytes", cp, "not lines of a probe", "--ladder", ladder)

        # The sum closes by the pieces, not by a remainder.
        p = g["Probe"](*cp, "x")
        p.pieces[0].size -= 1
        try:
            p.make_rows()
            ok("a piece one byte short does not close the sum", False)
        except Exception as x:
            ok("a piece one byte short does not close the sum", "sum to" in str(x))


if __name__ == "__main__":
    main()
    print("size-attribution-test: " + ("FAIL" if FAILED else "PASS"))
    sys.exit(1 if FAILED else 0)
