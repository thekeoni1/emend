# specs/0074 P3: seventeen functions of statistics, rounding and dates

The record of phase 3 of `specs/0074-calc-newer-functions.md`, under
planning's rulings K to N (in the spec at 986fb58, d95e6a7, fc11ba0 and
118820d). `STDEV.S`, `STDEV.P`, `VAR.S`, `VAR.P`, `MODE.SNGL`,
`PERCENTILE.INC`, `QUARTILE.INC`, `RANK.EQ`, `RANK.AVG`, `COVARIANCE.P`,
`COVARIANCE.S`, `CEILING.MATH`, `FLOOR.MATH`, `ISOWEEKNUM`, `DAYS`,
`NETWORKDAYS.INTL` and `WORKDAY.INTL` are computed under their stored names.
With them all 31 of part 1 are. No value has been compared with Excel's; the
reference run is P4 and the Excel check part 4.

`<phase>` is `<home>/.cache/emend-build/m14p1-p3`.

## Commits (local; origin main dd3c9f7)

- d95e6a7: ruling L, the word to code.
- d9a3a62: the code and the tests, 18 files of `crates/emend-calc/src`.
- fc11ba0: ruling M, the word for the logged run.
- 118820d: ruling N, on that run's failure, and the word for a second.

## Files

| File | What | sha256 |
|---|---|---|
| run.log | the second logged run, at 118820d, code d9a3a62 | ef8512a3432640ccb8a7354ce2b6071aef5fe40a76b23b323efc5a20e763dfc0 |
| m14p1-p3-run.sh | its driver | 8da52433028314a4668fd41199ac737955397cbbae6a6383e791889d48644940 |
| failed-run.log | the first logged run, which FAILED, at fc11ba0, code d9a3a62 | 968de0d8318f48a7ac3550708009cda5443b21c9dfff84d9e6a5683328d3df11 |
| m14p1-p3-run-failed.sh | the driver of the run that failed | c81ee6fcbc7fe0d6ed4dfc0e94b2572e905ba0e90b8c04f1d4e7626a5f74e7f7 |
| dry1-run.log | the dry run, at d9a3a62; it prints its driver | 8f65a36f85be7726cadf6a7846b5ae4488288308ba137a379c5e0039375d9263 |
| stop-report.md | the stop report after the dry run | 9bd3e96bbb396154fa42c65ddaa2abe8cace4d85985bb7e157a62506d0dbd184 |
| design-note.md | P3's design note, accepted by ruling L as written | e05bd9cdd83c0e43000cc506001b031fe1a45d93b39eedd3bf6a38067941a49a |
| independent-check.md | the independent check, verbatim | (in the commit message) |

The word for each logged run came as a message, kept as a file outside the
record: sha256 afcfb23fda111f13be4601f7149509181ecca9be03f509973711ed2dc0b90bac
for the first and
c94582b81dc74f21bf1d6c765ac4063934d84c5488ecae0ddce3a0fbd1f178a0 for the
second. Rulings M 3 and N 3 hold the word. The note's saved pages and probe
workbooks are not committed (ruling M 4).

## The runs

| Run | At | Started, ended | As expected, not, FINDING, exit |
|---|---|---|---|
| dry run | d9a3a62 | 2026-12-28 03:04:13Z, 03:16:25Z | 282, 0, 0, 0 |
| logged run 1, FAILED | fc11ba0 | 2026-12-28 03:17:47Z, 03:27:44Z | 285, 1, 0, 1 |
| logged run 2 | 118820d | 2026-12-28 03:41:33Z, 03:54:21Z | 294, 0, 0, 0 |

## The logged run that failed (failed-run.log)

One check failed, the gate's step 9: `scripts/privacy.sh exited 2` (532,
533). Exit 2 is an error of the scan; a finding is exit 1. The gate printed
nothing the scan had said.

The cause is inferred, and no log shows it: the system's temporary directory,
a memory disk shared with other sessions, was full during the scan. Each error
the scan knows prints a line first, so an empty output says the line could
not be written. After the run that disk had 6.8 GB of 7.8 GB used, a reading in
no log.

The scan alone was then run at fc11ba0 with its temporary files on the main
disk: 1507 commits, 6768 blobs, 0 findings, passed. It is a diagnosis, in no
log, and replaces nothing.

The fix (ruling N 2) is in the driver alone: every lane's temporary directory
is under the run's own, and the run stops before the lanes if that disk is a
memory disk or has under 40 GiB free. The gate, the scan and the code are as
they were.

## The second logged run (run.log)

