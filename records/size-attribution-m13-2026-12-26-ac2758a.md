# Where the core's bytes go: Milestone 13 part 1

Written by `scripts/size-attribution.py`
(`specs/0072-core-size-attribution.md`, P1 and ruling A).

- Commit: ac2758a67d4631eb7446bf8c5c9e0fa0e9a868be
- Date: 2026-12-26 (UTC)
- Target `i686-unknown-linux-musl`, profile `size`
- Core probe `probe-emend-format-write-xml`: 989576 section bytes
- `probe-zip-xml`: 533216 section bytes
- The budget, the one less the other: 456360
- The linker maps, kept outside the repository: core probe sha256
  7ac0266a391a50f8c844c5bbd5b3f3b6f62fac6f7802e22f54abdf540e1b92bb, zip-xml probe sha256
  14722955ba99d0302047363d8a65cd6e7af32aa3d359fbc395dcd5f800a36a61

## The build with symbols against the stripped build

- the core probe: all 16 sections equal in size and, the build id's apart, in content
- the zip-xml probe: all 16 sections equal in size and, the build id's apart, in content

## The owners

Section bytes: code, constants, `.data.rel.ro` and unwind records
together. "Added" is the core probe's less the zip-xml probe's; a
row below 0 is code the zip-xml probe holds under another owner. A
standard library function instantiated with another crate's type is
in the row "std for" that crate.

| Owner | Added | Core probe | zip-xml probe |
| --- | --- | --- | --- |
| **the core** | **233054** | **233054** | **0** |
| **zip** | **41835** | **47725** | **5890** |
| **quick-xml** | **14573** | **16991** | **2418** |
| **the compressor** | **37530** | **77856** | **40326** |
| zlib_rs | 29714 | 47978 | 18264 |
| flate2 | 7816 | 7816 | 0 |
| crc32fast | 0 | 22062 | 22062 |
| **the standard library** | **123325** | **539737** | **416412** |
| std | 83434 | 222113 | 138679 |
| std for emend | 50876 | 50876 | 0 |
| std for flate2 | 948 | 948 | 0 |
| std for zlib_rs | 556 | 698 | 142 |
| std for indexmap | 186 | 287 | 101 |
| musl | 85 | 34781 | 34696 |
| std for probe | 76 | 76 | 0 |
| std for addr2line | 22 | 43425 | 43403 |
| __rustc | 0 | 984 | 984 |
| addr2line | 0 | 14876 | 14876 |
| compiler_builtins | 0 | 653 | 653 |
| libunwind | 0 | 72019 | 72019 |
| miniz_oxide | 0 | 11105 | 11105 |
| object | 0 | 365 | 365 |
| std for memchr | 0 | 81 | 81 |
| std for rustc_demangle | 0 | 914 | 914 |
| std_detect | 0 | 1798 | 1798 |
| rustc_demangle | -9 | 22445 | 22454 |
| std for gimli | -128 | 9319 | 9447 |
| std for quick_xml | -352 | 1605 | 1957 |
| gimli | -373 | 44103 | 44476 |
| std for zip | -11996 | 6266 | 18262 |
| **the probe** | **-5777** | **37897** | **43674** |
| **what is left: other crates** | **3242** | **10260** | **7018** |
| hashbrown | 1519 | 3431 | 1912 |
| indexmap | 997 | 997 | 0 |
| memchr | 819 | 5832 | 5013 |
| equivalent | -93 | 0 | 93 |
| **what is left: not attributed** | **8065** | **14947** | **6882** |
| shared | 7937 | 14807 | 6870 |
| unreferenced | 128 | 140 | 12 |
| **no owner: padding, common records, whole sections** | **513** | **11109** | **10596** |
| padding between the pieces | 485 | 3494 | 3009 |
| section .bss | 32 | 2208 | 2176 |
| section .comment | 0 | 89 | 89 |
| section .data | 0 | 1620 | 1620 |
| section .fini | 0 | 7 | 7 |
| section .fini_array | 0 | 4 | 4 |
| section .gcc_except_table | -4 | 3448 | 3452 |
| section .got | 0 | 84 | 84 |
| section .init | 0 | 7 | 7 |
| section .init_array | 0 | 4 | 4 |
| section .note.gnu.build-id | 0 | 36 | 36 |
| section .tbss | 0 | 36 | 36 |
| unwind records in common | 0 | 72 | 72 |
| **sum** | **456360** | **989576** | **533216** |

Owners in no group: none.

The probe's `main` is 32850 bytes of code in the core probe and
1730 in the zip-xml probe. Code of the crates a probe calls is
inlined into it, the core's among it, and symbols cannot split it
(ruling A 3). The probes' own functions, the five largest of each:

| Probe | Code | Function |
| --- | --- | --- |
| core probe | 32850 | `probe_emend_format_write_xml::main` |
| core probe | 370 | `probe_emend_format_write_xml::full_style` |
| core probe | 74 | `probe_emend_format_write_xml::style` |
| core probe | 68 | `<probe_emend_format_write_xml::bytes::{closure#0} as core::ops::function::FnOnce<(&mut dyn std::io::Write,)>>::call_once::{shim:vtable#0}` |
| zip-xml probe | 37527 | `probe_zip_xml::run` |
| zip-xml probe | 1730 | `probe_zip_xml::main` |

By kind of byte, the core probe, then what it adds:

