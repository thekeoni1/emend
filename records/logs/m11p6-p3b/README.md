# Milestone 11 part 6 P3b: the late fixes, and the comparison against round 2

Spec: `specs/0066-excel-check-and-release-0-3-0.md`, planning's rulings I
and J (in the spec at 0959c41). Planning's words on the dry run (ruling K)
and on the logged run (ruling L) were sent by message; they go into the
spec after this record, so the tree stayed clean for the runs.

| Role | Commit | Subject |
|---|---|---|
| base (P3a record) | 7dd00e1 | M11 part 6 P3a record: run log, drivers, two dry runs, parse check, stage tables, check |
| doc (rulings H, I; ROADMAP) | 290264e | M11 part 6 P3b: commit planning docs (0066 ruling H, P3a verification, ruling I; ROADMAP) |
| doc (ruling J) | 0959c41 | M11 part 6 P3b: commit planning docs (0066 ruling J) |
| J 1 to J 3 | 1ccd475 | M11 part 6 P3b: an outermost sum or difference near 0 is 0 (0066 J 1 to J 3) |
| J 4, J 5, C 2 | a632d1e | M11 part 6 P3b: MOD, a negative number's odd root, 1E15 as text (0066 J 4, J 5, J 7) |
| C 1, C 9, J 10 | 7f807e2 | M11 part 6 P3b: LEFT by characters, UPPER keeps the sharp s, a long join is cut (0066 J 7, J 10) |
| J 6, C 4 | 778800b | M11 part 6 P3b: an empty value given as an argument is 0; LARGE reads k first (0066 J 6, J 7) |
| C 5 (J 8), C 6, C 14 | fa963ec | M11 part 6 P3b: criteria read a text cell as a date for =, never for <>; a sum area is cut at the edge (0066 J 7, J 8) |
| C 7, C 8, C 12 | 2590050 | M11 part 6 P3b: date functions take a boolean as #VALUE!, February 1900 as 28 days, DATE's month down (0066 J 7) |
| C 10, C 11, C 13 | b3f3bc8 | M11 part 6 P3b: PMT at a rate of -1 or below, SLOPE with an empty argument, INDEX of two dimensions with one number (0066 J 7) |
| J 9 | 3458eec | M11 part 6 P3b: arithmetic reads a number in parentheses or after $ (0066 J 9) |
| J 11 | a13366e | M11 part 6 P3b: a name inside any name's text is a workbook name (0066 J 11) |
| J 12 | ab86310 | M11 part 6 P3b: this row's short form stored in a file is #REF!; this row from any sheet (0066 J 12) |
| J 13 | b0a48f4 | M11 part 6 P3b: a cached text with white space at either end takes xml:space="preserve" (0066 J 13) |

The subjects are pasted from `git log --format='%h %s'`. The log checks
the thirteen commits on 7dd00e1, their files and messages, and the two
doc commits' hashes by rule GN.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at b0a48f4 (ruling K) | c0ebf3260224da7813dd70b15307e574be5e4b5ce8363acead13ca54dc232c46 |
| m11p6-p3b-run.sh | the driver of the logged run: the dry run's, changed by ruling K 2, K 3 and K 4 alone (its header names the change) | 3f1b0bcffb6c32828699ce4a22be14ec65ad308a08334437bf12dc17b11c6ed9 |
| dry1-run.log | the one dry run at b0a48f4 | f6a137d1bbad6323f2d505ac5e527b66d53439e05478c8ea70be47ce9ce28988 |
| m11p6-p3b-run-dry1.sh | the driver of the dry run | 8c7591ef18a8b1f6964fff98c6adafba22b39ec29e5bba27358846234a4a6c9f |
| inputs.py | the driver's helper: the set's inputs against round 2's, cell by cell where they differ | 207da1586dc52e7841e36e585c26c4ce82ebebc2670360eea5099fe3b5eec0c7 |
| gates.py | the driver's helper: the gate rows left, and the change from round 2's rows | bbcf8dc96e87725fe31a5b6dc44d9a9a85280a61d63d13b8a17206b58fd92f22 |
| transitions.py | the driver's helper, P3a's with its first line changed: the corpus cells' outcomes at 7dd00e1 and at HEAD joined, by count | b6a43155b94679dcfbe4313dbdf4a62234813a219f283d8bd1d5724e4ed4edff |
| comparison-set11.txt | the logged run's comparison rows (`--out`), new results against round 2's returned files | 4f13005c8a976d4f3722c791143e914e8ae872828569416d6c2683bcc89a15d3 |
| design-note.md | the design note of ruling I 11, which ruling J reads | a46674f2971fd27eaea68cb9e090c4f712544ef407aedd1dbcb36eac2d1b73fb |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | named in the commit message |

