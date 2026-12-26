#!/usr/bin/env python3
"""Where the core's bytes go (specs/0072-core-size-attribution.md, P1): gives
every section byte of two size probes to an owner and writes the record.

usage: size-attribution.py --core STRIPPED SYMBOLS MAP
                           --base STRIPPED SYMBOLS MAP
                           [--ladder FILE] [--commit SHA] [--date DATE]
                           [--units FILE]

STRIPPED is a probe as the budget measures it. SYMBOLS is the same probe
built with `-C strip=none -C link-arg=-Wl,--emit-relocs` and MAP is that
link's GNU ld map (`-C link-arg=-Wl,-Map=<file>`). --core is
probe-emend-format-write-xml and --base probe-zip-xml. FILE of --ladder
holds one "<probe> <section bytes>" line per step, in order. The record goes
to standard output; --units writes one line per piece of the core probe.

What is read: the sections, symbols, relocations and unwind table of the
32-bit ELF files, by this script itself; the map's input sections; and the
names as `c++filt` prints them. It starts no build. No path is printed: an
object is named by its base name.

The owner of a function:
  1. by its object: libunwind.a, libc.a and the crt files, compiler_builtins;
  2. else by its name: the crate of the implementing type, generic arguments
     left out; if that is the standard library's, the crate of the trait;
  3. a standard library function instantiated with another crate's type is
     "std for <crate>" (ruling A 2).
The owner of a constant is its name's, or, when it has no name, the owner of
the functions that refer to it, followed through constants that refer to
constants: one owner, or "shared", or "unreferenced".

Exit status: 0; 1 with a FINDING line on standard error (a section whose
content or size differs between the two builds, a crate in no group); 2 for
a refusal (a file that is not what it should be, a sum that does not close).
"""
import argparse
import bisect
import collections
import hashlib
import re
import struct
import subprocess
import sys

STD_CRATES = {"core", "alloc", "std"}
GROUPS = [
    ("the core", ["emend"]),
    ("zip", ["zip"]),
    ("quick-xml", ["quick_xml"]),
    ("the compressor", ["flate2", "zlib_rs", "crc32fast"]),
    ("the standard library", [
        "std", "libunwind", "musl", "compiler_builtins", "__rustc", "std_detect",
        "gimli", "addr2line", "object", "miniz_oxide", "rustc_demangle",
    ]),
    ("the probe", ["probe"]),
    ("what is left: other crates", ["hashbrown", "indexmap", "equivalent", "memchr", "typed_path"]),
    ("what is left: not attributed", ["shared", "unreferenced"]),
]
BUILD_ID = ".note.gnu.build-id"
# The sections whose pieces are given to owners one by one. Every other
# allocated section, less the unwind table, is a row of its own.
PIECES = (".text", ".rodata", ".data.rel.ro")
MAIN = "main"
HASH = re.compile(r"(?<=\w)\[[0-9a-f]+\]")
CRATE = re.compile(r"(?<![\w:])([A-Za-z_]\w*)\[[0-9a-f]+\]")


class Refusal(Exception):
    pass


class Piece:
    __slots__ = ("addr", "size", "sec", "name", "obj", "own", "refs", "owners", "frame")

    def __init__(self, addr, size, sec, name, obj):
        self.addr, self.size, self.sec, self.name, self.obj = addr, size, sec, name, obj
        self.own = None
        self.refs = set()
        self.owners = set()
        self.frame = 0

    @property
    def owner(self):
        if self.own:
            return self.own
        if len(self.owners) == 1:
            return next(iter(self.owners))
        return "shared" if self.owners else "unreferenced"