| Owner | Code | Constants | .data.rel.ro | Unwind | Added code | Added constants | Added .data.rel.ro | Added unwind |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| emend | 209839 | 9503 | 4928 | 8784 | 209839 | 9503 | 4928 | 8784 |
| std | 156910 | 29475 | 3996 | 31732 | 51345 | 17089 | 1268 | 13732 |
| std for emend | 38529 | 447 | 176 | 11724 | 38529 | 447 | 176 | 11724 |
| zip | 38410 | 4515 | 1424 | 3376 | 34401 | 3362 | 1280 | 2792 |
| zlib_rs | 29086 | 12692 | 3084 | 3116 | 22623 | 2663 | 2264 | 2164 |
| quick_xml | 13462 | 745 | 960 | 1824 | 11682 | 543 | 912 | 1436 |
| shared | 0 | 11095 | 3712 | 0 | 0 | 4549 | 3388 | 0 |
| flate2 | 6036 | 704 | 368 | 708 | 6036 | 704 | 368 | 708 |
| hashbrown | 2625 | 158 | 48 | 600 | 1232 | 39 | 16 | 232 |
| indexmap | 865 | 0 | 32 | 100 | 865 | 0 | 32 | 100 |
| std for flate2 | 568 | 0 | 60 | 320 | 568 | 0 | 60 | 320 |
| memchr | 4720 | 0 | 256 | 856 | 679 | 0 | 0 | 140 |
| std for zlib_rs | 330 | 76 | 32 | 260 | 256 | 76 | 0 | 224 |
| std for indexmap | 195 | 0 | 0 | 92 | 138 | 0 | 0 | 48 |
| unreferenced | 0 | 128 | 12 | 0 | 0 | 128 | 0 | 0 |
| musl | 30897 | 3808 | 4 | 72 | 85 | 0 | 0 | 0 |
| std for probe | 36 | 0 | 0 | 40 | 36 | 0 | 0 | 40 |
| std for addr2line | 40184 | 461 | 64 | 2716 | 6 | 0 | 16 | 0 |
| __rustc | 533 | 79 | 16 | 356 | 0 | 0 | 0 | 0 |
| addr2line | 13296 | 1020 | 96 | 464 | 0 | 0 | 0 | 0 |
| compiler_builtins | 601 | 0 | 0 | 52 | 0 | 0 | 0 | 0 |
| crc32fast | 4771 | 16587 | 176 | 528 | 0 | 0 | 0 | 0 |
| libunwind | 59811 | 9260 | 68 | 2880 | 0 | 0 | 0 | 0 |
| miniz_oxide | 9579 | 726 | 592 | 208 | 0 | 0 | 0 | 0 |
| object | 313 | 0 | 0 | 52 | 0 | 0 | 0 | 0 |
| std for memchr | 41 | 0 | 0 | 40 | 0 | 0 | 0 | 0 |
| std for rustc_demangle | 694 | 120 | 48 | 52 | 0 | 0 | 0 | 0 |
| std_detect | 1670 | 36 | 0 | 92 | 0 | 0 | 0 | 0 |
| rustc_demangle | 19174 | 715 | 760 | 1796 | 0 | -9 | 0 | 0 |
| equivalent | 0 | 0 | 0 | 0 | -53 | 0 | 0 | -40 |
| std for gimli | 8023 | 0 | 0 | 1296 | 0 | -96 | -32 | 0 |
| std for quick_xml | 1073 | 96 | 0 | 436 | -628 | 32 | 0 | 244 |
| gimli | 38624 | 4035 | 64 | 1380 | 0 | -277 | -96 | 0 |
| probe | 33362 | 4099 | 244 | 192 | -5895 | 1146 | -1108 | 80 |
| std for zip | 4190 | 208 | 76 | 1792 | -11584 | -876 | -628 | 1092 |

## What could not be attributed

14947 bytes of the core probe and 6882 of the zip-xml probe, 8065 added:
constants with no name that functions of several owners refer to
(14807 and 6870), or that no reference the script
reads reaches (140 and 12). The largest sets of
owners that share, in the core probe:

| Bytes | Shared by |
| --- | --- |
| 5419 | zip, zlib_rs |
| 1244 | flate2, zip, zlib_rs |
| 1151 | emend, probe |
| 800 | crc32fast, emend, hashbrown, musl, quick_xml, rustc_demangle, std, std for emend, zip, zlib_rs |
| 408 | crc32fast, emend, gimli, rustc_demangle, std, std for emend, zlib_rs |
| 407 | probe, quick_xml |
| 399 | flate2, zlib_rs |
| 373 | emend, gimli, std, std for emend |
| 352 | emend, miniz_oxide, probe, std, std for emend, zip, zlib_rs |
| 260 | emend, flate2, memchr, musl, probe, quick_xml, rustc_demangle, std, std for zip, std for zlib_rs, zlib_rs |
| 229 | std, zlib_rs |
| 223 | emend, probe, quick_xml |
| 201 | flate2, zip |
| 182 | rustc_demangle, std |
| 165 | probe, std |

Relocations of a kind the script does not follow, both probes: type 17: 38.

## The core's own bytes

Functions and their unwind records; the constants are in the table
above.

By module:

| Name | Functions | Code | Unwind | Together |
| --- | --- | --- | --- | --- |
| `package` | 107 | 131456 | 5212 | 136668 |
| `archive` | 25 | 43992 | 1180 | 45172 |
| `xml` | 11 | 18010 | 544 | 18554 |
| `cells` | 14 | 10293 | 664 | 10957 |
| `styles` | 25 | 6088 | 1184 | 7272 |

By type, the 25 largest:

| Name | Functions | Code | Unwind | Together |
| --- | --- | --- | --- | --- |
| `emend::package::Parts` | 28 | 73746 | 1372 | 75118 |
| `functions of emend::package` | 47 | 46491 | 2296 | 48787 |
| `emend::archive::Core` | 7 | 35647 | 340 | 35987 |
| `emend::xml::Stream` | 4 | 16591 | 204 | 16795 |
| `functions of emend::archive` | 9 | 6468 | 412 | 6880 |
| `emend::cells::Walk` | 1 | 6533 | 52 | 6585 |
| `emend::package::Recorded` | 8 | 4952 | 392 | 5344 |
| `functions of emend::styles` | 6 | 3639 | 300 | 3939 |
| `emend::package::Package` | 10 | 3162 | 488 | 3650 |
| `emend::package::Pending` | 4 | 1728 | 196 | 1924 |
| `functions of emend::cells` | 6 | 1456 | 292 | 1748 |
| `emend::xml::Scope` | 6 | 1321 | 292 | 1613 |
| `emend::cells::Value` | 1 | 1557 | 48 | 1605 |
| `emend::styles::elements::Composed` | 9 | 1169 | 420 | 1589 |
| `emend::package::Relationships` | 3 | 772 | 144 | 916 |
| `emend::archive::TempFile` | 1 | 790 | 56 | 846 |
| `emend::styles::Styles` | 5 | 435 | 224 | 659 |
| `emend::cells::CellRef` | 2 | 440 | 96 | 536 |
| `emend::cells::Area` | 4 | 307 | 176 | 483 |
| `emend::archive::replacement_from_reader` | 2 | 319 | 100 | 419 |
| `emend::styles::NewXf` | 1 | 325 | 48 | 373 |
| `emend::archive::Error` | 1 | 320 | 44 | 364 |
| `emend::styles::elements::Font` | 1 | 221 | 52 | 273 |
| `emend::package::CellEdit` | 2 | 158 | 92 | 250 |
| `emend::archive::Edits` | 2 | 150 | 92 | 242 |

By function family, closures and copies together, the 40 largest:

| Name | Functions | Code | Unwind | Together |
| --- | --- | --- | --- | --- |
| `emend::package::rewrite_worksheet_from` | 2 | 26556 | 112 | 26668 |
| `<emend::package::Parts>::write_to` | 3 | 24960 | 148 | 25108 |
| `<emend::archive::Core>::read` | 1 | 16327 | 52 | 16379 |
| `<emend::xml::Stream>::next` | 3 | 16026 | 156 | 16182 |
| `<emend::package::Parts>::remove_sheet` | 1 | 12089 | 52 | 12141 |
| `<emend::archive::Core>::write_all_parts` | 1 | 10637 | 52 | 10689 |
| `<emend::archive::Core>::open` | 2 | 8416 | 92 | 8508 |
| `<emend::package::Parts>::prepared_style` | 2 | 8033 | 92 | 8125 |
| `<emend::cells::Walk>::next` | 1 | 6533 | 52 | 6585 |
| `emend::archive::compress_replacement` | 1 | 5526 | 52 | 5578 |
| `<emend::package::Parts>::styles` | 1 | 5525 | 52 | 5577 |
| `<emend::package::Parts>::workbook` | 1 | 5001 | 52 | 5053 |
| `<emend::package::Parts>::validate` | 2 | 4680 | 100 | 4780 |
| `<emend::package::Parts>::add_style` | 1 | 3031 | 52 | 3083 |
| `<emend::package::Recorded>::sheet_work` | 3 | 2922 | 148 | 3070 |
| `emend::package::rewrite_part` | 1 | 2272 | 52 | 2324 |
| `<emend::package::Parts>::relationships` | 1 | 2146 | 52 | 2198 |
| `emend::package::cols_content` | 2 | 1886 | 100 | 1986 |
| `<emend::package::Parts>::content_types` | 1 | 1754 | 52 | 1806 |
| `emend::package::rewrite_styles` | 1 | 1726 | 52 | 1778 |
| `<emend::cells::Value>::element` | 1 | 1557 | 48 | 1605 |
| `<emend::package::Parts>::record_style` | 1 | 1435 | 48 | 1483 |
| `<emend::package::Package>::open` | 2 | 1381 | 96 | 1477 |
| `emend::package::created_element` | 1 | 1264 | 48 | 1312 |
| `<emend::package::Parts>::projected` | 1 | 1191 | 52 | 1243 |
| `emend::package::write_sheets` | 1 | 1113 | 48 | 1161 |
| `emend::styles::plain_xf` | 2 | 1056 | 100 | 1156 |
| `<emend::package::Parts>::reachable` | 1 | 1042 | 52 | 1094 |
| `<emend::package::Pending>::write_rows` | 1 | 957 | 48 | 1005 |
| `emend::package::merges_element` | 1 | 951 | 48 | 999 |
| `emend::styles::consume_subtree` | 1 | 938 | 48 | 986 |
| `<emend::package::Package>::cells` | 1 | 858 | 48 | 906 |
| `emend::package::line_formatted` | 1 | 846 | 48 | 894 |
| `emend::styles::read_xf` | 1 | 814 | 52 | 866 |
| `emend::package::formula_tag` | 1 | 815 | 48 | 863 |
| `<emend::archive::TempFile>::new` | 1 | 790 | 56 | 846 |
| `emend::package::cell_tag` | 1 | 760 | 52 | 812 |
| `<emend::package::Recorded>::cell_parts` | 1 | 729 | 48 | 777 |
| `<emend::package::Parts>::add_relationship` | 1 | 699 | 48 | 747 |
| `<emend::package::Recorded>::cell_edits_of` | 1 | 654 | 52 | 706 |

The standard library for the core's types, by family, the 20 largest:

| Name | Functions | Code | Unwind | Together |
| --- | --- | --- | --- | --- |
| `core::ptr::drop_glue` | 80 | 5276 | 3628 | 8904 |
| `core::slice::sort::stable::quicksort::quicksort` | 4 | 5116 | 196 | 5312 |
| `core::slice::sort::stable::drift::sort` | 3 | 3870 | 152 | 4022 |
| `core::slice::sort::unstable::quicksort::quicksort` | 1 | 2952 | 52 | 3004 |
| `<core::iter::adapters::flatten::FlatMap as core::iter::traits::iterator::Iterator>::next` | 8 | 1598 | 392 | 1990 |
| `<alloc::collections::btree::map::entry::Entry>::or_default` | 1 | 1824 | 52 | 1876 |
| `<alloc::vec::Vec as core::ops::drop::Drop>::drop` | 18 | 1054 | 796 | 1850 |
| `<alloc::raw_vec::RawVec>::grow_one` | 15 | 813 | 660 | 1473 |
| `<std::io::buffered::bufreader::BufReader as std::io::BufRead>::fill_buf` | 3 | 1049 | 156 | 1205 |
| `core::slice::sort::shared::smallsort::bidirectional_merge` | 3 | 998 | 156 | 1154 |
| `<core::iter::adapters::GenericShunt as core::iter::traits::iterator::Iterator>::next` | 2 | 1040 | 96 | 1136 |
| `<alloc::raw_vec::RawVec as core::ops::drop::Drop>::drop` | 15 | 529 | 600 | 1129 |
| `core::slice::sort::shared::pivot::median3_rec` | 4 | 833 | 192 | 1025 |
| `<alloc::collections::btree::node::Handle>::insert_fit` | 4 | 801 | 192 | 993 |
| `<alloc::vec::Vec>::push` | 7 | 558 | 324 | 882 |
| `core::slice::sort::shared::smallsort::sort4_stable` | 3 | 673 | 144 | 817 |
| `<alloc::collections::btree::map::IntoIter>::dying_next` | 2 | 620 | 104 | 724 |
| `<core::iter::adapters::map::Map as core::iter::traits::iterator::Iterator>::next` | 4 | 523 | 196 | 719 |
| `core::slice::sort::stable::driftsort_main` | 3 | 556 | 144 | 700 |
| `<core::iter::adapters::filter_map::FilterMap as core::iter::traits::iterator::Iterator>::next` | 2 | 510 | 100 | 610 |

## The 40 largest symbols the core adds

Functions and named constants of every owner, the probe's `main`
apart. A symbol in both probes counts by its growth.

| Added | Core probe | Owner | Symbol |
| --- | --- | --- | --- |
| 24653 | 24653 | emend | `<emend::package::Parts>::write_to` |
| 16327 | 16327 | emend | `<emend::archive::Core>::read` |
| 13312 | 13312 | emend | `emend::package::rewrite_worksheet_from::<zip::read::ZipFile<alloc::boxed::Box<dyn emend::archive::ReadSeek>>>` |
| 13282 | 13282 | zip | `<zip::compression::Decompressor<std::io::buffered::bufreader::BufReader<zip::read::readers::CryptoReader<alloc::boxed::Box<dyn emend::archive::Read...` |
| 13244 | 13244 | emend | `emend::package::rewrite_worksheet_from::<&[u8]>` |
| 12089 | 12089 | emend | `<emend::package::Parts>::remove_sheet` |
| 10637 | 10637 | emend | `<emend::archive::Core>::write_all_parts` |
| 10416 | 10416 | std | `core::num::imp::dec2flt::table::POWER_OF_FIVE_128` |
| 8364 | 8364 | emend | `<emend::archive::Core>::open` |
| 7988 | 7988 | emend | `<emend::package::Parts>::prepared_style` |
| 6533 | 6533 | emend | `<emend::cells::Walk>::next` |
| 5526 | 5526 | emend | `emend::archive::compress_replacement` |
| 5525 | 5525 | emend | `<emend::package::Parts>::styles` |
| 5516 | 5516 | emend | `<emend::xml::Stream<zip::read::ZipFile<alloc::boxed::Box<dyn emend::archive::ReadSeek>>>>::next` |
| 5491 | 5491 | zlib_rs | `zlib_rs::deflate::flush_block_only` |
| 5255 | 5255 | emend | `<emend::xml::Stream<&[u8]>>::next` |
| 5255 | 5255 | emend | `<emend::xml::Stream<alloc::boxed::Box<dyn std::io::Read>>>::next` |
| 5001 | 5001 | emend | `<emend::package::Parts>::workbook` |
| 4600 | 4600 | emend | `<emend::package::Parts>::validate` |
| 4327 | 4327 | zip | `zip::read::parse_single_extra_field::<core::io::cursor::Cursor<&[u8]>>` |
| 4295 | 4295 | flate2 | `<flate2::mem::Compress as flate2::zio::Ops>::run_vec` |
| 3936 | 3936 | std | `<f64 as core::str::traits::FromStr>::from_str` |
| 3511 | 3511 | zip | `<zip::write::zip_writer::ZipWriter<std::fs::File>>::write_central_and_footer` |
| 3137 | 3137 | std | `core::num::imp::flt2dec::strategy::dragon::format_shortest` |
| 3031 | 3031 | emend | `<emend::package::Parts>::add_style` |
| 2952 | 2952 | std for emend | `core::slice::sort::unstable::quicksort::quicksort::<usize, <[usize]>::sort_unstable_by<emend::archive::refuse_duplicate_names::{closure#0}>::{closu...` |
| 2728 | 2728 | std | `core::num::imp::flt2dec::strategy::dragon::format_exact` |
| 2617 | 2617 | zlib_rs | `zlib_rs::deflate::algorithm::slow::deflate_slow` |
| 2506 | 2506 | std | `core::num::imp::flt2dec::strategy::grisu::format_shortest_opt` |
| 2372 | 2372 | zlib_rs | `zlib_rs::deflate::algorithm::medium::deflate_medium` |
| 2310 | 2310 | emend | `<emend::package::Recorded>::sheet_work::{closure#0}` |
| 2272 | 2272 | emend | `emend::package::rewrite_part` |
| 2146 | 2146 | emend | `<emend::package::Parts>::relationships` |
| 2026 | 2026 | std | `core::slice::sort::stable::quicksort::quicksort::<alloc::vec::Vec<u8>, <alloc::vec::Vec<u8> as core::cmp::PartialOrd>::lt>` |
| 1982 | 1982 | quick_xml | `<quick_xml::parser::dtd::DtdParser>::feed` |
| 1885 | 1885 | zip | `<zip::write::zip_writer::ZipWriter<std::fs::File>>::finish_file` |
| 1824 | 1824 | std for emend | `<alloc::collections::btree::map::entry::Entry<emend::cells::CellRef, emend::package::CellEdit>>::or_default` |
| 1754 | 1754 | emend | `<emend::package::Parts>::content_types` |
| 1726 | 1726 | emend | `emend::package::rewrite_styles::{closure#0}` |
| 1712 | 1712 | std for emend | `core::slice::sort::stable::quicksort::quicksort::<usize, <[usize]>::sort_by_key<u64, <emend::archive::Core>::open::{closure#1}>::{closure#0}>` |

