# Milestone 10 part 2 P2: reference repair in the write

Spec: `specs/0055-reference-repair-rows-columns.md`, the Design in full,
"Acceptance" (the second, third and size bullets) and "Phases", with
planning's rulings B (before P2), C and D (at P2, written into the spec),
E (the round trip's edge case, D 2's replacement, ref-survey's `rowcol`,
the open points accepted) and F (after dry d1, given 2026-12-09 in the
planning session; written into the spec after this record commit).

| Role | Commit | Subject |
|---|---|---|
| base | e2e7a5b | M10 part 2 P1 record: the repair rule, gate log, independent check and size record |
| doc | fd2f083 | M10 part 2 P2: commit planning docs (0055 ruling A, P1 verification, ruling B, ROADMAP) |
| doc | ac2b41a | M10 part 2 P2: commit planning docs (0055 ruling C) |
| doc | 44361f5 | M10 part 2 P2: commit planning docs (0055 ruling D) |
| doc | 5ee5485 | M10 part 2 P2: commit planning docs (0055 ruling E) |
| code | 01214de | M10 part 2 P2: reference repair in the write |
| fix | fdf4bea | M10 part 2 P2: the catalogue names set_reference_repair without a link |

5ee5485 and 01214de replace two local commits, 3f10205 and fede693, that
were never pushed: the ruling E doc commit was first made without the
rule GN line naming the spec's blob sha256, and both were rebuilt with
`git commit-tree` on the same trees (ruling F 3, accepted as disclosed).

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line, the six commits and their files (the four doc commits by rule GN, the fix commit's one `//!` line), the core's gating, the gate, the crate's tests with `refs` and `rowcol` and with every feature on both targets with the repair's 24 tests by name, the survey's tests, clippy and doc in four feature sets, the probes' and the survey's clippy, `scripts/msrv.sh`, the size figures, the corpus round trip on both axes, the fidelity harness over its first outputs, the round trip's controls, the text scans, the privacy range scan, the work tree at the end | 8370882a75bfb0779e822b4088dd6aa87d87e2ce6e8a284e6906e53cba8630eb |
| round-trip-rows.txt | the round trip's output on the row axis: per workbook id, each key and its count; then the totals and the summary | 015d2c02f422e7480b5cbeff5a996c94d58ace4acc495103dd0cf037489284b7 |
| round-trip-columns.txt | the same on the column axis | db7b8a6e543a5a35b806940e9dd6d501f3f5f25459e934d0ec15d4463b050086 |
| independent-check-1.md | the independent check's answer, verbatim | c53aa458c4e8eafbc9fc31fa54a7f77cc7481a8296acf0f112d775d26185c6ef |

The size record this phase adds is `records/size-m10p2-2026-12-09-fdf4bea.md`.

The two round-trip files are the files the driver wrote under its run
directory; gate.log prints the same lines under the commands at lines 9009
and 9551. They hold workbook ids, keys and counts, and the summary's
`yes`, `no` and axis words: never a sheet name, a defined name, a
formula's text or a file name. The first outputs the round trip kept and
the harness's per-file outputs stay in the build cache and are not
committed.

gate.log was written by one logged run on
fdf4bea5bdddcc2261d3847b803f46ab2f8890e1 from 2026-12-09T17:30:52Z to
17:44:29Z (lines 2 and 10170), "script exit status: 0" (line 10172). It
prints the driver as run, with its sha256
1a323b8a03860bfc66831413b8a5f741b482d814e3e71ef1f782d7f0829bbd82 (line
11).

## The dry runs before it

Two dry runs preceded it; their logs are not part of this record.

- d1, on 01214de with the driver at sha256
  add1d47d24a0cf972b236dc27fae66652402585406960fcd042128b525668a89, ended
  "no" with exit 1: 144 checks and controls as expected, 7 "no", 0
  FINDING. Two causes:
  - The driver (5 of the 7): its list of the repair's test names left
    out `package::tests::repair::a_cell_formula_in_the_shifted_sheet_is_repaired`,
    so each "named repair tests printed ok" check (host and i686, with
    `refs` and `rowcol` and with every feature) and "the named list holds
    exactly 24 names" read "no". The test itself ran and printed ok.
  - The code (2 of the 7): "doc (none) exits 0" and "doc (refs) exits 0".
    The error catalogue's paragraph for the repair in `package.rs`
    linked `Package::set_reference_repair`, which exists only with
    `rowcol` and `refs`, so `cargo doc` with `-D warnings` failed on a
    broken intra-doc link without them. The gate's own doc step builds
    with every feature and passed.
- Ruling F fixed them: the link written as plain backticks in a new
  commit, fdf4bea, one `//!` line and no code byte (F 1); in the driver
  (F 2), the missing name added, the commit chain taking fdf4bea as HEAD
  with checks that it names `package.rs` alone and changes `//!` lines
  alone (gate.log lines 693 and 702, with the control at line 704), the
  scans and the privacy count over six commits, and the `2>/dev/null` on
  the harness loop's `ls` removed. The driver's diff from d1's copy is 37
  lines (14 out, 23 in); its sha256 is now the one above.
- d2, on fdf4bea with the fixed driver, ended "yes": 156 checks and
  controls as expected, 0 "no", 0 FINDING, exit 0. The logged run
  followed on planning's word without another stop.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots `<target-root>`, `<run>`, `<phase>`, `<repo>`, `<corpus>` and
`<home>` are declared in the log's first lines. The driver checks its 31
tools with `command -v` before it makes its directory and refuses an
empty tool list (`specs/0051` ruling L); it reads JSON with
`python3 -I -B`.

## gate.log

"gate log checks all as expected: yes" (line 10171), "FINDING lines: 0"
(line 10168), "checks and controls not as expected: 0" (line 10169); 156
lines read as-expected, 33 of them controls.

- The environment line: "ANTHROPIC_API_KEY is unset" (line 620), mount
  propagation shared (line 623), one keepalive process (line 627).
- The commits: the chain from fdf4bea to e2e7a5b, each with one parent
  (lines 651 to 659); the work tree clean at the start (line 661) and at
  the end (line 10162).
- The four doc commits (lines 663 to 683): each one's numstat, its
  blobs' sha256 against the briefs', and rule GN for every file.
- The fix commit: "names crates/emend/src/package.rs alone" (line 693);
  "changes one line out and one in, each a //! line" (line 702).
- The code commit: "names the eleven files alone" (line 730); of
  Cargo.lock and every Cargo.toml, ref-survey's manifest alone changed
  (line 733), and there only emend's features gained `rowcol` (line 747);
  "lib.rs: the shift module alone, under rowcol or refs" (line 763); the
  repair module, its use and its re-export under `rowcol` (and `refs`
  for the report) in `package.rs` (line 775); emend depends on
  `quick-xml` and `zip` alone, `refs` and `rowcol` are `[]`, no default
  feature (line 793); no gate file changed (line 821).
- The gate: 9 PASS (line 840).
- The tests: with `refs` and `rowcol`, 705 on the host (line 1567) and
  on i686 (line 3632); with every feature, 1305 on both (lines 2891 and
  4956); the 24 repair tests by name printed ok in each of the four runs
  (lines 1568, 2892, 3633 and 4957), the every-feature runs being the
  defined names' tests with `metadata` on; the survey's tests 5 on both
  (lines 2908 and 4973).
- clippy and doc with `-D warnings` with no feature, `refs`, `refs` and
  `rowcol`, and every feature, each exit 0 (lines 4985 to 5016); clippy
  over the refs probe, the rowcol probe with `rowcol` and with
  `rowcol,refs`, and ref-survey, each exit 0 (lines 5020 to 5033).
- `scripts/msrv.sh`: PASS msrv 1.89, eight commands each exit 0, test
  counts 545, 1305, 545, 1305 (lines 8837 to 8839).
- The size (lines 8980 to 8987): recorded in the size record.
- The round trip, 39 workbooks (line 9008), each axis exit 0 and
  `round_trip_whole yes`, the totals as ruled (other differences 0,
  texts compared above 0, sheets tried = written + refused, none
  unreadable), no sheet refused by the second write, every refused sheet
  refused with the repair off too:

  | Axis | Tried | Written | Refused | Compared | Equal | Case only | Other | edge_removed | Groups unshared | gate.log |
  |---|---|---|---|---|---|---|---|---|---|---|
  | rows | 112 | 68 | 44 | 267903 | 267903 | 0 | 0 | 0 | 0 | 9534 to 9540 |
  | columns | 112 | 69 | 43 | 268208 | 268207 | 0 | 0 | 1 | 0 | 10076 to 10082 |

- The fidelity harness over every first output against its input (68 on
  rows, 69 on columns): each comparison exit 1 (entries differ), none 2;
  0 entries not identical outside a worksheet, the workbook, the content
  types, the workbook's relationships and the calculation chain (lines
  9547 to 9550 and 10089 to 10092). Entry statuses over every
  comparison: rows 126 changed, 6 dropped, 1447 identical, 10
  recompressed; columns 128 changed, 5 dropped, 1501 identical, 3
  recompressed.
