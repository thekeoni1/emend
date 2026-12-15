# Milestone 11 part 6 P3a: round 2's set, the fixes of ruling G, the corpus measure, the stage

Spec: `specs/0066-excel-check-and-release-0-3-0.md`, planning's ruling G
(in the spec at 02f701f) and the P3a brief. Planning's word on dry run 1
is ruling H, sent by message; it is written into the spec after this
record, so the tree stayed clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (P3 record) | 1e85fa0 | M11 part 6 P3 record: round 1 as it came back, the comparison, run log, check |
| doc (ruling G) | 02f701f | M11 part 6 P3a: commit planning docs (0066 P3 verification, ruling G; ROADMAP) |
| G 2 | 61f707d | M11 part 6 P3a: PMT with numerator and denominator divided by the growth (0066 G 2) |
| G 2 (clippy) | ed5f721 | M11 part 6 P3a: the PMT test's two doubles by their shortest text (0066 G 2) |
| G 3 | 2de74d6 | M11 part 6 P3a: a merged range is read as any other area (0066 G 3) |
| G 4 | c3f54df | M11 part 6 P3a: a name inside a name's text is looked up in its holder's scope (0066 G 4) |
| G 5 | bf995f5 | M11 part 6 P3a: an area reduced inside a name's text is refused as name_area (0066 G 5) |
| G 6, G 7 | f53c09a | M11 part 6 P3a: round 2's set, the probe workbooks and the new probes (0066 G 6, G 7) |
| G 8 | 6d5618a | M11 part 6 P3a: the opener's repair retry and the comparison's new classes (0066 G 8) |
| G 10 | eddd84b | M11 part 6 P3a: calc-survey's cell sink, for the corpus measure (0066 G 10) |
| G 10 | dd9cb97 | M11 part 6 P3a: the cell sink hashes a sheet's name by FNV-1a (0066 G 10) |

The subjects are pasted from `git log --format='%h %s'`. The log checks
each of the ten commits on 1e85fa0, their files and messages, and the
doc commit's two hashes by rule GN. No file of the core (crates/emend)
changed, so the core's budget is not measured.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at dd9cb97 (ruling H 2) | b352c2f7b1afd03da9de6a2d24306ee688d218b6256f09ff286a79e681df2635 |
| m11p6-p3a-run.sh | the driver of the logged run | 5c23c03387b1d8ebcf19d737ab189137a5aae6431c9a43a5954b8395a412f849 |
| m11p6-p3a-run-dry2.sh | the driver of dry run 2 (the same bytes) | 5c23c03387b1d8ebcf19d737ab189137a5aae6431c9a43a5954b8395a412f849 |
| m11p6-p3a-run-dry1.sh | the driver of dry run 1 | d0bddfa1ec666f7a0161930e945ad915308dafbc83ee9a3cc2676955113d149f |
| transitions.py | the driver's helper: the old and new cell outcomes joined, printed by count (G 10) | 18b01e5ef53c07dcd3f8f37394d44437bbafdd92323da7e0b29fdb8528c90a96 |
| merged-cells.py | the driver's helper: of the cells that newly differ, those whose formula is exactly a merged range | 6d53e1397dc18d7b0a7fa24d234ce2724d136ad3ba1610abe9b1200b43b4d991 |
| dry2-run.log | dry run 2 at dd9cb97, with the fix | ba16ed27c05848d5f1af667965012ff1d5a3c52a26476ea491d99ba18223ffbe |
| dry1-run.log | dry run 1 at dd9cb97 (one check not as expected: the driver's fault, H 1) | b38ced74f13f5c51cbddeb9f0e5fc8f09b19557024a0102c7c280ff4b007d038 |
| design-note.md | the design note sent with the P3 report; ruling G reads it in full, and the P3a brief names it the plan where G is silent | ace919c3ecb4cdb579a924c74011b1df9f6e172d5cd76f3b1588361cb3e022c7 |
| parse-check.txt | the parse-only check of the opener (G 8), its output and its control, with the opener's sha256 and no path | 989f073e171c0fd782356d9533ed9a34fa576abef76a22f72e86af779ee4638b |
| stage-manifest.txt | the stage's `manifest.tsv`, byte for byte | 3da62de52409c0cf4e7eb915d8583ad6f23216fecb939dfd08c26740254eaf57 |
| stage-cases.txt | the stage's `cases.tsv`, byte for byte | 8d93b160101b92016496ab9ccf9d3da74afe71d8f5eb29d9949749cfc79a0fe7 |
| stage-edits.txt | the stage's `edits.tsv`, byte for byte | 3cb5eabbe5874176a8cbb7fffbbd8ce0003b999491e8b4883bb6138193eb713f |
| stage-carried.txt | the stage's `carried.tsv`, byte for byte | 433db84d8498841515e36d823994a117eb35c13a6eac61ddd237bffe05aa5141 |
| stage-results-emend.txt | the stage's `results-emend.txt`, byte for byte | 148374c2d1ecf7dd54fb90dc76725f988786645a6acfff77f032050a1d09e2fb |
| stage-checklist.txt | the stage's `checklist.txt`, byte for byte | aa4c49081a2ec28eab01831bef083db46824758101bf3155f046fd2105e2992a |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | named in the commit message |

The stage's `.tsv` files are renamed `.txt`: the gate's hygiene step
refuses a tracked path ending `.tsv`. Every value in them is fictional.
The workbooks and the zip are not committed. The stage's two scripts are
the repository's at dd9cb97 (the log checks it).

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots are declared in the log's first lines.

## Three runs

| Run | Log | Driver | Commit | Started (log line 2) | as expected | not | FINDING | exit |
|---|---|---|---|---|---|---|---|---|
| dry run 1 | dry1-run.log | d0bddfa1 | dd9cb97 | 2026-12-15T19:43:05Z | 209 | 1 | 0 | 1 |
| dry run 2 | dry2-run.log | 5c23c033 | dd9cb97 | 2026-12-15T20:20:18Z | 210 | 0 | 0 | 0 |
| logged | run.log | 5c23c033 | dd9cb97 | 2026-12-15T21:07:24Z | 210 | 0 | 0 | 0 |

Dry run 1's one check not as expected was "the hashes taken before the
doc commit are planning's two" (dry1-run.log line 1181). The file of
hashes kept before the doc commit has a third line, the UTC time it was
taken, and the check read that line's first field as a hash. Both hashes
in the file were planning's (lines 1178 and 1179). The fix, named in
ruling H 1: the check reads first fields of 64 hex digits alone. It is
the one line by which drivers d0bddfa1 and 5c23c033 differ. Dry run 2
ran with the fix and ended clean, so by ruling H 2 the parse check and
the logged run followed without another stop.

The dry runs wrote their stages under `<phase>`; the logged run wrote
its stage under the corpus's work directory. The logged run's staged
files are the same bytes as dry run 2's, file by file.

## The stage and its zip

the zip (never committed): <stage-root>/excel-check-m11-2026-12-15.zip, 1352822 bytes, sha256 6617b70b7dcb5c4429975f2fda6b811792fd72c5bc456a608f6393b3dcf3a505

The zip's own sha256 differs from dry run 2's (1352822 bytes too); its
entries are the same bytes.

Round 2's set (ruling H 8): 175 workbooks, 1045 cases, 18 edits. The
1045 are the 1003 of round 1 and 42 new probes. The 137 cases of the
ten sheets round 1 did not load (G 7) are each in a probe workbook of
their own, with their sheet's values; the grid's error cells they read
are carried as input formulas, 54 in 54 probes, not as cases (reading
6a, accepted by H 3).

## The parse check (G 8)

`parse-check.txt`: the opener at dd9cb97 (sha256
f41a9a84d66528c8e5232deb831d416568e7bc0c7e290f7425a472ac93c0fca8)
parsed by the Windows host's PowerShell parser alone, once, after dry
run 2 and before the logged run, outside the driver: "parse errors: 0".
Its control, a broken three-line script, gives 3 errors.

## The corpus measure (G 10)

Part 5's `--compare` and `--whole` over the private corpus, at 02f701f
with the cell sink applied and at dd9cb97, joined cell by cell. The old
outputs are part 5's records (m11p5-p4b's compare.txt and whole.txt)
byte for byte. From run.log, by count:

```
compare cells: old 263156, new 263156, both 263156, old alone 0, new alone 0
compare class agree -> agree: 262991
compare class agree -> differ: 3
compare class agree -> refused: 2
compare class differ -> differ: 155
compare class refused -> refused: 5
compare agreed and now differ: 3
compare agreed and now differ: workbook f3a462783621 functions -: 3
compare newly refused: 2
compare newly refused: from agree to refused.name_area: 2
compare differed and now agree: 0
compare outcome changed within its class: 0
whole cells: old 263528, new 263528, both 263528, old alone 0, new alone 0
whole class agree -> agree: 263043
whole class agree -> differ: 3
whole class agree -> refused: 2
whole class differ -> differ: 172
whole class other -> other: 307
whole class refused -> refused: 1
whole agreed and now differ: 3
whole agreed and now differ: workbook f3a462783621 functions -: 3
whole newly refused: 2
whole newly refused: from agree to refused.name_area: 2
whole differed and now agree: 0
whole outcome changed within its class: 0
keys 6; formula read 6; not read 0; exactly a merged range 6
exactly a merged range: compare workbook f3a462783621: 3
exactly a merged range: whole workbook f3a462783621: 3
```

The three cells in each mode that agreed and now differ are the three
of G 3, each exactly a merged range (H 6). The two in each mode newly
refused as name_area are G 5's refusal (H 6); both counts go into the
limits. No cell differed and now agrees. The cell files hold corpus
positions and stay in the run directory; they are in no record.

## Readings ruled on

Ruling H 3 accepts readings 6a, 6b, 6c, 6e, 6g and 6h of the stop
report; H 4 accepts 6d (two trait methods with defaults; the name
refusal for a caller that does not implement the second), which joins
T15's review of public names and the CHANGELOG in P4; H 5 accepts 6f
(the regenerated third recalculation fixture): part 5's recorded
figures stand as measured at their commits.

## The independent check

`independent-check-1.md` holds the answer of a fresh subagent given
only the spec, ruling H's text, the stop report, the diff, the draft
report and the logs, verbatim under a short header. It answers yes to
its three questions. One wording point was mended after it: this file's
table said ruling G accepts the design note as the plan where G is
silent; those words are the P3a brief's, not the spec's, and the row now
says so. It names as asked and not in this diff the limits G 3, G 5 and
H 6 ask for (the three corpus cells, the two name_area cells, the
name_area limit outside rustdoc) and G 2's 28 PMT cases, which round 2
reads in Excel; these are reported to planning. What it names as resting
on the implementing session's word alone: the maintainer's answer; how
the parse check was made; the stage's location; the logged stage being
dry run 2's bytes; the logs being the runs' own; the doc hashes' timing;
the recorded results; and ruling H's text, not yet in the spec.