The rows file is renamed `.txt`: the gate's hygiene step refuses a tracked
path ending `.tsv` (`scripts/check.sh`, its `OFFICE_RE`). The set is generated and fictional. Round 2's stage,
its returned files and the workbooks are not committed; they are the
P3 and P3a records' (by hash in those records) and the stage in the
private work directory, which the run reads and checks unchanged.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by that
command's own output; every line the driver prints begins `# `. The roots
are declared in the log's first lines.

## Two runs

| Run | Log | Driver | Started | Ended | as expected | not (checks; the summary line "run log checks all as expected: no" not counted) | FINDING | exit |
|---|---|---|---|---|---|---|---|---|
| dry run | dry1-run.log | m11p6-p3b-run-dry1.sh | 2026-12-16T21:07:03Z | 2026-12-16T21:25:09Z | 188 | 4 | 1 | 1 |
| logged | run.log | m11p6-p3b-run.sh | 2026-12-16T21:28:26Z | 2026-12-16T21:46:35Z | 194 | 1 | 1 | 1 |

The dry run's four checks not as expected were the driver's (ruling K):

    commit 2 (0959c41) message: no line but the trailer looks like a trailer: no
    commit 11 (a13366e) message: no line but the trailer looks like a trailer: no
    the core consumer without the feature is the same size at 7dd00e1 and at HEAD: no
    the core consumer with the feature on, its calls not linked, is the same size at 7dd00e1 and at HEAD: no