class Elf:
    """The sections, symbols and relocations of a 32-bit little-endian ELF."""

    def __init__(self, path, what):
        with open(path, "rb") as f:
            self.data = f.read()
        d = self.data
        if d[:6] != b"\x7fELF\x01\x01" or len(d) < 52 or struct.unpack_from("<H", d, 18)[0] != 3:
            raise Refusal(f"{what} is not a 32-bit little-endian i386 ELF file")
        shoff = struct.unpack_from("<I", d, 32)[0]
        count, names = struct.unpack_from("<HH", d, 48)
        raw = [struct.unpack_from("<10I", d, shoff + 40 * i) for i in range(count)]
        self.sections = [(self._str(raw[names][4], s[0]),) + s[1:] for s in raw]
        self.by_name = {s[0]: s for s in self.sections}

    def _str(self, table, at):
        return self.data[table + at:self.data.index(b"\0", table + at)].decode()

    def allocated(self):
        return [s for s in self.sections if s[2] & 2]

    def counted(self):
        """The sections `size -A` counts in the stripped file: name, bytes."""
        skip = (".rel.", ".debug")
        return [(s[0], s[5]) for s in self.sections
                if s[0] and s[0] not in (".symtab", ".strtab", ".shstrtab") and not s[0].startswith(skip)]

    def content(self, s):
        return b"" if s[1] == 8 else self.data[s[4]:s[4] + s[5]]

    def symbols(self):
        if ".symtab" not in self.by_name:
            raise Refusal("the build with symbols has no symbol table")
        t = self.by_name[".symtab"]
        names = self.sections[t[6]][4]
        for o in range(t[4], t[4] + t[5], 16):
            at, value, size, info, _, sh = struct.unpack_from("<IIIBBH", self.data, o)
            sec = self.sections[sh][0] if 0 < sh < len(self.sections) else None
            yield self._str(names, at), value, size, info & 15, sec

    def section_at(self, addr):
        for s in self.allocated():
            if s[0] != ".tbss" and s[3] <= addr < s[3] + s[5]:
                return s
        return None

    def word(self, addr):
        s = self.section_at(addr)
        if s is None or s[1] == 8 or addr + 4 > s[3] + s[5]:
            return None
        return struct.unpack_from("<I", self.data, s[4] + addr - s[3])[0]


def read_map(path):
    """The input sections of a GNU ld map: address, size, name, object."""
    out, outputs, name, started = [], {}, None, False
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("Linker script and memory map"):
                started = True
            if not started:
                continue
            m = re.match(r"^(\.\S+)\s+0x([0-9a-f]+)\s+0x([0-9a-f]+)", line)
            if m:
                outputs[m[1]] = (int(m[2], 16), int(m[3], 16))
            m = re.match(r"^ (\.\S+|COMMON|\*fill\*)\s*(?:0x([0-9a-f]+)\s+0x([0-9a-f]+)\s*(.*))?$", line)
            if m:
                name = m[1]
                if m[2] is None:
                    continue
                addr, size, obj = m[2], m[3], m[4]
            else:
                m = re.match(r"^\s+0x([0-9a-f]+)\s+0x([0-9a-f]+)\s+(\S.*)$", line)
                if not m or not name:
                    continue
                addr, size, obj = m[1], m[2], m[3]
            if name != "*fill*" and int(addr, 16) and int(size, 16):
                out.append((int(addr, 16), int(size, 16), name, obj))
            name = None
    if not started:
        raise Refusal("the map is not a GNU ld map")
    return out, outputs


def demangle(names):
    names = sorted(names)
    if not names:
        return {}
    r = subprocess.run(["c++filt"], input="\n".join(names) + "\n", capture_output=True, text=True, check=True)
    lines = r.stdout.split("\n")[:len(names)]
    if len(lines) != len(names):
        raise Refusal("c++filt did not answer one line per name")
    return dict(zip(names, lines))


def closing(text, at):
    """The index of the '>' that closes the '<' at `at`; '->' closes nothing."""
    depth = 0
    for i in range(at, len(text)):
        if text[i] == "<":
            depth += 1
        elif text[i] == ">" and text[i - 1] != "-":
            depth -= 1
            if depth == 0:
                return i
    return len(text) - 1


def fold(name, args=None):
    """`name` without crate hashes and generic arguments; the arguments taken
    away go to the list `args`. A '<' after a word or '::' opens arguments,
    any other opens a qualified type, which is kept and folded inside."""
    name = HASH.sub("", name)
    out, i = "", 0
    while i < len(name):
        c = name[i]
        if c == "<":
            end = closing(name, i)
            inner = name[i + 1:end]
            if out.endswith("::") or (out and (out[-1].isalnum() or out[-1] == "_")):
                if out.endswith("::"):
                    out = out[:-2]
                if args is not None:
                    args.append(inner)
            else:
                out += "<" + fold(inner, args) + ">"
            i = end + 1
        else:
            out += c
            i += 1
    return out


def family(name):
    """fold(), the closures given to the function that holds them."""
    return re.sub(r"::\{.*$", "", fold(name))


