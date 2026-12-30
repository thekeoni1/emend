# Independent check of P3 (0076, rulings M 1, M 2, N, O)

I built the source copy under `<check>/scratch` and ran everything there. Its 589 tests of emend-calc pass. The target directory and the changed copies are deleted. Nothing was written elsewhere.

**Summary**

- Kind 1: nothing found. No wrong value in 29500 calls of my own with exact answers, nor in 400 more at the cancelling limit, nor in the forms of the four.
- Kind 2: two findings, K2-1 and K2-2. No number in the report is wrong.
- Kind 3: eight remarks.

## 1. Does the diff do what the spec says, and nothing else

Yes, with the departures below. I read the code diff outside the tests in full, and the test diff.

- **M 1, N 2:** the size is kept as a logarithm and the sign apart. Cancelling past 2^-20 gives `#NUM!`. It is a commit of its own.
- **N 3, N 10:** `holds_sheet` has a default of `None`. `INDIRECT` gives `#REF!` for a sheet not there and for another workbook. A written reference stays refused.
- **N 4 to N 9:** each is as ruled. `ISREF(A1,B2)` and `AREAS(A1,B2)` are refused as `argument_count`, and a test holds both.
- **The 13:** 243 names, no new class of refusal.

Departures:

- **D1. Ruling O 3 is not carried out.** The limit of `DPRODUCT`, `DSTDEV` and `DSTDEVP` is not in the module. The report says so and leaves it for P4. `eval/database.rs` still says only that they "give what `PRODUCT`, `STDEV`, `STDEVP`, `VAR` and `VARP` give".
- **D2. Four argument limits have no row** (see K2-1). The spec asks one "for each new argument place, each new check and each argument limit".
- **D3. Four code commits, where N asked for three.** Ruling O 1 accepts it.

Done and not asked for, all harmless:

- `literal` in `eval.rs` was rewritten to use the new `bare`.
- Three items of `aggregate.rs` were made visible to `database.rs`, which the accepted design needs.
- `DPRODUCT` drops the sign of a 0. Ruling O 2 accepts it.

## 2. Do the logs contain what is required, and do they prove it

Every required part is in `run.log`:

| Required | Lines |
|---|---|
| the gate, nine PASS | 915 to 934 |
| tests on both targets | 1553, 1717, 1760, 2406, 2570, 2613 |
| platform routines, the core's budget | 2652, 2737, 2738 |
| 135 rules changed | 2752 to 4205, and five unchanged copies that pass |
| the corpus counts | to 4274 |
| older case files | to 4375 |
| the size | 4396, 4399 |
| the values and their controls | 4410 to 4512 |

- I counted 586 lines as expected, 0 not, 0 findings.
- The 20 new tests each appear twice as `ok`, once for each target.
- The driver printed in the log is `run.sh`, but for the masked mount point.
- A changed rule that did not compile would not pass: the check needs the named test's own FAILED line.

Weak or empty checks:

- **The corpus check says nothing of the 13 or of P2's eleven.** All 192 lines are 0 or `unproven`, so the 39 hold no counted call of the 24. It proves only that nothing else moved.
- **The scorer of `MIRR` does not compare which error is given**, only that there is one. I compared them: of the 2003 calls 1166 are values, 835 `#NUM!` and 2 `#DIV/0!`, and all agree. The claim is true, but the log does not show it.
- **The control of the 54000 changes numbers and texts, never an error.** The scorer compares errors exactly, so this is a limit of the control and not a hole in the score.
- **The step calls.** For 142 calls of `DPRODUCT` and 195 of each deviation the score is no independent proof. The report says so.

I changed 15 rules myself in a copy, 12 in emend-calc and 3 in calc-survey. 11 failed a test. The four that failed none:

| Change | Meaning |
|---|---|
| `ERROR.TYPE`'s fewest arguments, 1 to 0 | held by no test (K2-1) |
| calc-survey: a sheet that is no worksheet answers `Some(false)`, not `None` | held by no test (K2-2) |
| `MIRR`'s cancelling test turned round for a value that is not a number | no effect that I can find (K3-1) |
| the branch for an `ISREF` or `AREAS` with nothing in it | not reached: the count of arguments refuses first (K3-2) |

## 3. Numbers and quoted strings of README.md

All that can be checked here appear in a primary. In particular:

- **Line numbers.** Every cited line of `run.log` holds what the report says.
- **sha256.** All 16 match the files. Those of the two documents in `messages.txt` match the driver, and that of the spec at 49fd160 matches the spec here.
- **The two runs.** 582 and 586. The four more are three checks of the doc commit in the chain and one of its sha256. The two drivers differ in those entries alone.
- **The first score.** I took the fix of the signed 0 out of the code, ran the calls of `thirteen-0.py`, and counted with `count.py`. The result is `first-score.txt` line for line, 793 in all.
- **mirr-below.tsv.** Made again: 12024335 bytes, with the sha256 the driver names.
- **rows.txt.** `make-rows.py` gives it again from the source, byte for byte.
- **The 11 lines taken out of the tests.** Counted, and of the kinds the report names.
- **From the records.** 569 tests in P2's `run-2.log`. Excel's `#REF!` for indirect-9 and indirect-10 in `m12p4-excel`, round 2.
- **`stop-report.md`'s 7896 and 9036.** In `dry.log`, line 4394.
- **Older faults.** `PRODUCT(-1,0)` gives -0.0. `INDIRECT("[Book1.xlsx]Data!A1")` gives `#REF!`. `ROWS(INDIRECT("Gone!A1:A3"))` gives 3 where the caller does not know its sheets, which is the path from before the fix.

Two statements of history have no primary here but the stop report and the messages:

- that "no test caught" four changed rules "in a trial";
- that the first score's files were "made again after the dry run". The counts themselves I reproduced.

## 4. Values, with inputs of my own

The exact values come from a program of my own, with fractions and 700-digit decimals. It does not import the scripts.

| Function | Calls | Of them errors | Wrong | Largest step from the exact value |
|---|---|---|---|---|
| `MIRR`, 2 to 25 values | 2000 | 1061 | 0 | 1.1E-16 of (1 + size) |
| `MIRR`, 100 to 3000 values | 1000 | 511 | 0 | 1.0E-16 of (1 + size) |
| `DCOUNTA` | 2500 | 497 | 0 | 0 |
| `DGET` | 2500 | 2244 | 0 | 0 |
| `DPRODUCT` | 2500 | 824 | 0 | 3.7E-16 |
| `DSTDEV` | 2500 | 1935 | 0 | 1.1E-16 |
| `DSTDEVP` | 2500 | 1716 | 0 | 1.1E-16 |
| `DVAR` | 2500 | 1935 | 0 | 1.0E-16 |
| `DVARP` | 2500 | 1716 | 0 | 1.0E-16 |
| `FIXED` | 4457 | 793 | 0 | texts, compared exactly |
| `DOLLAR` | 4543 | 769 | 0 | texts, compared exactly |

What they cover:

- **`MIRR`:** 979 calls with the finance rate alone below -1, 993 with the other alone, 1028 with both. Rates run from a hair below -1 to -1E200, with texts and empty cells between the values. 1268 of the errors are a whole below 0, `#NUM!` by choice (ruling O 6).
- **`MIRR` at the cancelling limit:** 400 calls more. 200 a little past 2^-20 are all `#NUM!`, by choice. 200 a little inside are all numbers; I checked there that a number is given, not its value.
- **The seven:**
  - 0 to 12 records, with texts, number texts, logicals, two errors and empty cells;
  - one to three criteria columns, a header repeated among them, and one to three rows;
  - criteria with wildcards, `=`, `<>` and comparisons;
  - the field as a name in either case, a number, a fraction, a logical, a sum, a cell, an empty cell, left out, out of range, an unknown name and an error.
- **Not covered for the seven:** products or variances that leave the doubles on the way. That is the stated limit.
- **`FIXED` and `DOLLAR`:** both signs, halves, 5E-324 to the largest double, decimals from -1E9 to 1E9, 127, 127.99 and 128. The rule is `ROUND`'s: 15 figures first, then half away from 0.

**The four of information.** I judged these by reading each answer against the spec and the module:

| Function | Forms | Wrong |
|---|---|---|
| `TYPE` | 70 | 0 |
| `ERROR.TYPE` | 36 | 0 |
| `ISREF` | 124 | 0 |
| `AREAS` | 125 | 0 |

Choices of the spec or module, not counted wrong:

- `TYPE` of an area of several cells is 64, through `IF`, `INDEX`, `OFFSET`, `INDIRECT`, `CHOOSE` and `IFS` too.
- `ISREF(+A1)` and `ISREF(IFERROR(A1,0))` are `FALSE`.
- `AREAS` of a value is `#VALUE!`.
- `AREAS((A1,A1))` counts 2.

Refused, so not wrong: a union that comes from a name or out of `IF`, an array constant anywhere but directly in `TYPE`, references joined by a space, a written sheet that is not there.

## Findings

### Kind 1, a wrong value or a false claim that matters

I found nothing.

### Kind 2, a false or unproven sentence or number, or a rule left unproven

- **K2-1. The fewest arguments of `TYPE`, `ERROR.TYPE`, `ISREF` and `AREAS` have no row, and `ERROR.TYPE`'s is held by no test.**
  - `rows.txt` changes the most arguments of the four, and both limits of the other nine.
  - With `ERROR.TYPE` changed from 1 to 0, all 589 tests pass. The other three fail a test when changed.
  - The code is right today: `ERROR.TYPE()` is refused.
  - "135 rules changed in a copy" is true, but the report does not say these four are missing. A line `ERROR.TYPE()` beside `TYPE()` in the test, and four rows, would close it.
- **K2-2. The new rules in calc-survey have no row, and one has no test.**
  - The driver changes emend-calc alone, and the report does not say so.
  - That calc-survey answers `None` for a sheet that is no worksheet is held by nothing. With `Some(false)` there its 152 tests pass.
  - The same rule in `recalculate` has a test and a row.

### Kind 3, remarks

- **K3-1.** In `worth`, the comment "Not a number, where the sizes pass the doubles, holds neither" describes a case I do not think can happen: no discount is above 1, so each term is finite.
- **K3-2.** The branch for an empty argument of `ISREF` and `AREAS` in `eval.rs` is not reached.
- **K3-3.** The report could say that the 39 hold no counted call of the 24, so that the byte-for-byte result is not read as proof of them.
- **K3-4.** The report gives "0 not held" with no tolerance. The scorers allow 1E-14 of the value for the nine and 1E-9 of (1 + size) for `MIRR`. The largest steps seen are far smaller: 3.4E-16 and 6.9E-16.
- **K3-5.** That the `MIRR` scorer does not tell one error from another could be said beside "0 not held".
- **K3-6.** The limit of `AREAS` is wider than the report's line. `AREAS(IF(TRUE,(A1,B2)))` and a name that joins references by a comma are refused too. The module states the second; neither is in the report.
- **K3-7.** The fault left for P4 by ruling O 4 reaches the new functions. `ISREF(INDIRECT("[Book1.xlsx]Data!A1"))` is `FALSE` and `AREAS` of it `#REF!`, even where that is the formula's own workbook. The report names `INDIRECT` alone.
- **K3-8.** The report lacks a blank line before the heading "What differs from the papers here".
