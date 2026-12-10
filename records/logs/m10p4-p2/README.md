# Milestone 10 part 4 P2: the autofit feature

Spec: `specs/0057-autofit.md`, "Phases" P2 and "P2: the brief's points",
with planning's ruling D (committed in a6d5d09), ruling E (ffbd6e6) and
ruling F (8e18444). Planning's ruling G, the word for this logged run,
was given in planning's message of 2026-12-10 and goes into the spec
after this record commit.

| Role | Commit | Subject |
|---|---|---|
| base | 3ee66b2 | M10 part 4 P1 record: gate log, driver, generator, survey, check |
| doc, ruling D and the P2 points | a6d5d09 | M10 part 4 P2: commit planning docs (0057 ruling D, P1 verification, P2 points; ROADMAP) |
| doc, ruling E | ffbd6e6 | M10 part 4 P2: commit planning docs (0057 ruling E) |
| code | 391f31b | M10 part 4 P2: the autofit feature |
| doc, ruling F | 8e18444 | M10 part 4 P2: commit planning docs (0057 ruling F) |
| fix, ruling F | e38e794 | M10 part 4 P2: ruling F fixes (currency signs render, no styles part) |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line; the five commits, the three doc commits' blobs against planning's hashes, the code commit's nine files and the fix commit's three; the lock, emend's tree, the feature line, no default line, the width table unchanged; the public API as built; the gate; the autofit tests by name and count on both targets and the two tools' tests; the whole suite in parallel; clippy and doc in three feature sets and clippy of the size probes; `scripts/msrv.sh`; the size figures; the survey over a fictional workbook with its controls; the text scans, the email scan, the privacy range scan, the tree at the end, the null-byte scan | 11e657006f7622d1a3153fff97e8200ed7855989e0311217b0be8b45ce15fc96 |
| m10p4-p2-verify.sh | the driver as run | b1d84e01a21b6557836c09e92ff349946c60bc971f1c6394c3f34136eb6d28fe |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | dc5c98922f27814758bfa7a21e6ad62ae21bfb7abdbef2a6db30e53bd1f7f833 |

The size record is `records/size-m10p4-2026-12-10-e38e794.md`.

gate.log was written by one logged run on e38e794 from
2026-12-10T19:24:00Z to 19:32:37Z (lines 2 and 6417), "script exit
status: 0" (line 6419). It prints the driver as run with its sha256 (line
10), the same as `m10p4-p2-verify.sh` here. No corpus was read (point
11): the survey ran over a fictional workbook the driver writes, kept
under the phase directory with its output and never committed.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots `<target-root>`, `<run>`, `<phase>`, `<repo>` and `<home>` are
declared in the log's first lines.

## gate.log

"gate log checks all as expected: yes" (line 6418), "FINDING lines: 0"
(line 6415), "checks and controls not as expected: 0" (line 6416). 102
checks and controls print as-expected, 22 of them controls; none prints
"no".

One label in the log is stale: the msrv check at line 6193 says "1374
with every feature", but the value it compares is the driver's
`WANT_MSRV`, `0 |0 |0 545|0 1376|0 |0 |0 545|0 1376|` (line 91), and the
value read is the same (line 6192). The driver's update for ruling F
changed the expected value and not the label's text.

Three dry runs came before it. Their logs are not part of this record;
the figures below are as reported to planning before this run.

- d1, on the code commit 391f31b with the driver
  `m10p4-p2-verify-d1-dd36a177.sh`: 89 as-expected and 2 "no", both the
  driver's own. It expected a `default = []` line the manifest does not
  have (no default line is what leaves every feature off), and its
  reader of `probe-zip-xml`'s figure split four matching lines of the M8
  size record wrongly. The driver now checks that no default line exists
  and uses part 3 P2's reader, each with a control.
- d2, the same commit, the driver 538ea5f8: 95 as-expected, 0 "no", 0
  FINDING lines. Planning's ruling F followed.