def heads(name):
    """The crate of the implementing type, then of the trait, of a name as
    c++filt prints it; None for a type with no path, as u8 or [T]."""
    parts = [name]
    while parts[0].startswith("<"):
        inner = parts[0][1:closing(parts[0], 0)]
        depth, cut = 0, None
        for i, c in enumerate(inner):
            if c == "<":
                depth += 1
            elif c == ">" and inner[i - 1] != "-":
                depth -= 1
            elif depth == 0 and inner.startswith(" as ", i):
                cut = i
                break
        parts[:1] = [inner] if cut is None else [inner[:cut], inner[cut + 4:]]
    found = []
    for p in parts:
        depth, bare = 0, ""
        for i, c in enumerate(p):
            if c == "<":
                depth += 1
            elif c == ">" and p[i - 1] != "-":
                depth -= 1
            elif depth == 0:
                bare += c
        m = CRATE.search(bare)
        found.append(m[1] if m else None)
    return found


def crate_row(crate):
    return "probe" if crate.startswith("probe_") else crate


def object_owner(obj):
    base = obj.rsplit("/", 1)[-1]
    if "libunwind.a" in base:
        return "libunwind"
    if "libc.a" in base or re.match(r"r?crt\w*\.o$", base):
        return "musl"
    if "compiler_builtins" in base:
        return "compiler_builtins"
    return None


def owner_of(name, obj):
    by_object = object_owner(obj)
    if by_object:
        return by_object
    if not name:
        return None
    for c in heads(name):
        if c and c not in STD_CRATES:
            return crate_row(c)
    others = [c for c in CRATE.findall(name) if c not in STD_CRATES]
    return "std for " + crate_row(others[0]) if others else "std"


