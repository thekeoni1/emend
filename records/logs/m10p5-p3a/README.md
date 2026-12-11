# Milestone 10 part 5 P3a: Excel's removal forms, the General rule, the second set

Spec: `specs/0058-excel-check-and-release-0-2-0.md`, planning's rulings G,
H and I (committed in d3604d5 and bca3e19). Planning's word for the
logged run came by message with one addition (case 2's cell A12) and is
written into specs/0058 as ruling J after this record commit.

| Role | Commit | Subject |
|---|---|---|
| base | a8b8ddb | M10 part 5 P3: commit planning docs (0058 rulings D to F, P2 verification, P3 brief; ROADMAP) |
| doc | d3604d5 | M10 part 5 P3a: commit planning docs (0058 rulings G and H; ROADMAP) |
| doc | bca3e19 | M10 part 5 P3a: commit planning docs (0058 ruling I) |
| removal | 95aded1 | M10 part 5 P3a: a sheet removal writes Excel's own forms (0058 rulings H 3, I) |
| General | a023d65 | M10 part 5 P3a: autofit's General rule fixed to Excel's (0058 rulings H 4, I 3) |
| set | 81df77a | M10 part 5 P3a: the Excel set's additions (0058 rulings H 5, I 4) |
| set | 78faaee | M10 part 5 P3a: case 2 asks two references joined by the range operator |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the logged run on 78faaee: the environment, the free space and the corpus count; the six commits on a8b8ddb; the gate; the crate's tests with every feature on the host and on i686, the new tests by name; the generator's, the survey's and the comparison's tests; two generations; every output against its input; case 2's output beside Excel's own delete; every output opened by LibreOffice; the stage and its zip; the size figures; the removal over the corpus (counts alone) and LibreOffice opening its outputs; the text scans and the privacy scan; the tree at the start and the end; the run's target removed | 19cc03fe457cb58514ce58dbc284de608717ac391ac25af5a7db26449e6fac05 |
| m10p5-p3a-verify.sh | the driver as run | 53b7ac4ff746b774a7d615e4038d012af1975f1c999a9ccb55b63803a49bbaf4 |
| manifest.txt | the stage's `manifest.tsv`, byte for byte (renamed: the gate's hygiene step refuses a tracked path ending `.tsv`) | 217f29b76126c7c914faafa784ca69230704fe9dbc38329aba00703f157ba509 |
| checklist.txt | the stage's `checklist.txt`, byte for byte | d9de2822c35cac0a67336c7aaf45116eed69c2c9f153cd87b6c35b3e1cf2261f |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | named in the commit message |

The size figures are in `records/size-m10p5-2026-12-11-78faaee.md`.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots are declared in the log's first lines. The two lines of the driver
holding `/home/` hold it as the scan's pattern, not as a path.

## Dry runs, one logged run

Three dry runs went before the logged one, under the phase directory, not
committed:

1. d1, driver bb080d25..., log 937759d927cc1e0810cf73e05265c9298edc8fc5e39bc2ae406454c00de2ed2b:
   stopped at its corpus count. The driver counted the files ending
   `.xlsx` and found 37; the corpus directory holds 39 workbooks, two
   with another extension. The fix counts every file directly under it,
   as P2's driver did.
2. d2, driver 1b7d73c6..., log fff1cbf574c29165650f46e13cdbbb93c3a23fe9f76167c37ba04d259a77481d,
   at 81df77a: 186 as-expected, 0 not, 0 FINDING. Reported to planning
   (STOP 2).
3. d3, driver 53b7ac4f... (this record's), log 0d29d4b530969aa55dd4c0b83992237afdfb9161af1f3c6bbe0862dddae4252a,
   at 78faaee: 190 as-expected, 0 not, 0 FINDING. From d2 the driver
   changed only for case 2's cell A12: the sixth commit's subject and
   files, the count of commits, the items (407) and case 2's items (15).

The logged run ran once, with the corpus work directory as the stage
root, where no `excel-check-m10-p3a` name stood before it.

## The summary

gate.log: started 2026-12-11T21:38:26Z (line 2), ended 21:54:25Z (line
4999), "gate log checks all as expected: yes" (line 5000), "FINDING
lines: 0" (line 4997), "checks and controls not as expected: 0" (line
4998), "script exit status: 0" (line 5006). After the driver's print of
itself (633 lines), 190 lines end "as-expected", 5 of them controls;
none ends ": no". The driver as run has sha256 53b7ac4f... (line 11),
equal to `m10p5-p3a-verify.sh` here.

## What the log shows