- The round trip's controls: an empty corpus exits 1 and reads
  `round_trip_whole no` (line 10115); planted totals where tried is not
  written + refused are refused (line 10117); a generated, fictional
  pair of workbooks compared on columns puts a last-column reference
  made `#REF!` under `edge_removed` and a moved reference under other
  (line 10139), and on rows puts both under other (line 10146); the
  harness reader reports exactly the one planted entry outside the
  allowed names (line 10094).
- The text scans over the six commits' messages and the range's files:
  no non-ASCII byte, no U+2014 (lines 10149 and 10150).
- The privacy range scan: "privacy: 6 commit(s), 3201 blob(s) scanned,
  0 finding(s)" (line 10156).
- The "1 ignored" in the crate's test results is the existing
  `archive::tests::zip64_replace_in_an_archive_over_4_gib`, ignored by
  design. The lines holding "warning" are the clippy and doc commands'
  `-D warnings`; no compiler warning is printed. No line holds "null
  byte".

## edge_removed (ruling E 1, F 4)

`edge_removed` counts a text that differs after the round trip and whose
input holds a reference at the axis's last row or column: broader than a
reference the insertion removes, since an area ending there that the
insertion grows and clips, and the deletion then shrinks, would count
too (ruling F 4). The one text it counts, on the column axis in workbook
3084c0591814, is a removal: a defined name's relative cell reference in
the last column, which the insertion at column B wrote as `#REF!`. That
was read on 2026-12-09 before the code commit, in a development run
printing span kinds and index flags only; gate.log shows the count, not
the kind of change.

