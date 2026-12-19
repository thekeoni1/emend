# M12 part 4 P1: the design note (specs/0071, "The tool and the set")

Written at 7c9b5fd (the doc commit of specs/0071 778b9ebf..., specs/0070
df7239fe..., ROADMAP 81d00ce3...). No code yet. Everything below is a
proposal for planning's reading.

Where it changes code: `tools/calc-survey/src/cases.rs`, its tests,
`src/main.rs` (the usage line and three modes), `cases/0070.txt` (one
case) and `scripts/excel-check-open.ps1` (change 3). `emend-calc` and
the core are not touched; the core's budget cannot move.

## 1. The five carried points (specs/0068 ruling J 2)

Each comes from the independent check of m12p1-p3
(`records/logs/m12p1-p3/independent-check-1.md`, notes (a), (b), (c),
(d) and (f)). Today, in `cases::compare`:

(a) A copy cell that still reads `stale` is counted in `stale`, then
    compared as well, so it is also in agree or differ.
(b) Both sides are keyed by row: `copy_values` reads column B by row,
    and `computed` keys emend-calc's report by `at.cell.row`. Column
    A's id is written but never read back.
(c) A case that `recalculate` neither writes nor keeps is counted
    `refused` with the class `not_reported`.
(d) The tests check that a case calls its function with
    `formula.contains("NAME(")`, so `N(` matches `MIN(` and `LN(`,
    and `SUM(` matches `DSUM(`.
(f) `expand_in` puts a cell in place of `$k`, `@k` and `#k...` inside
    a text literal as well. The tests assert that no case has one, so
    no case is affected today.

The change, in the cases module alone. The comparison is split into a
reading and a core that both routes share, LibreOffice's copy and
Excel's results file (section 2):

```
/// The other side of one case: its value, or why there is none.
enum Theirs { Value(Cached), Stale, NotRead(String), Mismatched(String) }
fn compare_core(file, ours: &BTreeMap<String, Result<Cached, String>>,
                theirs: &BTreeMap<String, Theirs>, rule, out) -> Result<bool, String>
```

Both maps are keyed by case id. The new counts are printed as summary
lines beside the ones already there, so every summary line printed
today stays, with the same name:

1. Stale. A case whose other side is `Stale` (the text `stale`, which
   no case gives) is counted in `stale` alone, listed as a `stale`
   line (id, function, tag), and not counted in agree, differ or
   refused. Test: a copy with one case cell left `stale` and one that
   agrees gives `stale 1`, `agree 1`, `differ 0`, a `stale` line, and
   is not whole.