- 212 GiB free, over the 40 GiB stop (lines 650, 651); the corpus
  argument directly holds the 39 workbooks (line 654); ANTHROPIC_API_KEY
  unset (line 655); the tree clean at the start (line 663);
  a8b8ddb..HEAD holds exactly 6 commits (line 671); no Cargo.lock or
  Cargo.toml changed (line 814).
- The gate printed PASS for each of its nine steps (line 827).
- emend with every feature: 1389 tests on the host (line 2235) and 1389
  on i686 (line 3654), none failed, the new tests passing by name on
  both; the two targets ran the same number (line 3667). The generator's
  tests, 6 passed (line 3685); the survey's, none failed (line 3733); the
  comparison's test, PASS, 19 ok and no FAIL (line 3756).
- Generation 1: 8 inputs (3 by substitution), 13 cases, 13 outputs, 407
  manifest items (line 3778); the two generations hold the same 23 files
  (line 3830); case 2 reads 15 items and the Numbers sheet 48 more (line
  3927); the checklist holds 25 lines to fill (line 3930).
- Every output against its input with tools/xlsx-diff touches exactly
  its listed entries, every other entry identical (lines 3979 to 4586);
  c02-remove now also changes `xl/charts/chart1.xml` (line 4136).
- Case 2's output (lines 4590 to 4622): every form Excel's own delete
  wrote is what emend writes (lines 4607 to 4615); the inferred forms,
  which the second check asks, are as ruled (lines 4616 to 4620); A12,
  `SUM(Gone!B2:Gone!B4)` in the input, is written `SUM(#REF!:#REF!)`
  (line 4601).
- LibreOffice headless opened every output, 13 ok (line 4641).
- The stage holds exactly the 24 listed files (line 4676); the corpus's
  39 workbooks were hashed and no staged file has one's sha256 (lines
  4706, 4707); the zip holds every staged file once, stored, and tests
  clean (line 4713).
- Sizes (lines 4716 to 4907): the format probe 989576, the recorded
  figure; the budget 456360 under the ceiling 458752 (line 4904); the
  refs and autofit costs printed beside the recorded ones (lines 4905
  to 4907). See the size record.
- The removal over the corpus, counts alone (lines 4911 to 4963): as many
  sheets tried (112), written (99) and refused (13 at the call, 0 at the
  write) as 0056 P2's run; no text lost; chart series formulas now
  rewritten (chart_formulas_changed 11). chart_parts reads 0 here and 7
  in 0056 P2's run, but 95aded1 changed what it counts: there, every
  chart part a removal left, its series unrewritten; here, only a chart
  part whose series formula could not be read. The two are not like for
  like. LibreOffice opened all 99 outputs (line 4963).
- The privacy scan over a8b8ddb..HEAD scanned 6 commits with 0 findings
  (line 4985); the tree clean at the end (line 4992); HEAD did not move
  (line 4993); no NUL warning in any output (line 4995).
- The run's target, 3825373184 bytes, removed last by
  `rm -r "${TARGET:?}"` (lines 5001 to 5005).

The stage, never committed: `<stage-root>/excel-check-m10-p3a-2026-12-11/`
and its zip, 137785 bytes, sha256 a9632da284a32eabe572542bd1b72289b76b4d90f9926e9b6456df014f3ca365 (line 4715). This is what the
maintainer carries to the Excel machine for the second check.

## After this commit

The implementing session's development build under the phase directory
is removed by the form of ruling E 3, its size printed first; the report
to planning gives the figures.

## Independent check

`independent-check-1.md` holds the answer of a fresh subagent, verbatim
under a short header: Q1 PARTLY, Q2 YES, Q3 PARTLY. After it, this record
changed in one place only: the corpus paragraph above, which now says
that chart_parts changed meaning (its Q3 point). Its other points stand
for planning:

- The P3a design note (STOP 1) and the counts' renaming proposal that
  ruling I 3 and I 6 point to were not among its inputs, so it checked
  the General rule against the code's own doc comment and the counts
  against the diff. The diff adds sheet_ranges_changed and
  chart_formulas_changed and gives chart_parts its new meaning.
- Resting on the implementing session's account alone: that the stage
  root was the corpus work directory (the log scrubs it to
  `<stage-root>`); the dry runs d1 and d2, their drivers and logs, which
  stay under the phase directory and are not committed (d2's log hash is
  the one planning verified at STOP 2).
- The label at gate.log line 3927 says "24 more" where the value checked
  is 48 (8 widths and 8 cells in each of 3 cases). The label predates
  ruling J and was left, as J 3 allows only the named constants to
  change.
