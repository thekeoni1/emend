# M12 part 4 P4: stop report after ruling W 7

W 1 to W 6 and W 7's commit are done; this report and the check below end
W 7. The dry run has no failed check and five sizes
that are not the ones the pages cite (12 FINDING lines). Ruling W 6
makes them findings; the pages still have the old figures, and planning
rules on them. No logged run, no record commit, nothing pushed.

## Commits (10 on 59d5e63, main 78 ahead of origin's 6f23cdd)

- fda2130 the spec with ruling W, sha256 0f873ed9a194010d375597341869e8fad03594e8c90cfa5af5b35c88b1c8652b
- e5e4476 four survey comments
- 02adf0d the ironcalc record script's two sentences
- ac5725f the manifests at 0.4.0
- c769804 README
- b26a718 docs/calculation.md
- c21f911 docs/measurements.md and docs/autofit.md
- 0cb89dd emend-calc's README and lib.rs
- d9a9cb5 CHANGELOG, dated 2026-12-26
- 3016f98 W 7: the rerun's figures and its record's name

## The one dry run, at d9a9cb5

Log <home>/.cache/emend-build/m12p4-p4/dry1/run.log, 5345 lines, sha256
eea7afa9f29eee1a85036d09888156ef36c7f7f0c0416782ac4c2eb3cb9cd163.
Started 2026-12-24T23:41:26Z, ended 2026-12-25T00:05:23Z, exit 1 because
of the findings alone: 203 checks as expected, 0 not, 12 FINDING lines.

- Gate: PASS for each of the nine steps. Privacy over the nine commits:
  0 findings.
- Tests: 59 result lines and 2230 passed on each target; emend-calc's
  library 352 on each.
- msrv: both crates pass at 1.89.
- Packaging: both crates package in an archive of HEAD; the publish dry
  run of emend stops at "aborting upload due to dry run".
- Corpus: 1633 of 1640 Excel-written cells agree, 263043 of all 263528.
- The three Excel rounds, read again: 872 cases, 828 agree, 21 differ, 23
  refused; each file's counts are those of P3's logged run. The page's rows are these; 72 of the 89
  are proved and 17 are not named as proved (W 3).
- The document checks have no line "no".

## Finding: five sizes, 16 bytes each

| Figure | The pages cite | This run |
| --- | --- | --- |
| core budget (under 458752) | 456344 (2408) | 456360 (2392) |
| autofit | 103976 | 103960 |
| autofit over a build with read | 53872 | 53856 |
| numfmt | 52544 | 52528 |
| emend-calc with recalculate | 481412 | 481428 |

Unchanged: cache 11420, emend-calc without recalculate 332940.

Cause, tested for the core budget alone, outside the dry run: HEAD's
source with the manifests and lock from before ac5725f gives 989560 for
the core's probe, and with them at 0.4.0 989576; .text differs by 16. So
the manifests' change moves it; no source differs between the two builds. The other four are
differences between two builds; I did not test their causes.
Proposal: the pages take this run's figures and cite P4's record for
them.

## The ironcalc rerun

Its own log: 74 checks as expected, 0 not. Every count is the one of the
first run. What moved: the largest wall time 3.04 s to 3.80 s, the largest
peak RSS 300452 to 300712 kB, the run day 2026-12-17 to 2026-12-25; and, cited by no page, emend's own
peak RSS (8316 to 8144 kB) and the times and RSS by workbook. The rerun
started after the lanes that build. The privacy scan overlapped ironcalc's
round trip for about 31 seconds, and the machine was loaded by work not
mine: 1-minute load 12.86 before and 8.36 after, on 16 cores. The wall
times may be raised by that.

## After the dry run, at 3016f98

W 7's figures were compared with the rerun's record by a script outside
the tree: no difference. Privacy over that commit: 0 findings. Not run
again there: the gate's other steps but hygiene (PASS), the tests, the
packaging and the document checks. The commit changes three documents, one
of them the README that emend packages. A logged run would cover them.

## Trials before the dry run

Four trials of the driver with slow parts stubbed. I stopped the first
during its privacy scan. The size findings were first seen in the third.
The driver's planted-size control and one exit check were changed after
it, so that a size finding does not also fail them.

## For planning to rule

1. The five sizes: take the new figures, and from which record?
2. The pages cite two paths that are not in the tree until the P4 record:
   records/logs/m12p4-p4/functions.txt and
   records/compare-ironcalc-2026-12-25-d9a9cb5.md. If the logged run runs
   ironcalc again, its record will have another name and other wall times.
   I propose that the logged run leaves ironcalc out and the P4 record
   takes this run's.
