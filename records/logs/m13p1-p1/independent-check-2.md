# Independent check 2: the corrected texts

Written 2026-12-26. Read: the three diffs and whole files in `ic2`, the
inputs of check 1, and `logged2/core.map`, `zipxml.map`, `core.symbols` and
`zipxml.symbols`. Their sha256 are the ones `run.log` gives. I ran the
committed script's own reader on these files, outside the tree.

The three diffs are exactly the differences between what I read before and
the new files. The record's first 448 lines are still the script's output.
The wrong statements D1 and D2 are corrected, and no correction brings in a
wrong number. Five loose or open points remain.

## Disagreements

**E1. LOOSE. Note, "Together 39525 without `read_part`, 46049 with it".** The
sum counts both copies of `skip_element` as gone (318 in 1a, 318 in 1b), but
one, the boxed one, must stay. So both totals are at least about 318 too
high. Without `read_part` the boxed `Stream::new` (up to 613) also comes
beside the `ZipFile` one, which the probe keeps. The note deducts these for
1a alone (5443), not in the two totals. The target is not touched.

**E2. LOOSE. Record, "A small constant in one that a single owner uses is
then counted as shared".** True, but it reads as an exception and it is the
rule. The core probe has four such sections, not only the two named: 408,
800, 352 and 260 bytes, 1820 together, all counted as shared. Following the
kept relocations constant by constant:

| Section, core probe | Bytes | Of them used by one owner only |
|---|---|---|
| `.rodata.cst8` | 408 | 392 |
| `.rodata.cst16` | 800 | 688 |
| `.rodata.cst32` | 352 | 320 |
| `.rodata.cst4` | 260 | 236 |

That is 1636 of the 1820. "An upper bound" is right.
This also settles my D3, which was an inference.

**E3. LOOSE. Note, "`cells.rs:885` writes a number below 1e-7 or from 1e21
up".** It is the magnitude that is tested, and zero is apart
(`cells.rs:881-882`). As written, -5 and 0 would be included.

**E4. OPEN, cosmetic. Two points of D10 have no answer in the texts.**
`crc32fast`, a checksum, stands under "the compressor"; and the ROADMAP's
and the spec's status lines were stale at ac2758a (planning's files).

**E5. COSMETIC. README.** It says that the record and the README were
corrected after the first check, but does not name this second check. If
this answer is committed too, the file table needs its row.

## Checked and right

Record:

- The two merged sections of 352 and 260 bytes are `.rodata.cst32` and
  `.rodata.cst4` in `core.map` (0x160, 0x104). The zip-xml probe's 360 are
  its `.rodata.cst32` (224) and `.rodata.cst4` (136).
- The rows 352 and 260 are new in the sharing table, 147 and 128 are out,
  and it shows 15. No other size differs between the three runs' tables.
- The meaning of a row below 0, and the kinds of byte in the rows `gimli`,
  `std for gimli` and `rustc_demangle` (by the table by kind).
- The name lists miss `<u64>::_fmt_inner` (401 with unwind) and
  `<u32>::_fmt_inner` (340) in the core probe; the zip-xml probe has only
  the second. So the formatting total is a lower bound in both probes, and
  in what is added. Panic helpers are missed in both probes as well.
- `replacement_from_reader` is a function. 140907 and 140894.
- The last two sections are the only ones the script did not write.

README:

- The proof files: exit 1 with two assertions FAIL, and exit 0 with 48 ok,
  as in my own run. "Before that commit" agrees with the original files'
  times, 12:14:56 and 12:14:59 against the commit's 12:15:06.
- Which findings concern which file, and that D2's sentence still stands in
  "The owners" with its correction in the last section.
- "Its answer is here verbatim" is a promise until the file is placed; its
  sha256 is a85a67590cb2724b23529c210313f0daa656014544314f2c440f09fce21be0d2.

Note:

- 39525 + 6524 = 46049; 6524 + 318 = 6842; 6374 - 318 - 613 = 5443;
  1294 + 987 = 2281.
- 1b: the relocations of `core.symbols` show the probe's `main` calling
  `Stream<ZipFile>::next` and `::new` itself, so the copy stays unless
  `read_part` changes. `read_part` is at `package.rs:6376`. `skip_element`'s
  `ZipFile` copy has two callers, `write_to` and the worksheet rewriter, both
  the core's, so the 318 can go.
- 1a: the `&[u8]` copy of the stream is called only from the `&[u8]` copies
  of the rewriter and of `skip_element` (its only other references are from
  a jump table of 68 bytes into the function itself). So it goes with 1a.
- The exponential form: both functions are referred to only by
  `<f64 as UpperExp>::fmt`, and that only by `emend::cells::number_text`. The
  note's "pulls in" is proved.
- `write_to`, `Core::read`, the rewriter's copies and `remove_sheet` are the
  core's five largest functions.

## My first answer, finding by finding

D1, D2, D3, D5, D6, D7, D8 and D9 are answered. D4 is answered for 1a alone
(E1). D10 is answered but for the two points in E4.

## Not checked

That no candidate was tried, what a build would give, and whether boxing
inside `read_part` counts as a change to the public API: the note rightly
leaves that to planning.
