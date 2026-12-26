# specs/0072 P1 design note

Written 2026-12-26 by the implementing session at HEAD 92f0e64, outside
the tree. No file of the repository changed. Trial builds and a throwaway
prototype ran under <phase>/trial (<phase> is
<home>/.cache/emend-build/m13p1-p1). Every figure below marked TRIAL is
from there; it is evidence for the method, not a record.

## 1. The builds

1. The stripped build is the budget's own command, unchanged:
   `cargo build --locked -p size-probe --bin <probe> --features <set>
   --profile size --target i686-unknown-linux-musl`, with
   `probe-emend-format-write-xml` on `emend,xml` and `probe-zip-xml` on
   `xml`. TRIAL: 989576 and 533216, budget 456360.
2. The build with symbols is `cargo rustc` with the same arguments and,
   after `--`:
   `-C strip=none -C link-arg=-Wl,--emit-relocs -C link-arg=-Wl,-Map=<file>`.
   These reach the last compile alone. No manifest, no environment
   variable and no profile changes.
3. TRIAL: with these arguments every section I compared (.text, .rodata,
   .data.rel.ro, .eh_frame, .eh_frame_hdr, .gcc_except_table, .got, .data)
   has the stripped build's bytes, in both probes. Only
   .note.gnu.build-id differs, at the same size. So the attribution is of
   the measured program itself, not of a near copy.
4. Rejected: `CARGO_PROFILE_SIZE_STRIP=false`. The sizes agree but the
   contents of .text, .rodata and .eh_frame do not.
5. The script compares every allocated section by size and by content,
   build id apart. A size difference is printed with its amount, as
   measurement item 1 asks; a content difference is a FINDING.

## 2. What is read

The symbol table alone does not reach the read-only data: rustc's
constants are anonymous (`.Lanon`), and have no symbol in the linked file.
Three sources together do:

- the ELF file: sections, symbols, relocations, the unwind table. The
  script parses it itself with `struct`.
- the linker's map: each input section with its address, size and object,
  the anonymous constants among them (TRIAL: 845 in the core probe).
- the kept relocations: which function refers to which constant.

Names are demangled by `c++filt`, of the same binutils as the `size` the
budget is measured with; it reads Rust's v0 names. The crate hashes in
brackets are removed. ASK 1.

## 3. Owners

Each input section in .text is one function. Its owner:

1. By object: `libunwind.a` is libunwind; `libc.a` and the crt files are
   musl; compiler_builtins is itself. libunwind, musl and
   compiler_builtins are shown apart and also summed with the standard
   library.
2. Else by name: the crate of the implementing type, its generic
   arguments left out; if that is the standard library, the crate of the
   trait; if both are, the function is the standard library's.
3. A standard library function instantiated with another crate's type is
   its own row, "std for <crate>". Spec item 2 gives one owner per symbol;
   this keeps it one and shows what the core causes in std. TRIAL: "std
   for emend" is 50876 bytes. ASK 2.
4. The compressor is `flate2`, `zlib_rs`, `miniz_oxide` and `crc32fast`,
   each a row, with their sum.
5. The probe's `main` is a row of its own, "probe". TRIAL: it is 32850
   bytes of .text in the core probe, the largest symbol of all, because
   core functions are inlined into it. Symbols cannot split it. ASK 3.

Within the core: by module (from the name), then by type, then by function
family (generic arguments and closures folded into the function).

## 4. Read-only data, unwind tables, the rest

1. A named constant goes to its name's owner. An anonymous one goes to the
   owner of the functions that refer to it, followed through constants
   that refer to constants (vtables, panic locations). One owner: it is
   that owner's. Several: "shared". None: "unreferenced".
2. The linker merges string constants into one input section (TRIAL: 15617
   bytes in the core probe). The script splits it at each NUL and treats
   each string alone.
3. .data.rel.ro goes the same way.
4. .eh_frame: each function's record, with its 8 bytes of .eh_frame_hdr,
   goes to the function's owner. The common records are a row.
5. .gcc_except_table, padding between functions, .bss, .got and the small
   sections are rows of their own.
6. "Could not attribute" in the record is shared plus unreferenced, stated
   in bytes and, for shared, with the owners that share.

TRIAL of the whole method, in section bytes, core probe less zip-xml
probe:

| Owner | Added | Core probe | zip-xml probe |
|---|---|---|---|
| emend | 233062 | 233062 | 0 |
| std | 83686 | 224268 | 140582 |
| std for emend | 50876 | 50876 | 0 |
| zip | 41835 | 47725 | 5890 |
| zlib_rs | 29714 | 47978 | 18264 |
| quick_xml | 14573 | 16991 | 2418 |
| flate2 | 7816 | 7816 | 0 |
| shared | 7685 | 14195 | 6510 |
| unreferenced | 128 | 281 | 153 |
| probe | -5777 | 37897 | 43674 |
| std for zip | -11996 | 6266 | 18262 |

The rows not shown are between -373 and 1519 each. All rows sum to 456360.
A row can be negative: the zip-xml probe inlines `zip` into its own
`main`, and the core probe calls it elsewhere. The record says so.

The prototype gives the padding row as the remainder, so its sum is true
by construction. The script will instead measure each gap from the
addresses, and check the sum against the section bytes.

## 5. The lists (measurement item 4)

1. The 40 largest: symbols matched between the probes by demangled name
   without hashes; one in both counts by its growth. `main` is listed as
   the probe's, outside the 40.
2. Generics: names folded as in section 3; each family with two or more
   copies gives the count, the bytes together and each copy's type. TRIAL,
   .text of the core probe: `rewrite_worksheet_from` 2 copies, 26556;
   `xml::Stream::next` 3 copies, 16026; `ptr::drop_glue` 176 copies, 13366.
3. Formatting and panic machinery: fixed name lists in the script
   (`core::fmt`, `core::num` float and integer formatting, `alloc::fmt`;
   `core::panicking`, `std::panicking`, the backtrace crates, unwinding),
   each with what the core adds over the zip-xml probe. What both probes
   carry is shown as such: no trim in the core removes it.
4. The ladder is eleven probes on `emend` or `emend,xml`: copy, edit,
   edit-xml, package, cells, cells-write, styles-write, formulas-write,
   sheets-write, fullstyles-write, format-write. The dates probe stands
   between two of them in the size record but turns on a feature, so it is
   left out. ASK 4.

## 6. The script and its test

- `scripts/size-attribution.py`: takes the stripped and the symbol file
  and the map of each probe, and the ladder's figures; writes the record's
  tables. It starts no build. Python 3 standard library only.
- It prints crate, module and object base names, never a path, so the map
  (which holds home paths) stays outside the tree. The record gives the
  map's sha256.
- `scripts/size-attribution-test.py`, in the form of
  `scripts/compare-record-test.py`: builds small fictional ELF files and
  maps in a temporary directory, no compiler needed. It asserts: each owner
  rule; an anonymous constant with one, several and no referrers; a
  constant reached through a vtable; the string split; a frame record
  given to its function; the sum with padding; a negative row; the generic
  fold. Then the refusals: a file that is not 32-bit ELF, a map that is
  not this file's, a missing section, a sum that does not close.
- `scripts/check.sh` runs no script test of this kind today, so the gate
  stays as it is and the driver runs the test. ASK 5.

## 7. The dry run

The driver stays outside the tree until the record. Lanes side by side,
each with its own target directory: the gate on both targets; the privacy
scan; the two probes, stripped and with symbols; the ladder, five builds
at a time. TRIAL: four probe builds side by side took 18 s and ten ladder
builds, five at a time, 40 s.

Checks: tree clean, HEAD named, toolchain as pinned; the budget reads
456360; the sections equal by size and content; each owner table sums to
its probe's section bytes and the differences to the budget; no gap or
padding below 0; every .text input section has an owner; the ladder's last
step is the core probe's figure; `crates/emend/src` unchanged against
a887013; no home path in any output; the script's test passes; the gate
passes.

Controls, each planted in a copy and each required to be caught: one byte
changed in .text of the symbol file; one map line removed; a map of the
other probe; a function renamed to an unknown crate; a budget one byte
off; a planted home path. Each planted value is derived from the real one
and checked to differ from it first.

## 8. After the logged run

The trim candidates' note (measurement item 6), outside the tree. Its
estimates are from the record's tables, and it says where inlining makes
an estimate unsure: removing one copy of a function can move code into its
callers.

## ASK

1. Spec item 5 says "reading the symbol table". I would also read the
   linker's map and kept relocations, and call `c++filt`. Both flags leave
   every compared section's bytes as they were. Without them the anonymous
   constants cannot be attributed. Accept?
2. The "std for <crate>" rows, as one owner per symbol. Accept?
3. The probe's `main` as its own row, not split. A further build with line
   tables could split it by inlined function, but its code would first
   have to be shown equal; I have not tried it. I would leave it out of P1
   and state the 32850. Accept?
4. The ladder without the dates probe. Accept?
5. The script's test run by the driver and not added to the gate. Accept?