class Probe:
    """One probe: its pieces, their owners, and its rows."""

    def __init__(self, stripped, symbols, map_path, what):
        self.what = what
        plain = Elf(stripped, f"{what}: the stripped file")
        self.elf = Elf(symbols, f"{what}: the file with symbols")
        with open(map_path, "rb") as f:
            self.map_sha = hashlib.sha256(f.read()).hexdigest()
        for need in PIECES + (".eh_frame", ".eh_frame_hdr", ".got"):
            if need not in self.elf.by_name:
                raise Refusal(f"{what}: the file with symbols has no section {need}")
        self.compare(plain)
        self.total = sum(z for _, z in plain.counted())
        self.read_pieces(map_path)
        self.read_references()
        self.read_frames()
        self.make_rows()

    def compare(self, plain):
        """Each counted section, by size and by content, the build id apart."""
        self.size_off, self.differ = 0, []
        a, b = dict(plain.counted()), dict(self.elf.counted())
        # An empty section stripping drops holds no byte to count.
        for n in sorted(set(a) | set(b)):
            if a.get(n, 0) != b.get(n, 0):
                self.size_off += b.get(n, 0) - a.get(n, 0)
                self.differ.append(f"{n}: size {a.get(n, 0)} stripped, {b.get(n, 0)} with symbols")
            elif a.get(n) and n != BUILD_ID and plain.content(plain.by_name[n]) != self.elf.content(self.elf.by_name[n]):
                self.differ.append(f"{n}: the same size, another content")
        self.compared = sum(1 for n in a if a[n])

    def read_pieces(self, map_path):
        e, what = self.elf, self.what
        entries, outputs = read_map(map_path)
        for n in PIECES:
            if outputs.get(n) != (e.by_name[n][3], e.by_name[n][5]):
                raise Refusal(f"{what}: the map is not this file's: {n} is elsewhere in it")
        at, raw, main = collections.defaultdict(list), set(), []
        functions = []
        for name, value, size, kind, sec in e.symbols():
            if name == "_GLOBAL_OFFSET_TABLE_":
                self.got = value
            if size and kind in (1, 2) and sec in PIECES:
                at[value].append((size, name, sec))
                raw.add(name)
                functions.append((value, sec))
        shown = demangle(raw)
        pieces, taken = [], set()
        for addr, size, name, obj in sorted(entries):
            # .tbss holds no address of its own: the next section's are its.
            s = None if name.startswith(".tbss") else e.section_at(addr)
            if s is None or s[0] not in PIECES:
                continue
            if addr in taken:
                raise Refusal(f"{what}: the map gives one address of {s[0]} twice")
            taken.add(addr)
            here = [x for x in at[addr] if x[2] == s[0]]
            mangled = name[len(".text."):] if name.startswith(".text.") else None
            if mangled in raw and mangled not in [x[1] for x in here]:
                raise Refusal(f"{what}: the map is not this file's: a function is elsewhere in it")
            # A label of the compiler's is no name, whichever section it is in.
            here = [x for x in here if not x[1].startswith(".L")]
            if s[0] == ".rodata" and re.match(r"\.rodata\S*\.str\d", name):
                # Merged strings: one piece for each, its NUL with it.
                blob = e.content(s)[addr - s[3]:addr - s[3] + size]
                p = 0
                while p < len(blob):
                    end = blob.find(b"\0", p)
                    end = len(blob) if end < 0 else end + 1
                    pieces.append(Piece(addr + p, end - p, s[0], None, obj))
                    p = end
                continue
            title = shown[max(here)[1]] if here else None
            pieces.append(Piece(addr, size, s[0], title, obj))
        pieces.sort(key=lambda p: p.addr)
        self.pieces, self.starts = pieces, [p.addr for p in pieces]
        # The bytes between the pieces, from the addresses.
        self.padding = 0
        for n in PIECES:
            s = e.by_name[n]
            end = s[3]
            for p in pieces:
                if p.sec != n:
                    continue
                if p.addr < end:
                    raise Refusal(f"{what}: two pieces of {n} overlap")
                self.padding += p.addr - end
                end = p.addr + p.size
            if end > s[3] + s[5]:
                raise Refusal(f"{what}: a piece of {n} runs past its end")
            self.padding += s[3] + s[5] - end
        for value, sec in functions:
            if self.piece_at(value) is None:
                raise Refusal(f"{what}: the map leaves out a symbol of {sec}")
        self.anonymous = 0
        for p in pieces:
            p.own = owner_of(p.name, p.obj)
            if p.own is None and p.sec == ".text":
                raise Refusal(f"{what}: a function has neither a name nor a known object")
            self.anonymous += p.own is None
        for p in pieces:
            if p.sec == ".text" and p.own == "probe" and fold(p.name).endswith("::" + MAIN):
                main.append(p.size)
        self.main = sum(main)

    def piece_at(self, addr):
        i = bisect.bisect_right(self.starts, addr) - 1
        if i >= 0 and addr < self.pieces[i].addr + self.pieces[i].size:
            return self.pieces[i]
        return None

    def read_references(self):
        """Which piece refers to which constant, by the kept relocations. The
        linker has put the final value in place; the kinds are R_386_32,
        GOTOFF, and GOT32 through the table."""
        e = self.elf
        self.unread = collections.Counter()
        if ".rel.text" not in e.by_name:
            raise Refusal(f"{self.what}: the file with symbols keeps no relocations")
        for n in PIECES:
            r = e.by_name.get(".rel" + n)
            for o in range(r[4], r[4] + r[5], 8) if r else ():
                where, info = struct.unpack_from("<II", e.data, o)
                kind, value = info & 255, e.word(where)
                if value is None:
                    self.unread["out of its section"] += 1
                    continue
                if kind == 1:
                    target = value
                elif kind == 9:
                    target = (value + self.got) & 0xFFFFFFFF
                elif kind == 3:
                    target = e.word((value + self.got) & 0xFFFFFFFF)
                elif kind in (2, 4, 10):
                    continue  # calls, and the table's own address
                else:
                    self.unread[f"type {kind}"] += 1
                    continue
                a = self.piece_at(where)
                b = self.piece_at(target) if target is not None else None
                if a is not None and b is not None and a is not b and b.own is None:
                    b.refs.add(bisect.bisect_left(self.starts, a.addr))
        changed = True
        while changed:
            changed = False
            for p in self.pieces:
                if p.own is not None or not p.refs:
                    continue
                new = set()
                for i in p.refs:
                    q = self.pieces[i]
                    new |= {q.own} if q.own else q.owners
                if new - p.owners:
                    p.owners |= new
                    changed = True

    def read_frames(self):
        """Each function's .eh_frame record and its 8 bytes of the header."""
        s, d = self.elf.by_name[".eh_frame"], self.elf.data
        at, end, common, records = s[4], s[4] + s[5], 0, 0
        while at < end:
            size = struct.unpack_from("<I", d, at)[0]
            if size == 0:
                common, at = common + 4, at + 4
                continue
            if at + 4 + size > end:
                raise Refusal(f"{self.what}: .eh_frame has a record past its end")
            if struct.unpack_from("<I", d, at + 4)[0] == 0:
                common += size + 4
            else:
                here = s[3] + at + 8 - s[4]
                pc = (struct.unpack_from("<i", d, at + 8)[0] + here) & 0xFFFFFFFF
                p = self.piece_at(pc)
                if p is None or p.sec != ".text":
                    raise Refusal(f"{self.what}: an unwind record is no function's")
                p.frame += size + 4 + 8
                records += 1
            at += size + 4
        header = self.elf.by_name[".eh_frame_hdr"][5]
        if header != 12 + 8 * records:
            raise Refusal(f"{self.what}: .eh_frame_hdr is not 12 and 8 for each record")
        self.common = common + 12

    def make_rows(self):
        self.rows = collections.defaultdict(lambda: [0, 0, 0, 0])
        column = {".text": 0, ".rodata": 1, ".data.rel.ro": 2}
        for p in self.pieces:
            self.rows[p.owner][column[p.sec]] += p.size
            if p.frame:
                self.rows[p.owner][3] += p.frame
        self.flat = {"padding between the pieces": self.padding, "unwind records in common": self.common}
        for n, z in self.elf.counted():
            if z and n not in PIECES and n not in (".eh_frame", ".eh_frame_hdr"):
                self.flat[f"section {n}"] = z
        summed = sum(sum(v) for v in self.rows.values()) + sum(self.flat.values())
        if summed != self.total + self.size_off:
            raise Refusal(f"{self.what}: the owners sum to {summed}, the sections to {self.total + self.size_off}")

    def bytes_of(self, owner):
        return sum(self.rows[owner]) if owner in self.rows else 0

    def unattributed(self):
        return self.bytes_of("shared") + self.bytes_of("unreferenced")

    def named(self):
        """Every named function and constant: bytes by its name."""
        out = collections.Counter()
        for p in self.pieces:
            if p.name:
                out[(p.owner, HASH.sub("", p.name))] += p.size
        return out


