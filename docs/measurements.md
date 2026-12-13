# Measurements

Every figure in the README and in these pages comes from a run
whose record is in the repository. This page gives the full
results. The bracketed numbers point at the records, listed under
"Sources".

The real workbooks used for testing are private. The records name
them by ids, counts and hashes only.

## Fidelity

Each of the four editing samples (copy a sheet, move an image's
anchor, remove an image, size a comment box) ran over the 27
workbooks of the private test corpus. On the host all 27 outputs
were written and opened in LibreOffice, as were all 27 inputs [1].

Each of Milestone 5 part 5's five chart samples (read the charts,
add more chart kinds, add the 3D kinds, add coloured and labelled
charts, remove a chart) ran over the same 27 workbooks. On the
host and on the static target all 27 outputs were written and
opened in LibreOffice, as were all 27 inputs [2].

Each of Milestone 6's six samples (add a chartsheet, format chart
series, set chart axes, give chart text its properties, give cells
gradient fills, add a named style) ran over the same 27 workbooks.
On the host and on the static target all 27 outputs were written
and opened in LibreOffice, as were all 27 inputs [3].

In the copy sample, 784 of the 917 zip entries on the host came
back byte for byte: the entries the copy did not touch [4].

Of the 1093 output files the crate's and the copy tool's tests
keep, LibreOffice opened 1082. The record's own sections explain
the eleven it did not [5].

## Size

The core's budget figure is the core probe over a binary that
links only `zip` and `quick-xml`. It is 456360 section bytes, 2392
under the ceiling of 458752, at the 0.2.0 manifest [6]. The 0.1.2
manifest measured 456264 [7].

Each feature's cost is in section bytes over the core probe, unless
its row says otherwise. One run measured every size probe at one
commit, and every cost below is that run's [21], except the `refs`
row, measured again after the lexer's fix [22]. It measured the
same budget figure, 456360. Two earlier size records read the
costs at earlier commits [18] [19]. No cost of that run differs from
its newest earlier reading by more than 128 section bytes.

| Feature | Cost | Spec | Record |
|---|---|---|---|
| `dates` | 4824 over the styles probe | `specs/0012-styles.md` | [21] |
| `rowcol` | 76792 | `specs/0018-rows-and-columns.md` | [21] |
| `metadata` | 52048 | `specs/0019-names-links-properties-protection.md` | [21] |
| `rules` | 48872 | `specs/0020-validation-and-conditional-formatting.md` | [21] |
| `tables` | 48608 | `specs/0021-tables.md` | [21] |
| `comments` | 66516 | `specs/0022-comments-and-images.md` | [21] |
| `images` | 58056 | `specs/0022-comments-and-images.md` | [21] |
| `richtext` | 13640 | `specs/0024-rich-text.md` | [21] |
| `sheetprops` | 27204 | `specs/0025-sheet-and-print-settings.md` | [21] |
| `read` | 113224 | `specs/0027-read-back.md`, `specs/0032-read-breadth-styles.md`, `specs/0033-read-breadth-survey.md` | [21] |
| `copy` | 13508 | `specs/0028-images-and-comments-second-half.md` | [21] |
| `charts` | 168160 | `specs/0034-charts-read.md`, `specs/0035-charts-write-first-set.md`, `specs/0036-charts-write-second-set.md`, `specs/0038-chartsheets.md`, `specs/0039-chart-kinds-and-formatting.md`, `specs/0040-analytic-chart-elements.md`, `specs/0041-chart-text-and-edits.md` | [21] |
| `refs` | 7236 alone (996812 - 989576); 58780 over a build that has `rowcol` | `specs/0054-reference-lexer.md`, `specs/0055-reference-repair-rows-columns.md`, `specs/0056-reference-repair-sheets.md` | [22] |
| `autofit` | 104040, or 54000 over a build that has `read` | `specs/0057-autofit.md` | [21] |

The core writes and reads gradient fills and named styles with no
feature (`specs/0042-gradient-fills-and-named-styles.md`). The size
record's `probe-emend-fullstyles-write-xml` adds a gradient fill
and a named style among its styles [18].

## Speed and memory

On generated workbooks up to a 5025024826-byte sheet entry, the
streaming samples peaked between 7400 and 8004 kB on every tier
they completed. Throughput ran from 2.9 to 4.8 MB/s on the host
and from 1.9 to 3.2 MB/s on the static target. The largest tier's
figures include the raw-copy samples; its rewriting samples ran at
1.8 to 3.7 MB/s [8].

In Milestone 6's rerun of the tiers, emend's roundtrip of the tier
c workbook, 1159829654 bytes, took 2.30 s at a peak of 7872 kB on
the host and 3.60 s at a peak of 7560 kB on the static target. Its
roundtrip of the tier d workbook, 201769244 bytes, took 0.40 s on
each [9].

## Comparison with openpyxl

The comparison ran 27 workbooks through sixteen ops, and compared
each tool's output with its input. emend on the host, emend on the
static target and openpyxl each wrote 27 of 27 outputs for every
op, and LibreOffice opened every one [9].