2. Matched by id. LibreOffice's side reads column A as well as B: the
   copy's value of case `c` is the B of the row whose A holds `c`'s
   id. Two rows with the same id, or a case whose id is in no row,
   make `Mismatched` and `NotRead`. Excel's side keys its results by
   the `case` column and checks that the row and the id the opener
   read at A both match (section 2). emend-calc's side is keyed by id
   through the row it was written to (the generated workbook is the
   tool's own). A `Mismatched` case is counted in `mismatched`,
   listed, not compared, and the result is not whole. Tests: a copy
   whose rows of two cases are swapped, ids and values together,
   agrees in both; a copy whose A at a case's row holds another id is
   `mismatched 1`.
3. Not reported. A case that `recalculate` neither writes nor keeps is
   counted in `not_reported`, apart from `refused`, listed as a
   `not_reported` line, and the result is not whole. `untagged_refused`
   no longer holds it. Test: the core given an `ours` with no entry
   for one case gives `not_reported 1`, `refused 0`, not whole. (A
   workbook cannot be built so that `recalculate` drops a case, so
   the test calls the core directly.)
4. The name read whole. A test helper `calls(formula, name)` is true
   when `name(` stands at the formula's start or after a character
   that is not a letter, a digit, `.` or `_`, and outside a text
   literal. The three file tests use it in place of `contains`. Test:
   `calls("MIN(1)", "N")`, `calls("DSUM(x)", "SUM")` and
   `calls("\"N(\"", "N")` are false; `calls("1+N(2)", "N")` and
   `calls("SUM(N(1))", "N")` are true. The check over the three files
   passes as it does today; it is run before the commit with the new
   helper, and a case that fails it is reported, not changed.
5. Literals left alone. `expand_in` keeps a flag for "inside a text
   literal", flipped at each `"`. A doubled `""` inside a literal flips
   it twice, so that is right as it is. Inside a literal nothing is
   expanded. Test: `expand("\"$1@1\"&$1&@1", 3)` gives
   `"$1@1"&C3&C10003`, and `#1.2` inside a literal stays with a
   block. The file tests already assert that no case has a marker in a
   literal. The workbooks written from 0068.txt and 0069.txt are
   unchanged byte for byte, and the dry run shows it (section 6).

The summary gains `mismatched`, `not_read` and `not_reported`. It is
whole when `cases_read` is the cases written and `stale`, `not_read`,
`mismatched`, `not_reported` and `cases_missing` are all 0, with both
controls right. The `differ` and `refused` lines keep their columns.

## 2. The mode that reads Excel's values

### The tool

Three new modes. Each runs in `cases.rs`, with one line in `main.rs`:

- `--cases-manifest <cases> <workbook name>` prints the manifest's
  lines for one file, `case<TAB>file<TAB>row`, in file order. The
  driver writes the header, `# set m12` and `case file row`, then the
  three files' lines.
- `--cases-excel <cases> <generated.xlsx> <workbook name>
  <results-cases12.txt>` compares emend-calc's values with Excel's.
  emend-calc's side is computed as in `--cases-compare`, with the
  fixed date and the second recalculation for `D11-now-no-date`.
  Excel's side is the results file's lines for this workbook name,
  keyed by `case`. Output: the same lines as `--cases-compare`, with
  `summary	source	excel` first.
- `--cases-results <cases> <generated.xlsx> <workbook name> [<id>]`
  prints the lines the opener would write, built from emend-calc's
  own values. With an id, that case's value is changed as
  `--cases-plant` changes it: a number n becomes n + 1, and any other
  value becomes the number 12345. This mode exists for the dry run
  alone (section 6). A case emend-calc refuses is written as kind `n`
  with value `0` and the message `dry: refused by emend-calc`. The
  comparison never compares that value, because the case is counted
  refused from emend-calc's side.

Reading a results line (the columns of change 3, below):

- `kind` `n`: `value` read with Rust's `str::parse::<f64>`. The
  opener writes `ToString("G17")`, and that reads back as the same
  double. A value that does not parse is `NotRead`.
- `s`: `value` unescaped as the opener escapes it: `\\` is a
  backslash and `\uXXXX` one UTF-16 unit, with a surrogate pair
  joined. A lone surrogate is `NotRead`. This is not the case file's
  `\u{...}` form; the two are kept apart.
- `b`: `TRUE` or `FALSE`. `e`: the error by its name; a name outside
  the seven of `cases::ERRORS` (`#SPILL!`, `#CALC!`, `code:N`) is kept
  as an error that equals no value of emend-calc's, so it is a
  difference. `empty`: `Value::Empty`.
- `read-error` or `open-error`: `NotRead` with the message.
- A text `stale`: `Stale`.
- A row or an `id_read` that does not match the case: `Mismatched`.
  So does a second line for the same case.
- A case with no line is counted in `cases_missing`, as today.

The rule: `harness::agreement`, the rule of 15 digits that the Excel
check of 0.3.0 used (`same_double`, `digits_15`, then text, boolean
and error by value and kind). It is not `agreement_lo`. The two-step
rounding is how LibreOffice shows a number (specs/0065 ruling W 4),
and Excel's Value2 is the stored double. So that planning can see
what the choice changes, a difference that `agreement_lo` would have
let agree is also printed as `two_step` (id, function, tag), and
counted. It gates nothing. If planning wants `agreement_lo` for
Excel, that is the only line that changes.

Formula2 and arrays: for each case, the opener's `formula2` and
`hasspill`/`hasarray` columns are read. A case whose Formula2 holds an
`@` that the expanded formula does not hold, or whose `hasspill` or
`hasarray` is `True`, is listed as `implicit` or `array` (id, function,
Formula2). These are counted and gate nothing: they tell planning that
Excel took the cell another way.

### The opener's change 3

`scripts/excel-check-open.ps1` gains `-Mode cases12`. The five modes it
has keep their behaviour, and the `ValidateSet` gains the name. The
mode reuses the m11 block's functions (`Escape`, `Kind-Value`, `Prop`,
`Machine-Line`, the repair retry), lifted so that both branches call
them unchanged. Its header comment is "Change 3 (specs/0071, ...)",
written as changes 1 and 2 are.