- d3, on e38e794 with the driver as committed here: 102 as-expected, 0
  "no", 0 FINDING lines.

## The API as built

The feature `autofit = ["dates", "read"]` (ruling E; gate.log line 694,
checked at line 695),
off by default, with no dependency outside the crate (lines 688 to 691);
`pub mod autofit` behind it (line 712). The five public items (line 708):

- `pub fn autofit::text_width(text: &str, font: &Font, default_font: &Font) -> f64`:
  the column width a text needs, its longest line measured as a cell's
  text is, at most 255.
- `pub struct AutofitReport`: eight `u64` counts (line 715):
  `columns_set`, `cells_measured`, `merged`, `wrapped`, `rotated`,
  `estimated`, `substituted`, `unread`.
- `Package::fitted_column_width(&mut self, part: &[u8], column: u32) -> Result<Option<f64>, Error>`:
  records no edit.
- `Package::autofit_column(&mut self, part: &[u8], column: u32) -> Result<Option<f64>, Error>`:
  records the width through `set_column_width`, so the one-edit rule of
  `specs/0055` treats it as it treats that call; no width and no edit for
  a column with no measured cell.
- `Package::autofit_columns(&mut self, part: &[u8]) -> Result<AutofitReport, Error>`:
  every column holding a measured cell, in one pass over the part.

A column outside `1..=16384` is refused with the core's "a row or column
index or count is out of range" (the constant made `pub(crate)` in
`package.rs`, the code commit's one line there), a part the input does
not hold with "no such part".

## The 21 choices and ruling F

The implementing session listed 21 places where the spec left the code a
choice. Ruling F accepted 18 as built (F 1), let choice 10 stand for P2
and rule again at P3 (F 4), and changed two, choices 8 and 13 (F 2 and
F 3), which the fix commit e38e794 makes, each with a test. Each item's
description of the code before ruling F is the implementing session's;
the range's diff shows the state after it.

1. General does not count a minus sign in its 11 characters. Accepted.
2. General goes to scientific form below 1E-4: `0.0001`, `1E-05`.
   Accepted; part 5's Excel check looks at it (ruling F 7).
3. The scientific mantissa takes the places that fit: `1.23457E+11`.
   Accepted.
4. Rounding is a half away from zero on the shortest decimal that reads
   back: 1.005 at two places is 1.01. Accepted.
5. A section with no date field is written from the serial itself, so
   0.75 in built-in 18 is "6:00 PM"; a serial `dates` refuses in a
   section with a date field, and any negative serial, is General.
   Accepted; part 5's Excel check looks at a negative serial.
6. The built-ins are rendered by Excel's en-US codes (14 `m/d/yyyy`, 22
   `m/d/yyyy h:mm`, 37 to 40, 45 to 47); an elapsed bracket only in 46.
   Accepted.
7. The estimate counts the first section's characters as written,
   brackets and quotes included; ids with no fixed en-US code count 0.
   Accepted.
8. A code with an unquoted `$` was class other and estimated. Changed:
   the class test counts the reader's plain literals (`$ - + ( ) : ! ^ &
   ' ~ { } < > =` and the space) and the euro, pound and yen signs as
   part of a fixed or percent code, so `$#,##0` renders as `$1,234`; the
   survey's rule changes the same way, for P3's run. `[Red]General`
   stays estimated.
9. `_x` is written as `x`, `*x` as nothing; a negative value takes the
   second section without its sign, zero the third; more than four
   sections are estimated. Accepted.
10. Merged areas are read with `Package::sheet_settings`, so what it
    refuses, the fit refuses. Stands for P2; P3's corpus run counts the
    sheets the fit refuses and planning rules again on that figure.
11. The shared strings are read whole. Accepted.
12. A style index past `cellXfs` refuses the fit with the core's style
    error. Accepted.
