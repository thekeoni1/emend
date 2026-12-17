# specs/0067 P1b logs: the office_oxide measurement

specs/0067-ironcalc-comparison.md, Amendment 1, and planning's rulings D
and E, with ruling F as planning's message gives it (planning writes F
into the spec after this record; the message is not in the repository).
`<phase>` is `<home>/.cache/emend-build/0067-p1b` and `<corpus>` is
`<home>/emend-testing`.

The commits of P1b, oldest first, read with `git log --format='%h %s'`
when this record was written; the run log shows none of these subjects:

- 524b02c specs/0067 P1b: commit planning docs (0067 ruling C, P1 verification; ROADMAP)
- 839c78a specs/0067 P1b: commit planning docs (0067 ruling D)
- 1f7ee82 specs/0067 P1b: office-oxide-roundtrip, the runner label, the record script
- 107d8ff specs/0067 P1b: commit planning docs (0067 ruling E)
- df82441 specs/0067 P1b: the record splits changed entries by part (ruling E)

Planning's word for the logged run (ruling F 2, by message) named the
tip df824418d9c0c6c679c3a620822890808d45c9d7, the driver's sha256 and
the mode `logged`. The logged run was made once, with the working tree
clean at df82441.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run | 6326e05c4416655f5f1a4e664ee3308d29243a5462c430ca7aa720886635b4da |
| 0067-p1b-run.sh, the driver of d1 and of the logged run (`<phase>/0067-p1b-run.sh`) | 688c18d72dcc5aa12958ee043c4df47b3f2d5c024eb4b02cb6df25e8ffbc163a |
| dry-d1-run.log, dry run d1 at 1f7ee82 | 7baaeaa56db5a7b2db2f386d5972b1e2468e116352398d89aea05651af43526c |
| design-note.md, the design note planning accepted by ruling D | 4542cb37ff7b132799e5db48978ed9e4876bbef04e9383eb3c3f01f3bee45697 |
| records/compare-office-oxide-2026-12-17-df82441.md, the record | 9bc90ddd13f6f2dad551a5960e46e15f2fe399908972f5ed3a9cf4d03d440653 |
| d1-split-check.md, the record script at df82441 run by hand over d1's files (ruling E 3) | 18d5a6dab0f944343c6b5ebf33eee2390efa3f91c71c82b88f4623dce2a4ef54 |
| independent-check-1.md | its header names the answer's sha256 |

The dry run d1 ran over five ids, chosen by the implementing session
(three xlsx, one xlsm, one xltx; the log does not show the extensions),
with the two stub tools. It ended with every check as expected (47; 0
"no", 0 FINDING, 0 STOP, exit 0). It ran at 1f7ee82, before ruling E's
split, so its draft record has no split section. Ruling E's split was
then checked on d1's files outside the driver, and ruling F 1 lets the
logged run's own sum check stand in for the by-hand control made then.
d1-split-check.md is that hand run's output; it differs from d1's draft
by the split section alone (24 = 5 + 19 + 0 and 29 = 5 + 19 + 5 over
the five).

## The logged run

It went from 2026-12-17T19:04:18Z to 2026-12-17T19:20:57Z (run.log
lines 2 and 826) and ended with exit 0 (line 828). The summary (lines
818-821): FINDING lines 0; checks and controls not as expected 0; STOP
lines 0; "run log checks all as expected: yes" (line 827). 44 lines end
": as-expected" and none ends ": no".

- HEAD descends from the ruling D doc commit 839c78a; crates/ and the
  root Cargo.lock are unchanged since it (lines 15-23); the root
  Cargo.lock is unchanged after the builds and the tree is clean after
  them (lines 326, 328).
- The root workspace's metadata holds no office_oxide package, and the
  root manifest's exclude names tools/office-oxide-roundtrip (lines
  51-52).
- office_oxide: the newest stable and newest version 0.1.17, pinned and
  locked (lines 114-120).
- Licences: "packages 54; on this host 43; refused 0" (line 178); no
  cc, cmake or bindgen on this host or in the whole tree for any target
  (lines 243-246); office_oxide has no build script (lines 247-248); no
  Compiling line names cc (line 305).
- The runs (lines 331-505), scripts/passthrough-run.sh, timeout 600 s,
  memory 4096 MiB, LibreOffice localhost/emend-lo:25.2.3-2-deb13u6,
  host, 39 workbooks each: emend roundtrip, emend edit, office_oxide
  roundtrip and office_oxide edit each 39 ok. No office_oxide error, so
  the error-line checks (lines 460, 504) ran over no row; their control
  read as expected (line 505). The outputs stay in
  `<corpus>/runs/2026-12-17-df82441-0067-logged-<op>-<tool>`.
- The record (lines 506-817): the second totals over the 27 ids
  (lines 507-509); 299 lines (line 811); no byte outside ASCII and no
  home path (lines 812-813); none of the manifest's original names
  outside the scripts' own text, one found in that text and left out,
  with a planted control (lines 814-817). The record generator's split
  sum check passed: it stops on a mismatch, and it exited 0 (line 810).
- `<run>/target`, 229M, removed last (lines 824-825).

## The figures (the record)

Over the 39 workbooks:

| op | tool | ok | identical | recompressed | changed | dropped | added | LibreOffice ok |
|---|---|---|---|---|---|---|---|---|
| roundtrip | emend | 39 | 1045 | 0 | 0 | 0 | 0 | 39 |
| edit | emend | 39 | 1006 | 0 | 39 | 0 | 0 | 39 |
| roundtrip | office_oxide | 39 | 2 | 745 | 298 | 0 | 0 | 39 |
| edit | office_oxide | 39 | 2 | 706 | 337 | 0 | 0 | 39 |

The changed entries, split (ruling E), over the 39:

| op | tool | changed | content types | relationships | other |
|---|---|---|---|---|---|
| roundtrip | emend | 0 | 0 | 0 | 0 |
| edit | emend | 39 | 0 | 0 | 39 |
| roundtrip | office_oxide | 298 | 39 | 259 | 0 |
| edit | office_oxide | 337 | 39 | 259 | 39 |

Over the 27: emend roundtrip 870 identical, edit 843 identical and 27
changed (all other); office_oxide roundtrip 2 identical, 625
recompressed, 243 changed (27 content types, 216 relationships, 0
other), edit 2, 598, 270 (27, 216, 27). No dropped or added entry in any
run.

The record's sentences on what office_oxide's save does are marked
there as a reading of the 0.1.17 source, beside the documentation's
"verbatim" sentences, with no conclusion (ruling D 5). The two quoted
sentences were read by the implementing session from office.oxide.fyi's
getting-started page for Rust and docs.rs's page for
`office_oxide::edit::EditableDocument` on 2026-12-17; the second is also
the doc comment of 0.1.17's `src/edit.rs`, lines 14-15. No log shows
them.

## Findings of the independent check, recorded and not fixed

- The tool writes the library's full error (`{e:?}`) to its stderr file
  in the corpus run directory, as the design note said; the driver
  prints only the call and the variant. No office_oxide error occurred.
- The record script has no blank line between `part_class` and
  `VERDICTS` (cosmetic).
- The split was never run over a stub's rows (d1 ran before it);
  ruling F 1 accepts the logged run's sum check instead.
- The name check reads "0 1": one manifest original-name stem occurs in
  the record because the generator's fixed text holds it as an ordinary
  word, and it is left out by design, as in records/logs/0059-p1.
