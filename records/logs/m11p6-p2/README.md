# Milestone 11 part 6 P2: the Excel set for 0.3.0, the opener's modes, the stage

Spec: `specs/0066-excel-check-and-release-0-3-0.md`, "The set, the
scripts and the stage (P2)", "P2: the brief's points" and planning's
rulings A to D (in the spec at 3afd4fa). Planning gave its word as ruling
E by message after dry run 2. It is written into the spec after this
record, so the tree stayed clean for the run.

| Role | Commit | Subject |
|---|---|---|
| base (P1 record) | 52d303d | M11 part 6 P1 record: the list for the Excel check (0066 ruling A) |
| doc (rulings A, B) | 9e035ae | M11 part 6 P2: commit planning docs (0066 rulings A, B, P1 verification, P2 brief; ROADMAP) |
| doc (ruling C) | d362aaa | M11 part 6 P2: commit planning docs (0066 ruling C, the design note) |
| A 9 | c177528 | M11 part 6 P2: the evaluator's module document states ruling H 1 (0066 A 9) |
| the generator | 5fe8e8a | M11 part 6 P2: the generator's M11 mode (0066 ruling C) |
| the opener, the comparison | 1822230 | M11 part 6 P2: the opener's read11 and excel11 modes, the comparison's set11 modes |
| D 1 (the link) | 27f2939 | M11 part 6 P2: the generator's module document links its unit module |
| doc (ruling D) | 3afd4fa | M11 part 6 P2: commit planning docs (0066 ruling D) |
| D 2 to D 4, D 8 | e2aaa36 | M11 part 6 P2: ruling D's fixes to the generator and the opener (0066 D 2 to D 4, D 8) |

The subjects are pasted from
`git log --format='%h %s'`. The log checks each of the eight commits
on 52d303d, their parents, files and messages.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at e2aaa36 (ruling E 3) | ef603f49050c69c9ab0c02ef362f28f5de1f9c90ac4a02c6ee6cc5006c2cf46e |
| m11p6-p2-run.sh | the driver of the logged run | 80d6eb872ce575c6ae7030b1d95f5e7fdd6dab0e30f1f18a35b5d851a0053cd2 |
| m11p6-p2-run-dry2.sh | the driver of dry run 2 (the same bytes) | 80d6eb872ce575c6ae7030b1d95f5e7fdd6dab0e30f1f18a35b5d851a0053cd2 |
| m11p6-p2-run-dry1.sh | the driver of dry run 1 | eda76c107812bcd16ff331943311d44a2db1af8b3f6c42367ec43290815e7ece |
| lo-values.py | the driver's helper: LibreOffice's values of the inputs | c33aaa0b1679db3c3ab90fe1e4684531da41184f80f5d8d95a760b7997443446 |
| untaken.py | the driver's helper: the unit-test assertions not carried (D 9) | 7cd5d514b94efa9c49bf6531549e5beedc0d264cb1c997cb6261b74917b62ebe |
| dry2-run.log | dry run 2 at e2aaa36 | 1cd47c51e8ae7193bd6e7f51eae9eee5171b5c600d861c85fbac85d466917d2d |
| dry1-run.log | dry run 1 at 1822230 | 01498172618e1f6f23bf403f2d56c8c5eee304fa3dcfe5137989e8f4160d2216 |
| design-note.md | the design note ruling C accepted | 020c974c55e4de99d1036380004a914002e45a51b8323ddc60f3f221379ff49e |
| parse-check.txt | the parse-only check of the opener (ruling E 2), its output and its control, with the opener's sha256 and no path | 48dec7542308628e9615b15fa23eda882be04771038995cb08becb01862f358f |
| stage-manifest.txt | the stage's `manifest.tsv`, byte for byte | 075198521cbae58730c8704c4218946ae7094f21eb195f97e4b0a24c6b622e9c |
| stage-cases.txt | the stage's `cases.tsv`, byte for byte | b67343ad02e4c4b43b142bb6b39e88a3f4d0de1b69a1f0f675ba6b06027800d3 |
| stage-edits.txt | the stage's `edits.tsv`, byte for byte | 3cb5eabbe5874176a8cbb7fffbbd8ce0003b999491e8b4883bb6138193eb713f |
| stage-carried.txt | the stage's `carried.tsv`, byte for byte | 433db84d8498841515e36d823994a117eb35c13a6eac61ddd237bffe05aa5141 |
| stage-results-emend.txt | the stage's `results-emend.txt`, byte for byte | bec8b49ce1d003b71e4fb0bbfbb456d559355f4dc428d0d46ec04a53b608afdd |
| stage-checklist.txt | the stage's `checklist.txt`, byte for byte | aa4c49081a2ec28eab01831bef083db46824758101bf3155f046fd2105e2992a |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | named in the commit message |

The stage's `.tsv` files are renamed `.txt`: the gate's hygiene step
refuses a tracked path ending `.tsv`. Every value in them is fictional.
The workbooks and the zip are not committed. The stage's two scripts are
the repository's at e2aaa36 (the log checks it).

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots are declared in the log's first lines.

## Three runs

| Run | Log | Driver | Commit | Started (log line 2) | as expected | not | FINDING | exit |
|---|---|---|---|---|---|---|---|---|
| dry run 1 | dry1-run.log | eda76c10 | 1822230 | 2026-12-14T19:28:07Z | 172 | 3 | 0 | 1 |
| dry run 2 | dry2-run.log | 80d6eb87 | e2aaa36 | 2026-12-14T19:52:35Z | 202 | 0 | 0 | 0 |
| logged | run.log | 80d6eb87 | e2aaa36 | 2026-12-14T20:59:25Z | 202 | 0 | 0 | 0 |