The 40 together: 234063 bytes; every symbol that is new or grew: 399754, 968 symbols.

## Functions held more than once

Two or more copies in the core probe, by what the copies add over the
zip-xml probe, code and unwind records together, the 40 largest; the
copies' arguments, largest first, at most three.

| Added | Copies | Bytes | Copies in zip-xml | Function | Arguments |
| --- | --- | --- | --- | --- | --- |
| 26668 | 2 | 26668 | 0 | `emend::package::rewrite_worksheet_from` | 13312: `zip::read::ZipFile<alloc::boxed::Box<dyn emend::archive::ReadSeek>>`; 13244: `&[u8]` |
| 16182 | 3 | 16182 | 0 | `<emend::xml::Stream>::next` | 5516: `zip::read::ZipFile<alloc::boxed::Box<dyn emend::archive::ReadSeek>>`; 5255: `&[u8]`; 5255: `alloc::boxed::Box<dyn std::io::Read>` |
| 11603 | 181 | 21941 | 64 | `core::ptr::drop_glue` | 515: `gimli::read::abbrev::Abbreviations`; 431: `emend::package::Recorded`; 239: `(usize, std::backtrace_rs::symbolize::gimli::Mapping)` |
| 7312 | 9 | 21327 | 5 | `core::slice::sort::stable::quicksort::quicksort` | 3035: `addr2line::unit::UnitRange, <[addr2line::unit::UnitRange]>::sort_by_key<u64, <addr2line...`; 2831: `addr2line::line::LineSequence, <[addr2line::line::LineSequence]>::sort_by_key<u64, <add...`; 2706: `addr2line::function::FunctionAddress, <[addr2line::function::FunctionAddress]>::sort_by...` |
| 5533 | 9 | 13342 | 5 | `core::slice::sort::stable::drift::sort` | 1679: `addr2line::function::InlinedFunctionAddress, <[addr2line::function::InlinedFunctionAddr...`; 1555: `addr2line::unit::UnitRange, <[addr2line::unit::UnitRange]>::sort_by_key<u64, <addr2line...`; 1513: `addr2line::line::LineSequence, <[addr2line::line::LineSequence]>::sort_by_key<u64, <add...` |
| 3004 | 2 | 6237 | 1 | `core::slice::sort::unstable::quicksort::quicksort` | 3153: `std::backtrace_rs::symbolize::gimli::elf::ParsedSym, <[std::backtrace_rs::symbolize::gi...`; 2952: `usize, <[usize]>::sort_unstable_by<emend::archive::refuse_duplicate_names::{closure#0}>...` |
| 2430 | 4 | 2430 | 0 | `std::io::default_read_to_end` | 626: `&std::fs::File`; 536: `zip::compression::Decompressor<std::io::buffered::bufreader::BufReader<zip::read::reade...`; 536: `zip::zipcrypto::ZipCryptoReaderValid<core::io::util::Take<&mut alloc::boxed::Box<dyn em...` |
| 2338 | 23 | 2338 | 0 | `<alloc::vec::Vec as core::ops::drop::Drop>::drop` | 78: `emend::archive::Entry`; 72: `emend::package::NamedAddition`; 70: `(emend::styles::elements::Fill, emend::styles::elements::Composed)` |
| 1990 | 8 | 1990 | 0 | `<core::iter::adapters::flatten::FlatMap as core::iter::traits::iterator::Iterator>::next` | 384: `core::iter::adapters::zip::Zip<core::ops::range::RangeFrom<u64>, core::slice::iter::Ite...`; 361: `core::slice::iter::Iter<(u32, alloc::string::String)>, alloc::vec::Vec<u8>, emend::pack...`; 152: `core::slice::iter::Iter<(emend::styles::elements::Border, emend::styles::elements::Comp...` |
| 1862 | 18 | 2225 | 3 | `<alloc::vec::Vec>::push` | 105: `emend::package::ColItem`; 99: `zip::extra_fields::ExtraField`; 92: `(alloc::vec::Vec<u8>, alloc::vec::Vec<u8>)` |
| 1669 | 39 | 4557 | 22 | `<alloc::raw_vec::RawVec>::grow_one` | 94: `addr2line::unit::ResUnit<gimli::read::endian_slice::EndianSlice<gimli::endianity::Littl...`; 94: `addr2line::unit::SupUnit<gimli::read::endian_slice::EndianSlice<gimli::endianity::Littl...`; 91: `&addr2line::function::InlinedFunction<gimli::read::endian_slice::EndianSlice<gimli::end...` |
| 1559 | 4 | 1559 | 0 | `core::slice::sort::shared::smallsort::bidirectional_merge` | 353: `alloc::vec::Vec<u8>, <alloc::vec::Vec<u8> as core::cmp::PartialOrd>::lt`; 350: `(usize, usize, &emend::styles::elements::Composed), <[(usize, usize, &emend::styles::el...`; 341: `(u32, alloc::string::String), <[(u32, alloc::string::String)]>::sort_by_key<u32, <emend...` |
| 1477 | 2 | 1477 | 0 | `<emend::package::Package>::open` | 695: `core::io::cursor::Cursor<alloc::vec::Vec<u8>>`; 686: `std::io::buffered::bufreader::BufReader<std::fs::File>` |
| 1361 | 8 | 2109 | 2 | `<alloc::collections::btree::node::Handle>::insert_fit` | 370: `alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, ...`; 282: `alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, ...`; 235: `alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, ...` |
| 1325 | 11 | 2985 | 6 | `core::slice::sort::shared::pivot::median3_rec` | 336: `addr2line::function::InlinedFunctionAddress, <[addr2line::function::InlinedFunctionAddr...`; 252: `alloc::vec::Vec<u8>, <alloc::vec::Vec<u8> as core::cmp::PartialOrd>::lt`; 240: `usize, <[usize]>::sort_by_key<u64, <emend::archive::Core>::open::{closure#1}>::{closure#0}` |
| 1280 | 20 | 1509 | 3 | `<alloc::raw_vec::RawVec as core::ops::drop::Drop>::drop` | 38: `emend::package::NamedAddition`; 38: `zip::types::ZipFileData`; 36: `&emend::package::Relationship` |
| 1212 | 5 | 1701 | 1 | `core::slice::sort::shared::smallsort::sort4_stable` | 441: `addr2line::function::InlinedFunctionAddress, <[addr2line::function::InlinedFunctionAddr...`; 347: `alloc::vec::Vec<u8>, <alloc::vec::Vec<u8> as core::cmp::PartialOrd>::lt`; 255: `usize, <[usize]>::sort_by_key<u64, <emend::archive::Core>::open::{closure#1}>::{closure#0}` |
| 1136 | 2 | 1136 | 0 | `<core::iter::adapters::GenericShunt as core::iter::traits::iterator::Iterator>::next` | 639: `core::iter::adapters::map::Map<core::iter::adapters::filter::Filter<core::slice::iter::...`; 401: `core::iter::adapters::map::Map<core::slice::iter::Iter<(alloc::vec::Vec<u8>, alloc::vec...` |
| 984 | 3 | 1617 | 1 | `<std::io::buffered::bufreader::BufReader as quick_xml::reader::XmlSource>::read_with` | 487: `emend::xml::Tee<core::io::util::Chain<core::io::cursor::Cursor<alloc::vec::Vec<u8>>, &[...`; 487: `emend::xml::Tee<core::io::util::Chain<core::io::cursor::Cursor<alloc::vec::Vec<u8>>, al...`; 487: `emend::xml::Tee<core::io::util::Chain<core::io::cursor::Cursor<alloc::vec::Vec<u8>>, zi...` |
| 942 | 9 | 2494 | 5 | `core::slice::sort::stable::driftsort_main` | 264: `addr2line::line::LineSequence, <[addr2line::line::LineSequence]>::sort_by_key<u64, <add...`; 253: `(gimli::common::DebugInfoOffset, gimli::common::DebugArangesOffset), <[(gimli::common::...`; 253: `addr2line::function::FunctionAddress, <[addr2line::function::FunctionAddress]>::sort_by...` |
| 879 | 5 | 879 | 0 | `<core::iter::adapters::map::Map as core::iter::traits::iterator::Iterator>::next` | 143: `core::iter::adapters::filter::Filter<core::iter::adapters::enumerate::Enumerate<core::s...`; 132: `core::iter::adapters::filter::Filter<core::iter::adapters::enumerate::Enumerate<core::s...`; 128: `core::iter::adapters::filter::Filter<core::slice::iter::Iter<(alloc::vec::Vec<u8>, emen...` |
| 854 | 2 | 1723 | 1 | `<hashbrown::raw::RawTable>::reserve_rehash` | 817: `usize, indexmap::inner::get_hash<alloc::boxed::Box<[u8]>, zip::types::ZipFileData>::{cl...`; 802: `(u64, ()), hashbrown::map::make_hasher<u64, (), core::hash::BuildHasherDefault<quick_xm...` |
| 766 | 7 | 766 | 0 | `alloc::collections::btree::node::move_to_slice` | 68: `alloc::vec::Vec<u8>`; 68: `core::ptr::non_null::NonNull<alloc::collections::btree::node::LeafNode<alloc::vec::Vec<...`; 68: `emend::cells::CellRef` |
| 724 | 3 | 1191 | 1 | `<alloc::collections::btree::map::IntoIter>::dying_next` | 411: `u64, core::result::Result<alloc::sync::Arc<gimli::read::abbrev::Abbreviations>, gimli::...`; 310: `emend::cells::CellRef, emend::package::CellEdit`; 310: `u32, emend::package::LineFormat` |
| 702 | 4 | 1018 | 1 | `std::io::default_read_to_end::small_probe_read` | 264: `&std::fs::File`; 182: `core::io::util::Take<&mut alloc::boxed::Box<dyn emend::archive::ReadSeek>>`; 182: `zip::compression::Decompressor<std::io::buffered::bufreader::BufReader<zip::read::reade...` |
| 636 | 2 | 636 | 0 | `emend::package::skip_element` | 270: `&[u8]`; 270: `zip::read::ZipFile<alloc::boxed::Box<dyn emend::archive::ReadSeek>>` |
| 610 | 2 | 610 | 0 | `<core::iter::adapters::filter_map::FilterMap as core::iter::traits::iterator::Iterator>::next` | 289: `core::iter::adapters::filter::Filter<core::slice::iter::Iter<emend::package::Relationsh...`; 221: `core::iter::adapters::filter::Filter<core::iter::adapters::filter_map::FilterMap<core::...` |
| 593 | 4 | 593 | 0 | `core::slice::sort::shared::smallsort::insert_tail` | 142: `alloc::vec::Vec<u8>, <alloc::vec::Vec<u8> as core::cmp::PartialOrd>::lt`; 103: `usize, <[usize]>::sort_by_key<u64, <emend::archive::Core>::open::{closure#1}>::{closure#0}`; 92: `(u32, alloc::string::String), <[(u32, alloc::string::String)]>::sort_by_key<u32, <emend...` |
| 582 | 8 | 778 | 2 | `<alloc::boxed::Box>::new_uninit_in` | 54: `alloc::collections::btree::node::InternalNode<u64, gimli::read::abbrev::Abbreviation>`; 54: `alloc::collections::btree::node::LeafNode<u64, gimli::read::abbrev::Abbreviation>`; 53: `alloc::collections::btree::node::InternalNode<alloc::vec::Vec<u8>, alloc::collections::...` |
| 576 | 6 | 576 | 0 | `<alloc::vec::into_iter::IntoIter as core::ops::drop::Drop>::drop` | 63: `(alloc::vec::Vec<u8>, alloc::boxed::Box<dyn for<'a> core::ops::function::FnOnce<(&'a mu...`; 63: `(usize, alloc::boxed::Box<dyn for<'a> core::ops::function::FnOnce<(&'a mut dyn std::io:...`; 63: `alloc::vec::Vec<u8>` |
| 562 | 3 | 562 | 0 | `<alloc::vec::Vec as core::clone::Clone>::clone` | 152: `alloc::vec::Vec<u8>`; 146: `emend::package::Sheet`; 116: `u8` |
| 498 | 2 | 498 | 0 | `<zip::crc32::Crc32Reader as std::io::Read>::read` | 203: `zip::compression::Decompressor<std::io::buffered::bufreader::BufReader<zip::read::reade...`; 191: `zip::read::readers::CryptoReader<alloc::boxed::Box<dyn emend::archive::ReadSeek>>` |
| 491 | 5 | 1460 | 1 | `core::slice::sort::shared::smallsort::sort8_stable` | 917: `(gimli::common::DebugInfoOffset, gimli::common::DebugArangesOffset), <[(gimli::common::...`; 92: `usize, <[usize]>::sort_by_key<u64, <emend::archive::Core>::open::{closure#1}>::{closure#0}`; 73: `(u32, alloc::string::String), <[(u32, alloc::string::String)]>::sort_by_key<u32, <emend...` |
| 487 | 5 | 487 | 0 | `<alloc::vec::Vec>::retain::{closure#0}` | 83: `(alloc::vec::Vec<u8>, emend::package::Relationship), <emend::package::Parts>::drop_pend...`; 47: `(alloc::vec::Vec<u8>, alloc::boxed::Box<dyn for<'a> core::ops::function::FnOnce<(&'a mu...`; 47: `(alloc::vec::Vec<u8>, alloc::vec::Vec<u8>), <emend::package::Parts>::drop_pending_sheet...` |
| 469 | 3 | 469 | 0 | `<core::option::Option as core::clone::Clone>::clone` | 161: `emend::styles::elements::Composed`; 123: `emend::cells::Value`; 49: `alloc::vec::Vec<u8>` |
| 463 | 4 | 463 | 0 | `<core::option::Option>::ok_or` | 84: `alloc::vec::Vec<u8>, emend::archive::Error`; 80: `emend::cells::Area, emend::archive::Error`; 67: `emend::styles::ScannedTag, emend::archive::Error` |
| 461 | 5 | 461 | 0 | `<&[u8] as core::cmp::PartialEq>::eq` | 54: `&[u8; 10: usize]`; 54: `&[u8; 11: usize]`; 54: `&[u8; 12: usize]` |
| 459 | 3 | 459 | 0 | `alloc::collections::btree::node::slice_insert` | 114: `emend::package::CellEdit`; 105: `emend::package::LineFormat`; 96: `alloc::vec::Vec<u8>` |
| 435 | 7 | 1301 | 4 | `<std::io::default_write_fmt::Adapter as core::fmt::Write>::write_str` | 230: `core::io::cursor::Cursor<&mut [u8]>`; 182: `std::io::stdio::StderrLock`; 120: `std::sys::stdio::unix::Stderr` |
| 433 | 2 | 866 | 1 | `memchr::memchr::memchr3_raw` | 385: `(no arguments)`; 385: `(no arguments)` |