On the roundtrip emend left 870 zip entries byte-identical and
dropped none. openpyxl left 28 identical and dropped 533 [9].

The median wall time per workbook was 0.10 s for emend on the host
and 0.81 s for openpyxl on every op. openpyxl's time includes its
container's start. The roundtrip's largest peak RSS was 7992 kB
for emend on the host and 674516 kB for openpyxl [9].

On the scale tiers emend completed every run. openpyxl ended at
its memory cap on the tier c roundtrip: exit 137 after 290.83 s at
a peak of 16554684 kB [9].

## Comparison with umya-spreadsheet

`umya-spreadsheet` 3.1.1, the newest stable release at the run,
was measured with a small program that calls its default reader
and its writer (`tools/umya-roundtrip`). The comparison ran two
ops over the 39 workbooks of the private test corpus: a roundtrip
and a small cell edit on the first sheet. The two tools' edits are
not cell for cell the same. The `umya-spreadsheet` program adds a
number, a text and a boolean in a new row after the last. emend's
sample sets one existing cell, clears another, and adds a text and
a boolean in a new row. Each tool's output was compared with its
own input, never with the other tool's [20].

Over all 39 workbooks:

| Run | Written | Panics | Identical | Recompressed | Changed | Dropped | Added |
|---|---|---|---|---|---|---|---|
| emend roundtrip | 39 | 0 | 1045 | 0 | 0 | 0 | 0 |
| emend edit | 39 | 0 | 1006 | 0 | 39 | 0 | 0 |
| umya roundtrip | 36 | 3 | 2 | 50 | 442 | 354 | 199 |
| umya edit | 36 | 3 | 2 | 50 | 442 | 354 | 201 |

The entry counts are zip entries. A recompressed entry holds the
same content under new compression. `umya-spreadsheet` panicked on
the same 3 workbooks in both ops, so its entry counts cover the 36
it wrote. It returned no error and reached no timeout.

Over the 27 workbooks of the openpyxl comparison, emend's
roundtrip left 870 entries identical, as that comparison measured.
`umya-spreadsheet` wrote 24 of the 27 and panicked on 3. In the 24
it left 2 entries identical, recompressed 26, changed 324, dropped
321 and added 189 [20].

LibreOffice opened all 39 of emend's outputs in each op. Of
`umya-spreadsheet`'s 36 outputs it opened 34. On the other 2 the
conversion was killed before it gave a result, which the runner
records as "error". LibreOffice opened the inputs of those 2 [20].

The median wall time per workbook was 0.01 s for both tools. The
largest was 0.03 s for emend's roundtrip and 7.39 s for
`umya-spreadsheet`'s. The roundtrip's largest peak RSS was 8260 kB
for emend and 544856 kB for `umya-spreadsheet` [20].

emend's design was chosen before this measurement, from a reading
of the `umya-spreadsheet` 3.1.0 source
(`records/decision-architecture.md`).

## Excel

Microsoft Excel was asked to open the 6018 files of Milestone 7
part 1's check: every sample's outputs on the private test corpus,
and the outputs the crate's tests keep with their inputs. On the
corpus 1528 passed and 32 needed a repair. Of the kept outputs
1864 passed and 365 were refused, and of their inputs 1874 passed
and 355 were refused. Milestone 7 part 2 fixed five of the causes
and documented the rest as limits [10].

After the fixes, Excel was asked to open the 4640 files of
Milestone 7 part 2's check: six samples' outputs over the 27
workbooks, and the outputs the crate's tests keep with their
inputs. On the corpus 159 passed and 3 needed a repair. Those 3
are the two documented limits' outputs, opened by hand with a
repair offered. Of the kept outputs 1878 passed and 361 were
refused, and of their inputs 1881 passed and 358 were refused [11].

After Milestone 8's changes, Excel was asked to open the 4848
files of Milestone 8 part 3's check: eight samples' outputs over
the 39 workbooks, and the outputs the crate's tests keep with
their inputs. On the corpus 311 passed and 1 needed a repair. That
1 is the documented limit of a removed sheet's references, opened
by hand with a repair offered. Of the kept outputs 1905 passed and
363 were refused, and of their inputs 1907 passed and 361 were
refused [12].

Milestone 10's check ran in desktop Excel on a generated,
fictional set, in two rounds, and compared emend's outputs with
Excel's own edits of the same inputs. In round 2, after two fixes
that round 1 led to, Excel offered no repair on any output [13].
The record documents five differences:

- A rename rewrites hyperlink locations to the new name, where
  Excel's own rename can leave the old one.
- A chart series on a removed sheet is written `#REF!`, and Excel
  appears to drop that series when it opens the file.
- A fitted column can be narrower than Excel's AutoFit, within
  about one digit in this check apart from the next two cases. A
  General number may then show shortened, so a very small number
  can show as `0`.
- A negative date's column is fitted narrow, and Excel shows
  number signs for it at either width.
- An indented column was 1.14 digits narrower than Excel's fit in
  Calibri.

## Reference repair

