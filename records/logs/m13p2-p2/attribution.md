# Where the core's bytes go: Milestone 13

Written by `scripts/size-attribution.py`
(`specs/0072-core-size-attribution.md`, P1 and ruling A).

- Commit: 531c77780b05a7c0dc878de3479da7d461786491
- Date: 2026-12-26 (UTC)
- Target `i686-unknown-linux-musl`, profile `size`
- Core probe `probe-emend-format-write-xml`: 953336 section bytes
- `probe-zip-xml`: 533216 section bytes
- The budget, the one less the other: 420120
- The linker maps, kept outside the repository: core probe sha256
  d03a77016d9a4507069ddddd3aeb588b608ecf91d38747dab83956688ef5a78c, zip-xml probe sha256
  3eeb7db33764b5ba029d6a57145bca24f84ab8c6600597ab146d9e8b8884352d

## The build with symbols against the stripped build

- the core probe: all 16 sections equal in size and, the build id's apart, in content
- the zip-xml probe: all 16 sections equal in size and, the build id's apart, in content

## The owners

Section bytes: code, constants, `.data.rel.ro` and unwind records
together. "Added" is the core probe's less the zip-xml probe's; a
row below 0 says that the zip-xml probe holds more bytes, of any of
the four kinds, under that owner than the core probe does. A standard
library function instantiated with another crate's type is in the row
"std for" that crate.

| Owner | Added | Core probe | zip-xml probe |
| --- | --- | --- | --- |
| **the core** | **212485** | **212485** | **0** |
| **zip** | **41694** | **47584** | **5890** |
| **quick-xml** | **14014** | **16432** | **2418** |
| **the compressor** | **37530** | **77856** | **40326** |
| zlib_rs | 29714 | 47978 | 18264 |
| flate2 | 7816 | 7816 | 0 |
| crc32fast | 0 | 22062 | 22062 |
| **the standard library** | **108611** | **525023** | **416412** |
| std | 78026 | 216705 | 138679 |
| std for emend | 41226 | 41226 | 0 |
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
| std for zip | -11652 | 6610 | 18262 |
| **the probe** | **-5846** | **37828** | **43674** |
| **what is left: other crates** | **3242** | **10260** | **7018** |
| hashbrown | 1519 | 3431 | 1912 |
| indexmap | 997 | 997 | 0 |
| memchr | 819 | 5832 | 5013 |
| equivalent | -93 | 0 | 93 |
| **what is left: not attributed** | **7859** | **14741** | **6882** |
| shared | 7731 | 14601 | 6870 |
| unreferenced | 128 | 140 | 12 |
| **no owner: padding, common records, whole sections** | **531** | **11127** | **10596** |
| padding between the pieces | 503 | 3512 | 3009 |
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
| **sum** | **420120** | **953336** | **533216** |

Owners in no group: none.

The probe's `main` is 32781 bytes of code in the core probe and
1730 in the zip-xml probe. Code of the crates a probe calls is
inlined into it, the core's among it, and symbols cannot split it
(ruling A 3). The probes' own functions, the five largest of each:

| Probe | Code | Function |
| --- | --- | --- |
| core probe | 32781 | `probe_emend_format_write_xml::main` |
| core probe | 370 | `probe_emend_format_write_xml::full_style` |
| core probe | 74 | `probe_emend_format_write_xml::style` |
| core probe | 68 | `<probe_emend_format_write_xml::bytes::{closure#0} as core::ops::function::FnOnce<(&mut dyn std::io::Write,)>>::call_once::{shim:vtable#0}` |
| zip-xml probe | 37527 | `probe_zip_xml::run` |
| zip-xml probe | 1730 | `probe_zip_xml::main` |

By kind of byte, the core probe, then what it adds:

| Owner | Code | Constants | .data.rel.ro | Unwind | Added code | Added constants | Added .data.rel.ro | Added unwind |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| emend | 189748 | 9461 | 4984 | 8292 | 189748 | 9461 | 4984 | 8292 |
| std | 152118 | 29475 | 4060 | 31052 | 46553 | 17089 | 1332 | 13052 |
| zip | 38277 | 4515 | 1424 | 3368 | 34268 | 3362 | 1280 | 2784 |
| std for emend | 29843 | 447 | 176 | 10760 | 29843 | 447 | 176 | 10760 |
| zlib_rs | 29086 | 12692 | 3084 | 3116 | 22623 | 2663 | 2264 | 2164 |
| quick_xml | 12955 | 745 | 960 | 1772 | 11175 | 543 | 912 | 1384 |
| flate2 | 6036 | 704 | 368 | 708 | 6036 | 704 | 368 | 708 |
| shared | 0 | 10969 | 3632 | 0 | 0 | 4423 | 3308 | 0 |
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
| probe | 33293 | 4099 | 244 | 192 | -5964 | 1146 | -1108 | 80 |
| std for zip | 4430 | 244 | 92 | 1844 | -11344 | -840 | -612 | 1144 |

## What could not be attributed

14741 bytes of the core probe and 6882 of the zip-xml probe, 7859 added:
constants with no name that functions of several owners refer to
(14601 and 6870), or that no reference the script
reads reaches (140 and 12). The largest sets of
owners that share, in the core probe:

| Bytes | Shared by |
| --- | --- |
| 5419 | zip, zlib_rs |
| 1244 | flate2, zip, zlib_rs |
| 1061 | emend, probe |
| 800 | crc32fast, emend, hashbrown, musl, quick_xml, rustc_demangle, std, std for emend, zip, zlib_rs |
| 408 | crc32fast, emend, gimli, rustc_demangle, std, std for emend, zlib_rs |
| 407 | probe, quick_xml |
| 399 | flate2, zlib_rs |
| 373 | emend, gimli, std, std for emend |
| 352 | emend, miniz_oxide, probe, std, std for emend, zip, zlib_rs |
| 260 | emend, flate2, memchr, musl, probe, quick_xml, rustc_demangle, std, std for zip, std for zlib_rs, zlib_rs |
| 229 | std, zlib_rs |
| 201 | flate2, zip |
| 182 | rustc_demangle, std |
| 165 | probe, std |
| 147 | emend, std, std for emend |

Relocations of a kind the script does not follow, both probes: type 17: 38.

## The core's own bytes

Functions and their unwind records; the constants are in the table
above.

By module:

| Name | Functions | Code | Unwind | Together |
| --- | --- | --- | --- | --- |
| `package` | 99 | 116263 | 4812 | 121075 |
| `archive` | 25 | 43992 | 1180 | 45172 |
| `xml` | 11 | 13227 | 540 | 13767 |
| `cells` | 13 | 10253 | 624 | 10877 |
| `styles` | 24 | 6013 | 1136 | 7149 |

By type, the 25 largest:

| Name | Functions | Code | Unwind | Together |
| --- | --- | --- | --- | --- |
| `emend::package::Parts` | 28 | 72189 | 1372 | 73561 |
| `emend::archive::Core` | 7 | 35647 | 340 | 35987 |
| `functions of emend::package` | 40 | 33303 | 1944 | 35247 |
| `emend::xml::Stream` | 4 | 11808 | 200 | 12008 |
| `functions of emend::archive` | 9 | 6468 | 412 | 6880 |
| `emend::cells::Walk` | 1 | 6533 | 52 | 6585 |
| `emend::package::Recorded` | 8 | 4952 | 392 | 5344 |
| `functions of emend::styles` | 6 | 3639 | 300 | 3939 |
| `emend::package::Package` | 10 | 2800 | 488 | 3288 |
| `emend::package::Pending` | 4 | 1728 | 196 | 1924 |
| `functions of emend::cells` | 6 | 1456 | 292 | 1748 |
| `emend::xml::Scope` | 6 | 1321 | 292 | 1613 |
| `emend::cells::Value` | 1 | 1557 | 48 | 1605 |
| `emend::styles::elements::Composed` | 9 | 1169 | 420 | 1589 |
| `emend::package::Relationships` | 3 | 772 | 144 | 916 |
| `emend::archive::TempFile` | 1 | 790 | 56 | 846 |
| `emend::styles::Styles` | 5 | 435 | 224 | 659 |
| `emend::cells::CellRef` | 2 | 440 | 96 | 536 |
| `emend::archive::replacement_from_reader` | 2 | 319 | 100 | 419 |
| `emend::cells::Area` | 3 | 267 | 136 | 403 |
| `emend::styles::NewXf` | 1 | 325 | 48 | 373 |
| `emend::archive::Error` | 1 | 320 | 44 | 364 |
| `emend::styles::elements::Font` | 1 | 221 | 52 | 273 |
| `emend::archive::Edits` | 2 | 150 | 92 | 242 |
| `emend::styles::elements::Color` | 1 | 145 | 52 | 197 |