FORMATTING = re.compile(
    r"^<?(core::fmt|alloc::fmt|core::num::imp::flt2dec|core::num::flt2dec|core::num::imp::fmt|core::num::fmt|core::num::imp::<impl core::fmt)\b"
    r"|std::io::default_write_fmt| as core::fmt::")
PANIC = re.compile(
    r"^<?(core::panicking|std::panicking|core::panic|std::panic|std::backtrace|std::backtrace_rs|std::sys::backtrace|"
    r"core::option::(unwrap|expect)_failed|core::result::unwrap_failed|core::slice::index::slice_\w*fail|"
    r"core::str::slice_error_fail|core::cell::panic_|alloc::raw_vec::(handle_error|capacity_overflow)|alloc::alloc::handle_alloc_error)")
PANIC_OWNERS = {"libunwind", "gimli", "addr2line", "object", "miniz_oxide", "rustc_demangle",
                "std for gimli", "std for addr2line", "std for rustc_demangle", "std for object"}


def machinery(p):
    if p.sec != ".text":
        return None
    if p.owner in PANIC_OWNERS:
        return "panic"
    if not p.name or object_owner(p.obj):
        return None
    name = fold(p.name)
    if PANIC.search(name):
        return "panic"
    return "formatting" if FORMATTING.search(name) else None


def group_of(owner):
    base = "std" if owner.startswith("std for ") else owner
    for title, members in GROUPS:
        if base in members:
            return title
    return None


def cell(text, limit=150):
    text = text.replace("|", "\\|")
    return "`" + (text if len(text) <= limit else text[:limit - 3] + "...") + "`"


def table(head, rows):
    print("| " + " | ".join(head) + " |")
    print("|" + " --- |" * len(head))
    for r in rows:
        print("| " + " | ".join(str(c) for c in r) + " |")
    print()


