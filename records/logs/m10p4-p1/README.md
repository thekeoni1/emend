# Milestone 10 part 4 P1: the width table, its tool and the corpus survey

Spec: `specs/0057-autofit.md`, "The width table", "Phases" P1, with
planning's ruling A, the maintainer's decision 5 and planning's ruling B,
the maintainer's decision 6 and planning's ruling C, all committed in
2355d04. Planning's ruling D, the word for this logged run, was given in
planning's message of 2026-12-10 and goes into the spec after this record
commit.

| Role | Commit | Subject |
|---|---|---|
| base | 65fe9fd | M10 part 3 close-out record: push, post run, check |
| doc | ffa815a | M10 part 4 P1: commit planning docs (0057 autofit, 0056 ruling J and close-out verification; ROADMAP) |
| doc, rulings A to C | 2355d04 | M10 part 4 P1: commit planning docs (0057 ruling A, decision 5 and ruling B, decision 6 and ruling C) |
| code | 1b0a6c0 | M10 part 4 P1: the width table, its tool and the corpus survey |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line; the commits and their files; the lock, the dependency trees and ttf-parser's metadata; the table regenerated and compared; the font packages and faces by sha256, each face's name table, the characters each face lacks, each package's licence stanza; the monospace check; the gate; the autofit tests on both targets and the two tools' tests; clippy and doc in three feature sets; `scripts/msrv.sh`; the survey over a fictional workbook and over the corpus, with their controls; the text scans, the email scan, the privacy range scan, the tree at the end, the null-byte scan | 0242f8246c76fa30b4982b03a14634ebc0dbb765edc9d4d743916da1a5bf4de5 |
| m10p4-p1-verify.sh | the driver as run | 47629197f7f02962011da75982e48288ee91c46acc127d134ced5281053587da |
| gen-table.sh | the table's generator as run (the driver calls it) | efefaed166c2279e7a93bbd4e73e1a3cbe1b4549dfc708e543daf87731a2eb25 |
| survey.txt | the survey's whole output over the corpus: 1496 lines, each a workbook id, `total` or `summary`, a key, and a count or yes | 3dacfaa10cbb94a8537543f52991a34bfeeb7d42aa7e11d86cbce854cd8d73e3 |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | 76bca9766752320914e4d5015672f0084218ee0001b909906e200895954b478c |

gate.log was written by one logged run on 1b0a6c0 from
2026-12-10T17:43:39Z to 17:52:11Z (lines 2 and 5424), "script exit status:
0" (line 5426). It prints the driver as run with its sha256 (line 11), the
same as `m10p4-p1-verify.sh` here, and then the generator as run with its
sha256, the same as `gen-table.sh` here. survey.txt is the file the logged
run wrote at `<run>/survey.tsv`, unchanged in its bytes; its sha256 is
printed at line 5238. It takes `.txt` as part 1 P2's survey did:
`.gitignore` ignores `*.tsv` (its line 32) and the gate's hygiene step
refuses a tracked `.tsv` path (`scripts/check.sh`, `OFFICE_RE`). Kept under the phase directory and never committed: the font
packages, the unpacked fonts, the regenerated table (equal to the
committed one), the fictional workbook and its survey output.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots `<target-root>`, `<run>`, `<phase>`, `<corpus>`, `<repo>` and
`<home>` are declared in the log's first lines.

## gate.log

"gate log checks all as expected: yes" (line 5425), "FINDING lines: 0"
(line 5422), "checks and controls not as expected: 0" (line 5423). 102
checks and controls print as-expected, 22 of them controls; none prints
"no".

Two dry runs came before it. Their logs are not part of this record;
the figures below are as reported to planning before this run. d1, with the driver
`m10p4-p1-verify-a516eed5.sh` (sha256
a516eed55496d93e33b254c59210d3e39757c45932a8b8da60859a448770056d), had 99
as-expected and 2 "no", both the driver's own key grammar: it took keys to
be lower case and refused the survey's fixed key `cells.type.inlineStr`.
The driver now allows that one key exactly, with two controls (it passes;
any other key holding an upper-case letter is refused). d2, with the
driver as committed here, read 102 as-expected, 0 "no", 0 FINDING lines.
The survey's output was the same in bytes in d1, d2 and this run.

## The recorded step (CLAUDE.md, "Secrets and boundaries"; specs/0057, ruling C)

The table's advance widths are measured from ten faces in three Ubuntu
packages. Before the logged run, and outside it, each package was fetched
by `apt-get download`, which needs no elevation, and unpacked by
`dpkg-deb -x` into `<phase>/fonts/unpacked`; nothing was installed. Those
two commands are not in gate.log: the run checks the hashes of the
package files and of the unpacked faces as they stood, and prints each
package's name and version from the package file itself (`dpkg-deb -f`).
No font file and no package file is in the repository. The packages, with
each file's sha256 (gate.log lines 806 to 823):