By function family, closures and copies together, the 40 largest:

| Name | Functions | Code | Unwind | Together |
| --- | --- | --- | --- | --- |
| `<emend::package::Parts>::write_to` | 3 | 24573 | 148 | 24721 |
| `<emend::archive::Core>::read` | 1 | 16327 | 52 | 16379 |
| `emend::package::rewrite_worksheet_from` | 1 | 16094 | 52 | 16146 |
| `<emend::package::Parts>::remove_sheet` | 1 | 10941 | 52 | 10993 |
| `<emend::xml::Stream>::next` | 2 | 10771 | 104 | 10875 |
| `<emend::archive::Core>::write_all_parts` | 1 | 10637 | 52 | 10689 |
| `<emend::archive::Core>::open` | 2 | 8416 | 92 | 8508 |
| `<emend::package::Parts>::prepared_style` | 2 | 8033 | 92 | 8125 |
| `<emend::cells::Walk>::next` | 1 | 6533 | 52 | 6585 |
| `emend::archive::compress_replacement` | 1 | 5526 | 52 | 5578 |
| `<emend::package::Parts>::styles` | 1 | 5525 | 52 | 5577 |
| `<emend::package::Parts>::workbook` | 1 | 5001 | 52 | 5053 |
| `<emend::package::Parts>::validate` | 2 | 4681 | 100 | 4781 |
| `<emend::package::Recorded>::sheet_work` | 3 | 2922 | 148 | 3070 |
| `<emend::package::Parts>::add_style` | 1 | 3008 | 52 | 3060 |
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
| `<emend::xml::Stream>::new` | 2 | 1037 | 96 | 1133 |
| `<emend::package::Parts>::reachable` | 1 | 1042 | 52 | 1094 |
| `<emend::package::Pending>::write_rows` | 1 | 957 | 48 | 1005 |
| `emend::package::merges_element` | 1 | 951 | 48 | 999 |
| `emend::styles::consume_subtree` | 1 | 938 | 48 | 986 |
| `emend::package::line_formatted` | 1 | 846 | 48 | 894 |
| `emend::styles::read_xf` | 1 | 814 | 52 | 866 |
| `<emend::archive::TempFile>::new` | 1 | 790 | 56 | 846 |
| `<emend::package::Recorded>::cell_parts` | 1 | 729 | 48 | 777 |
| `<emend::package::Parts>::add_relationship` | 1 | 699 | 48 | 747 |
| `<emend::package::Recorded>::cell_edits_of` | 1 | 654 | 52 | 706 |
| `emend::styles::scan_start_tag` | 1 | 643 | 52 | 695 |
| `emend::package::pane_elements` | 1 | 605 | 48 | 653 |

The standard library for the core's types, by family, the 20 largest:

| Name | Functions | Code | Unwind | Together |
| --- | --- | --- | --- | --- |
| `core::ptr::drop_glue` | 80 | 5288 | 3628 | 8916 |
| `core::slice::sort::unstable::quicksort::quicksort` | 1 | 2952 | 52 | 3004 |
| `<core::iter::adapters::flatten::FlatMap as core::iter::traits::iterator::Iterator>::next` | 8 | 1598 | 392 | 1990 |
| `<alloc::collections::btree::map::entry::Entry>::or_default` | 1 | 1824 | 52 | 1876 |
| `<alloc::vec::Vec as core::ops::drop::Drop>::drop` | 18 | 1054 | 796 | 1850 |
| `core::slice::sort::stable::quicksort::quicksort` | 2 | 1758 | 92 | 1850 |
| `<alloc::raw_vec::RawVec>::grow_one` | 15 | 813 | 660 | 1473 |
| `core::slice::sort::stable::drift::sort` | 1 | 1197 | 48 | 1245 |
| `<core::iter::adapters::GenericShunt as core::iter::traits::iterator::Iterator>::next` | 2 | 1040 | 96 | 1136 |
| `<alloc::raw_vec::RawVec as core::ops::drop::Drop>::drop` | 15 | 529 | 600 | 1129 |
| `<alloc::collections::btree::node::Handle>::insert_fit` | 4 | 801 | 192 | 993 |
| `<std::io::buffered::bufreader::BufReader as std::io::BufRead>::fill_buf` | 2 | 703 | 104 | 807 |
| `<alloc::vec::Vec>::push` | 6 | 475 | 276 | 751 |
| `<alloc::collections::btree::map::IntoIter>::dying_next` | 2 | 620 | 104 | 724 |
| `<core::iter::adapters::map::Map as core::iter::traits::iterator::Iterator>::next` | 4 | 523 | 196 | 719 |
| `<core::iter::adapters::filter_map::FilterMap as core::iter::traits::iterator::Iterator>::next` | 2 | 510 | 100 | 610 |
| `core::slice::sort::shared::pivot::median3_rec` | 2 | 480 | 96 | 576 |
| `std::io::default_read_to_end` | 1 | 528 | 48 | 576 |
| `<alloc::vec::Vec>::retain` | 5 | 263 | 224 | 487 |
| `<core::option::Option>::ok_or` | 4 | 275 | 188 | 463 |

## The 40 largest symbols the core adds

Functions and named constants of every owner, the probe's `main`
apart. A symbol in both probes counts by its growth.

| Added | Core probe | Owner | Symbol |
| --- | --- | --- | --- |
| 24266 | 24266 | emend | `<emend::package::Parts>::write_to` |
| 16327 | 16327 | emend | `<emend::archive::Core>::read` |
| 16094 | 16094 | emend | `emend::package::rewrite_worksheet_from` |
| 13280 | 13280 | zip | `<zip::compression::Decompressor<std::io::buffered::bufreader::BufReader<zip::read::readers::CryptoReader<alloc::boxed::Box<dyn emend::archive::Read...` |
| 10941 | 10941 | emend | `<emend::package::Parts>::remove_sheet` |
| 10637 | 10637 | emend | `<emend::archive::Core>::write_all_parts` |
| 10416 | 10416 | std | `core::num::imp::dec2flt::table::POWER_OF_FIVE_128` |
| 8364 | 8364 | emend | `<emend::archive::Core>::open` |
| 7988 | 7988 | emend | `<emend::package::Parts>::prepared_style` |
| 6533 | 6533 | emend | `<emend::cells::Walk>::next` |
| 5526 | 5526 | emend | `emend::archive::compress_replacement` |
| 5525 | 5525 | emend | `<emend::package::Parts>::styles` |
| 5516 | 5516 | emend | `<emend::xml::Stream<zip::read::ZipFile<alloc::boxed::Box<dyn emend::archive::ReadSeek>>>>::next` |
| 5491 | 5491 | zlib_rs | `zlib_rs::deflate::flush_block_only` |
| 5255 | 5255 | emend | `<emend::xml::Stream<alloc::boxed::Box<dyn std::io::Read>>>::next` |
| 5001 | 5001 | emend | `<emend::package::Parts>::workbook` |
| 4601 | 4601 | emend | `<emend::package::Parts>::validate` |
| 4327 | 4327 | zip | `zip::read::parse_single_extra_field::<core::io::cursor::Cursor<&[u8]>>` |
| 4295 | 4295 | flate2 | `<flate2::mem::Compress as flate2::zio::Ops>::run_vec` |
| 3936 | 3936 | std | `<f64 as core::str::traits::FromStr>::from_str` |
| 3511 | 3511 | zip | `<zip::write::zip_writer::ZipWriter<std::fs::File>>::write_central_and_footer` |
| 3137 | 3137 | std | `core::num::imp::flt2dec::strategy::dragon::format_shortest` |
| 3008 | 3008 | emend | `<emend::package::Parts>::add_style` |
| 2952 | 2952 | std for emend | `core::slice::sort::unstable::quicksort::quicksort::<usize, <[usize]>::sort_unstable_by<emend::archive::refuse_duplicate_names::{closure#0}>::{closu...` |
| 2728 | 2728 | std | `core::num::imp::flt2dec::strategy::dragon::format_exact` |
| 2617 | 2617 | zlib_rs | `zlib_rs::deflate::algorithm::slow::deflate_slow` |
| 2506 | 2506 | std | `core::num::imp::flt2dec::strategy::grisu::format_shortest_opt` |
| 2372 | 2372 | zlib_rs | `zlib_rs::deflate::algorithm::medium::deflate_medium` |
| 2310 | 2310 | emend | `<emend::package::Recorded>::sheet_work::{closure#0}` |
| 2272 | 2272 | emend | `emend::package::rewrite_part` |
| 2146 | 2146 | emend | `<emend::package::Parts>::relationships` |
| 1982 | 1982 | quick_xml | `<quick_xml::parser::dtd::DtdParser>::feed` |
| 1885 | 1885 | zip | `<zip::write::zip_writer::ZipWriter<std::fs::File>>::finish_file` |
| 1824 | 1824 | std for emend | `<alloc::collections::btree::map::entry::Entry<emend::cells::CellRef, emend::package::CellEdit>>::or_default` |
| 1754 | 1754 | emend | `<emend::package::Parts>::content_types` |
| 1726 | 1726 | emend | `emend::package::rewrite_styles::{closure#0}` |
| 1720 | 1720 | std for emend | `core::slice::sort::stable::quicksort::quicksort::<usize, <[usize]>::sort_by_key<u64, <emend::archive::Core>::open::{closure#1}>::{closure#0}>` |
| 1664 | 1664 | emend | `emend::package::cols_content` |
| 1557 | 1557 | emend | `<emend::cells::Value>::element` |
| 1538 | 1538 | zlib_rs | `zlib_rs::deflate::algorithm::stored::deflate_stored` |