Over the 39 workbooks of the private test corpus, each sheet was
renamed to a name that needs quotes and holds an apostrophe, then
back. Of 112 tried, 111 were written and 1 was refused on the way
back. The run compared 277379 texts: cell, conditional format and
data validation formulas, defined names, hyperlink locations,
chart series formulas and pivot cache sources. Of those, 277371
came back equal and 8 differed only in the ASCII case of the
sheet's name [14].

Each sheet was also removed. Of 112 tried, 99 were written and 13
refused, and LibreOffice opened all 99 outputs [14]. With Excel's
forms, the same removals wrote the same 99, rewrote 11 chart
series formulas, and LibreOffice opened all 99 outputs [15].

LibreOffice made the same edits for comparison, on a sample of 37
corpus workbooks and 5 generated ones, one sheet each [16]:

- Of the 84 renames and removals, emend wrote 69 and refused 15
  removals, which LibreOffice was not asked to make. LibreOffice
  opened all 69 of emend's outputs.
- On the corpus renames, 263757 of 263773 texts compared were
  equal. The other 16 are hyperlink locations: emend writes the
  new name, and LibreOffice keeps a sheet name its workbook does
  not hold. LibreOffice does not write back 21 other locations at
  all.
- On the corpus removals, 2232 of 2403 texts were equal. All 171
  others differed the same way: LibreOffice writes `#REF!` for the
  whole reference, where emend then kept the cell after `#REF!`.

emend now writes `#REF!` whole, as Excel's own saved removal did
in the cells read [13]. The LibreOffice comparison was not made
again.

## Column autofit

Over the 39 workbooks of the private test corpus, `autofit_columns`
ran on all 112 worksheets and refused none [17].

The corpus holds 12 columns whose stored width carries `bestFit`.
Each was fitted and compared with that width, in digit widths:

- 6 came within 1, 4 more within 5, and 2 were more than 5 apart.
- 5 fitted wider and 7 narrower.
- The 2 far apart are each fitted to a long string in a
  substituted font, and fitted wider.

A stored width may be older than the cells beside it. Of those
columns' 155 cells with a value, 2 are merged. Of the 153
measured, 101 are in a substituted font and 31 in an estimated
format [17].

On a sample of 37 corpus workbooks, one sheet each,
`autofit_columns` was written and LibreOffice opened every output.
In 35 the fitted sheet differed from its input in its `<cols>`
element alone, every other entry byte-identical. In the other 2 no
column was set and the output was identical [17].

Excel's own AutoFit is compared under "Excel" above.

## Sources

1. `records/m3p6-p4-copy-2026-10-08-9cfd92e.md`,
   `records/m3p6-p4-anchor-2026-10-08-9cfd92e.md`,
   `records/m3p6-p4-removeimage-2026-10-08-9cfd92e.md`,
   `records/m3p6-p4-commentbox-2026-10-08-9cfd92e.md`
2. `records/m5p5-p4-charts-2026-10-15-a8bfe71.md`,
   `records/m5p5-p4-chartmore-2026-10-15-a8bfe71.md`,
   `records/m5p5-p4-chart3d-2026-10-15-a8bfe71.md`,
   `records/m5p5-p4-chartlabels-2026-10-15-a8bfe71.md`,
   `records/m5p5-p4-removechart-2026-10-15-a8bfe71.md`
3. `records/m6p1-p3-chartsheet-2026-10-19-4cc4f2e.md`,
   `records/m6p2-p3-chartformat-2026-10-20-50a3989.md`,
   `records/m6p3-p3-chartaxis-2026-10-21-0707236.md`,
   `records/m6p4-p3-charttext-2026-10-22-1cc0de4.md`,
   `records/m6p5-p3-gradient-2026-10-23-fe280ff.md`,
   `records/m6p5-p3-namedstyle-2026-10-23-fe280ff.md`
4. `records/m3p6-p4-copy-2026-10-08-9cfd92e.md`
5. `records/m3p6-open-2026-10-08-9cfd92e.md`
6. `records/logs/m10p5-p4/gate.log`
7. `records/logs/m9p3-p1/gate.log`
8. `records/scale-m3p1-2026-10-02-6578925.md`
9. `records/compare-m6p6-2026-10-24-d88f735.md`
10. `records/excel-check-m7-2026-10-26.md`
11. `records/excel-check-m7p2-2026-10-28.md`
12. `records/excel-check-m8-2026-11-12.md`
13. `records/excel-check-m10-2026-12-11.md`
14. `records/logs/m10p3-p2/README.md`
15. `records/logs/m10p5-p3a/README.md`
16. `records/logs/m10p3-p3/README.md`
17. `records/logs/m10p4-p3/README.md`
18. `records/size-m6p6-2026-10-24-7ac8b74.md`
19. `records/size-m8p2-2026-11-10-8065795.md`
20. `records/compare-umya-2026-12-12-55269ed.md`
21. `records/size-0060-2026-12-12-e629446.md`
22. `records/size-m11p2-p1a-2026-12-12-9cda41d.md`