133 functions are held more than once in the core probe, 206513 bytes
together; all but the largest copy of each are 140907.

## Formatting and panic machinery

Code and unwind records, by the script's fixed name lists. What the
zip-xml probe holds too, no trim in the core removes.

| Machinery | Added | Core probe | zip-xml probe |
| --- | --- | --- | --- |
| formatting | 21071 | 40812 | 19741 |
| panic | -1220 | 250799 | 252019 |

Formatting, the 20 largest the core adds:

| Added | Core probe | Owner | Function |
| --- | --- | --- | --- |
| 3189 | 3189 | std | `core::num::imp::flt2dec::strategy::dragon::format_shortest` |
| 2780 | 2780 | std | `core::num::imp::flt2dec::strategy::dragon::format_exact` |
| 2558 | 2558 | std | `core::num::imp::flt2dec::strategy::grisu::format_shortest_opt` |
| 1294 | 1294 | std | `core::fmt::float::float_to_exponential_common_exact` |
| 1280 | 1280 | std | `core::num::imp::flt2dec::strategy::grisu::format_exact_opt` |
| 1080 | 1080 | std | `core::fmt::float::float_to_decimal_common_exact` |
| 987 | 987 | std | `core::fmt::float::float_to_exponential_common_shortest` |
| 799 | 799 | std | `core::num::imp::flt2dec::strategy::dragon::mul_pow10` |
| 772 | 772 | std | `core::fmt::float::float_to_decimal_common_shortest` |
| 628 | 628 | std | `<core::fmt::Formatter>::pad_formatted_parts` |
| 493 | 493 | std | `core::num::imp::flt2dec::strategy::grisu::format_exact_opt::possibly_round` |
| 460 | 460 | std | `<core::fmt::Formatter>::write_formatted_parts` |
| 372 | 372 | std | `core::num::imp::flt2dec::digits_to_dec_str` |
| 305 | 305 | zip | `<zip::result::ZipError as core::fmt::Display>::fmt` |
| 290 | 290 | std for zip | `<std::io::default_write_fmt::Adapter as core::fmt::Write>::write_str` |
| 289 | 289 | std | `<&u64 as core::fmt::Debug>::fmt` |
| 264 | 264 | zip | `<zip::result::ZipError as core::fmt::Debug>::fmt` |
| 206 | 206 | std | `<core::fmt::Formatter>::debug_struct_field1_finish` |
| 198 | 198 | std for zip | `<std::io::default_write_fmt::Adapter as core::fmt::Write>::write_char` |
| 172 | 172 | std for zip | `<std::io::default_write_fmt::Adapter as core::fmt::Write>::write_fmt` |

