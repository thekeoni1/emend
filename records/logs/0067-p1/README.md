# specs/0067 P1 logs: the ironcalc comparison

specs/0067-ironcalc-comparison.md, "The program (P1)", "The round
trip", "The values", planning's rulings A and B, and ruling C as
planning's message gives it (planning writes C into the spec after this
record; the message is not in the repository). `<phase>` is
`<home>/.cache/emend-build/0067-p1` and `<corpus>` is
`<home>/emend-testing`.

The commits of P1, oldest first, read with `git log --format='%h %s'`
when this record was written (the run log's own `git log` covers
998fd15..HEAD, run.log 25-28):

- 09b0f5d specs/0067 P1: commit planning docs (0067 spec; 0066 ruling X; ROADMAP)
- 998fd15 specs/0067 P1: commit planning docs (0067 ruling A)
- f2435df specs/0067 P1: ironcalc-compare, calc-survey --values, the runner label
- f9d7f81 specs/0067 P1: commit planning docs (0067 ruling B, Amendment 1; ROADMAP)
- 3790d2a specs/0067 P1: the splits of differ in calc-survey --values (ruling B 2)
- f7d5939 specs/0067 P1: the record says dynamic references are not edges (ruling C 6)

Planning's word for the logged run (ruling C item 7, by message) named
the tip f7d59397ebc8751683b4bfe466399b6fb57eedde, the driver's sha256
and the mode `logged`. The logged run was made once, with the working
tree clean at f7d5939.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run | de87ae51a7ccd590895796c6cc29e11469c9e900803ea4e6fc0ca51c9441a245 |
| 0067-p1-run.sh, the driver of d2 and of the logged run (`<phase>/0067-p1-run.sh`) | 4db230aeef501cc69b1e7d8155cda6282f5e0fa3afb005c156aff86d5918b8e4 |
| dry-d1-run.log, dry run d1 at f2435df | 49e59b1e0e5238a9213f869fb2434fec40b5031c815f9a3beca5753b0a505d5d |
| 0067-p1-run-d1.sh, the driver of d1 | 95140f383323481f115dc4f9c43f22232e3d46378067f1f62776c10c08944306 |
| dry-d2-run.log, dry run d2 (mode dryvalues) at 3790d2a | ba2941b3767cb728b93a730b32535b003b0962a3dbc7f819de1c24b28779e172 |
| design-note.md, the design note planning accepted by ruling A | 304209f7980f365f79a581fc29827c6805c18e6dd5039eaf895da8b05c3b3b42 |
| records/compare-ironcalc-2026-12-17-f7d5939.md, the record | 48cd7280c2199af767d676336fee59d4d3605a766741fe1cbb13b0f93f1c0a64 |

The two dry runs: d1 ran every step, the round trips over four ids and
the two stub tools; the implementing session chose the ids (three xlsx,
one xlsm), which the log does not show. d2 (ruling B 5) ran the values steps and the three controls
alone, its record draft taking d1's two round-trip run directories. Each
ended with every check as expected (d1 72, d2 72; 0 "no", 0 FINDING, 0
STOP, exit 0).

## The logged run

It went from 2026-12-17T18:06:12Z to 2026-12-17T18:17:48Z (run.log
lines 2 and 1084) and ended with exit 0 (line 1086). The summary (lines
1075-1079): FINDING lines 0; checks and controls not as expected 0; STOP
lines 0; "run log checks all as expected: yes" (line 1085). 74 lines end
": as-expected" and none ends ": no".

- crates/ and the root Cargo.lock are unchanged since the ruling A doc
  commit 998fd15; the root Cargo.lock's sha256 is
  f094e5b8857f8b092216cc59378052e8844ed877869c2e26970983585343e63d at
  both (lines 17-19), unchanged after the builds, and the tree is clean
  after them (lines 446, 449).
- The root workspace's metadata holds no ironcalc package and the root
  manifest's exclude names tools/ironcalc-compare (lines 56, 59).
- ironcalc: the newest stable and newest version 0.9.1, pinned and
  locked (lines 155-168).