- It reads `manifest.tsv` beside the script. The first line must be
  `# set m12`, then the columns `case`, `file` and `row`. Consecutive
  lines with the same file are one workbook, `files\<file>`.
- It stops before Excel starts if `results-cases12.txt` or
  `machine-cases12.txt` is already there, or if the manifest is
  missing.
- `machine-cases12.txt` holds the m11 lines (version, build, os,
  culture, system locale, decimal and list separators, iteration, the
  calculation mode found) and `mode`. It also gains `started_utc` and
  `ended_utc`, the clock read before the first file and after the
  last (section 3). If Iteration is on or cannot be read, the run
  stops, as in m11.
- Calculation is set to automatic. Each workbook is opened visible,
  with alerts on, read-only, links not updated, with the repair retry
  of ruling G 8. It is calculated in full (`CalculateFullRebuild`), and
  for each of its lines `A<row>` and `B<row>` are read. It is closed
  without saving. Nothing is ever saved.
- `results-cases12.txt` is tab-separated ASCII with the columns
  `case file row id_read kind value formula formula2 hasarray
  hasspill message`. `id_read` is A's text, escaped. `kind`/`value`
  come from B's Value2 by `Kind-Value` (a number by `G17` in the
  invariant culture, an error by its name, a text escaped). The other
  columns are as in m11.
- An error that ends the script quits Excel first, as in m11.

`scripts/excel-check-compare.py` is not changed. The comparison is the
tool's.

## 3. The cases that read today's date or the time

Every call to `NOW` or `TODAY` in the three files is one of the six
cases of `NOW` in 0069.txt. No other case in the three files calls a
function that reads the clock: the 100 names called were listed from
the formulas (section 8).

| id | formula | emend-calc (2027-03-09T14:25:36) | Excel, any day |
|---|---|---|---|
| now-1 | `INT(NOW())-TODAY()` | 0 | 0 |
| now-2 | `NOW()>=TODAY()` | TRUE | TRUE |
| now-3 | `NOW()-TODAY()<1` | TRUE | TRUE |
| now-4 | `ISNUMBER(NOW())` | TRUE | TRUE |
| now-5 | `HOUR(NOW())<24` | TRUE | TRUE |
| now-6 | `NOW()`, D11-now-no-date | refused (no date given) | the moment of the check |

Cases now-1 to now-5 give one value whatever the day: they are built
that way, as ruling D 6 of specs/0069 asks. emend-calc gets its fixed
date, and Excel gets its clock. The one way to break them is a midnight
between Excel's reads of `NOW` and `TODAY` inside one calculation. That
would give now-1 a -1 or 1, and now-3 could go wrong. `started_utc`
and `ended_utc` show whether the run crossed a midnight in UTC, and
the checklist asks for the local time at the start. If a run crosses
midnight and one of these cases differs, that is recorded as the cause
and is not a finding.

now-6 is refused on emend-calc's side, as in the reference runs, and
so is not compared. Excel's number is printed in its `refused` line,
and that number is the only value in the output that depends on the
day. The record states this. No other case reads the date, and the
fixed date also shows in the dry run's summary line.

Culture: `TIMEVALUE` with a text, and the text dates in 0069.txt (10
case lines hold a text that reads as a date or a time), are read by
Excel under the machine's culture. `machine-cases12.txt` records it. A
difference in such a case on a culture other than en-US is reported
with the culture, for planning to rule on. It is not counted apart.