- The fix: the directory, the disk, and two controls (322, 326 to 328).
- The chain from dd3c9f7: twenty-five commits, each with exactly its files
  (362 to 434), the documents at planning's hashes (440 to 459). Only the spec
  differs between d9a3a62 and 118820d (439). Origin's main is dd3c9f7 (361).
- `recalc.rs`, `recalc/book.rs` and `graph.rs` do not change (527). `NEWER`
  and `not_yet_computed` are gone from the crate (529): `FUNCTIONS` has 172
  names and `Class::ALL` 23 classes.
- The gate: nine PASS (536 to 543 and 555). `emend-calc` depends on emend
  alone (550). Its one mention of `unsafe` forbids it (533).
- Tests, on each of the two targets: emend-calc 429, calc-survey 149,
  ref-survey 31 (1013, 1174, 1217, 1692, 1853, 1896). emend-calc had 408 after
  P2: 23 are new, six of them P2's by ruling K 2 (`p2_...`), and two that
  tested the removed list are gone. The 23 ran on both by name (1219 to 1241,
  1898 to 1920).
- Twenty-one removals, one at a time in a copy: the named test fails each time
  (2001 to 2201), and the copy with nothing removed passes (2203). On the
  host target alone.
- The core's budget: 953336 - 533216 = 420120, unchanged (1988).
- The counts over copies of the 39 workbooks: the `--whole` output, less 254
  lines of the 31 functions and of `lookup_not_computed`, each 0 or `unproven`
  (2507), is Milestone 12's last logged output byte for byte (2509).
- The corpus equals its manifest before and after (2207, 2512), and the copies
  are deleted (2516).

## What the counts over the 39 do not show

`--whole` never calls `recalculate` (ruling F 4), and the corpus holds no call
of the 31 that this mode reads. That the 17 are right is held by tests alone.

The counts show that nothing older moved among what the corpus reads. Of the
older functions whose code P3 changed or shares, it reads `RANK` 24 times and
`NETWORKDAYS` and `SLOPE` twice each, and `WORKDAY`, `WEEKNUM`, `CEILING`,
`FLOOR` and `MROUND` never. `add_working`, rewritten for the days off, is held
by tests alone. stop-report.md's "prove that nothing older changed" is wider
than this.

What tests of `recalculate` prove, in `recalc/tests.rs`:

- One formula of each of the 17, in its stored form, is computed and written;
  the same formula in its other form is kept as `other_function`.
- An edit of a cell that an argument of the 17 reads is not missed, for each
  argument place of each function; for the five that take up to 254, the
  first and the last written.
- A weekend text and a holiday in cells are fed by their own edits.
- `DAYS` of a text that is not read is reported as `date_text_not_read`, keeps
  its cached value, and the recalculation is asked for.
- P2's: `ISFORMULA` of a kept formula that an edit feeds is stale.

## The removals, and what no test holds (ruling K 3)

stop-report.md names the test for each of the twenty-one. It also says that
the argument limits, the order of errors and `COVARIANCE.P`'s check of no pair
each have an assertion, and ruling M 1 took that from it. For no pair that is
right. For the other two it is not whole. The independent check changed the
code in a copy and no test failed for:

- the most arguments of `STDEV.S`, `STDEV.P`, `VAR.S`, `VAR.P` and
  `MODE.SNGL`; both limits of `RANK.AVG` and of the two `COVARIANCE`s; the
  most of `FLOOR.MATH`. The test of the stored names takes the most from the
  table itself, so it cannot see a wrong limit there;
- `WORKDAY.INTL`'s seven days off judged before a start out of range;
- a `COVARIANCE` past the doubles, which is `#NUM!`. The test's comment "Past
  the doubles" stands over one pair, which does not pass them;
- `DAYS` of a day and a month name with no date of today given, refused as
  `today_not_given`, as `DATEVALUE` refuses it. The note and stop-report.md
  name `date_text_not_read` alone.

The code is right in each, by the check's reading and runs. The tests are
planning's to order.

## Notes

- Eight of the 17 are second names of an older function's value (ruling L 1).
  In the graph's labels, which `calc-survey` counts, an edge under one has the
  older name.
- The choices the note marks [C] are choices: each gets a tagged case in P4
  and goes to part 4's Excel check. So does a fraction in `WORKDAY.INTL`'s
  days, truncated toward 0 (ruling M 2).
- `lib.rs` and the documents still say 141 functions; part 4 changes them
  (ruling K 4).
- The driver does not run LibreOffice and does not measure `emend-calc`'s
  size; both are P4's. stop-report.md tells of a comparison with LibreOffice
  that is in no log.
- Each driver was tried with lanes stubbed before its run; those trials are
  not in the record, and the dry run's was not kept.
- The independent check was given a draft of this file. Its corrections are
  made above; the code and the tests are as they were for the logged run.