def write_owners(core, base):
    print("## The owners\n")
    print("Section bytes: code, constants, `.data.rel.ro` and unwind records")
    print("together. \"Added\" is the core probe's less the zip-xml probe's; a")
    print("row below 0 says that the zip-xml probe holds more bytes, of any of")
    print("the four kinds, under that owner than the core probe does. A standard")
    print("library function instantiated with another crate's type is in the row")
    print("\"std for\" that crate.\n")
    owners = set(core.rows) | set(base.rows)
    unknown = sorted(o for o in owners if group_of(o) is None)
    titles = [t for t, _ in GROUPS]
    rows = []
    for t in titles + ([None] if unknown else []):
        members = [o for o in owners if group_of(o) == t]
        if not members:
            continue
        c, b = sum(map(core.bytes_of, members)), sum(map(base.bytes_of, members))
        rows.append((f"**{t or 'in no group'}**", f"**{c - b}**", f"**{c}**", f"**{b}**"))
        if len(members) > 1:
            for o in sorted(members, key=lambda o: (base.bytes_of(o) - core.bytes_of(o), o)):
                c, b = core.bytes_of(o), base.bytes_of(o)
                rows.append((o, c - b, c, b))
    names = sorted(set(core.flat) | set(base.flat))
    c, b = sum(core.flat.values()), sum(base.flat.values())
    rows.append(("**no owner: padding, common records, whole sections**", f"**{c - b}**", f"**{c}**", f"**{b}**"))
    for n in names:
        c, b = core.flat.get(n, 0), base.flat.get(n, 0)
        rows.append((n, c - b, c, b))
    c, b = core.total + core.size_off, base.total + base.size_off
    rows.append(("**sum**", f"**{c - b}**", f"**{c}**", f"**{b}**"))
    table(("Owner", "Added", "Core probe", "zip-xml probe"), rows)
    print(f"Owners in no group: {', '.join(unknown) if unknown else 'none'}.\n")
    print(f"The probe's `main` is {core.main} bytes of code in the core probe and")
    print(f"{base.main} in the zip-xml probe. Code of the crates a probe calls is")
    print("inlined into it, the core's among it, and symbols cannot split it")
    print("(ruling A 3). The probes' own functions, the five largest of each:\n")
    rows = []
    for probe, title in ((core, "core probe"), (base, "zip-xml probe")):
        own = sorted(((p.size, HASH.sub("", p.name)) for p in probe.pieces if p.sec == ".text" and p.own == "probe"),
                     key=lambda x: (-x[0], x[1]))
        rows += [(title, z, cell(n)) for z, n in own[:5]]
    table(("Probe", "Code", "Function"), rows)
    print("By kind of byte, the core probe, then what it adds:\n")
    rows = []
    for o in sorted(owners, key=lambda o: (base.bytes_of(o) - core.bytes_of(o), o)):
        c, b = core.rows.get(o, [0] * 4), base.rows.get(o, [0] * 4)
        rows.append([o] + list(c) + [x - y for x, y in zip(c, b)])
    table(("Owner", "Code", "Constants", ".data.rel.ro", "Unwind", "Added code", "Added constants",
           "Added .data.rel.ro", "Added unwind"), rows)
    return unknown


def write_unattributed(core, base):
    print("## What could not be attributed\n")
    c, b = core.unattributed(), base.unattributed()
    print(f"{c} bytes of the core probe and {b} of the zip-xml probe, {c - b} added:")
    print("constants with no name that functions of several owners refer to")
    print(f"({core.bytes_of('shared')} and {base.bytes_of('shared')}), or that no reference the script")
    print(f"reads reaches ({core.bytes_of('unreferenced')} and {base.bytes_of('unreferenced')}). The largest sets of")
    print("owners that share, in the core probe:\n")
    sets = collections.Counter()
    for p in core.pieces:
        if p.owner == "shared":
            sets[tuple(sorted(p.owners))] += p.size
    table(("Bytes", "Shared by"), [(z, ", ".join(k)) for k, z in sorted(sets.items(), key=lambda x: (-x[1], x[0]))[:15]])
    unread = core.unread + base.unread
    print("Relocations of a kind the script does not follow, both probes: "
          + (", ".join(f"{k}: {v}" for k, v in sorted(unread.items())) or "none") + ".\n")