## 4. The four choices with no case

| choice | where | proposal |
|---|---|---|
| `CODE` of a text that begins with U+0000 gives 0 | specs/0069 ruling C 2 | stays a named limit |
| a cycle of two cells through `INDIRECT` | specs/0069 ruling H 2 | checklist |
| `INDIRECT` of a table's bare name | specs/0069 ruling H 3 | checklist |
| a defined name in an array place of a database function | specs/0070 rulings G 4 and I 2 | checklist |

- U+0000: no cell can be given such a text in either program. XML 1.0
  does not allow U+0000, and in Excel `CHAR(0)` is `#VALUE!`. So the
  eye has nothing to see. It stays a limit, named in the record and in
  `docs/calculation.md` (P4) with its unit test.
- The other three can be built by hand in a blank workbook in a
  minute, and each gives one value or one message to write down. The
  tool cannot write a table part or a defined name, and adding that
  for one case each is more code than the check is worth. Each
  checklist line gives the steps and what emend-calc gives (from the
  unit test that the doc names), so planning compares on the line:

```
H2 cycle: new workbook; A1 =INDIRECT("B1"); B1 =A1+1. Did Excel warn
  of a circular reference (quote it)? What do A1 and B1 show?
  emend-calc gives neither cell a value (A1 kept for the order, B1
  stale; specs/0069 ruling H 2). ____
H3 table: new workbook; A1 p, B1 q, A2 1, B2 2, A3 3, B3 4; select
  A1:B3, Insert > Table, with headers; Table Design > Table Name: T1;
  D1 =SUM(INDIRECT("T1")). What does D1 show? emend-calc: 10 (the
  table's data; specs/0069 ruling H 3). ____
I2 name: new workbook; A1 k, B1 v, A2 a, B2 1, A3 b, B3 2, A4 a, B4 3;
  D1 k, D2 a; Formulas > Define Name: DB, refers to =Sheet1!$A$1:$B$4;
  F1 =DSUM(DB,"v",D1:D2). What does F1 show? emend-calc: 4
  (specs/0070 ruling G 4 (b)). ____
```

Before the stage is made, each of emend-calc's values in those lines is
checked against its unit test. If a unit test does not give that exact
layout, a test is added in the calc-survey commit that does. Such a
test is calc-survey's, through `recalculate`, so `emend-calc` stays
untouched.

The checklist also carries the lines the m11 checklist had for the
route. Did each workbook open with no repair prompt or message (if one
showed, quote it and name the file)? Does `machine-cases12.txt` say
Iteration False? What was the local time at the start? Did anything
ask a question during the run?

## 5. The set, the stage and its zip

- 0070.txt gains `irr-18	IRR	IRR(TRUE)	-	E5-irr-text`, after irr-17,
  so it has 137 lines and IRR has 18 cases. emend-calc gives `#NUM!`
  (the unit test `IRR(TRUE)` in financial/tests.rs:283). The 0070
  file test's figures move by one. Every 0070 case after irr-17 moves
  down one row. Matching by id (point 2) makes that safe for
  comparison.
- Three workbooks, `cases-0068.xlsx`, `cases-0069.xlsx` and
  `cases-0070.xlsx`, are written by `--cases-write` as the reference
  runs wrote them (the cached `stale`, the controls 999, no full
  calculation on load). Their sha256 values are printed.
- The stage is `<corpus>/work/excel-check-m12-<utc-date>/`, made by
  the driver:
  - `excel-check-open.ps1`, the script at the commit;
  - `manifest.tsv`, from `--cases-manifest`;
  - `files/cases-0068.xlsx`, `files/cases-0069.xlsx` and
    `files/cases-0070.xlsx`;
  - `checklist.txt` (section 4);
  - `README.txt`, a few lines: run with Excel closed, from the
    stage, `powershell -ExecutionPolicy Bypass -File
    .\excel-check-open.ps1 -Mode cases12`; bring back
    `results-cases12.txt`, `machine-cases12.txt` and
    `checklist-filled.txt`.

  The zip is `<corpus>/work/excel-check-m12-<utc-date>.zip`, made with
  `zip -X -r` from the stage's parent. Its byte count and sha256 are
  printed, along with each staged file's sha256. A stage or zip that
  is already there stops the driver; nothing is overwritten.