| Package | Version | Package file sha256 | Licence of its fonts |
|---|---|---|---|
| fonts-crosextra-carlito | 20230309-2 | c238087a909a4f1d1c5c1a5e1ed42ab9cb522f09ea2715e8deab6ee2751b9a01 | OFL-1.1 |
| fonts-liberation | 1:2.1.5-3build1 | 47f156bc945cfc69cf2f2a0c19b8c82b67a685738d3846673462de6a73266e1b | SIL-OFL-1.1 |
| fonts-dejavu-core | 2.37-8build1 | f4606b12eb41ddf7932d3a1ebc2019f9bbf90d0824943a2dc0c77a00f43019f2 | bitstream-vera |

The faces, in the table's order, with each file's sha256 (gate.log lines
827 to 944; the paths are under the package's root):

| Face | File | sha256 |
|---|---|---|
| CARLITO_REGULAR | usr/share/fonts/truetype/crosextra/Carlito-Regular.ttf | f6418f708baede9789daef5d458c0f53d2a888af9820e8062934e504fedc6595 |
| CARLITO_BOLD | usr/share/fonts/truetype/crosextra/Carlito-Bold.ttf | bb5d20f79b82599ec72983597437373a80f2d2085fa91fc144fd74e876a594db |
| LIBERATION_SANS_REGULAR | usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf | 075e71be4c58beda172ecb574a799308f04c3d054c6a5b7434954d3b0f1b28d8 |
| LIBERATION_SANS_BOLD | usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf | b72c65e551d653b54217ffad0d1454ce0657e4e8d4a28bcc79e0acd2598f4bf3 |
| LIBERATION_SERIF_REGULAR | usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf | 350f4ffd773cae53560c63dca3d89a5070595614fde12f772bf43feb63d81064 |
| LIBERATION_SERIF_BOLD | usr/share/fonts/truetype/liberation/LiberationSerif-Bold.ttf | bb033fae52dcbf67a55494a08829aaa788324624d72a195af7f93da3061c928f |
| LIBERATION_MONO_REGULAR | usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf | d18235f1e874771f4eaec3ddd6ddb4db849d334bdc6930c5c2185d9344834e62 |
| LIBERATION_MONO_BOLD | usr/share/fonts/truetype/liberation/LiberationMono-Bold.ttf | 50464e64aaadea741fb9516748aee296d570439406be11d63df22294e77ba867 |
| DEJAVU_SANS_REGULAR | usr/share/fonts/truetype/dejavu/DejaVuSans.ttf | b4c632e3cdf9acc7f28758fb5a323c8524d7fc6660d46904d9b6cbe2809c419c |
| DEJAVU_SANS_BOLD | usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf | e1d733afbbfce842a1b43dced0c9885a76a4e67290dc7e690c4e9b76ebfc7d23 |

The licences. gate.log prints, for each package, the `Files: *` stanza of
its copyright file, whole (from line 959): Carlito's under `License:
OFL-1.1` (line 963), Liberation's under `License: SIL-OFL-1.1` (line
1066), DejaVu's under `License: bitstream-vera` (line 1171), which says
also "DejaVu changes are in public domain". Each face's own name table
(entry 13, printed by `width-table info`, lines 834 to 951) gives the SIL
Open Font License 1.1 for the eight Carlito and Liberation faces. The two
DejaVu faces' entry reads "Fonts are (c) Bitstream (see below). DejaVu
changes are in public domain. Glyphs imported from Arev fonts are (c)
Tavmjung Bah (see below)" and goes on with both licences' texts. The
package's copyright file, read whole when the package was unpacked, does
not mention the Arev fonts (a case-blind search for "arev" in it finds
nothing); gate.log prints its `Files: *` stanza alone. Ruling A 3 puts
the table's licence note, the table holding advance widths and no font
software, in its head comment and in this record. Planning accepted
DejaVu's licence as permissive in its word for this run (ruling D, see
the head of this README).

The tool and the table. `tools/width-table` (code commit 1b0a6c0) reads
the faces with `ttf-parser` 0.25.1 (MIT OR Apache-2.0, nothing under it as
built; line 778), which is in no other tree of the workspace: the lock
adds `autofit-survey`, `ttf-parser` and `width-table` alone (line 732),
the lock's checksum for `ttf-parser` is the fetched crate's sha256
d2df906b07856748fa3f6e0ad0cbaa047052d4a7dd609e231c4f72cee8c36f31, and
emend's tree with every feature holds no `ttf-parser` (line 773). The
generator `gen-table.sh` runs the tool over the ten faces with
`--same-as U+00AD=U+002D`. The table regenerated from the recorded faces
is the committed `crates/emend/src/autofit/table.rs`, byte for byte (line
791): 51476 bytes, sha256
cf3b2c122226b5f3638faddf0fd73b888cf06653e313a93f402b83fefea37275 (line
789). Its data is 10 faces of 191 advances, the units per em and the mean
advance, each a u16: 3860 bytes.

Characters with no glyph (line 957): Carlito's regular and bold faces have
no glyph for U+00AD, the soft hyphen; the tool wrote each face's own
U+002D advance for it (ruling A 1), and the table says so above each of
the two faces. The other eight faces map every table character. A control
runs the tool on Carlito without `--same-as`: it refuses, naming U+00AD.
The two Liberation Mono faces give every one of the 191 characters the
advance 1229 (line 1214, checked at line 1215).

## The survey (ruling A 5)

`tools/autofit-survey` read the 39 workbooks of the corpus, every one
(line 5243). It prints workbook ids, counts, yes, built-in format ids and
default font sizes as numbers, and a font's name only when it is one of
the 26 names of its fixed list (ruling A 5); any other name counts as
`other`, and per workbook the number of distinct other names is counted.
A format code is never printed. Every key of the output passes the
driver's key grammar (line 5244), whose controls refuse a planted name
outside the list and a planted code. The fictional workbook's counts are
exactly the driver's expected lines (line 5225).

Two workbooks of the corpus hold 1,040,008 value cells each (the scale
workbooks). The figures below are totals, then the same without those
two, in brackets where they differ.

- Workbooks 39 [37], sheets 112 [110]; two workbooks have no shared
  strings part.
- Value cells 2,091,550 [11,534]. By type: number 1,306,574 [6,574],
  shared string 784,671 [4,655], formula string 240, boolean 40, error
  25. Formulas 263,528 [3,528]; with no cached value 141.
- Wrapped 1,440; rotated 2; indented 1,206; inside a merge across columns
  93. Merges 114, across columns 103.
- Rich shared strings 29; multiline string cells 58. Characters of string
  cells: in the table 8,427,079 [69,259], line feeds 63, East Asian wide
  0, other outside the table 7.
- Default font by workbook: DejaVu Sans 17 [15], Aptos Narrow 7, Arial 6,
  Calibri 2, Trebuchet MS 2, Times New Roman 1, other 4. Default size: 10
  in 18 [16], "10.0" in 5, 11 in 14, 12 in 1, 9 in 1.
- Value cells by font: DejaVu Sans 2,084,447 [4,431], Arial 3,129, other
  2,134, Trebuchet MS 836, Calibri 462, no name 188, Century Gothic 105,
  Times New Roman 100, Aptos Narrow 69, Cambria 50, Verdana 30. Bold 767
  [751]. Distinct other names, summed over workbooks: 16.
- Number cells by built-in format: 0 (417), 1 (121), 2 (8), 3 (5), 4
  (285), 9 (5), 14 (60), 38 (154).
- Custom formats: 129 [123] codes. By class: fixed 48 [46], datetime 35
  [33], general 18 [16], other 14, percent 7, text 3, fraction 2,
  scientific 2. Number cells in a custom format by class: fixed 523,194
  [3,194], general 520,727 [727], datetime 260,957 [957], other 365,
  percent 262, scientific 12, fraction 2.
- Columns: 510 [496] `<col>` elements, every one with a width. With
  `bestFit` and a width: 12 elements, 12 columns, all 12 with
  `customWidth` and all 12 holding value cells (ruling A 4: P3 compares
  these 12). Their 155 value cells by font: other 72, Arial 52, Aptos
  Narrow 23, Trebuchet MS 7, Verdana 1.

The per-flag counts of each class are in survey.txt under
`numfmt.custom.class.<class>.flags.<set>` and
`cells.number.fmt.custom.<class>.flags.<set>`.

## Checks beside the survey

- The gate: nine PASS lines (line 1228).
- `scripts/msrv.sh`: the eight commands exit 0, 545 tests with no feature
  and 1345 with every feature, on both targets (line 5169).
- The autofit module's three tests pass by name on the host and on
  i686-unknown-linux-musl; width-table's 6 and autofit-survey's 7 tests
  pass; clippy and doc for `emend` with no feature, `autofit` and every
  feature exit 0.
- The text scans, the email scan of the driver and the generator, and
  the privacy range scan 65fe9fd..HEAD: 3 commits, 0 findings (line
  5411). The tree was clean at the start and at the end (lines 628 and
  5414).

The core's size with `autofit` off is not measured here; the spec puts
the size record in P2.