3. The ironcalc record's title still says "specs/0067 P1", since W 2
   changed two sentences of the script alone.
4. The CHANGELOG bullet that E 6 moves unchanged says "No library code
   changed", now inside 0.4.0; it means the comparisons only. Keep or reword?
5. Before a logged run the driver needs: the tenth commit, the CHANGELOG
   bullet of W 7 that is not in the note, and the second path of item 2.

## The independent check, verbatim

It read the draft (check1/draft-report.md). Its Q3 points 1 to 7 are
corrected above, and its Q1 remark 2 is item 4 for planning.

## Independent check (P4, 59d5e63..3016f98)

**Q1. Does the diff do what V and W say, and nothing else?** Yes, with remarks.

- p4.diff is byte for byte `git diff 59d5e63 HEAD`. Its ten commits touch 15 files. Under `crates/`, only manifests, the README and lib.rs doc comments change; in the survey, only comments.
- My own comparison of the 89 rows for 0.4.0 in docs/calculation.md with functions.txt found no mismatch: 72 proved, 17 not.
- The CHANGELOG covers the changes of G, K and O. The two unstored formulas (W 4), the date, the manifests and the script's sentences are in.
- W 7's three figures (3.80 s, 300712 kB, 2026-12-25) are the record's.

Remarks:
1. The diff adds source [10] and its citation to docs/calculation.md. The note lacks them; W 3 requires them.
2. The moved CHANGELOG bullet still says "No library code changed", now inside 0.4.0, which adds 89 functions. It means the comparisons only. E 6 orders it unchanged, but it can mislead.
3. HEAD's pages still cite the five old sizes, as the draft says.

**Q2. Do the logs hold what W 6 requires?** Yes.

| Item | dry-run.log | Shown |
|---|---|---|
| Gate | 2349-2360, 5313-5315 | Steps 1 to 8 PASS; privacy is SKIP there (`--ci`) and PASS separately |
| Tests, both targets | 2361-2381 | 59 result lines, 2230 passed; emend-calc 352 |
| Budget and sizes at 0.4.0 | 3188-3202 | 5 findings; 332940 and 11420 unchanged |
| Packaging | 4985-5179 | Four commands exit 0 |
| Documents | 5183-5274 | No "no" line; 7 figure findings |
| W 3 output | 4515-4838 | 141 functions; 872, 828, 21, 23; rows checked |
| ironcalc rerun | 5276-5311 | 74 as expected, 0 not |

Docs, msrv, the example and the corpus counts, which the 0.3.0 run held, are also there. The overall exit is 1: 203 as expected, 0 not, 12 FINDING lines (5 sizes, and 7 places in the pages that repeat them).

Limit: the dry run is at d9a9cb5. No log given covers 3016f98 except w7-privacy.txt.

**Q3. Does every number and quotation of the draft appear in a primary?** All I could trace do. The log's sha256 and line count, the hashes, times, sizes, counts and "aborting upload due to dry run" match. Disagreements:

1. "What moved" (ironcalc) is incomplete. emend's largest peak RSS also moved, 8316 to 8144 kB (39 workbooks) and to 8100 (27), as did the RSS column beside it and per-workbook times. No page cites these. "Every count is the one of the first run" holds: I compared the two records whole.
2. "The gate and the tests were not run again" omits that the packaging and the document checks were not either. 3016f98 changes README.md, which `crates/emend/Cargo.toml` line 11 packages as emend's readme.
3. The privacy scan "ran beside it" is loose. The scan ended at 00:00:55Z; the ironcalc round trip, which gives the 3.80 s, ran from 00:00:24Z to 00:04:47Z. They overlapped for about 31 seconds.
4. "near 8 to 13" fits the 1-minute loads. The 5-minute load before the rerun was 14.40 (line 5277).
5. "as in P3's logged run": P3's record matches file by file. I did not find the totals 872, 828, 21 and 23 printed there; the log checks the per-file counts only.
6. "W 1 to W 7 are done": W 7 includes this check and the stop report, so it was not complete when drafted.
7. The cause: trial-version-sizes.txt supports 989560, 989576 and the 16 bytes of .text. It does not name the source commit or show the manifests used. "Not code" is an inference, stated for the core alone, and the unchanged sources agree with it.

Not checkable from the files given:
- the four trials: their number, the stopped first one, the third showing the sizes first, and the driver changes after it;
- the script that compared W 7's figures (my own reading agrees with its result);
- "other work on the machine" as the cause of the load;
- that the privacy scan uses one thread (the driver's comment only).

Proposals 1 to 4 are for planning. Their facts hold: both cited paths are absent from the tree, and the record's title says "specs/0067 P1".