Panic, the 20 largest the core adds:

| Added | Core probe | Owner | Function |
| --- | --- | --- | --- |
| 96 | 323 | std | `core::panicking::assert_failed` |
| 6 | 17196 | std for addr2line | `<core::cell::once::OnceCell>::try_init` |
| 1 | 111 | std for zlib_rs | `core::panicking::assert_failed` |

## The ladder of core probes

Section bytes of the stripped build. The dates probe, which turns on
a feature, is not on it (ruling A 4).

| Probe | Section bytes | Growth over the row above |
| --- | --- | --- |
| `probe-emend-copy` | 579588 |  |
| `probe-emend-edit` | 641964 | 62376 |
| `probe-emend-edit-xml` | 658124 | 16160 |
| `probe-emend-package-xml` | 857560 | 199436 |
| `probe-emend-cells-xml` | 902848 | 45288 |
| `probe-emend-cells-write-xml` | 906780 | 3932 |
| `probe-emend-styles-write-xml` | 932876 | 26096 |
| `probe-emend-formulas-write-xml` | 934084 | 1208 |
| `probe-emend-sheets-write-xml` | 979900 | 45816 |
| `probe-emend-fullstyles-write-xml` | 985476 | 5576 |
| `probe-emend-format-write-xml` | 989576 | 4100 |