13. A workbook with no styles part was measured with a font of no name
    (Liberation Sans, substituted, maximum digit width 8). Changed: it is
    measured as Calibri 11, the font Excel gives such a file, and its
    cells are not counted as substituted.
14. Each cell is counted once, in the first that holds of merged,
    wrapped, rotated, unread, measured; a cell with no value is in no
    count. Accepted.
15. "Substituted" counts measured cells, not fonts. Accepted.
16. Any `textRotation` other than 0 is rotated, 255 included;
    `shrinkToFit` is measured as usual. Accepted.
17. An indent adds three maximum digit widths a level, whatever the
    horizontal alignment. Accepted; part 5's Excel check looks at it.
18. A `t="d"` cell is measured as its stored text, an error as its text.
    Accepted.
19. Lines break at LF, CR and CRLF; a control below U+0020 counts
    nothing; U+007F to U+009F count the mean advance. Accepted.
20. Pixels are rounded up with 1e-9 of slack; the maximum digit width is
    at least 1. Accepted.
21. `text_width` returns a column width, not pixels. Accepted.

## Pending edits

The fit reads the worksheet as the input holds it: a cell, style or
merge edit recorded and not yet written is not seen, and the module's
documentation says so and gives the route: write, open and fit, or
`text_width` as values are set. Ruling F 5 keeps it so for this part and
does not build an overlay of the recorded edits.

## Sizes

From `records/size-m10p4-2026-12-10-e38e794.md`: the format probe without
the feature 989480 section bytes, checked (gate.log line 6314); the
budget 989480 - 533216 = 456264, 2488 under the ceiling 458752, checked
(line 6315). The feature's cost, printed and not checked: 103276 over the
core, `read` and `dates` coming with it (line 6312), and 53172 over a
build that has `read` (line 6313).

## Checks beside the sizes

- The gate: nine PASS lines (line 728).
- The 34 autofit tests pass by name and count on the host and on
  i686-unknown-linux-musl (lines 774, 775, 819 and 820); width-table's 6
  and autofit-survey's 7 tests pass (lines 836 and 852); the whole suite
  with every feature, threads in parallel, exits 0 (line 2247).
- clippy and doc for `emend` with no feature, `autofit` and every
  feature exit 0, and clippy of the size probes with `autofit` (lines
  2251 to 2275).
- `scripts/msrv.sh`: the eight commands exit 0, 545 tests with no feature
  and 1376 with every feature, on both targets (lines 6192 and 6193; see
  the stale label above).
- The survey over the fictional workbook gives exactly the expected
  lines, its font list grown by Times, Courier and Bitstream Vera Sans
  and a currency code defined (line 6378), with six controls (lines 6381
  to 6386).
- The text scans (lines 6389, 6390), no Claude-Session line (line 6394),
  the email scan of the driver (line 6397), and the privacy range scan
  3ee66b2..HEAD: 5 commits, 0 findings (line 6401). The tree was clean
  at the start and at the end (lines 577 and 6407).

## Independent check

`independent-check-1.md` holds the answer of a fresh subagent given only
the spec, the range's diff, this README as a draft, gate.log and the size
record, verbatim under a short header. It answered PARTLY, YES with two
caveats, and PARTLY. After it, and before the record commit, this README
and the size record were changed where it found them wrong or
unsupported, and nothing else: the feature line's citation (694, its
check 695); ruling F's count of choices (18 accepted, choice 10 standing,
2 changed); the size record's dry-run probe totals, replaced by ruling F
6's costs; its pointer to another size record, made general; its Profile
line, which now cites the doc commits' file list (line 680) as well.
Its other points stay open for planning: point 9 (a malformed sheet may
be refused first by `sheet_settings`, not by `cells`; no test), point 8
(the one-edit rule asserted in a doc comment, no test), the test
`the_maximum_digit_width_is_7_for_calibri_11_and_arial_10`, whose "15
points" case measures 11 points, the lib.rs scope wording made in P2,
the stale msrv label, and the record files' scan, run before this commit
and not in gate.log.