## Outside the run's checks

Accepted as built by ruling E 4, for P3's documents: macro sheets are not
repaired; the repair-only pass over the other worksheets is the shift's
pass with a shift that moves nothing, so it inherits that pass's
explicit-reference and row-order refusals (none fired on the corpus); a
data table's `r1` or `r2` change counts in `references_changed` and not
in `formulas_changed`; a rule re-anchored off the grid is refused with
"an unshared formula would leave the grid"; a text the repair changed is
written with `&`, `<` and `>` escaped and a carriage return as `&#13;`,
quotes and apostrophes as they are, while a member of an unshared group
is written through the existing unshare path's full escape, as with the
switch off.

D 2 as written (the workbook read of defined names under
`any(metadata, all(rowcol, refs))`) changed the switch-off behaviour and
was replaced, by ruling E 2, with a reader of the names' texts that the
write runs only with the repair on.

The LibreOffice comparison and the opening of the outputs in LibreOffice
are P3's.

The record files (this README, independent-check-1.md, the round-trip
files and the size record) are not read by gate.log's scans, which ran
before they existed; they are read by the privacy scan and the ASCII and
U+2014 greps run before the record commit.

## Independent check

The answer of a fresh subagent given only the spec, the diffs, this
README in draft, gate.log, the round-trip files and the size record is
committed verbatim as `independent-check-1.md`.

The check read this README and the size record in draft, with planning's
question on `shift_worksheet_from` put to it directly. Its answers:
question 1 PARTLY, question 2 NO (no path writes a formula twice or skips
the unshare bookkeeping, as far as the diff shows), question 3 PARTLY,
question 4 PARTLY. After its answer three statements it found inexact
were corrected, and nothing else changed but the answer's sha256 in the
files table and this paragraph:

- the escaping of a changed text under "Outside the run's checks" (the
  carriage return, and the unshare path's full escape for members);
- the harness reader's control, which reports the planted entry's
  status, not its name;
- the size record's line numbers of the build commands (8843, 8882,
  8910 and 8938, not "8858 to 8943").

Its other notes stand in its answer and are not acted on in this record.
One is answered by the code at fdf4bea, outside the diff's context: the
member arm it could not see the head of runs only when the member's row
is kept (`dropping.is_none()`), so a deleted member is never repaired,
counted or refused. The rest are open for planning: `groups_unshared`
does not count a group the shift unshares because its master's row is
deleted; no fixture holds a chart or a pivot cache, so `chart_parts` and
`pivot_caches` are untested, and charts are found by content-type
Overrides alone; no test runs a group the shift itself unshares, or a
member carrying its own text, with the repair on; a write with the
repair on and no shift accepts other edits, an interpretation of ruling
C 1; the empty fixture `ctl-harness0.tsv` is written but unused, so the
harness entry check would pass on empty per-file outputs, guarded only
by the exit-code count; the refused-without-repair check has no control;
the harness's allowed names cover every worksheet; the dry runs' figures,
ruling F's content and the development reading of the `edge_removed`
text have no primary among the files it was given.