- No corpus workbook is staged. Every value in the three files is
  fictional.

## 6. The dry run

The driver is made from P3's (`m12p3-p3-run-dry2.sh`, a434234b) and
reads the same way. Its checks, each a line that is expected or not:

1. The tree is clean, the tip is the code commit, and the driver's
   sha256 is printed.
2. The gate's nine steps pass. The tests run on both targets, with
   the counts of `emend-calc` (unchanged, 343) and of `calc-survey`
   (133 plus the new tests). The core's budget is 456344, unchanged.
   `emend-calc` has no line changed since 6f23cdd.
3. The workbooks of 0068.txt and 0069.txt are byte-equal to the ones
   P3's logged run wrote: 6da751d4... and 73b15d3b...
   (records/logs/m12p3-p3/run.log lines 2192 and 2187). 0070's changes
   with irr-18, so its sha256 is printed beside P3's 56c1c94e... (line
   2204) and is expected to differ.
4. LibreOffice's one run over the three files, with the counts of
   P3's logged run and one more: irr-18, expected to differ under its
   tag as irr-17 does. Its other figures are expected equal, since
   matching by id changes nothing when every id is at its row.
5. The stage and its zip, with their bytes and hashes.
6. The route without Excel. For each workbook, `--cases-results`
   writes a results file from emend-calc's own values, with one case
   planted in the 0068 file (an untagged number case). The driver adds
   the `# set m12` header, checks the lines against `manifest.tsv` by
   (case, file, row), and runs `--cases-excel` on each file. Expected:
   - 0068: `differ 1`, its line naming the planted case, `untagged_differ 1`;
   - 0069 and 0070: `differ 0`;
   - every file: `stale 0`, `not_read 0`, `mismatched 0`,
     `not_reported 0`, `cases_missing 0`, both controls right (6), and
     `refused` equal to the LibreOffice run's refused per file;
   - every case tagged `LO-` counted in `cause_tagged_agree`, since the
     two sides are now one. That count is expected and listed, and is
     not a finding on this route.
7. The opener script is checked for syntax only. There is no
   PowerShell here, so if `pwsh` is missing the driver says so and the
   check is recorded as not run. The mode's text is in the diff for
   planning.
8. The counts over the 39 are byte-equal to P2's logged output. This
   is the check that the survey modes are untouched.

A failed check is a stop with a named fix before another dry run.

## 7. Commits

1. calc-survey: the five points, the three modes, the tests, and
   `irr-18` with the 0070 test's figures.
2. scripts: the opener's change 3.

Each is gated on its own and as a pair. The driver runs at the second.
No record before planning's word.

## 8. Figures this note rests on (read at 7c9b5fd)

- cases.rs is 902 lines. The comparison is `compare`, lines 753-899;
  `copy_values` is 624-632 (column B by row) and `computed` is 667-689.
  The `not_reported` branch is 833-844, and the stale count is 780-782,
  followed by the comparison.
- The test function check is `c.formula.contains(&format!("{}(",
  c.function))` in cases/tests.rs at 91, 362 and 605.
- The opener has 595 lines. Its modes are `open`, `read`, `excel`,
  `read11` and `excel11` (line 152). `Kind-Value` writes a number with
  `ToString("G17", $inv)` (line 214).
- The three files' formulas call 100 function names: the 89, `SUBTOTAL`
  and helpers such as `DATE`, `ROUND`, `ROW`, `INDEX`, `LEN`, `IF`,
  `ISNUMBER`, `PMT`, `SUM` and `TODAY`. Each is a function Excel has
  had since 2007, so none needs an `_xlfn.` prefix in the file.
- `NOW(` occurs in 6 case lines and `TODAY(` in 3, all in 0069.txt
  (now-1 to now-6).
