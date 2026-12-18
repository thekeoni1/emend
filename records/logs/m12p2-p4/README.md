# specs/0069 P4 logs: the reference run of the 31 and the size

These logs cover `specs/0069-calc-functions-fourth-set.md`, "The
reference run and the size (P4)", under planning's rulings I and J (in
the spec at 93e10e1 and fb8d6ad), ruling K (at 38f8e33) and ruling L.
Ruling L reached this session as a file outside the tree, sha256
f5a721a6...; it goes into the spec after this record, and it was handed
to the independent check as that file.

- `<phase>` is `<home>/.cache/emend-build/m12p2-p4`.
- `<build>` is `<home>/.cache/emend-build`.
- `<corpus>` is `<home>/emend-testing/corpus`.

## The commits

Oldest first. Their parent is 557cf92, P3's record. The run log checks
the chain back to 11d5812, main as pushed at `specs/0068`'s close-out
(run.log 689-697).

- 93e10e1: planning's documents (ruling H, P3's verification, ruling I;
  ROADMAP).
- f889914: the carry of ruling I 1 to 4. Outside the tests it changes
  comment lines alone (run.log 706).
- fb8d6ad: planning's ruling J.
- 25afd09: the case file `tools/calc-survey/cases/0069.txt` (281
  cases), the cases tool's three changes of ruling J 2 and 3 and their
  tests.
- 38f8e33: planning's ruling K.
- 95f27a9: the tags of ruling K 3. Nineteen cases gain a tag and the
  header's tag line gains the ten tags; no id, function, formula or
  input changes (run.log 754-756). The file's test had asserted that no
  tag names a cause in LibreOffice; it now admits ruling K 3's nine and
  no other.

The cases tool's three changes (25afd09):
- an escape in a text input: `\u{XXXX}` for one character and `\\` for
  a backslash, any other backslash refused;
- a second row of inputs after a `;`, written 10000 rows below the
  case, its cells named `@1` to `@9`;
- the date 2027-03-09T14:25:36 given to every case, except those tagged
  `D11-now-no-date`, which are computed with no date. The comparison
  prints the date, the agreements of tagged cases by tag, and how many
  of them carry a tag naming a cause in LibreOffice.

`specs/0068`'s case file reads as before. A test fixes its 387 cases
and two digests taken at f889914, before the change: one of its
fields, one of the workbook it writes.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run at 95f27a9 | 257ca7c1e1f9afb83d6a19ce39981cdb6150c72c95ac68fdb785e616eee1f3eb |
| compare.txt, the logged run's comparison output | 00290b4fe51213c12a1bdb43143a81e6c392ae23210d0a114a9880d774f21b63 |
| dry1-run.log, dry run 1 at 25afd09 | 3a41c4507f4293eee18d270eea14d7d5a16a15a95596e05b9fe0834cca971f09 |
| dry2-run.log, dry run 2 at 95f27a9 | 965cf7b6bb67bf51ccaebb2b2eac0e4113469caa942517a1f48c9c5ffd2632b3 |
| m12p2-p4-run-dry1.sh, the driver of dry run 1 | bee28098e35f3d874560920b3aa6bf593dbea3ca708d084cc101a0962bc5fada |
| m12p2-p4-run.sh, the driver of dry run 2 and the logged run | b3a521eaa8506747477c739d2d616a938d15954c1af35431f68461d653ad49c6 |
| design-note.md, the P4 design note ruling J accepted; the full sha256 is the recorded file's own, and ruling J gives its prefix 0b45eaec... | 0b45eaec8df5051e1ee087596afad2d6b146ee231516e407c3c3fbf9bdf2fee2 |
| independent-check-1.md, the independent check | (in the commit) |

The driver was made from `specs/0068` P3's
(records/logs/m12p1-p3/m12p1-p3-run.sh), as ruling J 8 asks; its header
says so. The second driver differs from the first only where the new
commits, the tags and the expected totals needed it (ruling K 6):
`diff m12p2-p4-run-dry1.sh m12p2-p4-run.sh` prints 52 lines marked < or
>.

## Dry run 1

Dry run 1 ran at 25afd09 from 2026-12-18T15:58:42Z to 16:12:43Z
(dry1-run.log 2 and 2544). Summary: 128 checks and controls as
expected, 0 not, 19 FINDING lines, exit 0, no home path (lines
2541-2548). Each FINDING was a difference with no tag, as ruling J 4
expected. Ruling K tagged the 19 by cause and found no code change
needed.

## Dry run 2 and the logged run