The 40 together: 219528 bytes; every symbol that is new or grew: 365738, 922 symbols.

## Functions held more than once

Two or more copies in the core probe, by what the copies add over the
zip-xml probe, code and unwind records together, the 40 largest; the
copies' arguments, largest first, at most three.

| Added | Copies | Bytes | Copies in zip-xml | Function | Arguments |
| --- | --- | --- | --- | --- | --- |
| 11521 | 180 | 21859 | 64 | `core::ptr::drop_glue` | 515: `gimli::read::abbrev::Abbreviations`; 431: `emend::package::Recorded`; 239: `(usize, std::backtrace_rs::symbolize::gimli::Mapping)` |
| 10875 | 2 | 10875 | 0 | `<emend::xml::Stream>::next` | 5516: `zip::read::ZipFile<alloc::boxed::Box<dyn emend::archive::ReadSeek>>`; 5255: `alloc::boxed::Box<dyn std::io::Read>` |
| 3004 | 2 | 6237 | 1 | `core::slice::sort::unstable::quicksort::quicksort` | 3153: `std::backtrace_rs::symbolize::gimli::elf::ParsedSym, <[std::backtrace_rs::symbolize::gi...`; 2952: `usize, <[usize]>::sort_unstable_by<emend::archive::refuse_duplicate_names::{closure#0}>...` |
| 2500 | 4 | 2500 | 0 | `std::io::default_read_to_end` | 626: `&std::fs::File`; 571: `zip::compression::Decompressor<std::io::buffered::bufreader::BufReader<zip::read::reade...`; 571: `zip::zipcrypto::ZipCryptoReaderValid<core::io::util::Take<&mut alloc::boxed::Box<dyn em...` |
| 2338 | 23 | 2338 | 0 | `<alloc::vec::Vec as core::ops::drop::Drop>::drop` | 78: `emend::archive::Entry`; 72: `emend::package::NamedAddition`; 70: `(emend::styles::elements::Fill, emend::styles::elements::Composed)` |
| 1990 | 8 | 1990 | 0 | `<core::iter::adapters::flatten::FlatMap as core::iter::traits::iterator::Iterator>::next` | 384: `core::iter::adapters::zip::Zip<core::ops::range::RangeFrom<u64>, core::slice::iter::Ite...`; 361: `core::slice::iter::Iter<(u32, alloc::string::String)>, alloc::vec::Vec<u8>, emend::pack...`; 152: `core::slice::iter::Iter<(emend::styles::elements::Border, emend::styles::elements::Comp...` |
| 1772 | 6 | 15787 | 5 | `core::slice::sort::stable::quicksort::quicksort` | 3035: `addr2line::unit::UnitRange, <[addr2line::unit::UnitRange]>::sort_by_key<u64, <addr2line...`; 2831: `addr2line::line::LineSequence, <[addr2line::line::LineSequence]>::sort_by_key<u64, <add...`; 2706: `addr2line::function::FunctionAddress, <[addr2line::function::FunctionAddress]>::sort_by...` |
| 1731 | 17 | 2094 | 3 | `<alloc::vec::Vec>::push` | 105: `emend::package::ColItem`; 99: `zip::extra_fields::ExtraField`; 92: `(alloc::vec::Vec<u8>, alloc::vec::Vec<u8>)` |
| 1669 | 39 | 4557 | 22 | `<alloc::raw_vec::RawVec>::grow_one` | 94: `addr2line::unit::ResUnit<gimli::read::endian_slice::EndianSlice<gimli::endianity::Littl...`; 94: `addr2line::unit::SupUnit<gimli::read::endian_slice::EndianSlice<gimli::endianity::Littl...`; 91: `&addr2line::function::InlinedFunction<gimli::read::endian_slice::EndianSlice<gimli::end...` |
| 1477 | 2 | 1477 | 0 | `<emend::package::Package>::open` | 695: `core::io::cursor::Cursor<alloc::vec::Vec<u8>>`; 686: `std::io::buffered::bufreader::BufReader<std::fs::File>` |
| 1368 | 8 | 2116 | 2 | `<alloc::collections::btree::node::Handle>::insert_fit` | 370: `alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, ...`; 282: `alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, ...`; 235: `alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, ...` |
| 1280 | 20 | 1509 | 3 | `<alloc::raw_vec::RawVec as core::ops::drop::Drop>::drop` | 38: `emend::package::NamedAddition`; 38: `zip::types::ZipFileData`; 36: `&emend::package::Relationship` |
| 1245 | 6 | 9054 | 5 | `core::slice::sort::stable::drift::sort` | 1679: `addr2line::function::InlinedFunctionAddress, <[addr2line::function::InlinedFunctionAddr...`; 1555: `addr2line::unit::UnitRange, <[addr2line::unit::UnitRange]>::sort_by_key<u64, <addr2line...`; 1513: `addr2line::line::LineSequence, <[addr2line::line::LineSequence]>::sort_by_key<u64, <add...` |
| 1136 | 2 | 1136 | 0 | `<core::iter::adapters::GenericShunt as core::iter::traits::iterator::Iterator>::next` | 639: `core::iter::adapters::map::Map<core::iter::adapters::filter::Filter<core::slice::iter::...`; 401: `core::iter::adapters::map::Map<core::slice::iter::Iter<(alloc::vec::Vec<u8>, alloc::vec...` |
| 1133 | 2 | 1133 | 0 | `<emend::xml::Stream>::new` | 568: `zip::read::ZipFile<alloc::boxed::Box<dyn emend::archive::ReadSeek>>`; 469: `alloc::boxed::Box<dyn std::io::Read>` |
| 879 | 5 | 879 | 0 | `<core::iter::adapters::map::Map as core::iter::traits::iterator::Iterator>::next` | 143: `core::iter::adapters::filter::Filter<core::iter::adapters::enumerate::Enumerate<core::s...`; 132: `core::iter::adapters::filter::Filter<core::iter::adapters::enumerate::Enumerate<core::s...`; 128: `core::iter::adapters::filter::Filter<core::slice::iter::Iter<(alloc::vec::Vec<u8>, emen...` |
| 854 | 2 | 1723 | 1 | `<hashbrown::raw::RawTable>::reserve_rehash` | 817: `usize, indexmap::inner::get_hash<alloc::boxed::Box<[u8]>, zip::types::ZipFileData>::{cl...`; 802: `(u64, ()), hashbrown::map::make_hasher<u64, (), core::hash::BuildHasherDefault<quick_xm...` |
| 724 | 3 | 1191 | 1 | `<alloc::collections::btree::map::IntoIter>::dying_next` | 411: `u64, core::result::Result<alloc::sync::Arc<gimli::read::abbrev::Abbreviations>, gimli::...`; 310: `emend::cells::CellRef, emend::package::CellEdit`; 310: `u32, emend::package::LineFormat` |
| 702 | 4 | 1018 | 1 | `std::io::default_read_to_end::small_probe_read` | 264: `&std::fs::File`; 182: `core::io::util::Take<&mut alloc::boxed::Box<dyn emend::archive::ReadSeek>>`; 182: `zip::compression::Decompressor<std::io::buffered::bufreader::BufReader<zip::read::reade...` |
| 654 | 6 | 654 | 0 | `alloc::collections::btree::node::move_to_slice` | 68: `alloc::vec::Vec<u8>`; 68: `emend::cells::CellRef`; 68: `emend::package::CellEdit` |
| 610 | 2 | 610 | 0 | `<core::iter::adapters::filter_map::FilterMap as core::iter::traits::iterator::Iterator>::next` | 289: `core::iter::adapters::filter::Filter<core::slice::iter::Iter<emend::package::Relationsh...`; 221: `core::iter::adapters::filter::Filter<core::iter::adapters::filter_map::FilterMap<core::...` |
| 583 | 6 | 583 | 0 | `<alloc::vec::into_iter::IntoIter as core::ops::drop::Drop>::drop` | 63: `(alloc::vec::Vec<u8>, alloc::boxed::Box<dyn for<'a> core::ops::function::FnOnce<(&'a mu...`; 63: `(usize, alloc::boxed::Box<dyn for<'a> core::ops::function::FnOnce<(&'a mut dyn std::io:...`; 63: `alloc::vec::Vec<u8>` |
| 582 | 8 | 778 | 2 | `<alloc::boxed::Box>::new_uninit_in` | 54: `alloc::collections::btree::node::InternalNode<u64, gimli::read::abbrev::Abbreviation>`; 54: `alloc::collections::btree::node::LeafNode<u64, gimli::read::abbrev::Abbreviation>`; 53: `alloc::collections::btree::node::InternalNode<alloc::vec::Vec<u8>, alloc::collections::...` |
| 576 | 8 | 2236 | 6 | `core::slice::sort::shared::pivot::median3_rec` | 336: `addr2line::function::InlinedFunctionAddress, <[addr2line::function::InlinedFunctionAddr...`; 240: `usize, <[usize]>::sort_by_key<u64, <emend::archive::Core>::open::{closure#1}>::{closure#0}`; 240: `usize, <[usize]>::sort_unstable_by<emend::archive::refuse_duplicate_names::{closure#0}>...` |
| 562 | 3 | 562 | 0 | `<alloc::vec::Vec as core::clone::Clone>::clone` | 152: `alloc::vec::Vec<u8>`; 146: `emend::package::Sheet`; 116: `u8` |
| 498 | 2 | 498 | 0 | `<zip::crc32::Crc32Reader as std::io::Read>::read` | 203: `zip::compression::Decompressor<std::io::buffered::bufreader::BufReader<zip::read::reade...`; 191: `zip::read::readers::CryptoReader<alloc::boxed::Box<dyn emend::archive::ReadSeek>>` |
| 487 | 5 | 487 | 0 | `<alloc::vec::Vec>::retain::{closure#0}` | 83: `(alloc::vec::Vec<u8>, emend::package::Relationship), <emend::package::Parts>::drop_pend...`; 47: `(alloc::vec::Vec<u8>, alloc::boxed::Box<dyn for<'a> core::ops::function::FnOnce<(&'a mu...`; 47: `(alloc::vec::Vec<u8>, alloc::vec::Vec<u8>), <emend::package::Parts>::drop_pending_sheet...` |
| 473 | 6 | 575 | 1 | `<alloc::vec::Vec as core::ops::index::Index>::index` | 67: `u8, core::ops::range::Range<usize>`; 50: `emend::archive::Entry, usize`; 50: `emend::package::Projected, usize` |
| 469 | 3 | 469 | 0 | `<core::option::Option as core::clone::Clone>::clone` | 161: `emend::styles::elements::Composed`; 123: `emend::cells::Value`; 49: `alloc::vec::Vec<u8>` |
| 463 | 4 | 463 | 0 | `<core::option::Option>::ok_or` | 84: `alloc::vec::Vec<u8>, emend::archive::Error`; 80: `emend::cells::Area, emend::archive::Error`; 67: `emend::styles::ScannedTag, emend::archive::Error` |
| 461 | 5 | 461 | 0 | `<&[u8] as core::cmp::PartialEq>::eq` | 54: `&[u8; 10: usize]`; 54: `&[u8; 11: usize]`; 54: `&[u8; 12: usize]` |
| 459 | 3 | 459 | 0 | `alloc::collections::btree::node::slice_insert` | 114: `emend::package::CellEdit`; 105: `emend::package::LineFormat`; 96: `alloc::vec::Vec<u8>` |
| 445 | 2 | 1078 | 1 | `<std::io::buffered::bufreader::BufReader as quick_xml::reader::XmlSource>::read_with` | 487: `emend::xml::Tee<core::io::util::Chain<core::io::cursor::Cursor<alloc::vec::Vec<u8>>, al...`; 487: `emend::xml::Tee<core::io::util::Chain<core::io::cursor::Cursor<alloc::vec::Vec<u8>>, zi...` |
| 435 | 7 | 1301 | 4 | `<std::io::default_write_fmt::Adapter as core::fmt::Write>::write_str` | 230: `core::io::cursor::Cursor<&mut [u8]>`; 182: `std::io::stdio::StderrLock`; 120: `std::sys::stdio::unix::Stderr` |
| 433 | 2 | 866 | 1 | `memchr::memchr::memchr3_raw` | 385: `(no arguments)`; 385: `(no arguments)` |
| 419 | 3 | 419 | 0 | `<alloc::collections::btree::node::NodeRef>::from_new_internal` | 93: `alloc::collections::btree::node::marker::Owned, emend::cells::CellRef, emend::package::...`; 93: `alloc::collections::btree::node::marker::Owned, u32, emend::package::LineFormat, alloc:...`; 89: `alloc::collections::btree::node::marker::Owned, alloc::vec::Vec<u8>, alloc::collections...` |
| 419 | 2 | 419 | 0 | `<emend::archive::replacement_from_reader::{closure#0} as core::ops::function::FnOnce>::call_once::{shim:vta...` | 238: `std::fs::File, (&mut dyn std::io::Write,)`; 81: `&[u8], (&mut dyn std::io::Write,)` |
| 416 | 2 | 416 | 0 | `<core::iter::adapters::filter::Filter as core::iter::traits::iterator::Iterator>::next` | 217: `core::iter::adapters::filter_map::FilterMap<core::slice::iter::Iter<emend::package::She...`; 99: `core::slice::iter::Iter<emend::package::Relationship>, <emend::package::Relationships>:...` |
| 406 | 5 | 790 | 2 | `<core::io::error::Error>::new` | 176: `&str`; 95: `core::num::error::TryFromIntError`; 93: `flate2::mem::CompressError` |
| 404 | 3 | 404 | 0 | `<core::iter::adapters::flatten::FlatMap as core::iter::traits::iterator::Iterator>::size_hint` | 104: `core::array::iter::IntoIter<&[u8], 2: usize>, core::iter::adapters::filter::Filter<core...`; 78: `core::iter::adapters::zip::Zip<core::ops::range::RangeFrom<u64>, core::slice::iter::Ite...`; 78: `core::slice::iter::Iter<emend::styles::NewXf>, alloc::vec::Vec<u8>, emend::package::rew...` |

127 functions are held more than once in the core probe, 158610 bytes
together; all but the largest copy of each are 106857.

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
| `probe-emend-edit` | 642004 | 62416 |
| `probe-emend-edit-xml` | 658232 | 16228 |
| `probe-emend-package-xml` | 846000 | 187768 |
| `probe-emend-cells-xml` | 878884 | 32884 |
| `probe-emend-cells-write-xml` | 883216 | 4332 |
| `probe-emend-styles-write-xml` | 904632 | 21416 |
| `probe-emend-formulas-write-xml` | 905840 | 1208 |
| `probe-emend-sheets-write-xml` | 943676 | 37836 |
| `probe-emend-fullstyles-write-xml` | 949156 | 5480 |
| `probe-emend-format-write-xml` | 953336 | 4180 |

