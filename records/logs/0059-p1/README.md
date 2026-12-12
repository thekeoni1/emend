# specs/0059 P1 logs: the umya-spreadsheet measurement

specs/0059-umya-comparison-and-docs.md, "Decisions" 1 and "The
measurement (P1)". The P1 doc commit is
a3a1e9a6e8689c52f95baa55bf95de012f6cbe83. The code commit, the run's HEAD,
is 55269ed8307dac782c60062233761c4e54aae531. `<phase>` is
`<home>/.cache/emend-build/0059-p1` and `<corpus>` is
`<home>/emend-testing`.

Planning gave its word by message, ruling A. That message says planning
read the driver and dry run d2 and will write the ruling into specs/0059
after this record's commit. The message is not in the repository. The logged run was made once, with the
working tree clean at 55269ed.

## Files

| File | sha256 |
|---|---|
| run.log | c4ccaf11f781074266cb163a0605a94ff099e5d76833d1d704270cf18a41da36 |
| 0059-p1-run.sh, the driver (`<phase>/scripts/0059-p1-run.sh`) | 622f0432eea6b1b60e6bee77978fae097285c4362181aef5702967b19dd36cd7 |
| records/compare-umya-2026-12-12-55269ed.md, the record | 1f071d0e99622dda872270de4b663cd8a16bc88640dd9359bbda9fa8643417dc |

The run went from 2026-12-12T14:01:23Z to 2026-12-12T14:17:17Z (run.log
lines 2 and 1029). It ended with exit 0. The summary (lines 1021-1031):

- FINDING lines 0;
- checks and controls not as expected 0;
- STOP lines 0;
- "run log checks all as expected: yes".

38 lines end ": as-expected" and none ends ": no".

## What the log shows

- crates/emend and the root Cargo.lock are unchanged since the doc
  commit. The root Cargo.lock's sha256 is
  dd7b50583ed73f25b03734871c18538345317fc9182440e29a98af1a4cdab2b9 at
  both (lines 17-19). It is unchanged after the builds, and the tree is
  clean after them (lines 509-511).
- The root workspace's metadata holds no package umya-spreadsheet or
  umya-roundtrip (line 49).
- The version (lines 161-173):
  - crates.io's newest stable release is 3.1.1; its newest version of
    any kind is 4.0.0-beta.1;
  - the program pins and locks 3.1.1;
  - tools/umya-roundtrip/Cargo.lock sha256
    6fb378c1556161822535ce25a7a66ca858c6fc92297b2d4257c2768c3cf2b8ee.
- Licences (lines 174-392): "packages 109; on this host 81; refused 0"
  (line 271). The full table is in the record.
- C in the build: this host's build tree holds no cc, cmake or bindgen
  (line 392). iana-time-zone-haiku is marked "no" for this host (line
  318). None of the build's Compiling lines names cc, cmake or bindgen
  (line 488). That cc is a build dependency of iana-time-zone-haiku, for
  the Haiku target, was read by the implementing session with
  `cargo tree -i cc --target all` before the build. It is not in the log;
  the record carries it as a fixed sentence, which planning's ruling A 2
  keeps.
- Free space was 212 GB (line 399). Everything was built into
  `<run>/target`: 266M, removed last (lines 1025-1028).
- The four runs (lines 514-683) used scripts/passthrough-run.sh with
  timeout 600 s, memory 4096 MiB and LibreOffice
  localhost/emend-lo:25.2.3-2-deb13u6, host, 39 workbooks each:
  - emend roundtrip: 39 ok;
  - emend edit (--edit-sample): 39 ok;
  - umya roundtrip: 36 ok, 3 panic;
  - umya edit: 36 ok, 3 panic.
  The outputs stay in `<corpus>/runs/2026-12-12-55269ed-0059-logged-<op>-<tool>`.
- The record (lines 684-1019):
  - the second totals are over the 27 ids of
    records/compare-m6p6-2026-10-24-d88f735.md (lines 685-687);
  - the record holds no byte outside ASCII and no home path (lines
    1015-1016);
  - it holds no manifest original name outside the scripts' own text.
    One stem was found and left out because it occurs in that text;
    a planted control reads "2 0" (lines 1017-1019).

## The figures (the record, "Totals")

Over the 39 workbooks:

| op | tool | ok | panic | identical | recompressed | changed | dropped | added | LibreOffice ok / error / not run |
|---|---|---|---|---|---|---|---|---|---|
| roundtrip | emend | 39 | 0 | 1045 | 0 | 0 | 0 | 0 | 39 / 0 / 0 |
| edit | emend | 39 | 0 | 1006 | 0 | 39 | 0 | 0 | 39 / 0 / 0 |
| roundtrip | umya | 36 | 3 | 2 | 50 | 442 | 354 | 199 | 34 / 2 / 3 |
| edit | umya | 36 | 3 | 2 | 50 | 442 | 354 | 201 | 34 / 2 / 3 |

The 27-workbook totals are in the record.

Wall time and peak RSS, over the 39:

| op | tool | wall median | wall largest | peak RSS median | peak RSS largest |
|---|---|---|---|---|---|
| roundtrip | emend | 0.01 s | 0.03 s | 8096 kB | 8260 kB |
| edit | emend | 0.01 s | 4.06 s | 8072 kB | 8300 kB |
| roundtrip | umya | 0.01 s | 7.39 s | 8284 kB | 544856 kB |
| edit | umya | 0.01 s | 7.29 s | 8312 kB | 544876 kB |

- umya panicked (exit 101) on the same 3 workbooks in both ops:
  3084c0591814, 7935c5119065 and 8aaebea134fb, all among the 27. These
  are counted results, not fixed and not retried; their message text
  stays in the run directories.
- On 2 workbooks (0fbf4e5e3be9 and 885819a9642e) the LibreOffice open
  check of umya's output in both ops ended "error", not "fail". The
  check's reasons stay in the run directories.

## The dry runs

The dry runs are under `<phase>/dN`, over four ids (d2 lines 517-520):
three of the 27 and one of the other 12 (d2 line 710). The implementing
session chose them as the smallest by the manifest's byte column; that
choice is not in a log.

- d1: exit 1, a STOP at the record's name check. The implementing
  session located the hit with a probe that printed only a length and
  record line numbers; the probe is not in a log. It found one
  5-letter original-name stem, on record line 3, the generator's own
  fixed paragraph, not corpus content. The check now leaves out
  stems that occur in the committed generator's or the driver's own text,
  and prints the left-out count.
- d2: exit 0, 41 lines as expected, 0 "no", FINDING 0, STOP 0; run.log
  sha256 73533658e91768789762705c0dc15e0ffee86df8ca02f28bbaae61a21475d6d7.
  Its negative controls, two stub tools exiting 101 and 2, were counted
  as panic 1 and error 1.