- Licences: "packages 93; on this host 63; refused 0" (line 239); no
  cc, cmake or bindgen in this host's build tree (line 344); cc 1.14.0
  in the whole tree, "host no" (line 346); no Compiling line names cc
  (line 423). That cc is a build dependency of iana-time-zone-haiku, for
  the Haiku target, is the design note's reading (section G, with
  `cargo tree -i cc` before the build); it is not in the log, and the
  record carries it as the driver's fixed sentence.
- The import's locale "en" and time zone "UTC" are in ironcalc's lists
  (line 455).
- The round trips (lines 456-541), scripts/passthrough-run.sh, timeout
  600 s, memory 4096 MiB, LibreOffice localhost/emend-lo:25.2.3-2-deb13u6,
  host, 39 workbooks each: emend 39 ok; ironcalc 38 ok and 1 error. The
  outputs stay in `<corpus>/runs/2026-12-17-f7d5939-0067-logged-roundtrip-<tool>`.
- The values (lines 542-591): 38 values files written; 1 workbook
  unread, refused (line 584); its call and error variant
  "75387404b8af import Zip" (line 587), nothing of its message.
- The fresh emend-calc run (lines 592-618): ruling A 3's counts as
  expected (lines 615-616); the values sink wrote 39 files (line 618).
- The controls (lines 619-682): control 1 in total and per workbook
  (lines 635-643), its splits add up (line 660); control 2, the planted
  value, moves one cell from agree to differ and nothing else (lines
  670-671); control 3, the fictional recalc-control-1, its values file
  printed and holding 6, gives 1 read, 0 agree, 1 differ, 0 absent
  (lines 679, 682).
- The comparison (lines 683-755): the cell set is --whole's (line 697);
  the splits add up (line 753); the classes add up (line 754).
- The record (lines 756-1074): 303 lines; no byte outside ASCII, no
  home path, no values-file line, no percent sign (lines 1066-1069);
  none of the manifest's original names outside the scripts' own text,
  one found in that text and left out, with a planted control (lines
  1071-1074).
- `<run>/target`, 308M, removed last (lines 1082-1083).
- The log holds two values-file lines, control 3's fictional file
  (line 1079).

## The figures (the record)

Round trip, over the 39 workbooks: emend 1045 entries identical, 0
changed, dropped or added; ironcalc 0 identical, 397 changed, 589
dropped, 344 added; LibreOffice opens every output (ironcalc's refused
workbook has none).

The values (the record, "The values"):

| workbooks | tool | read | agree | differ | absent | unread |
|---|---|---|---|---|---|---|
| written by Excel (17) | ironcalc 0.9.1 | 1640 | 892 | 533 | 0 | 215 |
| written by Excel (17) | emend-calc | 1640 | 1633 | 3 | - | - |
| all (39) | ironcalc 0.9.1 | 263528 | 262042 | 1271 | 0 | 215 |
| all (39) | emend-calc | 263528 | 263043 | 175 | - | - |

The splits of differ (ruling B 2; the record, "The cells that differ,
split"):

| workbooks | tool | differ | root | dependent | near | far |
|---|---|---|---|---|---|---|
| written by Excel | ironcalc 0.9.1 | 533 | 85 | 448 | 0 | 79 |
| written by Excel | emend-calc | 3 | 3 | 0 | 0 | 0 |
| all | ironcalc 0.9.1 | 1271 | 508 | 763 | 347 | 174 |
| all | emend-calc | 175 | 145 | 30 | 131 | 1 |

Every values figure equals d2's; the record differs from d2's draft in
its facts, its round-trip tables (39 workbooks instead of d1's 4) and
ruling C 6's sentence.

## Findings of the independent check, recorded and not fixed

- The command line the log displays for the record generator (run.log
  760; the driver's SHOW text) omits `--emend-values
  <run>/control-1.txt`; the command the driver runs passes it.
- The record's sentence on unread cells names refused, panicked or
  timed out and omits crash, which ruling B 1 accepted; every crash
  count is 0.

The values files stay in `<phase>/logged/values` and
`<phase>/logged/emend-values`, outside the repository; nothing of them
is in this record.