def write_core(core):
    print("## The core's own bytes\n")
    print("Functions and their unwind records; the constants are in the table")
    print("above.\n")
    modules, types, functions = (collections.defaultdict(lambda: [0, 0, 0]) for _ in range(3))
    for p in core.pieces:
        if p.own != "emend" or p.sec != ".text":
            continue
        f = family(p.name)
        path = re.search(r"emend::([\w:]+)", f)
        path = path[1].split("::") if path else ["(crate)"]
        kind = re.match(r"^<+&?(?:mut )?(emend::[\w:]+)", f)
        module = [x for x in path if x[:1].islower() or x[:1] == "_"][:1] if kind or len(path) > 1 else ["(crate root)"]
        for where, key in ((modules, (module or ["(crate root)"])[0]),
                           (types, kind[1] if kind else "functions of " + "::".join(["emend"] + path[:-1])),
                           (functions, f)):
            where[key][0] += 1
            where[key][1] += p.size
            where[key][2] += p.frame
    for title, what, limit in (("module", modules, None), ("type, the 25 largest", types, 25),
                               ("function family, closures and copies together, the 40 largest", functions, 40)):
        print(f"By {title}:\n")
        order = sorted(what.items(), key=lambda x: (-sum(x[1][1:]), x[0]))
        table(("Name", "Functions", "Code", "Unwind", "Together"),
              [(cell(k), n, c, u, c + u) for k, (n, c, u) in order[:limit]])
    print("The standard library for the core's types, by family, the 20 largest:\n")
    what = collections.defaultdict(lambda: [0, 0, 0])
    for p in core.pieces:
        if p.own == "std for emend" and p.sec == ".text":
            k = what[family(p.name)]
            k[0], k[1], k[2] = k[0] + 1, k[1] + p.size, k[2] + p.frame
    order = sorted(what.items(), key=lambda x: (-sum(x[1][1:]), x[0]))
    table(("Name", "Functions", "Code", "Unwind", "Together"), [(cell(k), n, c, u, c + u) for k, (n, c, u) in order[:20]])


def write_largest(core, base):
    print("## The 40 largest symbols the core adds\n")
    print("Functions and named constants of every owner, the probe's `main`")
    print("apart. A symbol in both probes counts by its growth.\n")
    a, b = core.named(), base.named()
    rows = []
    for k in a:
        if k[0] == "probe" and fold(k[1]).endswith("::" + MAIN):
            continue
        if a[k] > b.get(k, 0):
            rows.append((a[k] - b.get(k, 0), a[k], k[0], k[1]))
    rows.sort(key=lambda r: (-r[0], r[3]))
    table(("Added", "Core probe", "Owner", "Symbol"), [(d, z, o, cell(n)) for d, z, o, n in rows[:40]])
    print(f"The 40 together: {sum(r[0] for r in rows[:40])} bytes; every symbol that is new or grew: {sum(r[0] for r in rows)}, {len(rows)} symbols.\n")


def copies(probe):
    out = collections.defaultdict(list)
    for p in probe.pieces:
        if p.sec == ".text" and p.name and not object_owner(p.obj):
            args = []
            k = fold(p.name, args)
            out[k].append((p.size, p.frame, ", ".join(args) or "(no arguments)"))
    return out


def write_generics(core, base):
    print("## Functions held more than once\n")
    print("Two or more copies in the core probe, by what the copies add over the")
    print("zip-xml probe, code and unwind records together, the 40 largest; the")
    print("copies' arguments, largest first, at most three.\n")
    a, b = copies(core), copies(base)
    size = lambda v: sum(x[0] + x[1] for x in v)
    rows, every, extra = [], 0, 0
    for k, v in a.items():
        if len(v) < 2:
            continue
        v.sort(key=lambda x: (-x[0], x[2]))
        rows.append((size(v) - size(b.get(k, [])), len(v), size(v), len(b.get(k, [])), k, v))
        every += size(v)
        extra += size(v) - v[0][0] - v[0][1]
    rows.sort(key=lambda r: (-r[0], r[4]))
    table(("Added", "Copies", "Bytes", "Copies in zip-xml", "Function", "Arguments"),
          [(d, n, z, m, cell(k, 110), "; ".join(f"{x[0]}: {cell(x[2], 90)}" for x in v[:3])) for d, n, z, m, k, v in rows[:40]])
    print(f"{len(rows)} functions are held more than once in the core probe, {every} bytes")
    print(f"together; all but the largest copy of each are {extra}.\n")