## The runs this record replaces

The tables above are the second logged run's, at ac2758a. A dry run at
a7c1e26 and a first logged run at f3d0df2 came before it. Both had a fault
in the script, found by the implementing session during the first logged run
(`specs/0072-core-size-attribution.md`, ruling C): the label the compiler
gives an unnamed constant was read as a name when the constant stood in a
merged section, and the constant went to the standard library instead of to
what refers to it. In the core probe two merged sections, of 352 and 260
bytes, were given wrongly, and in the zip-xml probe 360 bytes. The two runs'
tables are the same.

| Figure | Dry run and first run | This record | Wrong by |
| --- | --- | --- | --- |
| std, core probe | 222725 | 222113 | 612 |
| std, zip-xml probe | 139039 | 138679 | 360 |
| std, added | 83686 | 83434 | 252 |
| the standard library, core probe | 540349 | 539737 | 612 |
| the standard library, zip-xml probe | 416772 | 416412 | 360 |
| the standard library, added | 123577 | 123325 | 252 |
| shared, core probe | 14195 | 14807 | -612 |
| shared, zip-xml probe | 6510 | 6870 | -360 |
| shared, added | 7685 | 7937 | -252 |
| not attributed, core probe | 14335 | 14947 | -612 |
| not attributed, zip-xml probe | 6522 | 6882 | -360 |
| not attributed, added | 7813 | 8065 | -252 |
| std constants, core probe | 30087 | 29475 | 612 |
| std constants, added | 17341 | 17089 | 252 |
| shared constants, core probe | 10483 | 11095 | -612 |
| shared constants, added | 4297 | 4549 | -252 |
| bytes of the symbols that are new or grew | 400366 | 399754 | 612 |
| the count of those symbols | 970 | 968 | 2 |

The table of the owners that share changed with them: its rows of 352 and
260 are new, and those of 147 and 128 fell out of the 15 it shows. Every
other size in the tables, the budget and both sums among them, is the same
in the three runs.

## How to read the tables: what the independent check found

This section and the one before it are written by hand; the script wrote
the rest, which is left as it was printed.

- "A row below 0 is code the zip-xml probe holds under another owner" is
  wrong. A row below 0 says that the zip-xml probe holds more bytes under
  that owner than the core probe does. They are not always code: in the rows
  `gimli`, `std for gimli` and `rustc_demangle` they are constants and
  `.data.rel.ro`.
- Merged strings are split and given one by one. Other merged constants,
  such as the sections of 352 and 260 bytes, are one piece each, counted as
  shared as a whole. The core probe has four, 1820 bytes together; by the
  second check 1636 of them are used by one owner only. The bytes not
  attributed are therefore an upper bound.
- The name lists for formatting and panic machinery miss some functions,
  `<u64>::_fmt_inner` and `<u32>::_fmt_inner` among them. The totals of the
  two are lower bounds.
- `emend::archive::replacement_from_reader`, in the list by type, is a
  function.
- `crc32fast`, under "the compressor", is a checksum. It adds 0.
- 140907, all but the largest copy of each function, takes the largest by
  code alone; by code and unwind together it is 140894.

Logs, drivers, the list of every piece and the independent check:
`records/logs/m13p1-p1/README.md`.