The first two: the trailer pattern took two prose lines of the messages
(K 3 makes it a name, a colon and a space; no message is rewritten). The
last two: the consumers outside the repository embed emend's source
paths, and the two trees sat at paths of different length (K 4 exports
HEAD's tree beside the old one).

## The proof of ruling I 12

The set's cases, edits and manifest are round 2's byte for byte, and so
are carried.tsv and checklist.txt (the log's checks). Of the 175 inputs,
174 are round 2's byte for byte. One differs, the departure ruling K 2
accepts: recalc-R84.xlsx carries emend-calc's own first-pass values as
cached values, and under J 1 fifteen of them are now 0. The formulas are
the same, and Excel's values come from a full recalculation of them. The
log's lines (`inputs.py`):

    workbook recalc-R84.xlsx differs
      entry xl/worksheets/sheet1.xml differs
        cell E41 formula same <f>B41-D41</f>; value old <v>5.684341886080801E-13</v> new <v>0</v>
        cells changed: 1; formula elements changed among them: 0
        the part outside the cells is the same
      entry xl/worksheets/sheet2.xml differs
        cell E41 formula same <f>B41-D41</f>; value old <v>5.684341886080801E-13</v> new <v>0</v>
        cells changed: 1; formula elements changed among them: 0
        the part outside the cells is the same
      entry xl/worksheets/sheet3.xml differs
        cell E2 formula same <f>0.1+0.2-0.3</f>; value old <v>5.551115123125783E-17</v> new <v>0</v>
        cell E3 formula same <f>(0.1+0.2)-0.3</f>; value old <v>5.551115123125783E-17</v> new <v>0</v>
        cell E4 formula same <f>0.1+(0.2-0.3)</f>; value old <v>2.7755575615628914E-17</v> new <v>0</v>
        cell E5 formula same <f>0.3-(0.1+0.2)</f>; value old <v>-5.551115123125783E-17</v> new <v>0</v>
        cell E6 formula same <f>0.3-0.1-0.2</f>; value old <v>-2.7755575615628914E-17</v> new <v>0</v>
        cell E7 formula same <f>1-0.9-0.1</f>; value old <v>-2.7755575615628914E-17</v> new <v>0</v>
        cell E8 formula same <f>1.1-1-0.1</f>; value old <v>8.326672684688674E-17</v> new <v>0</v>
        cell E9 formula same <f>0.7+0.1-0.8</f>; value old <v>-1.1102230246251565E-16</v> new <v>0</v>
        cell E11 formula same <f>A1+B1-C1</f>; value old <v>5.551115123125783E-17</v> new <v>0</v>
        cell E12 formula same <f>(A1+B1)-C1</f>; value old <v>5.551115123125783E-17</v> new <v>0</v>
        cell E13 formula same <f>A1+(B1-C1)</f>; value old <v>2.7755575615628914E-17</v> new <v>0</v>
        cell E14 formula same <f>C1-A1-B1</f>; value old <v>-2.7755575615628914E-17</v> new <v>0</v>
        cell E15 formula same <f>C1-(A1+B1)</f>; value old <v>-5.551115123125783E-17</v> new <v>0</v>
        cells changed: 13; formula elements changed among them: 0
        the part outside the cells is the same
    workbooks: same 174, differ 1, round 2 alone 0, new alone 0

    the inputs' departure is exactly the one ruling K 2 accepts: recalc-R84.xlsx alone, 15 cells (1 + 1 + 13), 0 formula changes, 0 entries differing outside the cells, names and order kept: as-expected

The comparison of round 2's own results against round 2's returned files
gives round 2's two lines and round 2's rows file byte for byte (a control):

    excel11 rows 1383; same_double 993, digits_15 11, same 223, differ_value 38, differ_kind 32, missing 0, error 0, not_calculated 0, control_differ 0, recalc_differ 0, pre_differ 15, array 0, refused 40, after_pre_differ 13, eye 5, created 2, repaired 0, not_loaded 11; gate 85
    read11 rows 1045; same_double 751, digits_15 0, same 240, differ_value 2, differ_kind 0, missing 0, error 0, not_calculated 0, control_differ 0, recalc_differ 0, pre_differ 0, array 0, refused 36, after_pre_differ 0, eye 5, created 0, repaired 0, not_loaded 11; gate 0

The comparison of the new results against the same returned files:

    excel11 rows 1383; same_double 1051, digits_15 11, same 263, differ_value 0, differ_kind 0, missing 0, error 0, not_calculated 0, control_differ 0, recalc_differ 0, pre_differ 0, array 0, refused 40, after_pre_differ 0, eye 5, created 2, repaired 0, not_loaded 11; gate 0
    read11 rows 1045; same_double 687, digits_15 0, same 221, differ_value 40, differ_kind 32, missing 0, error 0, not_calculated 0, control_differ 0, recalc_differ 13, pre_differ 0, array 0, refused 36, after_pre_differ 0, eye 5, created 0, repaired 0, not_loaded 11; gate 0

No gate row is left (85 in round 2, 0 now). The class changes from round 2:

    class changed: excel11 after_pre_differ -> same_double: 13
    class changed: excel11 differ_kind -> same: 27
    class changed: excel11 differ_kind -> same_double: 5
    class changed: excel11 differ_value -> same: 13
    class changed: excel11 differ_value -> same_double: 25
    class changed: excel11 pre_differ -> same_double: 15
    class changed: read11 same -> differ_kind: 6
    class changed: read11 same -> differ_value: 13
    class changed: read11 same_double -> differ_kind: 26
    class changed: read11 same_double -> differ_value: 25
    class changed: read11 same_double -> recalc_differ: 13

read11 read round 2's outputs, which held the old values: its rows that
change class are the rows whose emend value changed. They are
information and gate nothing (ruling K 5). There is no third round.

## The corpus measure (ruling G 10), at 7dd00e1 and at HEAD, by count

    compare cells: old 263156, new 263156, both 263156, old alone 0, new alone 0
    compare class agree -> agree: 262991
    compare class differ -> differ: 158
    compare class refused -> refused: 7
    compare agreed and now differ: 0
    compare newly refused: 0
    compare differed and now agree: 0
    compare outcome changed within its class: 0
    whole cells: old 263528, new 263528, both 263528, old alone 0, new alone 0
    whole class agree -> agree: 263043
    whole class differ -> differ: 175
    whole class other -> other: 307
    whole class refused -> refused: 3
    whole agreed and now differ: 0
    whole newly refused: 0
    whole differed and now agree: 0
    whole outcome changed within its class: 0

    cells that agreed at 7dd00e1 and are now refused as date_text_not_read, both modes: 0

## The harness (J 14)

    the old pass read 39 workbooks, wrote its manifest, is whole, with 0 findings: as-expected
    the new pass read 39 workbooks, wrote its manifest, is whole, with 0 findings: as-expected
    info: the runs of each pass, old then new: harness.a.runs=25 harness.b.runs=7 | harness.a.runs=25 harness.b.runs=7 

The log's list of the totals that differ between the two passes, after
its line "the totals that differ between the two passes", is empty: no
total differs.

## The size figures (J 13)

    the core's format probe is the same size at 7dd00e1 and at HEAD (the writer's change is behind the feature): as-expected
    the core's budget at HEAD: 989576 - 533216 = 456360, 2392 under the ceiling 458752
    the core consumer without the feature is the same size at 7dd00e1 and at HEAD: as-expected
    the core consumer with the feature on, its calls not linked, is the same size at 7dd00e1 and at HEAD: no
    old: the core consumer without the feature 863616, with it 874100; the cache consumer 874780; the feature's own cost over the core 874780 - 863616 = 11164
    new: the core consumer without the feature 863616, with it 874372; the cache consumer 875036; the feature's own cost over the core 875036 - 863616 = 11420
    the writer's change (J 13) with the feature's calls linked: 875036 - 874780 = 256

Ruling L 2 to L 5: this check is recorded "no", a finding recorded and not
fixed. Planning's expectation from K 4 was wrong. J 13 changes
`Cached::element`, which the sheet writer reaches whenever the feature
`cache` is on, so the 272 bytes (874372 - 874100) are the writer's cost
with the feature on, accepted. That cause is read from the code
(`crates/emend/src/cache.rs` and the `cfg(feature = "cache")` paths of the
sheet writer in `package.rs`); it was not measured on its own. With the
feature's calls linked the cost is 256 bytes; the feature's own cost over
the core is 11164 before and 11420 after. Without the feature the core
consumer is the same size at both trees, and so is the format probe; the
budget is under the ceiling.

## The independent check's points (open for planning; not changed here)

`independent-check-1.md` answers PARTLY, YES, YES. This record changes no
code. Its points:

- J 2 and J 3: the module text of `crates/emend-calc/src/eval.rs` says
  the order operators, any other `SUM` and every operation not outermost
  "keep the IEEE result". It does not use the word "unread" that J 2 and
  J 3 ask for.
- J 5: `general` now writes in fixed notation every number whose decimal
  exponent is 15, not 1E15 alone. Only 1E15 was read. The text calls
  exponent 16 and up unread, but not the rest of exponent 15.
- J 9: the arithmetic reader also serves a function's number argument
  (`SUM("(1)",3)` is 2 in a test). Only `+0` was read, and the module text
  does not call the function argument unread.
- The log does not print the sha256 of round 2's `results-excel11.txt` or
  `comparison.tsv`. It ties them through the stage's 366 files hashed at
  the start and found unchanged at the end, and through the control that
  gives round 2's rows file byte for byte.
- The Role column's labels C 1 to C 14 are the design note's items
  (`design-note.md`, in this record). The commit subjects cite only J
  numbers.

## Limits

- The independent check was given the spec, the diff, this README and the
  logs, not the conversation.
- The boundaries Excel did not read (each fix's module text names them)
  stay unread; no third round reads them (ruling I 12).

## Planning's rulings K and L, as sent by message (verbatim)

Ruling K:

> Planning's word for M11 part 6 P3b's ONE logged run (ruling K, drafted outside the tree while it must stay clean; it goes into specs/0066 after your record, numbers as below).
>
> Read from primaries: driver 8c7591ef18a8b1f6964fff98c6adafba22b39ec29e5bba27358846234a4a6c9f, log f6a137d1bbad6323f2d505ac5e527b66d53439e05478c8ea70be47ce9ce28988 (3881 lines), HEAD b0a48f4, thirteen commits, each message ASCII with one Co-Authored-By line, last. My own run of the stage's comparison on gen-1's results (afa6d61c4b39081c69807f81b30231a9b41f8a6b8af23a61074f2f2a99249b41) gave 18 controls yes, excel11 gate 0, read11 gate 0, rows file equal to yours (4f13005c8a976d4f3722c791143e914e8ae872828569416d6c2683bcc89a15d3). Inputs: 174 of 175 equal; the one differing file has 15 changed cells (1 + 1 + 13), 0 formula changes, nothing outside the cells.
>
> K 1. The word is given for ONE logged run at b0a48f4, the driver changed only as K 3 and K 4 say (name the change in the log, report the new driver hash).
> K 2. The finding is accepted as stated. Excel's values for those 15 cells come from a full recalculation of formulas that are the same in both files, so I 12's proof stands. The generator is not changed. The logged run keeps the FINDING line, and the driver expects exactly this one finding: the same file, 15 cells, 0 formula changes, 0 entries differing outside the cells. Anything else fails. The record states the departure with these counts.
> K 3. The trailer check's pattern becomes a name, a colon and a space (^[A-Za-z-]+: followed by a space). No commit message is rewritten.
> K 4. The two size checks stay as written. Build the old and the new tree from paths of equal length (export the new tree beside the old one), so the consumers' embedded paths cancel. If a core consumer still differs between the trees, that is a finding: stop and report. The record takes the writer's cost from the logged run's figures only.
> K 5. read11's class changes are information and gate nothing. No third round.
> K 6. After the logged run: the independent check, the record commit (local), stop. Nothing is pushed. The tree stays clean throughout; I touch no file in it until your record is in.

Ruling L:

> Planning ruling L on P3b's logged run: the run stands, +272 is accepted, proceed to the independent check and the local record commit.
>
> I read the log (sha256 c0ebf326..., 3900 lines, one "no", one FINDING, exit 1) and the driver (3f1b0bcf..., differing from 8c7591ef only by K 2, K 3, K 4) from primaries. Ruling L is drafted outside the tree (the tree stays clean until your record is in); it goes into specs/0066 with K afterwards. Its items, with the spec's numbers:
>
> 1. The logged run stands as P3b's one logged run. No second run; the driver is not changed.
> 2. The failing check (core consumer with the feature on, calls not linked: 874100 and 874372, +272) had planning's expectation from K 4, and that expectation was wrong. J 13 changes Cached::element, which the sheet writer reaches whenever the feature cache is on. The 272 bytes are the writer's cost and are accepted.
> 3. The record states the check as "no" with both figures and this cause, as a finding recorded and not fixed. It also states the cost with the calls linked, 875036 - 874780 = 256, and the feature's own cost over the core, 11164 before and 11420 after.
> 4. The record states: core without the feature 863616 at both trees; format probe 989576 at both; budget 456360, 2392 under the ceiling 458752.
> 5. The cause in item 2 is read from the code. The record says so and does not call it measured.
> 6. Next: the independent check, the record commit kept local, then stop. Nothing is pushed.