def write_machinery(core, base):
    print("## Formatting and panic machinery\n")
    print("Code and unwind records, by the script's fixed name lists. What the")
    print("zip-xml probe holds too, no trim in the core removes.\n")
    rows, lists = [], {}
    for kind in ("formatting", "panic"):
        got = []
        for probe in (core, base):
            c = collections.Counter()
            for p in probe.pieces:
                if machinery(p) == kind:
                    c[(p.owner, family(p.name) if p.name else "(no name)")] += p.size + p.frame
            got.append(c)
        a, b = got
        rows.append((kind, sum(a.values()) - sum(b.values()), sum(a.values()), sum(b.values())))
        lists[kind] = sorted(((a[k] - b.get(k, 0), a[k], k) for k in a if a[k] > b.get(k, 0)), key=lambda r: (-r[0], r[2]))
    table(("Machinery", "Added", "Core probe", "zip-xml probe"), rows)
    for kind, rows in lists.items():
        print(f"{kind.capitalize()}, the 20 largest the core adds:\n")
        table(("Added", "Core probe", "Owner", "Function"), [(d, z, k[0], cell(k[1])) for d, z, k in rows[:20]])


def write_ladder(path, core):
    with open(path) as f:
        steps = [line.split() for line in f if line.strip()]
    if not steps or any(len(s) != 2 or not s[1].isdigit() for s in steps):
        raise Refusal("the ladder's file is not lines of a probe and its bytes")
    if int(steps[-1][1]) != core.total:
        raise Refusal(f"the ladder ends at {steps[-1][1]}, the core probe is {core.total}")
    print("## The ladder of core probes\n")
    print("Section bytes of the stripped build. The dates probe, which turns on")
    print("a feature, is not on it (ruling A 4).\n")
    rows, before = [], None
    for name, z in steps:
        rows.append((f"`{name}`", z, "" if before is None else int(z) - before))
        before = int(z)
    table(("Probe", "Section bytes", "Growth over the row above"), rows)


def main():
    ap = argparse.ArgumentParser(add_help=True)
    ap.add_argument("--core", nargs=3, required=True, metavar=("STRIPPED", "SYMBOLS", "MAP"))
    ap.add_argument("--base", nargs=3, required=True, metavar=("STRIPPED", "SYMBOLS", "MAP"))
    ap.add_argument("--ladder")
    ap.add_argument("--commit", default="not given")
    ap.add_argument("--date", default="not given")
    ap.add_argument("--units")
    o = ap.parse_args()
    core, base = Probe(*o.core, "the core probe"), Probe(*o.base, "the zip-xml probe")
    print("# Where the core's bytes go: Milestone 13\n")
    print("Written by `scripts/size-attribution.py`")
    print("(`specs/0072-core-size-attribution.md`, P1 and ruling A).\n")
    print(f"- Commit: {o.commit}")
    print(f"- Date: {o.date} (UTC)")
    print("- Target `i686-unknown-linux-musl`, profile `size`")
    print(f"- Core probe `probe-emend-format-write-xml`: {core.total} section bytes")
    print(f"- `probe-zip-xml`: {base.total} section bytes")
    print(f"- The budget, the one less the other: {core.total - base.total}")
    print(f"- The linker maps, kept outside the repository: core probe sha256")
    print(f"  {core.map_sha}, zip-xml probe sha256")
    print(f"  {base.map_sha}\n")
    print("## The build with symbols against the stripped build\n")
    findings = []
    for p in (core, base):
        if p.differ:
            findings += [f"{p.what}: {d}" for d in p.differ]
            print(f"- {p.what}: {len(p.differ)} of the sections differ; the attribution is off by {p.size_off} bytes:")
            for d in p.differ:
                print(f"  - {d}")
        else:
            print(f"- {p.what}: all {p.compared} sections equal in size and, the build id's apart, in content")
    print()
    unknown = write_owners(core, base)
    write_unattributed(core, base)
    write_core(core)
    write_largest(core, base)
    write_generics(core, base)
    write_machinery(core, base)
    if o.ladder:
        write_ladder(o.ladder, core)
    if o.units:
        with open(o.units, "w") as f:
            f.write("section bytes unwind owner name\n")
            for p in sorted(core.pieces, key=lambda p: (-p.size - p.frame, p.addr)):
                f.write(f"{p.sec} {p.size} {p.frame} {p.owner.replace(' ', '-')} {HASH.sub('', p.name) if p.name else '-'}\n")
    findings += [f"an owner in no group: {u}" for u in unknown]
    for x in findings:
        print(f"FINDING: {x}", file=sys.stderr)
    return 1 if findings else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as e:
        print(f"size-attribution: {e}", file=sys.stderr)
        sys.exit(2)