Dry run 2 ran at 95f27a9 from 16:25:48Z to 16:39:48Z. The logged run,
under ruling L 4, ran from 16:40:43Z to 16:54:50Z (run.log 2 and 2670)
and exited 0 (line 2673). Each gave 137 checks and controls as
expected, 0 not and 0 FINDING lines, with no home path (run.log
2667-2674). The logged run used the second driver unchanged, sha256
b3a521ea... (run.log 13). Its title and header therefore still call the
run the second dry run (run.log 1 and the script's header); ruling L 4
allowed a change of name and title and none was made. The run directory
shows only as `<run>` (line 11); the driver refuses one that exists
(its line 76), so the run took a new one.

- The commits (run.log 678-819):
  - the chain and the messages (686-700);
  - each doc commit's files and planning's sha256 (701-703, 707-708,
    710-711);
  - the carry's files and comment lines (704-706);
  - 25afd09's three files and the tags commit's two (709, 712);
  - the tags commit's diff (754-756);
  - from 557cf92 only the carry's four files and 25afd09's three
    change under crates and tools (806);
  - one mention of unsafe (809);
  - ASCII with no U+2014 in the commits' files (810);
  - the 18 cases with a cause tag (816);
  - lib.rs's "52" kept (819).
- The gate exits 0 with PASS on its nine steps (lines 831-832), and
  emend-calc depends on emend alone (line 837).
- Tests:
  - on the host: emend-calc 307, calc-survey 130, ref-survey 31 (lines
    1156, 1297, 1339);
  - on i686-unknown-linux-musl, the same (lines 1676, 1817, 1859);
  - the cases module ran 12 tests on each target (1340, 1860).
- The core's budget: 989560 - 533216 = 456344, unchanged (lines
  1949-1950).
- The counts over the 39 are the record's (lines 1990-1999). The
  output is P3's logged output byte for byte (lines 2003-2005).
- The reference run (lines 2006-2316):
  - 281 cases were written, recalculated by the pinned LibreOffice
    image and read back (2010-2019, 2156);
  - no cell is still stale, both controls came back 6, and the
    comparison names the date given (2157-2159);
  - the planted copy gives exactly one difference more (2188-2189);
  - agree 224 (tagged 50, untagged 174), differ 44 (all tagged),
    refused 11 (all tagged) (line 2254), the totals of ruling K 6 (line
    2257);
  - no case with a cause tag agrees (line 2258).
- The size of emend-calc's consumers, beside `specs/0068` P3's
  (records/logs/m12p1-p3/run.log 2594-2595), i686, profile size:
  - without `recalculate`: 312200 (was 273880, up 38320; line 2663);
  - with `recalculate`: 460964 (was 427424, up 33540; line 2664).

Apart from start and end times, free space, test timings, and the
order in which cargo prints parallel test lines, the logged log differs
from dry run 2's in two values: the copy's sha256 and now-6's
LibreOffice value. now-6 is computed with no date, so LibreOffice reads
the clock: 46374.6936277058 in dry run 2, 46374.7040783576 in the
logged run. The two comparison outputs differ in that line alone.

The log holds two lines with a character outside ASCII (run.log 2114
and 2274). Ruling L 3 calls them LibreOffice's values for the two
code-page cases; both are in fact char-5's value, CHAR(200), shown once
in the comparison output and once in the tagged list. code-5's value is
233.0, in ASCII. They stay as read (ruling L 3), and the case is made
up.

## The independent check

independent-check-1.md holds the answer verbatim: PARTLY, YES, PARTLY.
After it, this README was changed only at the points its question 3
named:
- the design note's full sha256 is said to be the recorded file's, with
  ruling J's prefix cited;
- the 52 lines are the count `diff` prints for the two drivers;
- the logged run's title still says second dry run, and the driver's
  refusal of an existing run directory is cited;
- ruling L 3's "two code-page cases" is set beside the logs, which show
  char-5's value twice;
- the reasons for the three choices with no case are cited to the
  design note.

Its other points go to planning, unchanged in this record:
- 25afd09 adds two doc lines in cases.rs wider than 76 columns (lines 8
  and 51, 94 and 77 columns);
- the two gate logs are byte-identical and name no commit;
- the tool also refuses a file of 10000 cases or more (the second row's
  offset), and the message for more than nine inputs changed.

## The causes

Each tag that names a cause in LibreOffice (`LO-`) is a reading of the
two values side by side. None comes from LibreOffice's source (ruling K
5). Part 4's Excel set, this file with `specs/0068`'s, decides which
side Excel takes. `K4-time-truncate` is a choice, not a cause (ruling K
4): `TIME` truncates each argument, which Microsoft's documentation
does not state.

## Choices with no case

Three choices have no case in the file. Each stays stated by its unit
test. The reasons are the design note's (design-note.md lines 82-84,
123-126 and 131-132):
- C 2: CODE of a text starting with U+0000. XML 1.0 cannot hold U+0000
  in a cell, so neither side can be given it.
- H 2's two cells: a cycle of two cells through INDIRECT. It needs a
  second formula cell, and a case's row holds values alone.
- H 3's table name: the generated workbook holds no table.

## Not done in P4

The Excel check is part 4's, and so is docs/calculation.md.