Dry run 1's three checks that were not as expected (the gate's document
step, and a count of the lines before an edit that counted two cells an
edit creates) are the causes ruling D 1 names. The dry runs wrote their
stages under `<phase>`; the logged run wrote its stage under the corpus's
work directory (ruling E 3). The logged run's staged files are the same
bytes as dry run 2's, file by file.

## The stage and its zip

the zip (never committed): <stage-root>/excel-check-m11-2026-12-14.zip, 624844 bytes, sha256 8fb54230ea8e35a3c59206a5e4f424bab739b441f97d11f5a1e50aaf72bc638d

The zip's own sha256 differs from dry run 2's (624844 bytes too); its
entries are the same bytes.

## The parse check (ruling E 2)

`parse-check.txt`: the opener at e2aaa36 (sha256
940fad0b7c3d582031614e90a14b8cfeadf372ad31c6c7a04c56af00accec2cc)
parsed by the Windows host's PowerShell parser alone, once, before the
logged run and outside the driver: "parse errors: 0". Its control, a broken
three-line script, gives 3 errors.

## Ruling D 7: what read mode reads after the flag

What read mode reads from an output that carries the recalculation flag
is Excel's own calculation, not emend's values as written. P3 records it
as such (ruling C 7).

## Ruling D 9: the unit-test assertions not carried

Per function, the test literals calling it that the extraction did not
take, by form (duplicate of a carried case, built by `format!`, in a for
loop's array, other), from run.log:

```
NOT duplicate 1 format 0 loop 0 other 1
TRUE duplicate 1 format 0 loop 0 other 1
FALSE duplicate 1 format 0 loop 0 other 0
ABS duplicate 0 format 0 loop 3 other 6
MOD duplicate 0 format 0 loop 0 other 3
ROUND duplicate 0 format 0 loop 0 other 6
AVERAGE duplicate 0 format 0 loop 0 other 0
MIN duplicate 0 format 0 loop 0 other 0
MAX duplicate 0 format 0 loop 0 other 0
COUNTA duplicate 0 format 0 loop 0 other 2
LARGE duplicate 1 format 0 loop 3 other 8
RANK duplicate 0 format 0 loop 0 other 0
SUMPRODUCT duplicate 1 format 0 loop 14 other 16
COUNTIF duplicate 1 format 1 loop 4 other 17
COUNTIFS duplicate 0 format 0 loop 1 other 0
AVERAGEIF duplicate 0 format 0 loop 0 other 0
ROWS duplicate 0 format 0 loop 1 other 3
OFFSET duplicate 0 format 0 loop 1 other 2
EDATE duplicate 0 format 0 loop 1 other 0
EOMONTH duplicate 0 format 0 loop 1 other 0
NETWORKDAYS duplicate 0 format 1 loop 2 other 1
DATEVALUE duplicate 0 format 7 loop 2 other 3
LEFT duplicate 0 format 0 loop 0 other 0
LEN duplicate 0 format 0 loop 0 other 0
UPPER duplicate 0 format 0 loop 0 other 0
TRIM duplicate 0 format 0 loop 0 other 0
PMT duplicate 0 format 0 loop 0 other 1
SLOPE duplicate 0 format 0 loop 1 other 0
total duplicate 6 format 9 loop 34 other 70
```

Ruling E 5 accepts the total as an upper bound.

## Ruling D 10: LibreOffice's differences by item

LibreOffice's differences over the items: 174 in 59 items. They gate
nothing (ruling C 9); this is a view of where Excel may differ. Per item (item, cells), from run.log:

F01 1, F05 3, F06 3, F07 1, F08 1, F09 1, F11 7, F12 1, F13 3, F14 17, F15 1, F16 1, F17 1, F18 15, F19 5, F20 6, F21 9, F22 6, F23 3, F24 3, F25 2, F27 2, F28 6, R10 1, R11 1, R14 1, R16 1, R17 1, R2 1, R22 1, R26 1, R28 1, R33 1, R34 2, R35 1, R37 2, R39 1, R4 1, R41 2, R44 2, R48 3, R49 1, R51 1, R52 1, R53 1, R54 1, R58 2, R60 1, R63 1, R66 1, R67 1, R68 1, R70 1, R71 1, R74 1, R84 12, R85 13, R86 6, R87 6

## The generator's values where the list's differ (ruling A 10)

```
R12a	rules.xlsx	R12	Z1	post	-		kept:other_function	set:21
R12e	rules.xlsx	R12	Z3	post	n	1.0	written	set:21
R15c	rules.xlsx	R15	Z3	post	-		refused:array_argument	set:21
R56b	rules.xlsx	R56	Z2	post	n	-0.0	written	set:21
R80a	recalc-R80.xlsx	Sheet1	B1	pre	-		kept:other_function	set:1
R80a	recalc-R80.xlsx	Sheet1	B1	post	-		kept:other_function	set:1
```

The list gives R12a 1, R15c #N/A, R56b #NUM!, R80a stale. R56b's value is
a negative zero; ruling E 6 leaves the cell as written for P3, where
Excel's value decides.

## The independent check

`independent-check-1.md` holds the answer of a fresh subagent given
only the spec, ruling E's text, the diff, the draft report and the logs,
verbatim under a short header. Its two defects were mended after it:
the commit table above lacked its role column (added), and this file
was not yet in the diff. What it names as resting on the implementing
session's word alone: the maintainer's typed "Yes, parse-only"; the
parse check's time, its two calls' exit 0, and the HEAD and clean tree
printed just before it, none of which a driver logged; and that every
value in the stage's tables is fictional (the generator's claim).
